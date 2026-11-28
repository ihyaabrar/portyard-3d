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
) {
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
) {
    let white_steel = materials.add(StandardMaterial {
        base_color: Color::srgb(0.97, 0.98, 1.0),
        perceptual_roughness: 0.36,
        metallic: 0.28,
        ..default()
    });
    let blue_steel = materials.add(StandardMaterial {
        base_color: Color::srgb(0.02, 0.41, 0.65),
        perceptual_roughness: 0.32,
        metallic: 0.55,
        ..default()
    });
    let sky_accent = materials.add(StandardMaterial {
        base_color: Color::srgb(0.18, 0.65, 0.90),
        perceptual_roughness: 0.35,
        ..default()
    });
    let spreader_amber = materials.add(StandardMaterial {
        base_color: Color::srgb(0.96, 0.65, 0.10),
        perceptual_roughness: 0.38,
        metallic: 0.45,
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
            trolley.spawn((
                Mesh3d(meshes.add(Cuboid::new(4.5, 0.58, 2.4))),
                MeshMaterial3d(white_steel.clone()),
            ));
            trolley.spawn((
                Mesh3d(meshes.add(Cuboid::new(1.3, 1.15, 1.5))),
                MeshMaterial3d(white_steel.clone()),
                Transform::from_xyz(1.9, -0.85, -0.2),
            ));
            trolley.spawn((
                Mesh3d(meshes.add(Cuboid::new(1.36, 0.72, 1.35))),
                MeshMaterial3d(glass_cab),
                Transform::from_xyz(1.9, -0.92, -0.25),
            ));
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
            sp.spawn((
                Mesh3d(meshes.add(Cuboid::new(4.6, 0.34, 2.25))),
                MeshMaterial3d(spreader_amber),
            ));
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
            let leg_mesh = meshes.add(Cuboid::new(0.58, 13.0, 0.58));
            let bogie_mesh = meshes.add(Cuboid::new(1.5, 0.55, 0.72));
            for lx in [-2.8_f32, 2.8] {
                for lz in [-2.6_f32, 2.6] {
                    crane.spawn((
                        Mesh3d(leg_mesh.clone()),
                        MeshMaterial3d(white_steel.clone()),
                        Transform::from_xyz(lx, 6.5, lz),
                    ));
                    crane.spawn((
                        Mesh3d(bogie_mesh.clone()),
                        MeshMaterial3d(cable_mat.clone()),
                        Transform::from_xyz(lx, 0.28, lz),
                    ));
                }
                crane.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.72, 0.65, 6.4))),
                    MeshMaterial3d(blue_steel.clone()),
                    Transform::from_xyz(lx, 0.58, 0.0),
                ));
                crane.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.26, 7.2, 0.26))),
                    MeshMaterial3d(sky_accent.clone()),
                    Transform::from_xyz(lx, 8.6, 0.0)
                        .with_rotation(Quat::from_rotation_x(0.52)),
                ));
            }

            for lz in [-2.6_f32, 2.6] {
                crane.spawn((
                    Mesh3d(meshes.add(Cuboid::new(6.2, 0.55, 0.55))),
                    MeshMaterial3d(blue_steel.clone()),
                    Transform::from_xyz(0.0, 5.4, lz),
                ));
                crane.spawn((
                    Mesh3d(meshes.add(Cuboid::new(6.2, 0.70, 0.65))),
                    MeshMaterial3d(blue_steel.clone()),
                    Transform::from_xyz(0.0, 12.6, lz),
                ));
            }

            let apex_leg = meshes.add(Cuboid::new(0.45, 7.6, 0.45));
            for ax in [-2.2_f32, 2.2] {
                crane.spawn((
                    Mesh3d(apex_leg.clone()),
                    MeshMaterial3d(white_steel.clone()),
                    Transform::from_xyz(ax, 16.4, -1.2)
                        .with_rotation(Quat::from_rotation_x(0.18)),
                ));
                crane.spawn((
                    Mesh3d(apex_leg.clone()),
                    MeshMaterial3d(white_steel.clone()),
                    Transform::from_xyz(ax, 16.4, 1.2)
                        .with_rotation(Quat::from_rotation_x(-0.18)),
                ));
                crane.spawn((
                    Mesh3d(meshes.add(Cylinder::new(0.08, 15.2))),
                    MeshMaterial3d(cable_mat.clone()),
                    Transform::from_xyz(ax, 16.5, -7.2)
                        .with_rotation(Quat::from_rotation_x(1.06)),
                ));
                crane.spawn((
                    Mesh3d(meshes.add(Cylinder::new(0.08, 10.6))),
                    MeshMaterial3d(cable_mat.clone()),
                    Transform::from_xyz(ax, 16.5, 4.4)
                        .with_rotation(Quat::from_rotation_x(-0.82)),
                ));
            }
            crane.spawn((
                Mesh3d(meshes.add(Cuboid::new(5.2, 0.65, 1.2))),
                MeshMaterial3d(blue_steel.clone()),
                Transform::from_xyz(0.0, 20.1, 0.0),
            ));

            let boom_mesh = meshes.add(Cuboid::new(0.52, 0.90, 23.5));
            for bx in [-2.1_f32, 2.1] {
                crane.spawn((
                    Mesh3d(boom_mesh.clone()),
                    MeshMaterial3d(blue_steel.clone()),
                    Transform::from_xyz(bx, 13.0, -4.2),
                ));
            }
            crane.spawn((
                Mesh3d(meshes.add(Cuboid::new(4.8, 2.0, 4.4))),
                MeshMaterial3d(white_steel),
                Transform::from_xyz(0.0, 14.3, 1.2),
            ));
            crane.spawn((
                Mesh3d(meshes.add(Cuboid::new(4.92, 0.45, 3.8))),
                MeshMaterial3d(sky_accent),
                Transform::from_xyz(0.0, 14.8, 1.2),
            ));
        })
        .id();

    commands.entity(trolley_entity).insert(ChildOf(crane_root));
}

pub fn animate_sts_crane(
    time: Res<Time>,
    config: Res<SimConfig>,
    mut telemetry: ResMut<SimTelemetry>,
    mut manifest: ResMut<ManifestRegistry>,
    mut crane_q: Query<&mut StsCrane>,
    mut tf_q: Query<&mut Transform>,
    mut vis_q: Query<&mut Visibility>,
) {
    if config.paused {
        return;
    }
    let dt = time.delta_secs();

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
