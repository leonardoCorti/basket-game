use bevy::color::Color;
use bevy::math::Isometry2d;
use bevy::math::Vec2;
use bevy::math::primitives::Triangle2d;
use bevy::prelude::{GizmoPrimitive2d, Gizmos, Res};

use crate::ball::BallsRes;
use crate::basket::basket_segments;
use crate::constants::*;

pub fn render(balls: Res<BallsRes>, mut gizmos: Gizmos) {
    let segs = basket_segments();
    let brown = Color::srgb(0.6, 0.3, 0.1);

    for seg in &segs {
        gizmos.line_2d(seg.a, seg.b, brown);
    }

    for ball in &balls.0 {
        let color = BALL_LEVELS[ball.level].0;
        let centroid: Vec2 = ball.points.iter().copied().sum::<Vec2>() / NUM_POINTS as f32;

        for i in 0..NUM_POINTS {
            let j = (i + 1) % NUM_POINTS;
            let tri = Triangle2d {
                vertices: [centroid, ball.points[i], ball.points[j]],
            };
            gizmos.primitive_2d(&tri, Isometry2d::IDENTITY, color);
        }

        let mut pts = ball.points.clone();
        pts.push(ball.points[0]);
        gizmos.linestrip_2d(pts, color);
    }
}
