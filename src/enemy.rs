use crate::components::*;
use crate::constants::*;
use crate::resources::*;
use bevy::prelude::*;
use bevy_rapier2d::prelude::*;
use rand::Rng;

pub fn spawn_enemy(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut spawn_timer: ResMut<EnemySpawnTimer>,
    time: Res<Time>,
    camera_query: Query<(&Camera, &GlobalTransform)>,
) {
    spawn_timer.0.tick(time.delta());
    if !spawn_timer.0.finished() {
        return;
    }

    let Ok((camera, _)) = camera_query.single() else {
        return;
    };

    let viewport_size = camera
        .logical_viewport_size()
        .unwrap_or(Vec2::new(800.0, 600.0));

    let mut rng = rand::rng();
    let x = rng.random_range(-viewport_size.x / 2.0..viewport_size.x / 2.0);
    let y = viewport_size.y / 2.0 + 10.0;

    let bar_width = ENEMY_SIZE * 2.0;
    let bar_height = 4.0;
    let bar_offset_y = ENEMY_SIZE + 8.0;

    // Spawn enemy as parent
    commands
        .spawn((
            Enemy,
            Health {
                current: ENEMY_HEALTH,
                max: ENEMY_HEALTH,
            },
            Mesh2d(meshes.add(Circle::new(ENEMY_SIZE))),
            MeshMaterial2d(materials.add(Color::srgb(0.9, 0.7, 0.6))), // Skin color
            Transform::from_xyz(x, y, 0.0),
            RigidBody::Dynamic,
            Collider::ball(ENEMY_SIZE),
            LockedAxes::ROTATION_LOCKED,
            Velocity::zero(),
            CollisionGroups::new(Group::GROUP_2, Group::GROUP_1 | Group::GROUP_2),
            Damping {
                linear_damping: 2.0,
                angular_damping: 1.0,
            },
        ))
        .with_children(|parent| {
            // Health bar border (black)
            parent.spawn((
                EnemyHealthBar,
                Mesh2d(meshes.add(Rectangle::new(bar_width + 2.0, bar_height + 2.0))),
                MeshMaterial2d(materials.add(Color::BLACK)),
                Transform::from_xyz(0.0, bar_offset_y, 5.0),
            ));

            // Health bar background (gray)
            parent.spawn((
                EnemyHealthBar,
                Mesh2d(meshes.add(Rectangle::new(bar_width, bar_height))),
                MeshMaterial2d(materials.add(Color::srgb(0.3, 0.3, 0.3))),
                Transform::from_xyz(0.0, bar_offset_y, 6.0),
            ));

            // Health bar fill (green) - this will be updated
            parent.spawn((
                EnemyHealthBar,
                Mesh2d(meshes.add(Rectangle::new(bar_width, bar_height))),
                MeshMaterial2d(materials.add(Color::srgb(0.0, 0.8, 0.0))),
                Transform::from_xyz(0.0, bar_offset_y, 7.0),
            ));
        });
}

pub fn update_enemy(
    mut commands: Commands,
    mut enemy_query: Query<(&mut Velocity, &mut RigidBody, &Transform), With<Enemy>>,
    mut counter_query: Query<(Entity, &Transform, &mut Health), With<Counter>>,
    mut game_state: ResMut<GameState>,
    ui_query: Query<Entity, With<CounterUIElement>>,
    player_query: Query<&Transform, With<Player>>,
    time: Res<Time>,
) {
    let Ok(player_transform) = player_query.single() else {
        return;
    };

    let player_pos = player_transform.translation;

    // Check for collision with player first
    for (_, _, transform) in &enemy_query {
        let enemy_pos = transform.translation;
        let distance = enemy_pos.distance(player_pos);
        let collision_distance = ENEMY_SIZE + PLAYER_SIZE;

        if distance < collision_distance {
            game_state.is_paused = true;
            return; // Game over - stop processing
        }
    }

    for (mut velocity, mut rigid_body, transform) in &mut enemy_query {
        let enemy_pos = transform.translation;

        let mut touching = false;
        if let Some((counter_entity, counter_transform, mut counter_health)) =
            counter_query.single_mut().ok()
        {
            let enemy_half_size = ENEMY_SIZE;
            let counter_half_width = COUNTER_WIDTH / 2.0;
            let counter_half_height = COUNTER_HEIGHT / 2.0;

            touching = (enemy_pos.x - enemy_half_size)
                < (counter_transform.translation.x + counter_half_width)
                && (enemy_pos.x + enemy_half_size)
                    > (counter_transform.translation.x - counter_half_width)
                && (enemy_pos.y - enemy_half_size)
                    < (counter_transform.translation.y + counter_half_height)
                && (enemy_pos.y + enemy_half_size)
                    > (counter_transform.translation.y - counter_half_height);

            if touching {
                counter_health.current -= 1.0 * time.delta_secs();

                if counter_health.current <= 0.0 {
                    commands.entity(counter_entity).despawn();

                    for entity in ui_query.iter() {
                        commands.entity(entity).despawn();
                    }
                }
            }
        }

        if touching {
            velocity.linvel = Vec2::ZERO;
            *rigid_body = RigidBody::KinematicPositionBased;
        } else {
            let direction =
                Vec2::new(player_pos.x - enemy_pos.x, player_pos.y - enemy_pos.y).normalize();
            velocity.linvel = direction * ENEMY_SPEED;
            *rigid_body = RigidBody::Dynamic;
        }
    }
}
