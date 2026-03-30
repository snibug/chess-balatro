//! Playtest 5 variants with AI auto-play.
//! Usage: cargo run --bin playtest -- <A|B|C|D|E>
//!
//! A = Combo chain (consecutive captures multiply)
//! B = Wave score threshold (minimum score to pass)
//! C = Enemy reinforcements (new enemies every 3 turns)
//! D = Placement cost (placing from hand costs 10 points)
//! E = Capture scaling (nth capture in wave gives increasing multiplier)

use chess_balatro::game::*;
use std::env;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Variant { A, B, C, D, E }

fn main() {
    let variant = match env::args().nth(1).as_deref() {
        Some("A") | Some("a") => Variant::A,
        Some("B") | Some("b") => Variant::B,
        Some("C") | Some("c") => Variant::C,
        Some("D") | Some("d") => Variant::D,
        Some("E") | Some("e") => Variant::E,
        _ => {
            println!("Usage: cargo run --bin playtest -- <A|B|C|D|E>");
            println!("  A = Combo chain");
            println!("  B = Wave score threshold");
            println!("  C = Enemy reinforcements");
            println!("  D = Placement cost");
            println!("  E = Capture scaling");
            return;
        }
    };

    println!("=== PLAYTEST VARIANT {:?} ===\n", variant);

    let mut total_score = 0i64;
    let mut waves_cleared = 0;
    let mut total_captures = 0;
    let mut total_losses = 0; // friendly pieces captured by enemy
    let mut turns_used = 0;
    let mut max_combo = 0;
    let mut tension_moments = 0; // close calls

    // Variant-specific state
    let mut combo_chain = 0u32;
    let mut wave_captures = 0u32;

    let mut board = BoardState::default();
    let mut deck = Deck::default();
    let mut hand = Hand::new();
    let mut progress = GameProgress::default();
    let mut modifiers = ActiveModifiers::default();
    let mut enemy_turn_index = EnemyTurnIndex::default();

    let config = wave_config(progress.wave);
    progress.max_turns = config.max_turns;
    spawn_enemies(&mut board, config.enemy_count, progress.wave);
    hand.fill_from_deck(&mut deck);

    let mut game_over = false;
    let mut reinforcement_timer = 0u32;

    while !game_over {
        // Variant C: reinforcements every 3 turns
        if variant == Variant::C {
            reinforcement_timer += 1;
            if reinforcement_timer % 3 == 0 && board.enemy_count() > 0 {
                spawn_enemies(&mut board, 1, progress.wave);
                println!("  [!] Enemy reinforcement spawned! (now {} enemies)", board.enemy_count());
            }
        }

        // AI decides: find best action
        let action = find_best_action(&board, &hand, &modifiers);

        match action {
            Action::Place(hand_idx, pos) => {
                hand.selected = Some(hand_idx);
                let piece_type = hand.take_selected().unwrap();
                let effective_type = if piece_type == PieceType::Pawn {
                    modifiers.pawn_upgrade().unwrap_or(piece_type)
                } else {
                    piece_type
                };

                board.set(pos, Some(TileContent::Friendly(piece_type)));
                let captures = board.calculate_captures(pos, effective_type);

                let mut turn_score: i64;

                if let Some(&(cap_pos, cap_type)) = captures.first() {
                    board.set(pos, None);
                    board.set(cap_pos, Some(TileContent::Friendly(piece_type)));
                    deck.add(cap_type);

                    let base = 10.0;
                    let modifier_mult = modifiers.total_multiplier_for_capture(piece_type, 1);
                    turn_score = (base * progress.multiplier * modifier_mult) as i64;

                    // Variant A: combo chain
                    if variant == Variant::A {
                        combo_chain += 1;
                        let combo_mult = 1.0 + (combo_chain as f64 - 1.0) * 0.5;
                        turn_score = (turn_score as f64 * combo_mult) as i64;
                        if combo_chain > max_combo { max_combo = combo_chain; }
                        println!("  PLACE {:?} -> capture {:?} at [{},{}] score=+{} (combo x{})",
                            piece_type, cap_type, cap_pos.col, cap_pos.row, turn_score, combo_chain);
                    } else {
                        println!("  PLACE {:?} -> capture {:?} at [{},{}] score=+{}",
                            piece_type, cap_type, cap_pos.col, cap_pos.row, turn_score);
                    }

                    // Variant E: capture scaling
                    if variant == Variant::E {
                        wave_captures += 1;
                        let scale = 0.5 + wave_captures as f64 * 0.25;
                        turn_score = (turn_score as f64 * scale) as i64;
                        println!("    (capture #{} in wave, scale x{:.2}, adjusted={})", wave_captures, scale, turn_score);
                    }

                    total_captures += 1;
                } else {
                    turn_score = 0;
                    // Variant A: no capture breaks combo
                    if variant == Variant::A && combo_chain > 0 {
                        println!("  PLACE {:?} at [{},{}] — no capture, COMBO BROKEN (was x{})",
                            piece_type, pos.col, pos.row, combo_chain);
                        combo_chain = 0;
                    } else {
                        println!("  PLACE {:?} at [{},{}] — no capture", piece_type, pos.col, pos.row);
                    }
                }

                // Variant D: placement cost
                if variant == Variant::D {
                    turn_score -= 10;
                    println!("    (placement cost: -10, net={})", turn_score);
                }

                total_score += turn_score;
                progress.score = total_score.max(0) as u64;
                progress.turn += 1;
                turns_used += 1;

                if deck.cards.is_empty() { deck.reshuffle(&mut progress.discard_pile); }
                hand.fill_from_deck(&mut deck);
            }
            Action::Move(from, to) => {
                let piece_type = match board.get(from) {
                    Some(TileContent::Friendly(pt)) => pt,
                    _ => continue,
                };
                board.set(from, None);
                let captured = if let Some(TileContent::Enemy(et)) = board.get(to) { Some(et) } else { None };
                board.set(to, Some(TileContent::Friendly(piece_type)));

                let mut turn_score: i64 = 0;
                if let Some(cap_type) = captured {
                    deck.add(cap_type);
                    let modifier_mult = modifiers.total_multiplier_for_capture(piece_type, 1);
                    turn_score = (10.0 * progress.multiplier * modifier_mult) as i64;

                    if variant == Variant::A {
                        combo_chain += 1;
                        let combo_mult = 1.0 + (combo_chain as f64 - 1.0) * 0.5;
                        turn_score = (turn_score as f64 * combo_mult) as i64;
                        if combo_chain > max_combo { max_combo = combo_chain; }
                    }
                    if variant == Variant::E {
                        wave_captures += 1;
                        let scale = 0.5 + wave_captures as f64 * 0.25;
                        turn_score = (turn_score as f64 * scale) as i64;
                    }

                    println!("  MOVE {:?} [{},{}]->[{},{}] capture {:?} score=+{}",
                        piece_type, from.col, from.row, to.col, to.row, cap_type, turn_score);
                    total_captures += 1;
                } else {
                    if variant == Variant::A && combo_chain > 0 {
                        println!("  MOVE {:?} [{},{}]->[{},{}] — COMBO BROKEN (was x{})",
                            piece_type, from.col, from.row, to.col, to.row, combo_chain);
                        combo_chain = 0;
                    } else {
                        println!("  MOVE {:?} [{},{}]->[{},{}]",
                            piece_type, from.col, from.row, to.col, to.row);
                    }
                }

                total_score += turn_score;
                progress.score = total_score.max(0) as u64;
                progress.turn += 1;
                turns_used += 1;

                if deck.cards.is_empty() { deck.reshuffle(&mut progress.discard_pile); }
                hand.fill_from_deck(&mut deck);
            }
            Action::None => {
                println!("  NO VALID ACTION — skipping turn");
                progress.turn += 1;
                turns_used += 1;
                if variant == Variant::A { combo_chain = 0; }
            }
        }

        // Enemy turn
        if let Some((from, to, captured)) = execute_enemy_turn(&mut board, &mut enemy_turn_index, stage) {
            let et = if let Some(TileContent::Enemy(t)) = board.get(to) { t } else { PieceType::Pawn };
            if let Some(ft) = captured {
                println!("  ENEMY {:?} [{},{}]->[{},{}] CAPTURES {:?}!",
                    et, from.col, from.row, to.col, to.row, ft);
                total_losses += 1;
                tension_moments += 1;
            } else {
                // Check if enemy is now threatening a friendly piece
                let threats = board.calculate_enemy_captures(to, et);
                if !threats.is_empty() {
                    println!("  ENEMY {:?} [{},{}]->[{},{}] (threatening {:?}!)",
                        et, from.col, from.row, to.col, to.row, threats[0].1);
                    tension_moments += 1;
                }
            }
        }

        // Check remaining turns — tension if low
        let remaining = progress.max_turns.saturating_sub(progress.turn);
        if remaining <= 2 && board.enemy_count() > 0 {
            tension_moments += 1;
        }

        // Check end conditions
        if board.enemy_count() == 0 {
            waves_cleared += 1;

            // Variant B: check score threshold
            if variant == Variant::B {
                let threshold = progress.wave as i64 * 30;
                if progress.wave_score < threshold as u64 {
                    println!("\n  WAVE {} — Score {} < threshold {} — FAILED!", progress.wave, progress.wave_score, threshold);
                    game_over = true;
                    continue;
                }
                println!("  WAVE {} — Score {} >= threshold {} — PASSED!", progress.wave, progress.wave_score, threshold);
            }

            if progress.wave >= 5 {
                println!("\n  ALL 5 WAVES CLEARED!");
                game_over = true;
            } else {
                // Select best modifier
                let choices = generate_modifier_choices();
                let best = choices.iter().enumerate().max_by_key(|(_, m)| {
                    match &m.kind {
                        ModifierKind::PieceMultiplier { multiplier, .. } => (*multiplier * 100.0) as i32,
                        ModifierKind::ComboMultiplier { multiplier, .. } => (*multiplier * 100.0) as i32,
                        ModifierKind::BonusTurn { turns, .. } => *turns as i32 * 50,
                        ModifierKind::PawnUpgrade { .. } => 80,
                    }
                }).map(|(i, _)| i).unwrap_or(0);

                let chosen = choices[best].clone();
                match &chosen.kind {
                    ModifierKind::PieceMultiplier { multiplier, .. } => progress.multiplier *= multiplier,
                    ModifierKind::ComboMultiplier { multiplier, .. } => progress.multiplier *= multiplier,
                    _ => {}
                }
                modifiers.modifiers.push(chosen.clone());
                println!("\n  WAVE {} CLEAR — chose modifier: {} (multi now x{:.1})",
                    progress.wave, chosen.name, progress.multiplier);

                // Start next wave
                progress.wave += 1;
                progress.turn = 0;
                progress.wave_score = 0;
                wave_captures = 0;
                reinforcement_timer = 0;
                let config = wave_config(progress.wave);
                progress.max_turns = config.max_turns;
                board.clear();
                spawn_enemies(&mut board, config.enemy_count, progress.wave);
                if deck.cards.is_empty() { deck.reshuffle(&mut progress.discard_pile); }
                hand.fill_from_deck(&mut deck);
                enemy_turn_index = EnemyTurnIndex::default();

                println!("  WAVE {} START — {} enemies, {} turns\n",
                    progress.wave, config.enemy_count, config.max_turns);
            }
        } else if progress.turn >= progress.max_turns {
            println!("\n  TURN LIMIT REACHED — GAME OVER");
            game_over = true;
        }
    }

    // Print report
    println!();
    println!("{}", "=".repeat(50));
    println!("  VARIANT {:?} PLAYTEST REPORT", variant);
    println!("{}", "=".repeat(50));
    println!("Final Score:      {}", total_score);
    println!("Waves Cleared:    {}/5", waves_cleared);
    println!("Total Captures:   {}", total_captures);
    println!("Pieces Lost:      {}", total_losses);
    println!("Turns Used:       {}", turns_used);
    println!("Max Combo:        {}", max_combo);
    println!("Tension Moments:  {}", tension_moments);
    println!("Multiplier:       x{:.1}", progress.multiplier);
    println!("{}", "=".repeat(50));
}

// --- AI Player ---

#[derive(Debug)]
enum Action {
    Place(usize, BoardPos),   // hand_index, position
    Move(BoardPos, BoardPos), // from, to
    None,
}

fn find_best_action(board: &BoardState, hand: &Hand, modifiers: &ActiveModifiers) -> Action {
    let mut best_score = i32::MIN;
    let mut best_action = Action::None;

    // Option 1: Place from hand
    for (hi, card) in hand.cards.iter().enumerate() {
        let Some(piece_type) = card else { continue };
        let effective = if *piece_type == PieceType::Pawn {
            modifiers.pawn_upgrade().unwrap_or(*piece_type)
        } else {
            *piece_type
        };

        for row in 0..5 {
            for col in 0..5 {
                let pos = BoardPos::new(col, row);
                if !board.is_empty(pos) { continue; }

                // Temporarily place to evaluate
                let mut test_board = board.clone();
                test_board.set(pos, Some(TileContent::Friendly(*piece_type)));
                let captures = test_board.calculate_captures(pos, effective);

                let mut score = 0i32;
                if let Some(&(_, cap_type)) = captures.first() {
                    score += 100 + cap_type.value() * 20; // capture value
                }
                // Prefer center positions
                score += (4 - (col - 2).abs() - (row - 2).abs()) * 3;
                // Prefer placing stronger pieces
                score += piece_type.value() * 2;

                if score > best_score {
                    best_score = score;
                    best_action = Action::Place(hi, pos);
                }
            }
        }
    }

    // Option 2: Move existing piece
    let friendlies = board.friendly_positions();
    for (fpos, ftype) in &friendlies {
        let moves = board.valid_moves_for_friendly(*fpos, *ftype);
        for dest in &moves {
            let mut score = 0i32;
            if let Some(TileContent::Enemy(et)) = board.get(*dest) {
                score += 100 + et.value() * 20;
            }
            // Moving toward enemies
            let enemies = board.enemy_positions();
            if let Some(closest) = enemies.iter().map(|(ep, _)| {
                (dest.col - ep.col).abs() + (dest.row - ep.row).abs()
            }).min() {
                score += (8 - closest) * 5;
            }

            if score > best_score {
                best_score = score;
                best_action = Action::Move(*fpos, *dest);
            }
        }
    }

    best_action
}

