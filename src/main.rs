mod ball;
mod basket;
mod constants;
mod physics;
mod render;

use bevy::input::touch::Touches;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use ball::{BallsRes, spawn_ball};
// use constants::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        // .add_plugins(DefaultPlugins.set(WindowPlugin {
        //     primary_window: Some(Window {
        //         title: "Basket Game".into(),
        //         resolution: (WINDOW_WIDTH, WINDOW_HEIGHT).into(),
        //         ..default()
        //     }),
        //     ..default()
        // }))
        .insert_resource(BallsRes(Vec::new()))
        .add_systems(Startup, setup_camera)
        .add_systems(
            Update,
            (
                spawn_ball_on_click,
                spawn_ball_on_touch_release,
                physics::run_physics,
                render::render,
            ),
        )
        .run();
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn spawn_ball_on_touch_release(
    mut balls: ResMut<BallsRes>,
    touches: Res<Touches>,
    camera: Query<(&Camera, &GlobalTransform)>,
) {
    for touch in touches.iter_just_released() {
        let pos = touch.position();
        let (cam, cam_tf) = camera.single();
        let world_pos = cam.viewport_to_world_2d(cam_tf, pos).unwrap_or_default();
        spawn_ball(&mut balls, 0, world_pos);
    }
}

fn spawn_ball_on_click(
    mut balls: ResMut<BallsRes>,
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
    let (cam, cam_tf) = camera.single();
    let pos = cam.viewport_to_world_2d(cam_tf, cursor).unwrap_or_default();
    spawn_ball(&mut balls, 0, pos);
}
