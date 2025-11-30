use bevy::prelude::*;

#[derive(Resource)]
pub struct EnemySpawnTimer(pub Timer);

#[derive(Resource, Default)]
pub struct GameState {
    pub is_paused: bool,
}
