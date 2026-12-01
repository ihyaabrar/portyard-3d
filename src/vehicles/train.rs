use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;
use crate::environment::rail_station::MAIN_TRACK_Z;
use crate::manifest::{CargoCategory, ManifestRegistry};
use crate::simulation::{SimConfig, SimTelemetry};
use crate::meshkit::Kit;
use crate::vehicles::{SpinWheel, VehicleTag};

const TRAIN_SPAWN_X: f32 = -138.0;
const TRAIN_STATION_X: f32 = 16.0;
const TRAIN_EXIT_X: f32 = 158.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TrainPhase {
    Arriving,
    LoadingAtStation,
    Departing,
    WaitingNext,
}

impl TrainPhase {
    pub fn label(self) -> &'static str {
        match self {
            Self::Arriving => "Arriving at Rail Station",
            Self::LoadingAtStation => "Loading Containers & Oil",
            Self::Departing => "Departing Eastbound",
            Self::WaitingNext => "Scheduled Next Train",
        }
    }
}

#[derive(Component)]
pub struct FreightTrain {
    pub number: u32,
    pub phase: TrainPhase,
    pub speed: f32,
    pub load_timer: f32,
    pub loaded_cars: usize,
    pub wait_timer: f32,
    pub cargo_slots: Vec<Entity>,
}

pub fn spawn_freight_train(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut telemetry: ResMut<SimTelemetry>,
) {
    let maritime_blue = materials.add(StandardMaterial {
        base_color: Color::srgb(0.02, 0.42, 0.68),
        perceptual_roughness: 0.30,
        metallic: 0.42,
        ..default()
    });
    let sky_blue = materials.add(StandardMaterial {
        base_color: Color::srgb(0.14, 0.64, 0.90),
        perceptual_roughness: 0.32,
        ..default()
    });
    let paint = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.42,
        metallic: 0.2,
        ..default()
    });
    let polished = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.22,
        metallic: 0.82,
        ..default()
    });
    let glass_dark = materials.add(StandardMaterial {
        base_color: Color::srgb(0.08, 0.19, 0.32),
        perceptual_roughness: 0.08,
        metallic: 0.55,
        ..default()
    });
    let headlight_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.98, 0.88),
        emissive: LinearRgba::new(2.6, 2.5, 1.8, 1.0),
        ..default()
    });

    // Spawn 3 conditional container loads on the 3 flatcars
    let flatcar_xs = [-12.0_f32, -21.5, -31.0];
    let container_mesh = meshes.add(crate::meshkit::container(6.8, 2.25, 2.35));
    let mut cargo_slots = Vec::with_capacity(3);
    for (idx, &fx) in flatcar_xs.iter().enumerate() {
        let mat = if idx == 1 {
            sky_blue.clone()
        } else {
            maritime_blue.clone()
        };
        let slot_ent = commands
            .spawn((
                Mesh3d(container_mesh.clone()),
                MeshMaterial3d(mat),
                Transform::from_xyz(fx, 2.25, 0.0),
                Visibility::Hidden,
            ))
            .id();
        let codes = crate::labels::container_codes(&mut meshes, &mut materials, &mut images);
        crate::labels::spawn_container_code(&mut commands, &codes[(idx + 2) % codes.len()], slot_ent, 6.8, 2.25, 2.35);
        cargo_slots.push(slot_ent);
    }

    let tank_x = -40.5_f32;
    let bogie = meshes.add(bogie_mesh());
    let wheelset = meshes.add(wheelset_mesh());
    let locomotive = meshes.add(locomotive_mesh());
    let flatcar = meshes.add(flatcar_mesh());
    let tank_frame = meshes.add(tank_car_frame_mesh());
    let tank_shell = meshes.add(tank_shell_mesh());
    let loco_glass = meshes.add(locomotive_glass_mesh());

    let train_root = commands
        .spawn((
            FreightTrain {
                number: 1,
                phase: TrainPhase::Arriving,
                speed: 14.0,
                load_timer: 0.0,
                loaded_cars: 0,
                wait_timer: 0.0,
                cargo_slots: cargo_slots.clone(),
            },
            VehicleTag {
                id: "TRAIN-01".into(),
            },
            Transform::from_xyz(TRAIN_SPAWN_X, 0.32, MAIN_TRACK_Z),
            Visibility::default(),
        ))
        .with_children(|tr| {
            // Diesel-electric road switcher at local X = 0 (cab and short hood forward)
            tr.spawn((Mesh3d(locomotive), MeshMaterial3d(paint.clone())));
            tr.spawn((Mesh3d(loco_glass), MeshMaterial3d(glass_dark)));
            for hz in [-0.75_f32, 0.75] {
                tr.spawn((
                    Mesh3d(meshes.add(Cylinder::new(0.16, 0.12))),
                    MeshMaterial3d(headlight_mat.clone()),
                    Transform::from_xyz(5.98, 1.62, hz)
                        .with_rotation(Quat::from_rotation_z(FRAC_PI_2)),
                ));
            }
            let mut bogie_xs = vec![-3.6_f32, 3.6];

            // Three container flatcars
            for &fx in &flatcar_xs {
                tr.spawn((
                    Mesh3d(flatcar.clone()),
                    MeshMaterial3d(paint.clone()),
                    Transform::from_xyz(fx, 0.0, 0.0),
                ));
                bogie_xs.extend([fx - 3.0, fx + 3.0]);
            }

            // Liquid oil tank car at the rear, lined up with the oil loading arm
            tr.spawn((
                Mesh3d(tank_frame),
                MeshMaterial3d(paint.clone()),
                Transform::from_xyz(tank_x, 0.0, 0.0),
            ));
            tr.spawn((
                Mesh3d(tank_shell),
                MeshMaterial3d(polished),
                Transform::from_xyz(tank_x, 0.0, 0.0),
            ));
            bogie_xs.extend([tank_x - 3.0, tank_x + 3.0]);

            for bx in bogie_xs {
                tr.spawn((
                    Mesh3d(bogie.clone()),
                    MeshMaterial3d(paint.clone()),
                    Transform::from_xyz(bx, 0.0, 0.0),
                ));
                for dx in [-0.75_f32, 0.75] {
                    tr.spawn((
                        SpinWheel::new(0.38),
                        Mesh3d(wheelset.clone()),
                        MeshMaterial3d(paint.clone()),
                        Transform::from_xyz(bx + dx, 0.38, 0.0),
                    ));
                }
            }
        })
        .id();

    {
        use crate::labels::{make_label, spawn_label, FACE_NEG_Z, FACE_POS_Z};
        let number = make_label(&mut meshes, &mut materials, &mut images, "PY 2401", Color::srgb(0.02, 0.42, 0.68), 0.3);
        let road = make_label(&mut meshes, &mut materials, &mut images, "PORTYARD RAIL", Color::WHITE, 0.28);
        let mark = make_label(&mut meshes, &mut materials, &mut images, "PYTX 7701", Color::srgb(0.18, 0.22, 0.27), 0.26);
        for (z, yaw) in [(1.0_f32, FACE_POS_Z), (-1.0, FACE_NEG_Z)] {
            spawn_label(&mut commands, &number, Vec3::new(3.4, 2.1, z * 1.36), yaw, Some(train_root));
            spawn_label(&mut commands, &road, Vec3::new(-2.2, 1.42, z * 1.075), yaw, Some(train_root));
            spawn_label(&mut commands, &mark, Vec3::new(tank_x - 2.0, 2.8, z * 1.24), yaw, Some(train_root));
        }
    }

    for slot in cargo_slots {
        commands.entity(slot).insert(ChildOf(train_root));
    }

    telemetry.push_log("TRAIN-01 approaching Intermodal Rail Station from West".into());
}

const LOCO_WHITE: Color = Color::srgb(0.97, 0.98, 1.0);
const LOCO_BLUE: Color = Color::srgb(0.02, 0.42, 0.68);
const RAIL_STEEL: Color = Color::srgb(0.16, 0.20, 0.26);
const SAFETY_YELLOW: Color = Color::srgb(0.95, 0.70, 0.10);

/// Two-axle bogie frame: side frames with coil springs, brake cylinders and bolster.
/// The wheelsets are separate entities so they can spin.
fn bogie_mesh() -> Mesh {
    let mut k = Kit::new();
    let dark = Color::srgb(0.12, 0.14, 0.17);
    for side in [-1.0_f32, 1.0] {
        k.bevel(Vec3::new(2.5, 0.34, 0.12), 0.04, Transform::from_xyz(0.0, 0.50, side * 1.0), RAIL_STEEL);
        for dx in [-0.22_f32, 0.0, 0.22] {
            k.rod_y(0.07, 0.26, Vec3::new(dx, 0.56, side * 0.9), dark);
        }
        // Brake cylinder
        k.rod_x(0.08, 0.35, Vec3::new(0.0, 0.30, side * 0.62), dark);
    }
    k.cube(Vec3::new(0.40, 0.24, 2.0), Vec3::new(0.0, 0.66, 0.0), RAIL_STEEL);
    k.build()
}

/// One axle with its two flanged wheels, centred on the axle so it can spin in place.
/// A dark web plate on each wheel makes the rotation readable.
fn wheelset_mesh() -> Mesh {
    let mut k = Kit::new();
    let dark = Color::srgb(0.12, 0.14, 0.17);
    let wheel_steel = Color::srgb(0.55, 0.58, 0.62);
    k.rod_z(0.07, 2.1, Vec3::ZERO, dark);
    for side in [-1.0_f32, 1.0] {
        k.rod_z(0.38, 0.14, Vec3::new(0.0, 0.0, side * 0.82), wheel_steel);
        k.rod_z(0.43, 0.03, Vec3::new(0.0, 0.0, side * 0.74), wheel_steel);
        k.rod_z(0.12, 0.18, Vec3::new(0.0, 0.0, side * 0.86), dark);
        k.cube(Vec3::new(0.08, 0.2, 0.16), Vec3::new(0.0, 0.22, side * 0.84), dark);
    }
    k.build()
}

fn locomotive_mesh() -> Mesh {
    let mut k = Kit::new();
    let at = Transform::from_xyz;
    // Underframe with yellow sill stripe and walkway deck
    k.cube(Vec3::new(11.6, 0.45, 2.75), Vec3::new(0.0, 0.85, 0.0), RAIL_STEEL);
    for side in [-1.0_f32, 1.0] {
        k.cube(Vec3::new(11.6, 0.08, 0.03), Vec3::new(0.0, 0.92, side * 1.39), SAFETY_YELLOW);
    }
    k.cube(Vec3::new(11.4, 0.05, 2.70), Vec3::new(0.0, 1.10, 0.0), Color::srgb(0.30, 0.33, 0.37));
    // Fuel tank slung between the bogies
    k.bevel(Vec3::new(4.0, 0.70, 1.9), 0.12, at(0.0, 0.42, 0.0), RAIL_STEEL);
    // Long hood with louvres, door seams and a blue lower band
    k.bevel(Vec3::new(7.2, 2.15, 2.1), 0.10, at(-1.7, 2.2, 0.0), LOCO_WHITE);
    k.cube(Vec3::new(7.22, 0.42, 2.12), Vec3::new(-1.7, 1.42, 0.0), LOCO_BLUE);
    for side in [-1.0_f32, 1.0] {
        for d in 0..6 {
            let x = -4.9 + d as f32 * 1.25;
            k.cube(Vec3::new(0.025, 1.6, 0.02), Vec3::new(x, 2.3, side * 1.055), RAIL_STEEL);
        }
        for g in 0..3 {
            let x = -4.4 + g as f32 * 1.25;
            for l in 0..5 {
                k.cube(
                    Vec3::new(0.7, 0.04, 0.02),
                    Vec3::new(x, 2.55 + l as f32 * 0.12, side * 1.06),
                    RAIL_STEEL,
                );
            }
        }
        // Handrail with posts along the walkway, end steps
        k.rod_x(0.03, 11.0, Vec3::new(0.0, 2.05, side * 1.30), SAFETY_YELLOW);
        for p in 0..10 {
            k.rod_y(0.025, 0.95, Vec3::new(-5.4 + p as f32 * 1.2, 1.58, side * 1.30), SAFETY_YELLOW);
        }
        for x in [-5.6_f32, 5.6] {
            for (y, dz) in [(0.55_f32, 0.0_f32), (0.30, 0.05)] {
                k.cube(Vec3::new(0.5, 0.05, 0.25), Vec3::new(x, y, side * (1.25 + dz)), SAFETY_YELLOW);
            }
        }
    }
    // Roof fans, dynamic brake hatch, exhaust stack
    for x in [-4.6_f32, -3.3] {
        k.rod_y(0.45, 0.10, Vec3::new(x, 3.32, 0.0), RAIL_STEEL);
        k.rod_y(0.40, 0.11, Vec3::new(x, 3.33, 0.0), Color::srgb(0.08, 0.09, 0.1));
    }
    k.cube(Vec3::new(1.6, 0.18, 1.6), Vec3::new(-1.4, 3.36, 0.0), RAIL_STEEL);
    k.bevel(Vec3::new(0.5, 0.30, 0.35), 0.04, at(0.3, 3.40, 0.0), RAIL_STEEL);
    // Cab with roof, short hood nose sloping to the front
    k.bevel(Vec3::new(2.4, 2.75, 2.68), 0.12, at(3.4, 2.45, 0.0), LOCO_WHITE);
    k.cube(Vec3::new(2.42, 0.42, 2.70), Vec3::new(3.4, 1.42, 0.0), LOCO_BLUE);
    k.bevel(Vec3::new(2.55, 0.18, 2.78), 0.06, at(3.4, 3.88, 0.0), LOCO_BLUE);
    k.rod_x(0.05, 0.6, Vec3::new(3.0, 4.06, 0.5), RAIL_STEEL);
    k.bevel(Vec3::new(1.3, 1.25, 2.1), 0.10, at(5.25, 1.72, 0.0), LOCO_BLUE);
    k.bevel(
        Vec3::new(1.35, 0.25, 2.1),
        0.06,
        at(5.2, 2.40, 0.0).with_rotation(Quat::from_rotation_z(-0.22)),
        LOCO_BLUE,
    );
    // Anti-climber and couplers at both ends
    k.cube(Vec3::new(0.2, 0.3, 2.6), Vec3::new(5.95, 0.95, 0.0), RAIL_STEEL);
    for x in [6.15_f32, -6.0] {
        k.cube(Vec3::new(0.5, 0.22, 0.36), Vec3::new(x, 0.86, 0.0), RAIL_STEEL);
    }
    k.build()
}

fn locomotive_glass_mesh() -> Mesh {
    let mut k = Kit::new();
    for z in [-0.6_f32, 0.6] {
        k.cube(Vec3::new(0.04, 0.85, 1.0), Vec3::new(4.61, 3.10, z), Color::WHITE);
    }
    for side in [-1.0_f32, 1.0] {
        k.cube(Vec3::new(1.5, 0.75, 0.04), Vec3::new(3.45, 3.05, side * 1.35), Color::WHITE);
    }
    k.build()
}

/// Spine flatcar: fish-belly centre sill, deck, stake pockets and container pins.
fn flatcar_mesh() -> Mesh {
    let mut k = Kit::new();
    k.cube(Vec3::new(6.6, 0.42, 0.50), Vec3::new(0.0, 0.62, 0.0), RAIL_STEEL);
    k.bevel(Vec3::new(8.6, 0.22, 2.62), 0.04, Transform::from_xyz(0.0, 1.01, 0.0), RAIL_STEEL);
    for side in [-1.0_f32, 1.0] {
        k.cube(Vec3::new(8.6, 0.26, 0.10), Vec3::new(0.0, 0.92, side * 1.30), LOCO_BLUE);
        for p in 0..6 {
            k.cube(Vec3::new(0.12, 0.18, 0.08), Vec3::new(-3.6 + p as f32 * 1.44, 0.88, side * 1.36), RAIL_STEEL);
        }
        // Reflective conspicuity marks
        for x in [-3.8_f32, 0.0, 3.8] {
            k.cube(Vec3::new(0.35, 0.08, 0.02), Vec3::new(x, 0.95, side * 1.36), SAFETY_YELLOW);
        }
    }
    for x in [-3.38_f32, 3.38] {
        for z in [-1.12_f32, 1.12] {
            k.cube(Vec3::new(0.12, 0.10, 0.12), Vec3::new(x, 1.17, z), SAFETY_YELLOW);
        }
    }
    k.cube(Vec3::new(1.1, 0.25, 0.42), Vec3::new(4.8, 0.86, 0.0), RAIL_STEEL);
    k.part(
        Torus::new(0.18, 0.22).mesh().minor_resolution(6).major_resolution(14),
        Transform::from_xyz(-4.25, 1.4, 0.9).with_rotation(Quat::from_rotation_z(FRAC_PI_2)),
        SAFETY_YELLOW,
    );
    k.build()
}

fn tank_car_frame_mesh() -> Mesh {
    let mut k = Kit::new();
    k.cube(Vec3::new(8.6, 0.30, 0.50), Vec3::new(0.0, 0.92, 0.0), RAIL_STEEL);
    for x in [-3.0_f32, 3.0] {
        k.cube(Vec3::new(0.5, 0.35, 2.4), Vec3::new(x, 0.95, 0.0), RAIL_STEEL);
        // Saddle cradles under the shell
        k.cube(Vec3::new(0.4, 0.5, 1.8), Vec3::new(x, 1.25, 0.0), RAIL_STEEL);
    }
    k.cube(Vec3::new(1.1, 0.25, 0.42), Vec3::new(4.8, 0.86, 0.0), RAIL_STEEL);
    // Top platform around the dome with a handrail, side ladders
    k.cube(Vec3::new(1.8, 0.05, 1.6), Vec3::new(0.0, 3.62, 0.0), RAIL_STEEL);
    for side in [-1.0_f32, 1.0] {
        k.rod_x(0.025, 1.8, Vec3::new(0.0, 4.15, side * 0.8), SAFETY_YELLOW);
        for x in [-0.9_f32, 0.9] {
            k.rod_y(0.025, 0.55, Vec3::new(x, 3.9, side * 0.8), SAFETY_YELLOW);
        }
        for x in [-0.25_f32, 0.25] {
            k.cube(Vec3::new(0.04, 2.5, 0.04), Vec3::new(x, 2.35, side * 1.30), SAFETY_YELLOW);
        }
        for r in 0..7 {
            k.cube(Vec3::new(0.5, 0.03, 0.04), Vec3::new(0.0, 1.3 + r as f32 * 0.35, side * 1.30), SAFETY_YELLOW);
        }
        // Hazmat placard
        k.part(
            Cuboid::new(0.02, 0.42, 0.42),
            Transform::from_xyz(2.6, 2.35, side * 1.24).with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_4)),
            Color::srgb(0.95, 0.45, 0.10),
        );
    }
    k.build()
}

/// Polished tank shell with rounded heads, amber girth band and filling dome.
fn tank_shell_mesh() -> Mesh {
    let mut k = Kit::new();
    let silver = Color::srgb(0.84, 0.88, 0.93);
    k.rod_x(1.22, 8.2, Vec3::new(0.0, 2.35, 0.0), silver);
    for x in [-4.1_f32, 4.1] {
        k.part(
            Sphere::new(1.22).mesh().uv(20, 12),
            Transform::from_xyz(x, 2.35, 0.0).with_scale(Vec3::new(0.35, 1.0, 1.0)),
            silver,
        );
    }
    k.rod_x(1.25, 0.85, Vec3::new(0.0, 2.35, 0.0), SAFETY_YELLOW);
    for x in [-2.6_f32, 2.6] {
        k.rod_x(1.24, 0.08, Vec3::new(x, 2.35, 0.0), Color::srgb(0.6, 0.63, 0.67));
    }
    k.rod_y(0.45, 0.55, Vec3::new(0.0, 3.68, 0.0), LOCO_BLUE);
    k.rod_y(0.32, 0.08, Vec3::new(0.0, 3.99, 0.0), RAIL_STEEL);
    k.build()
}

pub fn update_freight_train(
    time: Res<Time>,
    config: Res<SimConfig>,
    mut telemetry: ResMut<SimTelemetry>,
    mut manifest: ResMut<ManifestRegistry>,
    mut train_q: Query<(&mut FreightTrain, &mut Transform)>,
    mut vis_q: Query<&mut Visibility>,
) {
    if config.paused {
        return;
    }
    let dt = time.delta_secs();

    let Ok((mut train, mut tf)) = train_q.single_mut() else {
        return;
    };

    match train.phase {
        TrainPhase::Arriving => {
            let dist = TRAIN_STATION_X - tf.translation.x;
            if dist <= 0.15 {
                tf.translation.x = TRAIN_STATION_X;
                train.speed = 0.0;
                train.phase = TrainPhase::LoadingAtStation;
                train.load_timer = 3.5;
                train.loaded_cars = 0;
                telemetry.push_log(format!(
                    "TRAIN-{:02} arrived at Rail Platform, ready for RMG-01 & Oil loading",
                    train.number
                ));
            } else {
                let target_spd = (dist * 0.45).clamp(2.2, 16.0);
                train.speed += (target_spd - train.speed) * (dt * 2.5).min(1.0);
                tf.translation.x += (train.speed * dt).min(dist);
            }
        }
        TrainPhase::LoadingAtStation => {
            train.load_timer -= dt;
            if train.load_timer <= 0.0 {
                if train.loaded_cars < train.cargo_slots.len() {
                    let idx = train.loaded_cars;
                    if let Ok(mut vis) = vis_q.get_mut(train.cargo_slots[idx]) {
                        *vis = Visibility::Visible;
                    }
                    let holder = format!("TRAIN-{:02}", train.number);
                    let car_dest = format!("EAST RAIL LINE (CAR {})", idx + 1);
                    // Warehouse pallets staged by RAIL-TRK-01 go first; otherwise the car
                    // takes a through container from the rail network.
                    let code = if telemetry.rail_platform.is_empty() {
                        manifest.register_item(
                            CargoCategory::Container,
                            "WAREHOUSE / RAIL PLATFORM",
                            car_dest,
                            &holder,
                            "Loaded on Freight Train",
                            telemetry.sim_seconds,
                        )
                    } else {
                        let staged = telemetry.rail_platform.remove(0);
                        manifest.update_item(
                            &staged,
                            &holder,
                            Some(&car_dest),
                            "Loaded on Freight Train",
                            telemetry.sim_seconds,
                        );
                        telemetry.pallets_to_rail += 1;
                        staged
                    };
                    telemetry.push_log(format!(
                        "RMG-01 loaded {} onto {} Flatcar #{}",
                        code,
                        holder,
                        idx + 1
                    ));
                    train.loaded_cars += 1;
                    train.load_timer = 5.5;
                } else {
                    // Also record liquid oil bulk loaded into rear Tank Car
                    let holder = format!("TRAIN-{:02}", train.number);
                    let oil_code = manifest.register_item(
                        CargoCategory::LiquidBulk,
                        "OIL TERMINAL",
                        "REGIONAL REFINERY RAIL",
                        &holder,
                        "Loaded in Oil Tank Car",
                        telemetry.sim_seconds,
                    );
                    telemetry.trains_dispatched += 1;
                    telemetry.push_log(format!(
                        "Oil Arm filled Tank Car ({}); {} departing Eastbound",
                        oil_code, holder
                    ));
                    train.phase = TrainPhase::Departing;
                }
            }
        }
        TrainPhase::Departing => {
            train.speed = (train.speed + dt * 3.8).min(18.0);
            tf.translation.x += train.speed * dt;
            if tf.translation.x >= TRAIN_EXIT_X {
                train.phase = TrainPhase::WaitingNext;
                train.wait_timer = 4.5;
                // Hide containers for next incoming empty train
                for &slot in &train.cargo_slots {
                    if let Ok(mut vis) = vis_q.get_mut(slot) {
                        *vis = Visibility::Hidden;
                    }
                }
            }
        }
        TrainPhase::WaitingNext => {
            train.wait_timer -= dt;
            if train.wait_timer <= 0.0 {
                train.number += 1;
                train.phase = TrainPhase::Arriving;
                train.speed = 14.0;
                train.loaded_cars = 0;
                tf.translation.x = TRAIN_SPAWN_X;
                telemetry.push_log(format!(
                    "TRAIN-{:02} entering Intermodal Rail Station from West",
                    train.number
                ));
            }
        }
    }

    telemetry.train_label = format!("TRAIN-{:02}", train.number);
    telemetry.train_status = train.phase.label().into();
}
