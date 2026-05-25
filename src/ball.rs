use bevy::math::Vec2;
use bevy::prelude::*;
use std::f32::consts::TAU;

use crate::constants::GameConstants;

#[derive(Clone)]
pub struct Ball {
    pub level: usize,
    pub points: Vec<Vec2>,
    pub old: Vec<Vec2>,
    pub entity: Option<Entity>,
    pub mesh_handle: Option<Handle<Mesh>>,
    pub material_handle: Option<Handle<ColorMaterial>>,
}

#[derive(Resource)]
pub struct BallsRes(pub Vec<Ball>);

pub fn spawn_ball(balls: &mut BallsRes, level: usize, pos: Vec2, constants: &GameConstants) {
    let radius = constants.ball_levels[level].1;
    let mut pts = Vec::with_capacity(constants.num_points);
    for i in 0..constants.num_points {
        let a = i as f32 / constants.num_points as f32 * TAU;
        pts.push(pos + Vec2::from_angle(a) * radius);
    }
    balls.0.push(Ball {
        level,
        points: pts.clone(),
        old: pts,
        entity: None,
        mesh_handle: None,
        material_handle: None,
    });
}
