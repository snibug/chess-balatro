# AI Smooth Scaling Results

Date: 2026-03-31
Samples: 3,000 x 20 runs each
Hit rate: **34.7%** (1,041 viable)

## Concept

Replace discrete AI tiers (5 jumps at stage 10/20/30/40) with **continuous per-stage scaling**.
Every stage the AI gets slightly smarter. No sudden difficulty jumps. No 10-stage plateaus.

## AiParams Scaling Curve

```rust
AiParams::for_stage(stage) — smooth interpolation from stage 1 to 50
```

| Stage | Approach | Threat | Danger | Personality | Coordination | Pawn Push | Aggression | Lookahead |
|-------|----------|--------|--------|-------------|-------------|-----------|------------|-----------|
| 1 | 5 | 10 | 5 | 0.00 | 0.00 | 5 | 0.00 | no |
| 5 | 6 | 14 | 7 | 0.20 | 0.00 | 7 | 0.15 | no |
| 10 | 7 | 18 | 9 | 0.40 | 0.00 | 9 | 0.30 | no |
| 15 | 8 | 22 | 11 | 0.60 | 0.14 | 11 | 0.45 | no |
| 20 | 9 | 26 | 13 | 0.80 | 0.29 | 13 | 0.60 | no |
| 25 | 10 | 30 | 15 | 1.00 | 0.50 | 15 | 0.75 | no |
| 30 | 11 | 34 | 17 | 1.00 | 0.71 | 17 | 0.90 | no |
| 35 | 12 | 38 | 19 | 1.00 | 0.86 | 19 | 1.00 | **yes** |
| 40 | 13 | 42 | 21 | 1.00 | 1.00 | 21 | 1.00 | yes |
| 50 | 15 | 50 | 25 | 1.00 | 1.00 | 25 | 1.00 | yes |

### What each parameter does:
- **Approach**: Points per manhattan distance closer to player (5→15)
- **Threat**: Points per threat created at new position (10→50)
- **Danger**: Penalty for moving to player-reachable square (5→25)
- **Personality**: Piece-specific tactics intensity (knight forks, bishop sniping, etc.)
- **Coordination**: Multi-enemy cooperation (coordinated attacks, pincers)
- **Pawn Push**: How aggressively pawns advance toward promotion (5→25)
- **Aggression**: Close-range bonus + unpredictability (0→1.0)
- **Lookahead**: 2-ply future capture evaluation (stage 35+)

## Results vs Previous

| Metric | Discrete tiers | Smooth scaling | Change |
|--------|---------------|---------------|--------|
| Hit rate | 34.0% | **34.7%** | similar |
| Early tension (S1-10) | 19.1 | **22.3** | **+17%** |
| Mid tension (S11-20) | 39.1 | **37.7** | -4% |
| Total tension | 106.1 | **107.8** | +2% |
| Win rate | 39.8% | **39.7%** | same |
| Placement rows (median) | 1 | **1** | same |
| Avg tier reached | 7.7 | **7.7** | same |

## Why Smooth > Discrete

1. **No boring plateaus**: Stage 1 and stage 10 feel different (approach 5 vs 7, pawn push 5 vs 9)
2. **No shock jumps**: Stage 10→11 doesn't suddenly add fork/snipe/coordinate all at once
3. **Early tension +17%**: Even stage 1-5 AI has personality (0.0→0.2) and push (5→7)
4. **Natural difficulty curve**: Player barely notices each stage getting harder, but by stage 20 enemies are coordinating

## Top Configs

### #1 (win=45%, early=56.4!)
```
38 stages, pawns=5, hand=3, zone=2
enemies 5+0.38, cap=15, turns=15, 2x@5
war: stage 2, every 2 turns, x3
```

### #2 (win=50%, tension=172)
```
47 stages, pawns=5, hand=3, zone=2
enemies 5+0.43, cap=11, turns=15, 2x@8
war: stage 3, every 2 turns, x2
```

## Golden Parameters (1,041 viable)

| Parameter | Median |
|-----------|--------|
| stages | 40 |
| start_pawns | 4 |
| hand_size | 3 |
| placement_rows | **1** |
| base_enemies | 4 |
| enemy_growth | +0.5/stage |
| enemy_cap | 14 |
| base_turns | 12 |
| turn_floor | 6 |
| 2x_from | stage 10 |
| war_spawn_from | stage 5 |
| war_spawn_interval | 3 turns |
| war_spawn_count | 2 |
| avg_tier | 7.7 |
| win_rate | 40% |
