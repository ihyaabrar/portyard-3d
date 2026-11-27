use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;
use crate::environment::textures::ProceduralTextures;
use crate::simulation::SimConfig;

#[derive(Component)]
pub struct OceanSurface;

#[derive(Component)]
pub struct OceanShimmer {
    pub phase: f32,
    pub base_x: f32,
}

pub fn spawn_ground_and_port(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    textures: Res<ProceduralTextures>,
) {
    // 1. Mega-Map Maritime Ocean (360m x 140m) with procedural ripple texture
    let ocean_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.86, 0.95, 1.0),
        base_color_texture: Some(textures.ocean.clone()),
        uv_transform: bevy::math::Affine2::from_scale(Vec2::new(34.0, 16.0)),
        perceptual_roughness: 0.16,
        metallic: 0.14,
        reflectance: 0.78,
        ..default()
    });
    commands.spawn((
        OceanSurface,
        // Subdivided so animate_ocean_surface can displace real swell into it
        Mesh3d(meshes.add(Plane3d::default().mesh().size(360.0, 140.0).subdivisions(71))),
        MeshMaterial3d(ocean_mat),
        Transform::from_xyz(0.0, -1.35, -80.0),
    ));

    // Wave shimmer highlights across the harbor
    let wave_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.72, 0.91, 1.0, 0.32),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.1,
        ..default()
    });
    let wave_mesh = meshes.add(Cuboid::new(8.0, 0.03, 0.48));
    for i in 0..24 {
        let x = -78.0 + (i as f32) * 6.8;
        let z = -25.0 - ((i % 4) as f32) * 5.2;
        commands.spawn((
            OceanShimmer {
                phase: i as f32 * 0.65,
                base_x: x,
            },
            Mesh3d(wave_mesh.clone()),
            MeshMaterial3d(wave_mat.clone()),
            Transform::from_xyz(x, -1.30, z),
        ));
    }

    // 2. Mega-Map Concrete Port, Factory & Rail Estate Ground (260m x 150m)
    let yard_concrete = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.97, 0.99),
        base_color_texture: Some(textures.concrete.clone()),
        uv_transform: bevy::math::Affine2::from_scale(Vec2::new(40.0, 24.0)),
        perceptual_roughness: 0.80,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(260.0, 2.6, 150.0))),
        MeshMaterial3d(yard_concrete),
        Transform::from_xyz(0.0, -1.3, 65.0),
    ));

    // Landscaped grass strips & tree boulevards framing the South rail corridor & sides
    let grass_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.36, 0.68, 0.42),
        perceptual_roughness: 0.92,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(256.0, 0.06, 18.0))),
        MeshMaterial3d(grass_mat.clone()),
        Transform::from_xyz(0.0, 0.02, 108.0),
    ));
    for gx in [-108.0_f32, 108.0] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(22.0, 0.06, 92.0))),
            MeshMaterial3d(grass_mat.clone()),
            Transform::from_xyz(gx, 0.02, 52.0),
        ));
    }

    // Stylized clean landscaping trees
    spawn_trees(&mut commands, &mut meshes, &mut materials);

    // 3. Quay Wall Edge Coping & Maritime Blue Bumper Trim (180m long)
    let quay_edge_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.80, 0.85, 0.91),
        perceptual_roughness: 0.68,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(180.0, 0.24, 0.85))),
        MeshMaterial3d(quay_edge_mat),
        Transform::from_xyz(0.0, 0.06, -9.6),
    ));

    let blue_trim_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.01, 0.41, 0.65),
        perceptual_roughness: 0.42,
        metallic: 0.2,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(180.0, 0.16, 0.18))),
        MeshMaterial3d(blue_trim_mat.clone()),
        Transform::from_xyz(0.0, 0.11, -9.98),
    ));

    // Mooring bollards & black rubber fenders along extended quay
    let bollard_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.72, 0.10),
        perceptual_roughness: 0.35,
        metallic: 0.5,
        ..default()
    });
    let fender_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.14, 0.17, 0.20),
        perceptual_roughness: 0.9,
        ..default()
    });
    let bollard_mesh = meshes.add(Cylinder::new(0.22, 0.50));
    let fender_mesh = meshes.add(Cuboid::new(0.9, 1.15, 0.30));
    for i in -12..=12 {
        let x = i as f32 * 6.0;
        commands.spawn((
            Mesh3d(bollard_mesh.clone()),
            MeshMaterial3d(bollard_mat.clone()),
            Transform::from_xyz(x, 0.36, -9.52),
        ));
        commands.spawn((
            Mesh3d(fender_mesh.clone()),
            MeshMaterial3d(fender_mat.clone()),
            Transform::from_xyz(x + 3.0, -0.55, -10.14),
        ));
    }

    // 4. Extended Steel Rails for Dual STS Port Gantry Cranes
    let rail_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.30, 0.36, 0.44),
        metallic: 0.85,
        perceptual_roughness: 0.28,
        ..default()
    });
    let rail_mesh = meshes.add(Cuboid::new(112.0, 0.12, 0.24));
    for rail_z in [-8.6, -3.4] {
        commands.spawn((
            Mesh3d(rail_mesh.clone()),
            MeshMaterial3d(rail_mat.clone()),
            Transform::from_xyz(0.0, 0.06, rail_z),
        ));
    }

    // 5. Expanded Asphalt Road Network with procedural tarmac grain texture
    let asphalt_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.94, 0.96),
        base_color_texture: Some(textures.asphalt.clone()),
        uv_transform: bevy::math::Affine2::from_scale(Vec2::new(22.0, 2.0)),
        perceptual_roughness: 0.90,
        ..default()
    });
    // Primary truck corridor (Z = +2.5)
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(178.0, 0.04, 6.4))),
        MeshMaterial3d(asphalt_mat.clone()),
        Transform::from_xyz(0.0, 0.01, 2.5),
    ));
    // South industrial ring road (Z = +31.0)
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(166.0, 0.04, 6.0))),
        MeshMaterial3d(asphalt_mat.clone()),
        Transform::from_xyz(0.0, 0.01, 31.0),
    ));
    // Rail Freight Station Access Road (Z = +68.5)
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(166.0, 0.04, 6.2))),
        MeshMaterial3d(asphalt_mat.clone()),
        Transform::from_xyz(0.0, 0.01, 68.5),
    ));
    // West & East connector avenues extending down to Rail Station (X = -24.0 & X = +24.0)
    for rx in [-24.0_f32, 24.0] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(5.8, 0.04, 72.0))),
            MeshMaterial3d(asphalt_mat.clone()),
            Transform::from_xyz(rx, 0.01, 38.0),
        ));
    }

    // Crisp white lane dashes along main truck corridor & ring road
    let white_line_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.97, 0.98, 1.0),
        perceptual_roughness: 0.6,
        ..default()
    });
    let dash_mesh = meshes.add(Cuboid::new(2.4, 0.016, 0.14));
    for i in -18..=18 {
        commands.spawn((
            Mesh3d(dash_mesh.clone()),
            MeshMaterial3d(white_line_mat.clone()),
            Transform::from_xyz(i as f32 * 4.6, 0.036, 2.5),
        ));
    }
    for i in -14..=14 {
        commands.spawn((
            Mesh3d(dash_mesh.clone()),
            MeshMaterial3d(white_line_mat.clone()),
            Transform::from_xyz(i as f32 * 4.8, 0.036, 31.0),
        ));
    }

    // 6. Loading Bay Safety Zone Markings (BAY-01 at X = -1.5, Z = +2.5)
    let safety_amber = materials.add(StandardMaterial {
        base_color: Color::srgb(0.96, 0.68, 0.08),
        perceptual_roughness: 0.48,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(9.4, 0.02, 0.18))),
        MeshMaterial3d(safety_amber.clone()),
        Transform::from_xyz(-1.5, 0.038, 0.32),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(9.4, 0.02, 0.18))),
        MeshMaterial3d(safety_amber.clone()),
        Transform::from_xyz(-1.5, 0.038, 4.68),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.18, 0.02, 4.5))),
        MeshMaterial3d(safety_amber.clone()),
        Transform::from_xyz(-6.1, 0.038, 2.5),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.18, 0.02, 4.5))),
        MeshMaterial3d(safety_amber),
        Transform::from_xyz(3.1, 0.038, 2.5),
    ));

    // Forklift apron walkway border
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(32.0, 0.02, 0.18))),
        MeshMaterial3d(blue_trim_mat),
        Transform::from_xyz(0.0, 0.02, 6.9),
    ));

    // Expanded Port Container Yard Stacks (ribbed multi-tier blocks on West & East quay)
    spawn_quay_container_stacks(&mut commands, &mut meshes, &mut materials, &textures);
}

fn spawn_trees(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
) {
    let trunk_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.45, 0.34, 0.24),
        perceptual_roughness: 0.9,
        ..default()
    });
    let foliage_a = materials.add(StandardMaterial {
        base_color: Color::srgb(0.22, 0.56, 0.32),
        perceptual_roughness: 0.85,
        ..default()
    });
    let foliage_b = materials.add(StandardMaterial {
        base_color: Color::srgb(0.28, 0.64, 0.36),
        perceptual_roughness: 0.85,
        ..default()
    });

    let trunk_mesh = meshes.add(Cylinder::new(0.20, 2.0));
    let crown_mesh = meshes.add(Sphere::new(1.35));

    let tree_coords: Vec<(f32, f32)> = vec![
        (-68.0, 14.0), (-68.0, 24.0), (-68.0, 38.0), (-68.0, 52.0), (-68.0, 66.0),
        (68.0, 14.0), (68.0, 24.0), (68.0, 38.0), (68.0, 52.0), (68.0, 66.0),
        (-52.0, 72.0), (-36.0, 72.0), (-18.0, 72.0), (0.0, 72.0), (18.0, 72.0), (36.0, 72.0), (52.0, 72.0),
    ];

    for (idx, (tx, tz)) in tree_coords.into_iter().enumerate() {
        let f_mat = if idx % 2 == 0 { foliage_a.clone() } else { foliage_b.clone() };
        commands
            .spawn((Transform::from_xyz(tx, 0.0, tz), Visibility::default()))
            .with_children(|t| {
                t.spawn((
                    Mesh3d(trunk_mesh.clone()),
                    MeshMaterial3d(trunk_mat.clone()),
                    Transform::from_xyz(0.0, 1.0, 0.0),
                ));
                t.spawn((
                    Mesh3d(crown_mesh.clone()),
                    MeshMaterial3d(f_mat.clone()),
                    Transform::from_xyz(0.0, 2.75, 0.0),
                ));
                t.spawn((
                    Mesh3d(crown_mesh.clone()),
                    MeshMaterial3d(f_mat),
                    Transform::from_xyz(0.55, 2.35, 0.35).with_scale(Vec3::splat(0.72)),
                ));
            });
    }
}

fn spawn_quay_container_stacks(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    textures: &ProceduralTextures,
) {
    let container_mesh = meshes.add(Cuboid::new(4.8, 2.1, 2.1));
    let rib_mesh = meshes.add(Cuboid::new(0.12, 1.92, 2.16));
    let palette = [
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.02, 0.44, 0.70),
            base_color_texture: Some(textures.container_rib.clone()),
            perceptual_roughness: 0.42,
            metallic: 0.35,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.95, 0.97, 0.99),
            base_color_texture: Some(textures.container_rib.clone()),
            perceptual_roughness: 0.38,
            metallic: 0.25,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.14, 0.62, 0.86),
            base_color_texture: Some(textures.container_rib.clone()),
            perceptual_roughness: 0.42,
            metallic: 0.3,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.88, 0.38, 0.18),
            base_color_texture: Some(textures.container_rib.clone()),
            perceptual_roughness: 0.48,
            metallic: 0.3,
            ..default()
        }),
    ];

    let stacks: [(f32, f32, usize, usize); 12] = [
        (-16.0, -5.8, 2, 0),
        (-21.5, -5.8, 3, 1),
        (-27.0, -5.8, 2, 2),
        (-32.5, -5.8, 3, 3),
        (-16.0, -3.1, 1, 2),
        (-21.5, -3.1, 2, 0),
        (19.5, -5.8, 2, 0),
        (25.0, -5.8, 3, 1),
        (30.5, -5.8, 2, 3),
        (36.0, -5.8, 2, 2),
        (19.5, -3.1, 1, 1),
        (25.0, -3.1, 2, 0),
    ];

    for (x, z, tiers, color_offset) in stacks {
        for t in 0..tiers {
            let mat = palette[(color_offset + t) % palette.len()].clone();
            commands
                .spawn((
                    Transform::from_xyz(x, 1.05 + (t as f32) * 2.12, z),
                    Visibility::default(),
                ))
                .with_children(|c| {
                    c.spawn((
                        Mesh3d(container_mesh.clone()),
                        MeshMaterial3d(mat.clone()),
                    ));
                    // Corrugated steel side ribs for detailed realism
                    for rx in [-1.8_f32, -0.9, 0.0, 0.9, 1.8] {
                        c.spawn((
                            Mesh3d(rib_mesh.clone()),
                            MeshMaterial3d(mat.clone()),
                            Transform::from_xyz(rx, 0.0, 0.0),
                        ));
                    }
                });
        }
    }
}

pub fn animate_ocean_surface(
    time: Res<Time>,
    config: Res<SimConfig>,
    ocean_q: Query<&Mesh3d, With<OceanSurface>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut shimmer_q: Query<(&OceanShimmer, &mut Transform), Without<OceanSurface>>,
) {
    if config.paused {
        return;
    }
    let t = time.elapsed_secs();
    for mesh_handle in &ocean_q {
        let Some(mut mesh) = meshes.get_mut(&mesh_handle.0) else {
            continue;
        };
        if let Some(VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
        {
            for p in positions.iter_mut() {
                p[1] = ocean_wave_height(p[0], p[2], t);
            }
        }
        mesh.compute_normals();
    }
    for (shimmer, mut tf) in &mut shimmer_q {
        tf.translation.x = shimmer.base_x + (t * 0.6 + shimmer.phase).sin() * 1.1;
        tf.translation.y = -1.30 + (t * 1.4 + shimmer.phase).cos() * 0.03;
    }
}

/// Sum of three travelling sines: long harbour swell plus two short chop directions.
/// Amplitudes stay under ~0.2m so the quay wall and hulls never clip into the water.
fn ocean_wave_height(x: f32, z: f32, t: f32) -> f32 {
    0.09 * (x * 0.21 + z * 0.06 + t * 0.9).sin()
        + 0.05 * (x * -0.13 + z * 0.37 + t * 1.6).sin()
        + 0.03 * (x * 0.52 + z * 0.29 + t * 2.3).sin()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ocean_waves_stay_shallow() {
        for i in 0..200 {
            let h = ocean_wave_height(i as f32 * 1.7, i as f32 * -0.9, i as f32 * 0.13);
            assert!(h.abs() <= 0.17 + 1e-4);
        }
    }
}
