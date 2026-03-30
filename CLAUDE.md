# Chess Balatro - Roguelike Chess Stack Game

## Project Overview
2D roguelike chess game built with Bevy 0.18 (Rust). Target platform: Steam PC.

## Tech Stack
- **Engine:** Bevy 0.18.1
- **Language:** Rust (edition 2024)
- **Build:** `cargo run` (dynamic_linking enabled)

## Bevy 0.18 API Lookup Rules

**IMPORTANT: Bevy 0.18 is very recent and AI training data may not have accurate API info.**
When unsure about any API, always verify against actual crate source:

### 1. Direct crate source lookup (most accurate)
```bash
# Find struct/function definition
grep -rn "pub struct Name" ~/.cargo/registry/src/index.crates.io-*/bevy_*-0.18.*/src/ 2>/dev/null

# Check derive macros (Component, Resource, Bundle, etc.)
grep -B5 "pub struct Name" ~/.cargo/registry/src/index.crates.io-*/bevy_*-0.18.*/src/ 2>/dev/null

# Check prelude exports
cat ~/.cargo/registry/src/index.crates.io-*/bevy-0.18.*/src/prelude.rs 2>/dev/null

# List public API of a specific module
grep "pub " ~/.cargo/registry/src/index.crates.io-*/bevy_ui-0.18.*/src/ui_node.rs 2>/dev/null | head -30
```

### 2. Use compiler errors to discover API
```bash
cargo check 2>&1 | head -50
```
Follow the compiler's suggestions. Rust error messages are the best documentation.

### 3. Known Bevy 0.18 breaking changes (verified)
- `EventWriter`/`EventReader` removed → Use Observer/Trigger pattern or resource-based communication
- `add_event()` removed from App
- `BorderColor` is a struct with `top/right/bottom/left` fields. Use `BorderColor::from(color)` or `BorderColor::all(color)`
- `despawn_recursive()` removed → Use `despawn()` (automatically removes children)
- `WindowResolution::new(width: u32, height: u32)` takes u32, not f32
- Bundle tuple size limit: split large component tuples into sub-spawns if needed
- `commands.reborrow()` to reuse Commands in helper functions

## Design Document
`~/.gstack/projects/market-game-fit/snibug-main-design-20260329-221004.md`

## Core Game Rules
- 5x5 board, two actions per turn: place from hand OR move existing piece
- **Start with 4 pawns only.** Other pieces unlocked via tech tree.
- **Placement zone: bottom 2-3 rows** (expandable via tech tree)
- Capture: 1 per action, piece slides to enemy position (chess-style)
- Captured enemy type added to deck (deckbuilding) + 1 XP
- Enemies move with AI: 1 enemy per player turn, round-robin, attack-first scoring
- **War spawn: enemies appear mid-stage** (from stage 9, every 4 turns)
- Turn flow: player action → score tick animation → 0.3s wait → enemy anim → player input
- Board background color indicates turn (blue=player, red=enemy)
- **Tech tree (10 tiers):** XP thresholds unlock pieces/abilities/combos
- **40 stages per run**, ~20 min target, ~36% win rate

## Design Documents
- `design/game-design.md` — Main design doc (latest)
- `design/tech-tree.md` — 10-tier tech tree with piece unlocks
- `design/mechanics-pool.md` — All mechanics with simulation results (adopted/cut/future)
- `design/war-spawn-results.md` — War spawn Monte Carlo results
- `design/monte-carlo-results.md` — Initial 10K baseline results
- `design/tech-tree-monte-carlo-results.md` — Tech tree 5K results

## Code Structure
- `main.rs` — App setup, systems, game loop, score animation integration
- `game.rs` — Game state, board logic, AI scoring, ScoreAnimation, GameStats
- `board.rs` — Board rendering, highlights, animations (pop/slide/strike), turn phase state machine
- `ui.rs` — HUD (combo/XP bar/score tick), hand cards (PNG), modifier selection, menu, game over (stats+best score)
- `pixel_art.rs` — Asset loading from `assets/pieces/`
- `game_tests.rs` — 26 unit tests
- `bin/text_game.rs` — Text interface for AI agent playtesting
- `bin/mc_pawnstart.rs` — Monte Carlo simulator (pawn start + war spawn)
- `bin/mc_50stage.rs` — 50-stage Monte Carlo simulator
- `bin/mc_techtree.rs` — Tech tree Monte Carlo simulator

## Tests
```bash
cargo test
```
26 tests covering: enemy captures, AI behavior, player captures, friendly movement, round-robin
