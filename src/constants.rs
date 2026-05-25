use bevy::color::Color;
use bevy::prelude::Resource;

#[derive(Resource)]
pub struct GameConstants {
    pub window_height: f32,
    pub basket_width: f32,
    pub wall_thickness: f32,
    pub wall_length: f32,
    pub wall_angle: f32,
    pub num_points: usize,
    pub max_level: usize,
    pub gravity: f32,
    pub damping: f32,
    pub constraint_iters: usize,
    pub ball_levels: Vec<(Color, f32)>,
}

impl Default for GameConstants {
    fn default() -> Self {
        Self {
            window_height: 600.0,
            basket_width: 300.0,
            wall_thickness: 12.0,
            wall_length: 200.0,
            wall_angle: 25.0_f32.to_radians(),
            num_points: 16,
            max_level: 6,
            gravity: 1000.0,
            damping: 0.895,
            constraint_iters: 6,
            ball_levels: vec![
                (Color::srgb(0.2, 0.6, 0.9), 12.0),
                (Color::srgb(0.2, 0.8, 0.3), 16.0),
                (Color::srgb(0.6, 0.2, 0.8), 22.0),
                (Color::srgb(0.9, 0.2, 0.2), 30.0),
                (Color::srgb(0.9, 0.8, 0.2), 40.0),
                (Color::srgb(0.9, 0.5, 0.1), 54.0),
                (Color::srgb(1.0, 1.0, 1.0), 72.0),
            ],
        }
    }
}
