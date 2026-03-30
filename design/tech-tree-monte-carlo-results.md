# Tech Tree Monte Carlo Results

Date: 2026-03-30
Samples: 5,000 x 30 runs each
Hit rate: **33.6%** (1,680 viable / 5,000) — 15x improvement over baseline (2.3%)

## Why Tech Tree Works

| Metric | Before (no tech tree) | After (tech tree) |
|--------|----------------------|-------------------|
| Hit rate | 2.3% | **33.6%** |
| Avg win rate | 44% | **44%** |
| Early tension (S1) | 0.50 | **0.84** |
| Avg tier reached | N/A | **3.4 / 5** |
| Start deck | 15 cards | **5 cards** |

The tech tree makes balance MUCH easier to find because:
1. Small starting deck creates natural early pressure
2. XP thresholds create pacing milestones
3. Tech choices create power spikes that counterbalance increasing difficulty
4. Players who capture well get stronger (positive feedback loop)

## Per-Stage Progression (1,680 viable configs average)

| Stage | Tension | Captures | XP@start | Tier@start | Phase |
|-------|---------|----------|----------|------------|-------|
| 1 | 0.84 | 2.97 | 0 | 0.0 | **Survival** — tiny deck, every card matters |
| 2 | 1.08 | 3.77 | 3 | 0.25 | **First choice** — some reach T1 |
| 3 | 1.94 | 4.85 | 7 | 1.04 | **T1 online** — first power-up active |
| 4 | 3.51 | 5.86 | 12 | 1.76 | **T2 building** — strategy forming |
| 5 | 4.46 | 6.87 | 18 | 2.40 | **T3 spike** — core build online |
| 6 | 4.82 | 7.75 | 25 | 3.03 | **Mid-game** — engine running |
| 7 | 5.20 | 8.62 | 32 | 3.63 | **T4 specialization** |
| 8 | 5.64 | 9.47 | 41 | 4.17 | **Late game** — pressure mounting |
| 9 | 5.73 | 10.18 | 49 | 4.58 | **T5 ultimate** — need it to survive |
| 10 | 5.80 | 10.99 | 59 | 4.83 | **Endgame** — everything maxed |
| 11 | 5.90 | 11.70 | 69 | 4.93 | **Climax** |
| 12 | 5.90 | 12.28 | 79 | 4.98 | **Boss** |

## Golden Parameters (median of 1,680 viable configs)

### Stage Design
| Parameter | Value | Range |
|-----------|-------|-------|
| num_stages | **10** | [6, 12] |
| start_deck | **5 cards** | [3, 8] |
| hand_size | **3** | [2, 4] |
| base_enemies | **3** | [2, 4] |
| enemy_growth | **+1.0/stage** | [0.3, 1.5] |
| base_turns | **13** | [8, 18] |
| turn_decay | varies | [0.0, 1.0] |
| 2x_move_from | **stage 5** | [3, 8] |

### XP Thresholds
| Tier | XP Required | Typical Stage | What Unlocks |
|------|------------|---------------|-------------|
| T1 | **5** | Stage 2 | Hand+1, Scout, or Pawn Boost |
| T2 | **10** | Stage 3 | Deck Expand, Combo Engine, or Mana |
| T3 | **19** | Stage 5 | Queen, Fortress, or Chain Capture |
| T4 | **31** | Stage 7 | Blitz, Armory, or Trap Master |
| T5 | **46** | Stage 9 | Grandmaster, Time Warp, or Army |

### Average Tier Reached: 3.4 / 5
Most runs reach T3-T4. T5 is a reward for excellent play.

## Top 5 Configs (sorted by early tension + overall tension)

### #1 (win=60%, tension=51.4)
```
12 stages, deck=6, hand=4, enemies 3+1.0, turns 17-0.2, 2x@5
T1=5 T2=12 T3=22 T4=32 T5=46, bombs=1, traps=2
S1 tension=0.9, S5=7.0, S12=10.7
```

### #2 (win=60%, tension=50.0)
```
11 stages, deck=4, hand=4, enemies 3+1.3, turns 17-0.0, 2x@4
T1=4 T2=8 T3=20 T4=34 T5=44, bombs=1, traps=2
S1 tension=1.2, S4=6.3, S11=11.4
```

### #3 (win=47%, tension=47.4)
```
11 stages, deck=7, hand=3, enemies 3+1.5, turns 18-1.0, 2x@3
T1=5 T2=10 T3=18 T4=26 T5=46, bombs=2, traps=0
S1 tension=1.9, S5=7.5, S11=7.3
```

### #4 (win=47%, tension=48.7)
```
11 stages, deck=6, hand=4, enemies 4+1.3, turns 14-0.4, 2x@3
T1=3 T2=8 T3=15 T4=23 T5=40, bombs=2, traps=0
S1 tension=1.3, S3=3.0, S8=8.6
```

### #5 (win=37%, tension=49.4)
```
12 stages, deck=5, hand=3, enemies 4+1.5, turns 18-0.4, 2x@8
T1=5 T2=9 T3=21 T4=36 T5=54, bombs=1, traps=0
S1 tension=1.2, S8=9.0, S10=10.5
```

## Remaining Problem: Early Tension Still Low

Stage 1-2 tension (0.8-1.1) is better than before (0.5) but still not exciting.
The tension comes from "my deck is small" but the AI doesn't feel that pressure
because it always finds optimal placements.

**For a human player**, the small deck WILL create tension because:
- Drawing the wrong card at the wrong time = real frustration
- "I only have pawns left, but the enemy is a rook" = genuine fear
- Missing a capture due to bad hand = combo break risk

The AI is too good at working with limited options. Human experience will be tenser.

## Next: Implement in Game

Apply these settings to the actual Bevy game:
1. Start with 5-card deck (4 Pawns + 1 Knight)
2. Hand size 3
3. XP thresholds: T1=5, T2=10, T3=19, T4=31, T5=46
4. Tech tree choices per tier (3 options, pick 1)
5. 10 stages with enemy scaling 3 + 1.0/stage
6. 2x enemy movement from stage 5
