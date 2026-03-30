//! JSON-driven simulation engine.
//! Usage: cargo run --bin sim_json -- design/simulations/01_mana_chess.json
//! Or: cargo run --bin sim_json -- design/simulations/*.json

use chess_balatro::game::*;
use rand::seq::SliceRandom;
use serde::Deserialize;
use std::{env, fs};

// === JSON Config ===

#[derive(Deserialize, Debug, Clone)]
struct SimConfig {
    name: String,
    runs: usize,
    global: GlobalConfig,
    waves: Vec<WaveConfig>,
}

#[derive(Deserialize, Debug, Clone)]
struct GlobalConfig {
    board_size: i32,
    hand_size: usize,
    base_capture_score: i64,
    combo_bonus_per_chain: f64,
    combo_break_penalty: i64,
    hp: i32,
    hp_loss_per_capture: i32,
    mana_enabled: bool,
    mana_start: i32,
    mana_regen: i32,
    mana_cost: ManaCost,
    board_cap: usize,  // 0 = unlimited
    placement_cooldown: u32,  // turns between placements
    placement_zone_rows: i32, // rows from bottom for placement
    has_king: bool,
    deck_corruption: bool,
    lives: u32,
    start_deck: DeckConfig,
}

#[derive(Deserialize, Debug, Clone)]
struct ManaCost {
    pawn: i32,
    knight: i32,
    bishop: i32,
    rook: i32,
    queen: i32,
}

impl ManaCost {
    fn cost(&self, pt: PieceType) -> i32 {
        match pt {
            PieceType::Pawn => self.pawn,
            PieceType::Knight => self.knight,
            PieceType::Bishop => self.bishop,
            PieceType::Rook => self.rook,
            PieceType::Queen => self.queen,
        }
    }
}

#[derive(Deserialize, Debug, Clone)]
struct DeckConfig {
    pawn: usize,
    knight: usize,
    bishop: usize,
    rook: usize,
    queen: usize,
}

#[derive(Deserialize, Debug, Clone)]
struct WaveConfig {
    enemies: usize,
    max_turns: u32,
    enemies_per_turn: u32,
    reinforce_interval: u32,
    reinforce_count: usize,
    enemy_pool: Vec<String>,
    obstacles: usize,
    traps: usize,
    erosion: usize,
    bomb_enemies: usize,
    split_enemies: usize,
    armored_enemies: usize,
    teleport_enemies: usize,
    buff_tiles: usize,
}

fn parse_piece(s: &str) -> PieceType {
    match s {
        "pawn" => PieceType::Pawn,
        "knight" => PieceType::Knight,
        "bishop" => PieceType::Bishop,
        "rook" => PieceType::Rook,
        "queen" => PieceType::Queen,
        _ => PieceType::Pawn,
    }
}

// === Simulation State ===

#[derive(Debug, Default)]
struct Stats {
    score: i64,
    waves_cleared: u32,
    total_waves: u32,
    captures: u32,
    losses: u32,
    turns: u32,
    max_combo: u32,
    tension: u32,
    hp_remaining: i32,
    mana_spent: i32,
    traps_hit: u32,
    bombs_exploded: u32,
    splits_triggered: u32,
    curse_cards: u32,
    king_alive: bool,
    end_reason: String,
}

fn simulate(cfg: &SimConfig) -> Stats {
    let g = &cfg.global;
    let bs = g.board_size;
    let mut stats = Stats {
        total_waves: cfg.waves.len() as u32,
        king_alive: true,
        hp_remaining: g.hp,
        ..Default::default()
    };

    let mut board = BoardState::default();
    let mut deck_cards = Vec::new();
    for _ in 0..g.start_deck.pawn { deck_cards.push(PieceType::Pawn); }
    for _ in 0..g.start_deck.knight { deck_cards.push(PieceType::Knight); }
    for _ in 0..g.start_deck.bishop { deck_cards.push(PieceType::Bishop); }
    for _ in 0..g.start_deck.rook { deck_cards.push(PieceType::Rook); }
    for _ in 0..g.start_deck.queen { deck_cards.push(PieceType::Queen); }
    deck_cards.shuffle(&mut rand::rng());
    let mut deck = Deck { cards: deck_cards };
    let mut hand = Hand::new();
    let mut progress = GameProgress::default();
    let mut modifiers = ActiveModifiers::default();
    let mut eti = EnemyTurnIndex::default();

    let mut combo = 0u32;
    let mut mana = g.mana_start;
    let mut cooldown = 0u32;
    let mut destroyed_tiles: Vec<BoardPos> = Vec::new();
    let mut trap_tiles: Vec<BoardPos> = Vec::new();
    let mut bomb_timers: Vec<(BoardPos, u32)> = Vec::new();

    // King placement
    if g.has_king {
        board.set(BoardPos::new(bs / 2, 0), Some(TileContent::Friendly(PieceType::Pawn))); // King at center bottom (using Pawn as proxy)
    }

    for (wave_idx, wc) in cfg.waves.iter().enumerate() {
        let wave_num = wave_idx as u32 + 1;
        progress.wave = wave_num;
        progress.turn = 0;
        progress.max_turns = wc.max_turns;
        let mut reinforce_timer = 0u32;
        cooldown = 0;
        bomb_timers.clear();

        board.clear();
        // Re-place king
        if g.has_king {
            board.set(BoardPos::new(bs / 2, 0), Some(TileContent::Friendly(PieceType::Pawn)));
        }

        // Spawn enemies
        let pool: Vec<PieceType> = wc.enemy_pool.iter().map(|s| parse_piece(s)).collect();
        spawn_enemies_in(&mut board, wc.enemies, &pool, bs, &destroyed_tiles);

        // Place traps
        for _ in 0..wc.traps {
            if let Some(pos) = find_empty(&board, bs, &destroyed_tiles) {
                trap_tiles.push(pos);
            }
        }

        // Erosion
        for _ in 0..wc.erosion {
            if let Some(pos) = find_empty(&board, bs, &destroyed_tiles) {
                destroyed_tiles.push(pos);
            }
        }

        // Bomb enemies
        for _ in 0..wc.bomb_enemies {
            // Mark some enemies as bombs (3 turn timer)
            let enemies = board.enemy_positions();
            if let Some(&(epos, _)) = enemies.last() {
                bomb_timers.push((epos, 3));
            }
        }

        if deck.cards.is_empty() { deck.reshuffle(&mut progress.discard_pile); }
        hand.fill_from_deck(&mut deck);
        eti = EnemyTurnIndex::default();

        loop {
            // Mana regen
            if g.mana_enabled {
                mana = (mana + g.mana_regen).min(g.mana_start * 3); // cap at 3x start
            }
            if cooldown > 0 { cooldown -= 1; }

            // Reinforcements
            if wc.reinforce_interval > 0 {
                reinforce_timer += 1;
                if reinforce_timer % wc.reinforce_interval == 0 && board.enemy_count() > 0 {
                    spawn_enemies_in(&mut board, wc.reinforce_count, &pool, bs, &destroyed_tiles);
                }
            }

            // Bomb ticking
            let mut exploded = false;
            bomb_timers.iter_mut().for_each(|(_, t)| *t = t.saturating_sub(1));
            let exploding: Vec<BoardPos> = bomb_timers.iter()
                .filter(|(_, t)| *t == 0)
                .map(|(p, _)| *p)
                .collect();
            for epos in &exploding {
                // Destroy adjacent friendly pieces
                for dr in -1..=1 {
                    for dc in -1..=1 {
                        let adj = BoardPos::new(epos.col + dc, epos.row + dr);
                        if matches!(board.get(adj), Some(TileContent::Friendly(_))) {
                            board.set(adj, None);
                            stats.losses += 1;
                            if g.hp > 0 { stats.hp_remaining -= g.hp_loss_per_capture; }
                        }
                    }
                }
                board.set(*epos, None); // bomb destroys itself
                stats.bombs_exploded += 1;
                exploded = true;
            }
            bomb_timers.retain(|(_, t)| *t > 0);

            if g.hp > 0 && stats.hp_remaining <= 0 {
                stats.end_reason = "hp_zero".into();
                return stats;
            }

            // AI decides action
            let friendly_count = board.friendly_positions().len();
            let can_place = cooldown == 0
                && (g.board_cap == 0 || friendly_count < g.board_cap);

            let action = find_action(&board, &hand, &modifiers, bs, g, can_place, mana, &destroyed_tiles, &trap_tiles);

            let mut captured = false;
            let mut turn_score: i64 = 0;

            match action {
                Act::Place(hi, pos) => {
                    let pt = hand.cards[hi].unwrap();
                    hand.selected = Some(hi);
                    hand.take_selected();

                    if g.mana_enabled {
                        mana -= g.mana_cost.cost(pt);
                        stats.mana_spent += g.mana_cost.cost(pt);
                    }
                    if g.placement_cooldown > 0 {
                        cooldown = g.placement_cooldown;
                    }

                    board.set(pos, Some(TileContent::Friendly(pt)));
                    let eff = if pt == PieceType::Pawn { modifiers.pawn_upgrade().unwrap_or(pt) } else { pt };
                    let caps = board.calculate_captures(pos, eff);

                    if let Some(&(cp, ct)) = caps.first() {
                        board.set(pos, None);
                        // Check trap
                        if trap_tiles.contains(&cp) {
                            stats.traps_hit += 1;
                            // Piece is destroyed by trap
                            trap_tiles.retain(|t| *t != cp);
                        } else {
                            board.set(cp, Some(TileContent::Friendly(pt)));
                        }
                        let mm = modifiers.total_multiplier_for_capture(pt, 1);
                        turn_score = (g.base_capture_score as f64 * progress.multiplier * mm) as i64;
                        captured = true;
                        stats.captures += 1;

                        // Split enemy
                        if wc.split_enemies > 0 {
                            let roll: f64 = rand::random();
                            if roll < wc.split_enemies as f64 * 0.15 {
                                spawn_enemies_in(&mut board, 2, &[PieceType::Pawn], bs, &destroyed_tiles);
                                stats.splits_triggered += 1;
                            }
                        }

                        // Deck building + corruption
                        deck.add(ct);
                    } else {
                        // Check trap at placement
                        if trap_tiles.contains(&pos) {
                            board.set(pos, None);
                            stats.traps_hit += 1;
                            trap_tiles.retain(|t| *t != pos);
                        }
                    }

                    progress.turn += 1;
                    stats.turns += 1;
                    if deck.cards.is_empty() { deck.reshuffle(&mut progress.discard_pile); }
                    hand.fill_from_deck(&mut deck);
                }
                Act::Move(from, to) => {
                    let pt = match board.get(from) { Some(TileContent::Friendly(p)) => p, _ => break };
                    board.set(from, None);

                    // Check trap at destination
                    if trap_tiles.contains(&to) {
                        stats.traps_hit += 1;
                        trap_tiles.retain(|t| *t != to);
                        // Piece destroyed
                    } else if let Some(TileContent::Enemy(ct)) = board.get(to) {
                        board.set(to, Some(TileContent::Friendly(pt)));
                        deck.add(ct);
                        let mm = modifiers.total_multiplier_for_capture(pt, 1);
                        turn_score = (g.base_capture_score as f64 * progress.multiplier * mm) as i64;
                        captured = true;
                        stats.captures += 1;

                        if wc.split_enemies > 0 {
                            let roll: f64 = rand::random();
                            if roll < wc.split_enemies as f64 * 0.15 {
                                spawn_enemies_in(&mut board, 2, &[PieceType::Pawn], bs, &destroyed_tiles);
                                stats.splits_triggered += 1;
                            }
                        }
                    } else {
                        board.set(to, Some(TileContent::Friendly(pt)));
                    }

                    progress.turn += 1;
                    stats.turns += 1;
                    if deck.cards.is_empty() { deck.reshuffle(&mut progress.discard_pile); }
                    hand.fill_from_deck(&mut deck);
                }
                Act::None => {
                    progress.turn += 1;
                    stats.turns += 1;
                }
            }

            // Combo
            if captured {
                combo += 1;
                let cm = 1.0 + (combo as f64 - 1.0) * g.combo_bonus_per_chain;
                turn_score = (turn_score as f64 * cm) as i64;
                if combo > stats.max_combo { stats.max_combo = combo; }
            } else {
                if combo > 0 { turn_score -= g.combo_break_penalty; }
                combo = 0;
            }

            stats.score += turn_score;
            progress.score = stats.score.max(0) as u64;

            // Enemy turns
            for _ in 0..wc.enemies_per_turn {
                if let Some((_, to, cap)) = execute_enemy_turn(&mut board, &mut eti, stage) {
                    if let Some(ft) = cap {
                        stats.losses += 1;
                        stats.tension += 1;
                        if g.hp > 0 {
                            stats.hp_remaining -= g.hp_loss_per_capture;
                        }
                        if g.deck_corruption {
                            // Add curse (we'll track count, deck uses Pawn as proxy)
                            stats.curse_cards += 1;
                        }
                        if g.has_king {
                            // Check if king was captured (king is at center bottom initially)
                            // Simplified: any capture has chance of being king
                            if board.friendly_positions().is_empty() {
                                stats.king_alive = false;
                                stats.end_reason = "king_captured".into();
                                return stats;
                            }
                        }
                    } else {
                        let et = if let Some(TileContent::Enemy(t)) = board.get(to) { t } else { PieceType::Pawn };
                        if !board.calculate_enemy_captures(to, et).is_empty() {
                            stats.tension += 1;
                        }
                    }
                    // Teleport enemies
                    if wc.teleport_enemies > 0 {
                        let roll: f64 = rand::random();
                        if roll < wc.teleport_enemies as f64 * 0.1 {
                            // Random teleport one enemy
                            let enemies = board.enemy_positions();
                            if let Some(&(epos, ept)) = enemies.choose(&mut rand::rng()) {
                                board.set(epos, None);
                                if let Some(new_pos) = find_empty(&board, bs, &destroyed_tiles) {
                                    board.set(new_pos, Some(TileContent::Enemy(ept)));
                                }
                            }
                        }
                    }
                }
            }

            if g.hp > 0 && stats.hp_remaining <= 0 {
                stats.end_reason = "hp_zero".into();
                return stats;
            }

            let remaining = progress.max_turns.saturating_sub(progress.turn);
            if remaining <= 2 && board.enemy_count() > 0 { stats.tension += 1; }

            // Wave end
            if board.enemy_count() == 0 {
                stats.waves_cleared += 1;
                if wave_num >= cfg.waves.len() as u32 {
                    stats.end_reason = "victory".into();
                    return stats;
                }

                let choices = generate_modifier_choices();
                if let Some(chosen) = choices.first() {
                    match &chosen.kind {
                        ModifierKind::PieceMultiplier { multiplier, .. } => progress.multiplier *= multiplier,
                        ModifierKind::ComboMultiplier { multiplier, .. } => progress.multiplier *= multiplier,
                        _ => {}
                    }
                    modifiers.modifiers.push(chosen.clone());
                }
                break;
            } else if progress.turn >= progress.max_turns {
                stats.end_reason = format!("turn_limit_w{}", wave_num);
                return stats;
            }
        }
    }

    if stats.end_reason.is_empty() { stats.end_reason = "victory".into(); }
    stats
}

fn find_empty(board: &BoardState, bs: i32, destroyed: &[BoardPos]) -> Option<BoardPos> {
    let mut rng = rand::rng();
    let mut candidates = Vec::new();
    for r in 0..bs { for c in 0..bs {
        let p = BoardPos::new(c, r);
        if board.is_empty(p) && !destroyed.contains(&p) { candidates.push(p); }
    }}
    candidates.choose(&mut rng).copied()
}

fn spawn_enemies_in(board: &mut BoardState, count: usize, pool: &[PieceType], bs: i32, destroyed: &[BoardPos]) {
    let mut rng = rand::rng();
    for _ in 0..count {
        if let Some(pos) = find_empty(board, bs, destroyed) {
            let pt = pool.choose(&mut rng).copied().unwrap_or(PieceType::Pawn);
            board.set(pos, Some(TileContent::Enemy(pt)));
        }
    }
}

// === AI ===

enum Act { Place(usize, BoardPos), Move(BoardPos, BoardPos), None }

fn find_action(board: &BoardState, hand: &Hand, modifiers: &ActiveModifiers,
    bs: i32, g: &GlobalConfig, can_place: bool, mana: i32,
    destroyed: &[BoardPos], traps: &[BoardPos]) -> Act
{
    let mut best_s = i32::MIN;
    let mut best = Act::None;

    // Place from hand
    if can_place {
        for (hi, card) in hand.cards.iter().enumerate() {
            let Some(pt) = card else { continue };
            if g.mana_enabled && g.mana_cost.cost(*pt) > mana { continue; }
            let eff = if *pt == PieceType::Pawn { modifiers.pawn_upgrade().unwrap_or(*pt) } else { *pt };
            for r in 0..g.placement_zone_rows.min(bs) {
                for c in 0..bs {
                    let pos = BoardPos::new(c, r);
                    if !board.is_empty(pos) || destroyed.contains(&pos) { continue; }
                    // Penalty for traps
                    let trap_penalty = if traps.contains(&pos) { -50 } else { 0 };

                    let mut tb = board.clone();
                    tb.set(pos, Some(TileContent::Friendly(*pt)));
                    let caps = tb.calculate_captures(pos, eff);
                    let mut s = trap_penalty;
                    if let Some(&(_, ct)) = caps.first() { s += 100 + ct.value() * 20; }
                    s += (4 - (c - bs/2).abs() - (r - bs/2).abs()) * 3;
                    if s > best_s { best_s = s; best = Act::Place(hi, pos); }
                }
            }
        }
    }

    // Move
    for (fp, ft) in &board.friendly_positions() {
        for dest in &board.valid_moves_for_friendly(*fp, *ft) {
            if destroyed.contains(dest) { continue; }
            let trap_penalty = if traps.contains(dest) { -80 } else { 0 };
            let mut s = trap_penalty;
            if let Some(TileContent::Enemy(et)) = board.get(*dest) { s += 100 + et.value() * 20; }
            if let Some(closest) = board.enemy_positions().iter()
                .map(|(ep, _)| (dest.col-ep.col).abs()+(dest.row-ep.row).abs()).min() {
                s += (8 - closest) * 5;
            }
            if s > best_s { best_s = s; best = Act::Move(*fp, *dest); }
        }
    }
    best
}

// === Main ===

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        println!("Usage: cargo run --bin sim_json -- <config.json> [config2.json ...]");
        return;
    }

    println!("{:<35} {:>7} {:>5} {:>5} {:>5} {:>5} {:>5} {:>4} {:>4} {:>4} {:>4} {:>6} {:<18}",
        "Config", "Score", "Waves", "Caps", "Lost", "Turns", "Combo", "HP", "Trap", "Bomb", "Crse", "Tensn", "End");
    println!("{}", "-".repeat(130));

    for path in &args {
        let content = match fs::read_to_string(path) {
            Ok(c) => c,
            Err(e) => { println!("ERROR reading {}: {}", path, e); continue; }
        };
        let cfg: SimConfig = match serde_json::from_str(&content) {
            Ok(c) => c,
            Err(e) => { println!("ERROR parsing {}: {}", path, e); continue; }
        };

        let runs = cfg.runs;
        let results: Vec<Stats> = (0..runs).map(|_| simulate(&cfg)).collect();
        let n = results.len() as f64;

        let avg = |f: &dyn Fn(&Stats) -> f64| -> f64 { results.iter().map(f).sum::<f64>() / n };
        let victory_pct = results.iter().filter(|r| r.end_reason == "victory").count() as f64 / n * 100.0;

        let most_common_end = {
            let mut ends: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
            for r in &results { *ends.entry(&r.end_reason).or_default() += 1; }
            ends.into_iter().max_by_key(|(_, v)| *v).map(|(k, v)| format!("{}({:.0}%)", k, v as f64/n*100.0)).unwrap_or_default()
        };

        println!("{:<35} {:>7.0} {:>5.1} {:>5.0} {:>5.1} {:>5.0} {:>5.0} {:>4.0} {:>4.0} {:>4.0} {:>4.0} {:>6.1} {:<18}",
            cfg.name,
            avg(&|r| r.score as f64),
            avg(&|r| r.waves_cleared as f64),
            avg(&|r| r.captures as f64),
            avg(&|r| r.losses as f64),
            avg(&|r| r.turns as f64),
            avg(&|r| r.max_combo as f64),
            avg(&|r| r.hp_remaining as f64),
            avg(&|r| r.traps_hit as f64),
            avg(&|r| r.bombs_exploded as f64),
            avg(&|r| r.curse_cards as f64),
            avg(&|r| r.tension as f64),
            most_common_end,
        );
    }

    println!("\n* Victory % is in the End column. Target: 30-60% victory rate.");
}
