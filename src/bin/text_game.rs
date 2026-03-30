//! Text-based Chess Balatro for AI agent playtesting.
//!
//! Run: cargo run --bin text_game
//!
//! Protocol:
//!   Each turn prints board state, then waits for command on stdin.
//!
//! Commands:
//!   place <hand_index> <col> <row>                  — place card from hand
//!   move <from_col> <from_row> <to_col> <to_row>    — move existing piece
//!   select <index>                                   — choose modifier (0/1/2)
//!   quit                                             — exit
//!
//! Pieces: P=Pawn N=Knight B=Bishop R=Rook Q=Queen (uppercase=friendly, lowercase=enemy)
//! Coordinates: col 0-4 (left-right), row 0-4 (bottom-top)

use std::io::{self, BufRead, Write};
use chess_balatro::game::*;

#[derive(Debug, PartialEq)]
enum Phase {
    PlayerInput,
    ModifierSelect,
    GameOver,
}

fn main() {
    let mut board = BoardState::default();
    let mut deck = Deck::default();
    let mut hand = Hand::new();
    let mut progress = GameProgress::default();
    let mut modifiers = ActiveModifiers::default();
    let mut enemy_turn_index = EnemyTurnIndex::default();
    let mut modifier_choices: Vec<Modifier> = Vec::new();
    let mut phase = Phase::PlayerInput;

    // Start wave 1
    let config = wave_config(progress.wave);
    progress.max_turns = config.max_turns;
    spawn_enemies(&mut board, config.enemy_count, progress.wave);
    hand.fill_from_deck(&mut deck);

    let stdin = io::stdin();
    let mut stdout = io::stdout();

    loop {
        print_state(&board, &hand, &progress, &modifiers, &deck, &phase, &modifier_choices);
        stdout.flush().unwrap();

        if phase == Phase::GameOver {
            println!("EVENT:GAME_OVER score={}", progress.score);
            break;
        }

        print!("> ");
        stdout.flush().unwrap();

        let mut input = String::new();
        if stdin.lock().read_line(&mut input).unwrap() == 0 {
            break;
        }
        let input = input.trim();
        if input == "quit" {
            println!("EVENT:QUIT");
            break;
        }

        match &phase {
            Phase::PlayerInput => {
                let parts: Vec<&str> = input.split_whitespace().collect();
                match parts.first().copied() {
                    Some("place") => {
                        if parts.len() != 4 {
                            println!("EVENT:ERROR msg=\"Usage: place <hand_index> <col> <row>\"");
                            continue;
                        }
                        let (Ok(hi), Ok(col), Ok(row)) = (
                            parts[1].parse::<usize>(),
                            parts[2].parse::<i32>(),
                            parts[3].parse::<i32>(),
                        ) else {
                            println!("EVENT:ERROR msg=\"Invalid numbers\"");
                            continue;
                        };

                        let pos = BoardPos::new(col, row);
                        if !pos.is_valid() {
                            println!("EVENT:ERROR msg=\"Out of bounds\"");
                            continue;
                        }
                        if !board.is_empty(pos) {
                            println!("EVENT:ERROR msg=\"Position occupied\"");
                            continue;
                        }
                        if hi >= 3 || hand.cards[hi].is_none() {
                            println!("EVENT:ERROR msg=\"Invalid hand card\"");
                            continue;
                        }

                        hand.selected = Some(hi);
                        let piece_type = hand.take_selected().unwrap();

                        let effective_type = if piece_type == PieceType::Pawn {
                            modifiers.pawn_upgrade().unwrap_or(piece_type)
                        } else {
                            piece_type
                        };

                        board.set(pos, Some(TileContent::Friendly(piece_type)));
                        let captures = board.calculate_captures(pos, effective_type);

                        if let Some(&(cap_pos, cap_type)) = captures.first() {
                            board.set(pos, None);
                            board.set(cap_pos, Some(TileContent::Friendly(piece_type)));
                            deck.add(cap_type);
                            let modifier_mult = modifiers.total_multiplier_for_capture(piece_type, 1);
                            let total_score = (10.0 * progress.multiplier * modifier_mult) as u64;
                            progress.score += total_score;
                            progress.wave_score += total_score;
                            println!("EVENT:PLACE piece={:?} final=[{},{}] captured={:?} score=+{}",
                                piece_type, cap_pos.col, cap_pos.row, cap_type, total_score);
                        } else {
                            println!("EVENT:PLACE piece={:?} at=[{},{}] captured=none score=+0",
                                piece_type, pos.col, pos.row);
                        }

                        progress.turn += 1;
                        let bonus = modifiers.bonus_turns_for_capture(piece_type);
                        if bonus > 0 { progress.max_turns += bonus; }

                        if deck.cards.is_empty() { deck.reshuffle(&mut progress.discard_pile); }
                        hand.fill_from_deck(&mut deck);

                        do_enemy_turn(&mut board, &mut enemy_turn_index);
                        phase = check_end(&board, &mut progress, &mut modifier_choices);
                    }
                    Some("move") => {
                        if parts.len() != 5 {
                            println!("EVENT:ERROR msg=\"Usage: move <from_col> <from_row> <to_col> <to_row>\"");
                            continue;
                        }
                        let (Ok(fc), Ok(fr), Ok(tc), Ok(tr)) = (
                            parts[1].parse::<i32>(), parts[2].parse::<i32>(),
                            parts[3].parse::<i32>(), parts[4].parse::<i32>(),
                        ) else {
                            println!("EVENT:ERROR msg=\"Invalid numbers\"");
                            continue;
                        };

                        let from = BoardPos::new(fc, fr);
                        let to = BoardPos::new(tc, tr);

                        let Some(TileContent::Friendly(piece_type)) = board.get(from) else {
                            println!("EVENT:ERROR msg=\"No friendly piece at [{},{}]\"", fc, fr);
                            continue;
                        };

                        let valid = board.valid_moves_for_friendly(from, piece_type);
                        if !valid.contains(&to) {
                            println!("EVENT:ERROR msg=\"Invalid move for {:?}\"", piece_type);
                            continue;
                        }

                        board.set(from, None);
                        let captured = if let Some(TileContent::Enemy(et)) = board.get(to) {
                            Some(et)
                        } else {
                            None
                        };
                        board.set(to, Some(TileContent::Friendly(piece_type)));

                        if let Some(cap_type) = captured {
                            deck.add(cap_type);
                            let modifier_mult = modifiers.total_multiplier_for_capture(piece_type, 1);
                            let total_score = (10.0 * progress.multiplier * modifier_mult) as u64;
                            progress.score += total_score;
                            progress.wave_score += total_score;
                            println!("EVENT:MOVE piece={:?} from=[{},{}] to=[{},{}] captured={:?} score=+{}",
                                piece_type, fc, fr, tc, tr, cap_type, total_score);
                        } else {
                            println!("EVENT:MOVE piece={:?} from=[{},{}] to=[{},{}] captured=none score=+0",
                                piece_type, fc, fr, tc, tr);
                        }

                        progress.turn += 1;
                        if deck.cards.is_empty() { deck.reshuffle(&mut progress.discard_pile); }
                        hand.fill_from_deck(&mut deck);

                        do_enemy_turn(&mut board, &mut enemy_turn_index);
                        phase = check_end(&board, &mut progress, &mut modifier_choices);
                    }
                    _ => {
                        println!("EVENT:ERROR msg=\"Unknown command. Use: place, move, quit\"");
                    }
                }
            }
            Phase::ModifierSelect => {
                let parts: Vec<&str> = input.split_whitespace().collect();
                if parts.first().copied() != Some("select") || parts.len() != 2 {
                    println!("EVENT:ERROR msg=\"Usage: select <0|1|2>\"");
                    continue;
                }
                let Ok(idx) = parts[1].parse::<usize>() else {
                    println!("EVENT:ERROR msg=\"Invalid index\"");
                    continue;
                };
                if idx >= modifier_choices.len() {
                    println!("EVENT:ERROR msg=\"Index out of range\"");
                    continue;
                }

                let chosen = modifier_choices[idx].clone();
                match &chosen.kind {
                    ModifierKind::PieceMultiplier { multiplier, .. } => {
                        progress.multiplier *= multiplier;
                    }
                    ModifierKind::ComboMultiplier { multiplier, .. } => {
                        progress.multiplier *= multiplier;
                    }
                    _ => {}
                }
                modifiers.modifiers.push(chosen.clone());
                println!("EVENT:MODIFIER_SELECTED name=\"{}\"", chosen.name);

                // Next wave
                progress.wave += 1;
                if progress.wave > 5 {
                    phase = Phase::GameOver;
                } else {
                    progress.turn = 0;
                    progress.wave_score = 0;
                    let config = wave_config(progress.wave);
                    progress.max_turns = config.max_turns;
                    board.clear();
                    spawn_enemies(&mut board, config.enemy_count, progress.wave);
                    if deck.cards.is_empty() { deck.reshuffle(&mut progress.discard_pile); }
                    hand.fill_from_deck(&mut deck);
                    enemy_turn_index = EnemyTurnIndex::default();
                    phase = Phase::PlayerInput;
                }
            }
            Phase::GameOver => break,
        }
    }
}

fn print_state(
    board: &BoardState,
    hand: &Hand,
    progress: &GameProgress,
    modifiers: &ActiveModifiers,
    deck: &Deck,
    phase: &Phase,
    modifier_choices: &[Modifier],
) {
    println!();
    println!("=== WAVE {}/5 | SCORE: {} | MULTI: x{:.1} | TURNS: {}/{} | DECK: {} ===",
        progress.wave, progress.score, progress.multiplier,
        progress.max_turns.saturating_sub(progress.turn), progress.max_turns,
        deck.cards.len());

    println!("BOARD:");
    println!("  0 1 2 3 4");
    for row in (0..5).rev() {
        print!("{} ", row);
        for col in 0..5 {
            let pos = BoardPos::new(col, row);
            match board.get(pos) {
                Some(TileContent::Friendly(pt)) => print!("{} ", friendly_char(pt)),
                Some(TileContent::Enemy(pt)) => print!("{} ", enemy_char(pt)),
                None => print!(". "),
            }
        }
        println!();
    }

    // Hand
    print!("HAND:");
    for (i, card) in hand.cards.iter().enumerate() {
        if let Some(pt) = card {
            print!(" [{}]{:?}", i, pt);
        } else {
            print!(" [{}]empty", i);
        }
    }
    println!();

    // Active modifiers
    if !modifiers.modifiers.is_empty() {
        print!("MODIFIERS:");
        for m in &modifiers.modifiers {
            print!(" [{}]", m.name);
        }
        println!();
    }

    // Modifier selection choices
    if *phase == Phase::ModifierSelect && !modifier_choices.is_empty() {
        println!("CHOOSE MODIFIER:");
        for (i, m) in modifier_choices.iter().enumerate() {
            println!("  [{}] {} - {}", i, m.name, m.description);
        }
    }

    // Friendly pieces with valid moves
    let friendlies = board.friendly_positions();
    if !friendlies.is_empty() {
        println!("MOVABLE PIECES:");
        for (pos, pt) in &friendlies {
            let moves = board.valid_moves_for_friendly(*pos, *pt);
            if !moves.is_empty() {
                let move_strs: Vec<String> = moves.iter()
                    .map(|m| {
                        if matches!(board.get(*m), Some(TileContent::Enemy(_))) {
                            format!("{},{}*", m.col, m.row) // * = capture
                        } else {
                            format!("{},{}", m.col, m.row)
                        }
                    })
                    .collect();
                println!("  {:?}@[{},{}] -> {}", pt, pos.col, pos.row, move_strs.join(" "));
            }
        }
    }

    // Empty squares for placement
    let mut empties = Vec::new();
    for row in 0..5 {
        for col in 0..5 {
            if board.is_empty(BoardPos::new(col, row)) {
                empties.push(format!("{},{}", col, row));
            }
        }
    }
    println!("EMPTY: {}", empties.join(" "));
    println!("PHASE: {:?}", phase);
}

fn friendly_char(pt: PieceType) -> char {
    match pt { PieceType::Pawn=>'P', PieceType::Knight=>'N', PieceType::Bishop=>'B', PieceType::Rook=>'R', PieceType::Queen=>'Q' }
}

fn enemy_char(pt: PieceType) -> char {
    match pt { PieceType::Pawn=>'p', PieceType::Knight=>'n', PieceType::Bishop=>'b', PieceType::Rook=>'r', PieceType::Queen=>'q' }
}

fn do_enemy_turn(board: &mut BoardState, turn_index: &mut EnemyTurnIndex) {
    if let Some((from, to, captured)) = execute_enemy_turn(board, turn_index, 1) {
        let enemy_type = if let Some(TileContent::Enemy(et)) = board.get(to) { et } else { PieceType::Pawn };
        if let Some(ft) = captured {
            println!("EVENT:ENEMY_CAPTURE enemy={:?} from=[{},{}] to=[{},{}] captured={:?}",
                enemy_type, from.col, from.row, to.col, to.row, ft);
        } else {
            println!("EVENT:ENEMY_MOVE enemy={:?} from=[{},{}] to=[{},{}]",
                enemy_type, from.col, from.row, to.col, to.row);
        }
    } else {
        println!("EVENT:ENEMY_SKIP");
    }
}

fn check_end(
    board: &BoardState,
    progress: &mut GameProgress,
    modifier_choices: &mut Vec<Modifier>,
) -> Phase {
    if board.enemy_count() == 0 {
        if progress.wave >= 5 {
            println!("EVENT:ALL_WAVES_CLEARED");
            return Phase::GameOver;
        }
        println!("EVENT:WAVE_CLEAR wave={}", progress.wave);
        *modifier_choices = generate_modifier_choices();
        return Phase::ModifierSelect;
    }
    if progress.turn >= progress.max_turns {
        println!("EVENT:TURN_LIMIT_REACHED");
        return Phase::GameOver;
    }
    Phase::PlayerInput
}
