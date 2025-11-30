use bevy::prelude::*;
use bevy_rapier2d::prelude::*;

mod bullet;
mod components;
mod constants;
mod enemy;
mod player;
mod resources;
mod setup;
mod ui;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(RapierPhysicsPlugin::<NoUserData>::default())
        .init_resource::<resources::GameState>()
        .add_systems(
            Startup,
            (
                setup::create_player,
                setup::spawn_tiles,
                setup::create_scene,
                ui::setup_health_bar,
            ),
        )
        .add_systems(
            Update,
            (
                player::player_movement.run_if(game_not_paused),
                player::shoot.run_if(game_not_paused),
                player::rotate_player_to_mouse.run_if(game_not_paused),
                bullet::update_bullets.run_if(game_not_paused),
                bullet::check_bullet_hit.run_if(game_not_paused),
                bullet::update_particles.run_if(game_not_paused),
                enemy::update_enemy.run_if(game_not_paused),
                enemy::spawn_enemy.run_if(game_not_paused),
                ui::update_health_bar.run_if(game_not_paused),
                ui::show_game_over,
            ),
        )
        .run();
}

// Add this run condition function
fn game_not_paused(game_state: Res<resources::GameState>) -> bool {
    !game_state.is_paused
}
