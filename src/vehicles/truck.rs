use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;
use crate::cargo::{spawn_pallet_on_parent, CargoKind, CargoPallet, CargoState};
use crate::manifest::{CargoCategory, ManifestRegistry};
use crate::physics::VehiclePhysics;
use crate::simulation::{SimConfig, SimTelemetry};
use crate::vehicles::VehicleTag;

pub const TRUCK_BAY_X: f32 = -1.5;
pub const TRUCK_ROAD_Z: f32 = 2.5;
pub const TRUCK_SPAWN_X: f32 = -28.0;
pub const TRUCK_EXIT_X: f32 = 30.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TruckPhase {
    Arriving,
    OpeningBed,
    Unloading,
    ClosingBed,
    Departing,
    WaitingRespawn,
}

impl TruckPhase {
    pub fn label(self) -> &'static str {
        match self {
            Self::Arriving => "Approaching BAY-01",
            Self::OpeningBed => "Opening Flatbed",
            Self::Unloading => "Unloading Cargo",
            Self::ClosingBed => "Closing Flatbed",
            Self::Departing => "Departing Yard",
            Self::WaitingRespawn => "Dispatching Next Truck",
        }
    }
}

#[derive(Component)]
pub struct FlatbedTruck {
    pub number: u32,
    pub phase: TruckPhase,
    pub door_angle: f32, // 0.0 closed -> FRAC_PI_2 open
    pub respawn_timer: f32,
}

#[derive(Component)]
pub struct TruckSideBoard;

#[derive(Component)]
pub struct TruckTailgate;

#[derive(Component)]
pub struct TruckWheel;

pub fn spawn_initial_truck(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut telemetry: ResMut<SimTelemetry>,
    mut manifest: ResMut<ManifestRegistry>,
) {
    let truck_entity = spawn_truck_entity(&mut commands, &mut meshes, &mut materials, 1);
    load_truck_pallets(
        &mut commands,
        &mut meshes,
        &mut materials,
        truck_entity,
        1,
        &mut telemetry,
        &mut manifest,
    );
    telemetry.push_log("TRK-01 entered gate heading to BAY-01 with 6 pallets".into());
}

pub fn spawn_truck_entity(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    number: u32,
) -> Entity {
    let white_cab = materials.add(StandardMaterial {
        base_color: Color::srgb(0.98, 0.99, 1.0), // Clean White Cab
        perceptual_roughness: 0.28,
        metallic: 0.15,
        ..default()
    });
    let maritime_blue = materials.add(StandardMaterial {
        base_color: Color::srgb(0.02, 0.42, 0.68), // Maritime Blue Trim
        perceptual_roughness: 0.32,
        metallic: 0.3,
        ..default()
    });
    let chassis_dark = materials.add(StandardMaterial {
        base_color: Color::srgb(0.18, 0.22, 0.27),
        perceptual_roughness: 0.7,
        metallic: 0.4,
        ..default()
    });
    let bed_deck_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.62, 0.56, 0.48),
        perceptual_roughness: 0.85,
        ..default()
    });
    let glass_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.10, 0.20, 0.32),
        perceptual_roughness: 0.08,
        metallic: 0.4,
        ..default()
    });
    let tire_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.10, 0.12, 0.14),
        perceptual_roughness: 0.92,
        ..default()
    });
    let rim_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.84, 0.88, 0.92),
        metallic: 0.8,
        perceptual_roughness: 0.25,
        ..default()
    });
    let headlight_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.98, 0.88),
        emissive: LinearRgba::new(2.2, 2.1, 1.6, 1.0),
        ..default()
    });
    let taillight_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.14, 0.14),
        emissive: LinearRgba::new(2.0, 0.15, 0.15, 1.0),
        ..default()
    });

    commands
        .spawn((
            FlatbedTruck {
                number,
                phase: TruckPhase::Arriving,
                door_angle: 0.0,
                respawn_timer: 0.0,
            },
            VehiclePhysics::truck("TRK-ACTIVE", 7.4),
            VehicleTag {
                id: "TRK-ACTIVE".into(),
            },
            Transform::from_xyz(TRUCK_SPAWN_X, 0.0, TRUCK_ROAD_Z),
            Visibility::default(),
        ))
        .with_children(|truck| {
            // Main Chassis Frame + Rear Underride Bumper
            truck.spawn((
                Mesh3d(meshes.add(Cuboid::new(6.9, 0.36, 1.95))),
                MeshMaterial3d(chassis_dark.clone()),
                Transform::from_xyz(-0.1, 0.68, 0.0),
            ));
            truck.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.22, 0.22, 2.26))),
                MeshMaterial3d(rim_mat.clone()),
                Transform::from_xyz(-3.48, 0.56, 0.0),
            ));
            // Cylindrical Side Fuel Tank & Vertical Chrome Exhaust Stack behind cab
            truck.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.26, 1.35))),
                MeshMaterial3d(rim_mat.clone()),
                Transform::from_xyz(0.55, 0.66, 1.02)
                    .with_rotation(Quat::from_rotation_z(FRAC_PI_2)),
            ));
            truck.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.08, 2.35))),
                MeshMaterial3d(rim_mat.clone()),
                Transform::from_xyz(1.28, 2.15, -1.04),
            ));

            // Front Cab (at +X end, local X = +2.35) + Aerodynamic Roof Fairing
            truck.spawn((
                Mesh3d(meshes.add(Cuboid::new(2.00, 2.08, 2.26))),
                MeshMaterial3d(white_cab.clone()),
                Transform::from_xyz(2.35, 1.80, 0.0),
            ));
            // Sloped wind deflector fairing on cab roof
            truck.spawn((
                Mesh3d(meshes.add(Cuboid::new(1.55, 0.48, 2.04))),
                MeshMaterial3d(maritime_blue.clone()),
                Transform::from_xyz(2.15, 2.98, 0.0)
                    .with_rotation(Quat::from_rotation_z(-0.26)),
            ));
            // Maritime blue livery stripe across cab
            truck.spawn((
                Mesh3d(meshes.add(Cuboid::new(2.05, 0.34, 2.30))),
                MeshMaterial3d(maritime_blue.clone()),
                Transform::from_xyz(2.35, 1.48, 0.0),
            ));
            // Front Windshield + Sun Visor
            truck.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.14, 0.88, 2.04))),
                MeshMaterial3d(glass_mat.clone()),
                Transform::from_xyz(3.32, 2.20, 0.0),
            ));
            truck.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.28, 0.14, 2.16))),
                MeshMaterial3d(maritime_blue.clone()),
                Transform::from_xyz(3.40, 2.70, 0.0)
                    .with_rotation(Quat::from_rotation_z(-0.22)),
            ));
            // Side cab windows + Side-View Mirrors on steel brackets + Entry Steps
            truck.spawn((
                Mesh3d(meshes.add(Cuboid::new(1.02, 0.74, 2.30))),
                MeshMaterial3d(glass_mat),
                Transform::from_xyz(2.45, 2.18, 0.0),
            ));
            for mz in [-1.32_f32, 1.32] {
                truck.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.16, 0.42, 0.09))),
                    MeshMaterial3d(chassis_dark.clone()),
                    Transform::from_xyz(3.15, 2.05, mz),
                ));
                truck.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.06, 0.06, 0.28))),
                    MeshMaterial3d(chassis_dark.clone()),
                    Transform::from_xyz(3.12, 2.18, mz * 0.90),
                ));
                // Cab entry step
                truck.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.55, 0.08, 0.18))),
                    MeshMaterial3d(rim_mat.clone()),
                    Transform::from_xyz(2.35, 0.62, mz * 0.88),
                ));
            }
            // Radiator Grille with Horizontal Chrome Slats + Front Bumper
            truck.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.14, 0.62, 1.52))),
                MeshMaterial3d(chassis_dark.clone()),
                Transform::from_xyz(3.34, 1.32, 0.0),
            ));
            for gy in [1.14_f32, 1.30, 1.46] {
                truck.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.16, 0.05, 1.42))),
                    MeshMaterial3d(rim_mat.clone()),
                    Transform::from_xyz(3.36, gy, 0.0),
                ));
            }
            truck.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.26, 0.40, 2.34))),
                MeshMaterial3d(chassis_dark.clone()),
                Transform::from_xyz(3.38, 0.76, 0.0),
            ));
            // Rear Axle Wheel Mudguards
            for wz in [-1.14_f32, 1.14] {
                truck.spawn((
                    Mesh3d(meshes.add(Cuboid::new(2.35, 0.10, 0.42))),
                    MeshMaterial3d(chassis_dark.clone()),
                    Transform::from_xyz(-2.0, 0.96, wz),
                ));
            }
            // Headlights + Taillights + 3 Roof Marker Lights
            let hl_mesh = meshes.add(Cuboid::new(0.10, 0.22, 0.34));
            for hz in [-0.84_f32, 0.84] {
                truck.spawn((
                    Mesh3d(hl_mesh.clone()),
                    MeshMaterial3d(headlight_mat.clone()),
                    Transform::from_xyz(3.38, 1.08, hz),
                ));
                truck.spawn((
                    Mesh3d(hl_mesh.clone()),
                    MeshMaterial3d(taillight_mat.clone()),
                    Transform::from_xyz(-3.48, 0.82, hz),
                ));
            }
            for mz in [-0.55_f32, 0.0, 0.55] {
                truck.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.12, 0.09, 0.14))),
                    MeshMaterial3d(headlight_mat.clone()),
                    Transform::from_xyz(3.32, 2.86, mz),
                ));
            }

            // Flatbed Deck (local X = -3.4 to +1.25, length 4.65m, top at Y = 1.05)
            truck.spawn((
                Mesh3d(meshes.add(Cuboid::new(4.65, 0.18, 2.38))),
                MeshMaterial3d(bed_deck_mat),
                Transform::from_xyz(-1.08, 0.96, 0.0),
            ));
            // Fixed North sideboard & front bulkhead
            truck.spawn((
                Mesh3d(meshes.add(Cuboid::new(4.65, 0.52, 0.10))),
                MeshMaterial3d(maritime_blue.clone()),
                Transform::from_xyz(-1.08, 1.30, -1.16),
            ));
            truck.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.12, 1.05, 2.38))),
                MeshMaterial3d(white_cab.clone()),
                Transform::from_xyz(1.20, 1.56, 0.0),
            ));

            // Hinged South Sideboard (opens downward toward warehouse so forklifts can pick!)
            truck
                .spawn((
                    TruckSideBoard,
                    Transform::from_xyz(-1.08, 1.04, 1.16),
                    Visibility::default(),
                ))
                .with_children(|pivot| {
                    pivot.spawn((
                        Mesh3d(meshes.add(Cuboid::new(4.62, 0.52, 0.10))),
                        MeshMaterial3d(maritime_blue.clone()),
                        Transform::from_xyz(0.0, 0.26, 0.0),
                    ));
                });

            // Hinged Rear Tailgate (at local X = -3.40)
            truck
                .spawn((
                    TruckTailgate,
                    Transform::from_xyz(-3.40, 1.04, 0.0),
                    Visibility::default(),
                ))
                .with_children(|pivot| {
                    pivot.spawn((
                        Mesh3d(meshes.add(Cuboid::new(0.10, 0.52, 2.36))),
                        MeshMaterial3d(white_cab.clone()),
                        Transform::from_xyz(0.0, 0.26, 0.0),
                    ));
                });

            // 6 Spinning Wheels (front steer axle + twin rear axles)
            let tire_mesh = meshes.add(Cylinder::new(0.46, 0.34));
            let rim_mesh = meshes.add(Cylinder::new(0.24, 0.36));
            let wheel_xs = [2.25_f32, -1.45, -2.55];
            for wx in wheel_xs {
                for wz in [-1.14_f32, 1.14] {
                    truck
                        .spawn((
                            TruckWheel,
                            Transform::from_xyz(wx, 0.46, wz)
                                .with_rotation(Quat::from_rotation_x(FRAC_PI_2)),
                            Visibility::default(),
                        ))
                        .with_children(|w| {
                            w.spawn((
                                Mesh3d(tire_mesh.clone()),
                                MeshMaterial3d(tire_mat.clone()),
                            ));
                            w.spawn((
                                Mesh3d(rim_mesh.clone()),
                                MeshMaterial3d(rim_mat.clone()),
                            ));
                        });
                }
            }
        })
        .id()
}

/// Spawns 6 cargo pallets cleanly onto the truck flatbed deck (2 rows x 3 cols).
pub fn load_truck_pallets(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    truck_entity: Entity,
    truck_number: u32,
    telemetry: &mut SimTelemetry,
    manifest: &mut ManifestRegistry,
) {
    let cols_x = [-2.55_f32, -1.10, 0.35];
    let rows_z = [0.56_f32, -0.56]; // South row (closest to forklifts) first!
    let mut slot_idx = 0;
    let holder = format!("TRK-{:02}", truck_number);

    // Devan the oldest landed container into this truck so every pallet traces back to a vessel
    let origin = match manifest.oldest_code_for_holder("QUAY YARD", CargoCategory::Container) {
        Some(cnt) => {
            manifest.update_item(
                &cnt,
                "DEVANNED",
                Some("WAREHOUSE RACKS"),
                &format!("Devanned into {}", holder),
                telemetry.sim_seconds,
            );
            format!("{} @ QUAY BERTH 1", cnt)
        }
        None => "QUAY BERTH 1".to_string(),
    };

    for &rz in &rows_z {
        for &cx in &cols_x {
            telemetry.next_pallet_id += 1;
            let pid = telemetry.next_pallet_id;
            let kind = CargoKind::from_index((pid as usize) + (truck_number as usize));
            let cat = if kind == CargoKind::SteelDrums {
                CargoCategory::OilDrum
            } else {
                CargoCategory::Pallet
            };
            let code = manifest.register_item(
                cat,
                origin.as_str(),
                "WAREHOUSE RACKS",
                &holder,
                "On Flatbed Truck",
                telemetry.sim_seconds,
            );
            spawn_pallet_on_parent(
                commands,
                meshes,
                materials,
                truck_entity,
                Vec3::new(cx, 1.05, rz),
                pid,
                code,
                slot_idx,
                kind,
            );
            slot_idx += 1;
        }
    }
}

pub fn update_truck_system(
    time: Res<Time>,
    config: Res<SimConfig>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut telemetry: ResMut<SimTelemetry>,
    mut manifest: ResMut<ManifestRegistry>,
    mut truck_q: Query<
        (Entity, &mut FlatbedTruck, &mut VehiclePhysics, &mut Transform),
        (Without<TruckSideBoard>, Without<TruckTailgate>, Without<TruckWheel>),
    >,
    mut sideboard_q: Query<&mut Transform, (With<TruckSideBoard>, Without<FlatbedTruck>, Without<TruckTailgate>, Without<TruckWheel>)>,
    mut tailgate_q: Query<&mut Transform, (With<TruckTailgate>, Without<FlatbedTruck>, Without<TruckSideBoard>, Without<TruckWheel>)>,
    mut wheel_q: Query<&mut Transform, (With<TruckWheel>, Without<FlatbedTruck>, Without<TruckSideBoard>, Without<TruckTailgate>)>,
    pallet_q: Query<&CargoPallet>,
) {
    if config.paused {
        return;
    }
    let dt = time.delta_secs();

    let remaining_on_truck = pallet_q
        .iter()
        .filter(|p| {
            matches!(
                p.state,
                CargoState::OnTruck { .. } | CargoState::ReservedByForklift
            )
        })
        .count();
    telemetry.pallets_on_truck = remaining_on_truck;

    let Ok((truck_ent, mut truck, mut phys, mut tf)) = truck_q.single_mut() else {
        return;
    };

    let mut wheel_spin = 0.0_f32;
    phys.speed = 0.0;

    match truck.phase {
        TruckPhase::Arriving => {
            let speed = 6.2;
            let dist = TRUCK_BAY_X - tf.translation.x;
            if dist <= 0.08 {
                tf.translation.x = TRUCK_BAY_X;
                truck.phase = TruckPhase::OpeningBed;
                telemetry.push_log(format!(
                    "TRK-{:02} docked at BAY-01, opening flatbed gates",
                    truck.number
                ));
            } else {
                let step = (speed * dt).min(dist);
                tf.translation.x += step;
                phys.speed = speed;
                wheel_spin = -step / 0.46;
            }
        }
        TruckPhase::OpeningBed => {
            truck.door_angle = (truck.door_angle + dt * 2.2).min(FRAC_PI_2);
            if truck.door_angle >= FRAC_PI_2 - 0.01 {
                truck.door_angle = FRAC_PI_2;
                truck.phase = TruckPhase::Unloading;
            }
        }
        TruckPhase::Unloading => {
            if remaining_on_truck == 0 {
                truck.phase = TruckPhase::ClosingBed;
                telemetry.trucks_completed += 1;
                telemetry.push_log(format!(
                    "TRK-{:02} fully unloaded, closing flatbed gates",
                    truck.number
                ));
            }
        }
        TruckPhase::ClosingBed => {
            truck.door_angle = (truck.door_angle - dt * 2.4).max(0.0);
            if truck.door_angle <= 0.01 {
                truck.door_angle = 0.0;
                truck.phase = TruckPhase::Departing;
            }
        }
        TruckPhase::Departing => {
            let speed = 7.4;
            tf.translation.x += speed * dt;
            phys.speed = speed;
            wheel_spin = -(speed * dt) / 0.46;
            if tf.translation.x >= TRUCK_EXIT_X {
                truck.phase = TruckPhase::WaitingRespawn;
                truck.respawn_timer = 2.0;
            }
        }
        TruckPhase::WaitingRespawn => {
            truck.respawn_timer -= dt;
            if truck.respawn_timer <= 0.0 {
                truck.number += 1;
                truck.phase = TruckPhase::Arriving;
                truck.door_angle = 0.0;
                tf.translation.x = TRUCK_SPAWN_X;
                load_truck_pallets(
                    &mut commands,
                    &mut meshes,
                    &mut materials,
                    truck_ent,
                    truck.number,
                    &mut telemetry,
                    &mut manifest,
                );
                telemetry.push_log(format!(
                    "TRK-{:02} dispatched from port gate with 6 pallets",
                    truck.number
                ));
            }
        }
    }

    // Apply hinge angles to sideboard (+X rotation opens downward to +Z) & tailgate (+Z rotation opens to -X)
    for mut sb in &mut sideboard_q {
        sb.rotation = Quat::from_rotation_x(truck.door_angle);
    }
    for mut tg in &mut tailgate_q {
        tg.rotation = Quat::from_rotation_z(truck.door_angle);
    }
    if wheel_spin.abs() > 0.0001 {
        for mut w in &mut wheel_q {
            w.rotate_local_y(wheel_spin);
        }
    }

    telemetry.truck_label = format!("TRK-{:02}", truck.number);
    telemetry.truck_status = truck.phase.label().into();
}
