use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use std::f32::consts::TAU;

const WINDOW_HEIGHT: f32 = 600.0;
const WINDOW_WIDTH: f32 = 800.0;

const BASKET_WIDTH: f32 = 300.0;
const WALL_THICKNESS: f32 = 12.0;
const WALL_LENGTH: f32 = 200.0;
const WALL_ANGLE: f32 = 25.0_f32.to_radians();

const NUM_POINTS: usize = 12;
const MAX_LEVEL: usize = 6;
const GRAVITY: f32 = 1000.0;
const DAMPING: f32 = 0.895;
const CONSTRAINT_ITERS: usize = 6;

const BALL_LEVELS: &[(Color, f32)] = &[
    (Color::srgb(0.2, 0.6, 0.9), 12.0),
    (Color::srgb(0.2, 0.8, 0.3), 16.0),
    (Color::srgb(0.6, 0.2, 0.8), 22.0),
    (Color::srgb(0.9, 0.2, 0.2), 30.0),
    (Color::srgb(0.9, 0.8, 0.2), 40.0),
    (Color::srgb(0.9, 0.5, 0.1), 54.0),
    (Color::srgb(1.0, 1.0, 1.0), 72.0),
];

#[derive(Clone)]
struct Ball {
    level: usize,
    points: Vec<Vec2>,
    old: Vec<Vec2>,
}

#[derive(Resource)]
struct BallsRes(Vec<Ball>);

#[derive(Clone, Copy)]
struct BasketSeg {
    a: Vec2,
    b: Vec2,
    normal: Vec2,
}

fn basket_segments() -> [BasketSeg; 3] {
    let cx = 0.0;
    let by = -WINDOW_HEIGHT / 2.0 + 80.0;

    let base_l = Vec2::new(cx - BASKET_WIDTH / 2.0, by);
    let base_r = Vec2::new(cx + BASKET_WIDTH / 2.0, by);
    let l_top = Vec2::new(
        cx - BASKET_WIDTH / 2.0 - WALL_LENGTH * WALL_ANGLE.sin(),
        by + WALL_LENGTH * WALL_ANGLE.cos(),
    );
    let r_top = Vec2::new(
        cx + BASKET_WIDTH / 2.0 + WALL_LENGTH * WALL_ANGLE.sin(),
        by + WALL_LENGTH * WALL_ANGLE.cos(),
    );

    [
        BasketSeg {
            a: base_l,
            b: base_r,
            normal: Vec2::Y,
        },
        BasketSeg {
            a: base_l,
            b: l_top,
            normal: Vec2::new(WALL_ANGLE.cos(), WALL_ANGLE.sin()),
        },
        BasketSeg {
            a: base_r,
            b: r_top,
            normal: Vec2::new(-WALL_ANGLE.cos(), WALL_ANGLE.sin()),
        },
    ]
}

fn spawn_ball(balls: &mut BallsRes, level: usize, pos: Vec2) {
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

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Basket Game".into(),
                resolution: (WINDOW_WIDTH, WINDOW_HEIGHT).into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(BallsRes(Vec::new()))
        .add_systems(Startup, setup_camera)
        .add_systems(Update, (spawn_ball_on_click, run_physics, render))
        .run();
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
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

fn run_physics(mut balls: ResMut<BallsRes>) {
    let dt = 1.0 / 60.0;
    let gravity = Vec2::NEG_Y * GRAVITY * dt * dt;
    let segs = basket_segments();

    // Verlet integration with damping
    for ball in &mut balls.0 {
        for i in 0..ball.points.len() {
            let vel = (ball.points[i] - ball.old[i]) * DAMPING;
            ball.old[i] = ball.points[i];
            ball.points[i] = ball.points[i] + vel + gravity;
        }
    }

    // Constraint solving
    for _ in 0..CONSTRAINT_ITERS {
        for bi in 0..balls.0.len() {
            let rest_radius = BALL_LEVELS[balls.0[bi].level].1;
            let rest_edge = 2.0 * rest_radius * (std::f32::consts::PI / NUM_POINTS as f32).sin();
            let centroid: Vec2 =
                balls.0[bi].points.iter().copied().sum::<Vec2>() / NUM_POINTS as f32;

            // Edge distance constraints
            for i in 0..NUM_POINTS {
                let j = (i + 1) % NUM_POINTS;
                let delta = balls.0[bi].points[j] - balls.0[bi].points[i];
                let dist = delta.length();
                if dist > 0.001 {
                    let corr = (dist - rest_edge) / dist * delta * 0.5;
                    balls.0[bi].points[i] += corr;
                    balls.0[bi].points[j] -= corr;
                }
            }

            // Shape constraint (keep roughly circular)
            for i in 0..NUM_POINTS {
                let dir = balls.0[bi].points[i] - centroid;
                let dist = dir.length();
                if dist > 0.001 {
                    let target = centroid + dir / dist * rest_radius;
                    balls.0[bi].points[i] = balls.0[bi].points[i].lerp(target, 0.2);
                }
            }

            // Self-collision: prevent non-adjacent points from overlapping
            for i in 0..NUM_POINTS {
                for j in (i + 2)..NUM_POINTS {
                    if i == 0 && j == NUM_POINTS - 1 {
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

            // Basket collision
            for seg in &segs {
                let ab = seg.b - seg.a;
                let ab_len2 = ab.length_squared();
                if ab_len2 < 0.001 {
                    continue;
                }
                for i in 0..NUM_POINTS {
                    let p = balls.0[bi].points[i];
                    let t = ((p - seg.a).dot(ab) / ab_len2).clamp(0.0, 1.0);
                    let closest = seg.a + ab * t;
                    let signed_dist = (p - closest).dot(seg.normal);
                    let threshold = WALL_THICKNESS / 2.0 + 2.0;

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

    // Ball-ball collision and merge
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
                balls.0[i].points.iter().copied().sum::<Vec2>() / NUM_POINTS as f32;
            let centroid_j: Vec2 =
                balls.0[j].points.iter().copied().sum::<Vec2>() / NUM_POINTS as f32;
            let ri = BALL_LEVELS[balls.0[i].level].1;
            let rj = BALL_LEVELS[balls.0[j].level].1;
            let delta = centroid_j - centroid_i;
            let dist = delta.length();
            let min_dist = ri + rj;

            if dist < min_dist && dist > 0.0001 {
                let dir = delta / dist;

                if balls.0[i].level == balls.0[j].level && balls.0[i].level < MAX_LEVEL {
                    let mid = (centroid_i + centroid_j) / 2.0;
                    to_remove.push(i);
                    to_remove.push(j);
                    to_spawn.push((balls.0[i].level + 1, mid));
                    break;
                }

                let overlap = min_dist - dist;
                let push = dir * overlap * 0.5;
                for k in 0..NUM_POINTS {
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
        spawn_ball(&mut balls, level, pos);
    }
}

fn render(balls: Res<BallsRes>, mut gizmos: Gizmos) {
    use bevy::math::primitives::Triangle2d;
    use bevy::math::Isometry2d;

    let segs = basket_segments();
    let brown = Color::srgb(0.6, 0.3, 0.1);

    for seg in &segs {
        gizmos.line_2d(seg.a, seg.b, brown);
    }

    for ball in &balls.0 {
        let color = BALL_LEVELS[ball.level].0;
        let centroid: Vec2 =
            ball.points.iter().copied().sum::<Vec2>() / NUM_POINTS as f32;

        // Filled triangles from centroid
        for i in 0..NUM_POINTS {
            let j = (i + 1) % NUM_POINTS;
            let tri = Triangle2d {
                vertices: [centroid, ball.points[i], ball.points[j]],
            };
            gizmos.primitive_2d(&tri, Isometry2d::IDENTITY, color);
        }

        // Outline
        let mut pts = ball.points.clone();
        pts.push(ball.points[0]);
        gizmos.linestrip_2d(pts, color);
    }
}
