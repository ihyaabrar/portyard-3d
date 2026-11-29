use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;
use crate::simulation::{SimConfig, SimTelemetry};
use crate::vehicles::VehicleTag;

pub const MAIN_TRACK_Z: f32 = 81.2;
pub const SIDING_TRACK_Z: f32 = 87.2;
/// RMG-01 leg lines relative to its root at z 75: north legs stand on the verge past the
/// access road (z 64.6), south legs in the gap between the main track and the siding.
const RMG_LEG_N: f32 = -10.4;
const RMG_LEG_S: f32 = 8.6;

#[derive(Component)]
pub struct RmgCrane {
    pub trolley_z: f32,
    pub hoist_y: f32,
    pub phase: u8,
    pub carrying: bool,
    pub pause_timer: f32,
    pub trolley_entity: Entity,
    pub spreader_entity: Entity,
    pub cable_entities: Vec<Entity>,
    pub payload_entity: Entity,
}

#[derive(Component)]
pub struct RailSignalLight;

pub fn spawn_rail_station_and_oil_terminal(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let rail_steel = materials.add(StandardMaterial {
        base_color: Color::srgb(0.76, 0.80, 0.85),
        metallic: 0.90,
        perceptual_roughness: 0.22,
        ..default()
    });
    let white_clean = materials.add(StandardMaterial {
        base_color: Color::srgb(0.97, 0.98, 1.0),
        perceptual_roughness: 0.40,
        ..default()
    });
    let maritime_blue = materials.add(StandardMaterial {
        base_color: Color::srgb(0.02, 0.41, 0.65),
        perceptual_roughness: 0.32,
        metallic: 0.52,
        ..default()
    });
    let sky_blue = materials.add(StandardMaterial {
        base_color: Color::srgb(0.16, 0.64, 0.89),
        perceptual_roughness: 0.34,
        ..default()
    });
    let safety_amber = materials.add(StandardMaterial {
        base_color: Color::srgb(0.96, 0.66, 0.10),
        perceptual_roughness: 0.40,
        ..default()
    });
    let dark_steel = materials.add(StandardMaterial {
        base_color: Color::srgb(0.18, 0.22, 0.27),
        metallic: 0.65,
        perceptual_roughness: 0.45,
        ..default()
    });
    let oil_drum_blue = materials.add(StandardMaterial {
        base_color: Color::srgb(0.04, 0.38, 0.68),
        metallic: 0.62,
        perceptual_roughness: 0.30,
        ..default()
    });
    let oil_drum_amber = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.55, 0.08),
        metallic: 0.55,
        perceptual_roughness: 0.34,
        ..default()
    });
    let oil_drum_red = materials.add(StandardMaterial {
        base_color: Color::srgb(0.80, 0.18, 0.16),
        metallic: 0.55,
        perceptual_roughness: 0.34,
        ..default()
    });

    // =========================================================================
    // 1. DUAL FREIGHT RAILWAY TRACKS (260m East-West, Z = 81.2 & Z = 87.2)
    // =========================================================================
    // Each track: sloped ballast bed, concrete sleepers with base plates and clips,
    // flat-bottom rails (foot, web, head). One shared mesh per track.
    let track_mesh = {
        use crate::meshkit::Kit;
        let ballast = Color::srgb(0.56, 0.59, 0.63);
        let sleeper = Color::srgb(0.70, 0.71, 0.70);
        let plate = Color::srgb(0.30, 0.31, 0.32);
        let rust = Color::srgb(0.42, 0.34, 0.28);
        let head = Color::srgb(0.80, 0.83, 0.87);
        let mut k = Kit::new();
        k.bevel(Vec3::new(260.0, 0.34, 4.6), 0.28, Transform::from_xyz(0.0, 0.02, 0.0), ballast);
        for i in -58..=58 {
            let x = i as f32 * 2.2;
            k.cube(Vec3::new(0.28, 0.12, 2.6), Vec3::new(x, 0.19, 0.0), sleeper);
            for rz in [-0.78_f32, 0.78] {
                k.cube(Vec3::new(0.26, 0.02, 0.36), Vec3::new(x, 0.25, rz), plate);
            }
        }
        for rz in [-0.78_f32, 0.78] {
            k.cube(Vec3::new(260.0, 0.02, 0.15), Vec3::new(0.0, 0.27, rz), rust);
            k.cube(Vec3::new(260.0, 0.02, 0.03), Vec3::new(0.0, 0.29, rz), rust);
            k.cube(Vec3::new(260.0, 0.035, 0.075), Vec3::new(0.0, 0.3175, rz), head);
        }
        meshes.add(k.build())
    };
    let track_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.8,
        metallic: 0.25,
        ..default()
    });
    for track_z in [MAIN_TRACK_Z, SIDING_TRACK_Z] {
        commands.spawn((
            bevy::light::NotShadowCaster,
            Mesh3d(track_mesh.clone()),
            MeshMaterial3d(track_mat.clone()),
            Transform::from_xyz(0.0, 0.0, track_z),
        ));
    }
    // Buffer stops closing both ends of the siding
    {
        use crate::meshkit::Kit;
        let red = Color::srgb(0.82, 0.16, 0.14);
        let white = Color::srgb(0.97, 0.98, 1.0);
        let dark = Color::srgb(0.18, 0.22, 0.27);
        let mut k = Kit::new();
        for (x, dir) in [(-127.5_f32, 1.0_f32), (127.5, -1.0)] {
            k.bevel(Vec3::new(0.6, 1.1, 2.6), 0.06, Transform::from_xyz(x, 0.85, 0.0), red);
            for b in 0..3 {
                k.cube(Vec3::new(0.62, 0.14, 2.62), Vec3::new(x, 0.5 + b as f32 * 0.32, 0.0), white);
            }
            for rz in [-0.78_f32, 0.78] {
                k.part(
                    Cuboid::new(1.8, 0.12, 0.12),
                    Transform::from_xyz(x - dir * 0.9, 0.6, rz).with_rotation(Quat::from_rotation_z(dir * 0.45)),
                    dark,
                );
                k.rod_x(0.2, 0.4, Vec3::new(x + dir * 0.5, 0.95, rz), dark);
                k.rod_x(0.26, 0.06, Vec3::new(x + dir * 0.72, 0.95, rz), Color::srgb(0.95, 0.70, 0.1));
            }
        }
        commands.spawn((
            Mesh3d(meshes.add(k.build())),
            MeshMaterial3d(track_mat),
            Transform::from_xyz(0.0, 0.0, SIDING_TRACK_Z),
        ));
    }

    // =========================================================================
    // 2. INTERMODAL RAIL CARGO STATION PLATFORM & CANOPY (X = -36..+36, Z = 74.5)
    // =========================================================================
    commands
        .spawn((Transform::from_xyz(0.0, 0.0, 74.8), Visibility::default()))
        .with_children(|st| {
            // Raised concrete loading platform
            st.spawn((
                Mesh3d(meshes.add(Cuboid::new(72.0, 0.85, 6.2))),
                MeshMaterial3d(white_clean.clone()),
                Transform::from_xyz(0.0, 0.42, 0.0),
            ));
            // Safety yellow platform edge strip facing tracks
            st.spawn((
                Mesh3d(meshes.add(Cuboid::new(72.1, 0.12, 0.24))),
                MeshMaterial3d(safety_amber.clone()),
                Transform::from_xyz(0.0, 0.86, 2.98),
            ));
            // Station control office on East end of platform
            st.spawn((
                Mesh3d(meshes.add(Cuboid::new(11.0, 4.4, 5.2))),
                MeshMaterial3d(white_clean.clone()),
                Transform::from_xyz(28.0, 3.0, -0.2),
            ));
            st.spawn((
                Mesh3d(meshes.add(Cuboid::new(11.2, 0.7, 5.4))),
                MeshMaterial3d(maritime_blue.clone()),
                Transform::from_xyz(28.0, 5.2, -0.2),
            ));
            // Station canopy pillars & clean white-blue roof over West/Center platform
            let pillar = meshes.add(Cuboid::new(0.36, 5.4, 0.36));
            for px in [-30.0_f32, -18.0, -6.0, 6.0, 18.0] {
                st.spawn((
                    Mesh3d(pillar.clone()),
                    MeshMaterial3d(maritime_blue.clone()),
                    Transform::from_xyz(px, 3.4, -1.6),
                ));
            }
            st.spawn((
                Mesh3d(meshes.add(Cuboid::new(56.0, 0.32, 5.8))),
                MeshMaterial3d(white_clean.clone()),
                Transform::from_xyz(-6.0, 6.1, -0.4),
            ));
            st.spawn((
                Mesh3d(meshes.add(Cuboid::new(56.2, 0.24, 0.35))),
                MeshMaterial3d(sky_blue.clone()),
                Transform::from_xyz(-6.0, 6.12, 2.48),
            ));

            // Railway Signal Gantry Posts at West & East ends
            let sig_pole = meshes.add(Cylinder::new(0.14, 6.2));
            let sig_green = materials.add(StandardMaterial {
                base_color: Color::srgb(0.12, 0.88, 0.36),
                emissive: LinearRgba::new(0.15, 2.4, 0.45, 1.0),
                ..default()
            });
            for sx in [-39.0_f32, 39.0] {
                st.spawn((
                    Mesh3d(sig_pole.clone()),
                    MeshMaterial3d(dark_steel.clone()),
                    Transform::from_xyz(sx, 3.1, 3.6),
                ));
                st.spawn((
                    RailSignalLight,
                    Mesh3d(meshes.add(Sphere::new(0.28))),
                    MeshMaterial3d(sig_green.clone()),
                    Transform::from_xyz(sx, 5.8, 3.6),
                ));
            }
        });

    // =========================================================================
    // 3. RAIL-MOUNTED GANTRY CRANE (RMG-01) SPANNING TRUCK LANE & RAIL TRACK
    // =========================================================================
    let rmg_trolley = commands
        .spawn((
            Transform::from_xyz(0.0, 10.2, 0.0),
            Visibility::default(),
        ))
        .with_children(|t| {
            t.spawn((
                Mesh3d(meshes.add(Cuboid::new(3.8, 0.5, 2.1))),
                MeshMaterial3d(white_clean.clone()),
            ));
        })
        .id();

    let cable_mesh = meshes.add(Cylinder::new(0.04, 1.0));
    let mut cable_entities = Vec::with_capacity(4);
    for cx in [-1.2_f32, 1.2] {
        for cz in [-0.6_f32, 0.6] {
            let c = commands
                .spawn((
                    Mesh3d(cable_mesh.clone()),
                    MeshMaterial3d(dark_steel.clone()),
                    Transform::from_xyz(cx, -1.2, cz).with_scale(Vec3::new(1.0, 2.4, 1.0)),
                    ChildOf(rmg_trolley),
                ))
                .id();
            cable_entities.push(c);
        }
    }

    let rmg_spreader = commands
        .spawn((
            Transform::from_xyz(0.0, -2.4, 0.0),
            Visibility::default(),
            ChildOf(rmg_trolley),
        ))
        .with_children(|sp| {
            sp.spawn((
                Mesh3d(meshes.add(Cuboid::new(4.2, 0.30, 2.0))),
                MeshMaterial3d(safety_amber.clone()),
            ));
        })
        .id();

    let rmg_payload = commands
        .spawn((
            Mesh3d(meshes.add(Cuboid::new(4.0, 1.85, 1.95))),
            MeshMaterial3d(sky_blue.clone()),
            Transform::from_xyz(0.0, -1.08, 0.0),
            Visibility::Hidden,
            ChildOf(rmg_spreader),
        ))
        .id();

    let rmg_root = commands
        .spawn((
            RmgCrane {
                trolley_z: -5.5,
                hoist_y: -2.2,
                phase: 0,
                carrying: false,
                pause_timer: 0.0,
                trolley_entity: rmg_trolley,
                spreader_entity: rmg_spreader,
                cable_entities,
                payload_entity: rmg_payload,
            },
            VehicleTag {
                id: "RMG-01".into(),
            },
            Transform::from_xyz(4.0, 0.0, 75.0),
            Visibility::default(),
        ))
        .with_children(|g| {
            // 4 legs spanning Truck Lane (local Z = -8.5) to Rail Track (local Z = +8.5)
            let leg_m = meshes.add(Cuboid::new(0.50, 10.8, 0.50));
            for lx in [-2.6_f32, 2.6] {
                for lz in [RMG_LEG_N, RMG_LEG_S] {
                    g.spawn((
                        Mesh3d(leg_m.clone()),
                        MeshMaterial3d(white_clean.clone()),
                        Transform::from_xyz(lx, 5.4, lz),
                    ));
                }
                g.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.55, 0.80, RMG_LEG_S - RMG_LEG_N + 0.4))),
                    MeshMaterial3d(maritime_blue.clone()),
                    Transform::from_xyz(lx, 10.8, (RMG_LEG_N + RMG_LEG_S) * 0.5),
                ));
            }
            for lz in [RMG_LEG_N, RMG_LEG_S] {
                g.spawn((
                    Mesh3d(meshes.add(Cuboid::new(5.8, 0.55, 0.55))),
                    MeshMaterial3d(maritime_blue.clone()),
                    Transform::from_xyz(0.0, 10.8, lz),
                ));
            }
        })
        .id();

    commands.entity(rmg_trolley).insert(ChildOf(rmg_root));

    // =========================================================================
    // 4. DEDICATED OIL DRUM & LIQUID BULK TERMINAL (Distinct from Containers!)
    //    Bund west of the west avenue (x -44.5..-28.5) so traffic never drives through it; the
    //    pipeline runs up the avenue verge and crosses to the rail loading arm at x -23.5
    // =========================================================================
    commands
        .spawn((Transform::from_xyz(-36.5, 0.0, 58.6), Visibility::default()))
        .with_children(|oil| {
            // Concrete containment bund with safety amber rim
            oil.spawn((
                Mesh3d(meshes.add(Cuboid::new(16.0, 0.18, 9.5))),
                MeshMaterial3d(white_clean.clone()),
                Transform::from_xyz(0.0, 0.09, 0.0),
            ));
            oil.spawn((
                Mesh3d(meshes.add(Cuboid::new(16.2, 0.24, 0.20))),
                MeshMaterial3d(safety_amber.clone()),
                Transform::from_xyz(0.0, 0.15, -4.75),
            ));
            oil.spawn((
                Mesh3d(meshes.add(Cuboid::new(16.2, 0.24, 0.20))),
                MeshMaterial3d(safety_amber.clone()),
                Transform::from_xyz(0.0, 0.15, 4.75),
            ));

            // Clusters of Distinct Metallic 200L Oil Drums (Blue, Amber, Red with silver ribs!)
            let drum_mesh = meshes.add(Cylinder::new(0.32, 0.96));
            let drum_mats = [oil_drum_blue, oil_drum_amber, oil_drum_red];
            for (group, mat) in drum_mats.iter().enumerate() {
                let gx = -5.0 + (group as f32) * 5.0;
                let mat = mat.clone();
                for row in 0..3 {
                    for col in 0..4 {
                        let dx = gx + (col as f32 - 1.5) * 0.76;
                        let dz = (row as f32 - 1.0) * 0.78;
                        oil.spawn((
                            Mesh3d(drum_mesh.clone()),
                            MeshMaterial3d(mat.clone()),
                            Transform::from_xyz(dx, 0.66, dz),
                        ));
                    }
                }
            }

            // Overhead pipeline up the verge (world x -28.2) over the access road, then across
            // to the tank-car loading arm at world (-23.5, 75.5)
            oil.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.24, 15.4))),
                MeshMaterial3d(rail_steel.clone()),
                Transform::from_xyz(8.3, 3.8, 7.7).with_rotation(Quat::from_rotation_x(FRAC_PI_2)),
            ));
            oil.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.24, 4.9))),
                MeshMaterial3d(rail_steel.clone()),
                Transform::from_xyz(10.65, 3.8, 15.4).with_rotation(Quat::from_rotation_z(FRAC_PI_2)),
            ));
            for z in [5.2_f32, 15.4] {
                oil.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.3, 3.8, 0.3))),
                    MeshMaterial3d(maritime_blue.clone()),
                    Transform::from_xyz(8.3, 1.9, z),
                ));
            }
            oil.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.45, 4.8, 0.45))),
                MeshMaterial3d(maritime_blue.clone()),
                Transform::from_xyz(13.0, 2.4, 16.9),
            ));
            oil.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.18, 4.6))),
                MeshMaterial3d(safety_amber),
                Transform::from_xyz(13.0, 4.4, 19.2).with_rotation(Quat::from_rotation_x(FRAC_PI_2)),
            ));
        });
}

pub fn animate_rmg_crane(
    time: Res<Time>,
    config: Res<SimConfig>,
    mut telemetry: ResMut<SimTelemetry>,
    mut crane_q: Query<&mut RmgCrane>,
    mut tf_q: Query<&mut Transform>,
    mut vis_q: Query<&mut Visibility>,
) {
    if config.paused {
        return;
    }
    let dt = time.delta_secs();
    let Ok(mut rmg) = crane_q.single_mut() else {
        return;
    };

    if rmg.pause_timer > 0.0 {
        rmg.pause_timer -= dt;
        return;
    }

    const TRUCK_Z: f32 = -6.2; // Over truck/platform side
    const TRAIN_Z: f32 = 6.2;  // Over main freight rail track
    const HIGH_Y: f32 = -2.0;
    const LOW_Y: f32 = -6.8;

    let status = match rmg.phase {
        0 => {
            let d = TRUCK_Z - rmg.trolley_z;
            if d.abs() < 0.06 {
                rmg.trolley_z = TRUCK_Z;
                rmg.phase = 1;
            } else {
                rmg.trolley_z += d.signum() * (3.0 * dt).min(d.abs());
            }
            "Trolley -> Truck Lane"
        }
        1 => {
            let d = LOW_Y - rmg.hoist_y;
            if d.abs() < 0.06 {
                rmg.hoist_y = LOW_Y;
                rmg.carrying = true;
                rmg.pause_timer = 0.4;
                rmg.phase = 2;
            } else {
                rmg.hoist_y += d.signum() * (2.6 * dt).min(d.abs());
            }
            "Picking Rail Cargo"
        }
        2 => {
            let d = HIGH_Y - rmg.hoist_y;
            if d.abs() < 0.06 {
                rmg.hoist_y = HIGH_Y;
                rmg.phase = 3;
            } else {
                rmg.hoist_y += d.signum() * (2.6 * dt).min(d.abs());
            }
            "Hoisting to Rail Track"
        }
        3 => {
            let d = TRAIN_Z - rmg.trolley_z;
            if d.abs() < 0.06 {
                rmg.trolley_z = TRAIN_Z;
                rmg.phase = 4;
            } else {
                rmg.trolley_z += d.signum() * (3.0 * dt).min(d.abs());
            }
            "Trolley -> Freight Train"
        }
        4 => {
            let d = LOW_Y - rmg.hoist_y;
            if d.abs() < 0.06 {
                rmg.hoist_y = LOW_Y;
                rmg.carrying = false;
                rmg.pause_timer = 0.4;
                rmg.phase = 5;
            } else {
                rmg.hoist_y += d.signum() * (2.6 * dt).min(d.abs());
            }
            "Loading Freight Flatcar"
        }
        _ => {
            let d = HIGH_Y - rmg.hoist_y;
            if d.abs() < 0.06 {
                rmg.hoist_y = HIGH_Y;
                rmg.phase = 0;
            } else {
                rmg.hoist_y += d.signum() * (2.6 * dt).min(d.abs());
            }
            "Returning to Platform"
        }
    };

    if let Ok(mut tf) = tf_q.get_mut(rmg.trolley_entity) {
        tf.translation.z = rmg.trolley_z;
    }
    if let Ok(mut tf) = tf_q.get_mut(rmg.spreader_entity) {
        tf.translation.y = rmg.hoist_y;
    }
    let len = rmg.hoist_y.abs().max(0.2);
    for &c in &rmg.cable_entities {
        if let Ok(mut tf) = tf_q.get_mut(c) {
            tf.translation.y = -len * 0.5;
            tf.scale.y = len;
        }
    }
    if let Ok(mut vis) = vis_q.get_mut(rmg.payload_entity) {
        *vis = if rmg.carrying {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    telemetry.rmg_status = status.into();
}
