//! Monte Carlo with Tech Tree system.
//! Start with tiny deck. Captures = XP. XP unlocks tech tree choices.
//! Usage: cargo run --release --bin mc_techtree -- [samples]

use chess_balatro::game::*;
use rand::prelude::*;
use rand::seq::{IndexedRandom, SliceRandom};

const RUNS_PER: usize = 30;
const WIN_LO: f64 = 30.0;
const WIN_HI: f64 = 60.0;

// === Config ===

#[derive(Clone)]
struct Cfg {
    num_stages: u32,
    stage_base_enemies: u32,
    stage_enemy_growth: f32,
    stage_base_turns: u32,
    stage_turn_decay: f32,
    stage_2x_from: u32,

    start_pawns: usize,
    start_knights: usize,
    start_bishops: usize,
    hand_size: usize,

    // XP thresholds for tech tiers
    t1_xp: u32,
    t2_xp: u32,
    t3_xp: u32,
    t4_xp: u32,
    t5_xp: u32,

    // Enemy
    bombs_per_stage: u32,
    traps_per_stage: u32,
}

impl Cfg {
    fn random(rng: &mut impl Rng) -> Self {
        let t1 = rng.random_range(3..=6);
        let t2 = t1 + rng.random_range(4..=8);
        let t3 = t2 + rng.random_range(6..=12);
        let t4 = t3 + rng.random_range(8..=15);
        let t5 = t4 + rng.random_range(10..=20);
        Self {
            num_stages: rng.random_range(6..=12),
            stage_base_enemies: rng.random_range(2..=4),
            stage_enemy_growth: rng.random_range(0.3..=1.5),
            stage_base_turns: rng.random_range(8..=18),
            stage_turn_decay: rng.random_range(0.0..=1.0),
            stage_2x_from: rng.random_range(3..=8),
            start_pawns: rng.random_range(3..=5),
            start_knights: rng.random_range(0..=2),
            start_bishops: rng.random_range(0..=1),
            hand_size: rng.random_range(2..=4),
            t1_xp: t1, t2_xp: t2, t3_xp: t3, t4_xp: t4, t5_xp: t5,
            bombs_per_stage: if rng.random_bool(0.3) { rng.random_range(1..=2) } else { 0 },
            traps_per_stage: if rng.random_bool(0.3) { rng.random_range(1..=2) } else { 0 },
        }
    }

    fn enemies_at(&self, s: u32) -> usize {
        (self.stage_base_enemies as f32 + (s - 1) as f32 * self.stage_enemy_growth).round().max(2.0) as usize
    }
    fn turns_at(&self, s: u32) -> u32 {
        (self.stage_base_turns as f32 - (s - 1) as f32 * self.stage_turn_decay).max(4.0) as u32
    }
    fn emoves_at(&self, s: u32) -> u32 {
        if s >= self.stage_2x_from { 2 } else { 1 }
    }
}

// === Tech Tree State ===

#[derive(Clone, Default)]
struct TechState {
    tier: u32,
    hand_bonus: usize,
    combo_on: bool,
    combo_mult: f64,
    extra_action: bool,     // 2 actions per turn
    chain_capture: bool,    // capture chains to adjacent
    fortress: bool,         // pieces block enemy movement
    bonus_turns: u32,       // +N turns per stage
}

fn apply_tech(state: &mut TechState, tier: u32, choice: usize, deck: &mut Deck) {
    match (tier, choice) {
        (1, 0) => { state.hand_bonus += 1; }  // Hand +1
        (1, 1) => { /* scout - AI benefit, skip in sim */ }
        (1, 2) => { /* pawn boost - movement change, approximate as extra captures */ }
        (2, 0) => { // Deck expand
            deck.add(PieceType::Knight); deck.add(PieceType::Knight); deck.add(PieceType::Bishop);
        }
        (2, 1) => { state.combo_on = true; state.combo_mult = 0.5; } // Combo engine
        (2, 2) => { state.bonus_turns += 1; } // Mana unlock (approx as +1 turn)
        (3, 0) => { deck.add(PieceType::Queen); } // Queen's gambit
        (3, 1) => { state.fortress = true; }
        (3, 2) => { state.chain_capture = true; }
        (4, 0) => { state.extra_action = true; }  // Blitz
        (4, 1) => { /* armory - deck growth on capture, handled in loop */ }
        (4, 2) => { /* trap master */ }
        (5, 0) => { /* grandmaster - all pieces queen range, major power */ }
        (5, 1) => { state.bonus_turns += 3; }
        (5, 2) => { // Army
            state.hand_bonus += 2;
            for _ in 0..3 { deck.add(PieceType::Rook); }
            for _ in 0..2 { deck.add(PieceType::Queen); }
        }
        _ => {}
    }
    state.tier = tier;
}

// === Simulation ===

#[derive(Default, Clone)]
struct StageStats {
    tension: u32,
    lost: u32,
    caps: u32,
    xp_at_start: u32,
    tier_at_start: u32,
    cleared: bool,
}

struct RunResult {
    won: bool,
    score: i64,
    waves: u32,
    turns: u32,
    tension: u32,
    lost: u32,
    caps: u32,
    max_tier: u32,
    stages: Vec<StageStats>,
}

fn simulate(cfg: &Cfg) -> RunResult {
    let mut rng = rand::rng();
    let mut board = BoardState::default();

    let mut deck_cards = Vec::new();
    for _ in 0..cfg.start_pawns { deck_cards.push(PieceType::Pawn); }
    for _ in 0..cfg.start_knights { deck_cards.push(PieceType::Knight); }
    for _ in 0..cfg.start_bishops { deck_cards.push(PieceType::Bishop); }
    deck_cards.shuffle(&mut rng);
    let mut deck = Deck { cards: deck_cards };

    let mut hand = Hand { cards: vec![None; cfg.hand_size], selected: None };
    let mut progress = GameProgress::default();
    let mut modifiers = ActiveModifiers::default();
    let mut eti = EnemyTurnIndex::default();
    let mut tech = TechState::default();

    let mut xp = 0u32;
    let mut combo = 0u32;
    let mut total_score: i64 = 0;
    let mut total_caps = 0u32;
    let mut total_lost = 0u32;
    let mut total_turns = 0u32;
    let mut total_tension = 0u32;
    let mut all_stages: Vec<StageStats> = Vec::new();
    let thresholds = [cfg.t1_xp, cfg.t2_xp, cfg.t3_xp, cfg.t4_xp, cfg.t5_xp];

    hand.fill_from_deck(&mut deck);

    for stage in 1..=cfg.num_stages {
        let mut ss = StageStats {
            xp_at_start: xp,
            tier_at_start: tech.tier,
            ..Default::default()
        };

        progress.wave = stage;
        progress.turn = 0;
        progress.max_turns = cfg.turns_at(stage) + tech.bonus_turns;
        let enemies = cfg.enemies_at(stage);
        let emoves = cfg.emoves_at(stage);

        board.clear();
        let pool = if stage <= cfg.num_stages / 3 {
            vec![PieceType::Pawn, PieceType::Knight]
        } else if stage <= cfg.num_stages * 2 / 3 {
            vec![PieceType::Knight, PieceType::Bishop, PieceType::Rook]
        } else {
            vec![PieceType::Bishop, PieceType::Rook, PieceType::Queen]
        };
        spawn_in(&mut board, enemies, &pool, &mut rng);

        let mut traps: Vec<BoardPos> = Vec::new();
        for _ in 0..cfg.traps_per_stage {
            if let Some(p) = find_empty(&board, &mut rng) { traps.push(p); }
        }
        let mut bombs: Vec<(BoardPos, u32)> = Vec::new();
        if cfg.bombs_per_stage > 0 {
            let ep = board.enemy_positions();
            for i in 0..cfg.bombs_per_stage.min(ep.len() as u32) as usize {
                bombs.push((ep[i].0, 3));
            }
        }

        if deck.cards.is_empty() { deck.reshuffle(&mut progress.discard_pile); }

        // Resize hand if tech gave bonus
        while hand.cards.len() < cfg.hand_size + tech.hand_bonus {
            hand.cards.push(None);
        }
        hand.fill_from_deck(&mut deck);
        eti = EnemyTurnIndex::default();

        loop {
            // Bomb tick
            bombs.iter_mut().for_each(|(_, t)| *t = t.saturating_sub(1));
            for (bp, t) in &bombs {
                if *t == 0 {
                    for dr in -1..=1 { for dc in -1..=1 {
                        let a = BoardPos::new(bp.col+dc, bp.row+dr);
                        if matches!(board.get(a), Some(TileContent::Friendly(_))) {
                            board.set(a, None); total_lost += 1; ss.lost += 1; total_tension += 1; ss.tension += 1;
                        }
                    }}
                    board.set(*bp, None);
                }
            }
            bombs.retain(|(_, t)| *t > 0);

            // How many actions this turn
            let actions = if tech.extra_action { 2 } else { 1 };

            for _ in 0..actions {
                let action = pick(&board, &hand, &modifiers, &traps);
                let mut captured = false;
                let mut ts: i64 = 0;

                match action {
                    Act::Place(hi, pos) => {
                        let pt = hand.cards[hi].unwrap();
                        hand.selected = Some(hi); hand.take_selected();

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
                                ts = (10.0 * progress.multiplier) as i64;
                                captured = true; total_caps += 1; ss.caps += 1; xp += 1;

                                // Chain capture
                                if tech.chain_capture {
                                    for dr in -1..=1 { for dc in -1..=1 {
                                        if dr == 0 && dc == 0 { continue; }
                                        let adj = BoardPos::new(cp.col+dc, cp.row+dr);
                                        if let Some(TileContent::Enemy(ct2)) = board.get(adj) {
                                            board.set(adj, None);
                                            deck.add(ct2);
                                            total_caps += 1; ss.caps += 1; xp += 1;
                                            ts += (10.0 * progress.multiplier) as i64;
                                        }
                                    }}
                                }
                            }
                        }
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
                            ts = (10.0 * progress.multiplier) as i64;
                            captured = true; total_caps += 1; ss.caps += 1; xp += 1;

                            if tech.chain_capture {
                                for dr in -1..=1 { for dc in -1..=1 {
                                    if dr == 0 && dc == 0 { continue; }
                                    let adj = BoardPos::new(to.col+dc, to.row+dr);
                                    if let Some(TileContent::Enemy(ct2)) = board.get(adj) {
                                        board.set(adj, None);
                                        deck.add(ct2);
                                        total_caps += 1; ss.caps += 1; xp += 1;
                                        ts += (10.0 * progress.multiplier) as i64;
                                    }
                                }}
                            }
                        } else { board.set(to, Some(TileContent::Friendly(pt))); }
                        if deck.cards.is_empty() { deck.reshuffle(&mut progress.discard_pile); }
                        hand.fill_from_deck(&mut deck);
                    }
                    Act::None => {}
                }

                if captured && tech.combo_on {
                    combo += 1;
                    let cm = 1.0 + (combo as f64 - 1.0) * tech.combo_mult;
                    ts = (ts as f64 * cm) as i64;
                } else if !captured { combo = 0; }

                total_score += ts;
                progress.score = total_score.max(0) as u64;

                // Check tech tree unlocks
                for (ti, &threshold) in thresholds.iter().enumerate() {
                    if xp >= threshold && tech.tier <= ti as u32 {
                        let choice = rng.random_range(0..=2u32) as usize; // AI picks randomly
                        apply_tech(&mut tech, ti as u32 + 1, choice, &mut deck);
                        // Resize hand
                        while hand.cards.len() < cfg.hand_size + tech.hand_bonus {
                            hand.cards.push(None);
                        }
                        hand.fill_from_deck(&mut deck);
                    }
                }
            }

            progress.turn += 1;
            total_turns += 1;

            // Enemy turns
            for _ in 0..emoves {
                if let Some((_, to, cap)) = execute_enemy_turn(&mut board, &mut eti, stage) {
                    if cap.is_some() {
                        total_lost += 1; ss.lost += 1; total_tension += 1; ss.tension += 1;
                    } else {
                        let et = if let Some(TileContent::Enemy(t)) = board.get(to) { t } else { PieceType::Pawn };
                        if !board.calculate_enemy_captures(to, et).is_empty() {
                            total_tension += 1; ss.tension += 1;
                        }
                    }
                }
            }

            if progress.max_turns.saturating_sub(progress.turn) <= 1 && board.enemy_count() > 0 {
                total_tension += 1; ss.tension += 1;
            }

            if board.enemy_count() == 0 {
                ss.cleared = true;
                all_stages.push(ss);
                progress.multiplier *= 1.2; // stage clear multiplier
                break;
            }
            if progress.turn >= progress.max_turns {
                all_stages.push(ss);
                return RunResult { won: false, score: total_score, waves: stage-1, turns: total_turns, tension: total_tension, lost: total_lost, caps: total_caps, max_tier: tech.tier, stages: all_stages };
            }
        }
    }

    RunResult { won: true, score: total_score, waves: cfg.num_stages, turns: total_turns, tension: total_tension, lost: total_lost, caps: total_caps, max_tier: tech.tier, stages: all_stages }
}

fn find_empty(board: &BoardState, rng: &mut impl Rng) -> Option<BoardPos> {
    let mut v = Vec::new();
    for r in 0..5 { for c in 0..5 {
        let p = BoardPos::new(c, r);
        if board.is_empty(p) { v.push(p); }
    }}
    v.choose(rng).copied()
}

fn spawn_in(board: &mut BoardState, n: usize, pool: &[PieceType], rng: &mut impl Rng) {
    for _ in 0..n {
        if let Some(p) = find_empty(board, rng) {
            let pt = pool.choose(rng).copied().unwrap_or(PieceType::Pawn);
            board.set(p, Some(TileContent::Enemy(pt)));
        }
    }
}

enum Act { Place(usize, BoardPos), Move(BoardPos, BoardPos), None }

fn pick(board: &BoardState, hand: &Hand, modifiers: &ActiveModifiers, traps: &[BoardPos]) -> Act {
    let mut bs = i32::MIN; let mut ba = Act::None;
    for (hi, card) in hand.cards.iter().enumerate() {
        let Some(pt) = card else { continue };
        let eff = if *pt == PieceType::Pawn { modifiers.pawn_upgrade().unwrap_or(*pt) } else { *pt };
        for r in 0..5 { for c in 0..5 {
            let pos = BoardPos::new(c, r);
            if !board.is_empty(pos) { continue; }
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
    for (fp, ft) in &board.friendly_positions() {
        for d in &board.valid_moves_for_friendly(*fp, *ft) {
            let tp = if traps.contains(d) { -80 } else { 0 };
            let mut s = tp;
            if let Some(TileContent::Enemy(et)) = board.get(*d) { s += 100 + et.value() * 20; }
            if let Some(cl) = board.enemy_positions().iter().map(|(ep,_)| (d.col-ep.col).abs()+(d.row-ep.row).abs()).min() { s += (8-cl)*5; }
            if s > bs { bs = s; ba = Act::Move(*fp, *d); }
        }
    }
    ba
}

// === Main ===

fn main() {
    let samples: usize = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(2000);
    let mut rng = rand::rng();

    struct V { cfg: Cfg, win_pct: f64, avg_score: f64, avg_turns: f64, avg_tension: f64, avg_lost: f64, avg_waves: f64, avg_tier: f64, stage_tension: Vec<f64>, stage_caps: Vec<f64>, stage_xp: Vec<f64>, stage_tier: Vec<f64> }
    let mut viable: Vec<V> = Vec::new();

    eprintln!("Tech Tree Monte Carlo: {} samples x {} runs", samples, RUNS_PER);

    for i in 0..samples {
        if i % 100 == 0 || i == samples - 1 {
            eprint!("\r  [{}/{}] found {} viable ({:.1}%)", i, samples, viable.len(), if i > 0 { viable.len() as f64 / i as f64 * 100.0 } else { 0.0 });
        }

        let cfg = Cfg::random(&mut rng);
        let results: Vec<RunResult> = (0..RUNS_PER).map(|_| simulate(&cfg)).collect();
        let n = RUNS_PER as f64;
        let wp = results.iter().filter(|r| r.won).count() as f64 / n * 100.0;

        if wp >= WIN_LO && wp <= WIN_HI {
            let ms = cfg.num_stages as usize;
            let mut st = vec![0.0f64; ms]; let mut sc = vec![0.0f64; ms]; let mut sx = vec![0.0f64; ms]; let mut stier = vec![0.0f64; ms];
            let mut cnt = vec![0usize; ms];
            for r in &results { for (si, ss) in r.stages.iter().enumerate() { if si < ms {
                st[si] += ss.tension as f64; sc[si] += ss.caps as f64; sx[si] += ss.xp_at_start as f64; stier[si] += ss.tier_at_start as f64; cnt[si] += 1;
            }}}
            for si in 0..ms { if cnt[si] > 0 { let c = cnt[si] as f64; st[si] /= c; sc[si] /= c; sx[si] /= c; stier[si] /= c; } }

            viable.push(V {
                cfg, win_pct: wp,
                avg_score: results.iter().map(|r| r.score as f64).sum::<f64>() / n,
                avg_turns: results.iter().map(|r| r.turns as f64).sum::<f64>() / n,
                avg_tension: results.iter().map(|r| r.tension as f64).sum::<f64>() / n,
                avg_lost: results.iter().map(|r| r.lost as f64).sum::<f64>() / n,
                avg_waves: results.iter().map(|r| r.waves as f64).sum::<f64>() / n,
                avg_tier: results.iter().map(|r| r.max_tier as f64).sum::<f64>() / n,
                stage_tension: st, stage_caps: sc, stage_xp: sx, stage_tier: stier,
            });
        }
    }

    eprintln!("\n");
    println!("{}", "=".repeat(90));
    println!("TECH TREE MONTE CARLO: {} viable / {} ({:.1}%)", viable.len(), samples, viable.len() as f64 / samples as f64 * 100.0);
    println!("{}\n", "=".repeat(90));

    if viable.is_empty() { println!("No viable configs."); return; }

    // Per-stage averages
    let max_s = viable.iter().map(|v| v.stage_tension.len()).max().unwrap_or(0);
    println!("=== PER-STAGE AVERAGES (viable configs) ===\n");
    println!("{:<8} {:>8} {:>8} {:>8} {:>8}", "Stage", "Tension", "Caps", "XP@start", "Tier@start");
    println!("{}", "-".repeat(48));
    for si in 0..max_s {
        let vals: Vec<&V> = viable.iter().filter(|v| si < v.stage_tension.len()).collect();
        if vals.is_empty() { continue; }
        let n = vals.len() as f64;
        println!("Stage {:>2}  {:>7.2}  {:>7.2}  {:>7.1}  {:>7.2}",
            si + 1,
            vals.iter().map(|v| v.stage_tension[si]).sum::<f64>() / n,
            vals.iter().map(|v| v.stage_caps[si]).sum::<f64>() / n,
            vals.iter().map(|v| v.stage_xp[si]).sum::<f64>() / n,
            vals.iter().map(|v| v.stage_tier[si]).sum::<f64>() / n);
    }

    // Key parameters
    println!("\n=== KEY PARAMETERS ===\n");
    let pf = |name: &str, vals: &[f64]| {
        if vals.is_empty() { return; }
        let n = vals.len() as f64;
        let mean = vals.iter().sum::<f64>() / n;
        let mut s = vals.to_vec(); s.sort_by(|a,b| a.partial_cmp(b).unwrap());
        println!("  {:<25} mean={:>6.1}  median={:>6.1}  range=[{:.1}, {:.1}]",
            name, mean, s[s.len()/2], s[0], s[s.len()-1]);
    };

    pf("start_deck_size", &viable.iter().map(|v| (v.cfg.start_pawns + v.cfg.start_knights + v.cfg.start_bishops) as f64).collect::<Vec<_>>());
    pf("hand_size", &viable.iter().map(|v| v.cfg.hand_size as f64).collect::<Vec<_>>());
    pf("t1_xp", &viable.iter().map(|v| v.cfg.t1_xp as f64).collect::<Vec<_>>());
    pf("t2_xp", &viable.iter().map(|v| v.cfg.t2_xp as f64).collect::<Vec<_>>());
    pf("t3_xp", &viable.iter().map(|v| v.cfg.t3_xp as f64).collect::<Vec<_>>());
    pf("t4_xp", &viable.iter().map(|v| v.cfg.t4_xp as f64).collect::<Vec<_>>());
    pf("t5_xp", &viable.iter().map(|v| v.cfg.t5_xp as f64).collect::<Vec<_>>());
    pf("avg_tier_reached", &viable.iter().map(|v| v.avg_tier).collect::<Vec<_>>());
    pf("num_stages", &viable.iter().map(|v| v.cfg.num_stages as f64).collect::<Vec<_>>());
    pf("base_turns", &viable.iter().map(|v| v.cfg.stage_base_turns as f64).collect::<Vec<_>>());
    pf("base_enemies", &viable.iter().map(|v| v.cfg.stage_base_enemies as f64).collect::<Vec<_>>());
    pf("enemy_growth", &viable.iter().map(|v| v.cfg.stage_enemy_growth as f64).collect::<Vec<_>>());
    pf("2x_from", &viable.iter().map(|v| v.cfg.stage_2x_from as f64).collect::<Vec<_>>());

    // Top 5 with stage breakdown
    println!("\n=== TOP 5 MOST TENSE (with early tension) ===\n");
    // Sort by: early tension (S1+S2) high + overall tension high
    viable.sort_by(|a, b| {
        let ea = a.stage_tension.get(0).unwrap_or(&0.0) + a.stage_tension.get(1).unwrap_or(&0.0);
        let eb = b.stage_tension.get(0).unwrap_or(&0.0) + b.stage_tension.get(1).unwrap_or(&0.0);
        let sa = ea * 3.0 + a.avg_tension; // weight early tension 3x
        let sb = eb * 3.0 + b.avg_tension;
        sb.partial_cmp(&sa).unwrap()
    });

    for (i, v) in viable.iter().take(5).enumerate() {
        println!("#{}: win={:.0}% turns={:.0} tension={:.1} lost={:.1} tier={:.1} deck_start={}",
            i+1, v.win_pct, v.avg_turns, v.avg_tension, v.avg_lost, v.avg_tier,
            v.cfg.start_pawns + v.cfg.start_knights + v.cfg.start_bishops);
        println!("   stages={} enemies={:.0}+{:.1} turns={}-{:.1} 2x@{} hand={} bombs={} traps={}",
            v.cfg.num_stages, v.cfg.stage_base_enemies, v.cfg.stage_enemy_growth,
            v.cfg.stage_base_turns, v.cfg.stage_turn_decay, v.cfg.stage_2x_from,
            v.cfg.hand_size, v.cfg.bombs_per_stage, v.cfg.traps_per_stage);
        println!("   XP thresholds: T1={} T2={} T3={} T4={} T5={}",
            v.cfg.t1_xp, v.cfg.t2_xp, v.cfg.t3_xp, v.cfg.t4_xp, v.cfg.t5_xp);
        print!("   tension/stage: ");
        for (si, t) in v.stage_tension.iter().enumerate() { print!("S{}={:.1} ", si+1, t); }
        println!();
        print!("   tier@stage:    ");
        for (si, t) in v.stage_tier.iter().enumerate() { print!("S{}={:.1} ", si+1, t); }
        println!("\n");
    }
}
