use bevy::math::Vec2;
use bevy::prelude::Resource;
use std::f32::consts::TAU;

use crate::constants::*;

#[derive(Clone)]
pub struct Ball {
    pub level: usize,
    pub points: Vec<Vec2>,
    pub old: Vec<Vec2>,
}

#[derive(Resource)]
pub struct BallsRes(pub Vec<Ball>);

pub fn spawn_ball(balls: &mut BallsRes, level: usize, pos: Vec2) {
    let radius = BALL_LEVELS[level].1;
    let mut pts = Vec::with_capacity(NUM_POINTS);
    for i in 0..NUM_POINTS {
        let a = i as f32 / NUM_POINTS as f32 * TAU;
        pts.push(pos + Vec2::from_angle(a) * radius);
    }
    balls.0.push(Ball {
        level,
        points: pts.clone(),
        old: pts,
    });
}
