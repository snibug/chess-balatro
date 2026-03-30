# UI/UX Upgrade Roadmap

Date: 2026-03-31
Initial Score: 3/10 → Target: 8/10
Benchmark: Balatro, Slay the Spire, Into the Breach, Hades, Vampire Survivors

## Benchmark Findings

### Balatro (our closest reference)
- **CRT retro aesthetic**: scanlines, distortion, pixel borders → instant identity
- **3-zone layout**: left=info, bottom=interaction, top=status. Natural eye flow.
- **Card materiality**: gold/glass/foil/steel textures. Hover lighting changes.
- **Score juice**: number jump + screen shake + fire + sound pitch sync. 5-second spectacle.
- **Background state shifts**: boss entry = background color change (no popup needed)
- **Casino table green**: dark bg makes saturated cards pop

### Slay the Spire
- **Non-blocking animations**: play cards before animations finish
- **Large hitboxes**: generous click targets, no misfires
- **Card streaks**: draw/discard trails show game flow
- **Enemy intent icons**: visual "what they'll do next" without numbers
- **Map screen**: branching paths with event type icons

### Into the Breach
- **Danger preview on grid**: next-turn enemy attacks shown directly on board
- **Perfect information**: player can plan with full knowledge

### Hades
- **Reward preview**: see what's behind each door before entering
- **Boon selection**: full-screen reward choice with detailed descriptions

### Vampire Survivors
- **Minimal HUD**: score/kill counter only. 100% gameplay in center.

---

## Upgrade Roadmap (Priority Order)

### Phase 1: Core Game Feel (Highest Impact)

**P1.1 — Chain Capture "Explosion" (Balatro-inspired)**
- Chain captures become a 3-5 second spectacle
- Each chain step: slower slide (0.25→0.75s), growing particles, stronger shake
- Score numbers jump and grow like Balatro's counter
- Screen briefly flashes white on 4+ chains
- **Already partially implemented**. Needs: slower pacing, bigger VFX, flash effect.

**P1.2 — Score Display Overhaul**
- Score text 2-3x larger (48pt → 96pt), positioned top-center
- Multiplier displayed as golden badge next to score
- Score tick animation with "slot machine" feel — numbers roll up
- Color stages: white → yellow → orange → red → purple (by magnitude)

**P1.3 — Information Hierarchy Restructure**
```
┌─────────────────────────────────────────────────────┐
│ [Stage 12/40]                    [♦ 1,847]  [x3.2] │ ← Top: progress + HUGE score + multi
│ [XP ████████░░ 18/26 T3]                            │ ← XP bar
├─────────────────────────────────────────────────────┤
│                                                     │
│      ┌────── Board (60% of screen) ──────┐         │ ← Center: dominant board
│      │  (enemy threat zones visible)      │         │
│      └────────────────────────────────────┘         │
│                                                     │
│  [CHAIN x3!]                     [COMBO x5]        │ ← Flanking: chain + combo (large)
│                                                     │
│  [Enemy intents: ♜→(2,1) ♝→(3,2)]                 │ ← Below board: enemy preview
├─────────────────────────────────────────────────────┤
│  [♙] [♞] [♗]          DECK:12  TURNS:5/13         │ ← Bottom: hand + deck/turns
└─────────────────────────────────────────────────────┘
```

**P1.4 — Enemy Threat Preview (Into the Breach-inspired)**
- Show where each enemy CAN attack next turn
- Red semi-transparent overlay on threatened squares
- Updates after each enemy move
- "This is where danger is" = instant tactical awareness

### Phase 2: Key Screens

**P2.1 — Tech Tree Level Up Screen**
- Full-screen overlay when XP threshold reached
- "LEVEL UP!" text with dramatic pop animation
- 3 cards slide in from bottom (Slay the Spire card reward style)
- Each card: icon + name + description + visual preview of effect
- Selected card: zoom + glow + "UNLOCKED" text
- Background dims, spotlight on choices

**P2.2 — Stage Start/Clear Transition**
- Stage start: "STAGE 12" text slides in, enemy count preview, 1-second pause
- Stage clear: "CLEAR!" burst + score summary overlay (kills, chain best, XP gained)
- Transition between stages: brief dark → new stage fades in

**P2.3 — Pawn Promotion Ceremony**
- When pawn reaches last row: time freezes 0.5s
- Pawn glows → transforms into Queen with particle burst
- "PROMOTION!" text
- Dramatic enough to make player feel the achievement

### Phase 3: Visual Identity

**P3.1 — Color Palette & Background**
```
Background: #0D0D1A (very dark navy, not pure black)
Board light: #E8D5B5 → warm beige
Board dark: #8B6B4A → rich brown
Accent gold: #FFD700 → scores, chains, victories
Danger red: #FF3333 → enemy threats, damage
XP blue: #4DA6FF → progress, tech tree
Heal green: #33FF66 → positive events
```
- Board has subtle vignette (edges darker)
- Background has very subtle animated texture (slow moving particles or noise)

**P3.2 — Card Redesign**
- Cards have: rounded corners, subtle shadow, border matching piece color
- Hover: card lifts up 10px, slight rotation, glow border
- Selected: strong glow border, scale 1.1x
- Piece icon centered, large. Movement pattern shown below as mini-grid.
- Card "rarity" visual based on piece type: Pawn=common(gray border), Knight/Bishop=uncommon(blue), Rook=rare(purple), Queen=legendary(gold glow)

**P3.3 — Enemy Spawn VFX**
- New enemies: dark portal opens → piece rises out → portal closes
- War spawn (mid-stage): WARNING flash + portal appears at random empty square
- More dramatic than regular spawn to signal danger

### Phase 4: Polish & Feel

**P4.1 — Sound Design Direction**
- Capture: satisfying "click" + piece type variation
- Chain: escalating pitch per chain (do-re-mi-fa-sol)
- Score tick: coin counting sound, faster for bigger scores
- Enemy move: low thud
- Level up: fanfare jingle
- Pawn promotion: royal trumpet
- Game over: somber chord
- Background: ambient low-fi chess/strategy music

**P4.2 — Game Speed Control**
- Hold Space = 2x speed (animations play faster)
- Double-tap Space = skip current animation
- Respects player time (Balatro lesson: player controls pacing)

**P4.3 — Deck Viewer**
- Press Tab = overlay showing all cards in deck
- Cards sorted by type, show count of each
- "What's in my deck?" always accessible
- Shows which pieces are unlocked vs locked (grayed out)

**P4.4 — Stage Progress Map (Slay the Spire-inspired)**
- Press M = stage progress overlay
- Simple linear progress bar with stage markers
- Current stage highlighted
- Show enemy type icons at upcoming stages
- "You are here" indicator

### Phase 5: Future (Post-Launch)

**P5.1 — Card Enchantment Visuals**
- When enchantment system is implemented: cards get visual modifiers
- "Fire Knight" = flame particles around card border
- "Golden Bishop" = gold shimmer effect
- Makes "this deck is special" feeling visual

**P5.2 — Achievement/Unlock Popups**
- First time reaching stage 20, getting a Queen, etc.
- Small celebration overlay

---

## Implementation Priority

| # | Feature | Impact | Effort | Priority |
|---|---------|--------|--------|----------|
| 1 | P1.1 Chain explosion VFX upgrade | ★★★★★ | Medium | **NOW** |
| 2 | P1.2 Score display overhaul | ★★★★★ | Low | **NOW** |
| 3 | P1.3 Information hierarchy | ★★★★☆ | Medium | **NOW** |
| 4 | P2.1 Tech tree level up screen | ★★★★★ | Medium | **NEXT** |
| 5 | P1.4 Enemy threat preview | ★★★★☆ | Medium | **NEXT** |
| 6 | P2.2 Stage transitions | ★★★☆☆ | Low | **NEXT** |
| 7 | P3.1 Color palette + background | ★★★☆☆ | Low | **NEXT** |
| 8 | P2.3 Pawn promotion ceremony | ★★★☆☆ | Low | V2 |
| 9 | P3.2 Card redesign | ★★★☆☆ | Medium | V2 |
| 10 | P3.3 Enemy spawn VFX | ★★☆☆☆ | Low | V2 |
| 11 | P4.1 Sound design | ★★★★☆ | High | V2 |
| 12 | P4.2 Game speed control | ★★★☆☆ | Low | V2 |
| 13 | P4.3 Deck viewer | ★★☆☆☆ | Medium | V2 |
| 14 | P4.4 Stage progress map | ★★☆☆☆ | Medium | V2 |

## Design Review Scores (Before → After Plan)

| Pass | Before | After |
|------|--------|-------|
| 1. Information Architecture | 3/10 | 8/10 |
| 2. Interaction States | 2/10 | 8/10 |
| 3. User Journey | 2/10 | 8/10 |
| 4. AI Slop Risk | 5/10 | 7/10 |
| 5. Design System | 0/10 | 6/10 |
| 6. Responsive/A11y | 1/10 | 4/10 |
| 7. Unresolved Decisions | 6 open | 0 open |
| **Overall** | **3/10** | **7/10** |
