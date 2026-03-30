# Tech Tree System (10 Tiers — Monte Carlo Verified)

## Core Concept
- Start with pawn-only deck (4 pawns, no other pieces)
- Each capture = 1 XP
- XP thresholds unlock tech tree choices (3 options, pick 1)
- **Piece types are LOCKED at start.** Must unlock via tech tree.
- Tech tree changes game RULES, not just score multipliers

## XP Thresholds (Monte Carlo optimal, 50K+ samples)

| Tier | XP | Avg Stage | Phase | Design Intent |
|------|------|----------|-------|---------------|
| T1 | 4 | ~2 | Early | First piece unlock. Survival → build. |
| T2 | 10 | ~3 | Early | Second piece. Strategy forming. |
| T3 | 18 | ~5 | Mid | Power spike. Core build online. |
| T4 | 26 | ~7 | Mid | Game-changer piece (Queen). |
| T5 | 36 | ~9 | Mid-Late | Major power upgrade. |
| T6 | 46 | ~12 | Late | Scaling begins. |
| T7 | 58 | ~15 | Late | Deep specialization. |
| T8 | 70 | ~18 | Endgame | Overwhelming power. |
| T9 | 84 | ~22 | Endgame | Near-ultimate. |
| T10 | 98 | ~28 | Boss | Legendary power. Rare to reach. |

Average tier reached: **5.0 / 10** (median run)
T7+ = skilled players only. T10 = legendary runs.

## Tech Tree Nodes (3 choices per tier)

### Tier 1 — First Unlock (XP 4)
- **A) Unlock Knight** — Add 2 Knights to deck. L-shaped jumps open new tactics.
- **B) Hand +1** — Hand size 3 → 4. More options per turn.
- **C) Placement Zone +1** — Can place pieces 1 row higher. More board access.

### Tier 2 — Second Piece (XP 10)
- **A) Unlock Bishop** — Add 2 Bishops to deck. Diagonal control.
- **B) Combo Engine** — Start combo chain. Consecutive captures = x1.5, x2, x2.5...
- **C) Knight Rush** — Add 3 Knights + Hand +1. All-in on Knight strategy.

### Tier 3 — Power Spike (XP 18)
- **A) Unlock Rook** — Add 2 Rooks to deck. Line control.
- **B) Chain Capture** — When you capture, also capture all adjacent enemies.
- **C) Fortify** — +1 bonus turn per stage + placement zone +2.

### Tier 4 — Game Changer (XP 26)
- **A) Unlock Queen** — Add 1 Queen to deck. The strongest piece.
- **B) Blitz** — 2 actions per turn (place + move, or move + move).
- **C) Capture Power +1.0** — All captures score 2x + 2 bonus turns.

### Tier 5 — Major Power (XP 36)
- **A) Queens x2 + Capture Power +0.5** — Double down on Queen strategy.
- **B) Combo +0.5 + Chain Capture** — Combo and chain synergy.
- **C) Hand +2 + Bonus Turns +3** — Maximum flexibility.

### Tier 6 — Scaling (XP 46)
- **A) Capture Power +1.0 + Combo +0.3** — Pure damage scaling.
- **B) Rook x3 + Deck Growth +1** — Extra card per capture.
- **C) Bonus Turns +3 + Placement Zone +1** — Survive longer.

### Tier 7 — Deep Specialization (XP 58)
- **A) Queen x3** — Queen army.
- **B) Blitz or Capture Power +2.0** — If already have Blitz, get power instead.
- **C) Combo +0.5 + Hand +1** — Combo scaling.

### Tier 8 — Overwhelming (XP 70)
- **A) Capture Power +2.0** — Massive damage.
- **B) Bonus Turns +5 + Deck Growth +1** — Endurance.
- **C) Queen x5** — Full queen deck.

### Tier 9 — Near Ultimate (XP 84)
- **A) Capture Power +3.0 + Combo +1.0** — Nuclear combo damage.
- **B) Hand +3** — Massive hand for maximum options.
- **C) Deck Growth +2 + Chain Capture** — Exponential deck growth.

### Tier 10 — Legendary (XP 98)
- **A) Capture Power +5.0** — One-shot everything.
- **B) Queen x10 + Blitz** — Ultimate army.
- **C) Bonus Turns +8 + Hand +3 + Combo +2.0** — Ultimate survival combo.

## Starting Conditions

| Parameter | Value | Notes |
|-----------|-------|-------|
| Start deck | **4 Pawns** | All other pieces locked |
| Hand size | **3** | Can be increased by tech |
| Placement zone | **Bottom 2-3 rows** | Can be expanded by tech |
| Pieces locked | Knight, Bishop, Rook, Queen | Unlocked at T1, T2, T3, T4 |

## Why This Design Works (Monte Carlo Evidence)

1. **Hit rate 47.2%** — Almost half of random configs produce viable (30-60% win rate) games
2. **Early tension**: Small deck (4 pawns) = every card matters from turn 1
3. **Meaningful progression**: Each tier unlock changes how you play, not just a number
4. **Piece unlock pacing**: New pieces every 2-3 stages keeps the game fresh
5. **Build diversity**: Knight-rush vs Bishop-control vs Queen-power vs Combo-chain = different playstyles
6. **Failure cascade**: Bad early play → no T2 by stage 5 → can't handle mid-game enemies → death at stage 15

## War Spawn Integration

Tech tree power scaling is balanced against war spawn (mid-stage enemy spawning):
- Early stages: Few enemies, no war spawn → build your deck
- Stage 9+: War spawn begins (1 enemy / 4 turns) → tech tree power must keep up
- Stage 20+: War spawn + strong enemies + 2x movement → only T5+ builds survive
- Stage 30+: War spawn pressure maximal → T7+ or die
