use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI};
use crate::cargo::{CargoPallet, CargoState};
use crate::environment::racks::RackRegistry;
use crate::manifest::ManifestRegistry;
use crate::physics::{drive_with_physics, SpatialVehicleCache, VehiclePhysics};
use crate::simulation::{OperationMode, SimConfig, SimTelemetry};
use crate::vehicles::truck::{FlatbedTruck, TruckPhase};
use crate::vehicles::{move_towards_xz, rotate_towards_yaw, AmberBeacon, VehicleTag};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ForkliftPhase {
    Idle,
    ToTruckStaging,
    LiftToTruckBed,
    InsertIntoTruck,
    BackFromTruck,
    ToCenterAisle,
    ToRackFront,
    LiftToRackTier,
    InsertIntoRack,
    BackFromRack,
    OutboundToAisle,
    OutboundToRackFront,
    OutboundLiftToTier,
    OutboundPickFromRack,
    OutboundCarryToApron,
    ReturnHome,
}

impl ForkliftPhase {
    pub fn label(self) -> &'static str {
        match self {
            Self::Idle => "Standby / Ready",
            Self::ToTruckStaging => "Approaching Truck",
            Self::LiftToTruckBed => "Aligning Forks",
            Self::InsertIntoTruck => "Picking Pallet",
            Self::BackFromTruck => "Clearing Flatbed",
            Self::ToCenterAisle => "Hauling to Aisle",
            Self::ToRackFront => "Approaching Rack",
            Self::LiftToRackTier => "Raising Mast",
            Self::InsertIntoRack => "Placing on Rack",
            Self::BackFromRack => "Clearing Rack",
            Self::OutboundToAisle => "Outbound -> Aisle",
            Self::OutboundToRackFront => "Outbound -> Rack",
            Self::OutboundLiftToTier => "Raising to Pick",
            Self::OutboundPickFromRack => "Pulling from Rack",
            Self::OutboundCarryToApron => "Dispatching Outbound",
            Self::ReturnHome => "Returning Standby",
        }
    }
}

#[derive(Component)]
pub struct Forklift {
    pub index: usize,
    pub code: String,
    pub home_pos: Vec3,
    pub phase: ForkliftPhase,
    pub target_pallet: Option<Entity>,
    pub target_rack_slot: Option<usize>,
    pub pick_x: f32,
    pub pick_z: f32,
    pub fork_height: f32,
    pub carriage_entity: Entity,
    pub attach_entity: Entity,
}

#[derive(Component)]
pub struct ForkCarriage;

#[derive(Component)]
pub struct ForkAttachPoint;

pub fn spawn_forklifts(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let configs = [
        (0, "FL-01", Vec3::new(-4.8, 0.0, 8.2)),
        (1, "FL-02", Vec3::new(2.8, 0.0, 8.2)),
    ];

    for (index, code, home_pos) in configs {
        spawn_single_forklift(
            &mut commands,
            &mut meshes,
            &mut materials,
            index,
            code,
            home_pos,
        );
    }
}

fn spawn_single_forklift(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    index: usize,
    code: &str,
    home_pos: Vec3,
) {
    let body_blue = materials.add(StandardMaterial {
        base_color: Color::srgb(0.03, 0.45, 0.72), // Clean Maritime Blue body
        perceptual_roughness: 0.34,
        metallic: 0.3,
        ..default()
    });
    let body_white = materials.add(StandardMaterial {
        base_color: Color::srgb(0.97, 0.98, 1.0),
        perceptual_roughness: 0.35,
        ..default()
    });
    let safety_amber = materials.add(StandardMaterial {
        base_color: Color::srgb(0.96, 0.68, 0.10),
        perceptual_roughness: 0.35,
        ..default()
    });
    let steel_dark = materials.add(StandardMaterial {
        base_color: Color::srgb(0.16, 0.20, 0.25),
        perceptual_roughness: 0.6,
        metallic: 0.55,
        ..default()
    });
    let beacon_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.72, 0.12),
        emissive: LinearRgba::new(2.2, 1.3, 0.1, 1.0),
        ..default()
    });

    let carriage_entity = commands
        .spawn((
            ForkCarriage,
            Transform::from_xyz(0.0, 0.22, 1.15),
            Visibility::default(),
        ))
        .id();

    let attach_entity = commands
        .spawn((
            ForkAttachPoint,
            Transform::from_xyz(0.0, 0.05, 0.58),
            Visibility::default(),
            ChildOf(carriage_entity),
        ))
        .id();

    let rim_silver = materials.add(StandardMaterial {
        base_color: Color::srgb(0.84, 0.88, 0.92),
        metallic: 0.75,
        perceptual_roughness: 0.28,
        ..default()
    });
    let worklight_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.98, 0.90),
        emissive: LinearRgba::new(2.0, 1.9, 1.5, 1.0),
        ..default()
    });

    // Add fork tines & grated load backrest to carriage
    commands.entity(carriage_entity).with_children(|c| {
        // Backrest outer frame + vertical safety bars
        c.spawn((
            Mesh3d(meshes.add(Cuboid::new(1.06, 0.10, 0.08))),
            MeshMaterial3d(steel_dark.clone()),
            Transform::from_xyz(0.0, 0.72, 0.0),
        ));
        c.spawn((
            Mesh3d(meshes.add(Cuboid::new(1.06, 0.14, 0.09))),
            MeshMaterial3d(steel_dark.clone()),
            Transform::from_xyz(0.0, 0.08, 0.0),
        ));
        let bar = meshes.add(Cuboid::new(0.06, 0.68, 0.06));
        for bx in [-0.48_f32, -0.24, 0.0, 0.24, 0.48] {
            c.spawn((
                Mesh3d(bar.clone()),
                MeshMaterial3d(steel_dark.clone()),
                Transform::from_xyz(bx, 0.40, 0.0),
            ));
        }
        // Left & right tapered steel fork tines (+Z forward)
        let tine_mesh = meshes.add(Cuboid::new(0.12, 0.055, 1.14));
        for tx in [-0.30_f32, 0.30] {
            c.spawn((
                Mesh3d(tine_mesh.clone()),
                MeshMaterial3d(steel_dark.clone()),
                Transform::from_xyz(tx, 0.02, 0.58),
            ));
        }
    });

    let forklift_ent = commands
        .spawn((
            Forklift {
                index,
                code: code.into(),
                home_pos,
                phase: ForkliftPhase::Idle,
                target_pallet: None,
                target_rack_slot: None,
                pick_x: 0.0,
                pick_z: 0.0,
                fork_height: 0.22,
                carriage_entity,
                attach_entity,
            },
            VehiclePhysics::forklift(code, 4.8),
            VehicleTag { id: code.into() },
            Transform::from_translation(home_pos).with_rotation(Quat::from_rotation_y(PI)),
            Visibility::default(),
        ))
        .with_children(|fl| {
            // Main lower sculpted body (clean white + maritime blue hood)
            fl.spawn((
                Mesh3d(meshes.add(Cuboid::new(1.18, 0.66, 1.75))),
                MeshMaterial3d(body_white.clone()),
                Transform::from_xyz(0.0, 0.56, -0.05),
            ));
            // Rounded Rear Counterweight (Cuboid + curved cylindrical rear cap)
            fl.spawn((
                Mesh3d(meshes.add(Cuboid::new(1.22, 0.80, 0.50))),
                MeshMaterial3d(body_blue.clone()),
                Transform::from_xyz(0.0, 0.62, -0.78),
            ));
            fl.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.58, 0.78))),
                MeshMaterial3d(body_blue.clone()),
                Transform::from_xyz(0.0, 0.62, -0.96),
            ));
            // Safety accent stripe on counterweight
            fl.spawn((
                Mesh3d(meshes.add(Cuboid::new(1.24, 0.14, 0.58))),
                MeshMaterial3d(safety_amber),
                Transform::from_xyz(0.0, 0.96, -0.82),
            ));
            // Operator seat cushion, backrest & angled steering column + wheel
            fl.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.52, 0.14, 0.46))),
                MeshMaterial3d(steel_dark.clone()),
                Transform::from_xyz(0.0, 0.96, -0.25),
            ));
            fl.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.50, 0.50, 0.12))),
                MeshMaterial3d(steel_dark.clone()),
                Transform::from_xyz(0.0, 1.24, -0.44),
            ));
            fl.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.04, 0.65))),
                MeshMaterial3d(steel_dark.clone()),
                Transform::from_xyz(0.0, 1.15, 0.30)
                    .with_rotation(Quat::from_rotation_x(-0.35)),
            ));
            fl.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.18, 0.04))),
                MeshMaterial3d(steel_dark.clone()),
                Transform::from_xyz(0.0, 1.44, 0.20)
                    .with_rotation(Quat::from_rotation_x(-0.35)),
            ));
            // Roll cage 4 pillars + roof + twin front LED work lights
            let pillar_mesh = meshes.add(Cuboid::new(0.07, 1.28, 0.07));
            for px in [-0.52_f32, 0.52] {
                for pz in [-0.62_f32, 0.46] {
                    fl.spawn((
                        Mesh3d(pillar_mesh.clone()),
                        MeshMaterial3d(steel_dark.clone()),
                        Transform::from_xyz(px, 1.54, pz),
                    ));
                }
                // Front LED work lights mounted on top roll-cage corners
                fl.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.14, 0.12, 0.10))),
                    MeshMaterial3d(worklight_mat.clone()),
                    Transform::from_xyz(px * 0.92, 2.02, 0.52),
                ));
                // Hydraulic tilt cylinders connecting chassis to mast
                fl.spawn((
                    Mesh3d(meshes.add(Cylinder::new(0.045, 0.58))),
                    MeshMaterial3d(rim_silver.clone()),
                    Transform::from_xyz(px * 0.72, 0.72, 0.72)
                        .with_rotation(Quat::from_rotation_x(FRAC_PI_2)),
                ));
            }
            fl.spawn((
                Mesh3d(meshes.add(Cuboid::new(1.14, 0.09, 1.20))),
                MeshMaterial3d(body_blue.clone()),
                Transform::from_xyz(0.0, 2.18, -0.08),
            ));
            // Flashing Amber Safety Beacon on roof
            fl.spawn((
                AmberBeacon {
                    phase: index as f32 * 2.1,
                },
                Mesh3d(meshes.add(Cylinder::new(0.11, 0.18))),
                MeshMaterial3d(beacon_mat),
                Transform::from_xyz(0.0, 2.30, -0.35),
            ));

            // Twin vertical Mast rails + inner hydraulic lift cylinder at front (+Z = +0.98)
            let mast_mesh = meshes.add(Cuboid::new(0.11, 3.90, 0.13));
            for mx in [-0.42_f32, 0.42] {
                fl.spawn((
                    Mesh3d(mast_mesh.clone()),
                    MeshMaterial3d(steel_dark.clone()),
                    Transform::from_xyz(mx, 2.08, 0.98),
                ));
            }
            fl.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.06, 3.6))),
                MeshMaterial3d(rim_silver.clone()),
                Transform::from_xyz(0.0, 1.95, 0.98),
            ));
            // Mast top crossbar
            fl.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.98, 0.13, 0.15))),
                MeshMaterial3d(body_blue),
                Transform::from_xyz(0.0, 3.96, 0.98),
            ));

            // 4 Industrial Tires with metallic rims
            let wheel_mesh = meshes.add(Cylinder::new(0.28, 0.22));
            let rim_mesh = meshes.add(Cylinder::new(0.15, 0.24));
            for wx in [-0.62_f32, 0.62] {
                for wz in [-0.66_f32, 0.64] {
                    fl.spawn((
                        Mesh3d(wheel_mesh.clone()),
                        MeshMaterial3d(steel_dark.clone()),
                        Transform::from_xyz(wx, 0.28, wz)
                            .with_rotation(Quat::from_rotation_z(FRAC_PI_2)),
                    ));
                    fl.spawn((
                        Mesh3d(rim_mesh.clone()),
                        MeshMaterial3d(rim_silver.clone()),
                        Transform::from_xyz(wx, 0.28, wz)
                            .with_rotation(Quat::from_rotation_z(FRAC_PI_2)),
                    ));
                }
            }
        })
        .id();

    // Attach carriage as child of forklift
    commands.entity(carriage_entity).insert(ChildOf(forklift_ent));
}

pub fn update_forklift_system(
    time: Res<Time>,
    config: Res<SimConfig>,
    mut commands: Commands,
    mut registry: ResMut<RackRegistry>,
    mut telemetry: ResMut<SimTelemetry>,
    mut manifest: ResMut<ManifestRegistry>,
    truck_q: Query<(&FlatbedTruck, &GlobalTransform)>,
    mut pallet_q: Query<(Entity, &mut CargoPallet, &GlobalTransform), (Without<Forklift>, Without<ForkCarriage>)>,
    mut forklift_q: Query<
        (Entity, &mut Forklift, &mut VehiclePhysics, &mut Transform),
        (Without<ForkCarriage>, Without<CargoPallet>),
    >,
    vehicle_cache: Res<SpatialVehicleCache>,
    mut carriage_q: Query<&mut Transform, (With<ForkCarriage>, Without<Forklift>, Without<CargoPallet>)>,
) {
    if config.paused {
        return;
    }
    let dt = time.delta_secs();

    let truck_ready = truck_q
        .single()
        .map(|(t, _)| t.phase == TruckPhase::Unloading)
        .unwrap_or(false);

    // Forklifts only yield to each other: the parked truck sits inside their pick corridor.
    let forklift_cache = SpatialVehicleCache {
        bodies: vehicle_cache
            .bodies
            .iter()
            .filter(|b| forklift_q.contains(b.entity))
            .cloned()
            .collect(),
    };

    for (fl_ent, mut fl, mut phys, mut fl_tf) in &mut forklift_q {
        let drive_speed = 4.6;
        let mut drive = |tf: &mut Transform, target: Vec3| -> bool {
            let arrived = drive_with_physics(
                fl_ent, tf, &mut phys, target, drive_speed, dt, true, &forklift_cache,
            );
            if arrived {
                phys.speed = 0.0;
            }
            arrived
        };
        let lift_speed = 2.1;

        match fl.phase {
            ForkliftPhase::Idle => {
                // Lower forks to rest height
                fl.fork_height = (fl.fork_height - lift_speed * dt).max(0.22);

                if config.operation_mode == OperationMode::Outbound {
                    if let Some((slot_idx, pent)) = registry.reserve_next_occupied() {
                        fl.target_pallet = Some(pent);
                        fl.target_rack_slot = Some(slot_idx);
                        fl.phase = ForkliftPhase::OutboundToAisle;
                    }
                } else if truck_ready {
                    // Find an unreserved pallet on the truck
                    let mut chosen_pallet: Option<(Entity, Vec3)> = None;
                    for (pent, pallet, p_gtf) in &pallet_q {
                        if matches!(pallet.state, CargoState::OnTruck { .. }) {
                            chosen_pallet = Some((pent, p_gtf.translation()));
                            break;
                        }
                    }

                    if let Some((pent, world_pos)) = chosen_pallet {
                        if let Some(slot_idx) = registry.reserve_next_empty() {
                            if let Ok((_, mut p_comp, _)) = pallet_q.get_mut(pent) {
                                p_comp.state = CargoState::ReservedByForklift;
                            }
                            fl.target_pallet = Some(pent);
                            fl.target_rack_slot = Some(slot_idx);
                            fl.pick_x = world_pos.x;
                            fl.pick_z = world_pos.z;
                            fl.phase = ForkliftPhase::ToTruckStaging;
                        } else if let Some((slot_idx, rack_pent)) = registry.reserve_next_occupied() {
                            // Racks full while the truck still waits: dispatch one stored pallet
                            // outbound to free a slot, otherwise the truck never finishes unloading.
                            fl.target_pallet = Some(rack_pent);
                            fl.target_rack_slot = Some(slot_idx);
                            fl.phase = ForkliftPhase::OutboundToAisle;
                            telemetry.push_log(format!(
                                "Racks full: {} dispatching stored pallet to free space",
                                fl.code
                            ));
                        }
                    }
                }
            }
            ForkliftPhase::ToTruckStaging => {
                let staging = Vec3::new(fl.pick_x, 0.0, 5.45);
                let arrived = drive(&mut fl_tf, staging);
                if arrived && rotate_towards_yaw(&mut fl_tf, PI, dt) {
                    fl.phase = ForkliftPhase::LiftToTruckBed;
                }
            }
            ForkliftPhase::LiftToTruckBed => {
                let target_h = 1.02;
                let diff = target_h - fl.fork_height;
                if diff.abs() < 0.03 {
                    fl.fork_height = target_h;
                    fl.phase = ForkliftPhase::InsertIntoTruck;
                } else {
                    fl.fork_height += diff.signum() * (lift_speed * dt).min(diff.abs());
                }
            }
            ForkliftPhase::InsertIntoTruck => {
                // Keep forklift chassis cleanly outside the truck flatbed (Z >= 4.65)
                let pick_stop_z = (fl.pick_z + 1.85).max(4.65);
                let target = Vec3::new(fl.pick_x, 0.0, pick_stop_z);
                let (arrived, _) = move_towards_xz(&mut fl_tf, target, 2.2, dt, false);
                if arrived {
                    // Attach pallet to forklift forks!
                    if let Some(pent) = fl.target_pallet {
                        let (pid, mcode) = if let Ok((_, mut p_comp, _)) = pallet_q.get_mut(pent) {
                            p_comp.state = CargoState::CarriedByForklift;
                            (p_comp.id, p_comp.manifest_code.clone())
                        } else {
                            (0, String::new())
                        };
                        manifest.update_item(
                            &mcode,
                            &fl.code,
                            None,
                            "Carried by Forklift",
                            telemetry.sim_seconds,
                        );
                        commands
                            .entity(pent)
                            .insert(ChildOf(fl.attach_entity))
                            .insert(Transform::from_xyz(0.0, 0.02, 0.0));
                        telemetry.push_log(format!(
                            "{} picked {} (Pallet #{}) from flatbed truck",
                            fl.code, mcode, pid
                        ));
                    }
                    fl.phase = ForkliftPhase::BackFromTruck;
                }
            }
            ForkliftPhase::BackFromTruck => {
                let back_pos = Vec3::new(fl.pick_x, 0.0, 7.2);
                let (arrived, _) = move_towards_xz(&mut fl_tf, back_pos, 3.0, dt, false);
                if arrived {
                    fl.phase = ForkliftPhase::ToCenterAisle;
                }
            }
            ForkliftPhase::ToCenterAisle => {
                if let Some(slot_idx) = fl.target_rack_slot {
                    let approach_z = registry.slots[slot_idx].approach_pos.z;
                    // Route via center aisle X = 0.0 (offset slightly per forklift to prevent overlap)
                    let lane_x = if fl.index == 0 { -0.95 } else { 0.95 };
                    let aisle_wp = Vec3::new(lane_x, 0.0, approach_z);
                    let arrived = drive(&mut fl_tf, aisle_wp);
                    if arrived {
                        fl.phase = ForkliftPhase::ToRackFront;
                    }
                } else {
                    fl.phase = ForkliftPhase::ReturnHome;
                }
            }
            ForkliftPhase::ToRackFront => {
                if let Some(slot_idx) = fl.target_rack_slot {
                    let approach = registry.slots[slot_idx].approach_pos;
                    let arrived = drive(&mut fl_tf, approach);
                    // Face South (+Z = yaw 0.0) into the rack bay
                    if arrived && rotate_towards_yaw(&mut fl_tf, 0.0, dt) {
                        fl.phase = ForkliftPhase::LiftToRackTier;
                    }
                } else {
                    fl.phase = ForkliftPhase::ReturnHome;
                }
            }
            ForkliftPhase::LiftToRackTier => {
                if let Some(slot_idx) = fl.target_rack_slot {
                    let target_h = registry.slots[slot_idx].shelf_y + 0.04;
                    let diff = target_h - fl.fork_height;
                    if diff.abs() < 0.03 {
                        fl.fork_height = target_h;
                        fl.phase = ForkliftPhase::InsertIntoRack;
                    } else {
                        fl.fork_height += diff.signum() * (lift_speed * dt).min(diff.abs());
                    }
                }
            }
            ForkliftPhase::InsertIntoRack => {
                if let Some(slot_idx) = fl.target_rack_slot {
                    let slot_pos = registry.slots[slot_idx].position;
                    let slot_code = registry.slots[slot_idx].code.clone();
                    let insert_pos = Vec3::new(slot_pos.x, 0.0, slot_pos.z - 1.65);
                    let (arrived, _) = move_towards_xz(&mut fl_tf, insert_pos, 2.0, dt, false);
                    if arrived {
                        if let Some(pent) = fl.target_pallet.take() {
                            let (pid, mcode) = if let Ok((_, mut p_comp, _)) = pallet_q.get_mut(pent) {
                                p_comp.state = CargoState::StoredOnRack {
                                    rack_slot: slot_idx,
                                };
                                (p_comp.id, p_comp.manifest_code.clone())
                            } else {
                                (0, String::new())
                            };
                            let rack_holder = format!("RACK {}", slot_code);
                            manifest.update_item(
                                &mcode,
                                &rack_holder,
                                Some(&rack_holder),
                                "Stored in Warehouse Inventory",
                                telemetry.sim_seconds,
                            );
                            // Detach from forklift and place cleanly on the storage rack shelf
                            commands
                                .entity(pent)
                                .remove::<ChildOf>()
                                .insert(Transform::from_translation(slot_pos));
                            registry.mark_occupied(slot_idx, pent);
                            telemetry.record_stored(&mcode);
                            telemetry.push_log(format!(
                                "{} stored {} (Pallet #{}) into {}",
                                fl.code, mcode, pid, slot_code
                            ));
                        }
                        fl.phase = ForkliftPhase::BackFromRack;
                    }
                }
            }
            ForkliftPhase::BackFromRack => {
                if let Some(slot_idx) = fl.target_rack_slot {
                    let approach = registry.slots[slot_idx].approach_pos;
                    let (arrived, _) = move_towards_xz(&mut fl_tf, approach, 2.8, dt, false);
                    if arrived {
                        fl.target_rack_slot = None;
                        fl.phase = ForkliftPhase::ReturnHome;
                    }
                } else {
                    fl.phase = ForkliftPhase::ReturnHome;
                }
            }
            ForkliftPhase::OutboundToAisle => {
                if let Some(slot_idx) = fl.target_rack_slot {
                    let approach_z = registry.slots[slot_idx].approach_pos.z;
                    let lane_x = if fl.index == 0 { -0.95 } else { 0.95 };
                    let aisle_wp = Vec3::new(lane_x, 0.0, approach_z);
                    let arrived = drive(&mut fl_tf, aisle_wp);
                    if arrived {
                        fl.phase = ForkliftPhase::OutboundToRackFront;
                    }
                } else {
                    fl.phase = ForkliftPhase::ReturnHome;
                }
            }
            ForkliftPhase::OutboundToRackFront => {
                if let Some(slot_idx) = fl.target_rack_slot {
                    let approach = registry.slots[slot_idx].approach_pos;
                    let arrived = drive(&mut fl_tf, approach);
                    if arrived && rotate_towards_yaw(&mut fl_tf, 0.0, dt) {
                        fl.phase = ForkliftPhase::OutboundLiftToTier;
                    }
                } else {
                    fl.phase = ForkliftPhase::ReturnHome;
                }
            }
            ForkliftPhase::OutboundLiftToTier => {
                if let Some(slot_idx) = fl.target_rack_slot {
                    let target_h = registry.slots[slot_idx].shelf_y;
                    let diff = target_h - fl.fork_height;
                    if diff.abs() < 0.03 {
                        fl.fork_height = target_h;
                        fl.phase = ForkliftPhase::OutboundPickFromRack;
                    } else {
                        fl.fork_height += diff.signum() * (lift_speed * dt).min(diff.abs());
                    }
                } else {
                    fl.phase = ForkliftPhase::ReturnHome;
                }
            }
            ForkliftPhase::OutboundPickFromRack => {
                if let Some(slot_idx) = fl.target_rack_slot {
                    let slot_pos = registry.slots[slot_idx].position;
                    let slot_code = registry.slots[slot_idx].code.clone();
                    let pick_pos = Vec3::new(slot_pos.x, 0.0, slot_pos.z - 1.65);
                    let (arrived, _) = move_towards_xz(&mut fl_tf, pick_pos, 2.2, dt, false);
                    if arrived {
                        if let Some(pent) = fl.target_pallet {
                            let pid = if let Ok((_, mut p_comp, _)) = pallet_q.get_mut(pent) {
                                p_comp.state = CargoState::CarriedByForklift;
                                p_comp.id
                            } else {
                                0
                            };
                            commands
                                .entity(pent)
                                .insert(ChildOf(fl.attach_entity))
                                .insert(Transform::from_xyz(0.0, 0.02, 0.0));
                            registry.release_slot(slot_idx);
                            telemetry.push_log(format!(
                                "{} pulled Pallet #{} from {} for Outbound",
                                fl.code, pid, slot_code
                            ));
                        }
                        fl.target_rack_slot = None;
                        fl.phase = ForkliftPhase::OutboundCarryToApron;
                    }
                } else {
                    fl.phase = ForkliftPhase::ReturnHome;
                }
            }
            ForkliftPhase::OutboundCarryToApron => {
                let drop_x = if fl.index == 0 { -3.8 } else { 1.4 };
                let apron_target = Vec3::new(drop_x, 0.0, 6.2);
                let arrived = drive(&mut fl_tf, apron_target);
                if arrived {
                    if let Some(pent) = fl.target_pallet.take() {
                        if let Ok((_, p_comp, _)) = pallet_q.get(pent) {
                            telemetry.record_removed(&p_comp.manifest_code);
                            manifest.update_item(
                                &p_comp.manifest_code,
                                "OUTBOUND",
                                Some("OUTBOUND DISPATCH"),
                                "Dispatched Outbound",
                                telemetry.sim_seconds,
                            );
                        }
                        commands.entity(pent).despawn();
                        telemetry.outbound_dispatched += 1;
                        let total = telemetry.outbound_dispatched;
                        telemetry.push_log(format!(
                            "{} dispatched Outbound shipment #{} at BAY-01",
                            fl.code, total
                        ));
                    }
                    fl.phase = ForkliftPhase::ReturnHome;
                }
            }
            ForkliftPhase::ReturnHome => {
                fl.fork_height = (fl.fork_height - lift_speed * dt).max(0.22);
                let home = fl.home_pos;
                let arrived = drive(&mut fl_tf, home);
                if arrived && rotate_towards_yaw(&mut fl_tf, PI, dt) {
                    fl.phase = ForkliftPhase::Idle;
                }
            }
        }

        // Ease the mast toward carry height instead of snapping it
        let carry_goal = match fl.phase {
            ForkliftPhase::BackFromTruck => Some(1.24), // slight lift off the deck
            ForkliftPhase::ToCenterAisle
            | ForkliftPhase::ToRackFront
            | ForkliftPhase::OutboundCarryToApron => Some(0.42), // safe carry height
            _ => None,
        };
        if let Some(goal) = carry_goal {
            let diff = goal - fl.fork_height;
            fl.fork_height += diff.signum() * (lift_speed * dt).min(diff.abs());
        }

        // Update carriage vertical lift height
        if let Ok(mut c_tf) = carriage_q.get_mut(fl.carriage_entity) {
            c_tf.translation.y = fl.fork_height;
        }

        // Update live telemetry status for this forklift
        if fl.index == 0 {
            telemetry.fl1_status = fl.phase.label().into();
        } else {
            telemetry.fl2_status = fl.phase.label().into();
        }
    }
}
