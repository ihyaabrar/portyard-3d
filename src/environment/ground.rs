use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;
use crate::environment::textures::ProceduralTextures;
use crate::meshkit::with_planar_tangents;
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
    mut images: ResMut<Assets<Image>>,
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
        normal_map_texture: Some(textures.concrete_normal.clone()),
        uv_transform: bevy::math::Affine2::from_scale(Vec2::new(40.0, 24.0)),
        perceptual_roughness: 0.80,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(with_planar_tangents(Cuboid::new(260.0, 2.6, 150.0).into()))),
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

    // Mooring bollards, cylindrical rubber fenders on chains, wall ladders, panel joints
    // and the green tide band along the quay face, merged into one mesh
    {
        use crate::meshkit::Kit;
        let yellow = Color::srgb(0.95, 0.72, 0.10);
        let black = Color::srgb(0.10, 0.11, 0.12);
        let galv = Color::srgb(0.66, 0.70, 0.74);
        let mut k = Kit::new();
        for i in -12..=12 {
            let x = i as f32 * 6.0;
            k.cube(Vec3::new(0.62, 0.06, 0.62), Vec3::new(x, 0.21, -9.52), black);
            k.rod_y(0.18, 0.42, Vec3::new(x, 0.45, -9.52), yellow);
            k.rod_y(0.27, 0.08, Vec3::new(x, 0.70, -9.52), yellow);
            k.part(
                Sphere::new(0.27).mesh().uv(12, 6),
                Transform::from_xyz(x, 0.74, -9.52).with_scale(Vec3::new(1.0, 0.35, 1.0)),
                yellow,
            );
            let fx = x + 3.0;
            k.rod_x(0.32, 1.8, Vec3::new(fx, -0.55, -10.32), black);
            for dx in [-0.7_f32, 0.7] {
                k.rod_y(0.025, 0.7, Vec3::new(fx + dx, -0.05, -10.12), galv);
            }
            // Panel joint in the quay wall
            k.cube(Vec3::new(0.05, 2.3, 0.02), Vec3::new(x + 1.5, -1.2, -10.0), Color::srgb(0.62, 0.66, 0.70));
        }
        k.cube(Vec3::new(180.0, 0.45, 0.03), Vec3::new(0.0, -1.18, -10.01), Color::srgb(0.22, 0.34, 0.26));
        for i in -3..=3 {
            let x = i as f32 * 24.0 + 1.5;
            for dx in [-0.22_f32, 0.22] {
                k.cube(Vec3::new(0.05, 1.8, 0.05), Vec3::new(x + dx, -0.7, -10.06), galv);
                k.rod_y(0.03, 0.9, Vec3::new(x + dx, 0.6, -9.85), galv);
            }
            for r in 0..6 {
                k.cube(Vec3::new(0.44, 0.04, 0.04), Vec3::new(x, -1.5 + r as f32 * 0.3, -10.06), galv);
            }
        }
        commands.spawn((
            bevy::light::NotShadowCaster,
            Mesh3d(meshes.add(k.build())),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::WHITE,
                perceptual_roughness: 0.55,
                metallic: 0.3,
                ..default()
            })),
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
        normal_map_texture: Some(textures.asphalt_normal.clone()),
        uv_transform: bevy::math::Affine2::from_scale(Vec2::new(22.0, 2.0)),
        perceptual_roughness: 0.90,
        ..default()
    });
    // Primary truck corridor (Z = +2.5)
    commands.spawn((
        Mesh3d(meshes.add(with_planar_tangents(Cuboid::new(178.0, 0.04, 6.4).into()))),
        MeshMaterial3d(asphalt_mat.clone()),
        Transform::from_xyz(0.0, 0.01, 2.5),
    ));
    // South industrial ring road (Z = +31.0)
    commands.spawn((
        Mesh3d(meshes.add(with_planar_tangents(Cuboid::new(166.0, 0.04, 6.0).into()))),
        MeshMaterial3d(asphalt_mat.clone()),
        Transform::from_xyz(0.0, 0.01, 31.0),
    ));
    // Rail Freight Station Access Road (Z = +68.5)
    commands.spawn((
        Mesh3d(meshes.add(with_planar_tangents(Cuboid::new(166.0, 0.04, 6.2).into()))),
        MeshMaterial3d(asphalt_mat.clone()),
        Transform::from_xyz(0.0, 0.01, 68.5),
    ));
    // West & East connector avenues extending down to Rail Station (X = -24.0 & X = +24.0)
    for rx in [-24.0_f32, 24.0] {
        commands.spawn((
            Mesh3d(meshes.add(with_planar_tangents(Cuboid::new(5.8, 0.04, 72.0).into()))),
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
    spawn_quay_container_stacks(&mut commands, &mut meshes, &mut materials, &mut images);
    spawn_road_furniture(&mut commands, &mut meshes, &mut materials, &mut images);
}

/// Kerbs, drains, edge and centre lines, zebra crossings, stop lines, lane arrows,
/// street lights and signs for the yard road network, merged into two meshes.
fn spawn_road_furniture(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    images: &mut ResMut<Assets<Image>>,
) {
    use crate::meshkit::Kit;
    use crate::labels::{make_label, spawn_label, FACE_NEG_X, FACE_NEG_Z, FACE_POS_X, FACE_POS_Z};
    let stop = make_label(meshes, materials, images, "STOP", Color::WHITE, 0.16);
    let limit = make_label(meshes, materials, images, "30", Color::srgb(0.08, 0.09, 0.10), 0.26);
    let gate = make_label(meshes, materials, images, "PORT GATE", Color::WHITE, 0.22);
    let kerb = Color::srgb(0.78, 0.80, 0.83);
    let paint_white = Color::srgb(0.97, 0.98, 1.0);
    let grate = Color::srgb(0.16, 0.18, 0.20);
    let pole = Color::srgb(0.42, 0.47, 0.53);
    let red = Color::srgb(0.82, 0.12, 0.12);
    let sign_blue = Color::srgb(0.04, 0.36, 0.66);
    let y_line = 0.036;
    let avenue_xs = [-24.0_f32, 24.0];
    let near_avenue = |x: f32| avenue_xs.iter().any(|ax| (x - ax).abs() < 3.4);
    let junctions: Vec<(f32, f32)> = avenue_xs.iter().map(|&ax| (ax, 3.4)).collect();

    let mut k = Kit::new();
    // Kerbs along an x-running road edge, broken at junctions and driveways (centre, half-width)
    let kerb_x = |k: &mut Kit, z: f32, x0: f32, x1: f32, gaps: &[(f32, f32)]| {
        let mut x = x0;
        while x < x1 {
            let seg_end = (x + 4.0).min(x1);
            let mid = (x + seg_end) * 0.5;
            if !gaps.iter().any(|&(c, h)| (mid - c).abs() < h) {
                k.cube(Vec3::new(seg_end - x - 0.04, 0.15, 0.22), Vec3::new(mid, 0.075, z), kerb);
            }
            x = seg_end;
        }
    };
    kerb_x(&mut k, -0.82, -89.0, 89.0, &[]);
    for z in [27.88_f32, 65.28, 71.72] {
        kerb_x(&mut k, z, -83.0, 83.0, &junctions);
    }
    // Ring road south kerb also opens for the dispatch dock driveway at x 3.5
    let mut ring_south = junctions.clone();
    ring_south.push((3.5, 2.6));
    kerb_x(&mut k, 34.12, -83.0, 83.0, &ring_south);
    // Avenue kerbs start past the warehouse apron (yard vehicles turn in at z 6-9) and the
    // west avenue opens at z 39-46 for the tanker's fuel depot driveway
    for ax in avenue_xs {
        for side in [-1.0_f32, 1.0] {
            let x = ax + side * 3.02;
            let runs: &[(f32, f32)] = if ax < 0.0 && side < 0.0 {
                &[(11.0, 27.7), (34.3, 39.0), (46.0, 65.1)]
            } else {
                &[(11.0, 27.7), (34.3, 65.1)]
            };
            for &(z0, z1) in runs {
                k.cube(Vec3::new(0.22, 0.15, z1 - z0), Vec3::new(x, 0.075, (z0 + z1) * 0.5), kerb);
            }
        }
    }
    for z in [28.25_f32, 33.75, 65.75, 71.25] {
        let mut x = -78.0;
        while x <= 78.0 {
            if !near_avenue(x) {
                k.cube(Vec3::new(0.55, 0.02, 0.32), Vec3::new(x, 0.03, z), grate);
            }
            x += 15.0;
        }
    }

    // Solid edge lines, dashed centre lines on the access road and avenues
    for z in [28.35_f32, 33.65, 65.75, 71.25] {
        for (x0, x1) in [(-82.0_f32, -27.4_f32), (-20.6, 20.6), (27.4, 82.0)] {
            k.cube(Vec3::new(x1 - x0, 0.016, 0.12), Vec3::new((x0 + x1) * 0.5, y_line, z), paint_white);
        }
    }
    let mut x = -80.0;
    while x <= 80.0 {
        if !near_avenue(x) {
            k.cube(Vec3::new(2.4, 0.016, 0.14), Vec3::new(x, y_line, 68.5), paint_white);
        }
        x += 4.8;
    }
    for ax in avenue_xs {
        let mut z = 8.0;
        while z <= 64.0 {
            if !(27.0..35.0).contains(&z) {
                k.cube(Vec3::new(0.14, 0.016, 2.2), Vec3::new(ax, y_line, z), paint_white);
            }
            z += 4.6;
        }
        // Zebra crossings either side of the ring road junction, stop lines on the avenue
        for side in [-1.0_f32, 1.0] {
            let cx = ax + side * 5.0;
            for s in 0..6 {
                k.cube(Vec3::new(2.2, 0.016, 0.45), Vec3::new(cx, y_line, 28.75 + s as f32 * 0.9), paint_white);
            }
        }
        k.cube(Vec3::new(2.6, 0.016, 0.32), Vec3::new(ax - 1.45, y_line, 26.6), paint_white);
        k.cube(Vec3::new(2.6, 0.016, 0.32), Vec3::new(ax + 1.45, y_line, 35.4), paint_white);
    }
    // Lane arrows: shaft plus two angled head bars
    let arrow = |k: &mut Kit, x: f32, z: f32, dir: f32| {
        k.cube(Vec3::new(2.0, 0.016, 0.22), Vec3::new(x, y_line, z), paint_white);
        for s in [-1.0_f32, 1.0] {
            k.part(
                Cuboid::new(1.0, 0.016, 0.22),
                Transform::from_xyz(x + dir * 1.15, y_line, z + s * 0.3)
                    .with_rotation(Quat::from_rotation_y(s * dir * 0.75)),
                paint_white,
            );
        }
    };
    for x in [-60.0_f32, -40.0, 40.0, 60.0] {
        arrow(&mut k, x, 1.0, 1.0);
        arrow(&mut k, x, 4.0, -1.0);
        arrow(&mut k, x, 29.5, -1.0);
        arrow(&mut k, x, 32.5, 1.0);
    }

    // Street lights along the ring road and access road, arm reaching over the carriageway
    let mut lamp_heads = Kit::new();
    let light_xs = [-72.0_f32, -56.0, -12.0, 12.0, 56.0, 72.0];
    for (z, dir) in [(27.35_f32, 1.0_f32), (64.75, 1.0)] {
        for x in light_xs {
            k.rod_y(0.09, 7.5, Vec3::new(x, 3.75, z), pole);
            k.rod_y(0.16, 0.5, Vec3::new(x, 0.25, z), pole);
            k.rod_z(0.05, 1.6, Vec3::new(x, 7.45, z + dir * 0.8), pole);
            k.bevel(Vec3::new(0.34, 0.12, 0.7), 0.04, Transform::from_xyz(x, 7.42, z + dir * 1.75), pole);
            lamp_heads.cube(Vec3::new(0.26, 0.03, 0.56), Vec3::new(x, 7.35, z + dir * 1.75), Color::WHITE);
        }
    }

    // Stop signs at the avenue junctions, speed limit and direction signs at the gate road
    for ax in avenue_xs {
        for (sx, sz, face) in [(ax - 3.6, 26.9_f32, 1.0_f32), (ax + 3.6, 35.1, -1.0)] {
            k.rod_y(0.05, 2.4, Vec3::new(sx, 1.2, sz), pole);
            let face_rot = Quat::from_rotation_x(face * std::f32::consts::FRAC_PI_2)
                * Quat::from_rotation_y(std::f32::consts::PI / 8.0);
            k.part(
                Cylinder::new(0.38, 0.03).mesh().resolution(8),
                Transform::from_xyz(sx, 2.4, sz + face * 0.05).with_rotation(face_rot),
                paint_white,
            );
            k.part(
                Cylinder::new(0.34, 0.04).mesh().resolution(8),
                Transform::from_xyz(sx, 2.4, sz + face * 0.06).with_rotation(face_rot),
                red,
            );
            let yaw = if face > 0.0 { FACE_POS_Z } else { FACE_NEG_Z };
            spawn_label(commands, &stop, Vec3::new(sx, 2.4, sz + face * 0.09), yaw, None);
        }
    }
    for (x, z) in [(-86.0_f32, -1.4_f32), (86.0, -1.4)] {
        k.rod_y(0.05, 2.4, Vec3::new(x, 1.2, z), pole);
        k.rod_x(0.36, 0.03, Vec3::new(x, 2.45, z), paint_white);
        k.part(
            Torus::new(0.28, 0.36).mesh().minor_resolution(6).major_resolution(20),
            Transform::from_xyz(x, 2.45, z).with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
            red,
        );
        for dx in [-0.6_f32, 0.6] {
            k.rod_y(0.05, 2.9, Vec3::new(x + dx, 1.45, z - 1.2), pole);
        }
        k.cube(Vec3::new(1.6, 0.7, 0.04), Vec3::new(x, 2.7, z - 1.2), sign_blue);
        spawn_label(commands, &limit, Vec3::new(x - 0.03, 2.45, z), FACE_NEG_X, None);
        spawn_label(commands, &limit, Vec3::new(x + 0.03, 2.45, z), FACE_POS_X, None);
        spawn_label(commands, &gate, Vec3::new(x, 2.7, z - 1.2 + 0.03), FACE_POS_Z, None);
        spawn_label(commands, &gate, Vec3::new(x, 2.7, z - 1.2 - 0.03), FACE_NEG_Z, None);
    }

    commands.spawn((
        bevy::light::NotShadowCaster,
        Mesh3d(meshes.add(k.build())),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: 0.75,
            metallic: 0.1,
            ..default()
        })),
    ));
    commands.spawn((
        bevy::light::NotShadowCaster,
        Mesh3d(meshes.add(lamp_heads.build())),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.97, 0.88),
            emissive: LinearRgba::new(1.2, 1.1, 0.8, 1.0),
            ..default()
        })),
    ));
}

fn spawn_trees(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
) {
    use crate::meshkit::Kit;
    let bark = Color::srgb(0.42, 0.32, 0.23);
    let leaf_a = Color::srgb(0.22, 0.52, 0.30);
    let leaf_b = Color::srgb(0.30, 0.60, 0.34);
    let leaf_c = Color::srgb(0.18, 0.44, 0.27);

    // Broadleaf: trunk with a fork and a lumpy crown of squashed spheres
    let mut broad = Kit::new();
    broad.rod_y(0.2, 2.2, Vec3::new(0.0, 1.1, 0.0), bark);
    broad.part(
        Cylinder::new(0.1, 1.2).mesh().resolution(8),
        Transform::from_xyz(0.3, 2.3, 0.1).with_rotation(Quat::from_rotation_z(-0.5)),
        bark,
    );
    for (p, r, c) in [
        (Vec3::new(0.0, 3.0, 0.0), 1.35, leaf_a),
        (Vec3::new(0.7, 2.6, 0.4), 0.95, leaf_b),
        (Vec3::new(-0.6, 2.7, -0.3), 1.0, leaf_c),
        (Vec3::new(0.2, 3.6, -0.5), 0.85, leaf_b),
        (Vec3::new(-0.3, 2.4, 0.7), 0.8, leaf_a),
    ] {
        broad.part(
            Sphere::new(r).mesh().ico(1).unwrap(),
            Transform::from_translation(p).with_scale(Vec3::new(1.0, 0.82, 1.0)),
            c,
        );
    }
    // Conifer: three stacked cones
    let mut conifer = Kit::new();
    conifer.rod_y(0.16, 1.2, Vec3::new(0.0, 0.6, 0.0), bark);
    for (y, r, h) in [(1.8_f32, 1.4_f32, 2.0_f32), (2.9, 1.1, 1.8), (3.9, 0.75, 1.6)] {
        conifer.part(
            Cone { radius: r, height: h }.mesh().resolution(12),
            Transform::from_xyz(0.0, y, 0.0),
            leaf_c,
        );
    }
    // Coconut palm: leaning segmented trunk, drooping fronds, coconuts
    let mut palm = Kit::new();
    let mut top = Vec3::ZERO;
    for s in 0..7 {
        let y = s as f32 * 0.75;
        let lean = (s as f32 * 0.12).powi(2);
        let at = Vec3::new(lean, y + 0.375, 0.0);
        palm.part(
            Cylinder::new(0.19 - s as f32 * 0.01, 0.78).mesh().resolution(8),
            Transform::from_translation(at).with_rotation(Quat::from_rotation_z(-0.06 * s as f32)),
            if s % 2 == 0 { bark } else { Color::srgb(0.50, 0.40, 0.29) },
        );
        top = at + Vec3::Y * 0.375;
    }
    for f in 0..9 {
        let yaw = f as f32 / 9.0 * std::f32::consts::TAU;
        let rot = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(-0.55);
        palm.part(
            Cuboid::new(2.4, 0.04, 0.42),
            Transform::from_translation(top + rot * Vec3::new(1.1, 0.0, 0.0)).with_rotation(rot),
            if f % 2 == 0 { leaf_b } else { leaf_a },
        );
    }
    for c in 0..3 {
        let a = c as f32 * 2.1;
        palm.part(
            Sphere::new(0.13).mesh().uv(8, 6),
            Transform::from_translation(top + Vec3::new(a.cos() * 0.2, -0.2, a.sin() * 0.2)),
            Color::srgb(0.40, 0.32, 0.16),
        );
    }
    // Shrub: low cluster
    let mut shrub = Kit::new();
    for (p, r) in [(Vec3::new(0.0, 0.45, 0.0), 0.6), (Vec3::new(0.5, 0.35, 0.2), 0.42), (Vec3::new(-0.45, 0.38, -0.15), 0.45)] {
        shrub.part(
            Sphere::new(r).mesh().ico(1).unwrap(),
            Transform::from_translation(p).with_scale(Vec3::new(1.0, 0.8, 1.0)),
            leaf_a,
        );
    }

    let mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.88,
        ..default()
    });
    let kinds = [
        meshes.add(broad.build()),
        meshes.add(conifer.build()),
        meshes.add(palm.build()),
    ];
    let shrub = meshes.add(shrub.build());

    let tree_coords: Vec<(f32, f32)> = vec![
        (-68.0, 14.0), (-68.0, 24.0), (-68.0, 38.0), (-68.0, 50.0), (-68.0, 61.0),
        (68.0, 14.0), (68.0, 24.0), (68.0, 38.0), (68.0, 50.0), (68.0, 61.0),
        (-62.0, 61.5), (-50.0, 61.5), (-12.0, 61.5), (0.0, 61.5), (12.0, 61.5), (36.0, 61.5), (48.0, 61.5),
    ];
    for (idx, (tx, tz)) in tree_coords.into_iter().enumerate() {
        // Broadleaf along the access road verge, conifers alternating on the boulevards
        let kind = if tz > 61.2 || idx % 2 == 0 { 0 } else { 1 };
        let scale = 0.9 + (idx % 3) as f32 * 0.12;
        commands.spawn((
            Mesh3d(kinds[kind].clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(tx, 0.0, tz)
                .with_rotation(Quat::from_rotation_y(idx as f32 * 1.7))
                .with_scale(Vec3::splat(scale)),
        ));
    }
    // Palms around the control tower and HQ
    for (idx, (x, z)) in [(55.5_f32, -6.0_f32), (68.5, -6.0), (57.0, 36.0), (57.0, 42.0), (57.0, 48.0)]
        .into_iter()
        .enumerate()
    {
        commands.spawn((
            Mesh3d(kinds[2].clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(x, 0.0, z).with_rotation(Quat::from_rotation_y(idx as f32 * 2.3)),
        ));
    }
    // Shrubs between the boulevard trees
    for x in [-68.0_f32, 68.0] {
        for z in [9.5_f32, 19.0, 44.0, 55.5] {
            commands.spawn((
                Mesh3d(shrub.clone()),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(x, 0.0, z).with_rotation(Quat::from_rotation_y(z)),
            ));
        }
    }
    for x in [-56.0_f32, -6.0, 6.0, 30.0, 42.0, 54.0] {
        commands.spawn((
            Mesh3d(shrub.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(x, 0.0, 61.5).with_rotation(Quat::from_rotation_y(x)),
        ));
    }
}

fn spawn_quay_container_stacks(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    images: &mut ResMut<Assets<Image>>,
) {
    let container_mesh = meshes.add(crate::meshkit::container(4.8, 2.1, 2.1));
    let codes = crate::labels::container_codes(meshes, materials, images);
    let palette = [
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.02, 0.44, 0.70),
            perceptual_roughness: 0.42,
            metallic: 0.35,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.95, 0.97, 0.99),
            perceptual_roughness: 0.38,
            metallic: 0.25,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.14, 0.62, 0.86),
            perceptual_roughness: 0.42,
            metallic: 0.3,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.88, 0.38, 0.18),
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
        (-16.0, -2.0, 1, 2),
        (-21.5, -2.0, 2, 0),
        (19.5, -5.8, 2, 0),
        (25.0, -5.8, 3, 1),
        (30.5, -5.8, 2, 3),
        (36.0, -5.8, 2, 2),
        (19.5, -2.0, 1, 1),
        (25.0, -2.0, 2, 0),
    ];

    for (x, z, tiers, color_offset) in stacks {
        for t in 0..tiers {
            let mat = palette[(color_offset + t) % palette.len()].clone();
            let ent = commands
                .spawn((
                    Mesh3d(container_mesh.clone()),
                    MeshMaterial3d(mat),
                    Transform::from_xyz(x, 1.05 + (t as f32) * 2.12, z),
                ))
                .id();
            let code = &codes[(color_offset * 3 + t) % codes.len()];
            crate::labels::spawn_container_code(commands, code, ent, 4.8, 2.1, 2.1);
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
