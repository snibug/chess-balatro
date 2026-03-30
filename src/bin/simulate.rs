//! Mass simulation with configurable parameters.
//! Runs AI games with different settings and outputs comparison table.
//! Usage: cargo run --bin simulate

use chess_balatro::game::*;

#[derive(Debug, Clone)]
struct GameConfig {
    name: String,
    variant: Variant,

    // Board
    board_size: i32,       // 5 default

    // Waves
    wave_count: u32,       // 5 default
    base_enemies: usize,   // wave 1 enemy count
    enemy_growth: usize,   // +N enemies per wave
    base_turns: u32,       // wave 1 turn limit
    turn_shrink: u32,      // -N turns per wave

    // Deck
    hand_size: usize,      // 3 default
    start_pawns: usize,
    start_knights: usize,
    start_bishops: usize,
    start_rooks: usize,
    start_queens: usize,

    // Scoring
    base_capture_score: i64,
    captures_per_placement: usize,  // 1 = one capture per action

    // Variant A: Combo
    combo_bonus_per_chain: f64,     // +0.5 per chain level default
    combo_break_penalty: i64,       // points lost when combo breaks

    // Variant B: Wave threshold
    wave_threshold_base: i64,       // wave 1 threshold
    wave_threshold_growth: i64,     // +N per wave

    // Variant C: Reinforcements
    reinforcement_interval: u32,    // every N turns
    reinforcement_count: usize,     // how many spawn

    // Variant D: Placement cost
    placement_cost: i64,            // points per placement
    placement_cost_scaling: bool,   // cost scales with wave?

    // Variant E: Capture scaling
    first_capture_scale: f64,       // 1st capture multiplier
    capture_scale_growth: f64,      // +N per subsequent capture

    // Enemy behavior
    enemy_moves_per_turn: u32,      // how many enemies move per player turn
    enemy_double_move_chance: f64,  // chance an enemy moves twice (0.0-1.0)
    enemy_aggression: f64,          // multiplier on capture score in AI (higher = more aggressive)
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            name: "default".into(),
            variant: Variant::Base,
            board_size: 5,
            wave_count: 5,
            base_enemies: 4,
            enemy_growth: 1,
            base_turns: 8,
            turn_shrink: 0,
            hand_size: 3,
            start_pawns: 5,
            start_knights: 3,
            start_bishops: 3,
            start_rooks: 2,
            start_queens: 2,
            base_capture_score: 10,
            captures_per_placement: 1,
            combo_bonus_per_chain: 0.5,
            combo_break_penalty: 0,
            wave_threshold_base: 20,
            wave_threshold_growth: 15,
            reinforcement_interval: 3,
            reinforcement_count: 1,
            placement_cost: 10,
            placement_cost_scaling: false,
            first_capture_scale: 0.5,
            capture_scale_growth: 0.25,
            enemy_moves_per_turn: 1,
            enemy_double_move_chance: 0.0,
            enemy_aggression: 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Variant { Base, A, B, C, D, E }

#[derive(Debug, Default)]
struct SimResult {
    score: i64,
    waves_cleared: u32,
    captures: u32,
    losses: u32,
    turns: u32,
    max_combo: u32,
    tension: u32,
    game_over_reason: String,
}

fn simulate(cfg: &GameConfig) -> SimResult {
    let mut r = SimResult::default();
    let mut board = BoardState::default();

    // Build custom deck
    let mut deck_cards = Vec::new();
    for _ in 0..cfg.start_pawns { deck_cards.push(PieceType::Pawn); }
    for _ in 0..cfg.start_knights { deck_cards.push(PieceType::Knight); }
    for _ in 0..cfg.start_bishops { deck_cards.push(PieceType::Bishop); }
    for _ in 0..cfg.start_rooks { deck_cards.push(PieceType::Rook); }
    for _ in 0..cfg.start_queens { deck_cards.push(PieceType::Queen); }
    use rand::seq::SliceRandom;
    deck_cards.shuffle(&mut rand::rng());

    let mut deck = Deck { cards: deck_cards };
    let mut hand = Hand::new();
    let mut progress = GameProgress::default();
    let mut modifiers = ActiveModifiers::default();
    let mut eti = EnemyTurnIndex::default();

    let mut combo = 0u32;
    let mut wave_captures = 0u32;
    let mut reinforcement_timer = 0u32;

    let enemies_for_wave = |w: u32| -> usize {
        cfg.base_enemies + (w.saturating_sub(1) as usize) * cfg.enemy_growth
    };
    let turns_for_wave = |w: u32| -> u32 {
        cfg.base_turns.saturating_sub((w.saturating_sub(1)) * cfg.turn_shrink)
    };

    progress.max_turns = turns_for_wave(1);
    spawn_enemies(&mut board, enemies_for_wave(1), 1);
    hand.fill_from_deck(&mut deck);

    'game: loop {
        // Variant C: reinforcements
        if cfg.variant == Variant::C && cfg.reinforcement_interval > 0 {
            reinforcement_timer += 1;
            if reinforcement_timer % cfg.reinforcement_interval == 0 && board.enemy_count() > 0 {
                spawn_enemies(&mut board, cfg.reinforcement_count, progress.wave);
            }
        }

        // AI action
        let action = find_best_action(&board, &hand, &modifiers);
        let mut turn_score: i64 = 0;
        let mut captured_this_turn = false;

        match action {
            Action::Place(hi, pos) => {
                hand.selected = Some(hi);
                let pt = hand.take_selected().unwrap();
                let eff = if pt == PieceType::Pawn { modifiers.pawn_upgrade().unwrap_or(pt) } else { pt };

                board.set(pos, Some(TileContent::Friendly(pt)));
                let caps = board.calculate_captures(pos, eff);

                if let Some(&(cp, ct)) = caps.first() {
                    board.set(pos, None);
                    board.set(cp, Some(TileContent::Friendly(pt)));
                    deck.add(ct);
                    let mm = modifiers.total_multiplier_for_capture(pt, 1);
                    turn_score = (cfg.base_capture_score as f64 * progress.multiplier * mm) as i64;
                    r.captures += 1;
                    captured_this_turn = true;
                    wave_captures += 1;
                }

                // Variant D: placement cost
                if cfg.variant == Variant::D {
                    let cost = if cfg.placement_cost_scaling {
                        cfg.placement_cost * progress.wave as i64
                    } else {
                        cfg.placement_cost
                    };
                    turn_score -= cost;
                }

                progress.turn += 1;
                r.turns += 1;
                if deck.cards.is_empty() { deck.reshuffle(&mut progress.discard_pile); }
                hand.fill_from_deck(&mut deck);
            }
            Action::Move(from, to) => {
                let pt = match board.get(from) { Some(TileContent::Friendly(p)) => p, _ => { break; } };
                board.set(from, None);
                if let Some(TileContent::Enemy(ct)) = board.get(to) {
                    deck.add(ct);
                    let mm = modifiers.total_multiplier_for_capture(pt, 1);
                    turn_score = (cfg.base_capture_score as f64 * progress.multiplier * mm) as i64;
                    r.captures += 1;
                    captured_this_turn = true;
                    wave_captures += 1;
                }
                board.set(to, Some(TileContent::Friendly(pt)));
                progress.turn += 1;
                r.turns += 1;
                if deck.cards.is_empty() { deck.reshuffle(&mut progress.discard_pile); }
                hand.fill_from_deck(&mut deck);
            }
            Action::None => {
                progress.turn += 1;
                r.turns += 1;
            }
        }

        // Variant A: combo
        if cfg.variant == Variant::A {
            if captured_this_turn {
                combo += 1;
                let cm = 1.0 + (combo as f64 - 1.0) * cfg.combo_bonus_per_chain;
                turn_score = (turn_score as f64 * cm) as i64;
                if combo > r.max_combo { r.max_combo = combo; }
            } else {
                if combo > 0 { turn_score -= cfg.combo_break_penalty; }
                combo = 0;
            }
        }

        // Variant E: capture scaling
        if cfg.variant == Variant::E && captured_this_turn {
            let scale = cfg.first_capture_scale + wave_captures as f64 * cfg.capture_scale_growth;
            turn_score = (turn_score as f64 * scale) as i64;
        }

        r.score += turn_score;
        progress.score = r.score.max(0) as u64;
        progress.wave_score += turn_score.max(0) as u64;

        // Enemy turns
        for _ in 0..cfg.enemy_moves_per_turn {
            if let Some((_, to, captured)) = execute_enemy_turn(&mut board, &mut eti, stage) {
                if captured.is_some() {
                    r.losses += 1;
                    r.tension += 1;
                } else {
                    let et = if let Some(TileContent::Enemy(t)) = board.get(to) { t } else { PieceType::Pawn };
                    if !board.calculate_enemy_captures(to, et).is_empty() {
                        r.tension += 1;
                    }
                }
                // Double move chance
                if cfg.enemy_double_move_chance > 0.0 {
                    let roll: f64 = rand::random();
                    if roll < cfg.enemy_double_move_chance {
                        if let Some((_, to2, cap2)) = execute_enemy_turn(&mut board, &mut eti, stage) {
                            if cap2.is_some() { r.losses += 1; r.tension += 1; }
                        }
                    }
                }
            }
        }

        let remaining = progress.max_turns.saturating_sub(progress.turn);
        if remaining <= 2 && board.enemy_count() > 0 { r.tension += 1; }

        // Wave end check
        if board.enemy_count() == 0 {
            r.waves_cleared += 1;

            // Variant B: threshold
            if cfg.variant == Variant::B {
                let threshold = cfg.wave_threshold_base + cfg.wave_threshold_growth * (progress.wave as i64 - 1);
                if (progress.wave_score as i64) < threshold {
                    r.game_over_reason = format!("threshold_fail({}/<{})", progress.wave_score, threshold);
                    break;
                }
            }

            if progress.wave >= cfg.wave_count {
                r.game_over_reason = "victory".into();
                break;
            }

            // Pick modifier
            let choices = generate_modifier_choices();
            if let Some(chosen) = choices.first() {
                match &chosen.kind {
                    ModifierKind::PieceMultiplier { multiplier, .. } => progress.multiplier *= multiplier,
                    ModifierKind::ComboMultiplier { multiplier, .. } => progress.multiplier *= multiplier,
                    _ => {}
                }
                modifiers.modifiers.push(chosen.clone());
            }

            progress.wave += 1;
            progress.turn = 0;
            progress.wave_score = 0;
            wave_captures = 0;
            reinforcement_timer = 0;
            board.clear();
            spawn_enemies(&mut board, enemies_for_wave(progress.wave), progress.wave);
            progress.max_turns = turns_for_wave(progress.wave);
            if deck.cards.is_empty() { deck.reshuffle(&mut progress.discard_pile); }
            hand.fill_from_deck(&mut deck);
            eti = EnemyTurnIndex::default();
        } else if progress.turn >= progress.max_turns {
            r.game_over_reason = "turn_limit".into();
            break;
        }
    }

    r
}

fn main() {
    let configs = build_all_configs();

    println!("{:<40} {:>8} {:>5} {:>5} {:>5} {:>5} {:>7} {:<20}",
        "Config", "Score", "Waves", "Caps", "Lost", "Turns", "Tension", "EndReason");
    println!("{}", "-".repeat(105));

    for cfg in &configs {
        // Run 3 times and average (randomness in spawns)
        let mut results: Vec<SimResult> = (0..3).map(|_| simulate(cfg)).collect();
        let avg_score: i64 = results.iter().map(|r| r.score).sum::<i64>() / 3;
        let avg_waves: u32 = results.iter().map(|r| r.waves_cleared).sum::<u32>() / 3;
        let avg_caps: u32 = results.iter().map(|r| r.captures).sum::<u32>() / 3;
        let avg_lost: u32 = results.iter().map(|r| r.losses).sum::<u32>() / 3;
        let avg_turns: u32 = results.iter().map(|r| r.turns).sum::<u32>() / 3;
        let avg_tension: u32 = results.iter().map(|r| r.tension).sum::<u32>() / 3;
        let end = &results[0].game_over_reason;

        println!("{:<40} {:>8} {:>5} {:>5} {:>5} {:>5} {:>7} {:<20}",
            cfg.name, avg_score, avg_waves, avg_caps, avg_lost, avg_turns, avg_tension, end);
    }
}

fn build_all_configs() -> Vec<GameConfig> {
    let mut configs = Vec::new();
    let d = GameConfig::default();

    // === BASELINE ===
    configs.push(GameConfig { name: "BASE: default".into(), ..d.clone() });

    // === VARIANT A: Combo ===
    configs.push(GameConfig { name: "A: combo +0.3/chain".into(), variant: Variant::A, combo_bonus_per_chain: 0.3, ..d.clone() });
    configs.push(GameConfig { name: "A: combo +0.5/chain".into(), variant: Variant::A, combo_bonus_per_chain: 0.5, ..d.clone() });
    configs.push(GameConfig { name: "A: combo +1.0/chain".into(), variant: Variant::A, combo_bonus_per_chain: 1.0, ..d.clone() });
    configs.push(GameConfig { name: "A: combo +0.5 break=-50".into(), variant: Variant::A, combo_bonus_per_chain: 0.5, combo_break_penalty: 50, ..d.clone() });
    configs.push(GameConfig { name: "A: combo +0.5 break=-200".into(), variant: Variant::A, combo_bonus_per_chain: 0.5, combo_break_penalty: 200, ..d.clone() });

    // === VARIANT B: Wave threshold ===
    configs.push(GameConfig { name: "B: thresh 10+5/wave".into(), variant: Variant::B, wave_threshold_base: 10, wave_threshold_growth: 5, ..d.clone() });
    configs.push(GameConfig { name: "B: thresh 20+15/wave".into(), variant: Variant::B, wave_threshold_base: 20, wave_threshold_growth: 15, ..d.clone() });
    configs.push(GameConfig { name: "B: thresh 30+20/wave".into(), variant: Variant::B, wave_threshold_base: 30, wave_threshold_growth: 20, ..d.clone() });
    configs.push(GameConfig { name: "B: thresh 15+10/wave, +turns".into(), variant: Variant::B, wave_threshold_base: 15, wave_threshold_growth: 10, base_turns: 10, ..d.clone() });

    // === VARIANT C: Reinforcements ===
    configs.push(GameConfig { name: "C: reinforce every 2 turns".into(), variant: Variant::C, reinforcement_interval: 2, ..d.clone() });
    configs.push(GameConfig { name: "C: reinforce every 3 turns".into(), variant: Variant::C, reinforcement_interval: 3, ..d.clone() });
    configs.push(GameConfig { name: "C: reinforce every 4 turns".into(), variant: Variant::C, reinforcement_interval: 4, ..d.clone() });
    configs.push(GameConfig { name: "C: reinforce 2x every 3".into(), variant: Variant::C, reinforcement_interval: 3, reinforcement_count: 2, ..d.clone() });
    configs.push(GameConfig { name: "C: reinforce every 3, +turns".into(), variant: Variant::C, reinforcement_interval: 3, base_turns: 12, ..d.clone() });

    // === VARIANT D: Placement cost ===
    configs.push(GameConfig { name: "D: cost 5".into(), variant: Variant::D, placement_cost: 5, ..d.clone() });
    configs.push(GameConfig { name: "D: cost 10".into(), variant: Variant::D, placement_cost: 10, ..d.clone() });
    configs.push(GameConfig { name: "D: cost 20".into(), variant: Variant::D, placement_cost: 20, ..d.clone() });
    configs.push(GameConfig { name: "D: cost 10 scaling".into(), variant: Variant::D, placement_cost: 10, placement_cost_scaling: true, ..d.clone() });
    configs.push(GameConfig { name: "D: cost 30".into(), variant: Variant::D, placement_cost: 30, ..d.clone() });

    // === VARIANT E: Capture scaling ===
    configs.push(GameConfig { name: "E: scale 0.3+0.2".into(), variant: Variant::E, first_capture_scale: 0.3, capture_scale_growth: 0.2, ..d.clone() });
    configs.push(GameConfig { name: "E: scale 0.5+0.25".into(), variant: Variant::E, first_capture_scale: 0.5, capture_scale_growth: 0.25, ..d.clone() });
    configs.push(GameConfig { name: "E: scale 0.1+0.5".into(), variant: Variant::E, first_capture_scale: 0.1, capture_scale_growth: 0.5, ..d.clone() });
    configs.push(GameConfig { name: "E: scale 0.0+0.3".into(), variant: Variant::E, first_capture_scale: 0.0, capture_scale_growth: 0.3, ..d.clone() });

    // === ENEMY BEHAVIOR VARIATIONS ===
    configs.push(GameConfig { name: "BASE: 2 enemies move/turn".into(), enemy_moves_per_turn: 2, ..d.clone() });
    configs.push(GameConfig { name: "BASE: 3 enemies move/turn".into(), enemy_moves_per_turn: 3, ..d.clone() });
    configs.push(GameConfig { name: "BASE: double move 30%".into(), enemy_double_move_chance: 0.3, ..d.clone() });
    configs.push(GameConfig { name: "BASE: double move 50%".into(), enemy_double_move_chance: 0.5, ..d.clone() });

    // === TURN PRESSURE ===
    configs.push(GameConfig { name: "BASE: tight turns (6,6,5,5,4)".into(), base_turns: 6, turn_shrink: 0, ..d.clone() });
    configs.push(GameConfig { name: "BASE: shrinking turns 8,-1".into(), base_turns: 8, turn_shrink: 1, ..d.clone() });
    configs.push(GameConfig { name: "BASE: generous turns 12".into(), base_turns: 12, ..d.clone() });

    // === MORE ENEMIES ===
    configs.push(GameConfig { name: "BASE: start 6 enemies +2".into(), base_enemies: 6, enemy_growth: 2, ..d.clone() });
    configs.push(GameConfig { name: "BASE: start 3 enemies +1".into(), base_enemies: 3, enemy_growth: 1, ..d.clone() });

    // === COMBOS (A+C, A+E) ===
    configs.push(GameConfig {
        name: "A+C: combo+reinforce".into(), variant: Variant::A,
        combo_bonus_per_chain: 0.5, reinforcement_interval: 3, reinforcement_count: 1,
        ..d.clone()
    });
    configs.push(GameConfig {
        name: "A+C: combo+reinforce+tight".into(), variant: Variant::A,
        combo_bonus_per_chain: 0.5, reinforcement_interval: 3, base_turns: 6,
        ..d.clone()
    });

    // === CREATIVE: enemy 2x move + combo ===
    configs.push(GameConfig {
        name: "A+2xEnemy: combo + 2 moves".into(), variant: Variant::A,
        combo_bonus_per_chain: 0.5, enemy_moves_per_turn: 2,
        ..d.clone()
    });
    configs.push(GameConfig {
        name: "A+dblChance: combo + 50% dbl".into(), variant: Variant::A,
        combo_bonus_per_chain: 0.5, enemy_double_move_chance: 0.5,
        ..d.clone()
    });

    configs
}

// --- AI Player (same as playtest) ---

#[derive(Debug)]
enum Action {
    Place(usize, BoardPos),
    Move(BoardPos, BoardPos),
    None,
}

fn find_best_action(board: &BoardState, hand: &Hand, modifiers: &ActiveModifiers) -> Action {
    let mut best_score = i32::MIN;
    let mut best = Action::None;

    for (hi, card) in hand.cards.iter().enumerate() {
        let Some(pt) = card else { continue };
        let eff = if *pt == PieceType::Pawn { modifiers.pawn_upgrade().unwrap_or(*pt) } else { *pt };
        for row in 0..5 {
            for col in 0..5 {
                let pos = BoardPos::new(col, row);
                if !board.is_empty(pos) { continue; }
                let mut tb = board.clone();
                tb.set(pos, Some(TileContent::Friendly(*pt)));
                let caps = tb.calculate_captures(pos, eff);
                let mut s = 0i32;
                if let Some(&(_, ct)) = caps.first() { s += 100 + ct.value() * 20; }
                s += (4 - (col - 2).abs() - (row - 2).abs()) * 3;
                s += pt.value() * 2;
                if s > best_score { best_score = s; best = Action::Place(hi, pos); }
            }
        }
    }

    for (fp, ft) in &board.friendly_positions() {
        for dest in &board.valid_moves_for_friendly(*fp, *ft) {
            let mut s = 0i32;
            if let Some(TileContent::Enemy(et)) = board.get(*dest) { s += 100 + et.value() * 20; }
            if let Some(closest) = board.enemy_positions().iter().map(|(ep, _)| {
                (dest.col - ep.col).abs() + (dest.row - ep.row).abs()
            }).min() { s += (8 - closest) * 5; }
            if s > best_score { best_score = s; best = Action::Move(*fp, *dest); }
        }
    }
    best
}
