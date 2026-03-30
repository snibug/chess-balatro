# War Spawn Monte Carlo Results

Date: 2026-03-30
Samples: 3,000 x 20 runs each
Hit rate: **47.2%** (1,416 viable)

## Concept
Enemies spawn mid-stage during gameplay, not just at the start.
"Kill one, two more appear." Creates real war tension.

## Phase Tension Comparison

| Phase | No war spawn | War spawn | Improvement |
|-------|-------------|-----------|-------------|
| Early(1-10) | 6.2 | **8.5** | +37% |
| Mid(11-20) | 11.4 | **16.6** | +46% |
| Late(21-30) | 13.1 | **19.6** | +50% |
| End(31-40) | 10.5 | **15.0** | +43% |
| Boss(41-50) | 3.7 | **5.1** | +38% |

## Golden Parameters (median of 1,416 viable configs)

### Core
| Parameter | Value | Range |
|-----------|-------|-------|
| num_stages | **40** | [30, 50] |
| start_pawns | **4** | [3, 6] |
| hand_size | **3** | [2, 3] |
| placement_rows | **3** | [1, 3] |
| base_enemies | **2** | [2, 3] |
| enemy_growth | **+0.3/stage** | [0.15, 0.5] |
| enemy_cap | **11** | [8, 14] |
| base_turns | **13** | [10, 16] |
| turn_floor | **6** | [5, 8] |
| 2x_move_from | **stage 10** | [5, 15] |
| win_pct | **36%** | [25, 50] |
| avg_waves | **17** | [8, 33] |
| avg_tier | **5.0/10** | [3, 9] |

### War Spawn
| Parameter | Value | Range |
|-----------|-------|-------|
| war_spawn_from | **stage 9** | [1, 15] |
| war_spawn_interval | **4 turns** | [2, 6] |
| war_spawn_count | **1** | [1, 2] |
| war_spawn_growth | **0.0** | [0.0, 0.1] |

### XP Thresholds
| Tier | XP | Unlocks |
|------|------|---------|
| T1 | **4** | Knight / Hand+1 / Placement row |
| T2 | **10** | Bishop / Combo / Knights+Hand |
| T3 | **18** | Rook / Chain capture / Turns+Zone |
| T4 | **26** | Queen / Blitz / Power+Turns |
| T5 | **36** | Queens++ / Combo++ / Hand+Turns |
| T6 | **46** | Power+Combo / Rooks+Deck / Turns+Zone |
| T7 | **58** | Queens / Blitz or Power / Combo+Hand |
| T8 | **70** | Power++ / Turns+Deck / Queens+++ |
| T9 | **84** | Power+Combo / Hand+++ / Chain+Combo |
| T10 | **98** | Ultimate power / Ultimate army / Ultimate combo |

## Top 5 Most Tense Configs

### #1 (win=45%, tension=257, early=32.5)
```
50 stages, pawns=6, hand=2, zone=3
enemies 3+0.39, cap=9, turns=15, 2x@14, 3x@28
WAR: stage 1, every 2 turns, 1 enemy
"Non-stop spawning from turn 1. Relentless."
```

### #2 (win=45%, tension=185, early=27.0)
```
48 stages, pawns=3, hand=2, zone=3
enemies 3+0.32, cap=11, turns=10, 2x@7, 3x@24
WAR: stage 2, every 2 turns, 1 enemy
"Tiny deck + tiny hand + constant pressure."
```

### #3 (win=40%, tension=208, early=18.6)
```
47 stages, pawns=4, hand=3, zone=3
enemies 2+0.47, cap=9, turns=16, 2x@12
WAR: stage 1, every 3 turns, 2 enemies
"Double spawn waves. Board fills up fast."
```

## Key Insight

War spawn creates tension at ALL phases because:
1. **Early**: Even with 2 enemies, new ones keep appearing → can't relax
2. **Mid**: Enemy density rises → board gets crowded → placement matters
3. **Late**: War spawn + enemy growth + 2x movement = overwhelming
4. **The feel**: "I'm fighting a war, not solving a puzzle"

The most tense configs start war spawn at stage 1-3 with 2-turn intervals.
This is aggressive but balanced by the tech tree giving power spikes to keep up.

## Recommended Implementation Config

```
start_pawns: 4 (all pawns)
hand_size: 3
placement_rows: 3 (bottom 3 rows)
40 stages
enemies: 2 + 0.3/stage (cap 11)
turns: 13 (floor 6)
2x movement: stage 10
war spawn: stage 5, every 4 turns, 1 enemy
XP: T1=4, T2=10, T3=18, T4=26, T5=36, T6=46, T7=58, T8=70, T9=84, T10=98
```

This config balances:
- Early tension (war spawn from stage 5 + tiny deck)
- Mid power spike (T2-T3 unlock bishops/rooks)
- Late challenge (2x movement + growing enemies + war spawn)
- Win rate ~36% (hard but beatable)
