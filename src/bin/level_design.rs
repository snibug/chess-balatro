//! Level design simulation for 20-minute runs.
//! Tests different act structures and difficulty curves.
//! Usage: cargo run --bin level_design

use chess_balatro::game::*;
use rand::seq::SliceRandom;

#[derive(Debug, Clone)]
struct WaveDesign {
    enemies: usize,
    max_turns: u32,
    enemies_per_player_turn: u32,  // how many enemies move after player acts
    reinforcement_interval: u32,   // 0 = no reinforcements
    reinforcement_count: usize,
    enemy_types: Vec<PieceType>,   // pool of enemy types to spawn from
    act: u32,
    description: String,
}

#[derive(Debug, Clone)]
struct LevelDesign {
    name: String,
    waves: Vec<WaveDesign>,
    combo_bonus: f64,        // combo chain multiplier growth
    base_score: i64,
}

fn make_designs() -> Vec<LevelDesign> {
    use PieceType::*;
    vec![
        // === DESIGN 1: Classic 8-Wave Ramp ===
        LevelDesign {
            name: "Classic 8-Wave Ramp".into(),
            combo_bonus: 1.0,
            base_score: 10,
            waves: vec![
                // Act 1: Introduction (learn the game) — generous turns
                WaveDesign { enemies: 3, max_turns: 15, enemies_per_player_turn: 1,
                    reinforcement_interval: 0, reinforcement_count: 0,
                    enemy_types: vec![Pawn, Pawn, Knight],
                    act: 1, description: "Easy start. Only pawns and a knight.".into() },
                WaveDesign { enemies: 4, max_turns: 14, enemies_per_player_turn: 1,
                    reinforcement_interval: 0, reinforcement_count: 0,
                    enemy_types: vec![Pawn, Knight, Bishop],
                    act: 1, description: "Bishops appear.".into() },
                WaveDesign { enemies: 5, max_turns: 13, enemies_per_player_turn: 1,
                    reinforcement_interval: 0, reinforcement_count: 0,
                    enemy_types: vec![Pawn, Knight, Bishop, Rook],
                    act: 1, description: "Full set minus Queen.".into() },
                // Act 2: Escalation (2 enemies move per turn!)
                WaveDesign { enemies: 5, max_turns: 12, enemies_per_player_turn: 2,
                    reinforcement_interval: 0, reinforcement_count: 0,
                    enemy_types: vec![Knight, Bishop, Rook],
                    act: 2, description: "Difficulty jump: 2 enemies move per turn!".into() },
                WaveDesign { enemies: 6, max_turns: 11, enemies_per_player_turn: 2,
                    reinforcement_interval: 0, reinforcement_count: 0,
                    enemy_types: vec![Knight, Bishop, Rook, Queen],
                    act: 2, description: "Queens enter the field.".into() },
                WaveDesign { enemies: 7, max_turns: 10, enemies_per_player_turn: 2,
                    reinforcement_interval: 0, reinforcement_count: 0,
                    enemy_types: vec![Bishop, Rook, Queen],
                    act: 2, description: "No more pawns. Only strong pieces.".into() },
                // Act 3: Climax
                WaveDesign { enemies: 7, max_turns: 10, enemies_per_player_turn: 2,
                    reinforcement_interval: 5, reinforcement_count: 1,
                    enemy_types: vec![Rook, Queen, Knight],
                    act: 3, description: "Reinforcements start spawning.".into() },
                WaveDesign { enemies: 5, max_turns: 12, enemies_per_player_turn: 2,
                    reinforcement_interval: 4, reinforcement_count: 1,
                    enemy_types: vec![Queen, Queen, Rook, Bishop],
                    act: 3, description: "BOSS: Queens everywhere, reinforcements.".into() },
            ],
        },

        // === DESIGN 2: Short Acts, More Waves ===
        LevelDesign {
            name: "10-Wave Sprint".into(),
            combo_bonus: 0.8,
            base_score: 10,
            waves: vec![
                WaveDesign { enemies: 3, max_turns: 8, enemies_per_player_turn: 1,
                    reinforcement_interval: 0, reinforcement_count: 0,
                    enemy_types: vec![Pawn, Pawn], act: 1, description: "Warm-up".into() },
                WaveDesign { enemies: 3, max_turns: 7, enemies_per_player_turn: 1,
                    reinforcement_interval: 0, reinforcement_count: 0,
                    enemy_types: vec![Pawn, Knight], act: 1, description: "Knights appear".into() },
                WaveDesign { enemies: 4, max_turns: 7, enemies_per_player_turn: 1,
                    reinforcement_interval: 0, reinforcement_count: 0,
                    enemy_types: vec![Knight, Bishop], act: 1, description: "Bishops join".into() },
                WaveDesign { enemies: 4, max_turns: 7, enemies_per_player_turn: 1,
                    reinforcement_interval: 0, reinforcement_count: 0,
                    enemy_types: vec![Knight, Bishop, Rook], act: 2, description: "Rooks arrive".into() },
                WaveDesign { enemies: 5, max_turns: 6, enemies_per_player_turn: 2,
                    reinforcement_interval: 0, reinforcement_count: 0,
                    enemy_types: vec![Bishop, Rook], act: 2, description: "2 enemies/turn begins".into() },
                WaveDesign { enemies: 5, max_turns: 6, enemies_per_player_turn: 2,
                    reinforcement_interval: 0, reinforcement_count: 0,
                    enemy_types: vec![Rook, Queen], act: 2, description: "Queens emerge".into() },
                WaveDesign { enemies: 6, max_turns: 6, enemies_per_player_turn: 2,
                    reinforcement_interval: 0, reinforcement_count: 0,
                    enemy_types: vec![Knight, Rook, Queen], act: 3, description: "Heavy mix".into() },
                WaveDesign { enemies: 6, max_turns: 5, enemies_per_player_turn: 2,
                    reinforcement_interval: 5, reinforcement_count: 1,
                    enemy_types: vec![Rook, Queen], act: 3, description: "Reinforcements begin".into() },
                WaveDesign { enemies: 7, max_turns: 5, enemies_per_player_turn: 2,
                    reinforcement_interval: 4, reinforcement_count: 1,
                    enemy_types: vec![Queen, Rook, Bishop], act: 3, description: "The gauntlet".into() },
                WaveDesign { enemies: 5, max_turns: 6, enemies_per_player_turn: 2,
                    reinforcement_interval: 2, reinforcement_count: 2,
                    enemy_types: vec![Queen, Queen, Rook], act: 3, description: "BOSS: Endless queens".into() },
            ],
        },

        // === DESIGN 3: Generous turns, 8 waves ===
        LevelDesign {
            name: "Generous 8-Wave (more turns)".into(),
            combo_bonus: 1.2,
            base_score: 10,
            waves: vec![
                WaveDesign { enemies: 3, max_turns: 18, enemies_per_player_turn: 1,
                    reinforcement_interval: 0, reinforcement_count: 0,
                    enemy_types: vec![Pawn, Pawn, Pawn], act: 1, description: "Peaceful start, lots of time".into() },
                WaveDesign { enemies: 4, max_turns: 15, enemies_per_player_turn: 1,
                    reinforcement_interval: 0, reinforcement_count: 0,
                    enemy_types: vec![Pawn, Knight, Bishop], act: 1, description: "Still relaxed".into() },
                WaveDesign { enemies: 6, max_turns: 14, enemies_per_player_turn: 1,
                    reinforcement_interval: 0, reinforcement_count: 0,
                    enemy_types: vec![Knight, Bishop, Rook], act: 2, description: "Difficulty ramp".into() },
                WaveDesign { enemies: 7, max_turns: 12, enemies_per_player_turn: 2,
                    reinforcement_interval: 0, reinforcement_count: 0,
                    enemy_types: vec![Bishop, Rook, Queen], act: 2, description: "2 moves + queens".into() },
                WaveDesign { enemies: 8, max_turns: 12, enemies_per_player_turn: 2,
                    reinforcement_interval: 4, reinforcement_count: 1,
                    enemy_types: vec![Rook, Queen], act: 3, description: "Reinforcements + pressure".into() },
                WaveDesign { enemies: 6, max_turns: 14, enemies_per_player_turn: 2,
                    reinforcement_interval: 3, reinforcement_count: 1,
                    enemy_types: vec![Queen, Queen, Rook], act: 3, description: "BOSS: Queen swarm".into() },
            ],
        },
    ]
}

#[derive(Debug, Default)]
struct RunResult {
    score: i64,
    waves_cleared: u32,
    total_waves: u32,
    captures: u32,
    losses: u32,
    turns: u32,
    tension: u32,
    max_combo: u32,
    estimated_minutes: f32,
    end_reason: String,
    wave_details: Vec<WaveResult>,
}

#[derive(Debug, Default, Clone)]
struct WaveResult {
    wave_num: u32,
    act: u32,
    score: i64,
    captures: u32,
    losses: u32,
    turns: u32,
    cleared: bool,
}

fn simulate_level(design: &LevelDesign) -> RunResult {
    let mut r = RunResult { total_waves: design.waves.len() as u32, ..Default::default() };
    let mut board = BoardState::default();
    let mut deck_cards = Vec::new();
    for _ in 0..5 { deck_cards.push(PieceType::Pawn); }
    for _ in 0..3 { deck_cards.push(PieceType::Knight); }
    for _ in 0..3 { deck_cards.push(PieceType::Bishop); }
    for _ in 0..2 { deck_cards.push(PieceType::Rook); }
    for _ in 0..2 { deck_cards.push(PieceType::Queen); }
    deck_cards.shuffle(&mut rand::rng());
    let mut deck = Deck { cards: deck_cards };
    let mut hand = Hand::new();
    let mut progress = GameProgress::default();
    let mut modifiers = ActiveModifiers::default();
    let mut eti = EnemyTurnIndex::default();
    let mut combo = 0u32;
    let mut reinforcement_timer: u32;

    for (wave_idx, wave_design) in design.waves.iter().enumerate() {
        let wave_num = wave_idx as u32 + 1;
        progress.wave = wave_num;
        progress.turn = 0;
        progress.max_turns = wave_design.max_turns;
        progress.wave_score = 0;
        reinforcement_timer = 0;

        board.clear();
        spawn_enemies_typed(&mut board, wave_design.enemies, &wave_design.enemy_types);
        if deck.cards.is_empty() { deck.reshuffle(&mut progress.discard_pile); }
        hand.fill_from_deck(&mut deck);
        eti = EnemyTurnIndex::default();

        let mut wr = WaveResult { wave_num, act: wave_design.act, ..Default::default() };
        let mut wave_done = false;

        while !wave_done {
            // Reinforcements
            if wave_design.reinforcement_interval > 0 {
                reinforcement_timer += 1;
                if reinforcement_timer % wave_design.reinforcement_interval == 0 && board.enemy_count() > 0 {
                    spawn_enemies_typed(&mut board, wave_design.reinforcement_count, &wave_design.enemy_types);
                }
            }

            // AI plays
            let action = find_best_action(&board, &hand, &modifiers);
            let mut turn_score: i64 = 0;
            let mut captured = false;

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
                        turn_score = (design.base_score as f64 * progress.multiplier * mm) as i64;
                        captured = true;
                        r.captures += 1;
                        wr.captures += 1;
                    }
                    progress.turn += 1;
                    r.turns += 1;
                    wr.turns += 1;
                    if deck.cards.is_empty() { deck.reshuffle(&mut progress.discard_pile); }
                    hand.fill_from_deck(&mut deck);
                }
                Action::Move(from, to) => {
                    let pt = match board.get(from) { Some(TileContent::Friendly(p)) => p, _ => break };
                    board.set(from, None);
                    if let Some(TileContent::Enemy(ct)) = board.get(to) {
                        deck.add(ct);
                        let mm = modifiers.total_multiplier_for_capture(pt, 1);
                        turn_score = (design.base_score as f64 * progress.multiplier * mm) as i64;
                        captured = true;
                        r.captures += 1;
                        wr.captures += 1;
                    }
                    board.set(to, Some(TileContent::Friendly(pt)));
                    progress.turn += 1;
                    r.turns += 1;
                    wr.turns += 1;
                    if deck.cards.is_empty() { deck.reshuffle(&mut progress.discard_pile); }
                    hand.fill_from_deck(&mut deck);
                }
                Action::None => {
                    progress.turn += 1;
                    r.turns += 1;
                    wr.turns += 1;
                }
            }

            // Combo
            if captured {
                combo += 1;
                let cm = 1.0 + (combo as f64 - 1.0) * design.combo_bonus;
                turn_score = (turn_score as f64 * cm) as i64;
                if combo > r.max_combo { r.max_combo = combo; }
            } else {
                combo = 0;
            }

            r.score += turn_score;
            wr.score += turn_score;
            progress.score = r.score.max(0) as u64;

            // Enemy turns
            for _ in 0..wave_design.enemies_per_player_turn {
                if let Some((_, to, cap)) = execute_enemy_turn(&mut board, &mut eti, stage) {
                    if cap.is_some() {
                        r.losses += 1;
                        wr.losses += 1;
                        r.tension += 1;
                    } else {
                        let et = if let Some(TileContent::Enemy(t)) = board.get(to) { t } else { PieceType::Pawn };
                        if !board.calculate_enemy_captures(to, et).is_empty() {
                            r.tension += 1;
                        }
                    }
                }
            }

            if progress.max_turns.saturating_sub(progress.turn) <= 2 && board.enemy_count() > 0 {
                r.tension += 1;
            }

            // Check end
            if board.enemy_count() == 0 {
                wr.cleared = true;
                r.waves_cleared += 1;
                wave_done = true;
            } else if progress.turn >= progress.max_turns {
                r.end_reason = format!("turn_limit_wave{}", wave_num);
                r.wave_details.push(wr);
                r.estimated_minutes = r.turns as f32 * 12.0 / 60.0 + r.waves_cleared as f32 * 0.5;
                return r;
            }
        }

        r.wave_details.push(wr);

        // Modifier selection
        let choices = generate_modifier_choices();
        if let Some(chosen) = choices.first() {
            match &chosen.kind {
                ModifierKind::PieceMultiplier { multiplier, .. } => progress.multiplier *= multiplier,
                ModifierKind::ComboMultiplier { multiplier, .. } => progress.multiplier *= multiplier,
                _ => {}
            }
            modifiers.modifiers.push(chosen.clone());
        }
    }

    r.end_reason = "victory".into();
    r.estimated_minutes = r.turns as f32 * 12.0 / 60.0 + r.waves_cleared as f32 * 0.5;
    r
}

fn spawn_enemies_typed(board: &mut BoardState, count: usize, types: &[PieceType]) {
    let mut rng = rand::rng();
    let mut empty: Vec<BoardPos> = Vec::new();
    for row in 0..5 {
        for col in 0..5 {
            let pos = BoardPos::new(col, row);
            if board.is_empty(pos) { empty.push(pos); }
        }
    }
    empty.shuffle(&mut rng);
    for i in 0..count.min(empty.len()) {
        let etype = types.choose(&mut rng).copied().unwrap_or(PieceType::Pawn);
        board.set(empty[i], Some(TileContent::Enemy(etype)));
    }
}

// --- AI ---
enum Action { Place(usize, BoardPos), Move(BoardPos, BoardPos), None }

fn find_best_action(board: &BoardState, hand: &Hand, modifiers: &ActiveModifiers) -> Action {
    let mut best_score = i32::MIN;
    let mut best = Action::None;
    for (hi, card) in hand.cards.iter().enumerate() {
        let Some(pt) = card else { continue };
        let eff = if *pt == PieceType::Pawn { modifiers.pawn_upgrade().unwrap_or(*pt) } else { *pt };
        for row in 0..5 { for col in 0..5 {
            let pos = BoardPos::new(col, row);
            if !board.is_empty(pos) { continue; }
            let mut tb = board.clone();
            tb.set(pos, Some(TileContent::Friendly(*pt)));
            let caps = tb.calculate_captures(pos, eff);
            let mut s = 0i32;
            if let Some(&(_, ct)) = caps.first() { s += 100 + ct.value() * 20; }
            s += (4 - (col - 2).abs() - (row - 2).abs()) * 3;
            if s > best_score { best_score = s; best = Action::Place(hi, pos); }
        }}
    }
    for (fp, ft) in &board.friendly_positions() {
        for dest in &board.valid_moves_for_friendly(*fp, *ft) {
            let mut s = 0i32;
            if let Some(TileContent::Enemy(et)) = board.get(*dest) { s += 100 + et.value() * 20; }
            if let Some(c) = board.enemy_positions().iter().map(|(ep, _)| (dest.col-ep.col).abs()+(dest.row-ep.row).abs()).min() { s += (8-c)*5; }
            if s > best_score { best_score = s; best = Action::Move(*fp, *dest); }
        }
    }
    best
}

fn main() {
    let designs = make_designs();

    for design in &designs {
        println!("\n{}", "=".repeat(70));
        println!("  LEVEL DESIGN: {}", design.name);
        println!("  Waves: {} | Combo bonus: +{}/chain | Base score: {}",
            design.waves.len(), design.combo_bonus, design.base_score);
        println!("{}", "=".repeat(70));

        // Print wave table
        println!("{:<6} {:<4} {:<8} {:<6} {:<8} {:<10} {}",
            "Wave", "Act", "Enemies", "Turns", "EMoves", "Reinforce", "Description");
        println!("{}", "-".repeat(70));
        for (i, w) in design.waves.iter().enumerate() {
            let reinf = if w.reinforcement_interval > 0 {
                format!("{}x every {}t", w.reinforcement_count, w.reinforcement_interval)
            } else {
                "none".into()
            };
            println!("{:<6} {:<4} {:<8} {:<6} {:<8} {:<10} {}",
                i + 1, w.act, w.enemies, w.max_turns, w.enemies_per_player_turn, reinf, w.description);
        }

        // Run 5 simulations
        println!("\nSimulation results (5 runs):");
        println!("{:<5} {:>8} {:>5} {:>5} {:>5} {:>5} {:>7} {:>7} {:<20}",
            "Run", "Score", "Waves", "Caps", "Lost", "Turns", "Combo", "~Min", "EndReason");
        println!("{}", "-".repeat(75));

        let mut all_results = Vec::new();
        for run in 0..5 {
            let r = simulate_level(design);
            println!("{:<5} {:>8} {:>3}/{:<2} {:>5} {:>5} {:>5} {:>7} {:>6.1} {:<20}",
                run + 1, r.score, r.waves_cleared, r.total_waves,
                r.captures, r.losses, r.turns, r.max_combo,
                r.estimated_minutes, r.end_reason);
            all_results.push(r);
        }

        // Averages
        let n = all_results.len() as f32;
        let avg_score: f32 = all_results.iter().map(|r| r.score as f32).sum::<f32>() / n;
        let avg_waves: f32 = all_results.iter().map(|r| r.waves_cleared as f32).sum::<f32>() / n;
        let avg_caps: f32 = all_results.iter().map(|r| r.captures as f32).sum::<f32>() / n;
        let avg_lost: f32 = all_results.iter().map(|r| r.losses as f32).sum::<f32>() / n;
        let avg_turns: f32 = all_results.iter().map(|r| r.turns as f32).sum::<f32>() / n;
        let avg_min: f32 = all_results.iter().map(|r| r.estimated_minutes).sum::<f32>() / n;
        let avg_tension: f32 = all_results.iter().map(|r| r.tension as f32).sum::<f32>() / n;
        let victory_rate: f32 = all_results.iter().filter(|r| r.end_reason == "victory").count() as f32 / n * 100.0;

        println!("{}", "-".repeat(75));
        println!("{:<5} {:>8.0} {:>5.1} {:>5.0} {:>5.1} {:>5.0}          {:>6.1}",
            "AVG", avg_score, avg_waves, avg_caps, avg_lost, avg_turns, avg_min);
        println!("\nVictory rate: {:.0}% | Avg tension: {:.1} | Target: ~20 min",
            victory_rate, avg_tension);

        // Difficulty curve assessment
        if avg_min < 15.0 {
            println!("ASSESSMENT: Too short ({:.1} min). Need more waves or higher turn limits.", avg_min);
        } else if avg_min > 25.0 {
            println!("ASSESSMENT: Too long ({:.1} min). Reduce waves or turn limits.", avg_min);
        } else {
            println!("ASSESSMENT: Good length ({:.1} min).", avg_min);
        }
        if victory_rate < 20.0 {
            println!("ASSESSMENT: Too hard ({:.0}% victory). Ease up later waves.", victory_rate);
        } else if victory_rate > 80.0 {
            println!("ASSESSMENT: Too easy ({:.0}% victory). Add difficulty.", victory_rate);
        } else {
            println!("ASSESSMENT: Good difficulty ({:.0}% victory).", victory_rate);
        }
    }
}
