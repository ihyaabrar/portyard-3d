use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI};
use std::sync::OnceLock;
use crate::cargo::{CargoPallet, CargoState};
use crate::environment::racks::RackRegistry;
use crate::manifest::ManifestRegistry;
use crate::physics::{drive_with_physics, SpatialVehicleCache, VehiclePhysics};
use crate::simulation::{OperationMode, SimConfig, SimTelemetry};
use crate::vehicles::truck::{FlatbedTruck, TruckPhase};
use crate::vehicles::{move_towards_xz, rotate_towards_yaw, AmberBeacon, SpinWheel, VehicleTag};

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

/// Meshes and materials shared by both forklifts, built once from the mesh kit.
struct ForkliftAssets {
    body: Handle<Mesh>,
    metal: Handle<Mesh>,
    lights: Handle<Mesh>,
    carriage: Handle<Mesh>,
    drive_wheel: Handle<Mesh>,
    steer_wheel: Handle<Mesh>,
    paint: Handle<StandardMaterial>,
    chrome: Handle<StandardMaterial>,
    light_mat: Handle<StandardMaterial>,
}

static FORKLIFT_ASSETS: OnceLock<ForkliftAssets> = OnceLock::new();

impl ForkliftAssets {
    fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        use crate::meshkit::{wheel, Kit};
        let white = Color::srgb(0.97, 0.98, 1.0);
        let blue = Color::srgb(0.03, 0.45, 0.72);
        let amber = Color::srgb(0.96, 0.68, 0.10);
        let steel = Color::srgb(0.16, 0.20, 0.25);
        let rubber = Color::srgb(0.07, 0.08, 0.09);
        let silver = Color::srgb(0.84, 0.88, 0.92);
        let hi_vis = Color::srgb(0.80, 0.92, 0.12);
        let skin = Color::srgb(0.84, 0.64, 0.50);
        let trousers = Color::srgb(0.14, 0.18, 0.26);
        let at = Transform::from_xyz;

        // Painted chassis, counterweight, seat, overhead guard, mast and operator
        let mut body = Kit::new();
        body.bevel(Vec3::new(1.10, 0.62, 1.66), 0.08, at(0.0, 0.56, -0.02), white);
        body.bevel(Vec3::new(1.14, 0.16, 1.40), 0.04, at(0.0, 0.30, 0.0), steel);
        body.bevel(Vec3::new(1.0, 0.10, 0.72), 0.03, at(0.0, 0.92, -0.50), blue);
        body.bevel(Vec3::new(1.20, 0.78, 0.46), 0.08, at(0.0, 0.62, -0.80), blue);
        body.part(
            Cylinder::new(0.60, 0.78).mesh().resolution(24),
            at(0.0, 0.62, -0.98).with_scale(Vec3::new(1.0, 1.0, 0.55)),
            blue,
        );
        body.bevel(Vec3::new(1.24, 0.12, 0.60), 0.03, at(0.0, 0.92, -0.86), amber);
        body.cube(Vec3::new(0.24, 0.16, 0.06), Vec3::new(0.0, 0.42, -1.33), steel);
        // Dash cowl, seat, backrest
        body.bevel(Vec3::new(0.90, 0.34, 0.18), 0.05, at(0.0, 1.04, 0.36), steel);
        body.bevel(Vec3::new(0.50, 0.12, 0.46), 0.05, at(0.0, 0.98, -0.25), rubber);
        body.bevel(
            Vec3::new(0.48, 0.50, 0.12),
            0.05,
            at(0.0, 1.26, -0.48).with_rotation(Quat::from_rotation_x(-0.14)),
            rubber,
        );
        // Overhead guard: four posts, perimeter frame and roof slats
        for x in [-0.52_f32, 0.52] {
            body.cube(Vec3::new(0.07, 1.28, 0.07), Vec3::new(x, 1.54, 0.46), steel);
            body.part(
                Cuboid::new(0.07, 1.30, 0.07),
                at(x, 1.54, -0.66).with_rotation(Quat::from_rotation_x(0.12)),
                steel,
            );
            body.cube(Vec3::new(0.07, 0.07, 1.24), Vec3::new(x, 2.18, -0.08), steel);
        }
        for z in [0.50_f32, -0.66] {
            body.cube(Vec3::new(1.12, 0.07, 0.07), Vec3::new(0.0, 2.18, z), steel);
        }
        for s in 0..5 {
            let z = 0.34 - s as f32 * 0.22;
            body.cube(Vec3::new(1.04, 0.04, 0.06), Vec3::new(0.0, 2.19, z), blue);
        }
        // Mast: outer C-channels, slimmer inner channels, cross ties and top header
        for side in [-1.0_f32, 1.0] {
            let x = side * 0.42;
            body.cube(Vec3::new(0.04, 3.90, 0.13), Vec3::new(x, 2.08, 0.98), steel);
            for dz in [-0.055_f32, 0.055] {
                body.cube(Vec3::new(0.11, 3.90, 0.03), Vec3::new(x - side * 0.035, 2.08, 0.98 + dz), steel);
            }
            body.cube(Vec3::new(0.06, 3.50, 0.09), Vec3::new(side * 0.32, 2.20, 0.98), steel);
        }
        body.cube(Vec3::new(0.98, 0.13, 0.15), Vec3::new(0.0, 3.96, 0.98), blue);
        body.cube(Vec3::new(0.80, 0.08, 0.10), Vec3::new(0.0, 1.30, 0.98), steel);
        body.cube(Vec3::new(0.80, 0.10, 0.10), Vec3::new(0.0, 0.34, 0.98), steel);
        // Lift chains running over the header
        for x in [-0.14_f32, 0.14] {
            body.cube(Vec3::new(0.05, 2.4, 0.03), Vec3::new(x, 2.70, 1.05), rubber);
        }
        // Operator in hi-vis vest and hard hat, hands on the wheel
        body.bevel(Vec3::new(0.40, 0.50, 0.26), 0.06, at(0.0, 1.32, -0.28), hi_vis);
        body.part(Sphere::new(0.12).mesh().uv(14, 8), at(0.0, 1.70, -0.26), skin);
        body.part(
            Sphere::new(0.14).mesh().uv(14, 8),
            at(0.0, 1.76, -0.26).with_scale(Vec3::new(1.0, 0.62, 1.05)),
            white,
        );
        body.part(
            Cylinder::new(0.17, 0.02).mesh().resolution(16),
            at(0.0, 1.73, -0.24),
            white,
        );
        for x in [-0.20_f32, 0.20] {
            body.part(
                Cuboid::new(0.09, 0.09, 0.44),
                at(x, 1.36, -0.08).with_rotation(Quat::from_rotation_x(0.45)),
                hi_vis,
            );
            body.cube(Vec3::new(0.13, 0.12, 0.42), Vec3::new(x * 0.55, 1.08, -0.06), trousers);
            body.cube(Vec3::new(0.12, 0.36, 0.12), Vec3::new(x * 0.55, 0.92, 0.16), trousers);
        }

        // Bright metal: steering column and wheel, levers, tilt and lift cylinders, LPG bottle
        let mut metal = Kit::new();
        metal.part(
            Cylinder::new(0.035, 0.62).mesh().resolution(10),
            at(0.0, 1.16, 0.30).with_rotation(Quat::from_rotation_x(-0.40)),
            steel,
        );
        metal.part(
            Torus::new(0.14, 0.18).mesh().minor_resolution(8).major_resolution(20),
            at(0.0, 1.43, 0.19).with_rotation(Quat::from_rotation_x(-0.40)),
            steel,
        );
        for (i, x) in [0.18_f32, 0.26, 0.34].into_iter().enumerate() {
            metal.rod_y(0.012, 0.28, Vec3::new(x, 1.32, 0.40), steel);
            let knob = if i == 0 { amber } else { rubber };
            metal.part(Sphere::new(0.03).mesh().uv(8, 6), at(x, 1.47, 0.40), knob);
        }
        for x in [-0.37_f32, 0.37] {
            metal.rod_z(0.045, 0.58, Vec3::new(x, 0.72, 0.70), silver);
        }
        metal.rod_y(0.06, 3.6, Vec3::new(0.0, 1.95, 0.92), silver);
        metal.rod_x(0.06, 0.70, Vec3::new(0.0, 3.86, 1.05), steel);
        metal.rod_x(0.17, 0.74, Vec3::new(0.0, 1.24, -0.86), silver);
        for x in [-0.3_f32, 0.3] {
            metal.part(
                Torus::new(0.16, 0.20).mesh().minor_resolution(6).major_resolution(14),
                at(x, 1.24, -0.86).with_rotation(Quat::from_rotation_z(FRAC_PI_2)),
                steel,
            );
        }
        metal.rod_y(0.03, 0.16, Vec3::new(0.40, 1.24, -0.86), amber);

        let mut lights = Kit::new();
        for x in [-0.48_f32, 0.48] {
            lights.bevel(Vec3::new(0.14, 0.12, 0.10), 0.02, at(x, 2.02, 0.52), Color::WHITE);
        }
        lights.bevel(Vec3::new(0.10, 0.08, 0.04), 0.01, at(0.0, 0.70, -1.34), Color::WHITE);

        // Carriage plate, load backrest grid and L-shaped forged tines
        let mut carriage = Kit::new();
        carriage.cube(Vec3::new(1.06, 0.30, 0.06), Vec3::new(0.0, 0.20, -0.02), steel);
        carriage.cube(Vec3::new(1.06, 0.10, 0.08), Vec3::new(0.0, 0.72, 0.0), steel);
        for bx in [-0.48_f32, -0.24, 0.0, 0.24, 0.48] {
            carriage.cube(Vec3::new(0.06, 0.68, 0.06), Vec3::new(bx, 0.40, 0.0), steel);
        }
        for tx in [-0.30_f32, 0.30] {
            carriage.cube(Vec3::new(0.12, 0.56, 0.05), Vec3::new(tx, 0.30, 0.035), steel);
            carriage.bevel(Vec3::new(0.12, 0.055, 1.14), 0.015, at(tx, 0.02, 0.58), steel);
            carriage.cube(Vec3::new(0.12, 0.05, 0.08), Vec3::new(tx, 0.34, -0.03), amber);
        }

        let vertex_painted = |roughness: f32, metallic: f32| StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: roughness,
            metallic,
            ..default()
        };
        Self {
            body: meshes.add(body.build()),
            metal: meshes.add(metal.build()),
            lights: meshes.add(lights.build()),
            carriage: meshes.add(carriage.build()),
            drive_wheel: meshes.add(wheel(0.30, 0.24, 0.55, rubber, silver)),
            steer_wheel: meshes.add(wheel(0.25, 0.20, 0.55, rubber, silver)),
            paint: materials.add(vertex_painted(0.40, 0.15)),
            chrome: materials.add(vertex_painted(0.25, 0.75)),
            light_mat: materials.add(StandardMaterial {
                base_color: Color::srgb(1.0, 0.98, 0.90),
                emissive: LinearRgba::new(2.0, 1.9, 1.5, 1.0),
                ..default()
            }),
        }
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
    let a = FORKLIFT_ASSETS.get_or_init(|| ForkliftAssets::new(meshes, materials));
    // Each beacon blinks on its own phase, so it keeps a material of its own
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

    commands.entity(carriage_entity).with_children(|c| {
        c.spawn((Mesh3d(a.carriage.clone()), MeshMaterial3d(a.chrome.clone())));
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
            fl.spawn((Mesh3d(a.body.clone()), MeshMaterial3d(a.paint.clone())));
            fl.spawn((Mesh3d(a.metal.clone()), MeshMaterial3d(a.chrome.clone())));
            fl.spawn((Mesh3d(a.lights.clone()), MeshMaterial3d(a.light_mat.clone())));
            // Flashing Amber Safety Beacon on the guard roof
            fl.spawn((
                AmberBeacon {
                    phase: index as f32 * 2.1,
                },
                Mesh3d(meshes.add(Cylinder::new(0.11, 0.18))),
                MeshMaterial3d(beacon_mat),
                Transform::from_xyz(0.0, 2.30, -0.35),
            ));
            // Wide drive tyres under the mast, narrower steer tyres under the counterweight
            let axle = Quat::from_rotation_y(FRAC_PI_2);
            for wx in [-0.62_f32, 0.62] {
                fl.spawn((
                    SpinWheel::new(0.30),
                    Mesh3d(a.drive_wheel.clone()),
                    MeshMaterial3d(a.paint.clone()),
                    Transform::from_xyz(wx, 0.30, 0.64).with_rotation(axle),
                ));
                fl.spawn((
                    SpinWheel::new(0.25),
                    Mesh3d(a.steer_wheel.clone()),
                    MeshMaterial3d(a.paint.clone()),
                    Transform::from_xyz(wx * 0.92, 0.25, -0.66).with_rotation(axle),
                ));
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

                // Outbound dispatches stored pallets first; with the racks empty a waiting
                // truck is still unloaded, or it would sit at the bay forever
                let dispatching = config.operation_mode == OperationMode::Outbound
                    && match registry.reserve_next_occupied() {
                        Some((slot_idx, pent)) => {
                            fl.target_pallet = Some(pent);
                            fl.target_rack_slot = Some(slot_idx);
                            fl.phase = ForkliftPhase::OutboundToAisle;
                            true
                        }
                        None => false,
                    };
                if !dispatching && truck_ready {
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
