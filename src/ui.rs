use crate::components::*;
// use crate::constants::*;
use crate::resources::*;
use bevy::prelude::*;

pub fn setup_health_bar(mut commands: Commands, camera_query: Query<&Camera>) {
    let screen_width = camera_query
        .single()
        .ok()
        .and_then(|cam| cam.logical_viewport_size())
        .map(|size| size.x)
        .unwrap_or(800.0);

    commands
        .spawn((
            CounterUIElement,
            Node {
                width: Val::Px(screen_width * 0.1),
                height: Val::Px(20.0),
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                top: Val::Percent(50.0), // Center of screen
                margin: UiRect {
                    left: Val::Px(-50.0), // Center horizontally
                    top: Val::Px(40.0),   // Just above center (where counter is)
                    ..default()
                },
                border: UiRect::all(Val::Px(3.0)),
                padding: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.5, 0.5, 0.5)),
            BorderColor(Color::BLACK),
        ))
        .with_children(|parent| {
            parent.spawn((
                HealthBarFill,
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.0, 0.8, 0.0)),
            ));
        });
}

pub fn update_health_bar(
    counter_query: Query<&Health, With<Counter>>,
    mut bar_query: Query<(&mut Node, &mut BackgroundColor), With<HealthBarFill>>,
) {
    let Ok(health) = counter_query.single() else {
        return;
    };
    let Ok((mut node, mut color)) = bar_query.single_mut() else {
        return;
    };

    let percent = (health.current / health.max).clamp(0.0, 1.0) * 100.0;
    node.width = Val::Percent(percent);

    // Optional: Change color based on health
    *color = if percent > 60.0 {
        BackgroundColor(Color::srgb(0.0, 0.8, 0.0)) // Green
    } else if percent > 30.0 {
        BackgroundColor(Color::srgb(0.9, 0.7, 0.0)) // Yellow
    } else {
        BackgroundColor(Color::srgb(0.9, 0.0, 0.0)) // Red
    };
}

pub fn show_game_over(
    mut commands: Commands,
    game_state: Res<GameState>,
    game_over_query: Query<Entity, With<GameOverText>>,
) {
    if game_state.is_paused && game_over_query.is_empty() {
        commands.spawn((
            GameOverText,
            Text::new("GAME OVER"),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                top: Val::Percent(50.0),
                margin: UiRect {
                    left: Val::Px(-200.0),
                    top: Val::Px(-50.0),
                    ..default()
                },
                ..default()
            },
            TextFont {
                font_size: 200.0,
                ..default()
            },
            TextColor(Color::srgb(1.0, 0.0, 0.0)),
        ));
    }
}
