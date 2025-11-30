use bevy::prelude::*;

// SHARED
#[derive(Component)]
pub struct Health {
    pub current: f32,
    pub max: f32,
}
#[derive(Component)]
pub struct Particle {
    pub lifetime: Timer,
}

// PLAYER
#[derive(Component)]
pub struct Player;

// ENEMY
#[derive(Component)]
pub struct Enemy;
#[derive(Component)]
pub struct EnemyHealthBar;

// BULLET
#[derive(Component)]
pub struct Bullet {
    pub distance_traveled: f32,
    pub max_distance: f32,
}
#[derive(Component)]
pub struct ShootCooldown {
    pub timer: Timer,
}

// COUNTER
#[derive(Component)]
pub struct Counter;
#[derive(Component)]
pub struct HealthBarFill;
#[derive(Component)]
pub struct CounterUIElement;

// UI
#[derive(Component)]
pub struct GameOverText;
