//! Monte Carlo balance search: generates random configs, finds viable ones.
//! Usage: cargo run --release --bin monte_carlo
//! Outputs parameter distributions of games with 30-60% win rate.

use chess_balatro::game::*;
use rand::prelude::*;

const RUNS_PER: usize = 30;     // runs per config
const WIN_LO: f64 = 30.0;       // target win rate range
const WIN_HI: f64 = 60.0;

#[derive(Clone, Debug)]
struct RandCfg {
    // Stage design
    num_stages: u32,           // 5-12
    stage_base_enemies: u32,   // 2-4 (stage 1)
    stage_enemy_growth: f32,   // 0.5-2.0 per stage
    stage_base_turns: u32,     // 6-20
    stage_turn_decay: f32,     // 0.0-1.5 per stage
    stage_2x_move_from: u32,   // stage where enemies get 2 moves (3-8)
    reinforce_from_stage: u32, // stage where reinforcements start (6-12, or 99=never)
    reinforce_interval: u32,   // 3-8
    // Mechanics
    hp: i32,                   // 0=off, 10-50
    hp_loss: i32,              // 1-5
    mana_on: bool,
    mana_start: i32,           // 3-8
    mana_regen: i32,           // 1-5
    mana_avg_cost: i32,        // 1-4
    board_cap: u32,            // 0=off, 4-8
    cooldown: u32,             // 0-2
    has_king: bool,
    deck_corrupt: bool,
    combo_bonus: f64,          // 0.0-2.0
    traps_per_stage: u32,      // 0-3
    erosion_per_stage: u32,    // 0-2
    bombs_per_stage: u32,      // 0-3
    split_chance: f64,         // 0.0-0.5
    teleport_chance: f64,      // 0.0-0.3
}

impl RandCfg {
    fn random(rng: &mut impl Rng) -> Self {
        Self {
            num_stages: rng.random_range(5..=12),
            stage_base_enemies: rng.random_range(2..=4),
            stage_enemy_growth: rng.random_range(0.3..=2.0),
            stage_base_turns: rng.random_range(6..=20),
            stage_turn_decay: rng.random_range(0.0..=1.5),
            stage_2x_move_from: rng.random_range(3..=10),
            reinforce_from_stage: if rng.random_bool(0.4) { rng.random_range(5..=10) } else { 99 },
            reinforce_interval: rng.random_range(3..=8),
            hp: if rng.random_bool(0.5) { rng.random_range(10..=50) } else { 0 },
            hp_loss: rng.random_range(1..=5),
            mana_on: rng.random_bool(0.4),
            mana_start: rng.random_range(3..=8),
            mana_regen: rng.random_range(1..=5),
            mana_avg_cost: rng.random_range(1..=4),
            board_cap: if rng.random_bool(0.3) { rng.random_range(4..=8) } else { 0 },
            cooldown: if rng.random_bool(0.3) { rng.random_range(1..=2) } else { 0 },
            has_king: rng.random_bool(0.2),
            deck_corrupt: rng.random_bool(0.3),
            combo_bonus: rng.random_range(0.0..=2.0),
            traps_per_stage: if rng.random_bool(0.3) { rng.random_range(1..=3) } else { 0 },
            erosion_per_stage: if rng.random_bool(0.2) { rng.random_range(1..=2) } else { 0 },
            bombs_per_stage: if rng.random_bool(0.3) { rng.random_range(1..=3) } else { 0 },
            split_chance: if rng.random_bool(0.25) { rng.random_range(0.1..=0.5) } else { 0.0 },
            teleport_chance: if rng.random_bool(0.2) { rng.random_range(0.05..=0.3) } else { 0.0 },
        }
    }

    fn enemies_at(&self, stage: u32) -> usize {
        (self.stage_base_enemies as f32 + (stage - 1) as f32 * self.stage_enemy_growth).round() as usize
    }

    fn turns_at(&self, stage: u32) -> u32 {
        (self.stage_base_turns as f32 - (stage - 1) as f32 * self.stage_turn_decay).max(3.0) as u32
    }

    fn enemy_moves_at(&self, stage: u32) -> u32 {
        if stage >= self.stage_2x_move_from { 2 } else { 1 }
    }

    fn has_reinforce(&self, stage: u32) -> bool {
        stage >= self.reinforce_from_stage
    }
}

#[derive(Clone, Default)]
struct StageStats {
    caps: u32,
    lost: u32,
    turns_used: u32,
    tension: u32,
    score: i64,
    cleared: bool,
}

struct RunResult {
    won: bool,
    score: i64,
    waves: u32,
    caps: u32,
    lost: u32,
    turns: u32,
    tension: u32,
    stages: Vec<StageStats>, // per-stage stats
}

fn simulate(cfg: &RandCfg) -> RunResult {
    let mut board = BoardState::default();
    let mut deck = Deck::default();
    let mut hand = Hand::new();
    let mut progress = GameProgress::default();
    let mut modifiers = ActiveModifiers::default();
    let mut eti = EnemyTurnIndex::default();
    let mut rng = rand::rng();

    let mut hp = cfg.hp;
    let mut mana = cfg.mana_start;
    let mut combo = 0u32;
    let mut total_score: i64 = 0;
    let mut total_caps = 0u32;
    let mut total_lost = 0u32;
    let mut total_turns = 0u32;
    let mut tension = 0u32;
    let mut cooldown = 0u32;
    let mut destroyed: Vec<BoardPos> = Vec::new();
    let mut traps: Vec<BoardPos> = Vec::new();

    if cfg.has_king {
        board.set(BoardPos::new(2, 0), Some(TileContent::Friendly(PieceType::Pawn)));
    }
    hand.fill_from_deck(&mut deck);

    let mut all_stage_stats: Vec<StageStats> = Vec::new();

    for stage in 1..=cfg.num_stages {
        progress.wave = stage;
        progress.turn = 0;
        let max_turns = cfg.turns_at(stage);
        progress.max_turns = max_turns;
        let enemies = cfg.enemies_at(stage);
        let emoves = cfg.enemy_moves_at(stage);
        let mut reinf_timer = 0u32;
        cooldown = 0;
        let mut ss = StageStats::default();

        board.clear();
        if cfg.has_king {
            board.set(BoardPos::new(2, 0), Some(TileContent::Friendly(PieceType::Pawn)));
        }

        let pool = if stage <= cfg.num_stages / 3 {
            vec![PieceType::Pawn, PieceType::Knight]
        } else if stage <= cfg.num_stages * 2 / 3 {
            vec![PieceType::Knight, PieceType::Bishop, PieceType::Rook]
        } else {
            vec![PieceType::Bishop, PieceType::Rook, PieceType::Queen]
        };

        spawn_in(&mut board, enemies, &pool, &destroyed, &mut rng);

        for _ in 0..cfg.traps_per_stage {
            if let Some(p) = find_empty(&board, &destroyed, &mut rng) { traps.push(p); }
        }
        for _ in 0..cfg.erosion_per_stage {
            if let Some(p) = find_empty(&board, &destroyed, &mut rng) { destroyed.push(p); }
        }

        // Bombs
        let mut bombs: Vec<(BoardPos, u32)> = Vec::new();
        if cfg.bombs_per_stage > 0 {
            let ep = board.enemy_positions();
            for i in 0..cfg.bombs_per_stage.min(ep.len() as u32) as usize {
                bombs.push((ep[i].0, 3));
            }
        }

        if deck.cards.is_empty() { deck.reshuffle(&mut progress.discard_pile); }
        hand.fill_from_deck(&mut deck);
        eti = EnemyTurnIndex::default();

        loop {
            if cfg.mana_on { mana = (mana + cfg.mana_regen).min(cfg.mana_start * 3); }
            if cooldown > 0 { cooldown -= 1; }

            if cfg.has_reinforce(stage) {
                reinf_timer += 1;
                if reinf_timer % cfg.reinforce_interval == 0 && board.enemy_count() > 0 {
                    spawn_in(&mut board, 1, &pool, &destroyed, &mut rng);
                }
            }

            // Bombs
            bombs.iter_mut().for_each(|(_, t)| *t = t.saturating_sub(1));
            for (bp, t) in &bombs {
                if *t == 0 {
                    for dr in -1..=1 { for dc in -1..=1 {
                        let a = BoardPos::new(bp.col+dc, bp.row+dr);
                        if matches!(board.get(a), Some(TileContent::Friendly(_))) {
                            board.set(a, None); total_lost += 1;
                            if cfg.hp > 0 { hp -= cfg.hp_loss; }
                        }
                    }}
                    board.set(*bp, None);
                }
            }
            bombs.retain(|(_, t)| *t > 0);

            if cfg.hp > 0 && hp <= 0 { all_stage_stats.push(ss.clone()); return RunResult { won: false, score: total_score, waves: stage-1, caps: total_caps, lost: total_lost, turns: total_turns, tension, stages: all_stage_stats }; }
            if cfg.has_king && board.friendly_positions().is_empty() { all_stage_stats.push(ss.clone()); return RunResult { won: false, score: total_score, waves: stage-1, caps: total_caps, lost: total_lost, turns: total_turns, tension, stages: all_stage_stats }; }

            // AI
            let fc = board.friendly_positions().len();
            let can_place = cooldown == 0 && (cfg.board_cap == 0 || fc < cfg.board_cap as usize);
            let can_afford = !cfg.mana_on || mana >= cfg.mana_avg_cost;

            let action = pick(&board, &hand, &modifiers, can_place && can_afford, &destroyed, &traps, &mut rng);
            let mut captured = false;
            let mut ts: i64 = 0;

            match action {
                Act::Place(hi, pos) => {
                    let pt = hand.cards[hi].unwrap();
                    hand.selected = Some(hi); hand.take_selected();
                    if cfg.mana_on { mana -= cfg.mana_avg_cost; }
                    if cfg.cooldown > 0 { cooldown = cfg.cooldown; }

                    if traps.contains(&pos) { traps.retain(|t| *t != pos); }
                    else {
                        board.set(pos, Some(TileContent::Friendly(pt)));
                        let eff = if pt == PieceType::Pawn { modifiers.pawn_upgrade().unwrap_or(pt) } else { pt };
                        let caps = board.calculate_captures(pos, eff);
                        if let Some(&(cp, ct)) = caps.first() {
                            board.set(pos, None);
                            if !traps.contains(&cp) { board.set(cp, Some(TileContent::Friendly(pt))); }
                            else { traps.retain(|t| *t != cp); }
                            deck.add(ct);
                            ts = (10.0 * progress.multiplier * modifiers.total_multiplier_for_capture(pt, 1)) as i64;
                            captured = true; total_caps += 1; ss.caps += 1;
                            if cfg.split_chance > 0.0 && rng.random::<f64>() < cfg.split_chance {
                                spawn_in(&mut board, 2, &[PieceType::Pawn], &destroyed, &mut rng);
                            }
                        }
                    }
                    progress.turn += 1; total_turns += 1; ss.turns_used += 1;
                    if deck.cards.is_empty() { deck.reshuffle(&mut progress.discard_pile); }
                    hand.fill_from_deck(&mut deck);
                }
                Act::Move(from, to) => {
                    let pt = match board.get(from) { Some(TileContent::Friendly(p)) => p, _ => break };
                    board.set(from, None);
                    if traps.contains(&to) { traps.retain(|t| *t != to); }
                    else if let Some(TileContent::Enemy(ct)) = board.get(to) {
                        board.set(to, Some(TileContent::Friendly(pt)));
                        deck.add(ct);
                        ts = (10.0 * progress.multiplier * modifiers.total_multiplier_for_capture(pt, 1)) as i64;
                        captured = true; total_caps += 1; ss.caps += 1;
                        if cfg.split_chance > 0.0 && rng.random::<f64>() < cfg.split_chance {
                            spawn_in(&mut board, 2, &[PieceType::Pawn], &destroyed, &mut rng);
                        }
                    } else { board.set(to, Some(TileContent::Friendly(pt))); }
                    progress.turn += 1; total_turns += 1; ss.turns_used += 1;
                    if deck.cards.is_empty() { deck.reshuffle(&mut progress.discard_pile); }
                    hand.fill_from_deck(&mut deck);
                }
                Act::None => { progress.turn += 1; total_turns += 1; }
            }

            if captured { combo += 1; let cm = 1.0 + (combo as f64 - 1.0) * cfg.combo_bonus; ts = (ts as f64 * cm) as i64; }
            else { combo = 0; }
            total_score += ts;
            progress.score = total_score.max(0) as u64;

            for _ in 0..emoves {
                if let Some((_, to, cap)) = execute_enemy_turn(&mut board, &mut eti, stage) {
                    if cap.is_some() {
                        total_lost += 1; tension += 1; ss.lost += 1; ss.tension += 1;
                        if cfg.hp > 0 { hp -= cfg.hp_loss; }
                        if cfg.deck_corrupt { /* curse */ }
                    } else {
                        let et = if let Some(TileContent::Enemy(t)) = board.get(to) { t } else { PieceType::Pawn };
                        if !board.calculate_enemy_captures(to, et).is_empty() { tension += 1; ss.tension += 1; }
                    }
                    if cfg.teleport_chance > 0.0 && rng.random::<f64>() < cfg.teleport_chance {
                        let enemies = board.enemy_positions();
                        if let Some(&(ep, ept)) = enemies.choose(&mut rng) {
                            board.set(ep, None);
                            if let Some(np) = find_empty(&board, &destroyed, &mut rng) {
                                board.set(np, Some(TileContent::Enemy(ept)));
                            }
                        }
                    }
                }
            }

            if cfg.hp > 0 && hp <= 0 { all_stage_stats.push(ss.clone()); return RunResult { won: false, score: total_score, waves: stage-1, caps: total_caps, lost: total_lost, turns: total_turns, tension, stages: all_stage_stats }; }
            if cfg.has_king && board.friendly_positions().is_empty() { all_stage_stats.push(ss.clone()); return RunResult { won: false, score: total_score, waves: stage-1, caps: total_caps, lost: total_lost, turns: total_turns, tension, stages: all_stage_stats }; }

            if max_turns.saturating_sub(progress.turn) <= 1 && board.enemy_count() > 0 { tension += 1; ss.tension += 1; }

            if board.enemy_count() == 0 {
                ss.score = ts;
                ss.cleared = true;
                all_stage_stats.push(ss);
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
            if progress.turn >= max_turns {
                all_stage_stats.push(ss);
                return RunResult { won: false, score: total_score, waves: stage-1, caps: total_caps, lost: total_lost, turns: total_turns, tension, stages: all_stage_stats };
            }
        }
    }

    RunResult { won: true, score: total_score, waves: cfg.num_stages, caps: total_caps, lost: total_lost, turns: total_turns, tension, stages: all_stage_stats }
}

fn find_empty(board: &BoardState, destroyed: &[BoardPos], rng: &mut impl Rng) -> Option<BoardPos> {
    let mut v = Vec::new();
    for r in 0..5 { for c in 0..5 {
        let p = BoardPos::new(c, r);
        if board.is_empty(p) && !destroyed.contains(&p) { v.push(p); }
    }}
    v.choose(rng).copied()
}

fn spawn_in(board: &mut BoardState, n: usize, pool: &[PieceType], destroyed: &[BoardPos], rng: &mut impl Rng) {
    for _ in 0..n {
        if let Some(p) = find_empty(board, destroyed, rng) {
            let pt = pool.choose(rng).copied().unwrap_or(PieceType::Pawn);
            board.set(p, Some(TileContent::Enemy(pt)));
        }
    }
}

enum Act { Place(usize, BoardPos), Move(BoardPos, BoardPos), None }

fn pick(board: &BoardState, hand: &Hand, modifiers: &ActiveModifiers, can_place: bool, destroyed: &[BoardPos], traps: &[BoardPos], _rng: &mut impl Rng) -> Act {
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

fn main() {
    let samples: usize = std::env::args().nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(500);

    let mut rng = rand::rng();
    struct Viable {
        cfg: RandCfg,
        win_pct: f64,
        avg_score: f64,
        avg_turns: f64,
        avg_tension: f64,
        avg_lost: f64,
        avg_waves: f64,
        stage_tension: Vec<f64>,  // avg tension per stage
        stage_lost: Vec<f64>,     // avg losses per stage
        stage_caps: Vec<f64>,     // avg captures per stage
    }
    let mut viable: Vec<Viable> = Vec::new();

    eprintln!("Monte Carlo: {} random configs x {} runs each", samples, RUNS_PER);
    eprintln!("Target win rate: {:.0}-{:.0}%", WIN_LO, WIN_HI);
    eprintln!();

    for i in 0..samples {
        if i % 50 == 0 || i == samples - 1 {
            eprint!("\r  [{}/{}] found {} viable ({:.1}% hit rate)",
                i, samples, viable.len(),
                if i > 0 { viable.len() as f64 / i as f64 * 100.0 } else { 0.0 });
        }

        let cfg = RandCfg::random(&mut rng);
        let results: Vec<RunResult> = (0..RUNS_PER).map(|_| simulate(&cfg)).collect();
        let n = RUNS_PER as f64;
        let win_pct = results.iter().filter(|r| r.won).count() as f64 / n * 100.0;

        if win_pct >= WIN_LO && win_pct <= WIN_HI {
            let avg_score = results.iter().map(|r| r.score as f64).sum::<f64>() / n;
            let avg_turns = results.iter().map(|r| r.turns as f64).sum::<f64>() / n;
            let avg_tension = results.iter().map(|r| r.tension as f64).sum::<f64>() / n;
            let avg_lost = results.iter().map(|r| r.lost as f64).sum::<f64>() / n;
            let avg_waves = results.iter().map(|r| r.waves as f64).sum::<f64>() / n;

            // Per-stage averages
            let max_stages = cfg.num_stages as usize;
            let mut stage_tension = vec![0.0f64; max_stages];
            let mut stage_lost = vec![0.0f64; max_stages];
            let mut stage_caps = vec![0.0f64; max_stages];
            let mut stage_counts = vec![0usize; max_stages];

            for r in &results {
                for (si, ss) in r.stages.iter().enumerate() {
                    if si < max_stages {
                        stage_tension[si] += ss.tension as f64;
                        stage_lost[si] += ss.lost as f64;
                        stage_caps[si] += ss.caps as f64;
                        stage_counts[si] += 1;
                    }
                }
            }
            for si in 0..max_stages {
                if stage_counts[si] > 0 {
                    stage_tension[si] /= stage_counts[si] as f64;
                    stage_lost[si] /= stage_counts[si] as f64;
                    stage_caps[si] /= stage_counts[si] as f64;
                }
            }

            viable.push(Viable {
                cfg, win_pct, avg_score, avg_turns, avg_tension, avg_lost, avg_waves,
                stage_tension, stage_lost, stage_caps,
            });
        }
    }

    eprintln!("\n");
    println!("{}", "=".repeat(80));
    println!("MONTE CARLO RESULTS: {} viable configs out of {} (win rate {:.0}-{:.0}%)", viable.len(), samples, WIN_LO, WIN_HI);
    println!("{}\n", "=".repeat(80));

    if viable.is_empty() {
        println!("No viable configs found. Try relaxing win rate range or increasing samples.");
        return;
    }

    // === Parameter distributions ===
    println!("=== PARAMETER DISTRIBUTIONS (viable configs) ===\n");

    let pf = |name: &str, vals: &[f64]| {
        let n = vals.len() as f64;
        let mean = vals.iter().sum::<f64>() / n;
        let mut sorted = vals.to_vec(); sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let median = sorted[sorted.len() / 2];
        let min = sorted[0];
        let max = sorted[sorted.len() - 1];
        let p25 = sorted[sorted.len() / 4];
        let p75 = sorted[sorted.len() * 3 / 4];
        println!("  {:<25} mean={:>6.1}  median={:>6.1}  p25={:>6.1}  p75={:>6.1}  range=[{:.1}, {:.1}]",
            name, mean, median, p25, p75, min, max);
    };

    let pf_bool = |name: &str, vals: &[bool]| {
        let pct = vals.iter().filter(|v| **v).count() as f64 / vals.len() as f64 * 100.0;
        println!("  {:<25} true={:.0}%", name, pct);
    };

    println!("Stage Design:");
    pf("num_stages", &viable.iter().map(|v| v.cfg.num_stages as f64).collect::<Vec<_>>());
    pf("base_enemies", &viable.iter().map(|v| v.cfg.stage_base_enemies as f64).collect::<Vec<_>>());
    pf("enemy_growth", &viable.iter().map(|v| v.cfg.stage_enemy_growth as f64).collect::<Vec<_>>());
    pf("base_turns", &viable.iter().map(|v| v.cfg.stage_base_turns as f64).collect::<Vec<_>>());
    pf("turn_decay", &viable.iter().map(|v| v.cfg.stage_turn_decay as f64).collect::<Vec<_>>());
    pf("2x_move_from_stage", &viable.iter().map(|v| v.cfg.stage_2x_move_from as f64).collect::<Vec<_>>());
    pf("reinforce_from", &viable.iter().map(|v| v.cfg.reinforce_from_stage as f64).collect::<Vec<_>>());
    pf("reinforce_interval", &viable.iter().map(|v| v.cfg.reinforce_interval as f64).collect::<Vec<_>>());

    println!("\nMechanics:");
    pf("hp", &viable.iter().map(|v| v.cfg.hp as f64).collect::<Vec<_>>());
    pf("hp_loss", &viable.iter().map(|v| v.cfg.hp_loss as f64).collect::<Vec<_>>());
    pf_bool("mana", &viable.iter().map(|v| v.cfg.mana_on).collect::<Vec<_>>());
    let mana_starts: Vec<f64> = viable.iter().filter(|v| v.cfg.mana_on).map(|v| v.cfg.mana_start as f64).collect();
    if !mana_starts.is_empty() { pf("mana_start", &mana_starts); }
    let mana_regens: Vec<f64> = viable.iter().filter(|v| v.cfg.mana_on).map(|v| v.cfg.mana_regen as f64).collect();
    if !mana_regens.is_empty() { pf("mana_regen", &mana_regens); }
    pf("board_cap", &viable.iter().map(|v| v.cfg.board_cap as f64).collect::<Vec<_>>());
    pf("cooldown", &viable.iter().map(|v| v.cfg.cooldown as f64).collect::<Vec<_>>());
    pf_bool("has_king", &viable.iter().map(|v| v.cfg.has_king).collect::<Vec<_>>());
    pf_bool("deck_corrupt", &viable.iter().map(|v| v.cfg.deck_corrupt).collect::<Vec<_>>());
    pf("combo_bonus", &viable.iter().map(|v| v.cfg.combo_bonus).collect::<Vec<_>>());
    pf("traps/stage", &viable.iter().map(|v| v.cfg.traps_per_stage as f64).collect::<Vec<_>>());
    pf("erosion/stage", &viable.iter().map(|v| v.cfg.erosion_per_stage as f64).collect::<Vec<_>>());
    pf("bombs/stage", &viable.iter().map(|v| v.cfg.bombs_per_stage as f64).collect::<Vec<_>>());
    pf("split_chance", &viable.iter().map(|v| v.cfg.split_chance).collect::<Vec<_>>());
    pf("teleport_chance", &viable.iter().map(|v| v.cfg.teleport_chance).collect::<Vec<_>>());

    println!("\nOutcome Stats:");
    pf("win_pct", &viable.iter().map(|v| v.win_pct).collect::<Vec<_>>());
    pf("avg_score", &viable.iter().map(|v| v.avg_score).collect::<Vec<_>>());
    pf("avg_turns", &viable.iter().map(|v| v.avg_turns).collect::<Vec<_>>());
    pf("avg_tension", &viable.iter().map(|v| v.avg_tension).collect::<Vec<_>>());
    pf("avg_lost", &viable.iter().map(|v| v.avg_lost).collect::<Vec<_>>());
    pf("avg_waves", &viable.iter().map(|v| v.avg_waves).collect::<Vec<_>>());

    // === Per-Stage Tension Distribution ===
    println!("\n=== PER-STAGE AVERAGE TENSION (across viable configs) ===\n");
    let max_s = viable.iter().map(|v| v.stage_tension.len()).max().unwrap_or(0);
    println!("{:<10} {:>8} {:>8} {:>8}", "Stage", "Tension", "Lost", "Captures");
    println!("{}", "-".repeat(40));
    for si in 0..max_s {
        let tensions: Vec<f64> = viable.iter().filter(|v| si < v.stage_tension.len()).map(|v| v.stage_tension[si]).collect();
        let losts: Vec<f64> = viable.iter().filter(|v| si < v.stage_lost.len()).map(|v| v.stage_lost[si]).collect();
        let capss: Vec<f64> = viable.iter().filter(|v| si < v.stage_caps.len()).map(|v| v.stage_caps[si]).collect();
        if !tensions.is_empty() {
            let n = tensions.len() as f64;
            println!("Stage {:>2}    {:>6.2}   {:>6.2}   {:>6.2}",
                si + 1,
                tensions.iter().sum::<f64>() / n,
                losts.iter().sum::<f64>() / n,
                capss.iter().sum::<f64>() / n);
        }
    }

    // === Top 5 by tension with per-stage breakdown ===
    println!("\n=== TOP 5 MOST TENSE VIABLE CONFIGS ===\n");
    viable.sort_by(|a, b| b.avg_tension.partial_cmp(&a.avg_tension).unwrap());
    for (i, v) in viable.iter().take(5).enumerate() {
        println!("#{}: win={:.0}% score={:.0} turns={:.0} tension={:.1} lost={:.1} waves={:.1}",
            i+1, v.win_pct, v.avg_score, v.avg_turns, v.avg_tension, v.avg_lost, v.avg_waves);
        println!("   stages={} enemies={:.0}+{:.1}/stage turns={}-{:.1}/stage 2x@stage{}",
            v.cfg.num_stages, v.cfg.stage_base_enemies, v.cfg.stage_enemy_growth,
            v.cfg.stage_base_turns, v.cfg.stage_turn_decay, v.cfg.stage_2x_move_from);
        println!("   hp={} loss={} mana={} cap={} cd={} king={} corrupt={} combo={:.1}",
            v.cfg.hp, v.cfg.hp_loss, v.cfg.mana_on, v.cfg.board_cap, v.cfg.cooldown,
            v.cfg.has_king, v.cfg.deck_corrupt, v.cfg.combo_bonus);
        println!("   traps={} erosion={} bombs={} split={:.0}% teleport={:.0}%",
            v.cfg.traps_per_stage, v.cfg.erosion_per_stage, v.cfg.bombs_per_stage,
            v.cfg.split_chance*100.0, v.cfg.teleport_chance*100.0);
        // Per-stage breakdown
        print!("   tension/stage: ");
        for (si, t) in v.stage_tension.iter().enumerate() {
            print!("S{}={:.1} ", si+1, t);
        }
        println!();
        print!("   lost/stage:    ");
        for (si, l) in v.stage_lost.iter().enumerate() {
            print!("S{}={:.1} ", si+1, l);
        }
        println!("\n");
    }
}
