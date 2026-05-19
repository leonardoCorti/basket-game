use avian2d::prelude::*;
use bevy::prelude::*;
use bevy::sprite::MeshMaterial2d;
use bevy::window::PrimaryWindow;
use std::collections::HashSet;

const WINDOW_HEIGHT: f32 = 600.0;
const WINDOW_WIDTH: f32 = 800.0;

const BASKET_WIDTH: f32 = 300.0;
const WALL_THICKNESS: f32 = 12.0;
const WALL_LENGTH: f32 = 200.0;
const WALL_ANGLE: f32 = 25.0_f32.to_radians();

#[derive(Component)]
struct BallLevel(usize);

const BALL_LEVELS: &[(Color, f32)] = &[
    (Color::srgb(0.2, 0.6, 0.9), 12.0),   // blue
    (Color::srgb(0.2, 0.8, 0.3), 16.0),   // green
    (Color::srgb(0.6, 0.2, 0.8), 22.0),   // purple
    (Color::srgb(0.9, 0.2, 0.2), 30.0),   // red
    (Color::srgb(0.9, 0.8, 0.2), 40.0),   // yellow
    (Color::srgb(0.9, 0.5, 0.1), 54.0),   // orange
    (Color::srgb(1.0, 1.0, 1.0), 72.0),   // white
];

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Basket Game".into(),
                    resolution: (WINDOW_WIDTH, WINDOW_HEIGHT).into(),
                    ..default()
                }),
                ..default()
            }),
            PhysicsPlugins::default(),
        ))
        .insert_resource(Gravity(Vec2::NEG_Y * 2000.0))
        .add_systems(Startup, (setup_camera, setup_basket))
        .add_systems(Update, (spawn_ball_on_click, merge_balls))
        .run();
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn setup_basket(mut commands: Commands) {
    let center_x = 0.0;
    let base_y = -WINDOW_HEIGHT / 2.0 + 80.0;
    let color = Color::srgb(0.6, 0.3, 0.1);

    // base
    commands.spawn((
        RigidBody::Static,
        Collider::rectangle(BASKET_WIDTH, WALL_THICKNESS),
        Transform::from_xyz(center_x, base_y, 0.0),
        Sprite::from_color(color, Vec2::new(BASKET_WIDTH, WALL_THICKNESS)),
    ));

    // left wall (slopes outward - up and left)
    let left_wall_x = center_x - BASKET_WIDTH / 2.0
        - WALL_LENGTH / 2.0 * WALL_ANGLE.sin();
    let left_wall_y = base_y + WALL_LENGTH / 2.0 * WALL_ANGLE.cos();
    commands.spawn((
        RigidBody::Static,
        Collider::rectangle(WALL_THICKNESS, WALL_LENGTH),
        Transform::from_xyz(left_wall_x, left_wall_y, 0.0)
            .with_rotation(Quat::from_rotation_z(WALL_ANGLE)),
        Sprite::from_color(color, Vec2::new(WALL_THICKNESS, WALL_LENGTH)),
    ));

    // right wall (slopes outward - up and right)
    let right_wall_x = center_x + BASKET_WIDTH / 2.0
        + WALL_LENGTH / 2.0 * WALL_ANGLE.sin();
    let right_wall_y = base_y + WALL_LENGTH / 2.0 * WALL_ANGLE.cos();
    commands.spawn((
        RigidBody::Static,
        Collider::rectangle(WALL_THICKNESS, WALL_LENGTH),
        Transform::from_xyz(right_wall_x, right_wall_y, 0.0)
            .with_rotation(Quat::from_rotation_z(-WALL_ANGLE)),
        Sprite::from_color(color, Vec2::new(WALL_THICKNESS, WALL_LENGTH)),
    ));
}

fn spawn_ball_on_click(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    buttons: Res<ButtonInput<MouseButton>>,
    window: Query<&Window, With<PrimaryWindow>>,
    camera: Query<(&Camera, &GlobalTransform)>,
) {
    if !buttons.just_pressed(MouseButton::Left) {
        return;
    }
    let window = window.single();
    let cursor = match window.cursor_position() {
        Some(p) => p,
        None => return,
    };

    let (camera, camera_transform) = camera.single();
    let world_pos = camera
        .viewport_to_world_2d(camera_transform, cursor)
        .unwrap_or(default());

    let (color, radius) = BALL_LEVELS[0];

    commands.spawn((
        BallLevel(0),
        RigidBody::Dynamic,
        Collider::circle(radius),
        Restitution::new(0.5),
        Transform::from_xyz(world_pos.x, world_pos.y, 0.0),
        Mesh2d(meshes.add(Circle::new(radius))),
        MeshMaterial2d(materials.add(ColorMaterial::from_color(color))),
    ));
}

fn merge_balls(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut collision_events: EventReader<CollisionStarted>,
    balls: Query<(&BallLevel, &Transform)>,
) {
    let mut processed = HashSet::new();

    for &CollisionStarted(entity1, entity2) in collision_events.read() {
        if processed.contains(&entity1) || processed.contains(&entity2) {
            continue;
        }
        let Ok((level1, transform1)) = balls.get(entity1) else {
            continue;
        };
        let Ok((level2, transform2)) = balls.get(entity2) else {
            continue;
        };

        if level1.0 != level2.0 {
            continue;
        }

        let level = level1.0;
        if level >= BALL_LEVELS.len() - 1 {
            continue;
        }

        let pos1 = transform1.translation.truncate();
        let pos2 = transform2.translation.truncate();
        let midpoint = (pos1 + pos2) / 2.0;

        commands.entity(entity1).despawn();
        commands.entity(entity2).despawn();
        processed.insert(entity1);
        processed.insert(entity2);

        let new_level = level + 1;
        let (color, radius) = BALL_LEVELS[new_level];

        commands.spawn((
            BallLevel(new_level),
            RigidBody::Dynamic,
            Collider::circle(radius),
            Restitution::new(0.5),
            Transform::from_xyz(midpoint.x, midpoint.y, 0.0),
            Mesh2d(meshes.add(Circle::new(radius))),
            MeshMaterial2d(materials.add(ColorMaterial::from_color(color))),
        ));
    }
}
