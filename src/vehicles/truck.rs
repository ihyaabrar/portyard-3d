use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;
use std::sync::OnceLock;
use crate::cargo::{spawn_pallet_on_parent, CargoKind, CargoPallet, CargoState};
use crate::manifest::{CargoCategory, ManifestRegistry};
use crate::physics::VehiclePhysics;
use crate::simulation::{SimConfig, SimTelemetry};
use crate::vehicles::{SpinWheel, VehicleTag};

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

/// Meshes and materials shared by every truck, built once from the mesh kit.
struct TruckAssets {
    body: Handle<Mesh>,
    metal: Handle<Mesh>,
    glass: Handle<Mesh>,
    head_lights: Handle<Mesh>,
    tail_lights: Handle<Mesh>,
    wheel: Handle<Mesh>,
    side_board: Handle<Mesh>,
    tailgate: Handle<Mesh>,
    paint: Handle<StandardMaterial>,
    chrome: Handle<StandardMaterial>,
    glass_mat: Handle<StandardMaterial>,
    head_mat: Handle<StandardMaterial>,
    tail_mat: Handle<StandardMaterial>,
}

static TRUCK_ASSETS: OnceLock<TruckAssets> = OnceLock::new();

const CAB_WHITE: Color = Color::srgb(0.97, 0.98, 1.0);
const LIVERY_BLUE: Color = Color::srgb(0.02, 0.42, 0.68);
const FRAME_DARK: Color = Color::srgb(0.16, 0.19, 0.23);
const RUBBER: Color = Color::srgb(0.07, 0.08, 0.09);
const STEEL: Color = Color::srgb(0.80, 0.84, 0.88);

/// Axle positions along the truck and the side offset of the outer tyre.
const WHEEL_XS: [f32; 3] = [2.25, -1.45, -2.55];
const WHEEL_Z: f32 = 1.14;

impl TruckAssets {
    fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        use crate::meshkit::{wheel, Kit};
        let at = Transform::from_xyz;

        // Painted body: chassis, cab shell, livery, deck, bulkhead, fenders and fixed sideboard
        let mut body = Kit::new();
        for z in [-0.42_f32, 0.42] {
            body.cube(Vec3::new(6.9, 0.30, 0.16), Vec3::new(-0.1, 0.70, z), FRAME_DARK);
        }
        for x in [-3.2_f32, -2.0, -0.8, 0.4, 1.6, 2.9] {
            body.cube(Vec3::new(0.12, 0.18, 0.84), Vec3::new(x, 0.70, 0.0), FRAME_DARK);
        }
        body.bevel(Vec3::new(2.0, 1.36, 2.26), 0.10, at(2.35, 2.16, 0.0), CAB_WHITE);
        body.bevel(Vec3::new(2.04, 0.62, 2.30), 0.06, at(2.35, 1.20, 0.0), LIVERY_BLUE);
        body.bevel(
            Vec3::new(1.5, 0.46, 2.0),
            0.08,
            at(2.10, 3.05, 0.0).with_rotation(Quat::from_rotation_z(-0.24)),
            LIVERY_BLUE,
        );
        body.bevel(Vec3::new(0.32, 0.44, 2.38), 0.06, at(3.42, 0.80, 0.0), FRAME_DARK);
        body.cube(Vec3::new(0.10, 0.66, 1.56), Vec3::new(3.37, 1.36, 0.0), FRAME_DARK);
        for side in [-1.0_f32, 1.0] {
            let z = side * 1.135;
            // Door shut lines
            body.cube(Vec3::new(0.025, 1.55, 0.02), Vec3::new(1.95, 1.72, z), FRAME_DARK);
            body.cube(Vec3::new(0.025, 1.55, 0.02), Vec3::new(3.02, 1.72, z), FRAME_DARK);
            body.cube(Vec3::new(1.07, 0.025, 0.02), Vec3::new(2.485, 0.96, z), FRAME_DARK);
            // Front fender over the steer axle, mudguards over the rear pair, mudflaps
            body.bevel(Vec3::new(1.12, 0.10, 0.40), 0.03, at(2.25, 1.0, side * WHEEL_Z), FRAME_DARK);
            body.bevel(Vec3::new(2.30, 0.08, 0.80), 0.03, at(-2.0, 1.0, side * 0.96), FRAME_DARK);
            body.cube(Vec3::new(0.03, 0.52, 0.46), Vec3::new(-3.2, 0.58, side * WHEEL_Z), RUBBER);
            // Battery box on one side, air tank on the other
            if side < 0.0 {
                body.bevel(Vec3::new(0.85, 0.42, 0.34), 0.04, at(0.55, 0.66, -0.98), FRAME_DARK);
            } else {
                body.rod_x(0.13, 0.9, Vec3::new(-0.6, 0.62, 0.72), FRAME_DARK);
            }
        }
        // Flatbed: steel base, timber planks, stake pockets, headboard with ribs
        body.cube(Vec3::new(4.65, 0.12, 2.38), Vec3::new(-1.08, 0.93, 0.0), FRAME_DARK);
        for p in 0..8 {
            let tone = if p % 2 == 0 {
                Color::srgb(0.64, 0.55, 0.44)
            } else {
                Color::srgb(0.57, 0.48, 0.38)
            };
            let z = -1.04 + p as f32 * 0.297;
            body.cube(Vec3::new(4.60, 0.06, 0.28), Vec3::new(-1.08, 1.02, z), tone);
        }
        for x in [-3.0_f32, -1.9, -0.8, 0.3] {
            for side in [-1.0_f32, 1.0] {
                body.cube(Vec3::new(0.10, 0.14, 0.06), Vec3::new(x, 0.90, side * 1.2), FRAME_DARK);
            }
        }
        body.bevel(Vec3::new(0.12, 1.05, 2.38), 0.03, at(1.20, 1.56, 0.0), CAB_WHITE);
        for z in [-0.8_f32, 0.0, 0.8] {
            body.cube(Vec3::new(0.06, 1.0, 0.08), Vec3::new(1.13, 1.56, z), LIVERY_BLUE);
        }
        body.cube(Vec3::new(4.65, 0.52, 0.10), Vec3::new(-1.08, 1.30, -1.16), LIVERY_BLUE);
        body.cube(Vec3::new(4.65, 0.06, 0.12), Vec3::new(-1.08, 1.56, -1.16), FRAME_DARK);
        // Rear number plate
        body.cube(Vec3::new(0.03, 0.18, 0.52), Vec3::new(-3.5, 0.62, 0.0), CAB_WHITE);
        body.cube(Vec3::new(0.035, 0.06, 0.40), Vec3::new(-3.5, 0.62, 0.0), FRAME_DARK);

        // Bright metal: grille slats, bumper trim, fuel tank, exhaust, mirrors, steps, underride bar
        let mut metal = Kit::new();
        for gy in [1.12_f32, 1.24, 1.36, 1.48, 1.60] {
            metal.cube(Vec3::new(0.06, 0.05, 1.46), Vec3::new(3.43, gy, 0.0), STEEL);
        }
        metal.cube(Vec3::new(0.06, 0.08, 2.30), Vec3::new(3.60, 0.94, 0.0), STEEL);
        metal.rod_x(0.28, 1.25, Vec3::new(0.55, 0.66, 0.98), STEEL);
        for x in [0.15_f32, 0.95] {
            metal.part(
                Torus::new(0.27, 0.31).mesh().minor_resolution(6).major_resolution(16),
                at(x, 0.66, 0.98).with_rotation(Quat::from_rotation_z(FRAC_PI_2)),
                FRAME_DARK,
            );
        }
        metal.rod_y(0.08, 2.4, Vec3::new(1.28, 2.15, -1.02), STEEL);
        metal.rod_y(0.11, 0.8, Vec3::new(1.28, 2.4, -1.02), Color::srgb(0.55, 0.58, 0.62));
        metal.cube(Vec3::new(0.22, 0.22, 2.30), Vec3::new(-3.48, 0.50, 0.0), STEEL);
        for side in [-1.0_f32, 1.0] {
            metal.rod_z(0.025, 0.34, Vec3::new(3.18, 2.30, side * 1.28), FRAME_DARK);
            metal.bevel(Vec3::new(0.10, 0.48, 0.20), 0.03, at(3.12, 2.10, side * 1.44), FRAME_DARK);
            for (y, x) in [(0.62_f32, 2.75_f32), (0.88, 2.78)] {
                metal.cube(Vec3::new(0.42, 0.05, 0.20), Vec3::new(x, y, side * 1.04), STEEL);
            }
            // Door handle
            metal.cube(Vec3::new(0.18, 0.05, 0.05), Vec3::new(2.85, 1.70, side * 1.15), STEEL);
        }

        // Windscreen in two panes, door windows, rear cab window
        let mut glass = Kit::new();
        for z in [-0.52_f32, 0.52] {
            glass.cube(Vec3::new(0.06, 0.86, 0.98), Vec3::new(3.36, 2.30, z), Color::WHITE);
        }
        for side in [-1.0_f32, 1.0] {
            glass.cube(Vec3::new(0.92, 0.66, 0.04), Vec3::new(2.50, 2.32, side * 1.14), Color::WHITE);
        }
        glass.cube(Vec3::new(0.04, 0.50, 1.40), Vec3::new(1.34, 2.36, 0.0), Color::WHITE);

        let mut head = Kit::new();
        for z in [-0.84_f32, 0.84] {
            head.bevel(Vec3::new(0.10, 0.22, 0.36), 0.03, at(3.44, 1.10, z), Color::WHITE);
        }
        for z in [-0.55_f32, 0.0, 0.55] {
            head.cube(Vec3::new(0.12, 0.09, 0.14), Vec3::new(3.0, 3.26, z), Color::WHITE);
        }
        let mut tail = Kit::new();
        for z in [-0.84_f32, 0.84] {
            tail.bevel(Vec3::new(0.08, 0.20, 0.34), 0.03, at(-3.52, 0.82, z), Color::WHITE);
        }

        let mut side_board = Kit::new();
        side_board.cube(Vec3::new(4.62, 0.52, 0.10), Vec3::new(0.0, 0.26, 0.0), LIVERY_BLUE);
        side_board.cube(Vec3::new(4.62, 0.06, 0.12), Vec3::new(0.0, 0.52, 0.0), FRAME_DARK);
        for x in [-1.6_f32, 0.0, 1.6] {
            side_board.cube(Vec3::new(0.05, 0.44, 0.12), Vec3::new(x, 0.26, 0.0), FRAME_DARK);
        }
        let mut tailgate = Kit::new();
        tailgate.cube(Vec3::new(0.10, 0.52, 2.36), Vec3::new(0.0, 0.26, 0.0), CAB_WHITE);
        tailgate.cube(Vec3::new(0.12, 0.06, 2.36), Vec3::new(0.0, 0.52, 0.0), FRAME_DARK);
        for z in [-0.9_f32, 0.9] {
            tailgate.cube(Vec3::new(0.12, 0.30, 0.08), Vec3::new(0.0, 0.26, z), FRAME_DARK);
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
            glass: meshes.add(glass.build()),
            head_lights: meshes.add(head.build()),
            tail_lights: meshes.add(tail.build()),
            wheel: meshes.add(wheel(0.46, 0.32, 0.58, RUBBER, STEEL)),
            side_board: meshes.add(side_board.build()),
            tailgate: meshes.add(tailgate.build()),
            paint: materials.add(vertex_painted(0.38, 0.12)),
            chrome: materials.add(vertex_painted(0.22, 0.85)),
            glass_mat: materials.add(StandardMaterial {
                base_color: Color::srgb(0.10, 0.20, 0.32),
                perceptual_roughness: 0.06,
                metallic: 0.45,
                ..default()
            }),
            head_mat: materials.add(StandardMaterial {
                base_color: Color::srgb(1.0, 0.98, 0.88),
                emissive: LinearRgba::new(2.2, 2.1, 1.6, 1.0),
                ..default()
            }),
            tail_mat: materials.add(StandardMaterial {
                base_color: Color::srgb(0.92, 0.14, 0.14),
                emissive: LinearRgba::new(2.0, 0.15, 0.15, 1.0),
                ..default()
            }),
        }
    }
}

pub fn spawn_truck_entity(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    number: u32,
) -> Entity {
    let a = TRUCK_ASSETS.get_or_init(|| TruckAssets::new(meshes, materials));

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
            truck.spawn((Mesh3d(a.body.clone()), MeshMaterial3d(a.paint.clone())));
            truck.spawn((Mesh3d(a.metal.clone()), MeshMaterial3d(a.chrome.clone())));
            truck.spawn((Mesh3d(a.glass.clone()), MeshMaterial3d(a.glass_mat.clone())));
            truck.spawn((Mesh3d(a.head_lights.clone()), MeshMaterial3d(a.head_mat.clone())));
            truck.spawn((Mesh3d(a.tail_lights.clone()), MeshMaterial3d(a.tail_mat.clone())));

            // Hinged South Sideboard (opens downward toward warehouse so forklifts can pick!)
            truck
                .spawn((
                    TruckSideBoard,
                    Transform::from_xyz(-1.08, 1.04, 1.16),
                    Visibility::default(),
                ))
                .with_children(|pivot| {
                    pivot.spawn((Mesh3d(a.side_board.clone()), MeshMaterial3d(a.paint.clone())));
                });

            // Hinged Rear Tailgate (at local X = -3.40)
            truck
                .spawn((
                    TruckTailgate,
                    Transform::from_xyz(-3.40, 1.04, 0.0),
                    Visibility::default(),
                ))
                .with_children(|pivot| {
                    pivot.spawn((Mesh3d(a.tailgate.clone()), MeshMaterial3d(a.paint.clone())));
                });

            // Single tyres on the steer axle, twin tyres on both rear axles
            for (i, wx) in WHEEL_XS.into_iter().enumerate() {
                let offsets: &[f32] = if i == 0 { &[WHEEL_Z] } else { &[WHEEL_Z, WHEEL_Z - 0.34] };
                for side in [-1.0_f32, 1.0] {
                    for &wz in offsets {
                        truck.spawn((
                            TruckWheel,
                            SpinWheel::new(0.46),
                            Mesh3d(a.wheel.clone()),
                            // Matte paint: a metallic finish turns the black rubber silver
                            MeshMaterial3d(a.paint.clone()),
                            Transform::from_xyz(wx, 0.46, side * wz),
                        ));
                    }
                }
            }
        })
        .id()
}

// Spawns 6 cargo pallets cleanly onto the truck flatbed deck (2 rows x 3 cols).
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
