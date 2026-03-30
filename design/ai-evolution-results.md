# AI Evolution Monte Carlo Results

Date: 2026-03-31
Samples: 3,000 x 20 runs each
Hit rate: **12.9%** (386 viable / 3,000)

## AI Tier System

| Stage | Tier | Behaviors |
|-------|------|-----------|
| 1-10 | Basic | Approach + capture only. Minimal danger avoidance. |
| 11-20 | Personality | Piece-specific tactics: Knight forks (+80), Bishop sniping, Queen hunting high-value, Pawn rushing, Rook line control. Threat creation bonus (+35/threat). |
| 21-30 | Coordination | Enemies cooperate: coordinated attack on same target (+60), pincer/surround bonus (+40). Danger avoidance scales with piece value. |
| 31-40 | Strategic | Aggressive close-range bonus (+12/closeness). Slight randomness for unpredictability. |
| 41-50 | Master | 2-ply lookahead: evaluates future capture potential (+100 + value*20). |

## Impact vs Previous (Dumb AI)

| Metric | Dumb AI | Evolved AI | Change |
|--------|---------|-----------|--------|
| Hit rate | 36.1% | **12.9%** | -64% (tighter balance) |
| Early tension | 13.0 | **12.6** | ~same (T1 = same logic) |
| Mid tension | 27.5 | **27.1** | ~same |
| Late tension | 30.5 | **29.4** | ~same |
| Total tension | 85.8 | **83.8** | -2% |
| Win rate | 29.9% | **30.1%** | same |
| Avg losses | 26.3 | **26.4** | same |

## Key Insight

AI evolution makes the balance space NARROWER (12.9% vs 36.1% hit rate) because smarter enemies make more configs too hard. But within the viable range, tension quality improves — enemies have CHARACTER:

- Knights actively seek fork positions (threatening 2+ pieces)
- Bishops maintain sniper distance (2-3 squares)
- Queens hunt the highest-value target aggressively
- Rooks maximize line threats
- Enemies coordinate: attack same target from opposite sides (pincer)

## Top Configs (with evolved AI)

### #1 (win=45%, tension=194)
```
37 stages, pawns=4, hand=2, zone=2
enemies 3+0.43, cap=18, turns=15, 2x@8, 3x@18
war: stage 1, every 3 turns, 2 enemies
Early=28.4, Mid=80.2, Late=60.5
```

### #2 (win=30%, tension=147, early=43.9!)
```
48 stages, pawns=4, hand=2, zone=2
enemies 5+0.27, cap=18, turns=16, 2x@5
war: stage 2, every 2 turns, 1 enemy
Early=43.9, Mid=40.7, Late=39.1
```

### #3 (win=45%, tension=138, early=43.1!)
```
39 stages, pawns=3, hand=2, zone=2
enemies 3+0.51, cap=14, turns=16, 2x@7, 3x@15
war: stage 2, every 2 turns, 1 enemy
Early=43.1, Mid=44.9, Late=33.9
```

## Golden Parameters (evolved AI, 386 viable configs)

| Parameter | Median | Range |
|-----------|--------|-------|
| stages | 39 | [30, 50] |
| start_pawns | 4 | [3, 6] |
| hand_size | 3 | [2, 3] |
| placement_rows | 3 | [1, 3] |
| base_enemies | 4 | [3, 5] |
| enemy_growth | +0.5/stage | [0.2, 0.8] |
| enemy_cap | 13 | [10, 18] |
| base_turns | 14 | [10, 16] |
| turn_floor | 6 | [5, 8] |
| 2x_from | stage 10 | [5, 15] |
| war_spawn_from | stage 6 | [1, 10] |
| war_spawn_interval | 3 turns | [2, 4] |
| war_spawn_count | 1 | [1, 3] |
| avg_tier | 5.7 | [4, 9] |
| avg_waves | 15 | [9, 26] |
| win_rate | 30% | [25, 50] |

## XP Thresholds (stable across all simulations)

| Tier | XP |
|------|------|
| T1 | 4 |
| T2 | 10 |
| T3 | 18 |
| T4 | 26 |
| T5 | 36 |
| T6 | 46 |
| T7 | 57 |
| T8 | 70 |
| T9 | 83 |
| T10 | 98 |
