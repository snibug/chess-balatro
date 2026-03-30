# Chess Balatro — Mechanics Pool & Simulation Results

Updated: 2026-03-31 (Monte Carlo 50K+ verified)

## Status Legend
- ✅ **ADOPTED** — Implemented or confirmed by simulation
- ⏳ **FUTURE** — Viable but deferred to later version
- ❌ **CUT** — Simulation showed negative or negligible impact

## A. Placement Constraints

| ID | Name | Status | Notes |
|---|------|--------|-------|
| A1 | Mana | ❌ CUT | 39% of viable configs used it, but not needed. Adds complexity without proportional fun. |
| A2 | Cooldown | ❌ CUT | Slowed pacing. Most viable configs had cooldown=0. |
| A3 | Board Cap | ❌ CUT | Most viable configs had cap=0 (unlimited). |
| A4 | Placement Zone | ✅ ADOPTED | **Bottom 2-3 rows.** Expandable via tech tree. Creates early constraint. |
| A5 | Placement Cost: Turns | ❌ CUT | Negligible impact in simulation. |

## B. Board Variations

| ID | Name | Status | Notes |
|---|------|--------|-------|
| B1 | 7x7 Board | ⏳ FUTURE | Viable but scope change. Keep for expansion. |
| B2 | Obstacles | ⏳ FUTURE | Slight benefit in some configs. Low priority. |
| B3 | Portals | ⏳ FUTURE | Fun concept, not simulated deeply. |
| B4 | Trap Tiles | ⏳ FUTURE | Viable in trap-focused configs. Not core. |
| B5 | Erosion | ⏳ FUTURE | Interesting long-game mechanic. |
| B6 | Buff Tiles | ⏳ FUTURE | Score positioning incentive. |

## C. Enemy Special Abilities

| ID | Name | Status | Notes |
|---|------|--------|-------|
| C1 | Bomb Enemy | ⏳ FUTURE | Top configs used bombs. Good tension source. Priority for V2. |
| C2 | Split Enemy | ❌ CUT | Almost never produced viable games. Too swingy. |
| C3 | Armored Enemy | ⏳ FUTURE | Not simulated. Interesting concept. |
| C4 | Teleport Enemy | ❌ CUT | Almost never viable. Too random. |
| C5 | Buff Enemy | ⏳ FUTURE | Leader mechanic. Not simulated deeply. |
| C6 | **War Spawn** | ✅ ADOPTED | **Mid-stage enemy spawning.** +37-50% tension. Core mechanic. |

## D. Survival Systems

| ID | Name | Status | Notes |
|---|------|--------|-------|
| D1 | HP | ⏳ FUTURE | Half of viable configs used it. Optional enhancement. |
| D2 | King | ❌ CUT | 0% survival rate in all tests. King too vulnerable on 5x5. |
| D3 | Deck Corruption | ⏳ FUTURE | 29% of viable configs. Interesting long-game. |
| D4 | Lives | ⏳ FUTURE | Not simulated. Could soften difficulty. |

## E. Progression System

| ID | Name | Status | Notes |
|---|------|--------|-------|
| E_old | Wave-end Modifiers | ❌ REPLACED | Replaced by tech tree. "Score multipliers only" was boring. |
| E_new | **Tech Tree (10 tiers)** | ✅ ADOPTED | **XP from captures → unlock pieces/abilities.** 15x balance improvement. |
| E_enchant | Piece Enchantments | ⏳ FUTURE | "Fire Knight", "Golden Bishop" etc. "This deck is special" feeling. Priority for V2. |

## F. Combo Systems

| ID | Name | Status | Notes |
|---|------|--------|-------|
| F1 | Combo Chain | ✅ ADOPTED | **Unlockable via tech tree T2.** Median bonus 1.1 per chain. Core score mechanic. |
| F2 | Combo + Penalty | ❌ CUT | Break penalty made game too punishing. |
| F3 | Combo → Mana | ❌ CUT | Mana system itself was cut. |

## G. UI/UX (NEW)

| ID | Name | Status | Notes |
|---|------|--------|-------|
| G1 | Score Tick Animation | ✅ ADOPTED | Score ticks up gradually. Turn waits for completion. |
| G2 | Combo Counter | ✅ ADOPTED | Large display on right side. Color scales with chain length. |
| G3 | XP Progress Bar | ✅ ADOPTED | Shows progress to next tech tier. |
| G4 | Game Over Stats | ✅ ADOPTED | Stage/Captures/Losses/MaxCombo/Multiplier/XP + Best Score. |
| G5 | Turn Color Indicator | ✅ ADOPTED | Board background: blue=player, red=enemy. |
| G6 | Ghost Preview | ✅ ADOPTED | Semi-transparent piece at hover position. |

---

## Simulation Summary

| Mechanic Combination | Samples | Hit Rate | Result |
|---------------------|---------|----------|--------|
| No mechanics (baseline) | 10K | 2.3% | Too easy (100% win) or too hard |
| 5 combinations (Mana/King/Trap/Rogue/Wide) | 3K each | 0-55% | King=0%, Rogue=55% best |
| Tech tree (5 tier) | 5K | 33.6% | **15x improvement** |
| Pawn-start + placement zone | 3K | 52.4% | Further improvement |
| + War spawn | 3K | **47.2%** | +37-50% tension |
| 50-stage + 10 tier | 30K | **43.8%** | Stable convergence |

## V2 Priority List (Post-MVP)

1. **Bomb enemies** (C1) — Top configs used them. Clear tension.
2. **Piece enchantments** (E_enchant) — "This deck is special" feeling.
3. **HP system** (D1) — Optional survival layer.
4. **Deck corruption** (D3) — Long-game degradation.
5. **Trap tiles** (B4) — Board hazards.
6. **7x7 board** (B1) — Expansion content.
