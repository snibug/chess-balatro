//! Monte Carlo: Pawn-only start, placement zone restriction, piece unlock tech tree.
//! Usage: cargo run --release --bin mc_pawnstart -- [samples]

use chess_balatro::game::*;
use rand::prelude::*;
use rand::seq::{IndexedRandom, SliceRandom};

const RUNS_PER: usize = 20;
const WIN_LO: f64 = 25.0;
const WIN_HI: f64 = 55.0;
const MAX_TIERS: usize = 10;

#[derive(Clone)]
struct Cfg {
    num_stages: u32,
    base_enemies: u32,
    enemy_growth: f32,
    enemy_cap: u32,
    base_turns: u32,
    turn_decay: f32,
    turn_floor: u32,
    two_x_from: u32,
    three_x_from: u32,

    start_pawns: usize,       // 3-6 (all pawns)
    hand_size: usize,         // 2-3
    start_placement_rows: u32, // 1, 2, or 3

    thresholds: [u32; MAX_TIERS],

    bombs_from: u32,
    traps_from: u32,
    reinforce_from: u32,
    reinforce_interval: u32,

    // Mid-stage spawning (war mode)
    war_spawn_from: u32,       // stage where mid-spawn starts
    war_spawn_interval: u32,   // every N turns, spawn enemies
    war_spawn_count: usize,    // how many to spawn each time
    war_spawn_growth: f32,     // +N spawn count per stage beyond war_spawn_from
}

impl Cfg {
    fn random(rng: &mut impl Rng) -> Self {
        let mut t = [0u32; MAX_TIERS];
        t[0] = rng.random_range(3..=5);
        for i in 1..MAX_TIERS {
            t[i] = t[i-1] + rng.random_range(3..=8) + (i as u32);
        }
        let two_x = rng.random_range(5..=15);
        Self {
            num_stages: rng.random_range(30..=50),
            base_enemies: rng.random_range(3..=5),       // was 2-3, now 3-5
            enemy_growth: rng.random_range(0.2..=0.8),   // was 0.15-0.5, now faster
            enemy_cap: rng.random_range(10..=18),         // was 8-14, now higher
            base_turns: rng.random_range(10..=16),
            turn_decay: rng.random_range(0.0..=0.2),
            turn_floor: rng.random_range(5..=8),
            two_x_from: two_x,
            three_x_from: if rng.random_bool(0.4) { two_x + rng.random_range(8..=15) } else { 99 },
            start_pawns: rng.random_range(3..=6),
            hand_size: rng.random_range(2..=3),
            start_placement_rows: rng.random_range(1..=3),
            thresholds: t,
            bombs_from: if rng.random_bool(0.4) { rng.random_range(8..=25) } else { 99 },
            traps_from: if rng.random_bool(0.3) { rng.random_range(5..=20) } else { 99 },
            reinforce_from: if rng.random_bool(0.3) { rng.random_range(15..=35) } else { 99 },
            reinforce_interval: rng.random_range(3..=6),
            war_spawn_from: rng.random_range(1..=10),    // earlier start
            war_spawn_interval: rng.random_range(2..=4), // was 2-6, now faster
            war_spawn_count: rng.random_range(1..=3),    // was 1-2, now up to 3
            war_spawn_growth: rng.random_range(0.0..=0.15), // slightly more growth
        }
    }
    fn enemies_at(&self, s: u32) -> usize { (self.base_enemies as f32 + (s-1) as f32 * self.enemy_growth).round().min(self.enemy_cap as f32) as usize }
    fn turns_at(&self, s: u32) -> u32 { (self.base_turns as f32 - (s-1) as f32 * self.turn_decay).round().max(self.turn_floor as f32) as u32 }
    fn emoves_at(&self, s: u32) -> u32 { if s >= self.three_x_from { 3 } else if s >= self.two_x_from { 2 } else { 1 } }
}

// === Tech tree with piece unlocks ===

#[derive(Clone, Default)]
struct Tech {
    tier: u32,
    hand_bonus: usize,
    placement_rows_bonus: u32,  // extra rows for placement
    combo_on: bool,
    combo_mult: f64,
    extra_action: bool,
    chain_capture: bool,
    bonus_turns: u32,
    capture_power: f64,
    deck_growth_bonus: u32,
    // Piece unlocks
    knight_unlocked: bool,
    bishop_unlocked: bool,
    rook_unlocked: bool,
    queen_unlocked: bool,
}

impl Tech {
    fn available_pieces(&self) -> Vec<PieceType> {
        let mut p = vec![PieceType::Pawn];
        if self.knight_unlocked { p.push(PieceType::Knight); }
        if self.bishop_unlocked { p.push(PieceType::Bishop); }
        if self.rook_unlocked { p.push(PieceType::Rook); }
        if self.queen_unlocked { p.push(PieceType::Queen); }
        p
    }
}

fn apply_tech(tech: &mut Tech, tier: u32, choice: usize, deck: &mut Deck) {
    match tier {
        // T1: First unlock - Knight or Hand+1 or Placement row
        1 => match choice {
            0 => { tech.knight_unlocked = true; deck.add(PieceType::Knight); deck.add(PieceType::Knight); }
            1 => { tech.hand_bonus += 1; }
            _ => { tech.placement_rows_bonus += 1; }
        },
        // T2: Bishop or Combo or more Knights
        2 => match choice {
            0 => { tech.bishop_unlocked = true; deck.add(PieceType::Bishop); deck.add(PieceType::Bishop); }
            1 => { tech.combo_on = true; tech.combo_mult = 0.5; }
            _ => { for _ in 0..3 { deck.add(PieceType::Knight); } tech.hand_bonus += 1; }
        },
        // T3: Rook or Chain capture or Placement expand
        3 => match choice {
            0 => { tech.rook_unlocked = true; deck.add(PieceType::Rook); deck.add(PieceType::Rook); }
            1 => { tech.chain_capture = true; }
            _ => { tech.placement_rows_bonus += 2; tech.bonus_turns += 1; }
        },
        // T4: Queen or Blitz or Capture power
        4 => match choice {
            0 => { tech.queen_unlocked = true; deck.add(PieceType::Queen); }
            1 => { tech.extra_action = true; }
            _ => { tech.capture_power += 1.0; tech.bonus_turns += 2; }
        },
        // T5: Power spike
        5 => match choice {
            0 => { deck.add(PieceType::Queen); deck.add(PieceType::Queen); tech.capture_power += 0.5; }
            1 => { tech.combo_mult += 0.5; tech.chain_capture = true; }
            _ => { tech.hand_bonus += 2; tech.bonus_turns += 3; }
        },
        // T6-T10: Scaling power
        6 => match choice {
            0 => { tech.capture_power += 1.0; tech.combo_mult += 0.3; }
            1 => { for _ in 0..3 { deck.add(PieceType::Rook); } tech.deck_growth_bonus += 1; }
            _ => { tech.bonus_turns += 3; tech.placement_rows_bonus += 1; }
        },
        7 => match choice {
            0 => { for _ in 0..3 { deck.add(PieceType::Queen); } }
            1 => { if !tech.extra_action { tech.extra_action = true; } else { tech.capture_power += 2.0; } }
            _ => { tech.combo_mult += 0.5; tech.hand_bonus += 1; }
        },
        8 => match choice {
            0 => { tech.capture_power += 2.0; }
            1 => { tech.bonus_turns += 5; tech.deck_growth_bonus += 1; }
            _ => { for _ in 0..5 { deck.add(PieceType::Queen); } }
        },
        9 => match choice {
            0 => { tech.capture_power += 3.0; tech.combo_mult += 1.0; }
            1 => { tech.hand_bonus += 3; tech.bonus_turns += 4; }
            _ => { tech.deck_growth_bonus += 2; tech.chain_capture = true; }
        },
        10 => match choice {
            0 => { tech.capture_power += 5.0; }
            1 => { for _ in 0..10 { deck.add(PieceType::Queen); } tech.extra_action = true; }
            _ => { tech.bonus_turns += 8; tech.hand_bonus += 3; tech.combo_mult += 2.0; }
        },
        _ => {}
    }
    tech.tier = tier;
}

// === Simulation ===

struct RunRes {
    won: bool, score: i64, waves: u32, turns: u32, tension: u32, lost: u32,
    max_tier: u32, phase_tension: [f64; 5], phase_lost: [f64; 5],
}

fn simulate(cfg: &Cfg) -> RunRes {
    let mut rng = rand::rng();
    let mut board = BoardState::default();
    let mut deck_cards: Vec<PieceType> = (0..cfg.start_pawns).map(|_| PieceType::Pawn).collect();
    deck_cards.shuffle(&mut rng);
    let mut deck = Deck { cards: deck_cards };
    let mut hand = Hand { cards: vec![None; cfg.hand_size], selected: None };
    let modifiers = ActiveModifiers::default();
    let mut eti = EnemyTurnIndex::default();
    let mut tech = Tech::default();
    let mut progress = GameProgress::default();

    let mut xp = 0u32;
    let mut combo = 0u32;
    let mut score: i64 = 0;
    let mut total_lost = 0u32;
    let mut total_turns = 0u32;
    let mut total_tension = 0u32;
    let mut pt = [0.0f64; 5]; let mut pl = [0.0f64; 5];

    hand.fill_from_deck(&mut deck);

    for stage in 1..=cfg.num_stages {
        let pi = ((stage - 1) / 10).min(4) as usize;
        progress.wave = stage;
        progress.turn = 0;
        progress.max_turns = cfg.turns_at(stage) + tech.bonus_turns;
        let placement_rows = (cfg.start_placement_rows + tech.placement_rows_bonus).min(5);

        board.clear();
        let pool = if stage <= 10 { vec![PieceType::Pawn, PieceType::Knight] }
            else if stage <= 25 { vec![PieceType::Knight, PieceType::Bishop, PieceType::Rook] }
            else { vec![PieceType::Bishop, PieceType::Rook, PieceType::Queen] };
        let mut traps: Vec<BoardPos> = Vec::new();
        spawn_sim(&mut board, cfg.enemies_at(stage), &pool, &traps);

        // Hazards
        let mut bombs: Vec<(BoardPos, u32)> = Vec::new();
        if stage >= cfg.bombs_from { let ep = board.enemy_positions(); if let Some(&(bp,_)) = ep.last() { bombs.push((bp, 3)); } }
        if stage >= cfg.traps_from { for _ in 0..2 { if let Some(p) = find_empty_sim(&board) { traps.push(p); } } }

        if deck.cards.is_empty() { deck.reshuffle(&mut progress.discard_pile); }
        while hand.cards.len() < cfg.hand_size + tech.hand_bonus { hand.cards.push(None); }
        hand.fill_from_deck(&mut deck);
        eti = EnemyTurnIndex::default();
        let mut st = 0u32; let mut sl = 0u32;
        let mut reinf_timer = 0u32;
        let mut war_timer = 0u32;
        // War spawn: how many to spawn this stage
        let war_count = if stage >= cfg.war_spawn_from {
            (cfg.war_spawn_count as f32 + (stage - cfg.war_spawn_from) as f32 * cfg.war_spawn_growth).round() as usize
        } else { 0 };

        loop {
            bombs.iter_mut().for_each(|(_, t)| *t = t.saturating_sub(1));
            for (bp, t) in &bombs {
                if *t == 0 {
                    for dr in -1..=1 { for dc in -1..=1 {
                        let a = BoardPos::new(bp.col+dc, bp.row+dr);
                        if matches!(board.get(a), Some(TileContent::Friendly(_))) {
                            board.set(a, None); total_lost += 1; sl += 1; total_tension += 1; st += 1;
                        }
                    }}
                    board.set(*bp, None);
                }
            }
            bombs.retain(|(_, t)| *t > 0);

            if stage >= cfg.reinforce_from {
                reinf_timer += 1;
                if reinf_timer % cfg.reinforce_interval == 0 && board.enemy_count() > 0 {
                    spawn_sim(&mut board, 1, &pool, &traps);
                }
            }

            // War spawning: enemies appear mid-stage, interval decreases with stage
            if war_count > 0 && cfg.war_spawn_interval > 0 {
                let stages_since = stage.saturating_sub(cfg.war_spawn_from);
                let effective_interval = (cfg.war_spawn_interval as i32 - stages_since as i32 / 5).max(1) as u32;
                war_timer += 1;
                if war_timer % effective_interval == 0 {
                    spawn_sim(&mut board, war_count, &pool, &traps);
                    st += 1; total_tension += 1;
                }
            }

            let actions = if tech.extra_action { 2 } else { 1 };
            for _ in 0..actions {
                let action = pick(&board, &hand, &modifiers, &traps, placement_rows);
                let mut ts: i64 = 0;
                let mut captured = false;

                match action {
                    Act::Place(hi, pos) => {
                        let p = hand.cards[hi].unwrap();
                        hand.selected = Some(hi); hand.take_selected();
                        if traps.contains(&pos) { traps.retain(|t| *t != pos); }
                        else {
                            board.set(pos, Some(TileContent::Friendly(p)));
                            let eff = if p == PieceType::Pawn { modifiers.pawn_upgrade().unwrap_or(p) } else { p };
                            let caps = board.calculate_captures(pos, eff);
                            if let Some(&(cp, ct)) = caps.first() {
                                board.set(pos, None);
                                if !traps.contains(&cp) { board.set(cp, Some(TileContent::Friendly(p))); } else { traps.retain(|t| *t != cp); }
                                deck.add(ct);
                                for _ in 0..tech.deck_growth_bonus { deck.add(ct); }

                                // Chain capture loop
                                let mut cur = cp;
                                let mut chain = 0u32;
                                loop {
                                    chain += 1;
                                    let chain_bonus = 1.0 + (chain as f64 - 1.0) * 0.5;
                                    ts += (10.0 * progress.multiplier * (1.0 + tech.capture_power) * chain_bonus) as i64;
                                    captured = true; xp += 1;

                                    // Check next chain
                                    let next = board.calculate_captures(cur, eff);
                                    if let Some(&(np, nt)) = next.first() {
                                        board.set(cur, None);
                                        deck.add(nt);
                                        for _ in 0..tech.deck_growth_bonus { deck.add(nt); }
                                        board.set(np, Some(TileContent::Friendly(p)));
                                        cur = np;
                                    } else {
                                        break;
                                    }
                                }
                            }
                        }
                        if deck.cards.is_empty() { deck.reshuffle(&mut progress.discard_pile); }
                        hand.fill_from_deck(&mut deck);
                    }
                    Act::Move(from, to) => {
                        let p = match board.get(from) { Some(TileContent::Friendly(p)) => p, _ => break };
                        board.set(from, None);
                        if traps.contains(&to) { traps.retain(|t| *t != to); }
                        else if let Some(TileContent::Enemy(ct)) = board.get(to) {
                            board.set(to, Some(TileContent::Friendly(p)));
                            deck.add(ct);
                            for _ in 0..tech.deck_growth_bonus { deck.add(ct); }

                            // Chain capture loop
                            let eff = if p == PieceType::Pawn { modifiers.pawn_upgrade().unwrap_or(p) } else { p };
                            let mut cur = to;
                            let mut chain = 0u32;
                            loop {
                                chain += 1;
                                let chain_bonus = 1.0 + (chain as f64 - 1.0) * 0.5;
                                ts += (10.0 * progress.multiplier * (1.0 + tech.capture_power) * chain_bonus) as i64;
                                captured = true; xp += 1;

                                let next = board.calculate_captures(cur, eff);
                                if let Some(&(np, nt)) = next.first() {
                                    board.set(cur, None);
                                    deck.add(nt);
                                    for _ in 0..tech.deck_growth_bonus { deck.add(nt); }
                                    board.set(np, Some(TileContent::Friendly(p)));
                                    cur = np;
                                } else {
                                    break;
                                }
                            }
                        } else { board.set(to, Some(TileContent::Friendly(p))); }
                        if deck.cards.is_empty() { deck.reshuffle(&mut progress.discard_pile); }
                        hand.fill_from_deck(&mut deck);
                    }
                    Act::None => {}
                }

                if captured && tech.combo_on {
                    combo += 1; ts = (ts as f64 * (1.0 + (combo as f64 - 1.0) * tech.combo_mult)) as i64;
                } else if !captured { combo = 0; }
                score += ts;
                progress.score = score.max(0) as u64;

                for ti in 0..MAX_TIERS {
                    if xp >= cfg.thresholds[ti] && tech.tier <= ti as u32 {
                        let c = rng.random_range(0..=2u32) as usize;
                        apply_tech(&mut tech, ti as u32 + 1, c, &mut deck);
                        while hand.cards.len() < cfg.hand_size + tech.hand_bonus { hand.cards.push(None); }
                        hand.fill_from_deck(&mut deck);
                    }
                }
            }

            progress.turn += 1; total_turns += 1;

            for _ in 0..cfg.emoves_at(stage) {
                if let Some((_, to, cap)) = execute_enemy_turn(&mut board, &mut eti, stage) {
                    if cap.is_some() { total_lost += 1; sl += 1; total_tension += 1; st += 1; }
                    else {
                        let et = if let Some(TileContent::Enemy(t)) = board.get(to) { t } else { PieceType::Pawn };
                        if !board.calculate_enemy_captures(to, et).is_empty() { total_tension += 1; st += 1; }
                    }
                }
            }

            if progress.max_turns.saturating_sub(progress.turn) <= 1 && board.enemy_count() > 0 { total_tension += 1; st += 1; }

            if board.enemy_count() == 0 {
                pt[pi] += st as f64; pl[pi] += sl as f64;
                progress.multiplier *= 1.1;
                break;
            }
            if progress.turn >= progress.max_turns {
                pt[pi] += st as f64; pl[pi] += sl as f64;
                return RunRes { won: false, score, waves: stage-1, turns: total_turns, tension: total_tension, lost: total_lost, max_tier: tech.tier, phase_tension: pt, phase_lost: pl };
            }
        }
    }
    RunRes { won: true, score, waves: cfg.num_stages, turns: total_turns, tension: total_tension, lost: total_lost, max_tier: tech.tier, phase_tension: pt, phase_lost: pl }
}

fn find_empty_sim(board: &BoardState) -> Option<BoardPos> {
    let mut rng = rand::rng();
    let mut v = Vec::new();
    for r in 0..5 { for c in 0..5 { let p = BoardPos::new(c, r); if board.is_empty(p) { v.push(p); } } }
    v.choose(&mut rng).copied()
}

fn spawn_sim(board: &mut BoardState, n: usize, pool: &[PieceType], destroyed: &[BoardPos]) {
    spawn_enemies_with_config(board, n, 1, &SpawnConfig {
        enemy_pool: Some(pool),
        excluded: destroyed,
        ..SpawnConfig::default()
    });
}

enum Act { Place(usize, BoardPos), Move(BoardPos, BoardPos), None }
fn pick(board: &BoardState, hand: &Hand, modifiers: &ActiveModifiers, traps: &[BoardPos], placement_rows: u32) -> Act {
    let mut bs = i32::MIN; let mut ba = Act::None;
    for (hi, card) in hand.cards.iter().enumerate() {
        let Some(pt) = card else { continue };
        let eff = if *pt == PieceType::Pawn { modifiers.pawn_upgrade().unwrap_or(*pt) } else { *pt };
        for r in 0..placement_rows.min(5) as i32 {
            for c in 0..5 {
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
            }
        }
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

fn main() {
    let samples: usize = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(5000);
    let mut rng = rand::rng();

    struct V { cfg: Cfg, wp: f64, turns: f64, tension: f64, lost: f64, waves: f64, tier: f64, pt: [f64;5], pl: [f64;5] }
    let mut viable: Vec<V> = Vec::new();

    eprintln!("Pawn-Start Monte Carlo: {} samples x {} runs", samples, RUNS_PER);

    for i in 0..samples {
        if i % 100 == 0 { eprint!("\r  [{}/{}] found {} ({:.1}%)", i, samples, viable.len(), if i > 0 { viable.len() as f64 / i as f64 * 100.0 } else { 0.0 }); }
        let cfg = Cfg::random(&mut rng);
        let res: Vec<RunRes> = (0..RUNS_PER).map(|_| simulate(&cfg)).collect();
        let n = RUNS_PER as f64;
        let wp = res.iter().filter(|r| r.won).count() as f64 / n * 100.0;
        if wp >= WIN_LO && wp <= WIN_HI {
            let mut apt = [0.0f64;5]; let mut apl = [0.0f64;5];
            for r in &res { for i in 0..5 { apt[i] += r.phase_tension[i]; apl[i] += r.phase_lost[i]; } }
            for i in 0..5 { apt[i] /= n; apl[i] /= n; }
            viable.push(V { cfg, wp,
                turns: res.iter().map(|r| r.turns as f64).sum::<f64>()/n,
                tension: res.iter().map(|r| r.tension as f64).sum::<f64>()/n,
                lost: res.iter().map(|r| r.lost as f64).sum::<f64>()/n,
                waves: res.iter().map(|r| r.waves as f64).sum::<f64>()/n,
                tier: res.iter().map(|r| r.max_tier as f64).sum::<f64>()/n,
                pt: apt, pl: apl,
            });
        }
    }

    eprintln!("\n");
    println!("{}", "=".repeat(90));
    println!("PAWN-START 50-STAGE: {} viable / {} ({:.1}%)", viable.len(), samples, viable.len() as f64 / samples as f64 * 100.0);
    println!("{}\n", "=".repeat(90));

    if viable.is_empty() { println!("No viable configs."); return; }

    let n = viable.len() as f64;
    println!("=== PHASE TENSION ===\n");
    let pn = ["Early(1-10)", "Mid(11-20)", "Late(21-30)", "End(31-40)", "Boss(41-50)"];
    println!("{:<15} {:>8} {:>8}", "Phase", "Tension", "Lost");
    for (i, name) in pn.iter().enumerate() {
        println!("{:<15} {:>8.1} {:>8.1}", name, viable.iter().map(|v| v.pt[i]).sum::<f64>()/n, viable.iter().map(|v| v.pl[i]).sum::<f64>()/n);
    }

    println!("\n=== KEY PARAMETERS ===\n");
    let pf = |name: &str, vals: &[f64]| {
        if vals.is_empty() { return; }
        let n = vals.len() as f64;
        let mut s = vals.to_vec(); s.sort_by(|a,b| a.partial_cmp(b).unwrap());
        println!("  {:<25} mean={:>6.1}  median={:>6.1}  range=[{:.0}, {:.0}]",
            name, vals.iter().sum::<f64>()/n, s[s.len()/2], s[0], s[s.len()-1]);
    };

    pf("num_stages", &viable.iter().map(|v| v.cfg.num_stages as f64).collect::<Vec<_>>());
    pf("start_pawns", &viable.iter().map(|v| v.cfg.start_pawns as f64).collect::<Vec<_>>());
    pf("hand_size", &viable.iter().map(|v| v.cfg.hand_size as f64).collect::<Vec<_>>());
    pf("placement_rows", &viable.iter().map(|v| v.cfg.start_placement_rows as f64).collect::<Vec<_>>());
    pf("base_enemies", &viable.iter().map(|v| v.cfg.base_enemies as f64).collect::<Vec<_>>());
    pf("enemy_growth", &viable.iter().map(|v| v.cfg.enemy_growth as f64).collect::<Vec<_>>());
    pf("enemy_cap", &viable.iter().map(|v| v.cfg.enemy_cap as f64).collect::<Vec<_>>());
    pf("base_turns", &viable.iter().map(|v| v.cfg.base_turns as f64).collect::<Vec<_>>());
    pf("turn_floor", &viable.iter().map(|v| v.cfg.turn_floor as f64).collect::<Vec<_>>());
    pf("2x_from", &viable.iter().map(|v| v.cfg.two_x_from as f64).collect::<Vec<_>>());
    pf("avg_tier", &viable.iter().map(|v| v.tier).collect::<Vec<_>>());
    pf("avg_waves", &viable.iter().map(|v| v.waves).collect::<Vec<_>>());
    pf("avg_turns", &viable.iter().map(|v| v.turns).collect::<Vec<_>>());
    pf("avg_tension", &viable.iter().map(|v| v.tension).collect::<Vec<_>>());
    pf("win_pct", &viable.iter().map(|v| v.wp).collect::<Vec<_>>());
    pf("war_spawn_from", &viable.iter().map(|v| v.cfg.war_spawn_from as f64).collect::<Vec<_>>());
    pf("war_spawn_interval", &viable.iter().map(|v| v.cfg.war_spawn_interval as f64).collect::<Vec<_>>());
    pf("war_spawn_count", &viable.iter().map(|v| v.cfg.war_spawn_count as f64).collect::<Vec<_>>());
    pf("war_spawn_growth", &viable.iter().map(|v| v.cfg.war_spawn_growth as f64).collect::<Vec<_>>());

    println!("\n  XP Thresholds:");
    for ti in 0..MAX_TIERS {
        pf(&format!("  T{}", ti+1), &viable.iter().map(|v| v.cfg.thresholds[ti] as f64).collect::<Vec<_>>());
    }

    // Top 5 sorted by early tension
    println!("\n=== TOP 5 (early tension weighted) ===\n");
    viable.sort_by(|a, b| {
        let sa = a.pt[0] * 3.0 + a.tension;
        let sb = b.pt[0] * 3.0 + b.tension;
        sb.partial_cmp(&sa).unwrap()
    });
    for (i, v) in viable.iter().take(5).enumerate() {
        println!("#{}: win={:.0}% turns={:.0} tension={:.1} lost={:.1} tier={:.1} waves={:.1}",
            i+1, v.wp, v.turns, v.tension, v.lost, v.tier, v.waves);
        println!("   stages={} pawns={} hand={} zone={} enemies={:.0}+{:.2} cap={} turns={} 2x@{} 3x@{}",
            v.cfg.num_stages, v.cfg.start_pawns, v.cfg.hand_size, v.cfg.start_placement_rows,
            v.cfg.base_enemies, v.cfg.enemy_growth, v.cfg.enemy_cap,
            v.cfg.base_turns, v.cfg.two_x_from, v.cfg.three_x_from);
        println!("   war: spawn@stage{} every{}turns x{} +{:.1}/stage",
            v.cfg.war_spawn_from, v.cfg.war_spawn_interval, v.cfg.war_spawn_count, v.cfg.war_spawn_growth);
        println!("   XP: T1={} T2={} T3={} T4={} T5={} T6={} T7={} T8={} T9={} T10={}",
            v.cfg.thresholds[0], v.cfg.thresholds[1], v.cfg.thresholds[2], v.cfg.thresholds[3], v.cfg.thresholds[4],
            v.cfg.thresholds[5], v.cfg.thresholds[6], v.cfg.thresholds[7], v.cfg.thresholds[8], v.cfg.thresholds[9]);
        println!("   phases: E={:.1} M={:.1} L={:.1} End={:.1} Boss={:.1}\n",
            v.pt[0], v.pt[1], v.pt[2], v.pt[3], v.pt[4]);
    }
}
