use bevy::prelude::*;
use crate::manifest::{CargoCategory, ManifestRegistry};
use crate::simulation::{SimConfig, SimTelemetry};
use crate::vehicles::VehicleTag;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CranePhase {
    MoveTrolleyToShip,
    LowerOverShip,
    LiftFromShip,
    MoveTrolleyToQuay,
    LowerToQuay,
    LiftEmptyFromQuay,
}

impl CranePhase {
    pub fn label(self) -> &'static str {
        match self {
            Self::MoveTrolleyToShip => "Trolley -> Ship",
            Self::LowerOverShip => "Grabbing Container",
            Self::LiftFromShip => "Hoisting Container",
            Self::MoveTrolleyToQuay => "Trolley -> Quay Yard",
            Self::LowerToQuay => "Placing on Quay",
            Self::LiftEmptyFromQuay => "Returning to Ship",
        }
    }
}

#[derive(Component)]
pub struct StsCrane {
    pub index: usize,
    pub code: String,
    pub phase: CranePhase,
    pub trolley_z: f32,
    pub hoist_y: f32,
    pub carrying: bool,
    pub pause_timer: f32,
    pub trolley_entity: Entity,
    pub spreader_entity: Entity,
    pub cable_entities: Vec<Entity>,
    pub payload_entity: Entity,
}

pub fn spawn_sts_crane(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let codes = crate::labels::container_codes(&mut meshes, &mut materials, &mut images);
    // Primary STS Crane (STS-01) working mid ship bays
    spawn_detailed_sts_crane(
        &mut commands,
        &mut meshes,
        &mut materials,
        0,
        "STS-01",
        -0.8,
        CranePhase::MoveTrolleyToShip,
        -2.0,
        -2.5,
        false,
        &codes[0],
    );
    // Secondary STS Crane (STS-02) working forward ship bays with offset phase!
    spawn_detailed_sts_crane(
        &mut commands,
        &mut meshes,
        &mut materials,
        1,
        "STS-02",
        10.6,
        CranePhase::MoveTrolleyToQuay,
        -8.2,
        -2.2,
        true,
        &codes[3],
    );
}

#[allow(clippy::too_many_arguments)]
fn spawn_detailed_sts_crane(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    index: usize,
    code: &str,
    x_pos: f32,
    initial_phase: CranePhase,
    initial_trolley_z: f32,
    initial_hoist_y: f32,
    initial_carrying: bool,
    payload_code: &crate::labels::LabelArt,
) {
    // Vertex-coloured kit meshes for frame, trolley and spreader
    let paint = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.36,
        metallic: 0.35,
        ..default()
    });
    let cable_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.18, 0.22, 0.26),
        metallic: 0.85,
        perceptual_roughness: 0.28,
        ..default()
    });
    let glass_cab = materials.add(StandardMaterial {
        base_color: Color::srgb(0.10, 0.24, 0.38),
        perceptual_roughness: 0.08,
        metallic: 0.5,
        ..default()
    });
    let active_container_mat = materials.add(StandardMaterial {
        base_color: if index == 0 {
            Color::srgb(0.05, 0.56, 0.84)
        } else {
            Color::srgb(0.89, 0.40, 0.16)
        },
        perceptual_roughness: 0.40,
        metallic: 0.32,
        ..default()
    });

    // Spawn moving sub-assemblies first to store direct entity handles
    let trolley_entity = commands
        .spawn((
            Transform::from_xyz(0.0, 12.35, initial_trolley_z),
            Visibility::default(),
        ))
        .with_children(|trolley| {
            trolley.spawn((Mesh3d(meshes.add(sts_trolley_mesh())), MeshMaterial3d(paint.clone())));
            trolley.spawn((Mesh3d(meshes.add(sts_cab_glass_mesh())), MeshMaterial3d(glass_cab)));
        })
        .id();

    let cable_mesh = meshes.add(Cylinder::new(0.045, 1.0));
    let mut cable_entities = Vec::with_capacity(4);
    for cx in [-1.5_f32, 1.5] {
        for cz in [-0.7_f32, 0.7] {
            let c_ent = commands
                .spawn((
                    Mesh3d(cable_mesh.clone()),
                    MeshMaterial3d(cable_mat.clone()),
                    Transform::from_xyz(cx, initial_hoist_y * 0.5, cz)
                        .with_scale(Vec3::new(1.0, initial_hoist_y.abs(), 1.0)),
                    ChildOf(trolley_entity),
                ))
                .id();
            cable_entities.push(c_ent);
        }
    }

    let spreader_entity = commands
        .spawn((
            Transform::from_xyz(0.0, initial_hoist_y, 0.0),
            Visibility::default(),
            ChildOf(trolley_entity),
        ))
        .with_children(|sp| {
            sp.spawn((Mesh3d(meshes.add(sts_spreader_mesh())), MeshMaterial3d(paint.clone())));
        })
        .id();

    let payload_entity = commands
        .spawn((
            Mesh3d(meshes.add(crate::meshkit::container(4.4, 1.95, 2.1))),
            MeshMaterial3d(active_container_mat),
            Transform::from_xyz(0.0, -1.14, 0.0),
            if initial_carrying {
                Visibility::Visible
            } else {
                Visibility::Hidden
            },
            ChildOf(spreader_entity),
        ))
        .id();
    crate::labels::spawn_container_code(commands, payload_code, payload_entity, 4.4, 1.95, 2.1);

    let crane_root = commands
        .spawn((
            StsCrane {
                index,
                code: code.into(),
                phase: initial_phase,
                trolley_z: initial_trolley_z,
                hoist_y: initial_hoist_y,
                carrying: initial_carrying,
                pause_timer: 0.0,
                trolley_entity,
                spreader_entity,
                cable_entities,
                payload_entity,
            },
            VehicleTag { id: code.into() },
            Transform::from_xyz(x_pos, 0.0, -6.0),
            Visibility::default(),
        ))
        .with_children(|crane| {
            crane.spawn((Mesh3d(meshes.add(sts_frame_mesh())), MeshMaterial3d(paint)));
        })
        .id();

    commands.entity(trolley_entity).insert(ChildOf(crane_root));
}

const CRANE_WHITE: Color = Color::srgb(0.97, 0.98, 1.0);
const CRANE_BLUE: Color = Color::srgb(0.02, 0.41, 0.65);
const CRANE_SKY: Color = Color::srgb(0.18, 0.65, 0.90);
const CRANE_DARK: Color = Color::srgb(0.18, 0.22, 0.26);
const CRANE_AMBER: Color = Color::srgb(0.96, 0.65, 0.10);

/// Static STS structure: portal legs with knee braces, rail bogies, sill and portal beams,
/// A-frame with forestays and backstays, twin boom girders with walkways and handrails,
/// machinery house, cable reel and an access ladder.
fn sts_frame_mesh() -> Mesh {
    use crate::meshkit::Kit;
    let mut k = Kit::new();
    let at = Transform::from_xyz;
    for lx in [-2.8_f32, 2.8] {
        for lz in [-2.6_f32, 2.6] {
            k.bevel(Vec3::new(0.58, 13.0, 0.58), 0.06, at(lx, 6.5, lz), CRANE_WHITE);
            // Equaliser bogie with two rail wheels running along X
            k.bevel(Vec3::new(1.7, 0.42, 0.66), 0.05, at(lx, 0.42, lz), CRANE_DARK);
            for dx in [-0.5_f32, 0.5] {
                k.rod_z(0.26, 0.24, Vec3::new(lx + dx, 0.26, lz), Color::srgb(0.45, 0.48, 0.52));
            }
            k.cube(Vec3::new(0.24, 0.3, 0.3), Vec3::new(lx + 0.98 * lx.signum(), 0.42, lz), CRANE_AMBER);
            // Knee braces into the portal beam
            for dz in [-1.0_f32, 1.0] {
                if dz * lz > 0.0 {
                    continue;
                }
                k.part(
                    Cuboid::new(0.2, 1.6, 0.2),
                    at(lx, 4.6, lz + dz * 0.5).with_rotation(Quat::from_rotation_x(-dz * 0.7)),
                    CRANE_BLUE,
                );
            }
        }
        k.bevel(Vec3::new(0.72, 0.65, 6.4), 0.05, at(lx, 0.58, 0.0), CRANE_BLUE);
        k.part(
            Cuboid::new(0.26, 7.2, 0.26),
            at(lx, 8.6, 0.0).with_rotation(Quat::from_rotation_x(0.52)),
            CRANE_SKY,
        );
    }
    for lz in [-2.6_f32, 2.6] {
        k.bevel(Vec3::new(6.2, 0.55, 0.55), 0.05, at(0.0, 5.4, lz), CRANE_BLUE);
        k.bevel(Vec3::new(6.2, 0.70, 0.65), 0.05, at(0.0, 12.6, lz), CRANE_BLUE);
    }
    // A-frame legs and stays
    for ax in [-2.2_f32, 2.2] {
        for (dz, rot) in [(-1.2_f32, 0.18_f32), (1.2, -0.18)] {
            k.part(
                Cuboid::new(0.45, 7.6, 0.45),
                at(ax, 16.4, dz).with_rotation(Quat::from_rotation_x(rot)),
                CRANE_WHITE,
            );
        }
        k.part(
            Cylinder::new(0.08, 15.2).mesh().resolution(8),
            at(ax, 16.5, -7.2).with_rotation(Quat::from_rotation_x(1.06)),
            CRANE_DARK,
        );
        k.part(
            Cylinder::new(0.08, 10.6).mesh().resolution(8),
            at(ax, 16.5, 4.4).with_rotation(Quat::from_rotation_x(-0.82)),
            CRANE_DARK,
        );
    }
    k.bevel(Vec3::new(5.2, 0.65, 1.2), 0.06, at(0.0, 20.1, 0.0), CRANE_BLUE);
    // Boom girders, trolley rails underneath, walkways with handrails on top, boom tip
    for bx in [-2.1_f32, 2.1] {
        k.bevel(Vec3::new(0.52, 0.90, 23.5), 0.05, at(bx, 13.0, -4.2), CRANE_BLUE);
        k.cube(Vec3::new(0.12, 0.10, 23.5), Vec3::new(bx * 0.93, 12.5, -4.2), CRANE_DARK);
        k.cube(Vec3::new(0.7, 0.04, 23.0), Vec3::new(bx * 1.2, 13.47, -4.2), Color::srgb(0.55, 0.60, 0.66));
        let rail_x = bx * 1.2 + 0.32 * bx.signum();
        k.cube(Vec3::new(0.04, 0.04, 23.0), Vec3::new(rail_x, 14.5, -4.2), CRANE_AMBER);
        k.cube(Vec3::new(0.03, 0.03, 23.0), Vec3::new(rail_x, 14.0, -4.2), CRANE_AMBER);
        for p in 0..16 {
            k.cube(Vec3::new(0.04, 1.0, 0.04), Vec3::new(rail_x, 13.98, -15.5 + p as f32 * 1.5), CRANE_AMBER);
        }
    }
    k.bevel(Vec3::new(4.8, 1.1, 0.6), 0.06, at(0.0, 13.0, -16.0), CRANE_BLUE);
    // Machinery house with louvres, door and roof units
    k.bevel(Vec3::new(4.8, 2.0, 4.4), 0.08, at(0.0, 14.3, 1.2), CRANE_WHITE);
    k.cube(Vec3::new(4.92, 0.45, 3.8), Vec3::new(0.0, 14.8, 1.2), CRANE_SKY);
    for side in [-1.0_f32, 1.0] {
        for l in 0..4 {
            k.cube(Vec3::new(0.02, 0.06, 1.1), Vec3::new(side * 2.41, 13.6 + l as f32 * 0.12, 2.3), CRANE_DARK);
        }
    }
    k.cube(Vec3::new(0.8, 1.5, 0.03), Vec3::new(1.2, 14.05, 3.41), Color::srgb(0.85, 0.88, 0.92));
    for x in [-1.3_f32, 1.0] {
        k.bevel(Vec3::new(0.9, 0.45, 0.9), 0.05, at(x, 15.55, 1.6), Color::srgb(0.85, 0.88, 0.92));
    }
    // Cable reel on the landside sill
    k.rod_z(1.15, 0.36, Vec3::new(-2.8, 1.75, 3.35), CRANE_BLUE);
    k.rod_z(0.3, 0.5, Vec3::new(-2.8, 1.75, 3.35), CRANE_DARK);
    // Caged access ladder up the landside leg
    let lad_x = 3.25_f32;
    for dz in [-0.2_f32, 0.2] {
        k.cube(Vec3::new(0.04, 12.4, 0.04), Vec3::new(lad_x, 6.6, 2.6 + dz), CRANE_DARK);
    }
    for r in 0..34 {
        k.cube(Vec3::new(0.03, 0.03, 0.4), Vec3::new(lad_x, 0.8 + r as f32 * 0.35, 2.6), CRANE_DARK);
    }
    for h in 0..6 {
        k.part(
            Torus::new(0.34, 0.37).mesh().minor_resolution(4).major_resolution(14),
            at(lad_x + 0.3, 3.0 + h as f32 * 1.8, 2.6).with_rotation(Quat::from_rotation_x(0.0)),
            CRANE_DARK,
        );
    }
    k.build()
}

/// Trolley with sheaves and the operator cab shell (glass is a separate mesh).
fn sts_trolley_mesh() -> Mesh {
    use crate::meshkit::Kit;
    let mut k = Kit::new();
    k.bevel(Vec3::new(4.5, 0.58, 2.4), 0.06, Transform::from_xyz(0.0, 0.0, 0.0), CRANE_WHITE);
    for x in [-1.5_f32, 1.5] {
        for z in [-0.7_f32, 0.7] {
            k.rod_x(0.22, 0.12, Vec3::new(x, -0.32, z), CRANE_DARK);
        }
    }
    for x in [-2.0_f32, 2.0] {
        for z in [-1.0_f32, 1.0] {
            k.rod_x(0.16, 0.1, Vec3::new(x * 0.95, 0.34, z), CRANE_DARK);
        }
    }
    k.bevel(Vec3::new(1.3, 1.15, 1.5), 0.08, Transform::from_xyz(1.9, -0.85, -0.2), CRANE_WHITE);
    k.cube(Vec3::new(1.32, 0.14, 1.52), Vec3::new(1.9, -0.32, -0.2), CRANE_BLUE);
    k.build()
}

fn sts_cab_glass_mesh() -> Mesh {
    use crate::meshkit::Kit;
    let mut k = Kit::new();
    k.cube(Vec3::new(1.36, 0.62, 0.04), Vec3::new(1.9, -0.92, -0.97), Color::WHITE);
    for x in [1.23_f32, 2.57] {
        k.cube(Vec3::new(0.04, 0.62, 1.2), Vec3::new(x, -0.92, -0.25), Color::WHITE);
    }
    k.cube(Vec3::new(1.0, 0.04, 1.0), Vec3::new(1.9, -1.43, -0.3), Color::WHITE);
    k.build()
}

/// Telescopic spreader: main beam, end beams, twistlock housings, corner flippers and headblock.
fn sts_spreader_mesh() -> Mesh {
    use crate::meshkit::Kit;
    let mut k = Kit::new();
    k.bevel(Vec3::new(4.6, 0.30, 0.55), 0.04, Transform::from_xyz(0.0, 0.0, 0.0), CRANE_AMBER);
    for x in [-2.15_f32, 2.15] {
        k.bevel(Vec3::new(0.32, 0.30, 2.25), 0.04, Transform::from_xyz(x, 0.0, 0.0), CRANE_AMBER);
        for z in [-1.0_f32, 1.0] {
            k.cube(Vec3::new(0.26, 0.14, 0.26), Vec3::new(x, -0.2, z), CRANE_DARK);
            k.part(
                Cuboid::new(0.04, 0.42, 0.34),
                Transform::from_xyz(x + 0.18 * x.signum(), -0.28, z)
                    .with_rotation(Quat::from_rotation_z(0.35 * x.signum())),
                CRANE_AMBER,
            );
        }
    }
    k.bevel(Vec3::new(3.4, 0.28, 1.6), 0.05, Transform::from_xyz(0.0, 0.34, 0.0), CRANE_DARK);
    for x in [-1.5_f32, 1.5] {
        for z in [-0.7_f32, 0.7] {
            k.rod_x(0.16, 0.10, Vec3::new(x, 0.56, z), Color::srgb(0.45, 0.48, 0.52));
        }
    }
    k.build()
}

pub fn animate_sts_crane(
    time: Res<Time>,
    config: Res<SimConfig>,
    mut telemetry: ResMut<SimTelemetry>,
    mut manifest: ResMut<ManifestRegistry>,
    mut crane_q: Query<&mut StsCrane>,
    mut tf_q: Query<&mut Transform>,
    mut vis_q: Query<&mut Visibility>,
    ship_q: Query<&crate::vehicles::ship::CargoShip>,
) {
    if config.paused {
        return;
    }
    let dt = time.delta_secs();
    // A crane finishes the box it holds, then waits over the quay until a ship is alongside
    let ship_alongside = ship_q
        .iter()
        .any(|s| s.phase == crate::vehicles::ship::ShipPhase::BerthedUnloading);

    const SHIP_TROLLEY_Z: f32 = -8.8;
    const QUAY_TROLLEY_Z: f32 = 0.2;
    const HOIST_HIGH: f32 = -2.2;
    const HOIST_SHIP: f32 = -6.2;
    const HOIST_QUAY: f32 = -9.9;

    for mut crane in &mut crane_q {
        if crane.pause_timer > 0.0 {
            crane.pause_timer -= dt;
            continue;
        }

        let trolley_speed = if crane.index == 0 { 3.2 } else { 2.85 };
        let hoist_speed = if crane.index == 0 { 2.6 } else { 2.35 };

        match crane.phase {
            CranePhase::MoveTrolleyToShip if !ship_alongside => {}
            CranePhase::MoveTrolleyToShip => {
                let diff = SHIP_TROLLEY_Z - crane.trolley_z;
                if diff.abs() < 0.06 {
                    crane.trolley_z = SHIP_TROLLEY_Z;
                    crane.phase = CranePhase::LowerOverShip;
                } else {
                    crane.trolley_z += diff.signum() * (trolley_speed * dt).min(diff.abs());
                }
            }
            CranePhase::LowerOverShip => {
                let diff = HOIST_SHIP - crane.hoist_y;
                if diff.abs() < 0.06 {
                    crane.hoist_y = HOIST_SHIP;
                    crane.carrying = true;
                    crane.pause_timer = 0.45;
                    crane.phase = CranePhase::LiftFromShip;
                } else {
                    crane.hoist_y += diff.signum() * (hoist_speed * dt).min(diff.abs());
                }
            }
            CranePhase::LiftFromShip => {
                let diff = HOIST_HIGH - crane.hoist_y;
                if diff.abs() < 0.06 {
                    crane.hoist_y = HOIST_HIGH;
                    crane.phase = CranePhase::MoveTrolleyToQuay;
                } else {
                    crane.hoist_y += diff.signum() * (hoist_speed * dt).min(diff.abs());
                }
            }
            CranePhase::MoveTrolleyToQuay => {
                let diff = QUAY_TROLLEY_Z - crane.trolley_z;
                if diff.abs() < 0.06 {
                    crane.trolley_z = QUAY_TROLLEY_Z;
                    crane.phase = CranePhase::LowerToQuay;
                } else {
                    crane.trolley_z += diff.signum() * (trolley_speed * dt).min(diff.abs());
                }
            }
            CranePhase::LowerToQuay => {
                let diff = HOIST_QUAY - crane.hoist_y;
                if diff.abs() < 0.06 {
                    crane.hoist_y = HOIST_QUAY;
                    crane.carrying = false;
                    crane.pause_timer = 0.45;
                    telemetry.containers_moved += 1;
                    let moved = telemetry.containers_moved;
                    let code = crane.code.clone();
                    // Land the vessel's oldest manifest container on the quay so trucks can devan it
                    let vessel = telemetry.ship_label.clone();
                    match manifest.oldest_code_for_holder(&vessel, CargoCategory::Container) {
                        Some(cnt) => {
                            manifest.update_item(
                                &cnt,
                                "QUAY YARD",
                                None,
                                "Landed at Quay Yard",
                                telemetry.sim_seconds,
                            );
                            telemetry.push_log(format!(
                                "{} landed {} from {} on the quay",
                                code, cnt, vessel
                            ));
                        }
                        None => telemetry.push_log(format!(
                            "{} transferred container #{} from {} to Quay",
                            code, moved, vessel
                        )),
                    }
                    crane.phase = CranePhase::LiftEmptyFromQuay;
                } else {
                    crane.hoist_y += diff.signum() * (hoist_speed * dt).min(diff.abs());
                }
            }
            CranePhase::LiftEmptyFromQuay => {
                let diff = HOIST_HIGH - crane.hoist_y;
                if diff.abs() < 0.06 {
                    crane.hoist_y = HOIST_HIGH;
                    crane.phase = CranePhase::MoveTrolleyToShip;
                } else {
                    crane.hoist_y += diff.signum() * (hoist_speed * dt).min(diff.abs());
                }
            }
        }

        if let Ok(mut tf) = tf_q.get_mut(crane.trolley_entity) {
            tf.translation.z = crane.trolley_z;
        }
        if let Ok(mut tf) = tf_q.get_mut(crane.spreader_entity) {
            tf.translation.y = crane.hoist_y;
        }
        let cable_len = crane.hoist_y.abs().max(0.2);
        for &c_ent in &crane.cable_entities {
            if let Ok(mut tf) = tf_q.get_mut(c_ent) {
                tf.translation.y = -cable_len * 0.5;
                tf.scale.y = cable_len;
            }
        }
        if let Ok(mut vis) = vis_q.get_mut(crane.payload_entity) {
            *vis = if crane.carrying {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
        }

        if crane.index == 0 {
            telemetry.crane_status = crane.phase.label().into();
        } else {
            telemetry.crane2_status = crane.phase.label().into();
        }
    }
}
