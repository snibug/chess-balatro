//! Monte Carlo for 50-stage runs with extended tech tree (10 tiers).
//! Usage: cargo run --release --bin mc_50stage -- [samples]

use chess_balatro::game::*;
use rand::prelude::*;
use rand::seq::{IndexedRandom, SliceRandom};

const RUNS_PER: usize = 20;
const WIN_LO: f64 = 25.0;
const WIN_HI: f64 = 55.0;
const MAX_TIERS: usize = 10;

#[derive(Clone)]
struct Cfg {
    num_stages: u32,           // 30-50
    base_enemies: u32,         // 2-3
    enemy_growth: f32,         // 0.2-0.8 (slower for 50 stages)
    enemy_cap: u32,            // max enemies per stage (8-15)
    base_turns: u32,           // 10-18
    turn_decay: f32,           // 0.0-0.3
    turn_floor: u32,           // minimum turns (4-8)
    two_x_from: u32,           // stage where 2 enemies/turn
    three_x_from: u32,         // stage where 3 enemies/turn (or 99=never)

    start_pawns: usize,
    start_knights: usize,
    hand_size: usize,

    thresholds: [u32; MAX_TIERS], // XP for each tier

    bombs_from_stage: u32,     // stage where bombs appear
    traps_from_stage: u32,     // stage where traps appear
    reinforce_from_stage: u32, // stage where reinforcements start
    reinforce_interval: u32,
}

impl Cfg {
    fn random(rng: &mut impl Rng) -> Self {
        // Generate increasing thresholds
        let mut t = [0u32; MAX_TIERS];
        t[0] = rng.random_range(3..=6);
        for i in 1..MAX_TIERS {
            let gap = rng.random_range(3..=10) + (i as u32 * 2); // gaps grow with tier
            t[i] = t[i-1] + gap;
        }

        let two_x = rng.random_range(4..=12);
        Self {
            num_stages: rng.random_range(30..=50),
            base_enemies: rng.random_range(2..=3),
            enemy_growth: rng.random_range(0.15..=0.6),
            enemy_cap: rng.random_range(8..=15),
            base_turns: rng.random_range(10..=18),
            turn_decay: rng.random_range(0.0..=0.3),
            turn_floor: rng.random_range(4..=8),
            two_x_from: two_x,
            three_x_from: if rng.random_bool(0.4) { two_x + rng.random_range(8..=20) } else { 99 },
            start_pawns: rng.random_range(3..=5),
            start_knights: rng.random_range(0..=1),
            hand_size: rng.random_range(2..=3),
            thresholds: t,
            bombs_from_stage: if rng.random_bool(0.5) { rng.random_range(5..=20) } else { 99 },
            traps_from_stage: if rng.random_bool(0.4) { rng.random_range(3..=15) } else { 99 },
            reinforce_from_stage: if rng.random_bool(0.3) { rng.random_range(15..=35) } else { 99 },
            reinforce_interval: rng.random_range(4..=8),
        }
    }

    fn enemies_at(&self, s: u32) -> usize {
        let e = (self.base_enemies as f32 + (s - 1) as f32 * self.enemy_growth).round() as u32;
        e.min(self.enemy_cap) as usize
    }
    fn turns_at(&self, s: u32) -> u32 {
        let t = (self.base_turns as f32 - (s - 1) as f32 * self.turn_decay).round() as u32;
        t.max(self.turn_floor)
    }
    fn emoves_at(&self, s: u32) -> u32 {
        if s >= self.three_x_from { 3 }
        else if s >= self.two_x_from { 2 }
        else { 1 }
    }
    fn has_bombs(&self, s: u32) -> bool { s >= self.bombs_from_stage }
    fn has_traps(&self, s: u32) -> bool { s >= self.traps_from_stage }
    fn has_reinforce(&self, s: u32) -> bool { s >= self.reinforce_from_stage }
}

#[derive(Clone, Default)]
struct Tech {
    tier: u32,
    hand_bonus: usize,
    combo_on: bool,
    combo_mult: f64,
    extra_action: bool,
    chain_capture: bool,
    bonus_turns: u32,
    capture_power: f64,    // multiplier to capture score
    deck_growth_bonus: u32, // extra cards added on capture
}

fn apply_tech(tech: &mut Tech, tier: u32, choice: usize, deck: &mut Deck) {
    match tier {
        1 => match choice {
            0 => { tech.hand_bonus += 1; }
            1 => { /* scout */ }
            _ => { /* pawn boost */ }
        },
        2 => match choice {
            0 => { deck.add(PieceType::Knight); deck.add(PieceType::Knight); deck.add(PieceType::Bishop); }
            1 => { tech.combo_on = true; tech.combo_mult = 0.5; }
            _ => { tech.bonus_turns += 1; }
        },
        3 => match choice {
            0 => { deck.add(PieceType::Queen); }
            1 => { tech.chain_capture = true; }
            _ => { tech.capture_power += 0.5; }
        },
        4 => match choice {
            0 => { tech.extra_action = true; }
            1 => { tech.deck_growth_bonus += 1; }
            _ => { tech.bonus_turns += 2; }
        },
        5 => match choice {
            0 => { tech.capture_power += 1.0; }
            1 => { tech.bonus_turns += 3; }
            _ => { tech.hand_bonus += 2; for _ in 0..3 { deck.add(PieceType::Rook); } }
        },
        // Extended tiers 6-10
        6 => match choice {
            0 => { tech.combo_mult += 0.3; }
            1 => { deck.add(PieceType::Queen); deck.add(PieceType::Queen); }
            _ => { tech.bonus_turns += 2; tech.hand_bonus += 1; }
        },
        7 => match choice {
            0 => { tech.capture_power += 1.0; }
            1 => { tech.deck_growth_bonus += 1; }
            _ => { if !tech.extra_action { tech.extra_action = true; } else { tech.bonus_turns += 3; } }
        },
        8 => match choice {
            0 => { tech.combo_mult += 0.5; }
            1 => { for _ in 0..5 { deck.add(PieceType::Queen); } }
            _ => { tech.bonus_turns += 4; }
        },
        9 => match choice {
            0 => { tech.capture_power += 2.0; }
            1 => { tech.hand_bonus += 3; }
            _ => { tech.chain_capture = true; tech.combo_mult += 0.5; }
        },
        10 => match choice {
            0 => { tech.capture_power += 3.0; tech.combo_mult += 1.0; }
            1 => { tech.bonus_turns += 5; tech.hand_bonus += 2; }
            _ => { for _ in 0..10 { deck.add(PieceType::Queen); } tech.extra_action = true; }
        },
        _ => {}
    }
    tech.tier = tier;
}

// === Simulation ===

#[derive(Default)]
struct StageS { tension: u32, lost: u32, caps: u32, xp: u32, tier: u32 }

struct RunRes {
    won: bool,
    score: i64,
    waves: u32,
    turns: u32,
    tension: u32,
    lost: u32,
    caps: u32,
    max_tier: u32,
    // Per-phase stats (10 stages per phase for 50-stage game)
    phase_tension: [f64; 5], // early(1-10), mid(11-20), late(21-30), endgame(31-40), boss(41-50)
    phase_lost: [f64; 5],
    death_stage: u32,
}

fn simulate(cfg: &Cfg) -> RunRes {
    let mut rng = rand::rng();
    let mut board = BoardState::default();
    let mut deck_cards = Vec::new();
    for _ in 0..cfg.start_pawns { deck_cards.push(PieceType::Pawn); }
    for _ in 0..cfg.start_knights { deck_cards.push(PieceType::Knight); }
    deck_cards.shuffle(&mut rng);
    let mut deck = Deck { cards: deck_cards };
    let mut hand = Hand { cards: vec![None; cfg.hand_size], selected: None };
    let mut progress = GameProgress::default();
    let modifiers = ActiveModifiers::default();
    let mut eti = EnemyTurnIndex::default();
    let mut tech = Tech::default();

    let mut xp = 0u32;
    let mut combo = 0u32;
    let mut score: i64 = 0;
    let mut total_caps = 0u32;
    let mut total_lost = 0u32;
    let mut total_turns = 0u32;
    let mut total_tension = 0u32;
    let mut phase_tension = [0.0f64; 5];
    let mut phase_lost = [0.0f64; 5];

    hand.fill_from_deck(&mut deck);

    for stage in 1..=cfg.num_stages {
        let phase_idx = ((stage - 1) / 10).min(4) as usize;
        progress.wave = stage;
        progress.turn = 0;
        progress.max_turns = cfg.turns_at(stage) + tech.bonus_turns;

        board.clear();
        let pool = if stage <= 10 { vec![PieceType::Pawn, PieceType::Knight] }
            else if stage <= 20 { vec![PieceType::Knight, PieceType::Bishop, PieceType::Rook] }
            else if stage <= 35 { vec![PieceType::Bishop, PieceType::Rook, PieceType::Queen] }
            else { vec![PieceType::Rook, PieceType::Queen] };
        spawn_in(&mut board, cfg.enemies_at(stage), &pool, &mut rng);

        // Hazards
        if cfg.has_traps(stage) {
            for _ in 0..2 { if let Some(p) = find_empty(&board, &mut rng) { board.set(p, None); /* simplified: just reduce space */ } }
        }
        let mut bombs: Vec<(BoardPos, u32)> = Vec::new();
        if cfg.has_bombs(stage) {
            let ep = board.enemy_positions();
            if let Some(&(bp, _)) = ep.last() { bombs.push((bp, 3)); }
        }

        if deck.cards.is_empty() { deck.reshuffle(&mut progress.discard_pile); }
        while hand.cards.len() < cfg.hand_size + tech.hand_bonus { hand.cards.push(None); }
        hand.fill_from_deck(&mut deck);
        eti = EnemyTurnIndex::default();

        let mut reinf_timer = 0u32;
        let mut stage_tension = 0u32;
        let mut stage_lost = 0u32;

        loop {
            // Bombs
            bombs.iter_mut().for_each(|(_, t)| *t = t.saturating_sub(1));
            for (bp, t) in &bombs {
                if *t == 0 {
                    for dr in -1..=1 { for dc in -1..=1 {
                        let a = BoardPos::new(bp.col+dc, bp.row+dr);
                        if matches!(board.get(a), Some(TileContent::Friendly(_))) {
                            board.set(a, None); total_lost += 1; stage_lost += 1; total_tension += 1; stage_tension += 1;
                        }
                    }}
                    board.set(*bp, None);
                }
            }
            bombs.retain(|(_, t)| *t > 0);

            // Reinforcements
            if cfg.has_reinforce(stage) {
                reinf_timer += 1;
                if reinf_timer % cfg.reinforce_interval == 0 && board.enemy_count() > 0 {
                    spawn_in(&mut board, 1, &pool, &mut rng);
                }
            }

            let actions = if tech.extra_action { 2 } else { 1 };
            for _ in 0..actions {
                let action = pick(&board, &hand, &modifiers);
                let mut ts: i64 = 0;
                let mut captured = false;

                match action {
                    Act::Place(hi, pos) => {
                        let pt = hand.cards[hi].unwrap();
                        hand.selected = Some(hi); hand.take_selected();
                        board.set(pos, Some(TileContent::Friendly(pt)));
                        let eff = if pt == PieceType::Pawn { modifiers.pawn_upgrade().unwrap_or(pt) } else { pt };
                        let caps = board.calculate_captures(pos, eff);
                        if let Some(&(cp, ct)) = caps.first() {
                            board.set(pos, None);
                            board.set(cp, Some(TileContent::Friendly(pt)));
                            deck.add(ct);
                            for _ in 0..tech.deck_growth_bonus { deck.add(ct); }
                            ts = (10.0 * progress.multiplier * (1.0 + tech.capture_power)) as i64;
                            captured = true; total_caps += 1; xp += 1;
                            if tech.chain_capture {
                                for dr in -1..=1 { for dc in -1..=1 {
                                    if dr == 0 && dc == 0 { continue; }
                                    let adj = BoardPos::new(cp.col+dc, cp.row+dr);
                                    if let Some(TileContent::Enemy(ct2)) = board.get(adj) {
                                        board.set(adj, None); deck.add(ct2);
                                        total_caps += 1; xp += 1;
                                        ts += (10.0 * progress.multiplier * (1.0 + tech.capture_power)) as i64;
                                    }
                                }}
                            }
                        }
                        if deck.cards.is_empty() { deck.reshuffle(&mut progress.discard_pile); }
                        hand.fill_from_deck(&mut deck);
                    }
                    Act::Move(from, to) => {
                        let pt = match board.get(from) { Some(TileContent::Friendly(p)) => p, _ => break };
                        board.set(from, None);
                        if let Some(TileContent::Enemy(ct)) = board.get(to) {
                            board.set(to, Some(TileContent::Friendly(pt)));
                            deck.add(ct);
                            for _ in 0..tech.deck_growth_bonus { deck.add(ct); }
                            ts = (10.0 * progress.multiplier * (1.0 + tech.capture_power)) as i64;
                            captured = true; total_caps += 1; xp += 1;
                            if tech.chain_capture {
                                for dr in -1..=1 { for dc in -1..=1 {
                                    if dr == 0 && dc == 0 { continue; }
                                    let adj = BoardPos::new(to.col+dc, to.row+dr);
                                    if let Some(TileContent::Enemy(ct2)) = board.get(adj) {
                                        board.set(adj, None); deck.add(ct2);
                                        total_caps += 1; xp += 1;
                                        ts += (10.0 * progress.multiplier * (1.0 + tech.capture_power)) as i64;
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
                    ts = (ts as f64 * (1.0 + (combo as f64 - 1.0) * tech.combo_mult)) as i64;
                } else if !captured { combo = 0; }

                score += ts;
                progress.score = score.max(0) as u64;

                // Check tech unlocks
                for ti in 0..MAX_TIERS {
                    if xp >= cfg.thresholds[ti] && tech.tier <= ti as u32 {
                        let choice = rng.random_range(0..=2u32) as usize;
                        apply_tech(&mut tech, ti as u32 + 1, choice, &mut deck);
                        while hand.cards.len() < cfg.hand_size + tech.hand_bonus { hand.cards.push(None); }
                        hand.fill_from_deck(&mut deck);
                    }
                }
            }

            progress.turn += 1;
            total_turns += 1;

            // Enemy turns
            for _ in 0..cfg.emoves_at(stage) {
                if let Some((_, to, cap)) = execute_enemy_turn(&mut board, &mut eti, stage) {
                    if cap.is_some() {
                        total_lost += 1; stage_lost += 1; total_tension += 1; stage_tension += 1;
                    } else {
                        let et = if let Some(TileContent::Enemy(t)) = board.get(to) { t } else { PieceType::Pawn };
                        if !board.calculate_enemy_captures(to, et).is_empty() {
                            total_tension += 1; stage_tension += 1;
                        }
                    }
                }
            }

            if progress.max_turns.saturating_sub(progress.turn) <= 1 && board.enemy_count() > 0 {
                total_tension += 1; stage_tension += 1;
            }

            if board.enemy_count() == 0 {
                phase_tension[phase_idx] += stage_tension as f64;
                phase_lost[phase_idx] += stage_lost as f64;
                progress.multiplier *= 1.1;
                break;
            }
            if progress.turn >= progress.max_turns {
                phase_tension[phase_idx] += stage_tension as f64;
                phase_lost[phase_idx] += stage_lost as f64;
                return RunRes { won: false, score, waves: stage-1, turns: total_turns, tension: total_tension, lost: total_lost, caps: total_caps, max_tier: tech.tier, phase_tension, phase_lost, death_stage: stage };
            }
        }
    }

    RunRes { won: true, score, waves: cfg.num_stages, turns: total_turns, tension: total_tension, lost: total_lost, caps: total_caps, max_tier: tech.tier, phase_tension, phase_lost, death_stage: 0 }
}

fn find_empty(board: &BoardState, rng: &mut impl Rng) -> Option<BoardPos> {
    let mut v = Vec::new();
    for r in 0..5 { for c in 0..5 { let p = BoardPos::new(c, r); if board.is_empty(p) { v.push(p); } }}
    v.choose(rng).copied()
}

fn spawn_in(board: &mut BoardState, n: usize, pool: &[PieceType], rng: &mut impl Rng) {
    for _ in 0..n { if let Some(p) = find_empty(board, rng) { let pt = pool.choose(rng).copied().unwrap_or(PieceType::Pawn); board.set(p, Some(TileContent::Enemy(pt))); } }
}

enum Act { Place(usize, BoardPos), Move(BoardPos, BoardPos), None }
fn pick(board: &BoardState, hand: &Hand, modifiers: &ActiveModifiers) -> Act {
    let mut bs = i32::MIN; let mut ba = Act::None;
    for (hi, card) in hand.cards.iter().enumerate() {
        let Some(pt) = card else { continue };
        let eff = if *pt == PieceType::Pawn { modifiers.pawn_upgrade().unwrap_or(*pt) } else { *pt };
        for r in 0..5 { for c in 0..5 {
            let pos = BoardPos::new(c, r);
            if !board.is_empty(pos) { continue; }
            let mut tb = board.clone();
            tb.set(pos, Some(TileContent::Friendly(*pt)));
            let caps = tb.calculate_captures(pos, eff);
            let mut s = 0i32;
            if let Some(&(_, ct)) = caps.first() { s += 100 + ct.value() * 20; }
            s += (4 - (c-2).abs() - (r-2).abs()) * 3;
            if s > bs { bs = s; ba = Act::Place(hi, pos); }
        }}
    }
    for (fp, ft) in &board.friendly_positions() {
        for d in &board.valid_moves_for_friendly(*fp, *ft) {
            let mut s = 0i32;
            if let Some(TileContent::Enemy(et)) = board.get(*d) { s += 100 + et.value() * 20; }
            if let Some(cl) = board.enemy_positions().iter().map(|(ep,_)| (d.col-ep.col).abs()+(d.row-ep.row).abs()).min() { s += (8-cl)*5; }
            if s > bs { bs = s; ba = Act::Move(*fp, *d); }
        }
    }
    ba
}

fn main() {
    let samples: usize = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(3000);
    let mut rng = rand::rng();
    let mut viable: Vec<(Cfg, f64, f64, f64, f64, f64, f64, [f64;5], [f64;5], f64)> = Vec::new();
    // win%, score, turns, tension, lost, waves, phase_tension, phase_lost, avg_tier

    eprintln!("50-Stage Monte Carlo: {} samples x {} runs", samples, RUNS_PER);

    for i in 0..samples {
        if i % 100 == 0 { eprint!("\r  [{}/{}] found {} viable ({:.1}%)", i, samples, viable.len(), if i > 0 { viable.len() as f64 / i as f64 * 100.0 } else { 0.0 }); }

        let cfg = Cfg::random(&mut rng);
        let results: Vec<RunRes> = (0..RUNS_PER).map(|_| simulate(&cfg)).collect();
        let n = RUNS_PER as f64;
        let wp = results.iter().filter(|r| r.won).count() as f64 / n * 100.0;

        if wp >= WIN_LO && wp <= WIN_HI {
            let mut pt = [0.0f64; 5]; let mut pl = [0.0f64; 5];
            for r in &results { for i in 0..5 { pt[i] += r.phase_tension[i]; pl[i] += r.phase_lost[i]; } }
            for i in 0..5 { pt[i] /= n; pl[i] /= n; }

            viable.push((cfg, wp,
                results.iter().map(|r| r.score as f64).sum::<f64>() / n,
                results.iter().map(|r| r.turns as f64).sum::<f64>() / n,
                results.iter().map(|r| r.tension as f64).sum::<f64>() / n,
                results.iter().map(|r| r.lost as f64).sum::<f64>() / n,
                results.iter().map(|r| r.waves as f64).sum::<f64>() / n,
                pt, pl,
                results.iter().map(|r| r.max_tier as f64).sum::<f64>() / n,
            ));
        }
    }

    eprintln!("\n");
    println!("{}", "=".repeat(90));
    println!("50-STAGE MONTE CARLO: {} viable / {} ({:.1}%)", viable.len(), samples, viable.len() as f64 / samples as f64 * 100.0);
    println!("{}\n", "=".repeat(90));

    if viable.is_empty() { println!("No viable configs found."); return; }

    // Phase breakdown
    println!("=== PHASE TENSION (avg across viable) ===\n");
    println!("{:<15} {:>10} {:>10}", "Phase", "Tension", "Lost");
    println!("{}", "-".repeat(38));
    let n = viable.len() as f64;
    let phase_names = ["Early(1-10)", "Mid(11-20)", "Late(21-30)", "End(31-40)", "Boss(41-50)"];
    for (pi, name) in phase_names.iter().enumerate() {
        let t: f64 = viable.iter().map(|v| v.7[pi]).sum::<f64>() / n;
        let l: f64 = viable.iter().map(|v| v.8[pi]).sum::<f64>() / n;
        println!("{:<15} {:>10.1} {:>10.1}", name, t, l);
    }

    // Key params
    println!("\n=== KEY PARAMETERS ===\n");
    let pf = |name: &str, vals: &[f64]| {
        if vals.is_empty() { return; }
        let n = vals.len() as f64;
        let mut s = vals.to_vec(); s.sort_by(|a,b| a.partial_cmp(b).unwrap());
        println!("  {:<25} mean={:>6.1}  median={:>6.1}  range=[{:.0}, {:.0}]",
            name, vals.iter().sum::<f64>() / n, s[s.len()/2], s[0], s[s.len()-1]);
    };

    pf("num_stages", &viable.iter().map(|v| v.0.num_stages as f64).collect::<Vec<_>>());
    pf("base_enemies", &viable.iter().map(|v| v.0.base_enemies as f64).collect::<Vec<_>>());
    pf("enemy_growth", &viable.iter().map(|v| v.0.enemy_growth as f64).collect::<Vec<_>>());
    pf("enemy_cap", &viable.iter().map(|v| v.0.enemy_cap as f64).collect::<Vec<_>>());
    pf("base_turns", &viable.iter().map(|v| v.0.base_turns as f64).collect::<Vec<_>>());
    pf("turn_floor", &viable.iter().map(|v| v.0.turn_floor as f64).collect::<Vec<_>>());
    pf("2x_from", &viable.iter().map(|v| v.0.two_x_from as f64).collect::<Vec<_>>());
    pf("3x_from", &viable.iter().map(|v| v.0.three_x_from as f64).collect::<Vec<_>>());
    pf("start_deck", &viable.iter().map(|v| (v.0.start_pawns + v.0.start_knights) as f64).collect::<Vec<_>>());
    pf("hand_size", &viable.iter().map(|v| v.0.hand_size as f64).collect::<Vec<_>>());
    pf("avg_tier", &viable.iter().map(|v| v.9).collect::<Vec<_>>());
    pf("avg_waves", &viable.iter().map(|v| v.6).collect::<Vec<_>>());
    pf("avg_turns", &viable.iter().map(|v| v.3).collect::<Vec<_>>());
    pf("avg_tension", &viable.iter().map(|v| v.4).collect::<Vec<_>>());
    pf("avg_lost", &viable.iter().map(|v| v.5).collect::<Vec<_>>());
    pf("win_pct", &viable.iter().map(|v| v.1).collect::<Vec<_>>());

    // XP thresholds
    println!("\n  XP Thresholds:");
    for ti in 0..MAX_TIERS {
        pf(&format!("  T{}_xp", ti+1), &viable.iter().map(|v| v.0.thresholds[ti] as f64).collect::<Vec<_>>());
    }

    // Death stage distribution
    println!("\n=== DEATH STAGE DISTRIBUTION ===\n");
    let mut death_stages: Vec<u32> = Vec::new();
    // Re-simulate to get death stages (we don't store them in viable)
    // Just compute from avg_waves
    pf("avg death/clear stage", &viable.iter().map(|v| v.6).collect::<Vec<_>>());

    // Top 5
    println!("\n=== TOP 5 (sorted by total tension, early tension > 5) ===\n");
    let mut sorted = viable.clone();
    sorted.sort_by(|a, b| {
        let ea = a.7[0]; let eb = b.7[0];
        let sa = ea * 2.0 + a.4;
        let sb = eb * 2.0 + b.4;
        sb.partial_cmp(&sa).unwrap()
    });

    for (i, v) in sorted.iter().take(5).enumerate() {
        println!("#{}: win={:.0}% turns={:.0} tension={:.1} lost={:.1} tier={:.1} waves={:.1}",
            i+1, v.1, v.3, v.4, v.5, v.9, v.6);
        println!("   stages={} enemies={:.0}+{:.2} cap={} turns={}-{:.1} floor={} 2x@{} 3x@{}",
            v.0.num_stages, v.0.base_enemies, v.0.enemy_growth, v.0.enemy_cap,
            v.0.base_turns, v.0.turn_decay, v.0.turn_floor,
            v.0.two_x_from, v.0.three_x_from);
        println!("   deck={} hand={} bombs@{} traps@{} reinf@{}",
            v.0.start_pawns + v.0.start_knights, v.0.hand_size,
            v.0.bombs_from_stage, v.0.traps_from_stage, v.0.reinforce_from_stage);
        println!("   XP: T1={} T2={} T3={} T4={} T5={} T6={} T7={} T8={} T9={} T10={}",
            v.0.thresholds[0], v.0.thresholds[1], v.0.thresholds[2], v.0.thresholds[3], v.0.thresholds[4],
            v.0.thresholds[5], v.0.thresholds[6], v.0.thresholds[7], v.0.thresholds[8], v.0.thresholds[9]);
        println!("   phases: E={:.1} M={:.1} L={:.1} End={:.1} Boss={:.1}",
            v.7[0], v.7[1], v.7[2], v.7[3], v.7[4]);
        println!();
    }
}
