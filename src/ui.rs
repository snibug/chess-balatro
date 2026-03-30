use bevy::prelude::*;
use crate::game::*;
use crate::pixel_art::{PieceTextures, piece_type_index};

// --- Marker Components ---

#[derive(Component)]
pub struct HudRoot;

#[derive(Component)]
pub struct ScoreText;

#[derive(Component)]
pub struct MultiplierText;

#[derive(Component)]
pub struct WaveText;

#[derive(Component)]
pub struct TurnText;

#[derive(Component)]
pub struct DeckText;

#[derive(Component)]
pub struct HandCardButton {
    pub index: usize,
}

#[derive(Component)]
pub struct HandCardText {
    pub index: usize,
}

#[derive(Component)]
pub struct HandCardImage {
    pub index: usize,
}

#[derive(Component)]
pub struct HandRoot;

#[derive(Component)]
pub struct ModifierRoot;

#[derive(Component)]
pub struct ModifierButton {
    pub index: usize,
}

#[derive(Component)]
pub struct GameOverRoot;

#[derive(Component)]
pub struct ActiveModifierText;

#[derive(Component)]
pub struct ComboText;

#[derive(Component)]
pub struct XpBarFill;

#[derive(Component)]
pub struct XpText;

#[derive(Component)]
pub struct MenuRoot;

#[derive(Component)]
pub struct ScorePopup {
    pub timer: f32,
}

// --- Helper: format score with commas ---
fn format_score(n: u64) -> String {
    if n == 0 { return "0".into(); }
    let s = n.to_string();
    let mut result = String::new();
    for (i, c) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 { result.push(','); }
        result.push(c);
    }
    result.chars().rev().collect()
}

// --- Helper: button node ---

fn button_node(width: f32, height: f32, border: f32) -> Node {
    Node {
        width: Val::Px(width),
        height: Val::Px(height),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        border: UiRect::all(Val::Px(border)),
        border_radius: BorderRadius::all(Val::Px(8.0)),
        ..default()
    }
}

// --- Spawn HUD ---

pub fn spawn_hud(mut commands: Commands) {
    // === TOP ROW: Stage (left) | SCORE (center, huge) | Multi (right) ===
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Auto,
            padding: UiRect::new(Val::Px(16.0), Val::Px(16.0), Val::Px(8.0), Val::Px(4.0)),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::FlexEnd,
            position_type: PositionType::Absolute,
            top: Val::Px(0.0),
            left: Val::Px(0.0),
            ..default()
        },
        HudRoot,
    )).with_children(|parent| {
        // Left: Stage
        parent.spawn((
            Text::new("STAGE 1"),
            TextFont { font_size: 18.0, ..default() },
            TextColor(Color::srgb(0.5, 0.5, 0.6)),
            WaveText,
        ));
        // Center: Score (HUGE)
        parent.spawn((
            Text::new("0"),
            TextFont { font_size: 72.0, ..default() },
            TextColor(Color::WHITE),
            ScoreText,
        ));
        // Right: Multiplier (golden)
        parent.spawn((
            Text::new("x1.0"),
            TextFont { font_size: 28.0, ..default() },
            TextColor(Color::srgb(1.0, 0.84, 0.0)),
            MultiplierText,
        ));
    });

    // === SECOND ROW: XP bar (left) | Turns + Deck (right) ===
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Auto,
            padding: UiRect::horizontal(Val::Px(16.0)),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            position_type: PositionType::Absolute,
            top: Val::Px(52.0),
            left: Val::Px(0.0),
            ..default()
        },
        HudRoot,
    )).with_children(|parent| {
        // Left: Turns
        parent.spawn((
            Text::new("TURNS: 8/8"),
            TextFont { font_size: 16.0, ..default() },
            TextColor(Color::srgb(0.6, 0.6, 0.6)),
            TurnText,
        ));
        // Right: Deck count
        parent.spawn((
            Text::new("DECK: 15"),
            TextFont { font_size: 16.0, ..default() },
            TextColor(Color::srgb(0.4, 0.4, 0.5)),
            DeckText,
        ));
    });

    // Combo counter (right side, very large)
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(16.0),
            top: Val::Px(80.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::End,
            ..default()
        },
        HudRoot,
    )).with_children(|parent| {
        parent.spawn((
            Text::new(""),
            TextFont { font_size: 56.0, ..default() },
            TextColor(Color::srgb(1.0, 0.6, 0.0)),
            ComboText,
        ));
    });

    // XP bar (top, below HUD)
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(72.0),
            left: Val::Px(16.0),
            width: Val::Px(250.0),
            height: Val::Px(12.0),
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(4.0)),
            ..default()
        },
        BackgroundColor(Color::srgb(0.15, 0.15, 0.2)),
        BorderColor::from(Color::srgb(0.3, 0.3, 0.4)),
        HudRoot,
    )).with_children(|parent| {
        // Fill bar
        parent.spawn((
            Node {
                width: Val::Percent(0.0),
                height: Val::Percent(100.0),
                border_radius: BorderRadius::all(Val::Px(3.0)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.2, 0.7, 1.0)),
            XpBarFill,
        ));
    });

    // XP text
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(70.0),
            left: Val::Px(275.0),
            ..default()
        },
        HudRoot,
    )).with_children(|parent| {
        parent.spawn((
            Text::new("XP: 0"),
            TextFont { font_size: 14.0, ..default() },
            TextColor(Color::srgb(0.5, 0.7, 1.0)),
            XpText,
        ));
    });

    // Active modifiers bar
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Auto,
            padding: UiRect::all(Val::Px(8.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            position_type: PositionType::Absolute,
            bottom: Val::Px(120.0),
            left: Val::Px(0.0),
            ..default()
        },
        HudRoot,
    )).with_children(|parent| {
        parent.spawn((
            Text::new(""),
            TextFont { font_size: 16.0, ..default() },
            TextColor(Color::srgb(0.6, 0.8, 0.6)),
            ActiveModifierText,
        ));
    });
}

pub fn update_hud(
    progress: Res<GameProgress>,
    deck: Res<Deck>,
    modifiers: Res<ActiveModifiers>,
    stats: Res<GameStats>,
    score_anim: Res<ScoreAnimation>,
    mut score_q: Query<(&mut Text, &mut TextColor), (With<ScoreText>, Without<MultiplierText>, Without<WaveText>, Without<TurnText>, Without<DeckText>, Without<ActiveModifierText>, Without<ComboText>, Without<XpText>)>,
    mut multi_q: Query<&mut Text, (With<MultiplierText>, Without<ScoreText>, Without<WaveText>, Without<TurnText>, Without<DeckText>, Without<ActiveModifierText>, Without<ComboText>, Without<XpText>)>,
    mut wave_q: Query<&mut Text, (With<WaveText>, Without<ScoreText>, Without<MultiplierText>, Without<TurnText>, Without<DeckText>, Without<ActiveModifierText>, Without<ComboText>, Without<XpText>)>,
    mut turn_q: Query<(&mut Text, &mut TextColor), (With<TurnText>, Without<ScoreText>, Without<MultiplierText>, Without<WaveText>, Without<DeckText>, Without<ActiveModifierText>, Without<ComboText>, Without<XpText>)>,
    mut deck_q: Query<&mut Text, (With<DeckText>, Without<ScoreText>, Without<MultiplierText>, Without<WaveText>, Without<TurnText>, Without<ActiveModifierText>, Without<ComboText>, Without<XpText>)>,
    mut mod_q: Query<&mut Text, (With<ActiveModifierText>, Without<ScoreText>, Without<MultiplierText>, Without<WaveText>, Without<TurnText>, Without<DeckText>, Without<ComboText>, Without<XpText>)>,
    mut combo_q: Query<(&mut Text, &mut TextColor), (With<ComboText>, Without<ScoreText>, Without<MultiplierText>, Without<WaveText>, Without<TurnText>, Without<DeckText>, Without<ActiveModifierText>, Without<XpText>)>,
    mut xp_bar_q: Query<&mut Node, With<XpBarFill>>,
    mut xp_text_q: Query<&mut Text, (With<XpText>, Without<ScoreText>, Without<MultiplierText>, Without<WaveText>, Without<TurnText>, Without<DeckText>, Without<ActiveModifierText>, Without<ComboText>)>,
) {
    // Score display uses ScoreAnimation for smooth ticking
    if let Ok((mut text, mut color)) = score_q.single_mut() {
        let displayed = score_anim.displayed as u64;
        // Score: number only, huge. Comma separated.
        **text = format_score(displayed);
        *color = if displayed >= 5000 {
            TextColor(Color::srgb(0.8, 0.2, 0.8)) // purple
        } else if displayed >= 1000 {
            TextColor(Color::srgb(1.0, 0.2, 0.1)) // red
        } else if displayed >= 300 {
            TextColor(Color::srgb(1.0, 0.84, 0.0)) // gold
        } else {
            TextColor(Color::WHITE)
        };
    }

    if let Ok(mut text) = multi_q.single_mut() {
        **text = format!("x{:.1}", progress.multiplier);
    }

    if let Ok(mut text) = wave_q.single_mut() {
        **text = format!("STAGE {}", progress.wave);
    }

    if let Ok((mut text, mut color)) = turn_q.single_mut() {
        **text = format!("TURNS: {}/{}", progress.max_turns.saturating_sub(progress.turn), progress.max_turns);
        *color = if progress.max_turns.saturating_sub(progress.turn) <= 2 {
            TextColor(Color::srgb(1.0, 0.2, 0.2))
        } else {
            TextColor(Color::srgb(0.7, 0.7, 0.7))
        };
    }

    if let Ok(mut text) = deck_q.single_mut() {
        **text = format!("DECK: {}", deck.cards.len());
    }

    if let Ok(mut text) = mod_q.single_mut() {
        if modifiers.modifiers.is_empty() {
            **text = String::new();
        } else {
            let names: Vec<String> = modifiers.modifiers.iter()
                .map(|m| format!("[{}]", m.name))
                .collect();
            **text = format!("MODIFIERS: {}", names.join(" "));
        }
    }

    // Combo counter
    if let Ok((mut text, mut color)) = combo_q.single_mut() {
        if stats.combo >= 2 {
            **text = format!("COMBO x{}", stats.combo);
            let intensity = (stats.combo as f32 / 10.0).min(1.0);
            *color = TextColor(Color::srgb(1.0, 0.8 - intensity * 0.6, 0.0));
        } else {
            **text = String::new();
        }
    }

    // XP bar
    let next_tier_xp = match stats.xp {
        x if x < 4 => 4,
        x if x < 10 => 10,
        x if x < 18 => 18,
        x if x < 26 => 26,
        x if x < 36 => 36,
        x if x < 46 => 46,
        x if x < 58 => 58,
        x if x < 70 => 70,
        x if x < 84 => 84,
        x if x < 98 => 98,
        _ => 999,
    };
    let prev_tier_xp = match stats.xp {
        x if x < 4 => 0,
        x if x < 10 => 4,
        x if x < 18 => 10,
        x if x < 26 => 18,
        x if x < 36 => 26,
        x if x < 46 => 36,
        x if x < 58 => 46,
        x if x < 70 => 58,
        x if x < 84 => 70,
        x if x < 98 => 84,
        _ => 98,
    };
    let range = (next_tier_xp - prev_tier_xp).max(1) as f32;
    let fill = ((stats.xp as f32 - prev_tier_xp as f32) / range * 100.0).clamp(0.0, 100.0);

    if let Ok(mut node) = xp_bar_q.single_mut() {
        node.width = Val::Percent(fill);
    }
    if let Ok(mut text) = xp_text_q.single_mut() {
        **text = format!("XP: {} / {} (T{})", stats.xp, next_tier_xp,
            match stats.xp { x if x >= 98 => 10, x if x >= 84 => 9, x if x >= 70 => 8,
                x if x >= 58 => 7, x if x >= 46 => 6, x if x >= 36 => 5,
                x if x >= 26 => 4, x if x >= 18 => 3, x if x >= 10 => 2,
                x if x >= 4 => 1, _ => 0 });
    }
}

// --- Hand Cards ---

pub fn spawn_hand_ui(mut commands: Commands) {
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            column_gap: Val::Px(16.0),
            position_type: PositionType::Absolute,
            bottom: Val::Px(10.0),
            left: Val::Px(0.0),
            ..default()
        },
        HandRoot,
    )).with_children(|parent| {
        for i in 0..3 {
            parent.spawn((
                Button,
                button_node(100.0, 90.0, 3.0),
                BorderColor::from(Color::srgb(0.3, 0.3, 0.4)),
                BackgroundColor(Color::srgb(0.15, 0.15, 0.25)),
                HandCardButton { index: i },
            )).with_children(|btn| {
                // Image sprite for the piece
                btn.spawn((
                    ImageNode {
                        image: Handle::default(),
                        ..default()
                    },
                    Node {
                        width: Val::Px(40.0),
                        height: Val::Px(72.0),
                        ..default()
                    },
                    HandCardImage { index: i },
                ));
            });
        }
    });
}

pub fn update_hand_ui(
    hand: Res<Hand>,
    textures: Option<Res<PieceTextures>>,
    mut card_buttons: Query<(&HandCardButton, &mut BackgroundColor, &mut BorderColor)>,
    mut card_images: Query<(&HandCardImage, &mut ImageNode, &mut Node)>,
) {
    for (btn, mut bg, mut border) in card_buttons.iter_mut() {
        if let Some(Some(_piece)) = hand.cards.get(btn.index) {
            let is_selected = hand.selected == Some(btn.index);
            *bg = if is_selected {
                BackgroundColor(Color::srgb(0.2, 0.3, 0.5))
            } else {
                BackgroundColor(Color::srgb(0.15, 0.15, 0.25))
            };
            *border = if is_selected {
                BorderColor::from(Color::srgb(0.3, 0.6, 1.0))
            } else {
                BorderColor::from(Color::srgb(0.3, 0.3, 0.4))
            };
        } else {
            *bg = BackgroundColor(Color::srgb(0.1, 0.1, 0.15));
            *border = BorderColor::from(Color::srgb(0.2, 0.2, 0.25));
        }
    }

    let Some(textures) = textures else { return };

    for (img_comp, mut image_node, mut node) in card_images.iter_mut() {
        if let Some(Some(piece)) = hand.cards.get(img_comp.index) {
            let idx = piece_type_index(*piece);
            image_node.image = textures.friendly[idx].clone();
            node.width = Val::Px(40.0);
            node.height = Val::Px(72.0);
        } else {
            image_node.image = Handle::default();
            node.width = Val::Px(0.0);
            node.height = Val::Px(0.0);
        }
    }
}

pub fn handle_hand_click(
    interactions: Query<(&Interaction, &HandCardButton), Changed<Interaction>>,
    mut hand: ResMut<Hand>,
) {
    for (interaction, btn) in interactions.iter() {
        if *interaction == Interaction::Pressed {
            if hand.cards[btn.index].is_some() {
                if hand.selected == Some(btn.index) {
                    hand.selected = None;
                } else {
                    hand.selected = Some(btn.index);
                }
            }
        }
    }
}

pub fn handle_hand_keyboard(
    keys: Res<ButtonInput<KeyCode>>,
    mut hand: ResMut<Hand>,
) {
    let check = |_key1: KeyCode, _key2: KeyCode, idx: usize, hand: &mut Hand| {
        if hand.cards.get(idx).is_some_and(|c| c.is_some()) {
            hand.selected = if hand.selected == Some(idx) { None } else { Some(idx) };
        }
    };
    if keys.just_pressed(KeyCode::Digit1) || keys.just_pressed(KeyCode::Numpad1) {
        check(KeyCode::Digit1, KeyCode::Numpad1, 0, &mut hand);
    }
    if keys.just_pressed(KeyCode::Digit2) || keys.just_pressed(KeyCode::Numpad2) {
        check(KeyCode::Digit2, KeyCode::Numpad2, 1, &mut hand);
    }
    if keys.just_pressed(KeyCode::Digit3) || keys.just_pressed(KeyCode::Numpad3) {
        check(KeyCode::Digit3, KeyCode::Numpad3, 2, &mut hand);
    }
}

// --- Modifier Selection Screen ---

pub fn spawn_modifier_screen(
    mut commands: Commands,
    mut choices: ResMut<ModifierChoices>,
) {
    choices.choices = generate_modifier_choices();

    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(24.0),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.85)),
        ModifierRoot,
    )).with_children(|parent| {
        parent.spawn((
            Text::new("WAVE COMPLETE! Choose a modifier:"),
            TextFont { font_size: 28.0, ..default() },
            TextColor(Color::srgb(1.0, 0.84, 0.0)),
        ));

        parent.spawn(Node {
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            column_gap: Val::Px(24.0),
            ..default()
        }).with_children(|row| {
            for (i, modifier) in choices.choices.iter().enumerate() {
                row.spawn((
                    Button,
                    Node {
                        width: Val::Px(180.0),
                        height: Val::Px(160.0),
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        padding: UiRect::all(Val::Px(12.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        border_radius: BorderRadius::all(Val::Px(10.0)),
                        row_gap: Val::Px(8.0),
                        ..default()
                    },
                    BorderColor::from(Color::srgb(0.4, 0.4, 0.5)),
                    BackgroundColor(Color::srgb(0.12, 0.12, 0.22)),
                    ModifierButton { index: i },
                )).with_children(|card| {
                    card.spawn((
                        Text::new(modifier.name.clone()),
                        TextFont { font_size: 20.0, ..default() },
                        TextColor(Color::WHITE),
                    ));
                    card.spawn((
                        Text::new(modifier.description.clone()),
                        TextFont { font_size: 16.0, ..default() },
                        TextColor(Color::srgb(0.7, 0.7, 0.7)),
                    ));
                });
            }
        });
    });
}

pub fn handle_modifier_click(
    interactions: Query<(&Interaction, &ModifierButton), Changed<Interaction>>,
    choices: Res<ModifierChoices>,
    mut modifiers: ResMut<ActiveModifiers>,
    mut progress: ResMut<GameProgress>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    for (interaction, btn) in interactions.iter() {
        if *interaction == Interaction::Pressed {
            if let Some(chosen) = choices.choices.get(btn.index) {
                match &chosen.kind {
                    ModifierKind::PieceMultiplier { multiplier, .. } => {
                        progress.multiplier *= multiplier;
                    }
                    ModifierKind::ComboMultiplier { multiplier, .. } => {
                        progress.multiplier *= multiplier;
                    }
                    _ => {}
                }
                modifiers.modifiers.push(chosen.clone());
                next_state.set(GameState::Playing);
            }
        }
    }
}

pub fn cleanup_modifier_screen(
    mut commands: Commands,
    query: Query<Entity, With<ModifierRoot>>,
) {
    for entity in query.iter() {
        commands.entity(entity).despawn();
    }
}

// --- Game Over Screen ---

pub fn spawn_game_over(
    mut commands: Commands,
    progress: Res<GameProgress>,
    stats: Res<GameStats>,
    mut best: ResMut<GameStats>,
) {
    let is_victory = progress.wave > 5;
    let message = if is_victory { "VICTORY!" } else { "GAME OVER" };
    let title_color = if is_victory { Color::srgb(1.0, 0.84, 0.0) } else { Color::srgb(1.0, 0.3, 0.3) };

    // Update best score
    let is_new_best = progress.score > best.best_score;
    if is_new_best { best.best_score = progress.score; }

    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(12.0),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.92)),
        GameOverRoot,
    )).with_children(|parent| {
        // Title
        parent.spawn((
            Text::new(message),
            TextFont { font_size: 52.0, ..default() },
            TextColor(title_color),
        ));

        // Score (big)
        parent.spawn((
            Text::new(format!("{}", progress.score)),
            TextFont { font_size: 64.0, ..default() },
            TextColor(Color::WHITE),
        ));

        // New best
        if is_new_best {
            parent.spawn((
                Text::new("NEW BEST!"),
                TextFont { font_size: 20.0, ..default() },
                TextColor(Color::srgb(1.0, 0.84, 0.0)),
            ));
        } else {
            parent.spawn((
                Text::new(format!("BEST: {}", best.best_score)),
                TextFont { font_size: 18.0, ..default() },
                TextColor(Color::srgb(0.5, 0.5, 0.5)),
            ));
        }

        // Divider
        parent.spawn(Node { width: Val::Px(300.0), height: Val::Px(1.0), ..default() })
            .insert(BackgroundColor(Color::srgb(0.3, 0.3, 0.4)));

        // Stats grid
        let stats_data = vec![
            ("STAGE", format!("{}", progress.wave), Color::WHITE),
            ("CAPTURES", format!("{}", stats.total_captures), Color::srgb(0.3, 0.8, 0.3)),
            ("LOSSES", format!("{}", stats.total_losses), Color::srgb(1.0, 0.4, 0.4)),
            ("MAX COMBO", format!("x{}", stats.max_combo), Color::srgb(1.0, 0.6, 0.0)),
            ("MULTIPLIER", format!("x{:.1}", progress.multiplier), Color::srgb(0.5, 0.7, 1.0)),
            ("XP", format!("{}", stats.xp), Color::srgb(0.2, 0.7, 1.0)),
        ];
        for (label, value, color) in stats_data {
            parent.spawn(Node {
                width: Val::Px(300.0),
                justify_content: JustifyContent::SpaceBetween,
                padding: UiRect::horizontal(Val::Px(20.0)),
                ..default()
            }).with_children(|row| {
                row.spawn((
                    Text::new(label.to_string()),
                    TextFont { font_size: 18.0, ..default() },
                    TextColor(Color::srgb(0.6, 0.6, 0.6)),
                ));
                row.spawn((
                    Text::new(value),
                    TextFont { font_size: 18.0, ..default() },
                    TextColor(color),
                ));
            });
        }

        // Retry button
        parent.spawn(Node { height: Val::Px(10.0), ..default() }); // spacer
        parent.spawn((
            Button,
            button_node(220.0, 55.0, 2.0),
            BorderColor::from(Color::srgb(0.3, 0.6, 1.0)),
            BackgroundColor(Color::srgb(0.15, 0.15, 0.3)),
        )).with_children(|btn| {
            btn.spawn((
                Text::new("RETRY"),
                TextFont { font_size: 26.0, ..default() },
                TextColor(Color::WHITE),
            ));
        });
    });
}

pub fn handle_game_over_click(
    interactions: Query<&Interaction, (Changed<Interaction>, With<Button>)>,
    game_over_root: Query<Entity, With<GameOverRoot>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if game_over_root.is_empty() { return; }
    for interaction in interactions.iter() {
        if *interaction == Interaction::Pressed {
            next_state.set(GameState::Menu);
        }
    }
}

pub fn cleanup_game_over(
    mut commands: Commands,
    query: Query<Entity, With<GameOverRoot>>,
) {
    for entity in query.iter() {
        commands.entity(entity).despawn();
    }
}

// --- Menu Screen ---

pub fn spawn_menu(mut commands: Commands) {
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(30.0),
            ..default()
        },
        BackgroundColor(Color::srgb(0.10, 0.10, 0.18)),
        MenuRoot,
    )).with_children(|parent| {
        parent.spawn((
            Text::new("CHESS BALATRO"),
            TextFont { font_size: 56.0, ..default() },
            TextColor(Color::WHITE),
        ));
        parent.spawn((
            Text::new("Roguelike Chess Stack Game"),
            TextFont { font_size: 20.0, ..default() },
            TextColor(Color::srgb(0.5, 0.5, 0.5)),
        ));
        parent.spawn((
            Button,
            button_node(200.0, 60.0, 2.0),
            BorderColor::from(Color::srgb(0.3, 0.6, 1.0)),
            BackgroundColor(Color::srgb(0.15, 0.15, 0.3)),
        )).with_children(|btn| {
            btn.spawn((
                Text::new("PLAY"),
                TextFont { font_size: 32.0, ..default() },
                TextColor(Color::WHITE),
            ));
        });
    });
}

pub fn handle_menu_click(
    interactions: Query<&Interaction, (Changed<Interaction>, With<Button>)>,
    menu_root: Query<Entity, With<MenuRoot>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if menu_root.is_empty() { return; }
    for interaction in interactions.iter() {
        if *interaction == Interaction::Pressed {
            next_state.set(GameState::Playing);
        }
    }
}

pub fn cleanup_menu(
    mut commands: Commands,
    query: Query<Entity, With<MenuRoot>>,
) {
    for entity in query.iter() {
        commands.entity(entity).despawn();
    }
}

// --- Score Popup ---

pub fn update_score_popups(
    mut commands: Commands,
    time: Res<Time>,
    mut popups: Query<(Entity, &mut ScorePopup, &mut Transform, &mut TextColor)>,
) {
    for (entity, mut popup, mut transform, mut color) in popups.iter_mut() {
        popup.timer -= time.delta_secs();
        transform.translation.y += 60.0 * time.delta_secs();
        let alpha = (popup.timer / 1.0).clamp(0.0, 1.0);
        color.0 = color.0.with_alpha(alpha);
        if popup.timer <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

pub fn spawn_score_popup(commands: &mut Commands, pos: Vec3, score: u64, is_big: bool) {
    let font_size = if is_big { 36.0 } else { 24.0 };
    let color = if is_big {
        Color::srgb(1.0, 0.84, 0.0)
    } else {
        Color::WHITE
    };
    commands.spawn((
        Text2d::new(format!("+{}", score)),
        TextFont { font_size, ..default() },
        TextColor(color),
        Transform::from_translation(pos + Vec3::new(0.0, 30.0, 10.0)),
        ScorePopup { timer: 1.0 },
    ));
}

/// Tick score animation: displayed value ticks up toward target
pub fn tick_score_animation(
    time: Res<Time>,
    mut score_anim: ResMut<ScoreAnimation>,
) {
    if !score_anim.animating { return; }

    let diff = score_anim.target as f64 - score_anim.displayed;
    if diff <= 0.5 {
        score_anim.displayed = score_anim.target as f64;
        score_anim.animating = false;
        return;
    }

    // Tick up: faster when gap is bigger, minimum speed
    let tick = (score_anim.speed * time.delta_secs() as f64).max(1.0);
    score_anim.displayed = (score_anim.displayed + tick).min(score_anim.target as f64);
}
