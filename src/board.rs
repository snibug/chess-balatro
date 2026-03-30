use bevy::prelude::*;
use crate::game::*;
use crate::pixel_art::{PieceTextures, piece_type_index};

// --- Constants ---

pub const TILE_SIZE: f32 = 90.0;
pub const TILE_GAP: f32 = 4.0;
pub const BOARD_SIZE: usize = 5;
pub const BOARD_OFFSET_Y: f32 = 20.0; // board slightly above center

// Colors (refined palette)
pub const COLOR_LIGHT_TILE: Color = Color::srgb(0.91, 0.84, 0.71); // #E8D5B5 warm beige
pub const COLOR_DARK_TILE: Color = Color::srgb(0.55, 0.42, 0.29);  // #8B6B4A rich brown
pub const COLOR_BG: Color = Color::srgb(0.05, 0.05, 0.10);         // #0D0D1A very dark navy
pub const COLOR_HIGHLIGHT: Color = Color::srgba(0.30, 0.69, 0.31, 0.5); // green highlight
pub const COLOR_INVALID: Color = Color::srgba(0.96, 0.26, 0.21, 0.5);   // red highlight
pub const COLOR_ENEMY_TINT: Color = Color::srgb(0.9, 0.2, 0.2);
pub const COLOR_FRIENDLY_TINT: Color = Color::srgb(0.3, 0.6, 1.0);

// --- Components ---

#[derive(Component)]
pub struct BoardTile {
    pub pos: BoardPos,
}

#[derive(Component)]
pub struct TileHighlight;

#[derive(Component)]
pub struct PieceSprite {
    pub pos: BoardPos,
}

#[derive(Component)]
pub struct BoardRoot;

/// Pop-in animation (player placement)
#[derive(Component)]
pub struct PopAnim {
    pub timer: f32,
    pub duration: f32,
}

/// Slide animation (enemy movement)
#[derive(Component)]
pub struct SlideAnim {
    pub from: Vec3,
    pub to: Vec3,
    pub timer: f32,
    pub duration: f32,
}

/// Tracks positions that need animation this frame
#[derive(Resource, Default)]
pub struct AnimationQueue {
    pub player_placed: Option<BoardPos>,
    pub player_moved: Option<(BoardPos, BoardPos, PieceType)>,
    pub enemy_moved: Option<(BoardPos, BoardPos, PieceType, bool)>,
    pub attack_strike: Option<(BoardPos, BoardPos, PieceType)>,
    /// Chain capture: list of (from, to) positions for sequential animation
    pub chain_captures: Vec<(BoardPos, BoardPos)>,
    pub chain_piece_type: Option<PieceType>,
    pub chain_index: usize, // current chain step being animated
}

/// Chain capture VFX: big text + particles
#[derive(Component)]
pub struct ChainText {
    pub timer: f32,
}

/// Screen shake state
#[derive(Resource, Default)]
pub struct ScreenShake {
    pub intensity: f32,
    pub timer: f32,
}

/// Capture burst particle
#[derive(Component)]
pub struct CaptureParticle {
    pub timer: f32,
    pub velocity: Vec2,
}

/// Strike animation: attacker ghost flies to target, then spawns hit effect
#[derive(Component)]
pub struct StrikeAnim {
    pub from: Vec3,
    pub to: Vec3,
    pub timer: f32,
    pub duration: f32,
}

/// Hit burst effect at capture location
#[derive(Component)]
pub struct HitEffect {
    pub timer: f32,
}

/// Turn phase state machine
#[derive(Resource, Debug, Clone, Copy, PartialEq, Default)]
pub enum TurnPhase {
    #[default]
    PlayerInput,       // Player can act
    PlayerAnimating,   // Player's action is animating
    EnemyWait(f32),    // Brief pause before enemy acts (shows board state)
    EnemyAnimating,    // Enemy's action is animating
}

/// Visual overlay for turn indication
#[derive(Component)]
pub struct TurnIndicatorOverlay;

// --- Coordinate Helpers ---

pub fn board_to_world(pos: BoardPos) -> Vec3 {
    let total = BOARD_SIZE as f32 * TILE_SIZE + (BOARD_SIZE as f32 - 1.0) * TILE_GAP;
    let start_x = -total / 2.0 + TILE_SIZE / 2.0;
    let start_y = -total / 2.0 + TILE_SIZE / 2.0 + BOARD_OFFSET_Y;

    Vec3::new(
        start_x + pos.col as f32 * (TILE_SIZE + TILE_GAP),
        start_y + pos.row as f32 * (TILE_SIZE + TILE_GAP),
        0.0,
    )
}

pub fn world_to_board(world_pos: Vec2) -> Option<BoardPos> {
    let total = BOARD_SIZE as f32 * TILE_SIZE + (BOARD_SIZE as f32 - 1.0) * TILE_GAP;
    let start_x = -total / 2.0;
    let start_y = -total / 2.0 + BOARD_OFFSET_Y;

    let local_x = world_pos.x - start_x;
    let local_y = world_pos.y - start_y;

    if local_x < 0.0 || local_y < 0.0 {
        return None;
    }

    let col = (local_x / (TILE_SIZE + TILE_GAP)) as i32;
    let row = (local_y / (TILE_SIZE + TILE_GAP)) as i32;

    // Check if we're within a tile (not in the gap)
    let tile_local_x = local_x - col as f32 * (TILE_SIZE + TILE_GAP);
    let tile_local_y = local_y - row as f32 * (TILE_SIZE + TILE_GAP);

    if tile_local_x <= TILE_SIZE && tile_local_y <= TILE_SIZE {
        let pos = BoardPos::new(col, row);
        if pos.is_valid() {
            return Some(pos);
        }
    }

    None
}

// --- Systems ---

pub fn spawn_board(mut commands: Commands) {
    // Board background
    let total = BOARD_SIZE as f32 * TILE_SIZE + (BOARD_SIZE as f32 - 1.0) * TILE_GAP;
    commands.spawn((
        Sprite {
            color: Color::srgb(0.15, 0.15, 0.22),
            custom_size: Some(Vec2::new(total + 20.0, total + 20.0)),
            ..default()
        },
        Transform::from_xyz(0.0, BOARD_OFFSET_Y, -1.0),
        BoardRoot,
    ));

    // Tiles
    for row in 0..BOARD_SIZE {
        for col in 0..BOARD_SIZE {
            let pos = BoardPos::new(col as i32, row as i32);
            let is_light = (row + col) % 2 == 0;
            let color = if is_light { COLOR_LIGHT_TILE } else { COLOR_DARK_TILE };
            let world = board_to_world(pos);

            commands.spawn((
                Sprite {
                    color,
                    custom_size: Some(Vec2::new(TILE_SIZE, TILE_SIZE)),
                    ..default()
                },
                Transform::from_translation(world),
                BoardTile { pos },
            ));
        }
    }
}

pub fn piece_size() -> Vec2 {
    let piece_h = TILE_SIZE * 1.0;
    let piece_w = piece_h * 0.55;
    Vec2::new(piece_w, piece_h)
}

/// Y offset to center piece sprite within tile (sprite is taller than wide)
pub const PIECE_Y_OFFSET: f32 = 4.0;

pub fn update_piece_sprites(
    mut commands: Commands,
    board: Res<BoardState>,
    mut anim_queue: ResMut<AnimationQueue>,
    existing: Query<Entity, With<PieceSprite>>,
    textures: Option<Res<PieceTextures>>,
) {
    // Remove all existing piece sprites (but not slide anims)
    for entity in existing.iter() {
        commands.entity(entity).despawn();
    }

    let Some(textures) = textures else { return };

    let size = piece_size();

    // Read and clear animation queue
    let player_placed = anim_queue.player_placed.take();
    let player_moved = anim_queue.player_moved.take();
    let enemy_moved = anim_queue.enemy_moved.take();

    // If a piece is sliding, don't render it at destination yet
    let sliding_dest = enemy_moved.map(|(_, to, _, _)| to)
        .or(player_moved.map(|(_, to, _)| to));

    for row in 0..5 {
        for col in 0..5 {
            let pos = BoardPos::new(col, row);
            if let Some(content) = board.get(pos) {
                // Skip the enemy at slide destination (it's being animated)
                if sliding_dest == Some(pos) {
                    continue;
                }

                let world = board_to_world(pos);
                let (piece_type, is_enemy) = match content {
                    TileContent::Enemy(pt) => (pt, true),
                    TileContent::Friendly(pt) => (pt, false),
                };

                let idx = piece_type_index(piece_type);
                let texture = if is_enemy {
                    textures.enemy[idx].clone()
                } else {
                    textures.friendly[idx].clone()
                };

                let is_just_placed = !is_enemy && player_placed == Some(pos);

                let initial_scale = if is_just_placed { 0.0 } else { 1.0 };

                let mut entity_cmd = commands.spawn((
                    Sprite {
                        image: texture,
                        custom_size: Some(size),
                        ..default()
                    },
                    Transform::from_translation(world + Vec3::new(0.0, PIECE_Y_OFFSET, 2.0))
                        .with_scale(Vec3::splat(initial_scale)),
                    PieceSprite { pos },
                ));

                if is_just_placed {
                    entity_cmd.insert(PopAnim { timer: 0.0, duration: 0.2 });
                }
            }
        }
    }

    // Spawn slide animation for player piece movement
    if let Some((from, to, piece_type)) = player_moved {
        let idx = piece_type_index(piece_type);
        let texture = textures.friendly[idx].clone();
        spawn_slide_anim(&mut commands, texture, size, from, to, 0.2);
    }

    // Spawn slide animation for enemy movement
    if let Some((from, to, piece_type, _is_capture)) = enemy_moved {
        let idx = piece_type_index(piece_type);
        let texture = textures.enemy[idx].clone();
        spawn_slide_anim(&mut commands, texture, size, from, to, 0.25);
    }

    // Spawn strike animation (attacker ghost flies to captured enemy)
    if let Some((from, target, piece_type)) = anim_queue.attack_strike.take() {
        let idx = piece_type_index(piece_type);
        let texture = textures.friendly[idx].clone();
        let from_world = board_to_world(from) + Vec3::Z * 5.0;
        let to_world = board_to_world(target) + Vec3::Z * 5.0;
        commands.spawn((
            Sprite {
                image: texture,
                custom_size: Some(size * 0.8),
                color: Color::srgba(1.0, 1.0, 1.0, 0.7),
                ..default()
            },
            Transform::from_translation(from_world),
            StrikeAnim {
                from: from_world,
                to: to_world,
                timer: 0.0,
                duration: 0.15,
            },
        ));
    }
}

pub fn spawn_slide_anim(commands: &mut Commands, texture: Handle<Image>, size: Vec2, from: BoardPos, to: BoardPos, duration: f32) {
    let from_world = board_to_world(from) + Vec3::new(0.0, PIECE_Y_OFFSET, 4.0);
    let to_world = board_to_world(to) + Vec3::new(0.0, PIECE_Y_OFFSET, 4.0);
    commands.spawn((
        Sprite {
            image: texture,
            custom_size: Some(size),
            ..default()
        },
        Transform::from_translation(from_world),
        SlideAnim {
            from: from_world,
            to: to_world,
            timer: 0.0,
            duration,
        },
    ));
}

/// Animate pop-in (scale 0 → 1)
pub fn animate_pop(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut PopAnim, &mut Transform)>,
) {
    for (entity, mut anim, mut transform) in query.iter_mut() {
        anim.timer += time.delta_secs();
        let t = (anim.timer / anim.duration).min(1.0);
        let scale = if t < 0.7 {
            t / 0.7 * 1.15
        } else {
            1.15 - (t - 0.7) / 0.3 * 0.15
        };
        transform.scale = Vec3::splat(scale);
        if t >= 1.0 {
            transform.scale = Vec3::ONE;
            commands.entity(entity).remove::<PopAnim>();
        }
    }
}

/// Animate strike: attacker ghost flies to target, spawns hit burst on arrival
pub fn animate_strike(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut StrikeAnim, &mut Transform)>,
) {
    for (entity, mut anim, mut transform) in query.iter_mut() {
        anim.timer += time.delta_secs();
        let t = (anim.timer / anim.duration).min(1.0);
        // Fast ease-in
        let ease_t = t * t;
        transform.translation = anim.from.lerp(anim.to, ease_t);

        if t >= 1.0 {
            // Spawn hit burst at target
            let hit_pos = anim.to;
            commands.spawn((
                Sprite {
                    color: Color::srgba(1.0, 0.9, 0.3, 0.9),
                    custom_size: Some(Vec2::splat(TILE_SIZE * 1.2)),
                    ..default()
                },
                Transform::from_translation(hit_pos + Vec3::Z * 6.0),
                HitEffect { timer: 0.3 },
            ));
            commands.entity(entity).despawn();
        }
    }
}

/// Animate hit burst: flash + shrink + fade
pub fn animate_hit_effect(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut HitEffect, &mut Transform, &mut Sprite)>,
) {
    for (entity, mut hit, mut transform, mut sprite) in query.iter_mut() {
        hit.timer -= time.delta_secs();
        let t = (hit.timer / 0.3).clamp(0.0, 1.0);
        transform.scale = Vec3::splat(0.5 + t * 0.5);
        sprite.color = Color::srgba(1.0, 0.9, 0.3, t * 0.9);
        if hit.timer <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

/// Check if all player animations, score animation, AND chain queue are done
pub fn check_player_anim_done(
    pop_query: Query<&PopAnim>,
    strike_query: Query<&StrikeAnim>,
    slide_query: Query<&SlideAnim>,
    score_anim: Res<ScoreAnimation>,
    anim_queue: Res<AnimationQueue>,
    mut turn_phase: ResMut<TurnPhase>,
) {
    if *turn_phase != TurnPhase::PlayerAnimating { return; }
    let chain_done = anim_queue.chain_captures.is_empty() || anim_queue.chain_index >= anim_queue.chain_captures.len();
    if pop_query.is_empty() && strike_query.is_empty() && slide_query.is_empty() && !score_anim.animating && chain_done {
        *turn_phase = TurnPhase::EnemyWait(0.3);
    }
}

/// Brief pause between player and enemy turn so player can see the board
pub fn tick_enemy_wait(
    time: Res<Time>,
    mut turn_phase: ResMut<TurnPhase>,
) {
    if let TurnPhase::EnemyWait(ref mut timer) = *turn_phase {
        *timer -= time.delta_secs();
        if *timer <= 0.0 {
            *turn_phase = TurnPhase::EnemyAnimating;
        }
    }
}

/// Animate slide (lerp position A → B, then despawn).
/// Only transitions EnemyAnimating → PlayerInput (player anim handled by check_player_anim_done).
pub fn animate_slide(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut SlideAnim, &mut Transform)>,
    mut turn_phase: ResMut<TurnPhase>,
) {
    let mut any_active = false;
    for (entity, mut anim, mut transform) in query.iter_mut() {
        any_active = true;
        anim.timer += time.delta_secs();
        let t = (anim.timer / anim.duration).min(1.0);
        let ease_t = 1.0 - (1.0 - t) * (1.0 - t);
        transform.translation = anim.from.lerp(anim.to, ease_t);
        if t >= 1.0 {
            commands.entity(entity).despawn();
        }
    }
    // Enemy slide done → player input
    if *turn_phase == TurnPhase::EnemyAnimating && !any_active {
        *turn_phase = TurnPhase::PlayerInput;
    }
}

/// Update board background tint based on whose turn it is
pub fn update_turn_indicator(
    turn_phase: Res<TurnPhase>,
    mut board_root: Query<&mut Sprite, With<BoardRoot>>,
) {
    let color = match *turn_phase {
        TurnPhase::PlayerInput => Color::srgb(0.12, 0.14, 0.22),     // neutral dark blue
        TurnPhase::PlayerAnimating => Color::srgb(0.12, 0.17, 0.28), // slight blue tint
        TurnPhase::EnemyWait(_) => Color::srgb(0.18, 0.12, 0.12),   // transitioning to red
        TurnPhase::EnemyAnimating => Color::srgb(0.22, 0.12, 0.12),  // red tint = enemy turn
    };
    for mut sprite in board_root.iter_mut() {
        sprite.color = color;
    }
}

// === VFX Systems ===

/// Screen shake: jitter camera based on ScreenShake resource
pub fn apply_screen_shake(
    time: Res<Time>,
    mut shake: ResMut<ScreenShake>,
    mut camera_q: Query<&mut Transform, With<Camera2d>>,
) {
    if shake.timer <= 0.0 { return; }
    shake.timer -= time.delta_secs();

    let Ok(mut cam) = camera_q.single_mut() else { return };
    if shake.timer <= 0.0 {
        cam.translation.x = 0.0;
        cam.translation.y = 0.0;
        shake.intensity = 0.0;
    } else {
        let t = shake.timer * 30.0; // frequency
        let x = (t * 1.3).sin() * shake.intensity;
        let y = (t * 1.7).cos() * shake.intensity;
        cam.translation.x = x;
        cam.translation.y = y;
    }
}

/// Spawn capture burst particles at a world position
pub fn spawn_capture_burst(commands: &mut Commands, pos: Vec3, chain_level: u32) {
    let num_particles = 8 + chain_level * 4; // more particles for higher chains
    let base_speed = 60.0 + chain_level as f32 * 25.0; // slower, more majestic

    for i in 0..num_particles {
        let angle = (i as f32 / num_particles as f32) * std::f32::consts::TAU;
        let speed_variation = 0.7 + (i as f32 * 0.37).sin().abs() * 0.6;
        let velocity = Vec2::new(angle.cos(), angle.sin()) * base_speed * speed_variation;

        // Gold/orange/white particles
        let color = match i % 3 {
            0 => Color::srgb(1.0, 0.84, 0.0),  // gold
            1 => Color::srgb(1.0, 0.5, 0.0),    // orange
            _ => Color::srgb(1.0, 1.0, 0.8),    // white-yellow
        };

        let size = 5.0 + chain_level as f32 * 2.0; // bigger particles

        commands.spawn((
            Sprite {
                color,
                custom_size: Some(Vec2::splat(size)),
                ..default()
            },
            Transform::from_translation(pos + Vec3::Z * 8.0),
            CaptureParticle { timer: 0.8 + chain_level as f32 * 0.2, velocity }, // longer life
        ));
    }
}

/// Animate capture particles: move + fade + shrink
pub fn animate_capture_particles(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut CaptureParticle, &mut Transform, &mut Sprite)>,
) {
    for (entity, mut particle, mut transform, mut sprite) in query.iter_mut() {
        particle.timer -= time.delta_secs();
        let dt = time.delta_secs();

        // Move
        transform.translation.x += particle.velocity.x * dt;
        transform.translation.y += particle.velocity.y * dt;

        // Slow down
        particle.velocity *= 0.95;

        // Fade + shrink
        let t = (particle.timer / 0.5).clamp(0.0, 1.0);
        sprite.color = sprite.color.with_alpha(t);
        transform.scale = Vec3::splat(t);

        if particle.timer <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

/// Spawn chain combo text: "CHAIN x3!" at center of screen
pub fn spawn_chain_text(commands: &mut Commands, chain_count: u32) {
    let size = 42.0 + chain_count as f32 * 12.0; // even bigger
    let color = match chain_count {
        2 => Color::srgb(1.0, 0.84, 0.0),     // gold
        3 => Color::srgb(1.0, 0.5, 0.0),       // orange
        4 => Color::srgb(1.0, 0.2, 0.2),       // red
        _ => Color::srgb(1.0, 0.0, 1.0),       // purple for 5+
    };

    let text = if chain_count >= 5 {
        format!("CHAIN x{}!!", chain_count) // extra ! for 5+
    } else {
        format!("CHAIN x{}!", chain_count)
    };

    commands.spawn((
        Text2d::new(text),
        TextFont { font_size: size, ..default() },
        TextColor(color),
        Transform::from_xyz(0.0, 100.0, 20.0).with_scale(Vec3::splat(0.3)),
        ChainText { timer: 1.8 }, // longer display
    ));
}

/// Animate chain text: scale up then fade
pub fn animate_chain_text(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut ChainText, &mut Transform, &mut TextColor)>,
) {
    for (entity, mut ct, mut transform, mut color) in query.iter_mut() {
        ct.timer -= time.delta_secs();
        let life = 1.8;
        let t = ((life - ct.timer) / life).clamp(0.0, 1.0);

        // Scale: dramatic pop from 0.3 → 1.4 → settle to 1.1
        let scale = if t < 0.15 {
            0.3 + t / 0.15 * 1.1 // 0.3 → 1.4 (fast pop)
        } else if t < 0.35 {
            1.4 - (t - 0.15) / 0.2 * 0.3 // 1.4 → 1.1 (settle)
        } else {
            1.1
        };
        transform.scale = Vec3::splat(scale);

        // Float up
        transform.translation.y += 30.0 * time.delta_secs();

        // Fade after 60%
        let alpha = if t > 0.6 { 1.0 - (t - 0.6) / 0.4 } else { 1.0 };
        color.0 = color.0.with_alpha(alpha as f32);

        if ct.timer <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

pub fn update_highlights(
    mut commands: Commands,
    board: Res<BoardState>,
    hand: Res<Hand>,
    selected_piece: Res<SelectedBoardPiece>,
    existing: Query<Entity, With<TileHighlight>>,
    window_query: Query<&Window>,
    camera_query: Query<(&Camera, &GlobalTransform)>,
    textures: Option<Res<PieceTextures>>,
) {
    for entity in existing.iter() {
        commands.entity(entity).despawn();
    }

    let Ok(window) = window_query.single() else { return };
    let Some(cursor_pos) = window.cursor_position() else { return };
    let Ok((camera, cam_transform)) = camera_query.single() else { return };
    let Ok(world_pos) = camera.viewport_to_world_2d(cam_transform, cursor_pos) else { return };
    let hover_pos = world_to_board(world_pos);

    // MODE 1: Board piece selected for moving
    if let Some(sel_pos) = selected_piece.pos {
        if let Some(TileContent::Friendly(piece_type)) = board.get(sel_pos) {
            let valid_moves = board.valid_moves_for_friendly(sel_pos, piece_type);

            // Highlight selected piece
            let sel_world = board_to_world(sel_pos);
            commands.spawn((
                Sprite {
                    color: Color::srgba(0.3, 0.6, 1.0, 0.5), // blue for selected
                    custom_size: Some(Vec2::new(TILE_SIZE, TILE_SIZE)),
                    ..default()
                },
                Transform::from_translation(sel_world + Vec3::Z * 1.0),
                TileHighlight,
            ));

            // Highlight valid move destinations
            for dest in &valid_moves {
                let dest_world = board_to_world(*dest);
                let color = if matches!(board.get(*dest), Some(TileContent::Enemy(_))) {
                    Color::srgba(1.0, 0.2, 0.1, 0.6) // red for capturable enemy
                } else {
                    Color::srgba(0.3, 0.7, 0.3, 0.4) // green for empty
                };
                commands.spawn((
                    Sprite {
                        color,
                        custom_size: Some(Vec2::new(TILE_SIZE, TILE_SIZE)),
                        ..default()
                    },
                    Transform::from_translation(dest_world + Vec3::Z * 1.0),
                    TileHighlight,
                ));
            }

            // Ghost piece at hover if it's a valid move
            if let Some(hp) = hover_pos {
                if valid_moves.contains(&hp) {
                    if let Some(textures) = &textures {
                        let idx = piece_type_index(piece_type);
                        let texture = textures.friendly[idx].clone();
                        let size = piece_size();
                        let hw = board_to_world(hp);
                        commands.spawn((
                            Sprite {
                                image: texture,
                                custom_size: Some(size),
                                color: Color::srgba(1.0, 1.0, 1.0, 0.4),
                                ..default()
                            },
                            Transform::from_translation(hw + Vec3::new(0.0, PIECE_Y_OFFSET, 3.0)),
                            TileHighlight,
                        ));
                    }
                }
            }
        }
        return;
    }

    // MODE 2: Hand card selected for placement
    let Some(piece_type) = hand.selected_piece() else { return };
    let Some(hover_pos) = hover_pos else { return };

    if !board.is_empty(hover_pos) {
        let world = board_to_world(hover_pos);
        commands.spawn((
            Sprite {
                color: COLOR_INVALID,
                custom_size: Some(Vec2::new(TILE_SIZE, TILE_SIZE)),
                ..default()
            },
            Transform::from_translation(world + Vec3::Z * 1.0),
            TileHighlight,
        ));
        return;
    }

    // Placement highlight
    let world = board_to_world(hover_pos);
    commands.spawn((
        Sprite {
            color: COLOR_HIGHLIGHT,
            custom_size: Some(Vec2::new(TILE_SIZE, TILE_SIZE)),
            ..default()
        },
        Transform::from_translation(world + Vec3::Z * 1.0),
        TileHighlight,
    ));

    // Ghost piece
    if let Some(textures) = &textures {
        let idx = piece_type_index(piece_type);
        let texture = textures.friendly[idx].clone();
        let size = piece_size();
        commands.spawn((
            Sprite {
                image: texture,
                custom_size: Some(size),
                color: Color::srgba(1.0, 1.0, 1.0, 0.4),
                ..default()
            },
            Transform::from_translation(world + Vec3::new(0.0, PIECE_Y_OFFSET, 3.0)),
            TileHighlight,
        ));
    }

    // Capture targets
    let captures = board.calculate_captures(hover_pos, piece_type);
    for (cap_pos, _) in captures {
        let cap_world = board_to_world(cap_pos);
        commands.spawn((
            Sprite {
                color: Color::srgba(1.0, 0.2, 0.1, 0.6),
                custom_size: Some(Vec2::new(TILE_SIZE, TILE_SIZE)),
                ..default()
            },
            Transform::from_translation(cap_world + Vec3::Z * 1.0),
            TileHighlight,
        ));
    }
}

pub fn handle_board_click(
    mouse: Res<ButtonInput<MouseButton>>,
    window_query: Query<&Window>,
    camera_query: Query<(&Camera, &GlobalTransform)>,
    board: Res<BoardState>,
    mut hand: ResMut<Hand>,
    mut pending: ResMut<PendingAction>,
    mut selected_piece: ResMut<SelectedBoardPiece>,
    turn_phase: Res<TurnPhase>,
) {
    if !mouse.just_pressed(MouseButton::Left) { return; }
    // Block input during animations
    if *turn_phase != TurnPhase::PlayerInput { return; }

    let Ok(window) = window_query.single() else { return };
    let Some(cursor_pos) = window.cursor_position() else { return };
    let Ok((camera, cam_transform)) = camera_query.single() else { return };
    let Ok(world_pos) = camera.viewport_to_world_2d(cam_transform, cursor_pos) else { return };
    let Some(board_pos) = world_to_board(world_pos) else { return };

    // If a board piece is selected, try to move it
    if let Some(sel_pos) = selected_piece.pos {
        if board_pos == sel_pos {
            // Clicked same piece: deselect
            selected_piece.pos = None;
            return;
        }

        if let Some(TileContent::Friendly(pt)) = board.get(sel_pos) {
            let valid = board.valid_moves_for_friendly(sel_pos, pt);
            if valid.contains(&board_pos) {
                // Valid move! Queue it
                pending.move_piece = Some((sel_pos, board_pos));
                selected_piece.pos = None;
                return;
            }
        }
        // Invalid destination: deselect
        selected_piece.pos = None;
        return;
    }

    // If clicking a friendly piece on board: select it for moving
    if let Some(TileContent::Friendly(_)) = board.get(board_pos) {
        // Deselect hand card first
        hand.selected = None;
        selected_piece.pos = Some(board_pos);
        return;
    }

    // If hand card is selected: place it
    if hand.selected_piece().is_some() && board.is_empty(board_pos) {
        pending.place_at = Some(board_pos);
    }
}
