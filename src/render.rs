use std::collections::HashSet;

use bevy::asset::RenderAssetUsages;
use bevy::color::Color;
use bevy::math::Vec2;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use crate::ball::BallsRes;
use crate::basket::basket_segments;
use crate::constants::GameConstants;

#[derive(Component)]
pub struct BallMesh;

fn create_ball_mesh(ball_points: &[Vec2], centroid: Vec2) -> Mesh {
    let num_points = ball_points.len();
    let mut positions = Vec::with_capacity(num_points + 1);
    let mut indices = Vec::with_capacity(num_points * 3);

    positions.push([centroid.x, centroid.y, 0.0]);
    for p in ball_points {
        positions.push([p.x, p.y, 0.0]);
    }

    for i in 0..num_points {
        indices.push(0);
        indices.push(i as u32 + 1);
        indices.push(((i + 1) % num_points) as u32 + 1);
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

fn update_ball_mesh(mesh: &mut Mesh, ball_points: &[Vec2], centroid: Vec2) {
    let num_points = ball_points.len();
    let mut positions = Vec::with_capacity(num_points + 1);
    positions.push([centroid.x, centroid.y, 0.0]);
    for p in ball_points {
        positions.push([p.x, p.y, 0.0]);
    }
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
}

pub fn render(
    mut commands: Commands,
    mut balls: ResMut<BallsRes>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    constants: Res<GameConstants>,
    mut gizmos: Gizmos,
    ball_mesh_query: Query<Entity, With<BallMesh>>,
) {
    let alive: HashSet<Entity> = ball_mesh_query.iter().collect();
    let mut keep: HashSet<Entity> = HashSet::new();

    for ball in &mut balls.0 {
        let color = constants.ball_levels[ball.level].0;
        let centroid: Vec2 =
            ball.points.iter().copied().sum::<Vec2>() / constants.num_points as f32;

        ball.mesh_handle.get_or_insert_with(|| {
            let mesh = create_ball_mesh(&ball.points, centroid);
            meshes.add(mesh)
        });
        let mesh_handle = ball.mesh_handle.as_ref().unwrap().clone();

        ball.material_handle.get_or_insert_with(|| {
            materials.add(ColorMaterial::from_color(color))
        });
        let material_handle = ball.material_handle.as_ref().unwrap().clone();

        if let Some(mesh) = meshes.get_mut(&mesh_handle) {
            update_ball_mesh(mesh, &ball.points, centroid);
        }

        let entity = match ball.entity {
            Some(e) if alive.contains(&e) => e,
            _ => commands
                .spawn((
                    Mesh2d(mesh_handle),
                    MeshMaterial2d(material_handle),
                    BallMesh,
                ))
                .id(),
        };
        ball.entity = Some(entity);
        keep.insert(entity);
    }

    for entity in alive.difference(&keep) {
        commands.entity(*entity).despawn();
    }

    let segs = basket_segments(&constants);
    let brown = Color::srgb(0.6, 0.3, 0.1);
    for seg in &segs {
        gizmos.line_2d(seg.a, seg.b, brown);
    }
}
