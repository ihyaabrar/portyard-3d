use bevy::prelude::*;
use crate::environment::YardFloodLight;
use crate::simulation::SimTelemetry;

#[derive(Component)]
pub struct DockStatusBeacon;

pub fn spawn_warehouse(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let epoxy_floor_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.97, 0.99),
        perceptual_roughness: 0.32,
        metallic: 0.05,
        ..default()
    });
    let white_wall_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.97, 0.98, 1.0),
        perceptual_roughness: 0.52,
        ..default()
    });
    let rib_white_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.91, 0.94, 0.98),
        perceptual_roughness: 0.55,
        ..default()
    });
    let blue_steel_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.02, 0.41, 0.64),
        perceptual_roughness: 0.32,
        metallic: 0.65,
        ..default()
    });
    let light_blue_accent = materials.add(StandardMaterial {
        base_color: Color::srgb(0.22, 0.68, 0.93),
        perceptual_roughness: 0.35,
        metallic: 0.2,
        ..default()
    });
    let steel_dark = materials.add(StandardMaterial {
        base_color: Color::srgb(0.22, 0.27, 0.33),
        perceptual_roughness: 0.5,
        metallic: 0.65,
        ..default()
    });
    let glass_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.65, 0.86, 0.98, 0.65),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.08,
        metallic: 0.15,
        ..default()
    });

    // 1. Bright Epoxy Warehouse Floor (X = [-15.5, +15.5], Z = [7.5, 22.5])
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(31.0, 0.08, 15.0))),
        MeshMaterial3d(epoxy_floor_mat),
        Transform::from_xyz(0.0, 0.03, 15.0),
    ));

    // Center aisle blue guide lines & pedestrian safety stripes
    let guide_mesh = meshes.add(Cuboid::new(0.14, 0.015, 14.2));
    for x in [-2.6_f32, 2.6] {
        commands.spawn((
            Mesh3d(guide_mesh.clone()),
            MeshMaterial3d(light_blue_accent.clone()),
            Transform::from_xyz(x, 0.075, 15.0),
        ));
    }

    // 2. Corrugated Exterior Clean White Walls (South, West, East)
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(31.4, 7.6, 0.35))),
        MeshMaterial3d(white_wall_mat.clone()),
        Transform::from_xyz(0.0, 3.8, 22.5),
    ));
    // Vertical architectural cladding ribs on South wall
    let back_rib = meshes.add(Cuboid::new(0.16, 6.8, 0.44));
    for i in -12..=12 {
        commands.spawn((
            Mesh3d(back_rib.clone()),
            MeshMaterial3d(rib_white_mat.clone()),
            Transform::from_xyz(i as f32 * 1.25, 3.5, 22.5),
        ));
    }
    // Maritime blue fascia band + cornice along top of back wall
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(31.7, 0.90, 0.48))),
        MeshMaterial3d(blue_steel_mat.clone()),
        Transform::from_xyz(0.0, 7.25, 22.5),
    ));

    // West & East side walls (lower solid ribbed white + upper clerestory glass + mullion frames)
    let lower_side_wall = meshes.add(Cuboid::new(0.35, 4.6, 15.0));
    let upper_glass = meshes.add(Cuboid::new(0.16, 2.2, 14.2));
    let side_fascia = meshes.add(Cuboid::new(0.48, 0.90, 15.4));
    let side_rib = meshes.add(Cuboid::new(0.44, 4.4, 0.16));
    let mullion = meshes.add(Cuboid::new(0.24, 2.25, 0.12));
    for x in [-15.5_f32, 15.5] {
        commands.spawn((
            Mesh3d(lower_side_wall.clone()),
            MeshMaterial3d(white_wall_mat.clone()),
            Transform::from_xyz(x, 2.3, 15.0),
        ));
        commands.spawn((
            Mesh3d(upper_glass.clone()),
            MeshMaterial3d(glass_mat.clone()),
            Transform::from_xyz(x, 5.7, 15.0),
        ));
        commands.spawn((
            Mesh3d(side_fascia.clone()),
            MeshMaterial3d(blue_steel_mat.clone()),
            Transform::from_xyz(x, 7.25, 15.0),
        ));
        for j in 0..10 {
            let rz = 8.4 + j as f32 * 1.45;
            commands.spawn((
                Mesh3d(side_rib.clone()),
                MeshMaterial3d(rib_white_mat.clone()),
                Transform::from_xyz(x, 2.3, rz),
            ));
            commands.spawn((
                Mesh3d(mullion.clone()),
                MeshMaterial3d(blue_steel_mat.clone()),
                Transform::from_xyz(x, 5.7, rz),
            ));
        }
    }

    // 3. Structural Maritime Blue I-Beam Columns & Semi-Open Roof Trusses
    let column_mesh = meshes.add(Cuboid::new(0.48, 7.8, 0.48));
    let base_plate = meshes.add(Cuboid::new(0.75, 0.16, 0.75));
    for x in [-15.4_f32, -7.7, 0.0, 7.7, 15.4] {
        if x.abs() > 1.0 {
            commands.spawn((
                Mesh3d(column_mesh.clone()),
                MeshMaterial3d(blue_steel_mat.clone()),
                Transform::from_xyz(x, 3.9, 7.6),
            ));
            commands.spawn((
                Mesh3d(base_plate.clone()),
                MeshMaterial3d(steel_dark.clone()),
                Transform::from_xyz(x, 0.08, 7.6),
            ));
        }
        commands.spawn((
            Mesh3d(column_mesh.clone()),
            MeshMaterial3d(blue_steel_mat.clone()),
            Transform::from_xyz(x, 3.9, 22.25),
        ));
    }

    // Front header beam + white architectural canopy + tie-rods
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(31.7, 0.95, 0.55))),
        MeshMaterial3d(blue_steel_mat.clone()),
        Transform::from_xyz(0.0, 7.25, 7.6),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(22.0, 0.28, 2.3))),
        MeshMaterial3d(white_wall_mat.clone()),
        Transform::from_xyz(-1.5, 6.72, 6.55),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(22.1, 0.12, 0.14))),
        MeshMaterial3d(light_blue_accent.clone()),
        Transform::from_xyz(-1.5, 6.72, 5.42),
    ));

    // Semi-open roof steel trusses + HVAC rooftop exhaust units on back fascia
    let truss_z = meshes.add(Cuboid::new(0.28, 0.38, 15.0));
    for x in [-15.4_f32, -7.7, 0.0, 7.7, 15.4] {
        commands.spawn((
            Mesh3d(truss_z.clone()),
            MeshMaterial3d(blue_steel_mat.clone()),
            Transform::from_xyz(x, 7.60, 15.0),
        ));
    }
    let purlin_x = meshes.add(Cuboid::new(31.2, 0.18, 0.22));
    for z in [11.2_f32, 15.0, 18.8] {
        commands.spawn((
            Mesh3d(purlin_x.clone()),
            MeshMaterial3d(light_blue_accent.clone()),
            Transform::from_xyz(0.0, 7.72, z),
        ));
    }
    // Rooftop HVAC chiller units perched along rear parapet
    let hvac_mesh = meshes.add(Cuboid::new(2.2, 1.1, 1.4));
    for hx in [-10.0_f32, 0.0, 10.0] {
        commands.spawn((
            Mesh3d(hvac_mesh.clone()),
            MeshMaterial3d(white_wall_mat.clone()),
            Transform::from_xyz(hx, 8.2, 21.8),
        ));
    }

    // 4. Loading Bay Status Indicator Beacon on front canopy
    let beacon_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.10, 0.78, 0.35),
        emissive: LinearRgba::new(0.1, 2.2, 0.4, 1.0),
        ..default()
    });
    commands.spawn((
        DockStatusBeacon,
        Mesh3d(meshes.add(Cuboid::new(2.2, 0.34, 0.24))),
        MeshMaterial3d(beacon_mat),
        Transform::from_xyz(-1.5, 6.72, 5.38),
    ));

    // 5. Upgraded Dual-Lane Security Gatehouse & Truck Weighbridge (X = -36.0, Z = +2.5..+7.2)
    let barrier_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.4,
        ..default()
    });
    commands
        .spawn((
            // West of the west avenue (x -27..-21) and before the truck spawn point
            Transform::from_xyz(-36.0, 0.0, 6.8),
            Visibility::default(),
        ))
        .with_children(|gate| {
            // Booth body
            gate.spawn((
                Mesh3d(meshes.add(Cuboid::new(3.2, 2.8, 2.6))),
                MeshMaterial3d(white_wall_mat.clone()),
                Transform::from_xyz(0.0, 1.4, 0.0),
            ));
            // Cantilevered blue roof extending over road lane
            gate.spawn((
                Mesh3d(meshes.add(Cuboid::new(4.2, 0.36, 10.4))),
                MeshMaterial3d(blue_steel_mat.clone()),
                Transform::from_xyz(0.0, 4.4, -3.95),
            ));
            // Support pillar on far side of road
            gate.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.45, 4.4, 0.45))),
                MeshMaterial3d(white_wall_mat.clone()),
                // Behind the road kerb (z -0.82) rather than on it
                Transform::from_xyz(0.0, 2.2, -8.75),
            ));
            // Booth windows
            gate.spawn((
                Mesh3d(meshes.add(Cuboid::new(2.6, 1.05, 2.66))),
                MeshMaterial3d(glass_mat.clone()),
                Transform::from_xyz(0.0, 1.85, 0.0),
            ));
            // Steel truck weighbridge deck flush with road
            gate.spawn((
                Mesh3d(meshes.add(Cuboid::new(8.2, 0.09, 3.4))),
                MeshMaterial3d(steel_dark.clone()),
                Transform::from_xyz(0.0, 0.06, -4.3),
            ));
            // Raised red-white barrier arm
            gate.spawn((
                Mesh3d(meshes.add(barrier_arm_mesh())),
                MeshMaterial3d(barrier_mat),
                Transform::from_xyz(1.5, 2.4, -1.6)
                    .with_rotation(Quat::from_rotation_x(-0.22)),
            ));
        });

    spawn_warehouse_details(&mut commands, &mut meshes, &mut materials);
    {
        use crate::labels::{make_label, spawn_label, FACE_NEG_Z};
        let name = make_label(&mut meshes, &mut materials, &mut images, "WAREHOUSE A", Color::WHITE, 0.6);
        spawn_label(&mut commands, &name, Vec3::new(0.0, 7.25, 7.31), FACE_NEG_Z, None);
        for (i, x) in [-11.55_f32, -3.85, 3.85, 11.55].into_iter().enumerate() {
            let n = make_label(&mut meshes, &mut materials, &mut images, &(i + 1).to_string(), Color::srgb(0.08, 0.09, 0.10), 0.45);
            spawn_label(&mut commands, &n, Vec3::new(x, 7.25, 7.275), FACE_NEG_Z, None);
        }
    }

    // 6. Extended Yard Floodlight Poles (for Sunset & Night modes)
    let pole_mesh = meshes.add(Cylinder::new(0.15, 10.5));
    let head_mesh = meshes.add(Cuboid::new(1.1, 0.28, 0.6));
    let lamp_head_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.96, 0.98, 1.0),
        emissive: LinearRgba::new(0.6, 0.8, 1.0, 1.0),
        ..default()
    });

    let flood_positions = [
        Vec3::new(-32.0, 0.0, -2.5),
        Vec3::new(-12.0, 0.0, -2.5),
        Vec3::new(14.0, 0.0, -2.5),
        Vec3::new(34.0, 0.0, -2.5),
        Vec3::new(-15.0, 0.0, 7.2),
        Vec3::new(15.0, 0.0, 7.2),
        Vec3::new(-38.0, 0.0, 27.5),
        Vec3::new(38.0, 0.0, 27.5),
    ];

    for pos in flood_positions {
        commands
            .spawn((Transform::from_translation(pos), Visibility::default()))
            .with_children(|pole| {
                pole.spawn((
                    Mesh3d(pole_mesh.clone()),
                    MeshMaterial3d(blue_steel_mat.clone()),
                    Transform::from_xyz(0.0, 5.25, 0.0),
                ));
                pole.spawn((
                    Mesh3d(head_mesh.clone()),
                    MeshMaterial3d(lamp_head_mat.clone()),
                    Transform::from_xyz(0.0, 10.5, 0.25),
                ));
                pole.spawn((
                    YardFloodLight,
                    PointLight {
                        color: Color::srgb(0.92, 0.96, 1.0),
                        intensity: 0.0,
                        // 32m reaches the neighbouring pole without overflowing WebGL2 light clusters
                        range: 32.0,
                        shadow_maps_enabled: false,
                        ..default()
                    },
                    Transform::from_xyz(0.0, 10.1, 0.5),
                ));
            });
    }
}

/// Roll-up doors parked high in the four front bays, corner guard posts, fire cabinets,
/// a hatched pedestrian walkway and bay number plates.
fn spawn_warehouse_details(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
) {
    use crate::meshkit::Kit;
    let slat = Color::srgb(0.80, 0.84, 0.88);
    let slat_line = Color::srgb(0.62, 0.67, 0.72);
    let blue = Color::srgb(0.02, 0.41, 0.64);
    let yellow = Color::srgb(0.96, 0.78, 0.10);
    let black = Color::srgb(0.08, 0.09, 0.10);
    let red = Color::srgb(0.84, 0.14, 0.12);
    let white = Color::srgb(0.97, 0.98, 1.0);
    let mut k = Kit::new();
    let bays = [(-15.4_f32, -7.7_f32), (-7.7, 0.0), (0.0, 7.7), (7.7, 15.4)];
    for (x0, x1) in bays {
        let w = x1 - x0 - 0.55;
        let cx = (x0 + x1) * 0.5;
        // Coil housing under the header and the raised curtain with its slat lines
        k.bevel(Vec3::new(w, 0.55, 0.6), 0.08, Transform::from_xyz(cx, 6.45, 7.95), blue);
        k.cube(Vec3::new(w - 0.1, 1.0, 0.06), Vec3::new(cx, 5.7, 7.98), slat);
        for l in 0..6 {
            k.cube(Vec3::new(w - 0.1, 0.02, 0.07), Vec3::new(cx, 5.25 + l as f32 * 0.17, 7.98), slat_line);
        }
        k.cube(Vec3::new(w - 0.1, 0.08, 0.1), Vec3::new(cx, 5.2, 7.98), black);
        for gx in [x0 + 0.3, x1 - 0.3] {
            k.cube(Vec3::new(0.08, 6.1, 0.12), Vec3::new(gx, 3.05, 7.95), slat_line);
        }
        // Bay number plate: white square with a dark mark per bay index
        k.cube(Vec3::new(0.7, 0.7, 0.04), Vec3::new(cx, 7.25, 7.3), white);
    }
    // Guard posts at the outer front corners, striped yellow and black
    for x in [-15.1_f32, 15.1] {
        k.rod_y(0.13, 1.1, Vec3::new(x, 0.55, 7.0), yellow);
        for b in 0..2 {
            k.rod_y(0.135, 0.12, Vec3::new(x, 0.4 + b as f32 * 0.4, 7.0), black);
        }
        k.part(Sphere::new(0.13).mesh().uv(10, 6), Transform::from_xyz(x, 1.1, 7.0), yellow);
    }
    // Fire extinguisher cabinets on the back wall columns
    for x in [-7.7_f32, 7.7] {
        k.bevel(Vec3::new(0.5, 0.8, 0.22), 0.03, Transform::from_xyz(x, 1.4, 21.9), red);
        k.cube(Vec3::new(0.36, 0.5, 0.01), Vec3::new(x, 1.45, 21.785), white);
    }
    // Hatched pedestrian walkway along the back wall
    for z in [20.9_f32, 21.9] {
        k.cube(Vec3::new(29.0, 0.015, 0.1), Vec3::new(0.0, 0.08, z), yellow);
    }
    let mut x = -14.0;
    while x <= 14.0 {
        k.part(
            Cuboid::new(0.12, 0.015, 1.1),
            Transform::from_xyz(x, 0.078, 21.4).with_rotation(Quat::from_rotation_y(0.6)),
            yellow,
        );
        x += 0.9;
    }
    commands.spawn((
        bevy::light::NotShadowCaster,
        Mesh3d(meshes.add(k.build())),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: 0.5,
            metallic: 0.3,
            ..default()
        })),
    ));
}

/// Red and white striped barrier arm.
fn barrier_arm_mesh() -> Mesh {
    use crate::meshkit::Kit;
    let mut k = Kit::new();
    for s in 0..8 {
        let color = if s % 2 == 0 { Color::srgb(0.86, 0.18, 0.16) } else { Color::srgb(0.97, 0.98, 1.0) };
        k.cube(Vec3::new(0.12, 0.4, 0.12), Vec3::new(0.0, -1.4 + s as f32 * 0.4, 0.0), color);
    }
    k.build()
}

pub fn update_dock_status_light(
    telemetry: Res<SimTelemetry>,
    beacon_q: Query<&MeshMaterial3d<StandardMaterial>, With<DockStatusBeacon>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut last_loaded: Local<Option<bool>>,
) {
    // Telemetry changes every frame (sim clock), so only touch the material on a state flip;
    // get_mut re-uploads it to the GPU.
    let loaded = telemetry.pallets_on_truck > 0;
    if *last_loaded == Some(loaded) {
        return;
    }
    let Ok(mat_handle) = beacon_q.single() else {
        return;
    };
    *last_loaded = Some(loaded);
    let Some(mut mat) = materials.get_mut(&mat_handle.0) else {
        return;
    };
    if loaded {
        mat.base_color = Color::srgb(0.05, 0.65, 0.95);
        mat.emissive = LinearRgba::new(0.15, 1.6, 2.8, 1.0);
    } else {
        mat.base_color = Color::srgb(0.12, 0.78, 0.38);
        mat.emissive = LinearRgba::new(0.15, 2.2, 0.5, 1.0);
    }
}
