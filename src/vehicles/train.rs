use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;
use crate::environment::rail_station::MAIN_TRACK_Z;
use crate::manifest::{CargoCategory, ManifestRegistry};
use crate::simulation::{SimConfig, SimTelemetry};
use crate::vehicles::VehicleTag;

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
    mut telemetry: ResMut<SimTelemetry>,
) {
    let white_clean = materials.add(StandardMaterial {
        base_color: Color::srgb(0.97, 0.98, 1.0),
        perceptual_roughness: 0.30,
        metallic: 0.18,
        ..default()
    });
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
    let dark_steel = materials.add(StandardMaterial {
        base_color: Color::srgb(0.16, 0.20, 0.26),
        metallic: 0.72,
        perceptual_roughness: 0.42,
        ..default()
    });
    let silver_tank = materials.add(StandardMaterial {
        base_color: Color::srgb(0.84, 0.88, 0.93),
        metallic: 0.82,
        perceptual_roughness: 0.22,
        ..default()
    });
    let safety_amber = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.64, 0.08),
        perceptual_roughness: 0.38,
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
    let mut cargo_slots = Vec::with_capacity(3);
    for (idx, &fx) in flatcar_xs.iter().enumerate() {
        let mat = if idx == 1 {
            sky_blue.clone()
        } else {
            maritime_blue.clone()
        };
        let slot_ent = commands
            .spawn((
                Mesh3d(meshes.add(Cuboid::new(6.8, 2.25, 2.35))),
                MeshMaterial3d(mat),
                Transform::from_xyz(fx, 2.25, 0.0),
                Visibility::Hidden,
            ))
            .id();
        cargo_slots.push(slot_ent);
    }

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
            // =========================================================
            // 1. DIESEL-ELECTRIC LOCOMOTIVE (Front at local X = 0.0)
            // =========================================================
            tr.spawn((
                Mesh3d(meshes.add(Cuboid::new(11.6, 0.65, 2.75))),
                MeshMaterial3d(dark_steel.clone()),
                Transform::from_xyz(0.0, 0.85, 0.0),
            ));
            tr.spawn((
                Mesh3d(meshes.add(Cuboid::new(10.8, 2.65, 2.68))),
                MeshMaterial3d(white_clean.clone()),
                Transform::from_xyz(-0.2, 2.45, 0.0),
            ));
            // Maritime blue locomotive nose & stripe
            tr.spawn((
                Mesh3d(meshes.add(Cuboid::new(11.0, 0.68, 2.72))),
                MeshMaterial3d(maritime_blue.clone()),
                Transform::from_xyz(-0.2, 1.85, 0.0),
            ));
            tr.spawn((
                Mesh3d(meshes.add(Cuboid::new(1.2, 2.2, 2.55))),
                MeshMaterial3d(maritime_blue.clone()),
                Transform::from_xyz(5.3, 2.35, 0.0),
            ));
            // Panoramic front windshield + twin LED headlights
            tr.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.18, 0.95, 2.25))),
                MeshMaterial3d(glass_dark.clone()),
                Transform::from_xyz(5.86, 2.95, 0.0),
            ));
            for hz in [-0.75_f32, 0.75] {
                tr.spawn((
                    Mesh3d(meshes.add(Cylinder::new(0.18, 0.16))),
                    MeshMaterial3d(headlight_mat.clone()),
                    Transform::from_xyz(5.95, 1.55, hz)
                        .with_rotation(Quat::from_rotation_z(FRAC_PI_2)),
                ));
            }
            spawn_rail_bogies(tr, &mut meshes, &dark_steel, [-3.6, 3.6]);

            // =========================================================
            // 2. THREE CONTAINER FLATCARS (local X = -12.0, -21.5, -31.0)
            // =========================================================
            let flat_deck = meshes.add(Cuboid::new(8.6, 0.42, 2.62));
            let coupler = meshes.add(Cuboid::new(1.1, 0.25, 0.42));
            for &fx in &flatcar_xs {
                tr.spawn((
                    Mesh3d(flat_deck.clone()),
                    MeshMaterial3d(dark_steel.clone()),
                    Transform::from_xyz(fx, 0.92, 0.0),
                ));
                tr.spawn((
                    Mesh3d(coupler.clone()),
                    MeshMaterial3d(dark_steel.clone()),
                    Transform::from_xyz(fx + 4.8, 0.86, 0.0),
                ));
                spawn_rail_bogies(tr, &mut meshes, &dark_steel, [fx - 3.0, fx + 3.0]);
            }

            // =========================================================
            // 3. LIQUID OIL TANK CAR (Rear at local X = -40.5, aligns with Oil Arm!)
            // =========================================================
            let tx = -40.5_f32;
            tr.spawn((
                Mesh3d(flat_deck),
                MeshMaterial3d(dark_steel.clone()),
                Transform::from_xyz(tx, 0.92, 0.0),
            ));
            tr.spawn((
                Mesh3d(coupler),
                MeshMaterial3d(dark_steel.clone()),
                Transform::from_xyz(tx + 4.8, 0.86, 0.0),
            ));
            tr.spawn((
                Mesh3d(meshes.add(Cylinder::new(1.22, 8.2))),
                MeshMaterial3d(silver_tank),
                Transform::from_xyz(tx, 2.35, 0.0)
                    .with_rotation(Quat::from_rotation_z(FRAC_PI_2)),
            ));
            tr.spawn((
                Mesh3d(meshes.add(Cylinder::new(1.26, 0.85))),
                MeshMaterial3d(safety_amber),
                Transform::from_xyz(tx, 2.35, 0.0)
                    .with_rotation(Quat::from_rotation_z(FRAC_PI_2)),
            ));
            tr.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.45, 0.55))),
                MeshMaterial3d(maritime_blue),
                Transform::from_xyz(tx, 3.68, 0.0),
            ));
            spawn_rail_bogies(tr, &mut meshes, &dark_steel, [tx - 3.0, tx + 3.0]);
        })
        .id();

    for slot in cargo_slots {
        commands.entity(slot).insert(ChildOf(train_root));
    }

    telemetry.push_log("TRAIN-01 approaching Intermodal Rail Station from West".into());
}

fn spawn_rail_bogies(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut ResMut<Assets<Mesh>>,
    steel_mat: &Handle<StandardMaterial>,
    xs: [f32; 2],
) {
    let wheel = meshes.add(Cylinder::new(0.38, 0.22));
    for bx in xs {
        for dx in [-0.75_f32, 0.75] {
            for bz in [-0.82_f32, 0.82] {
                parent.spawn((
                    Mesh3d(wheel.clone()),
                    MeshMaterial3d(steel_mat.clone()),
                    Transform::from_xyz(bx + dx, 0.38, bz)
                        .with_rotation(Quat::from_rotation_x(FRAC_PI_2)),
                ));
            }
        }
    }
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
