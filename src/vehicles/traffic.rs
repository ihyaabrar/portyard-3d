use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;
use crate::cargo::CargoPallet;
use crate::environment::racks::RackRegistry;
use crate::manifest::{CargoCategory, ManifestRegistry};
use crate::physics::{drive_with_physics, SpatialVehicleCache, VehiclePhysics};
use crate::simulation::{SimConfig, SimTelemetry};
use crate::vehicles::{SpinWheel, VehicleTag};

#[derive(Clone, Debug)]
pub struct RouteStop {
    pub pos: Vec3,
    pub dwell_secs: f32,
    pub status_label: &'static str,
    pub manifest_event: Option<(&'static str, CargoCategory, &'static str, &'static str)>,
}

#[derive(Component)]
pub struct YardTrafficVehicle {
    pub code: String,
    pub speed: f32,
    pub stops: Vec<RouteStop>,
    pub current_idx: usize,
    pub dwell_timer: f32,
    pub cargo_code: Option<String>,
}

pub fn spawn_yard_traffic(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let white_clean = materials.add(StandardMaterial {
        base_color: Color::srgb(0.98, 0.99, 1.0),
        perceptual_roughness: 0.28,
        metallic: 0.15,
        ..default()
    });
    let maritime_blue = materials.add(StandardMaterial {
        base_color: Color::srgb(0.02, 0.42, 0.68),
        perceptual_roughness: 0.32,
        metallic: 0.35,
        ..default()
    });
    let sky_blue = materials.add(StandardMaterial {
        base_color: Color::srgb(0.14, 0.64, 0.90),
        perceptual_roughness: 0.32,
        metallic: 0.25,
        ..default()
    });
    let safety_amber = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.64, 0.08),
        perceptual_roughness: 0.38,
        ..default()
    });
    let silver_steel = materials.add(StandardMaterial {
        base_color: Color::srgb(0.84, 0.88, 0.92),
        metallic: 0.78,
        perceptual_roughness: 0.25,
        ..default()
    });
    // Vertex-coloured wheels need a matte base so the tyres stay black
    let wheel_paint = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.6,
        metallic: 0.1,
        ..default()
    });
    let chassis_dark = materials.add(StandardMaterial {
        base_color: Color::srgb(0.16, 0.20, 0.25),
        perceptual_roughness: 0.75,
        ..default()
    });
    let glass_dark = materials.add(StandardMaterial {
        base_color: Color::srgb(0.09, 0.20, 0.33),
        perceptual_roughness: 0.08,
        metallic: 0.5,
        ..default()
    });
    let headlight_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.98, 0.88),
        emissive: LinearRgba::new(2.0, 1.9, 1.4, 1.0),
        ..default()
    });

    // =========================================================================
    // 1. REEFER-01: Cold-Chain Box Truck (Cold Storage <-> South Dispatch)
    // =========================================================================
    let reefer_stops = vec![
        RouteStop {
            pos: Vec3::new(25.4, 0.0, 29.6),
            dwell_secs: 0.0,
            status_label: "Heading to Cold Storage",
            manifest_event: None,
        },
        RouteStop {
            pos: Vec3::new(25.4, 0.0, 7.6),
            dwell_secs: 0.0,
            status_label: "Approaching Cold Storage",
            manifest_event: None,
        },
        // Line up on the middle dock door, then drive in through it
        RouteStop {
            pos: Vec3::new(42.0, 0.0, 6.2),
            dwell_secs: 0.0,
            status_label: "Approaching Cold Storage",
            manifest_event: None,
        },
        RouteStop {
            pos: Vec3::new(42.0, 0.0, 13.5),
            dwell_secs: 3.5,
            status_label: "Loading at Cold Storage",
            manifest_event: Some(("load", CargoCategory::Pallet, "COLD STORAGE", "SOUTH DISPATCH")),
        },
        RouteStop {
            pos: Vec3::new(42.0, 0.0, 6.2),
            dwell_secs: 0.0,
            status_label: "Transit -> South Warehouse",
            manifest_event: None,
        },
        RouteStop {
            pos: Vec3::new(25.4, 0.0, 7.6),
            dwell_secs: 0.0,
            status_label: "Transit -> South Warehouse",
            manifest_event: None,
        },
        RouteStop {
            pos: Vec3::new(25.4, 0.0, 29.6),
            dwell_secs: 0.0,
            status_label: "Transit -> South Warehouse",
            manifest_event: None,
        },
        RouteStop {
            pos: Vec3::new(3.5, 0.0, 29.6),
            dwell_secs: 0.0,
            status_label: "Transit -> South Warehouse",
            manifest_event: None,
        },
        RouteStop {
            pos: Vec3::new(3.5, 0.0, 36.0),
            dwell_secs: 0.0,
            status_label: "Delivering South Dispatch",
            manifest_event: None,
        },
        RouteStop {
            pos: Vec3::new(3.5, 0.0, 43.0),
            dwell_secs: 3.0,
            status_label: "Delivering South Dispatch",
            manifest_event: Some(("drop", CargoCategory::Pallet, "COLD STORAGE", "SOUTH DISPATCH")),
        },
        RouteStop {
            pos: Vec3::new(3.5, 0.0, 36.0),
            dwell_secs: 0.0,
            status_label: "Heading to Cold Storage",
            manifest_event: None,
        },
        RouteStop {
            pos: Vec3::new(3.5, 0.0, 29.6),
            dwell_secs: 0.0,
            status_label: "Heading to Cold Storage",
            manifest_event: None,
        },
    ];

    commands
        .spawn((
            YardTrafficVehicle {
                code: "REEFER-01".into(),
                speed: 7.2,
                stops: reefer_stops,
                current_idx: 1,
                dwell_timer: 0.0,
                cargo_code: None,
            },
            VehiclePhysics::truck("REEFER-01", 7.2),
            VehicleTag {
                id: "REEFER-01".into(),
            },
            Transform::from_xyz(25.4, 0.0, 29.6),
            Visibility::default(),
        ))
        .with_children(|v| {
            spawn_chassis_and_wheels(v, &mut meshes, &chassis_dark, &wheel_paint);
            v.spawn((
                Mesh3d(meshes.add(Cuboid::new(2.1, 2.0, 1.85))),
                MeshMaterial3d(white_clean.clone()),
                Transform::from_xyz(0.0, 1.75, 2.3),
            ));
            v.spawn((
                Mesh3d(meshes.add(Cuboid::new(1.9, 0.85, 0.14))),
                MeshMaterial3d(glass_dark.clone()),
                Transform::from_xyz(0.0, 2.15, 3.22),
            ));
            v.spawn((
                Mesh3d(meshes.add(Cuboid::new(2.3, 2.45, 4.7))),
                MeshMaterial3d(white_clean.clone()),
                Transform::from_xyz(0.0, 2.18, -1.15),
            ));
            v.spawn((
                Mesh3d(meshes.add(Cuboid::new(2.34, 0.36, 4.74))),
                MeshMaterial3d(sky_blue.clone()),
                Transform::from_xyz(0.0, 2.65, -1.15),
            ));
            v.spawn((
                Mesh3d(meshes.add(Cuboid::new(1.3, 0.72, 0.55))),
                MeshMaterial3d(silver_steel.clone()),
                Transform::from_xyz(0.0, 2.95, 1.32),
            ));
            spawn_front_headlights(v, &mut meshes, &headlight_mat, 3.25);
        });

    // =========================================================================
    // 2. TANKER-01: Oil & Liquid Fuel Tanker (Fuel Depot -> Rail Oil Arm -> Factory)
    // =========================================================================
    let tanker_stops = vec![
        RouteStop {
            pos: Vec3::new(-25.4, 0.0, 42.5),
            dwell_secs: 0.0,
            status_label: "Entering Fuel Depot",
            manifest_event: None,
        },
        RouteStop {
            pos: Vec3::new(-35.5, 0.0, 42.5),
            dwell_secs: 3.5,
            status_label: "Filling Oil at Fuel Depot",
            manifest_event: Some(("load", CargoCategory::OilDrum, "FUEL & OIL DEPOT", "RAIL OIL TANK CAR")),
        },
        RouteStop {
            pos: Vec3::new(-25.4, 0.0, 42.5),
            dwell_secs: 0.0,
            status_label: "Hauling Oil -> Rail Station",
            manifest_event: None,
        },
        RouteStop {
            pos: Vec3::new(-25.4, 0.0, 68.5),
            dwell_secs: 3.5,
            status_label: "Pumping Oil to Rail Arm",
            manifest_event: Some(("drop", CargoCategory::OilDrum, "FUEL & OIL DEPOT", "RAIL OIL TANK CAR")),
        },
        RouteStop {
            pos: Vec3::new(-25.4, 0.0, 17.5),
            dwell_secs: 3.0,
            status_label: "Delivering Oil to Factory",
            manifest_event: None,
        },
    ];

    commands
        .spawn((
            YardTrafficVehicle {
                code: "TANKER-01".into(),
                speed: 6.4,
                stops: tanker_stops,
                current_idx: 1,
                dwell_timer: 0.0,
                cargo_code: None,
            },
            VehiclePhysics::truck("TANKER-01", 6.4),
            VehicleTag {
                id: "TANKER-01".into(),
            },
            Transform::from_xyz(-25.4, 0.0, 42.5),
            Visibility::default(),
        ))
        .with_children(|v| {
            spawn_chassis_and_wheels(v, &mut meshes, &chassis_dark, &wheel_paint);
            v.spawn((
                Mesh3d(meshes.add(Cuboid::new(2.1, 2.0, 1.85))),
                MeshMaterial3d(maritime_blue.clone()),
                Transform::from_xyz(0.0, 1.75, 2.3),
            ));
            v.spawn((
                Mesh3d(meshes.add(Cuboid::new(1.9, 0.85, 0.14))),
                MeshMaterial3d(glass_dark.clone()),
                Transform::from_xyz(0.0, 2.15, 3.22),
            ));
            v.spawn((
                Mesh3d(meshes.add(Cylinder::new(1.05, 4.75))),
                MeshMaterial3d(silver_steel.clone()),
                Transform::from_xyz(0.0, 1.98, -1.15)
                    .with_rotation(Quat::from_rotation_x(FRAC_PI_2)),
            ));
            v.spawn((
                Mesh3d(meshes.add(Cylinder::new(1.09, 0.72))),
                MeshMaterial3d(safety_amber.clone()),
                Transform::from_xyz(0.0, 1.98, -1.15)
                    .with_rotation(Quat::from_rotation_x(FRAC_PI_2)),
            ));
            spawn_front_headlights(v, &mut meshes, &headlight_mat, 3.25);
        });

    // =========================================================================
    // 3. RAIL-TRK-01: Inventory -> Intermodal Rail Station Cargo Shuttle!
    // =========================================================================
    let rail_trk_stops = vec![
        RouteStop {
            pos: Vec3::new(14.0, 0.0, 5.0),
            dwell_secs: 3.5,
            status_label: "Loading from Warehouse Inventory",
            manifest_event: Some(("load", CargoCategory::Pallet, "WAREHOUSE INVENTORY", "RAIL STATION RMG-01")),
        },
        RouteStop {
            pos: Vec3::new(22.6, 0.0, 5.0),
            dwell_secs: 0.0,
            status_label: "Exiting Warehouse -> East Rd",
            manifest_event: None,
        },
        RouteStop {
            pos: Vec3::new(22.6, 0.0, 67.2),
            dwell_secs: 0.0,
            status_label: "Heading to Rail Station",
            manifest_event: None,
        },
        RouteStop {
            pos: Vec3::new(4.0, 0.0, 67.2),
            dwell_secs: 4.0,
            status_label: "Unloading at Rail Crane RMG-01",
            manifest_event: Some(("drop", CargoCategory::Pallet, "WAREHOUSE INVENTORY", "RAIL STATION RMG-01")),
        },
        RouteStop {
            pos: Vec3::new(-22.6, 0.0, 67.2),
            dwell_secs: 0.0,
            status_label: "Returning via West Ave",
            manifest_event: None,
        },
        RouteStop {
            pos: Vec3::new(-22.6, 0.0, 32.4),
            dwell_secs: 0.0,
            status_label: "Returning to Warehouse",
            manifest_event: None,
        },
        RouteStop {
            pos: Vec3::new(22.6, 0.0, 32.4),
            dwell_secs: 0.0,
            status_label: "Approaching Warehouse Bay",
            manifest_event: None,
        },
        RouteStop {
            pos: Vec3::new(22.6, 0.0, 5.0),
            dwell_secs: 0.0,
            status_label: "Docking Warehouse Outbound",
            manifest_event: None,
        },
    ];

    commands
        .spawn((
            YardTrafficVehicle {
                code: "RAIL-TRK-01".into(),
                speed: 7.8,
                stops: rail_trk_stops,
                current_idx: 1,
                dwell_timer: 0.0,
                cargo_code: None,
            },
            VehiclePhysics::truck("RAIL-TRK-01", 7.8),
            VehicleTag {
                id: "RAIL-TRK-01".into(),
            },
            Transform::from_xyz(14.0, 0.0, 5.0),
            Visibility::default(),
        ))
        .with_children(|v| {
            spawn_chassis_and_wheels(v, &mut meshes, &chassis_dark, &wheel_paint);
            v.spawn((
                Mesh3d(meshes.add(Cuboid::new(1.98, 1.98, 1.7))),
                MeshMaterial3d(white_clean),
                Transform::from_xyz(0.0, 1.74, 2.35),
            ));
            v.spawn((
                Mesh3d(meshes.add(Cuboid::new(1.80, 0.82, 0.14))),
                MeshMaterial3d(glass_dark),
                Transform::from_xyz(0.0, 2.12, 3.20),
            ));
            // Container cargo box with amber rail-intermodal band
            v.spawn((
                Mesh3d(meshes.add(Cuboid::new(2.22, 2.15, 4.75))),
                MeshMaterial3d(maritime_blue),
                Transform::from_xyz(0.0, 2.02, -1.15),
            ));
            v.spawn((
                Mesh3d(meshes.add(Cuboid::new(2.26, 0.28, 4.78))),
                MeshMaterial3d(safety_amber),
                Transform::from_xyz(0.0, 2.55, -1.15),
            ));
            spawn_front_headlights(v, &mut meshes, &headlight_mat, 3.24);
        });

    spawn_delivery_van(&mut commands, &mut meshes, &mut materials, &mut images, &wheel_paint);
}

/// VAN-01: parts van shuttling from the assembly plant's west shutter to the dispatch
/// warehouse dock at x -3.5, through the yard's driveways and the west avenue.
fn spawn_delivery_van(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
    wheel_mat: &Handle<StandardMaterial>,
) {
    use crate::meshkit::{wheel, Kit};
    let stop = |x: f32, z: f32, dwell_secs: f32, status_label: &'static str| RouteStop {
        pos: Vec3::new(x, 0.0, z),
        dwell_secs,
        status_label,
        manifest_event: None,
    };
    let stops = vec![
        stop(-50.0, 4.4, 0.0, "Returning to Plant"),
        stop(-50.0, 6.6, 0.0, "Entering Assembly Plant"),
        RouteStop {
            manifest_event: Some(("load", CargoCategory::Pallet, "ASSEMBLY PLANT", "SOUTH DISPATCH")),
            ..stop(-50.0, 13.0, 3.5, "Loading at Assembly Plant")
        },
        stop(-50.0, 6.6, 0.0, "Hauling Parts -> Dispatch"),
        stop(-50.0, 4.4, 0.0, "Hauling Parts -> Dispatch"),
        stop(-22.6, 4.4, 0.0, "Hauling Parts -> Dispatch"),
        stop(-22.6, 29.6, 0.0, "Hauling Parts -> Dispatch"),
        stop(-3.5, 29.6, 0.0, "Hauling Parts -> Dispatch"),
        stop(-3.5, 36.0, 0.0, "Docking South Dispatch"),
        RouteStop {
            manifest_event: Some(("drop", CargoCategory::Pallet, "ASSEMBLY PLANT", "SOUTH DISPATCH")),
            ..stop(-3.5, 43.0, 3.0, "Unloading at Dispatch")
        },
        stop(-3.5, 36.0, 0.0, "Returning to Plant"),
        stop(-3.5, 32.4, 0.0, "Returning to Plant"),
        stop(-25.4, 32.4, 0.0, "Returning to Plant"),
        stop(-25.4, 4.4, 0.0, "Returning to Plant"),
    ];

    // Box van facing +Z: chassis, cargo box, sloped cab, livery band, glass and lamps
    let orange = Color::srgb(0.95, 0.47, 0.12);
    let white = Color::srgb(0.97, 0.98, 1.0);
    let dark = Color::srgb(0.16, 0.19, 0.23);
    let mut body = Kit::new();
    body.cube(Vec3::new(1.7, 0.25, 5.0), Vec3::new(0.0, 0.55, 0.0), dark);
    body.bevel(Vec3::new(2.0, 2.0, 3.5), 0.08, Transform::from_xyz(0.0, 1.75, -0.75), white);
    body.cube(Vec3::new(2.03, 0.3, 3.52), Vec3::new(0.0, 1.25, -0.75), orange);
    body.bevel(Vec3::new(2.0, 1.25, 1.5), 0.12, Transform::from_xyz(0.0, 1.3, 1.75), white);
    body.bevel(
        Vec3::new(1.9, 0.9, 0.9),
        0.12,
        Transform::from_xyz(0.0, 2.1, 1.35).with_rotation(Quat::from_rotation_x(-0.5)),
        white,
    );
    body.cube(Vec3::new(1.95, 0.22, 0.12), Vec3::new(0.0, 0.7, 2.52), dark);
    for x in [-0.98_f32, 0.98] {
        body.bevel(Vec3::new(0.06, 0.22, 0.14), 0.02, Transform::from_xyz(x * 1.06, 1.9, 1.95), dark);
    }
    // Rear doors split line and handles
    body.cube(Vec3::new(0.03, 1.8, 0.02), Vec3::new(0.0, 1.75, -2.51), dark);
    let mut glass = Kit::new();
    glass.part(
        Cuboid::new(1.7, 0.7, 0.04),
        Transform::from_xyz(0.0, 2.1, 1.82).with_rotation(Quat::from_rotation_x(-0.5)),
        Color::WHITE,
    );
    for x in [-1.0_f32, 1.0] {
        glass.cube(Vec3::new(0.04, 0.5, 0.8), Vec3::new(x * 1.01, 1.95, 1.55), Color::WHITE);
    }
    let mut lamps = Kit::new();
    for x in [-0.7_f32, 0.7] {
        lamps.cube(Vec3::new(0.32, 0.16, 0.05), Vec3::new(x, 1.0, 2.52), Color::WHITE);
    }
    let mut tail = Kit::new();
    for x in [-0.85_f32, 0.85] {
        tail.cube(Vec3::new(0.14, 0.4, 0.05), Vec3::new(x, 1.3, -2.52), Color::WHITE);
    }

    let paint = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.38,
        metallic: 0.12,
        ..default()
    });
    let van = commands
        .spawn((
            YardTrafficVehicle {
                code: "VAN-01".into(),
                speed: 7.5,
                stops,
                current_idx: 1,
                dwell_timer: 0.0,
                cargo_code: None,
            },
            VehiclePhysics::truck("VAN-01", 7.5),
            VehicleTag { id: "VAN-01".into() },
            Transform::from_xyz(-50.0, 0.0, 4.4),
            Visibility::default(),
        ))
        .with_children(|v| {
            v.spawn((Mesh3d(meshes.add(body.build())), MeshMaterial3d(paint.clone())));
            v.spawn((
                Mesh3d(meshes.add(glass.build())),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::srgb(0.09, 0.20, 0.33),
                    perceptual_roughness: 0.08,
                    metallic: 0.5,
                    ..default()
                })),
            ));
            v.spawn((
                Mesh3d(meshes.add(lamps.build())),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::srgb(1.0, 0.98, 0.88),
                    emissive: LinearRgba::new(2.0, 1.9, 1.4, 1.0),
                    ..default()
                })),
            ));
            v.spawn((
                Mesh3d(meshes.add(tail.build())),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::srgb(0.92, 0.14, 0.14),
                    emissive: LinearRgba::new(2.0, 0.15, 0.15, 1.0),
                    ..default()
                })),
            ));
            let w = meshes.add(wheel(0.36, 0.24, 0.5, Color::srgb(0.08, 0.09, 0.10), Color::WHITE));
            for wz in [1.6_f32, -1.6] {
                for wx in [-0.9_f32, 0.9] {
                    v.spawn((
                        SpinWheel::new(0.36),
                        Mesh3d(w.clone()),
                        MeshMaterial3d(wheel_mat.clone()),
                        Transform::from_xyz(wx, 0.36, wz).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
                    ));
                }
            }
        })
        .id();

    // Livery lettering on both sides of the cargo box
    let name = crate::labels::make_label(meshes, materials, images, "PORTYARD PARTS", Color::srgb(0.02, 0.42, 0.68), 0.26);
    crate::labels::spawn_label(commands, &name, Vec3::new(1.02, 1.85, -0.75), crate::labels::FACE_POS_X, Some(van));
    crate::labels::spawn_label(commands, &name, Vec3::new(-1.02, 1.85, -0.75), crate::labels::FACE_NEG_X, Some(van));
}

fn spawn_chassis_and_wheels(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut ResMut<Assets<Mesh>>,
    chassis_dark: &Handle<StandardMaterial>,
    rim_mat: &Handle<StandardMaterial>,
) {
    parent.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.95, 0.34, 6.7))),
        MeshMaterial3d(chassis_dark.clone()),
        Transform::from_xyz(0.0, 0.66, -0.1),
    ));
    let wheel = meshes.add(crate::meshkit::wheel(
        0.45,
        0.32,
        0.5,
        Color::srgb(0.08, 0.09, 0.10),
        Color::WHITE,
    ));
    for wz in [2.15_f32, -1.45, -2.55] {
        for wx in [-1.10_f32, 1.10] {
            parent.spawn((
                SpinWheel::new(0.45),
                Mesh3d(wheel.clone()),
                MeshMaterial3d(rim_mat.clone()),
                Transform::from_xyz(wx, 0.45, wz).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
            ));
        }
    }
}

fn spawn_front_headlights(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut ResMut<Assets<Mesh>>,
    headlight_mat: &Handle<StandardMaterial>,
    z_front: f32,
) {
    let hl = meshes.add(Cuboid::new(0.32, 0.20, 0.10));
    for hx in [-0.75_f32, 0.75] {
        parent.spawn((
            Mesh3d(hl.clone()),
            MeshMaterial3d(headlight_mat.clone()),
            Transform::from_xyz(hx, 1.05, z_front),
        ));
    }
}

pub fn update_yard_traffic(
    mut commands: Commands,
    mut registry: ResMut<RackRegistry>,
    pallet_q: Query<&CargoPallet>,
    time: Res<Time>,
    config: Res<SimConfig>,
    cache: Res<SpatialVehicleCache>,
    mut telemetry: ResMut<SimTelemetry>,
    mut manifest: ResMut<ManifestRegistry>,
    mut query: Query<(Entity, &mut YardTrafficVehicle, &mut VehiclePhysics, &mut Transform)>,
) {
    if config.paused {
        return;
    }
    let dt = time.delta_secs();

    for (entity, mut vehicle, mut phys, mut tf) in &mut query {
        if vehicle.stops.is_empty() {
            continue;
        }
        let idx = vehicle.current_idx % vehicle.stops.len();
        let target_pos = vehicle.stops[idx].pos;
        let status_label = vehicle.stops[idx].status_label;
        let dwell = vehicle.stops[idx].dwell_secs;
        let event_info = vehicle.stops[idx].manifest_event;

        let mut waiting_for_stock = false;
        if vehicle.dwell_timer > 0.0 {
            phys.speed = 0.0;
            phys.yield_reason = None;
            vehicle.dwell_timer -= dt;
            if vehicle.dwell_timer <= 0.0 {
                vehicle.current_idx = (idx + 1) % vehicle.stops.len();
            }
        } else {
            let arrived = drive_with_physics(
                entity,
                &mut tf,
                &mut phys,
                target_pos,
                vehicle.speed,
                dt,
                true,
                &cache,
            );
            if arrived {
                if let Some((action, cat, origin, dest)) = event_info {
                    if action == "load" && origin == "WAREHOUSE INVENTORY" {
                        // Pull a real pallet out of the racks; wait at the bay while inventory is empty
                        match registry.reserve_next_occupied() {
                            Some((slot, pent)) => {
                                registry.release_slot(slot);
                                let code = pallet_q
                                    .get(pent)
                                    .map(|p| p.manifest_code.clone())
                                    .unwrap_or_default();
                                commands.entity(pent).despawn();
                                telemetry.record_removed(&code);
                                manifest.update_item(
                                    &code,
                                    &vehicle.code,
                                    Some(dest),
                                    &format!("In Transit on {}", vehicle.code),
                                    telemetry.sim_seconds,
                                );
                                telemetry.push_log(format!(
                                    "{} pulled {} from warehouse racks -> {}",
                                    vehicle.code, code, dest
                                ));
                                vehicle.cargo_code = Some(code);
                            }
                            None => waiting_for_stock = true,
                        }
                    } else if action == "load" {
                        let code = manifest.register_item(
                            cat,
                            origin,
                            dest,
                            &vehicle.code,
                            format!("In Transit on {}", vehicle.code),
                            telemetry.sim_seconds,
                        );
                        telemetry.push_log(format!(
                            "{} loaded {} from {} -> {}",
                            vehicle.code, code, origin, dest
                        ));
                        vehicle.cargo_code = Some(code);
                    } else if action == "drop" {
                        if let Some(code) = vehicle.cargo_code.take() {
                            manifest.update_item(
                                &code,
                                dest,
                                None,
                                format!("Delivered to {}", dest).as_str(),
                                telemetry.sim_seconds,
                            );
                            if origin == "WAREHOUSE INVENTORY" {
                                // Staged for RMG-01 to load onto the next freight train
                                telemetry.rail_platform.push(code.clone());
                            }
                            telemetry.push_log(format!(
                                "{} delivered {} to {}",
                                vehicle.code, code, dest
                            ));
                        }
                    }
                }

                if waiting_for_stock {
                    // stay at the stop and retry next frame
                } else if dwell > 0.0 {
                    vehicle.dwell_timer = dwell;
                } else {
                    vehicle.current_idx = (idx + 1) % vehicle.stops.len();
                }
            }
        }

        let live_text = if waiting_for_stock {
            "Waiting for Warehouse Stock".to_string()
        } else if let Some(ref blocker) = phys.yield_reason {
            format!("Yielding -> {}", blocker)
        } else {
            status_label.into()
        };

        match vehicle.code.as_str() {
            "REEFER-01" => telemetry.reefer_status = live_text,
            "TANKER-01" => telemetry.tanker_status = live_text,
            "RAIL-TRK-01" => telemetry.shuttle_status = live_text,
            "VAN-01" => telemetry.van_status = live_text,
            _ => {}
        }
    }
}
