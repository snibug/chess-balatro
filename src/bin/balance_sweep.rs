//! Balance sweep: auto-generates parameter variations for each combination.
//! Each game = ~2 minutes (10 stages, 3-5 turns each).
//! Usage: cargo run --bin balance_sweep

use chess_balatro::game::*;
use rand::seq::SliceRandom;
use std::collections::HashMap;

const RUNS: usize = 50;  // runs per config for stable stats

// === Shared simulation config ===

#[derive(Clone)]
struct Cfg {
    name: String,
    stages: Vec<Stage>,
    // Global
    hp: i32,
    hp_loss: i32,
    mana_enabled: bool,
    mana_start: i32,
    mana_regen: i32,
    mana_cost_avg: i32, // average mana cost per placement
    board_cap: usize,
    cooldown: u32,
    placement_rows: i32,
    has_king: bool,
    deck_corruption: bool,
    combo_bonus: f64,
    traps_per_stage: usize,
    erosion_per_stage: usize,
    bombs_per_stage: usize,
    splits_chance: f64,    // 0.0-1.0 chance per kill
    teleport_chance: f64,
}

#[derive(Clone)]
struct Stage {
    enemies: usize,
    turns: u32,
    enemy_moves: u32,
    reinforce_interval: u32,
    reinforce_count: usize,
}

#[derive(Default)]
struct Stats {
    score: f64,
    waves: f64,
    caps: f64,
    lost: f64,
    turns: f64,
    combo: f64,
    hp: f64,
    tension: f64,
    traps_hit: f64,
    bombs_exp: f64,
    curses: f64,
    victory_pct: f64,
}

// === 10-stage templates (2 min game = ~3-4 turns per stage) ===

fn base_stages() -> Vec<Stage> {
    vec![
        Stage { enemies: 2, turns: 5, enemy_moves: 1, reinforce_interval: 0, reinforce_count: 0 },
        Stage { enemies: 3, turns: 5, enemy_moves: 1, reinforce_interval: 0, reinforce_count: 0 },
        Stage { enemies: 3, turns: 5, enemy_moves: 1, reinforce_interval: 0, reinforce_count: 0 },
        Stage { enemies: 4, turns: 5, enemy_moves: 1, reinforce_interval: 0, reinforce_count: 0 },
        Stage { enemies: 4, turns: 4, enemy_moves: 2, reinforce_interval: 0, reinforce_count: 0 },
        Stage { enemies: 5, turns: 4, enemy_moves: 2, reinforce_interval: 0, reinforce_count: 0 },
        Stage { enemies: 5, turns: 4, enemy_moves: 2, reinforce_interval: 0, reinforce_count: 0 },
        Stage { enemies: 6, turns: 4, enemy_moves: 2, reinforce_interval: 0, reinforce_count: 0 },
        Stage { enemies: 6, turns: 3, enemy_moves: 2, reinforce_interval: 4, reinforce_count: 1 },
        Stage { enemies: 5, turns: 4, enemy_moves: 2, reinforce_interval: 3, reinforce_count: 1 },
    ]
}

// === Simulate one run ===

fn sim_one(cfg: &Cfg) -> (i64, u32, u32, u32, u32, u32, i32, u32, u32, u32, u32, String) {
    let mut board = BoardState::default();
    let mut deck = Deck::default();
    let mut hand = Hand::new();
    let mut progress = GameProgress::default();
    let mut modifiers = ActiveModifiers::default();
    let mut eti = EnemyTurnIndex::default();

    let mut hp = cfg.hp;
    let mut mana = cfg.mana_start;
    let mut combo = 0u32;
    let mut max_combo = 0u32;
    let mut total_score: i64 = 0;
    let mut total_caps = 0u32;
    let mut total_lost = 0u32;
    let mut total_turns = 0u32;
    let mut tension = 0u32;
    let mut traps_hit = 0u32;
    let mut bombs_exp = 0u32;
    let mut curses = 0u32;
    let mut cooldown = 0u32;
    let mut destroyed: Vec<BoardPos> = Vec::new();
    let mut traps: Vec<BoardPos> = Vec::new();

    if cfg.has_king {
        board.set(BoardPos::new(2, 0), Some(TileContent::Friendly(PieceType::Pawn)));
    }

    hand.fill_from_deck(&mut deck);

    for (si, stage) in cfg.stages.iter().enumerate() {
        progress.wave = si as u32 + 1;
        progress.turn = 0;
        progress.max_turns = stage.turns;
        let mut reinf_timer = 0u32;

        board.clear();
        if cfg.has_king {
            board.set(BoardPos::new(2, 0), Some(TileContent::Friendly(PieceType::Pawn)));
        }

        // Spawn enemies
        let pool = if si < 3 {
            vec![PieceType::Pawn, PieceType::Knight]
        } else if si < 6 {
            vec![PieceType::Knight, PieceType::Bishop, PieceType::Rook]
        } else {
            vec![PieceType::Bishop, PieceType::Rook, PieceType::Queen]
        };
        spawn_in(&mut board, stage.enemies, &pool, &destroyed);

        // Traps
        for _ in 0..cfg.traps_per_stage {
            if let Some(p) = find_empty(&board, &destroyed) { traps.push(p); }
        }
        // Erosion
        for _ in 0..cfg.erosion_per_stage {
            if let Some(p) = find_empty(&board, &destroyed) { destroyed.push(p); }
        }

        // Bomb marking (simplified: first N enemies are bombs with 3-turn timer)
        let mut bomb_positions: Vec<(BoardPos, u32)> = Vec::new();
        if cfg.bombs_per_stage > 0 {
            let enemies = board.enemy_positions();
            for i in 0..cfg.bombs_per_stage.min(enemies.len()) {
                bomb_positions.push((enemies[i].0, 3));
            }
        }

        if deck.cards.is_empty() { deck.reshuffle(&mut progress.discard_pile); }
        hand.fill_from_deck(&mut deck);
        eti = EnemyTurnIndex::default();

        loop {
            if cfg.mana_enabled { mana = (mana + cfg.mana_regen).min(cfg.mana_start * 3); }
            if cooldown > 0 { cooldown -= 1; }

            // Reinforcements
            if stage.reinforce_interval > 0 {
                reinf_timer += 1;
                if reinf_timer % stage.reinforce_interval == 0 && board.enemy_count() > 0 {
                    spawn_in(&mut board, stage.reinforce_count, &pool, &destroyed);
                }
            }

            // Bomb tick
            bomb_positions.iter_mut().for_each(|(_, t)| *t = t.saturating_sub(1));
            for (bp, t) in &bomb_positions {
                if *t == 0 {
                    for dr in -1..=1 { for dc in -1..=1 {
                        let adj = BoardPos::new(bp.col+dc, bp.row+dr);
                        if matches!(board.get(adj), Some(TileContent::Friendly(_))) {
                            board.set(adj, None);
                            total_lost += 1;
                            if cfg.hp > 0 { hp -= cfg.hp_loss; }
                        }
                    }}
                    board.set(*bp, None);
                    bombs_exp += 1;
                }
            }
            bomb_positions.retain(|(_, t)| *t > 0);

            if cfg.hp > 0 && hp <= 0 { return (total_score, si as u32, total_caps, total_lost, total_turns, max_combo, hp, tension, traps_hit, bombs_exp, curses, "hp_zero".into()); }
            if cfg.has_king && board.friendly_positions().is_empty() { return (total_score, si as u32, total_caps, total_lost, total_turns, max_combo, hp, tension, traps_hit, bombs_exp, curses, "king_dead".into()); }

            // AI action
            let friendly_n = board.friendly_positions().len();
            let can_place = cooldown == 0 && (cfg.board_cap == 0 || friendly_n < cfg.board_cap);
            let can_afford = !cfg.mana_enabled || hand.cards.iter().any(|c| c.map(|pt| mana >= cfg.mana_cost_avg).unwrap_or(false));

            let mut captured = false;
            let mut turn_score: i64 = 0;

            let action = pick_action(&board, &hand, &modifiers, can_place && can_afford, &destroyed, &traps);
            match action {
                Act::Place(hi, pos) => {
                    let pt = hand.cards[hi].unwrap();
                    hand.selected = Some(hi);
                    hand.take_selected();
                    if cfg.mana_enabled { mana -= cfg.mana_cost_avg; }
                    if cfg.cooldown > 0 { cooldown = cfg.cooldown; }

                    if traps.contains(&pos) {
                        traps_hit += 1;
                        traps.retain(|t| *t != pos);
                    } else {
                        board.set(pos, Some(TileContent::Friendly(pt)));
                        let eff = if pt == PieceType::Pawn { modifiers.pawn_upgrade().unwrap_or(pt) } else { pt };
                        let caps = board.calculate_captures(pos, eff);
                        if let Some(&(cp, ct)) = caps.first() {
                            board.set(pos, None);
                            if traps.contains(&cp) { traps_hit += 1; traps.retain(|t| *t != cp); }
                            else { board.set(cp, Some(TileContent::Friendly(pt))); }
                            deck.add(ct);
                            let mm = modifiers.total_multiplier_for_capture(pt, 1);
                            turn_score = (10.0 * progress.multiplier * mm) as i64;
                            captured = true;
                            total_caps += 1;
                            if cfg.splits_chance > 0.0 && rand::random::<f64>() < cfg.splits_chance {
                                spawn_in(&mut board, 2, &[PieceType::Pawn], &destroyed);
                            }
                        }
                    }
                    progress.turn += 1; total_turns += 1;
                    if deck.cards.is_empty() { deck.reshuffle(&mut progress.discard_pile); }
                    hand.fill_from_deck(&mut deck);
                }
                Act::Move(from, to) => {
                    let pt = match board.get(from) { Some(TileContent::Friendly(p)) => p, _ => break };
                    board.set(from, None);
                    if traps.contains(&to) { traps_hit += 1; traps.retain(|t| *t != to); }
                    else if let Some(TileContent::Enemy(ct)) = board.get(to) {
                        board.set(to, Some(TileContent::Friendly(pt)));
                        deck.add(ct);
                        let mm = modifiers.total_multiplier_for_capture(pt, 1);
                        turn_score = (10.0 * progress.multiplier * mm) as i64;
                        captured = true;
                        total_caps += 1;
                        if cfg.splits_chance > 0.0 && rand::random::<f64>() < cfg.splits_chance {
                            spawn_in(&mut board, 2, &[PieceType::Pawn], &destroyed);
                        }
                    } else {
                        board.set(to, Some(TileContent::Friendly(pt)));
                    }
                    progress.turn += 1; total_turns += 1;
                    if deck.cards.is_empty() { deck.reshuffle(&mut progress.discard_pile); }
                    hand.fill_from_deck(&mut deck);
                }
                Act::None => { progress.turn += 1; total_turns += 1; }
            }

            if captured { combo += 1; let cm = 1.0 + (combo as f64 - 1.0) * cfg.combo_bonus; turn_score = (turn_score as f64 * cm) as i64; if combo > max_combo { max_combo = combo; } }
            else { combo = 0; }
            total_score += turn_score;
            progress.score = total_score.max(0) as u64;

            // Enemy turns
            for _ in 0..stage.enemy_moves {
                if let Some((_, to, cap)) = execute_enemy_turn(&mut board, &mut eti, stage) {
                    if cap.is_some() {
                        total_lost += 1; tension += 1;
                        if cfg.hp > 0 { hp -= cfg.hp_loss; }
                        if cfg.deck_corruption { curses += 1; }
                    } else {
                        let et = if let Some(TileContent::Enemy(t)) = board.get(to) { t } else { PieceType::Pawn };
                        if !board.calculate_enemy_captures(to, et).is_empty() { tension += 1; }
                    }
                    if cfg.teleport_chance > 0.0 && rand::random::<f64>() < cfg.teleport_chance {
                        let enemies = board.enemy_positions();
                        if let Some(&(ep, ept)) = enemies.choose(&mut rand::rng()) {
                            board.set(ep, None);
                            if let Some(np) = find_empty(&board, &destroyed) {
                                board.set(np, Some(TileContent::Enemy(ept)));
                            }
                        }
                    }
                }
            }

            if cfg.hp > 0 && hp <= 0 { return (total_score, si as u32, total_caps, total_lost, total_turns, max_combo, hp, tension, traps_hit, bombs_exp, curses, "hp_zero".into()); }
            if cfg.has_king && board.friendly_positions().is_empty() { return (total_score, si as u32, total_caps, total_lost, total_turns, max_combo, hp, tension, traps_hit, bombs_exp, curses, "king_dead".into()); }

            if progress.max_turns.saturating_sub(progress.turn) <= 1 && board.enemy_count() > 0 { tension += 1; }

            if board.enemy_count() == 0 {
                let ch = generate_modifier_choices();
                if let Some(c) = ch.first() {
                    match &c.kind {
                        ModifierKind::PieceMultiplier { multiplier, .. } => progress.multiplier *= multiplier,
                        ModifierKind::ComboMultiplier { multiplier, .. } => progress.multiplier *= multiplier,
                        _ => {}
                    }
                    modifiers.modifiers.push(c.clone());
                }
                break;
            }
            if progress.turn >= progress.max_turns {
                return (total_score, si as u32, total_caps, total_lost, total_turns, max_combo, hp, tension, traps_hit, bombs_exp, curses, format!("turns_s{}", si+1));
            }
        }
    }

    (total_score, cfg.stages.len() as u32, total_caps, total_lost, total_turns, max_combo, hp, tension, traps_hit, bombs_exp, curses, "victory".into())
}

fn find_empty(board: &BoardState, destroyed: &[BoardPos]) -> Option<BoardPos> {
    let mut v = Vec::new();
    for r in 0..5 { for c in 0..5 {
        let p = BoardPos::new(c, r);
        if board.is_empty(p) && !destroyed.contains(&p) { v.push(p); }
    }}
    v.choose(&mut rand::rng()).copied()
}

fn spawn_in(board: &mut BoardState, n: usize, pool: &[PieceType], destroyed: &[BoardPos]) {
    for _ in 0..n {
        if let Some(p) = find_empty(board, destroyed) {
            let pt = pool.choose(&mut rand::rng()).copied().unwrap_or(PieceType::Pawn);
            board.set(p, Some(TileContent::Enemy(pt)));
        }
    }
}

enum Act { Place(usize, BoardPos), Move(BoardPos, BoardPos), None }

fn pick_action(board: &BoardState, hand: &Hand, modifiers: &ActiveModifiers, can_place: bool, destroyed: &[BoardPos], traps: &[BoardPos]) -> Act {
    let mut bs = i32::MIN; let mut ba = Act::None;
    if can_place {
        for (hi, card) in hand.cards.iter().enumerate() {
            let Some(pt) = card else { continue };
            let eff = if *pt == PieceType::Pawn { modifiers.pawn_upgrade().unwrap_or(*pt) } else { *pt };
            for r in 0..5 { for c in 0..5 {
                let pos = BoardPos::new(c, r);
                if !board.is_empty(pos) || destroyed.contains(&pos) { continue; }
                let tp = if traps.contains(&pos) { -50 } else { 0 };
                let mut tb = board.clone();
                tb.set(pos, Some(TileContent::Friendly(*pt)));
                let caps = tb.calculate_captures(pos, eff);
                let mut s = tp;
                if let Some(&(_, ct)) = caps.first() { s += 100 + ct.value() * 20; }
                s += (4 - (c-2).abs() - (r-2).abs()) * 3;
                if s > bs { bs = s; ba = Act::Place(hi, pos); }
            }}
        }
    }
    for (fp, ft) in &board.friendly_positions() {
        for d in &board.valid_moves_for_friendly(*fp, *ft) {
            if destroyed.contains(d) { continue; }
            let tp = if traps.contains(d) { -80 } else { 0 };
            let mut s = tp;
            if let Some(TileContent::Enemy(et)) = board.get(*d) { s += 100 + et.value() * 20; }
            if let Some(cl) = board.enemy_positions().iter().map(|(ep,_)| (d.col-ep.col).abs()+(d.row-ep.row).abs()).min() { s += (8-cl)*5; }
            if s > bs { bs = s; ba = Act::Move(*fp, *d); }
        }
    }
    ba
}

fn run_batch(cfg: &Cfg) -> Stats {
    let results: Vec<_> = (0..RUNS).map(|_| sim_one(cfg)).collect();
    let n = RUNS as f64;
    let victories = results.iter().filter(|r| r.11 == "victory").count();
    Stats {
        score: results.iter().map(|r| r.0 as f64).sum::<f64>() / n,
        waves: results.iter().map(|r| r.1 as f64).sum::<f64>() / n,
        caps: results.iter().map(|r| r.2 as f64).sum::<f64>() / n,
        lost: results.iter().map(|r| r.3 as f64).sum::<f64>() / n,
        turns: results.iter().map(|r| r.4 as f64).sum::<f64>() / n,
        combo: results.iter().map(|r| r.5 as f64).sum::<f64>() / n,
        hp: results.iter().map(|r| r.6 as f64).sum::<f64>() / n,
        tension: results.iter().map(|r| r.7 as f64).sum::<f64>() / n,
        traps_hit: results.iter().map(|r| r.8 as f64).sum::<f64>() / n,
        bombs_exp: results.iter().map(|r| r.9 as f64).sum::<f64>() / n,
        curses: results.iter().map(|r| r.10 as f64).sum::<f64>() / n,
        victory_pct: victories as f64 / n * 100.0,
    }
}

fn print_header(label: &str) {
    println!("\n{}", "=".repeat(120));
    println!("  {}", label);
    println!("{}", "=".repeat(120));
    println!("{:<45} {:>5} {:>5} {:>4} {:>4} {:>4} {:>5} {:>4} {:>5} {:>4} {:>4} {:>4} {:>6}",
        "Variant", "Win%", "Score", "Wave", "Caps", "Lost", "Turns", "Cmbo", "Tensn", "Trap", "Bomb", "Crse", "HP");
    println!("{}", "-".repeat(120));
}

fn print_row(name: &str, s: &Stats) {
    let marker = if s.victory_pct >= 30.0 && s.victory_pct <= 60.0 { " ★" } else { "" };
    println!("{:<45} {:>4.0}% {:>5.0} {:>4.1} {:>4.0} {:>4.1} {:>5.0} {:>4.0} {:>5.1} {:>4.0} {:>4.0} {:>4.0} {:>5.0}{}",
        name, s.victory_pct, s.score, s.waves, s.caps, s.lost, s.turns, s.combo, s.tension, s.traps_hit, s.bombs_exp, s.curses, s.hp, marker);
}

fn main() {
    let stages = base_stages();

    // ===== 1. MANA CHESS =====
    print_header("MANA CHESS (A1+B2+D1+F1) — Sweep: HP, mana_regen, hp_loss");
    for &hp in &[15, 20, 25, 30, 40] {
        for &hp_loss in &[1, 2, 3] {
            for &mana_regen in &[2, 3, 4] {
                let cfg = Cfg {
                    name: format!("Mana hp={} loss={} regen={}", hp, hp_loss, mana_regen),
                    stages: stages.clone(),
                    hp, hp_loss, mana_enabled: true, mana_start: 4, mana_regen, mana_cost_avg: 2,
                    board_cap: 0, cooldown: 0, placement_rows: 5, has_king: false,
                    deck_corruption: false, combo_bonus: 1.0,
                    traps_per_stage: 0, erosion_per_stage: 0, bombs_per_stage: 0,
                    splits_chance: 0.0, teleport_chance: 0.0,
                };
                print_row(&cfg.name, &run_batch(&cfg));
            }
        }
    }

    // ===== 2. KING GUARD =====
    print_header("KING GUARD (A3+D2+C1+F1) — Sweep: board_cap, bombs");
    for &board_cap in &[4, 5, 6, 8, 0] {
        for &bombs in &[0, 1, 2] {
            let cfg = Cfg {
                name: format!("King cap={} bombs={}", if board_cap==0 {"∞".into()} else {board_cap.to_string()}, bombs),
                stages: stages.clone(),
                hp: 0, hp_loss: 0, mana_enabled: false, mana_start: 0, mana_regen: 0, mana_cost_avg: 0,
                board_cap, cooldown: 0, placement_rows: 5, has_king: true,
                deck_corruption: false, combo_bonus: 1.0,
                traps_per_stage: 0, erosion_per_stage: 0, bombs_per_stage: bombs,
                splits_chance: 0.0, teleport_chance: 0.0,
            };
            print_row(&cfg.name, &run_batch(&cfg));
        }
    }

    // ===== 3. TRAP CHESS =====
    print_header("TRAP CHESS (A4+B4+B5+C1+D1+F1) — Sweep: HP, traps, erosion, zone_rows");
    for &hp in &[20, 30, 40] {
        for &traps in &[1, 2, 3] {
            for &erosion in &[0, 1, 2] {
                for &zone in &[2, 3, 5] {
                    let cfg = Cfg {
                        name: format!("Trap hp={} trp={} ero={} zone={}", hp, traps, erosion, zone),
                        stages: stages.clone(),
                        hp, hp_loss: 2, mana_enabled: false, mana_start: 0, mana_regen: 0, mana_cost_avg: 0,
                        board_cap: 0, cooldown: 0, placement_rows: zone, has_king: false,
                        deck_corruption: false, combo_bonus: 1.0,
                        traps_per_stage: traps, erosion_per_stage: erosion, bombs_per_stage: 1,
                        splits_chance: 0.0, teleport_chance: 0.0,
                    };
                    print_row(&cfg.name, &run_batch(&cfg));
                }
            }
        }
    }

    // ===== 4. ROGUELIKE DECK =====
    print_header("ROGUELIKE DECK (A2+D3+B6+C2+F1) — Sweep: cooldown, splits_chance");
    for &cd in &[0, 1, 2] {
        for &splits in &[0.0, 0.15, 0.30, 0.50] {
            let cfg = Cfg {
                name: format!("Rogue cd={} split={:.0}%", cd, splits*100.0),
                stages: stages.clone(),
                hp: 0, hp_loss: 0, mana_enabled: false, mana_start: 0, mana_regen: 0, mana_cost_avg: 0,
                board_cap: 0, cooldown: cd, placement_rows: 5, has_king: false,
                deck_corruption: true, combo_bonus: 1.0,
                traps_per_stage: 0, erosion_per_stage: 0, bombs_per_stage: 0,
                splits_chance: splits, teleport_chance: 0.0,
            };
            print_row(&cfg.name, &run_batch(&cfg));
        }
    }

    // ===== 5. WIDE BATTLEFIELD =====
    print_header("WIDE BATTLEFIELD (A1+D1+C4+F1) — Sweep: HP, mana, teleport_chance");
    for &hp in &[20, 30, 40] {
        for &mana_regen in &[2, 3, 4] {
            for &tp in &[0.0, 0.1, 0.2] {
                let cfg = Cfg {
                    name: format!("Wide hp={} regen={} tp={:.0}%", hp, mana_regen, tp*100.0),
                    stages: stages.clone(),
                    hp, hp_loss: 2, mana_enabled: true, mana_start: 5, mana_regen, mana_cost_avg: 2,
                    board_cap: 0, cooldown: 0, placement_rows: 5, has_king: false,
                    deck_corruption: false, combo_bonus: 1.0,
                    traps_per_stage: 0, erosion_per_stage: 0, bombs_per_stage: 0,
                    splits_chance: 0.0, teleport_chance: tp,
                };
                print_row(&cfg.name, &run_batch(&cfg));
            }
        }
    }

    println!("\n★ = victory rate in target range (30-60%)");
}
