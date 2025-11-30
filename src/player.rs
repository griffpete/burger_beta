use crate::components::*;
use crate::constants::*;
use bevy::prelude::*;
use bevy_rapier2d::prelude::*;
use rand::Rng;

pub fn player_movement(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut player_query: Query<&mut Velocity, With<Player>>,
) {
    if let Ok(mut velocity) = player_query.single_mut() {
        let mut movement = Vec2::ZERO;

        if keyboard_input.pressed(KeyCode::KeyW) {
            movement.y += PLAYER_SPEED;
        }
        if keyboard_input.pressed(KeyCode::KeyS) {
            movement.y -= PLAYER_SPEED;
        }
        if keyboard_input.pressed(KeyCode::KeyA) {
            movement.x -= PLAYER_SPEED;
        }
        if keyboard_input.pressed(KeyCode::KeyD) {
            movement.x += PLAYER_SPEED;
        }

        velocity.linvel = movement;
    }
}

pub fn shoot(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut player: Query<(&Transform, &mut ShootCooldown), With<Player>>,
    mouse: Res<ButtonInput<MouseButton>>,
    window_query: Query<&Window>,
    camera_query: Query<(&Camera, &GlobalTransform)>,
    time: Res<Time>,
) {
    if mouse.pressed(MouseButton::Left) {
        let Ok((player_transform, mut cooldown)) = player.single_mut() else {
            return;
        };

        cooldown.timer.tick(time.delta());
        if !cooldown.timer.finished() {
            return;
        }

        let Ok(window) = window_query.single() else {
            return;
        };

        if let Some(cursor_pos) = window.cursor_position() {
            let Ok((camera, camera_transform)) = camera_query.single() else {
                return;
            };

            if let Ok(click_pos) = camera.viewport_to_world_2d(camera_transform, cursor_pos) {
                let mouse_x = click_pos[0];
                let mouse_y = click_pos[1];

                let player_x = player_transform.translation.x;
                let player_y = player_transform.translation.y;

                let direction = Vec2::new(mouse_x - player_x, mouse_y - player_y).normalize(); //normalize vec to be direction rather then difference vector

                // gun inaccuracy
                let mut rng = rand::rng();
                let offset: f32 = rng.random_range(-BULLET_ACCURACY..BULLET_ACCURACY);

                let cos = offset.cos();
                let sin = offset.sin();
                let rotated_direction = Vec2::new(
                    direction.x * cos - direction.y * sin,
                    direction.x * sin + direction.y * cos,
                );

                let velocity = rotated_direction * BULLET_SPEED; // direction * speed = vector

                commands.spawn((
                    Bullet {
                        distance_traveled: 0.0,
                        max_distance: 5000.0,
                    },
                    Mesh2d(meshes.add(Circle::new(BULLET_SIZE))),
                    MeshMaterial2d(materials.add(Color::srgb(1.0, 1.0, 1.0))),
                    Transform::from_xyz(player_x, player_y, 0.0),
                    RigidBody::Dynamic,
                    Collider::ball(BULLET_SIZE),
                    Sensor,
                    CollisionGroups::new(Group::GROUP_3, Group::GROUP_2),
                    Velocity::linear(velocity),
                ));
            }
        }
    }
}

pub fn rotate_player_to_mouse(
    mut player_query: Query<&mut Transform, With<Player>>,
    window_query: Query<&Window>,
    camera_query: Query<(&Camera, &GlobalTransform)>,
) {
    let Ok(mut player_transform) = player_query.single_mut() else {
        return;
    };

    let Ok(window) = window_query.single() else {
        return;
    };

    if let Some(cursor_pos) = window.cursor_position() {
        let Ok((camera, camera_transform)) = camera_query.single() else {
            return;
        };

        if let Ok(mouse_world_pos) = camera.viewport_to_world_2d(camera_transform, cursor_pos) {
            let player_pos = player_transform.translation.truncate();
            let direction = mouse_world_pos - player_pos;

            // Calculate angle (atan2 gives angle in radians)
            let angle = direction.y.atan2(direction.x) - std::f32::consts::FRAC_PI_2; // Subtract 90° because triangle points up

            player_transform.rotation = Quat::from_rotation_z(angle);
        }
    }
}
