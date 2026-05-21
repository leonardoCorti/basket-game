use bevy::color::Color;

pub const WINDOW_HEIGHT: f32 = 600.0;
// pub const WINDOW_WIDTH: f32 = 800.0;

pub const BASKET_WIDTH: f32 = 300.0;
pub const WALL_THICKNESS: f32 = 12.0;
pub const WALL_LENGTH: f32 = 200.0;
pub const WALL_ANGLE: f32 = 25.0_f32.to_radians();

pub const NUM_POINTS: usize = 16;
pub const MAX_LEVEL: usize = 6;
pub const GRAVITY: f32 = 1000.0;
pub const DAMPING: f32 = 0.895;
pub const CONSTRAINT_ITERS: usize = 6;

pub const BALL_LEVELS: &[(Color, f32)] = &[
    (Color::srgb(0.2, 0.6, 0.9), 12.0),
    (Color::srgb(0.2, 0.8, 0.3), 16.0),
    (Color::srgb(0.6, 0.2, 0.8), 22.0),
    (Color::srgb(0.9, 0.2, 0.2), 30.0),
    (Color::srgb(0.9, 0.8, 0.2), 40.0),
    (Color::srgb(0.9, 0.5, 0.1), 54.0),
    (Color::srgb(1.0, 1.0, 1.0), 72.0),
];
