mod ball;
mod basket;
mod constants;
#[cfg(feature = "dev")]
mod debug;
mod physics;
mod render;

use bevy::input::touch::Touches;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use ball::{spawn_ball, BallsRes};
use constants::GameConstants;
#[cfg(feature = "dev")]
use bevy_egui::{EguiPlugin, EguiPrimaryContextPass, input::EguiWantsInput};

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins)
        .insert_resource(BallsRes(Vec::new()))
        .insert_resource(GameConstants::default())
        .add_systems(Startup, setup_camera)
        .add_systems(
            Update,
            (
                spawn_ball_on_click,
                spawn_ball_on_touch_release,
                physics::run_physics,
                render::render,
            ),
        );

    #[cfg(feature = "dev")]
    app.add_plugins(EguiPlugin::default())
        .add_systems(EguiPrimaryContextPass, debug::debug_ui);
    app.run();
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn spawn_ball_on_touch_release(
    mut balls: ResMut<BallsRes>,
    touches: Res<Touches>,
    camera: Query<(&Camera, &GlobalTransform)>,
    constants: Res<GameConstants>,
    #[cfg(feature = "dev")] egui_wants: Option<Res<EguiWantsInput>>,
) {
    #[cfg(feature = "dev")]
    if egui_wants.is_some_and(|w| w.wants_pointer_input()) {
        return;
    }
    for touch in touches.iter_just_released() {
        let pos = touch.position();
        let (cam, cam_tf) = camera.single().unwrap();
        let world_pos = cam.viewport_to_world_2d(cam_tf, pos).unwrap_or_default();
        spawn_ball(&mut balls, 0, world_pos, &constants);
    }
}

fn spawn_ball_on_click(
    mut balls: ResMut<BallsRes>,
    buttons: Res<ButtonInput<MouseButton>>,
    window: Query<&Window, With<PrimaryWindow>>,
    camera: Query<(&Camera, &GlobalTransform)>,
    constants: Res<GameConstants>,
    #[cfg(feature = "dev")] egui_wants: Option<Res<EguiWantsInput>>,
) {
    #[cfg(feature = "dev")]
    if egui_wants.is_some_and(|w| w.wants_pointer_input()) {
        return;
    }
    if !buttons.just_pressed(MouseButton::Left) {
        return;
    }
    let window = window.single().unwrap();
    let cursor = match window.cursor_position() {
        Some(p) => p,
        None => return,
    };
    let (cam, cam_tf) = camera.single().unwrap();
    let pos = cam.viewport_to_world_2d(cam_tf, cursor).unwrap_or_default();
    spawn_ball(&mut balls, 0, pos, &constants);
}
