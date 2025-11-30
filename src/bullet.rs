use crate::components::*;
use crate::constants::*;
use bevy::prelude::*;
use bevy_rapier2d::prelude::*;
use rand::Rng;

pub fn update_bullets(
    mut commands: Commands,
    mut bullet_query: Query<(Entity, &mut Bullet, &Velocity), With<Bullet>>,
    time: Res<Time>,
) {
    for (entity, mut bullet, velocity) in &mut bullet_query {
        let movement = velocity.linvel * time.delta_secs();
        bullet.distance_traveled += movement.length();

        if bullet.distance_traveled >= bullet.max_distance {
            commands.entity(entity).despawn();
        }
    }
}

pub fn check_bullet_hit(
    mut commands: Commands,
    mut enemy_query: Query<
        (
            Entity,
            &Transform,
            &mut Health,
            &Children, // Add this to access health bar children
        ),
        With<Enemy>,
    >,
    mut health_bar_query: Query<
        (&mut Transform, &mut MeshMaterial2d<ColorMaterial>),
        (With<EnemyHealthBar>, Without<Enemy>, Without<Bullet>),
    >,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
    bullet_query: Query<(Entity, &Transform), With<Bullet>>,
) {
    for (bullet_entity, bullet_transform) in &bullet_query {
        for (enemy_entity, enemy_transform, mut health, children) in &mut enemy_query {
            let distance = bullet_transform
                .translation
                .distance(enemy_transform.translation);

            let collision_distance = BULLET_SIZE + ENEMY_SIZE;

            if distance < collision_distance {
                health.current -= BULLET_DAMAGE;

                commands.entity(bullet_entity).despawn();

                let health_percent = (health.current / health.max).clamp(0.0, 1.0);

                // Update the health bar fill (it's the 3rd child)
                if let Some(health_bar_entity) = children.get(2) {
                    if let Ok((mut transform, material_handle)) =
                        health_bar_query.get_mut(*health_bar_entity)
                    {
                        let bar_width = ENEMY_SIZE * 2.0;

                        // Scale the bar
                        transform.scale.x = health_percent;
                        // Offset so it shrinks from right to left
                        transform.translation.x = -(bar_width * (1.0 - health_percent)) / 2.0;

                        // Change color based on health
                        if let Some(material) = materials.get_mut(&material_handle.0) {
                            material.color = if health_percent > 0.6 {
                                Color::srgb(0.0, 0.8, 0.0) // Green
                            } else if health_percent > 0.3 {
                                Color::srgb(0.9, 0.7, 0.0) // Yellow
                            } else {
                                Color::srgb(0.9, 0.0, 0.0) // Red
                            };
                        }
                    }
                }

                if health.current <= 0.0 {
                    // Spawn particles
                    let enemy_pos = enemy_transform.translation;
                    for _ in 0..PARTICLE_COUNT {
                        let mut rng = rand::rng();
                        let angle = rng.random_range(0.0..std::f32::consts::TAU);
                        let speed = rng.random_range(50.0..150.0);
                        let velocity = Vec2::new(angle.cos(), angle.sin()) * speed;

                        commands.spawn((
                            Particle {
                                lifetime: Timer::from_seconds(0.5, TimerMode::Once),
                            },
                            Mesh2d(meshes.add(Circle::new(PARTICLE_SIZE))),
                            MeshMaterial2d(materials.add(Color::srgb(0.9, 0.0, 0.0))), // Skin color particles
                            Transform::from_xyz(enemy_pos.x, enemy_pos.y, 0.0),
                            RigidBody::Dynamic,
                            Velocity::linear(velocity),
                        ));
                    }
                    commands.entity(enemy_entity).despawn(); // Use recursive to also despawn health bars
                }

                break;
            }
        }
    }
}

pub fn update_particles(
    mut commands: Commands,
    mut particle_query: Query<(Entity, &mut Particle)>,
    time: Res<Time>,
) {
    for (entity, mut particle) in &mut particle_query {
        particle.lifetime.tick(time.delta());
        if particle.lifetime.finished() {
            commands.entity(entity).despawn();
        }
    }
}
