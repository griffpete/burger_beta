use crate::components::*;
use crate::constants::*;
use crate::resources::*;
use bevy::prelude::*;
use bevy_rapier2d::prelude::*;

pub fn create_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn(Camera2d);
    commands.spawn((
        Player,
        ShootCooldown {
            timer: Timer::from_seconds(BULLET_COOLDOWN, TimerMode::Repeating),
        },
        Mesh2d(meshes.add(Triangle2d::new(
            Vec2::new(0.0, PLAYER_SIZE),                       // Top point
            Vec2::new(-PLAYER_SIZE * 0.7, -PLAYER_SIZE * 0.7), // Bottom left
            Vec2::new(PLAYER_SIZE * 0.7, -PLAYER_SIZE * 0.7),  // Bottom right
        ))),
        MeshMaterial2d(materials.add(Color::srgb(0.0, 0.0, 1.0))),
        Transform::from_xyz(0.0, -100.0, 0.0),
        RigidBody::Dynamic,
        Collider::triangle(
            Vec2::new(0.0, PLAYER_SIZE),
            Vec2::new(-PLAYER_SIZE * 0.7, -PLAYER_SIZE * 0.7),
            Vec2::new(PLAYER_SIZE * 0.7, -PLAYER_SIZE * 0.7),
        ),
        LockedAxes::ROTATION_LOCKED,
        Velocity::zero(),
        CollisionGroups::new(Group::GROUP_2, Group::GROUP_1 | Group::GROUP_2),
    ));

    commands.insert_resource(EnemySpawnTimer(Timer::from_seconds(
        SPAWN_RATE,
        TimerMode::Repeating,
    )));
}

pub fn spawn_tiles(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let tile_size = 35.0;
    let grid_width = 100;
    let grid_height = 100;

    let dark_gray = materials.add(Color::srgb(0.45, 0.45, 0.45));
    let light_gray = materials.add(Color::srgb(0.5, 0.5, 0.5));
    let dark_brown = materials.add(Color::srgb(0.45, 0.2, 0.15)); // Dark reddish brown
    let light_brown = materials.add(Color::srgb(0.55, 0.3, 0.25)); // Light reddish brown
    let black_line = materials.add(Color::srgb(0.1, 0.1, 0.1));

    let tile_mesh = meshes.add(Rectangle::new(tile_size, tile_size));
    let line_width = 1.0;
    let h_line_mesh = meshes.add(Rectangle::new(tile_size, line_width));
    let v_line_mesh = meshes.add(Rectangle::new(line_width, tile_size));

    let counter_y = -50.0;

    for row in 0..grid_height {
        for col in 0..grid_width {
            let x = (col as f32 - grid_width as f32 / 2.0) * tile_size;
            let y = (row as f32 - grid_height as f32 / 2.0) * tile_size;

            // Checkered pattern - choose colors based on position relative to counter
            let is_dark = (row + col) % 2 == 0;
            let tile_color = if y < counter_y {
                // Below counter: use reddish brown tiles
                if is_dark {
                    dark_brown.clone()
                } else {
                    light_brown.clone()
                }
            } else {
                // Above counter: use gray tiles
                if is_dark {
                    dark_gray.clone()
                } else {
                    light_gray.clone()
                }
            };

            // Spawn tile
            commands.spawn((
                Mesh2d(tile_mesh.clone()),
                MeshMaterial2d(tile_color),
                Transform::from_xyz(x, y, -10.0),
            ));

            // Spawn vertical line (right edge)
            commands.spawn((
                Mesh2d(v_line_mesh.clone()),
                MeshMaterial2d(black_line.clone()),
                Transform::from_xyz(x + tile_size / 2.0, y, -9.0),
            ));

            // Spawn horizontal line (bottom edge)
            commands.spawn((
                Mesh2d(h_line_mesh.clone()),
                MeshMaterial2d(black_line.clone()),
                Transform::from_xyz(x, y - tile_size / 2.0, -9.0),
            ));
        }
    }
}

pub fn create_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let border_thickness = 3.0;

    // Spawn counter as parent with all its components
    commands
        .spawn((
            Counter,
            Health {
                current: COUNTER_HEALTH,
                max: COUNTER_HEALTH,
            },
            Mesh2d(meshes.add(Rectangle::new(COUNTER_WIDTH, COUNTER_HEIGHT))),
            MeshMaterial2d(materials.add(Color::srgb(0.75, 0.75, 0.78))),
            Transform::from_xyz(0.0, -50.0, 0.0),
            RigidBody::Fixed,
            Collider::cuboid(COUNTER_WIDTH / 2.0, COUNTER_HEIGHT / 2.0),
            CollisionGroups::new(Group::GROUP_1, Group::GROUP_2),
            Friction::coefficient(1.0),
            Restitution::coefficient(0.0),
        ))
        .with_children(|parent| {
            // Border as child - will auto-despawn with parent
            parent.spawn((
                Mesh2d(meshes.add(Rectangle::new(
                    COUNTER_WIDTH + border_thickness * 2.0,
                    COUNTER_HEIGHT + border_thickness * 2.0,
                ))),
                MeshMaterial2d(materials.add(Color::srgb(0.5, 0.5, 0.5))),
                Transform::from_xyz(0.0, 0.0, -0.1), // Relative to parent
            ));
        });
}
