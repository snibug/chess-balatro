# Monte Carlo Balance Search Results

Date: 2026-03-30
Samples: 10,000 random configs x 30 runs each
Target: 30-60% win rate
Hit rate: 2.2% (218 viable out of 10,000)

## Parameter Distributions (218 viable configs)

### Stage Design
| Parameter | Mean | Median | P25 | P75 | Range |
|-----------|------|--------|-----|-----|-------|
| num_stages | 6.5 | 6.0 | 5.0 | 7.0 | [5, 12] |
| base_enemies | 2.8 | 3.0 | 2.0 | 3.0 | [2, 4] |
| enemy_growth | 0.9 | 0.8 | 0.5 | 1.2 | [0.3, 2.0] |
| base_turns | 15.8 | 16.0 | 14.0 | 18.0 | [6, 20] |
| turn_decay | 0.7 | 0.6 | 0.3 | 1.0 | [0.0, 1.5] |
| 2x_move_from | 6.9 | 7.0 | 5.0 | 9.0 | [3, 10] |
| reinforce_from | 68.4 | 99 (off) | 9.0 | 99 | [5, 99] |

### Mechanics
| Parameter | Mean/% | Median | Notes |
|-----------|--------|--------|-------|
| hp | 14.9 | 0 | Half don't use HP at all |
| hp_loss | 2.8 | 3.0 | When HP is on |
| mana | 39% | - | Optional, not required |
| mana_start | 5.7 | 6.0 | When mana is on |
| mana_regen | 3.1 | 3.0 | When mana is on |
| board_cap | 1.6 | 0 | Mostly unlimited |
| cooldown | 0.4 | 0 | Mostly none |
| has_king | 23% | - | Minority |
| deck_corrupt | 29% | - | ~1/3 use it |
| combo_bonus | 1.0 | 1.1 | Strong presence |
| traps/stage | 0.6 | 0 | Sparse |
| erosion/stage | 0.3 | 0 | Very sparse |
| bombs/stage | 0.7 | 0 | Sparse |
| split_chance | ~0 | 0 | Almost never viable |
| teleport_chance | ~0 | 0 | Almost never viable |

### Outcome Stats
| Metric | Mean | Median | P25 | P75 |
|--------|------|--------|-----|-----|
| win_pct | 44.6 | 43.3 | 36.7 | 53.3 |
| avg_turns | 35.8 | 32.5 | 24.2 | 43.6 |
| avg_tension | 17.9 | 14.1 | 10.7 | 21.3 |
| avg_lost | 10.6 | 8.6 | 6.3 | 12.4 |
| avg_waves | 5.3 | 5.0 | 4.2 | 6.2 |

## Per-Stage Tension Distribution (CRITICAL FINDING)

| Stage | Avg Tension | Avg Lost | Avg Captures |
|-------|-------------|----------|-------------|
| 1 | **0.50** | 0.22 | 3.03 |
| 2 | **1.14** | 0.52 | 3.99 |
| 3 | 2.40 | 1.17 | 5.08 |
| 4 | 3.38 | 1.80 | 5.94 |
| 5 | 4.28 | 2.34 | 6.72 |
| 6 | 5.07 | 2.75 | 7.47 |
| 7 | 5.90 | 3.32 | 7.77 |
| 8 | 6.74 | 3.84 | 8.50 |
| 9 | 7.87 | 4.46 | 9.57 |
| 10 | 8.62 | 4.70 | 10.15 |

**Problem: Stages 1-2 have near-zero tension (0.5-1.1). The game doesn't become interesting until stage 4+.**

## Top 5 Most Tense Viable Configs

### #1 (win=50%, tension=67.7)
- 11 stages, enemies 4+1.0/stage, turns 17-0.0/stage, 2x@stage5
- No HP, combo 1.9, traps 1, erosion 2, bombs 2
- Stage tension: S1=0.4 → S5=6.6 → S10=14.3 → S11=14.9

### #2 (win=37%, tension=62.0)
- 11 stages, enemies 3+1.0/stage, turns 19-0.3/stage, 2x@stage4
- HP=43 loss=1, mana, board_cap=7, traps 3, teleport 9%
- Stage tension: S1=0.4 → S4=5.8 → S10=10.4 → S11=10.8

### #3 (win=43%, tension=59.6)
- 11 stages, enemies 4+1.0/stage, turns 18-0.1/stage, 2x@stage6
- No HP, board_cap=5, combo 1.9, traps 3, bombs 1
- Stage tension: S1=0.5 → S6=8.5 → S10=11.6 → S11=12.9

### #4 (win=30%, tension=57.0)
- 10 stages, enemies 3+1.4/stage, turns 17-0.3/stage, 2x@stage7
- No HP, cooldown=1, deck_corrupt, combo 0.7, bombs 1
- Stage tension: S1=0.6 → S7=9.5 → S10=13.0

### #5 (win=50%, tension=57.0)
- 9 stages, enemies 3+1.4/stage, turns 19-0.1/stage, 2x@stage3
- No HP, combo 1.5, traps 1
- Stage tension: S1=0.5 → S3=2.0 → S5=10.1 → S9=13.8

## Key Takeaways

1. **Early game (stages 1-2) is boring across ALL viable configs.** This is the #1 design problem to solve.
2. **Sweet spot parameters:** 6 stages, 3 enemies starting, +0.8/stage growth, 16 turn base, combo ~1.1
3. **HP is optional** — half of viable configs don't use it. When used, HP 30+ with loss 1-3.
4. **Mana is optional** — 39% use it. Not a core mechanic.
5. **Combo is near-universal** — median 1.1 bonus. Core to score excitement.
6. **Split and teleport are trap options** — almost never produce viable games.
7. **Reinforcements mostly off** — too swingy for balance.

## Next Step: Fix Early Game Tension

The data proves early stages need a fundamentally different pressure source, not just fewer enemies with more turns. Ideas:
- Tight turn limits early (turns ≈ enemies) so every turn matters
- Early combo pressure (must build streak from turn 1)
- Stack-dependent later stages (early captures determine mid-game power)
- Starting with enemies already threatening your position
