use bevy::prelude::*;
use rand::seq::{IndexedRandom, SliceRandom};

// --- States ---

#[derive(States, Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    #[default]
    Menu,
    Playing,
    ModifierSelect,
    GameOver,
}

// --- Piece Types ---

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PieceType {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
}

impl PieceType {
    pub fn symbol(&self) -> &'static str {
        match self {
            PieceType::Pawn => "♙",
            PieceType::Knight => "♞",
            PieceType::Bishop => "♗",
            PieceType::Rook => "♖",
            PieceType::Queen => "♕",
        }
    }

    pub fn enemy_symbol(&self) -> &'static str {
        match self {
            PieceType::Pawn => "♟",
            PieceType::Knight => "♞",
            PieceType::Bishop => "♝",
            PieceType::Rook => "♜",
            PieceType::Queen => "♛",
        }
    }

    /// Returns direction vectors for capture.
    /// Knight returns destination offsets (not directions).
    pub fn directions(&self) -> Vec<(i32, i32)> {
        match self {
            PieceType::Pawn => vec![(-1, 1), (1, 1)], // diagonal forward (up)
            PieceType::Knight => vec![
                (-2, -1), (-2, 1), (-1, -2), (-1, 2),
                (1, -2), (1, 2), (2, -1), (2, 1),
            ],
            PieceType::Bishop => vec![(-1, -1), (-1, 1), (1, -1), (1, 1)],
            PieceType::Rook => vec![(-1, 0), (1, 0), (0, -1), (0, 1)],
            PieceType::Queen => vec![
                (-1, -1), (-1, 0), (-1, 1),
                (0, -1), (0, 1),
                (1, -1), (1, 0), (1, 1),
            ],
        }
    }

    pub fn is_knight(&self) -> bool {
        matches!(self, PieceType::Knight)
    }

    /// Piece value for AI scoring
    pub fn value(&self) -> i32 {
        match self {
            PieceType::Pawn => 1,
            PieceType::Knight => 3,
            PieceType::Bishop => 3,
            PieceType::Rook => 5,
            PieceType::Queen => 9,
        }
    }
}

// --- Board Position ---

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BoardPos {
    pub col: i32, // 0-4
    pub row: i32, // 0-4
}

impl BoardPos {
    pub fn new(col: i32, row: i32) -> Self {
        Self { col, row }
    }

    pub fn is_valid(&self) -> bool {
        self.col >= 0 && self.col < 5 && self.row >= 0 && self.row < 5
    }
}

// --- Board State ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TileContent {
    Enemy(PieceType),
    Friendly(PieceType),
}

#[derive(Resource, Debug, Clone)]
pub struct BoardState {
    pub tiles: [[Option<TileContent>; 5]; 5],
}

impl Default for BoardState {
    fn default() -> Self {
        Self {
            tiles: [[None; 5]; 5],
        }
    }
}

impl BoardState {
    pub fn get(&self, pos: BoardPos) -> Option<TileContent> {
        if pos.is_valid() {
            self.tiles[pos.row as usize][pos.col as usize]
        } else {
            None
        }
    }

    pub fn set(&mut self, pos: BoardPos, content: Option<TileContent>) {
        if pos.is_valid() {
            self.tiles[pos.row as usize][pos.col as usize] = content;
        }
    }

    pub fn is_empty(&self, pos: BoardPos) -> bool {
        pos.is_valid() && self.tiles[pos.row as usize][pos.col as usize].is_none()
    }

    pub fn enemy_count(&self) -> usize {
        self.tiles.iter().flatten().filter(|t| matches!(t, Some(TileContent::Enemy(_)))).count()
    }

    pub fn clear(&mut self) {
        self.tiles = [[None; 5]; 5];
    }

    /// Calculate which enemies would be captured if piece_type is placed at pos.
    /// Returns only the single closest enemy (1 capture per placement).
    pub fn calculate_captures(&self, pos: BoardPos, piece_type: PieceType) -> Vec<(BoardPos, PieceType)> {
        let mut all_targets = Vec::new();

        if piece_type.is_knight() {
            for &(dc, dr) in &piece_type.directions() {
                let target = BoardPos::new(pos.col + dc, pos.row + dr);
                if let Some(TileContent::Enemy(et)) = self.get(target) {
                    let dist = (dc.abs() + dr.abs()) as u32;
                    all_targets.push((target, et, dist));
                }
            }
        } else {
            for &(dc, dr) in &piece_type.directions() {
                let mut current = BoardPos::new(pos.col + dc, pos.row + dr);
                let mut steps = 1u32;

                if piece_type == PieceType::Pawn {
                    if let Some(TileContent::Enemy(et)) = self.get(current) {
                        all_targets.push((current, et, steps));
                    }
                } else {
                    while current.is_valid() {
                        match self.get(current) {
                            Some(TileContent::Enemy(et)) => {
                                all_targets.push((current, et, steps));
                                break;
                            }
                            Some(TileContent::Friendly(_)) => {
                                current = BoardPos::new(current.col + dc, current.row + dr);
                                steps += 1;
                            }
                            None => {
                                current = BoardPos::new(current.col + dc, current.row + dr);
                                steps += 1;
                            }
                        }
                    }
                }
            }
        }

        // Only capture the single closest enemy
        if let Some(&(target, et, _)) = all_targets.iter().min_by_key(|(_, _, dist)| *dist) {
            vec![(target, et)]
        } else {
            vec![]
        }
    }

    /// Get valid move destinations for a friendly piece (empty or enemy-occupied squares).
    pub fn valid_moves_for_friendly(&self, pos: BoardPos, piece_type: PieceType) -> Vec<BoardPos> {
        let mut moves = Vec::new();

        if piece_type.is_knight() {
            for &(dc, dr) in &piece_type.directions() {
                let target = BoardPos::new(pos.col + dc, pos.row + dr);
                if target.is_valid() {
                    match self.get(target) {
                        None | Some(TileContent::Enemy(_)) => moves.push(target),
                        Some(TileContent::Friendly(_)) => {} // blocked by own piece
                    }
                }
            }
        } else if piece_type == PieceType::Pawn {
            // Pawn: move forward 1, capture diagonal forward
            let forward = BoardPos::new(pos.col, pos.row + 1);
            if forward.is_valid() && self.is_empty(forward) {
                moves.push(forward);
            }
            for dc in [-1i32, 1] {
                let diag = BoardPos::new(pos.col + dc, pos.row + 1);
                if let Some(TileContent::Enemy(_)) = self.get(diag) {
                    moves.push(diag);
                }
            }
        } else {
            // Sliding pieces
            for &(dc, dr) in &piece_type.directions() {
                let mut current = BoardPos::new(pos.col + dc, pos.row + dr);
                while current.is_valid() {
                    match self.get(current) {
                        None => {
                            moves.push(current);
                            current = BoardPos::new(current.col + dc, current.row + dr);
                        }
                        Some(TileContent::Enemy(_)) => {
                            moves.push(current); // can capture
                            break;
                        }
                        Some(TileContent::Friendly(_)) => {
                            break; // blocked
                        }
                    }
                }
            }
        }

        moves
    }

    /// Find all friendly piece positions
    pub fn friendly_positions(&self) -> Vec<(BoardPos, PieceType)> {
        let mut result = Vec::new();
        for row in 0..5 {
            for col in 0..5 {
                let pos = BoardPos::new(col, row);
                if let Some(TileContent::Friendly(pt)) = self.get(pos) {
                    result.push((pos, pt));
                }
            }
        }
        result
    }

    /// Find all enemy piece positions
    pub fn enemy_positions(&self) -> Vec<(BoardPos, PieceType)> {
        let mut result = Vec::new();
        for row in 0..5 {
            for col in 0..5 {
                let pos = BoardPos::new(col, row);
                if let Some(TileContent::Enemy(pt)) = self.get(pos) {
                    result.push((pos, pt));
                }
            }
        }
        result
    }

    /// Calculate which friendly pieces an enemy at `pos` can capture.
    pub fn calculate_enemy_captures(&self, pos: BoardPos, piece_type: PieceType) -> Vec<(BoardPos, PieceType)> {
        let mut captures = Vec::new();

        if piece_type.is_knight() {
            for &(dc, dr) in &piece_type.directions() {
                let target = BoardPos::new(pos.col + dc, pos.row + dr);
                if let Some(TileContent::Friendly(ft)) = self.get(target) {
                    captures.push((target, ft));
                }
            }
        } else if piece_type == PieceType::Pawn {
            // Enemy pawn attacks downward (opposite of player)
            for &(dc, _) in &[(-1i32, -1i32), (1i32, -1i32)] {
                let target = BoardPos::new(pos.col + dc, pos.row - 1);
                if let Some(TileContent::Friendly(ft)) = self.get(target) {
                    captures.push((target, ft));
                }
            }
        } else {
            // Sliding pieces
            for &(dc, dr) in &piece_type.directions() {
                let mut current = BoardPos::new(pos.col + dc, pos.row + dr);
                while current.is_valid() {
                    match self.get(current) {
                        Some(TileContent::Friendly(ft)) => {
                            captures.push((current, ft));
                            break;
                        }
                        Some(TileContent::Enemy(_)) => {
                            break; // blocked by own piece
                        }
                        None => {
                            current = BoardPos::new(current.col + dc, current.row + dr);
                        }
                    }
                }
            }
        }

        captures
    }

    /// Get valid moves for an enemy piece (empty squares it can move to)
    pub fn enemy_valid_moves(&self, pos: BoardPos, piece_type: PieceType) -> Vec<BoardPos> {
        let mut moves = Vec::new();

        if piece_type.is_knight() {
            for &(dc, dr) in &piece_type.directions() {
                let target = BoardPos::new(pos.col + dc, pos.row + dr);
                if target.is_valid() && self.is_empty(target) {
                    moves.push(target);
                }
            }
        } else if piece_type == PieceType::Pawn {
            // Enemy pawn moves downward
            let forward = BoardPos::new(pos.col, pos.row - 1);
            if forward.is_valid() && self.is_empty(forward) {
                moves.push(forward);
            }
        } else {
            for &(dc, dr) in &piece_type.directions() {
                // Sliding pieces: only move 1 step (simplified AI)
                let target = BoardPos::new(pos.col + dc, pos.row + dr);
                if target.is_valid() && self.is_empty(target) {
                    moves.push(target);
                }
            }
        }

        moves
    }

    /// Check and apply pawn promotion.
    /// Friendly pawns at row 4 (top) promote to Queen.
    /// Enemy pawns at row 0 (bottom) promote to Queen.
    pub fn check_pawn_promotion(&mut self) {
        for col in 0..5 {
            let top = BoardPos::new(col, 4);
            if matches!(self.get(top), Some(TileContent::Friendly(PieceType::Pawn))) {
                self.set(top, Some(TileContent::Friendly(PieceType::Queen)));
            }
            let bot = BoardPos::new(col, 0);
            if matches!(self.get(bot), Some(TileContent::Enemy(PieceType::Pawn))) {
                self.set(bot, Some(TileContent::Enemy(PieceType::Queen)));
            }
        }
    }
}

/// Tracks which enemy moves next (round-robin index)
#[derive(Resource, Debug, Default)]
pub struct EnemyTurnIndex {
    pub index: usize,
}

/// Per-stage AI parameters. All values scale from 0.0 (dumb) to 1.0+ (smart).
#[derive(Clone, Debug)]
pub struct AiParams {
    pub capture_bonus: i32,       // base capture score (always high)
    pub approach_weight: i32,     // how much to value getting closer
    pub threat_weight: i32,       // how much to value creating threats
    pub danger_weight: i32,       // how much to avoid dangerous squares
    pub personality: f32,         // 0.0=none, 1.0=full piece-specific tactics
    pub coordination: f32,        // 0.0=none, 1.0=full cooperation
    pub pawn_push: i32,           // how aggressively pawns advance
    pub aggression: f32,          // 0.0=passive, 1.0=very aggressive
    pub lookahead: bool,          // 2-ply lookahead enabled
}

impl AiParams {
    /// Generate AI params for a given stage. Smooth interpolation, no sudden jumps.
    pub fn for_stage(stage: u32) -> Self {
        let s = stage as f32;
        let t = (s / 50.0).min(1.0); // 0.0 at stage 1, 1.0 at stage 50

        Self {
            capture_bonus: 1000,  // always capture if possible
            approach_weight: (5.0 + t * 10.0) as i32,           // 5 → 15
            threat_weight: (10.0 + t * 40.0) as i32,            // 10 → 50
            danger_weight: (5.0 + t * 25.0) as i32,             // 5 → 30
            personality: (t * 2.0).min(1.0),                      // 0→1 over first 25 stages
            coordination: ((t - 0.3).max(0.0) * 1.43).min(1.0),  // 0 until stage 15, then ramps to 1
            pawn_push: (5.0 + t * 20.0) as i32,                  // 5 → 25
            aggression: (t * 1.5).min(1.0),                       // 0→1 over first 33 stages
            lookahead: stage >= 35,                                // only very late
        }
    }
}

/// Legacy tier function (for reference/tests)
fn ai_tier(stage: u32) -> u32 {
    match stage {
        1..=10 => 1,
        11..=20 => 2,
        21..=30 => 3,
        31..=40 => 4,
        _ => 5,
    }
}

/// Score a potential move for an enemy piece using smooth per-stage scaling.
fn score_enemy_move(
    board: &BoardState,
    from: BoardPos,
    to: BoardPos,
    enemy_type: PieceType,
    is_capture: Option<PieceType>,
    stage: u32,
) -> i32 {
    let ai = AiParams::for_stage(stage);
    let mut score = 0i32;
    let friendlies = board.friendly_positions();
    let center_dist = (to.col - 2).abs() + (to.row - 2).abs();

    // === CAPTURE (always top priority) ===
    if let Some(friendly_type) = is_capture {
        score += ai.capture_bonus + friendly_type.value() * 50;
    }

    // === APPROACH ===
    if !friendlies.is_empty() {
        let dist_before: i32 = friendlies.iter().map(|(fp, _)| {
            (from.col - fp.col).abs() + (from.row - fp.row).abs()
        }).min().unwrap_or(99);
        let dist_after: i32 = friendlies.iter().map(|(fp, _)| {
            (to.col - fp.col).abs() + (to.row - fp.row).abs()
        }).min().unwrap_or(99);
        score += (dist_before - dist_after) * ai.approach_weight;
    }
    score += (4 - center_dist) * 2;

    // === PAWN PUSH (always, scales with stage) ===
    if enemy_type == PieceType::Pawn {
        let rows_to_promote = to.row;
        score += (4 - rows_to_promote) * ai.pawn_push;
        if rows_to_promote <= 1 { score += ai.pawn_push * 5; }
        if rows_to_promote == 0 { score += ai.pawn_push * 10; } // promotion!
    }

    // === PIECE PERSONALITY (smooth ramp) ===
    let p = ai.personality;
    if p > 0.01 {
        let p_scale = (p * 100.0) as i32; // 0-100
        match enemy_type {
            PieceType::Knight => {
                let threats = board.calculate_enemy_captures(to, enemy_type);
                if threats.len() >= 2 { score += p_scale; } // fork
                score += (4 - center_dist) * (p_scale / 15);
            }
            PieceType::Bishop => {
                if let Some(closest) = friendlies.iter().map(|(fp, _)| {
                    (to.col - fp.col).abs() + (to.row - fp.row).abs()
                }).min() {
                    if closest >= 2 && closest <= 3 { score += p_scale / 2; }
                }
            }
            PieceType::Rook => {
                let threats = board.calculate_enemy_captures(to, enemy_type);
                score += threats.len() as i32 * (p_scale / 3);
            }
            PieceType::Queen => {
                if let Some((fp, ft)) = friendlies.iter().max_by_key(|(_, ft)| ft.value()) {
                    let dist = (to.col - fp.col).abs() + (to.row - fp.row).abs();
                    score += (8 - dist) * ft.value() * (p_scale / 30).max(1);
                }
            }
            _ => {} // Pawn handled above
        }
    }

    // === THREAT CREATION (smooth ramp) ===
    {
        let threats = board.calculate_enemy_captures(to, enemy_type);
        score += threats.len() as i32 * ai.threat_weight;
        for (_, ft) in &threats {
            score += ft.value() * (ai.threat_weight / 4);
        }
    }

    // === COORDINATION (smooth ramp) ===
    let c = ai.coordination;
    if c > 0.01 {
        let c_scale = (c * 60.0) as i32;
        let other_enemies = board.enemy_positions();
        for (ep, et) in &other_enemies {
            if *ep == from { continue; }
            let their_threats = board.calculate_enemy_captures(*ep, *et);
            let our_threats = board.calculate_enemy_captures(to, enemy_type);
            // Coordinated attack bonus
            for (our_target, _) in &our_threats {
                if their_threats.iter().any(|(tt, _)| tt == our_target) {
                    score += c_scale;
                }
            }
            // Pincer bonus
            for (fp, _) in &friendlies {
                let my_dir = ((to.col - fp.col).signum(), (to.row - fp.row).signum());
                let their_dir = ((ep.col - fp.col).signum(), (ep.row - fp.row).signum());
                if my_dir.0 == -their_dir.0 && my_dir.1 == -their_dir.1 {
                    score += c_scale * 2 / 3;
                }
            }
        }
    }

    // === DANGER AVOIDANCE (smooth ramp) ===
    for (fp, ft) in &friendlies {
        let could_reach = board.valid_moves_for_friendly(*fp, *ft);
        if could_reach.contains(&to) {
            score -= ai.danger_weight + (ai.danger_weight * enemy_type.value() / 5);
        }
    }

    // === AGGRESSION (smooth ramp) ===
    if ai.aggression > 0.01 {
        let a = (ai.aggression * 12.0) as i32;
        if !friendlies.is_empty() {
            let min_dist: i32 = friendlies.iter().map(|(fp, _)| {
                (to.col - fp.col).abs() + (to.row - fp.row).abs()
            }).min().unwrap_or(99);
            score += (6 - min_dist).max(0) * a;
        }
        // Slight unpredictability
        score += ((from.col * 7 + from.row * 13 + to.col * 3) % (a.max(1) as i32));
    }

    // === LOOKAHEAD ===
    if ai.lookahead && is_capture.is_none() {
        let future = board.calculate_enemy_captures(to, enemy_type);
        if let Some((_, ft)) = future.iter().max_by_key(|(_, ft)| ft.value()) {
            score += 100 + ft.value() * 20;
        }
    }

    score
}

/// Execute ONE enemy's turn using scoring-based AI.
/// Returns (from, to, captured_friendly_type?) or None if no enemy acted.
pub fn execute_enemy_turn(board: &mut BoardState, turn_index: &mut EnemyTurnIndex, stage: u32) -> Option<(BoardPos, BoardPos, Option<PieceType>)> {
    let enemies = board.enemy_positions();
    if enemies.is_empty() {
        turn_index.index = 0;
        return None;
    }

    if turn_index.index >= enemies.len() {
        turn_index.index = 0;
    }

    // Try each enemy starting from current index. Skip stuck ones.
    let num_enemies = enemies.len();
    for _ in 0..num_enemies {
        let idx = turn_index.index;
        turn_index.index = (turn_index.index + 1) % num_enemies;

        let (enemy_pos, enemy_type) = enemies[idx];

        if !matches!(board.get(enemy_pos), Some(TileContent::Enemy(_))) {
            continue;
        }

        let mut candidates: Vec<(BoardPos, Option<PieceType>, i32)> = Vec::new();

        // Capture moves
        let captures = board.calculate_enemy_captures(enemy_pos, enemy_type);
        for (target, friendly_type) in &captures {
            let s = score_enemy_move(board, enemy_pos, *target, enemy_type, Some(*friendly_type), stage);
            candidates.push((*target, Some(*friendly_type), s));
        }

        // Normal moves
        let moves = board.enemy_valid_moves(enemy_pos, enemy_type);
        for dest in &moves {
            let s = score_enemy_move(board, enemy_pos, *dest, enemy_type, None, stage);
            candidates.push((*dest, None, s));
        }

        if candidates.is_empty() {
            continue; // This enemy is stuck, try next one
        }

        candidates.sort_by(|a, b| b.2.cmp(&a.2));
        let (best_dest, captured, _score) = candidates[0];

        board.set(enemy_pos, None);
        board.set(best_dest, Some(TileContent::Enemy(enemy_type)));

        // Check pawn promotion after move
        board.check_pawn_promotion();

        return Some((enemy_pos, best_dest, captured));
    }

    None // All enemies are stuck
}

// --- Deck ---

#[derive(Resource, Debug)]
pub struct Deck {
    pub cards: Vec<PieceType>,
}

impl Default for Deck {
    fn default() -> Self {
        let mut cards = Vec::new();
        for _ in 0..5 { cards.push(PieceType::Pawn); }
        for _ in 0..3 { cards.push(PieceType::Knight); }
        for _ in 0..3 { cards.push(PieceType::Bishop); }
        for _ in 0..2 { cards.push(PieceType::Rook); }
        for _ in 0..2 { cards.push(PieceType::Queen); }
        let mut rng = rand::rng();
        cards.shuffle(&mut rng);
        Self { cards }
    }
}

impl Deck {
    pub fn draw(&mut self) -> Option<PieceType> {
        self.cards.pop()
    }

    pub fn add(&mut self, piece: PieceType) {
        self.cards.push(piece);
        let mut rng = rand::rng();
        self.cards.shuffle(&mut rng);
    }

    pub fn reshuffle(&mut self, discard: &mut Vec<PieceType>) {
        self.cards.append(discard);
        let mut rng = rand::rng();
        self.cards.shuffle(&mut rng);
    }
}

// --- Hand ---

#[derive(Resource, Debug, Default)]
pub struct Hand {
    pub cards: Vec<Option<PieceType>>, // always length 3
    pub selected: Option<usize>,
}

impl Hand {
    pub fn new() -> Self {
        Self {
            cards: vec![None, None, None],
            selected: None,
        }
    }

    pub fn fill_from_deck(&mut self, deck: &mut Deck) {
        for slot in self.cards.iter_mut() {
            if slot.is_none() {
                *slot = deck.draw();
            }
        }
    }

    pub fn take_selected(&mut self) -> Option<PieceType> {
        if let Some(idx) = self.selected {
            let piece = self.cards[idx].take();
            self.selected = None;
            piece
        } else {
            None
        }
    }

    pub fn selected_piece(&self) -> Option<PieceType> {
        self.selected.and_then(|idx| self.cards[idx])
    }
}

// --- Wave Config ---

pub struct WaveConfig {
    pub enemy_count: usize,
    pub max_turns: u32,
}

pub fn wave_config(wave: u32) -> WaveConfig {
    match wave {
        1 => WaveConfig { enemy_count: 4, max_turns: 8 },
        2 => WaveConfig { enemy_count: 5, max_turns: 8 },
        3 => WaveConfig { enemy_count: 5, max_turns: 7 },
        4 => WaveConfig { enemy_count: 6, max_turns: 7 },
        5 => WaveConfig { enemy_count: 7, max_turns: 6 },
        _ => WaveConfig { enemy_count: 7, max_turns: 6 },
    }
}

// --- Game Progress ---

#[derive(Resource, Debug)]
pub struct GameProgress {
    pub wave: u32,
    pub turn: u32,
    pub max_turns: u32,
    pub score: u64,
    pub multiplier: f64,
    pub wave_score: u64,
    pub discard_pile: Vec<PieceType>,
}

impl Default for GameProgress {
    fn default() -> Self {
        Self {
            wave: 1,
            turn: 0,
            max_turns: 8,
            score: 0,
            multiplier: 1.0,
            wave_score: 0,
            discard_pile: Vec::new(),
        }
    }
}

// --- Modifiers ---

#[derive(Debug, Clone)]
pub struct Modifier {
    pub name: String,
    pub description: String,
    pub kind: ModifierKind,
}

#[derive(Debug, Clone)]
pub enum ModifierKind {
    /// Multiply score when capturing with this piece type
    PieceMultiplier { piece: PieceType, multiplier: f64 },
    /// Multiply score on multi-capture (2+ in one placement)
    ComboMultiplier { threshold: usize, multiplier: f64 },
    /// Grant bonus turns when capturing with this piece
    BonusTurn { piece: PieceType, turns: u32 },
    /// This wave, pawns move like another piece
    PawnUpgrade { to: PieceType },
}

#[derive(Resource, Debug, Default)]
pub struct ActiveModifiers {
    pub modifiers: Vec<Modifier>,
}

impl ActiveModifiers {
    pub fn total_multiplier_for_capture(&self, piece: PieceType, capture_count: usize) -> f64 {
        let mut mult = 1.0;
        for m in &self.modifiers {
            match &m.kind {
                ModifierKind::PieceMultiplier { piece: p, multiplier } if *p == piece => {
                    mult *= multiplier;
                }
                ModifierKind::ComboMultiplier { threshold, multiplier } if capture_count >= *threshold => {
                    mult *= multiplier;
                }
                _ => {}
            }
        }
        mult
    }

    pub fn bonus_turns_for_capture(&self, piece: PieceType) -> u32 {
        self.modifiers.iter().filter_map(|m| {
            if let ModifierKind::BonusTurn { piece: p, turns } = &m.kind {
                if *p == piece { return Some(*turns); }
            }
            None
        }).sum()
    }

    pub fn pawn_upgrade(&self) -> Option<PieceType> {
        self.modifiers.iter().find_map(|m| {
            if let ModifierKind::PawnUpgrade { to } = &m.kind {
                Some(*to)
            } else {
                None
            }
        })
    }
}

/// Generate 3 random modifier choices for selection
pub fn generate_modifier_choices() -> Vec<Modifier> {
    let all = vec![
        Modifier {
            name: "Bishop Power".into(),
            description: "Bishop capture x2".into(),
            kind: ModifierKind::PieceMultiplier { piece: PieceType::Bishop, multiplier: 2.0 },
        },
        Modifier {
            name: "Rook Power".into(),
            description: "Rook capture x3".into(),
            kind: ModifierKind::PieceMultiplier { piece: PieceType::Rook, multiplier: 3.0 },
        },
        Modifier {
            name: "Multi Capture".into(),
            description: "2+ captures x1.5".into(),
            kind: ModifierKind::ComboMultiplier { threshold: 2, multiplier: 1.5 },
        },
        Modifier {
            name: "Knight Jump".into(),
            description: "+1 bonus turn on Knight capture".into(),
            kind: ModifierKind::BonusTurn { piece: PieceType::Knight, turns: 1 },
        },
        Modifier {
            name: "Pawn Upgrade".into(),
            description: "Pawns move as Rooks this wave".into(),
            kind: ModifierKind::PawnUpgrade { to: PieceType::Rook },
        },
    ];

    let mut rng = rand::rng();
    let mut choices = all;
    choices.shuffle(&mut rng);
    choices.truncate(3);
    choices
}

// --- Modifier Choices (for selection screen) ---

#[derive(Resource, Debug, Default)]
pub struct ModifierChoices {
    pub choices: Vec<Modifier>,
}

// --- Pending Action (replaces events) ---

#[derive(Resource, Debug, Default)]
pub struct PendingAction {
    pub place_at: Option<BoardPos>,
    pub move_piece: Option<(BoardPos, BoardPos)>, // (from, to)
}

/// Currently selected board piece for moving
#[derive(Resource, Debug, Default)]
pub struct SelectedBoardPiece {
    pub pos: Option<BoardPos>,
}

// --- Game Stats (for UI display) ---

#[derive(Resource, Debug, Default)]
pub struct GameStats {
    pub total_captures: u32,
    pub total_losses: u32,
    pub combo: u32,
    pub max_combo: u32,
    pub xp: u32,
    pub best_score: u64,
}

// --- Score Animation ---

#[derive(Resource, Debug)]
pub struct ScoreAnimation {
    pub displayed: f64,   // currently shown score (animating)
    pub target: u64,      // actual score to reach
    pub speed: f64,       // points per second
    pub animating: bool,
}

impl Default for ScoreAnimation {
    fn default() -> Self {
        Self { displayed: 0.0, target: 0, speed: 200.0, animating: false }
    }
}

// --- Spawn Enemies ---

/// Configuration for enemy spawning. Used by both game and simulation.
pub struct SpawnConfig<'a> {
    /// Which piece types to choose from. If None, uses wave-based defaults.
    pub enemy_pool: Option<&'a [PieceType]>,
    /// Board size (default 5)
    pub board_size: i32,
    /// Minimum row for non-pawn enemies (default 2)
    pub min_row: i32,
    /// Minimum row for pawn enemies (default 3, they need room to move down)
    pub pawn_min_row: i32,
    /// Excluded positions (destroyed tiles, etc.)
    pub excluded: &'a [BoardPos],
}

impl<'a> Default for SpawnConfig<'a> {
    fn default() -> Self {
        Self {
            enemy_pool: None,
            board_size: 5,
            min_row: 2,
            pawn_min_row: 3,
            excluded: &[],
        }
    }
}

/// Spawn enemies with full configuration control.
pub fn spawn_enemies_with_config(board: &mut BoardState, count: usize, wave: u32, config: &SpawnConfig) {
    let mut rng = rand::rng();
    let default_pool_early = [PieceType::Pawn, PieceType::Pawn, PieceType::Knight, PieceType::Bishop];
    let default_pool_late = [PieceType::Pawn, PieceType::Knight, PieceType::Bishop, PieceType::Rook, PieceType::Queen];

    let pool: &[PieceType] = config.enemy_pool.unwrap_or(
        if wave <= 2 { &default_pool_early } else { &default_pool_late }
    );

    let bs = config.board_size;
    let mut empty_upper: Vec<BoardPos> = Vec::new();
    let mut empty_pawn: Vec<BoardPos> = Vec::new();

    for row in 0..bs {
        for col in 0..bs {
            let pos = BoardPos::new(col, row);
            if !board.is_empty(pos) || config.excluded.contains(&pos) { continue; }
            if row >= config.min_row {
                empty_upper.push(pos);
            }
            if row >= config.pawn_min_row {
                empty_pawn.push(pos);
            }
        }
    }

    empty_upper.shuffle(&mut rng);
    empty_pawn.shuffle(&mut rng);

    for _ in 0..count {
        let enemy_type = *pool.choose(&mut rng).unwrap_or(&PieceType::Pawn);

        let pos = if enemy_type == PieceType::Pawn {
            empty_pawn.pop().or_else(|| empty_upper.pop())
        } else {
            empty_upper.pop()
        };

        if let Some(p) = pos {
            board.set(p, Some(TileContent::Enemy(enemy_type)));
            empty_pawn.retain(|x| *x != p);
            empty_upper.retain(|x| *x != p);
        }
    }
}

/// Simple wrapper: spawn enemies with default config (for the main game).
pub fn spawn_enemies(board: &mut BoardState, count: usize, wave: u32) {
    spawn_enemies_with_config(board, count, wave, &SpawnConfig::default());
}
