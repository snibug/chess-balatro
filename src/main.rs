mod game;
mod board;
mod ui;
mod pixel_art;
#[cfg(test)]
mod game_tests;

use bevy::prelude::*;
use game::*;
use board::*;
use ui::*;
use pixel_art::{PieceTextures, piece_type_index};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Chess Balatro".into(),
                    resolution: bevy::window::WindowResolution::new(1280, 720),
                    ..default()
                }),
                ..default()
            })
            .set(bevy::image::ImagePlugin::default_nearest()) // pixel art: no blur on upscale
        )
        .insert_resource(ClearColor(board::COLOR_BG))
        .init_state::<GameState>()
        .init_resource::<BoardState>()
        .init_resource::<Deck>()
        .init_resource::<Hand>()
        .init_resource::<GameProgress>()
        .init_resource::<ActiveModifiers>()
        .init_resource::<ModifierChoices>()
        .init_resource::<PendingAction>()
        .init_resource::<GameStats>()
        .init_resource::<ScoreAnimation>()
        .init_resource::<EnemyTurnIndex>()
        .init_resource::<AnimationQueue>()
        .init_resource::<SelectedBoardPiece>()
        .init_resource::<TurnPhase>()
        .init_resource::<ScreenShake>()
        // Startup
        .add_systems(Startup, (setup_camera, pixel_art::setup_piece_textures))
        // Menu
        .add_systems(OnEnter(GameState::Menu), spawn_menu)
        .add_systems(Update, handle_menu_click.run_if(in_state(GameState::Menu)))
        .add_systems(OnExit(GameState::Menu), cleanup_menu)
        // Playing - enter
        .add_systems(OnEnter(GameState::Playing), start_playing)
        // Playing - update (split into two groups to avoid tuple size issues)
        // Playing - rendering (read-only resources mostly)
        .add_systems(Update, (
            update_piece_sprites,
            update_highlights,
            update_hud,
            update_hand_ui,
            update_turn_indicator,
        ).run_if(in_state(GameState::Playing)))
        // Playing - input + game logic (writes to resources)
        .add_systems(Update, (
            handle_hand_click,
            handle_hand_keyboard,
            handle_board_click,
            process_place_piece,
        ).run_if(in_state(GameState::Playing)))
        // Playing - animations (read/write transforms)
        .add_systems(Update, (
            animate_pop,
            animate_strike,
            animate_hit_effect,
            animate_slide,
            animate_capture_particles,
            animate_chain_text,
            apply_screen_shake,
            tick_score_animation,
            update_score_popups,
        ).run_if(in_state(GameState::Playing)))
        // Playing - chain captures + phase transitions
        .add_systems(Update, (
            process_chain_queue,
            check_player_anim_done,
            tick_enemy_wait,
            process_enemy_phase,
            check_wave_clear,
        ).run_if(in_state(GameState::Playing)))
        // Modifier select
        .add_systems(OnEnter(GameState::ModifierSelect), spawn_modifier_screen)
        .add_systems(Update, handle_modifier_click.run_if(in_state(GameState::ModifierSelect)))
        .add_systems(OnExit(GameState::ModifierSelect), cleanup_modifier_screen)
        // Game over
        .add_systems(OnEnter(GameState::GameOver), spawn_game_over)
        .add_systems(Update, handle_game_over_click.run_if(in_state(GameState::GameOver)))
        .add_systems(OnExit(GameState::GameOver), (cleanup_game_over, cleanup_playing))
        .run();
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn start_playing(
    mut board: ResMut<BoardState>,
    mut deck: ResMut<Deck>,
    mut hand: ResMut<Hand>,
    mut progress: ResMut<GameProgress>,
    mut modifiers: ResMut<ActiveModifiers>,
    mut turn_phase: ResMut<TurnPhase>,
    mut enemy_turn: ResMut<EnemyTurnIndex>,
    mut selected: ResMut<SelectedBoardPiece>,
    mut pending: ResMut<PendingAction>,
    mut stats: ResMut<GameStats>,
    board_exists: Query<Entity, With<BoardRoot>>,
    mut commands: Commands,
) {
    let is_new_game = board_exists.is_empty();
    let is_new_wave = !is_new_game && board.enemy_count() == 0;

    if is_new_game {
        *board = BoardState::default();
        *deck = Deck::default();
        *hand = Hand::new();
        *progress = GameProgress::default();
        *modifiers = ActiveModifiers::default();
        *turn_phase = TurnPhase::default();
        *enemy_turn = EnemyTurnIndex::default();
        *selected = SelectedBoardPiece::default();
        *pending = PendingAction::default();
        // Reset stats but keep best_score
        let best = stats.best_score;
        *stats = GameStats::default();
        stats.best_score = best;

        // Reset score animation
        commands.insert_resource(ScoreAnimation::default());

        let config = wave_config(progress.wave);
        progress.max_turns = config.max_turns;

        spawn_enemies(&mut board, config.enemy_count, progress.wave);
        hand.fill_from_deck(&mut deck);

        spawn_board(commands.reborrow());
        spawn_hud(commands.reborrow());
        spawn_hand_ui(commands.reborrow());
    } else if is_new_wave {
        progress.wave += 1;

        if progress.wave > 5 {
            commands.queue(|world: &mut World| {
                world.resource_mut::<NextState<GameState>>().set(GameState::GameOver);
            });
            return;
        }

        progress.turn = 0;
        progress.wave_score = 0;

        let config = wave_config(progress.wave);
        progress.max_turns = config.max_turns;

        board.clear();
        spawn_enemies(&mut board, config.enemy_count, progress.wave);

        if deck.cards.is_empty() {
            deck.reshuffle(&mut progress.discard_pile);
        }
        hand.fill_from_deck(&mut deck);
    }
}

fn process_place_piece(
    mut pending: ResMut<PendingAction>,
    mut board: ResMut<BoardState>,
    mut hand: ResMut<Hand>,
    mut deck: ResMut<Deck>,
    mut progress: ResMut<GameProgress>,
    modifiers: Res<ActiveModifiers>,
    mut _enemy_turn: ResMut<EnemyTurnIndex>,
    mut anim_queue: ResMut<AnimationQueue>,
    mut turn_phase: ResMut<TurnPhase>,
    mut stats: ResMut<GameStats>,
    mut score_anim: ResMut<ScoreAnimation>,
    mut screen_shake: ResMut<ScreenShake>,
    mut commands: Commands,
) {
    // Only process during player input phase
    if *turn_phase != TurnPhase::PlayerInput { return; }
    // === MOVE EXISTING PIECE (with chain capture) ===
    if let Some((from, to)) = pending.move_piece.take() {
        let Some(TileContent::Friendly(piece_type)) = board.get(from) else { return };

        board.set(from, None);
        let first_captured = matches!(board.get(to), Some(TileContent::Enemy(_)));
        if let Some(TileContent::Enemy(cap_type)) = board.get(to) {
            deck.add(cap_type);
        }
        board.set(to, Some(TileContent::Friendly(piece_type)));

        anim_queue.player_moved = Some((from, to, piece_type));
        *turn_phase = TurnPhase::PlayerAnimating;

        if first_captured {
            // Score first capture
            stats.total_captures += 1;
            stats.combo += 1;
            stats.xp += 1;
            if stats.combo > stats.max_combo { stats.max_combo = stats.combo; }
            let modifier_mult = modifiers.total_multiplier_for_capture(piece_type, 1);
            let combo_mult = 1.0 + (stats.combo as f64 - 1.0) * 0.5;
            let turn_score = (10.0 * progress.multiplier * modifier_mult * combo_mult) as u64;
            progress.score += turn_score;
            progress.wave_score += turn_score;
            score_anim.target = progress.score;
            score_anim.speed = (turn_score as f64).max(100.0) * 3.0;
            score_anim.animating = true;
            let world_pos = board_to_world(to);
            spawn_score_popup(&mut commands, world_pos, turn_score, false);
            spawn_capture_burst(&mut commands, world_pos, 1);
            screen_shake.intensity = 2.0;
            screen_shake.timer = 0.15;

            // Queue remaining chain captures (will be animated one by one)
            let effective = if piece_type == PieceType::Pawn { modifiers.pawn_upgrade().unwrap_or(piece_type) } else { piece_type };
            let mut current = to;
            let mut chain_positions = Vec::new();
            loop {
                let next = board.calculate_captures(current, effective);
                if let Some(&(np, _nt)) = next.first() {
                    chain_positions.push((current, np));
                    // Pre-update board for next calculation but animation will play later
                    board.set(current, None);
                    if let Some(TileContent::Enemy(ct)) = board.get(np) { deck.add(ct); }
                    board.set(np, Some(TileContent::Friendly(piece_type)));
                    current = np;
                } else {
                    break;
                }
            }
            if !chain_positions.is_empty() {
                anim_queue.chain_captures = chain_positions;
                anim_queue.chain_piece_type = Some(piece_type);
                anim_queue.chain_index = 0;
            }
            board.check_pawn_promotion();
        } else {
            stats.combo = 0;
        }

        progress.turn += 1;

        if deck.cards.is_empty() {
            deck.reshuffle(&mut progress.discard_pile);
        }
        hand.fill_from_deck(&mut deck);
        return;
    }

    // === PLACE NEW PIECE FROM HAND ===
    let Some(pos) = pending.place_at.take() else { return };
    let Some(piece_type) = hand.take_selected() else { return };

    let effective_type = if piece_type == PieceType::Pawn {
        modifiers.pawn_upgrade().unwrap_or(piece_type)
    } else {
        piece_type
    };

    // Calculate captures BEFORE placing (need enemy positions)
    // Temporarily place to calculate, then adjust final position
    board.set(pos, Some(TileContent::Friendly(piece_type)));
    let captures = board.calculate_captures(pos, effective_type);
    let capture_count = captures.len();

    *turn_phase = TurnPhase::PlayerAnimating;

    if let Some(&(cap_pos, cap_piece_type)) = captures.first() {
        board.set(pos, None);
        board.set(cap_pos, Some(TileContent::Friendly(piece_type)));
        deck.add(cap_piece_type);
        anim_queue.player_moved = Some((pos, cap_pos, piece_type));

        // Score first capture
        stats.total_captures += 1;
        stats.combo += 1;
        stats.xp += 1;
        if stats.combo > stats.max_combo { stats.max_combo = stats.combo; }
        let modifier_mult = modifiers.total_multiplier_for_capture(piece_type, 1);
        let combo_mult = 1.0 + (stats.combo as f64 - 1.0) * 0.5;
        let turn_score = (10.0 * progress.multiplier * modifier_mult * combo_mult) as u64;
        progress.score += turn_score;
        progress.wave_score += turn_score;
        score_anim.target = progress.score;
        score_anim.speed = (turn_score as f64).max(100.0) * 3.0;
        score_anim.animating = true;
        let world_pos = board_to_world(cap_pos);
        spawn_score_popup(&mut commands, world_pos, turn_score, false);
        spawn_capture_burst(&mut commands, world_pos, 1);
        screen_shake.intensity = 2.0;
        screen_shake.timer = 0.15;

        // Queue remaining chain captures
        let effective = if piece_type == PieceType::Pawn { modifiers.pawn_upgrade().unwrap_or(piece_type) } else { piece_type };
        let mut current = cap_pos;
        let mut chain_positions = Vec::new();
        loop {
            let next = board.calculate_captures(current, effective);
            if let Some(&(np, _nt)) = next.first() {
                chain_positions.push((current, np));
                board.set(current, None);
                if let Some(TileContent::Enemy(ct)) = board.get(np) { deck.add(ct); }
                board.set(np, Some(TileContent::Friendly(piece_type)));
                current = np;
            } else {
                break;
            }
        }
        if !chain_positions.is_empty() {
            anim_queue.chain_captures = chain_positions;
            anim_queue.chain_piece_type = Some(piece_type);
            anim_queue.chain_index = 0;
        }
        board.check_pawn_promotion();
    } else {
        stats.combo = 0;
        anim_queue.player_placed = Some(pos);
    }
    progress.turn += 1;

    let bonus = modifiers.bonus_turns_for_capture(piece_type);
    if bonus > 0 {
        progress.max_turns += bonus;
    }

    if deck.cards.is_empty() {
        deck.reshuffle(&mut progress.discard_pile);
    }
    hand.fill_from_deck(&mut deck);
}

/// Triggered when TurnPhase transitions to EnemyAnimating.
/// Process chain capture queue: spawn next slide animation when previous finishes.
fn process_chain_queue(
    mut anim_queue: ResMut<AnimationQueue>,
    slide_query: Query<&SlideAnim>,
    mut stats: ResMut<GameStats>,
    mut progress: ResMut<GameProgress>,
    modifiers: Res<ActiveModifiers>,
    mut score_anim: ResMut<ScoreAnimation>,
    mut screen_shake: ResMut<ScreenShake>,
    textures: Option<Res<PieceTextures>>,
    mut commands: Commands,
) {
    if anim_queue.chain_captures.is_empty() { return; }

    // Wait for current slide AND score animation to finish
    if !slide_query.is_empty() { return; }
    if score_anim.animating { return; }

    let idx = anim_queue.chain_index;
    if idx >= anim_queue.chain_captures.len() {
        anim_queue.chain_captures.clear();
        anim_queue.chain_piece_type = None;
        anim_queue.chain_index = 0;
        return;
    }

    let (from, to) = anim_queue.chain_captures[idx];
    let piece_type = anim_queue.chain_piece_type.unwrap_or(PieceType::Pawn);
    anim_queue.chain_index += 1;
    let chain_num = (idx + 2) as u32;

    // Dramatic slowdown: each chain step takes longer
    // Chain 2 = 0.35s, Chain 3 = 0.45s, Chain 4 = 0.55s...
    let slide_duration = 0.25 + chain_num as f32 * 0.1;

    if let Some(ref textures) = textures {
        let tex_idx = piece_type_index(piece_type);
        let texture = textures.friendly[tex_idx].clone();
        let size = piece_size();
        spawn_slide_anim(&mut commands, texture, size, from, to, slide_duration);
    }

    // Score with slower tick (builds anticipation)
    stats.total_captures += 1;
    stats.combo += 1;
    stats.xp += 1;
    if stats.combo > stats.max_combo { stats.max_combo = stats.combo; }
    let modifier_mult = modifiers.total_multiplier_for_capture(piece_type, 1);
    let combo_mult = 1.0 + (stats.combo as f64 - 1.0) * 0.5;
    let chain_bonus = 1.0 + (chain_num as f64 - 1.0) * 0.5;
    let turn_score = (10.0 * progress.multiplier * modifier_mult * combo_mult * chain_bonus) as u64;
    progress.score += turn_score;
    progress.wave_score += turn_score;
    score_anim.target = progress.score;
    // Score ticks slower for dramatic effect on big chains
    score_anim.speed = (turn_score as f64).max(50.0) * 1.5;
    score_anim.animating = true;

    // VFX: bigger and longer with each chain
    let world_pos = board_to_world(to);
    spawn_score_popup(&mut commands, world_pos, turn_score, true);
    spawn_capture_burst(&mut commands, world_pos, chain_num);
    screen_shake.intensity = 3.0 + chain_num as f32 * 2.0;  // stronger shake
    screen_shake.timer = 0.2 + chain_num as f32 * 0.08;     // longer shake
    screen_shake.timer = 0.15 + chain_num as f32 * 0.05;
    spawn_chain_text(&mut commands, chain_num);
}

/// Runs one enemy move and spawns its slide animation.
fn process_enemy_phase(
    mut board: ResMut<BoardState>,
    mut enemy_turn: ResMut<EnemyTurnIndex>,
    mut anim_queue: ResMut<AnimationQueue>,
    mut turn_phase: ResMut<TurnPhase>,
    progress: Res<GameProgress>,
    slide_query: Query<&SlideAnim>,
    mut stats: ResMut<GameStats>,
    mut commands: Commands,
) {
    if *turn_phase != TurnPhase::EnemyAnimating { return; }
    if !slide_query.is_empty() { return; }

    if let Some((from, to, captured)) = execute_enemy_turn(&mut board, &mut enemy_turn, progress.wave) {
        let enemy_type = if let Some(TileContent::Enemy(et)) = board.get(to) { et } else { PieceType::Pawn };
        let is_capture = captured.is_some();
        anim_queue.enemy_moved = Some((from, to, enemy_type, is_capture));

        if captured.is_some() {
            stats.total_losses += 1;
            let world_pos = board_to_world(to);
            commands.spawn((
                Text2d::new("X"),
                TextFont { font_size: 32.0, ..default() },
                TextColor(Color::srgb(1.0, 0.1, 0.1)),
                Transform::from_translation(world_pos + Vec3::new(0.0, 20.0, 10.0)),
                ScorePopup { timer: 0.8 },
            ));
        }
        // Stay in EnemyAnimating until slide finishes, then animate_slide transitions to PlayerInput
    } else {
        // No enemy to move, go straight to player input
        *turn_phase = TurnPhase::PlayerInput;
    }
}

fn check_wave_clear(
    board: Res<BoardState>,
    progress: Res<GameProgress>,
    turn_phase: Res<TurnPhase>,
    slide_query: Query<&SlideAnim>,
    pop_query: Query<&PopAnim>,
    strike_query: Query<&StrikeAnim>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    // Wait for all animations to finish before transitioning
    if !slide_query.is_empty() || !pop_query.is_empty() || !strike_query.is_empty() {
        return;
    }
    // Only check during player input (after all turns resolved)
    if *turn_phase != TurnPhase::PlayerInput {
        return;
    }

    if board.enemy_count() == 0 {
        if progress.wave >= 5 {
            next_state.set(GameState::GameOver);
        } else {
            next_state.set(GameState::ModifierSelect);
        }
        return;
    }

    if progress.turn >= progress.max_turns {
        next_state.set(GameState::GameOver);
    }
}

fn cleanup_playing(
    mut commands: Commands,
    entities: Query<Entity, Or<(
        With<BoardTile>,
        With<PieceSprite>,
        With<TileHighlight>,
        With<BoardRoot>,
        With<HudRoot>,
        With<HandRoot>,
        With<ScorePopup>,
    )>>,
) {
    for entity in entities.iter() {
        commands.entity(entity).despawn();
    }
}
