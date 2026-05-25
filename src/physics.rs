use bevy::math::Vec2;
use bevy::prelude::ResMut;

use crate::ball::{spawn_ball, BallsRes};
use crate::basket::basket_segments;
use crate::constants::GameConstants;

pub fn run_physics(mut balls: ResMut<BallsRes>, constants: ResMut<GameConstants>) {
    let dt = 1.0 / 60.0;
    let gravity = Vec2::NEG_Y * constants.gravity * dt * dt;
    let segs = basket_segments(&constants);

    for ball in &mut balls.0 {
        for i in 0..ball.points.len() {
            let vel = (ball.points[i] - ball.old[i]) * constants.damping;
            ball.old[i] = ball.points[i];
            ball.points[i] = ball.points[i] + vel + gravity;
        }
    }

    for _ in 0..constants.constraint_iters {
        for bi in 0..balls.0.len() {
            let rest_radius = constants.ball_levels[balls.0[bi].level].1;
            let rest_edge =
                2.0 * rest_radius * (std::f32::consts::PI / constants.num_points as f32).sin();
            let centroid: Vec2 =
                balls.0[bi].points.iter().copied().sum::<Vec2>() / constants.num_points as f32;

            for i in 0..constants.num_points {
                let j = (i + 1) % constants.num_points;
                let delta = balls.0[bi].points[j] - balls.0[bi].points[i];
                let dist = delta.length();
                if dist > 0.001 {
                    let corr = (dist - rest_edge) / dist * delta * 0.5;
                    balls.0[bi].points[i] += corr;
                    balls.0[bi].points[j] -= corr;
                }
            }

            for i in 0..constants.num_points {
                let dir = balls.0[bi].points[i] - centroid;
                let dist = dir.length();
                if dist > 0.001 {
                    let target = centroid + dir / dist * rest_radius;
                    balls.0[bi].points[i] = balls.0[bi].points[i].lerp(target, 0.2);
                }
            }

            for i in 0..constants.num_points {
                for j in (i + 2)..constants.num_points {
                    if i == 0 && j == constants.num_points - 1 {
                        continue;
                    }
                    let delta = balls.0[bi].points[j] - balls.0[bi].points[i];
                    let dist = delta.length();
                    let min_dist = rest_edge * 0.4;
                    if dist < min_dist && dist > 0.001 {
                        let corr = (dist - min_dist) / dist * delta * 0.5;
                        balls.0[bi].points[i] += corr;
                        balls.0[bi].points[j] -= corr;
                    }
                }
            }

            for seg in &segs {
                let ab = seg.b - seg.a;
                let ab_len2 = ab.length_squared();
                if ab_len2 < 0.001 {
                    continue;
                }
                for i in 0..constants.num_points {
                    let p = balls.0[bi].points[i];
                    let t = ((p - seg.a).dot(ab) / ab_len2).clamp(0.0, 1.0);
                    let closest = seg.a + ab * t;
                    let signed_dist = (p - closest).dot(seg.normal);
                    let threshold = constants.wall_thickness / 2.0 + 2.0;

                    if signed_dist < threshold {
                        balls.0[bi].points[i] = closest + seg.normal * threshold;

                        let vel = balls.0[bi].points[i] - balls.0[bi].old[i];
                        let vn = vel.dot(seg.normal);
                        if vn < 0.0 {
                            let new_v = vel - 1.2 * vn * seg.normal;
                            balls.0[bi].old[i] = balls.0[bi].points[i] - new_v;
                        }
                    }
                }
            }
        }
    }

    let mut to_remove = Vec::new();
    let mut to_spawn: Vec<(usize, Vec2)> = Vec::new();

    for i in 0..balls.0.len() {
        if to_remove.contains(&i) {
            continue;
        }
        for j in (i + 1)..balls.0.len() {
            if to_remove.contains(&j) {
                continue;
            }

            let centroid_i: Vec2 =
                balls.0[i].points.iter().copied().sum::<Vec2>() / constants.num_points as f32;
            let centroid_j: Vec2 =
                balls.0[j].points.iter().copied().sum::<Vec2>() / constants.num_points as f32;
            let ri = constants.ball_levels[balls.0[i].level].1;
            let rj = constants.ball_levels[balls.0[j].level].1;
            let delta = centroid_j - centroid_i;
            let dist = delta.length();
            let min_dist = ri + rj;

            if dist < min_dist && dist > 0.0001 {
                let dir = delta / dist;

                if balls.0[i].level == balls.0[j].level
                    && balls.0[i].level < constants.max_level
                {
                    let mid = (centroid_i + centroid_j) / 2.0;
                    to_remove.push(i);
                    to_remove.push(j);
                    to_spawn.push((balls.0[i].level + 1, mid));
                    break;
                }

                let overlap = min_dist - dist;
                let push = dir * overlap * 0.5;
                for k in 0..constants.num_points {
                    balls.0[i].points[k] -= push;
                    balls.0[j].points[k] += push;
                }
            }
        }
    }

    to_remove.sort_unstable();
    to_remove.dedup();
    for idx in to_remove.into_iter().rev() {
        balls.0.swap_remove(idx);
    }
    for (level, pos) in to_spawn {
        spawn_ball(&mut balls, level, pos, &constants);
    }
}
