use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;
use crate::manifest::{CargoCategory, ManifestRegistry};
use crate::simulation::{SimConfig, SimTelemetry};
use crate::vehicles::VehicleTag;

const SHIP_SPAWN_X: f32 = -112.0;
const SHIP_BERTH_X: f32 = 0.5;
const SHIP_EXIT_X: f32 = 128.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ShipPhase {
    SailingIn,
    BerthedUnloading,
    SailingOut,
    WaitingNext,
}

impl ShipPhase {
    pub fn label(self) -> &'static str {
        match self {
            Self::SailingIn => "Sailing into Berth 1",
            Self::BerthedUnloading => "Berthed / Unloading",
            Self::SailingOut => "Sailing Out to Sea",
            Self::WaitingNext => "Next Vessel Approaching",
        }
    }
}

#[derive(Component)]
pub struct CargoShip {
    pub number: u32,
    pub base_y: f32,
    pub phase: ShipPhase,
    pub speed: f32,
    pub berth_timer: f32,
}

#[derive(Component)]
pub struct HarborTug {
    pub base_y: f32,
    pub phase: f32,
}

#[derive(Component)]
pub struct ShipRadar;

pub fn spawn_cargo_ship(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let hull_blue = materials.add(StandardMaterial {
        base_color: Color::srgb(0.03, 0.24, 0.48),
        perceptual_roughness: 0.38,
        metallic: 0.38,
        ..default()
    });
    let hull_red = materials.add(StandardMaterial {
        base_color: Color::srgb(0.76, 0.18, 0.17),
        perceptual_roughness: 0.52,
        ..default()
    });
    let white_bridge = materials.add(StandardMaterial {
        base_color: Color::srgb(0.98, 0.99, 1.0),
        perceptual_roughness: 0.32,
        ..default()
    });
    let accent_blue = materials.add(StandardMaterial {
        base_color: Color::srgb(0.02, 0.44, 0.72),
        perceptual_roughness: 0.32,
        metallic: 0.28,
        ..default()
    });
    let deck_grey = materials.add(StandardMaterial {
        base_color: Color::srgb(0.76, 0.81, 0.87),
        perceptual_roughness: 0.68,
        ..default()
    });
    let glass_dark = materials.add(StandardMaterial {
        base_color: Color::srgb(0.08, 0.19, 0.32),
        perceptual_roughness: 0.08,
        metallic: 0.55,
        ..default()
    });
    let lifeboat_orange = materials.add(StandardMaterial {
        base_color: Color::srgb(0.96, 0.42, 0.08),
        perceptual_roughness: 0.35,
        ..default()
    });
    let dark_steel = materials.add(StandardMaterial {
        base_color: Color::srgb(0.18, 0.22, 0.28),
        perceptual_roughness: 0.55,
        metallic: 0.7,
        ..default()
    });
    let nav_red = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.16, 0.16),
        emissive: LinearRgba::new(2.2, 0.15, 0.15, 1.0),
        ..default()
    });
    let nav_green = materials.add(StandardMaterial {
        base_color: Color::srgb(0.14, 0.88, 0.34),
        emissive: LinearRgba::new(0.15, 2.2, 0.35, 1.0),
        ..default()
    });

    let container_palette = [
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.02, 0.45, 0.74),
            perceptual_roughness: 0.40,
            metallic: 0.32,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.96, 0.98, 1.0),
            perceptual_roughness: 0.36,
            metallic: 0.22,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.14, 0.64, 0.88),
            perceptual_roughness: 0.40,
            metallic: 0.28,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.89, 0.40, 0.16),
            perceptual_roughness: 0.46,
            metallic: 0.25,
            ..default()
        }),
    ];

    // =========================================================================
    // HERO CONTAINER CARGO SHIP (SHIP-01) — 42m Detailed Maritime Vessel
    // =========================================================================
    commands
        .spawn((
            CargoShip {
                number: 1,
                base_y: -1.25,
                phase: ShipPhase::SailingIn,
                speed: 7.5,
                berth_timer: 0.0,
            },
            VehicleTag {
                id: "SHIP-01".into(),
            },
            Transform::from_xyz(-54.0, -1.25, -16.2),
            Visibility::default(),
        ))
        .with_children(|ship| {
            // Lower red anti-fouling hull + bulbous bow
            ship.spawn((
                Mesh3d(meshes.add(Cuboid::new(34.0, 1.35, 7.6))),
                MeshMaterial3d(hull_red.clone()),
                Transform::from_xyz(0.0, 0.35, 0.0),
            ));
            ship.spawn((
                Mesh3d(meshes.add(Sphere::new(1.5))),
                MeshMaterial3d(hull_red.clone()),
                Transform::from_xyz(21.2, 0.3, 0.0)
                    .with_scale(Vec3::new(2.1, 0.85, 1.15)),
            ));

            // Main Maritime Blue Hull with stepped flared bow & transom stern
            ship.spawn((
                Mesh3d(meshes.add(Cuboid::new(35.0, 2.35, 8.0))),
                MeshMaterial3d(hull_blue.clone()),
                Transform::from_xyz(0.4, 2.05, 0.0),
            ));
            ship.spawn((
                Mesh3d(meshes.add(Cuboid::new(4.4, 2.55, 6.2))),
                MeshMaterial3d(hull_blue.clone()),
                Transform::from_xyz(19.0, 2.15, 0.0),
            ));
            ship.spawn((
                Mesh3d(meshes.add(Cuboid::new(3.4, 2.75, 3.8))),
                MeshMaterial3d(hull_blue.clone()),
                Transform::from_xyz(21.8, 2.30, 0.0),
            ));
            ship.spawn((
                Mesh3d(meshes.add(Cuboid::new(2.0, 2.85, 1.7))),
                MeshMaterial3d(hull_blue.clone()),
                Transform::from_xyz(23.6, 2.40, 0.0),
            ));

            // Clean white hull waterline stripe & deck gunwale railing
            ship.spawn((
                Mesh3d(meshes.add(Cuboid::new(35.2, 0.30, 8.08))),
                MeshMaterial3d(white_bridge.clone()),
                Transform::from_xyz(0.4, 2.88, 0.0),
            ));
            ship.spawn((
                Mesh3d(meshes.add(Cuboid::new(34.4, 0.24, 7.5))),
                MeshMaterial3d(deck_grey.clone()),
                Transform::from_xyz(0.4, 3.28, 0.0),
            ));
            // Raised forecastle bow deck + forward mast + anchor hawsepipes
            ship.spawn((
                Mesh3d(meshes.add(Cuboid::new(5.2, 0.75, 5.2))),
                MeshMaterial3d(white_bridge.clone()),
                Transform::from_xyz(20.0, 3.65, 0.0),
            ));
            ship.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.11, 3.8))),
                MeshMaterial3d(white_bridge.clone()),
                Transform::from_xyz(22.2, 5.6, 0.0),
            ));
            for az in [-3.4_f32, 3.4] {
                ship.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.85, 0.65, 0.25))),
                    MeshMaterial3d(dark_steel.clone()),
                    Transform::from_xyz(18.6, 2.55, az),
                ));
            }
            // Side deck safety railings
            let rail_bar = meshes.add(Cuboid::new(34.0, 0.10, 0.08));
            for rz in [-3.82_f32, 3.82] {
                ship.spawn((
                    Mesh3d(rail_bar.clone()),
                    MeshMaterial3d(white_bridge.clone()),
                    Transform::from_xyz(0.4, 3.95, rz),
                ));
            }

            // Multi-tier White Superstructure Bridge at Stern (local X = -13.6)
            ship.spawn((
                Mesh3d(meshes.add(Cuboid::new(5.6, 5.2, 6.8))),
                MeshMaterial3d(white_bridge.clone()),
                Transform::from_xyz(-13.6, 5.9, 0.0),
            ));
            // Recessed cabin porthole/window bands on deckhouse
            for wy in [4.7_f32, 6.2, 7.7] {
                ship.spawn((
                    Mesh3d(meshes.add(Cuboid::new(5.72, 0.52, 5.8))),
                    MeshMaterial3d(glass_dark.clone()),
                    Transform::from_xyz(-13.6, wy, 0.0),
                ));
            }
            // Wide Navigation Bridge Deck + Wings + Port/Starboard Nav Lights
            ship.spawn((
                Mesh3d(meshes.add(Cuboid::new(3.6, 1.65, 9.2))),
                MeshMaterial3d(white_bridge.clone()),
                Transform::from_xyz(-12.9, 9.2, 0.0),
            ));
            ship.spawn((
                Mesh3d(meshes.add(Cuboid::new(3.74, 0.85, 8.6))),
                MeshMaterial3d(glass_dark.clone()),
                Transform::from_xyz(-12.82, 9.3, 0.0),
            ));
            // Navigation lights on bridge wings (red port, green starboard)
            ship.spawn((
                Mesh3d(meshes.add(Sphere::new(0.18))),
                MeshMaterial3d(nav_red.clone()),
                Transform::from_xyz(-12.6, 9.6, -4.65),
            ));
            ship.spawn((
                Mesh3d(meshes.add(Sphere::new(0.18))),
                MeshMaterial3d(nav_green.clone()),
                Transform::from_xyz(-12.6, 9.6, 4.65),
            ));

            // Orange Free-Fall Lifeboats mounted on both sides of superstructure
            for lz in [-3.85_f32, 3.85] {
                ship.spawn((
                    Mesh3d(meshes.add(Capsule3d::new(0.45, 1.8))),
                    MeshMaterial3d(lifeboat_orange.clone()),
                    Transform::from_xyz(-13.4, 5.4, lz)
                        .with_rotation(Quat::from_rotation_z(FRAC_PI_2)),
                ));
            }

            // Maritime Blue Funnel with twin exhaust pipes
            ship.spawn((
                Mesh3d(meshes.add(Cuboid::new(2.0, 2.8, 2.1))),
                MeshMaterial3d(accent_blue.clone()),
                Transform::from_xyz(-15.5, 10.2, 0.0),
            ));
            ship.spawn((
                Mesh3d(meshes.add(Cuboid::new(2.1, 0.45, 2.2))),
                MeshMaterial3d(white_bridge.clone()),
                Transform::from_xyz(-15.5, 11.4, 0.0),
            ));
            for ez in [-0.45_f32, 0.45] {
                ship.spawn((
                    Mesh3d(meshes.add(Cylinder::new(0.24, 0.9))),
                    MeshMaterial3d(dark_steel.clone()),
                    Transform::from_xyz(-15.6, 12.0, ez),
                ));
            }

            // Lattice Bridge Mast & Rotating Radar Scanner
            ship.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.14, 3.2))),
                MeshMaterial3d(white_bridge.clone()),
                Transform::from_xyz(-12.7, 11.4, 0.0),
            ));
            ship.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.14, 0.14, 2.6))),
                MeshMaterial3d(white_bridge.clone()),
                Transform::from_xyz(-12.7, 12.2, 0.0),
            ));
            ship.spawn((
                ShipRadar,
                Mesh3d(meshes.add(Cuboid::new(2.5, 0.18, 0.26))),
                MeshMaterial3d(accent_blue.clone()),
                Transform::from_xyz(-12.7, 13.1, 0.0),
            ));

            // 5 Bays of Detailed Ribbed Shipping Containers (2-3 tiers high!)
            let cont_mesh = meshes.add(Cuboid::new(4.4, 1.95, 2.1));
            let cont_rib = meshes.add(Cuboid::new(0.10, 1.80, 2.15));
            for col in 0..5 {
                let cx = -7.6 + (col as f32) * 4.85;
                for row in 0..3 {
                    let cz = (row as f32 - 1.0) * 2.28;
                    let tiers = if col == 1 && row == 2 {
                        1
                    } else if col == 2 || col == 3 {
                        3
                    } else {
                        2
                    };
                    for tier in 0..tiers {
                        let mat = container_palette[(col + row * 2 + tier) % container_palette.len()]
                            .clone();
                        let cy = 4.35 + (tier as f32) * 2.02;
                        ship.spawn((
                            Mesh3d(cont_mesh.clone()),
                            MeshMaterial3d(mat.clone()),
                            Transform::from_xyz(cx, cy, cz),
                        ));
                        for rx in [-1.5_f32, 0.0, 1.5] {
                            ship.spawn((
                                Mesh3d(cont_rib.clone()),
                                MeshMaterial3d(mat.clone()),
                                Transform::from_xyz(cx + rx, cy, cz),
                            ));
                        }
                    }
                }
            }
        });

    // =========================================================================
    // HARBOR ESCORT TUGBOAT (Near Ship Bow: X = +32.0, Z = -20.5)
    // =========================================================================
    commands
        .spawn((
            HarborTug {
                base_y: -1.30,
                phase: 1.4,
            },
            Transform::from_xyz(32.0, -1.30, -20.5)
                .with_rotation(Quat::from_rotation_y(-0.42)),
            Visibility::default(),
        ))
        .with_children(|tug| {
            tug.spawn((
                Mesh3d(meshes.add(Cuboid::new(7.4, 1.3, 3.2))),
                MeshMaterial3d(hull_blue.clone()),
                Transform::from_xyz(0.0, 0.55, 0.0),
            ));
            tug.spawn((
                Mesh3d(meshes.add(Cuboid::new(7.6, 0.35, 3.4))),
                MeshMaterial3d(dark_steel.clone()),
                Transform::from_xyz(0.0, 0.95, 0.0),
            ));
            tug.spawn((
                Mesh3d(meshes.add(Cuboid::new(2.8, 2.2, 2.2))),
                MeshMaterial3d(white_bridge.clone()),
                Transform::from_xyz(-0.4, 2.2, 0.0),
            ));
            tug.spawn((
                Mesh3d(meshes.add(Cuboid::new(2.9, 0.75, 2.3))),
                MeshMaterial3d(glass_dark.clone()),
                Transform::from_xyz(-0.35, 2.65, 0.0),
            ));
            tug.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.28, 1.8))),
                MeshMaterial3d(lifeboat_orange.clone()),
                Transform::from_xyz(-1.9, 2.6, 0.0),
            ));
        });

    // Floating Red/Green Harbor Channel Buoys
    let buoy_base = meshes.add(Cylinder::new(0.55, 0.65));
    let buoy_top = meshes.add(Cylinder::new(0.18, 1.25));
    for (idx, (bx, bz)) in [(-38.0_f32, -26.0), (-18.0, -34.0), (26.0, -34.0), (50.0, -25.0)]
        .into_iter()
        .enumerate()
    {
        let mat = if idx % 2 == 0 {
            nav_red.clone()
        } else {
            nav_green.clone()
        };
        commands
            .spawn((
                HarborTug {
                    base_y: -1.32,
                    phase: idx as f32 * 1.1,
                },
                Transform::from_xyz(bx, -1.32, bz),
                Visibility::default(),
            ))
            .with_children(|b| {
                b.spawn((
                    Mesh3d(buoy_base.clone()),
                    MeshMaterial3d(mat.clone()),
                    Transform::from_xyz(0.0, 0.3, 0.0),
                ));
                b.spawn((
                    Mesh3d(buoy_top.clone()),
                    MeshMaterial3d(white_bridge.clone()),
                    Transform::from_xyz(0.0, 1.1, 0.0),
                ));
                b.spawn((
                    Mesh3d(meshes.add(Sphere::new(0.22))),
                    MeshMaterial3d(mat),
                    Transform::from_xyz(0.0, 1.85, 0.0),
                ));
            });
    }
}

pub fn animate_cargo_ship(
    time: Res<Time>,
    config: Res<SimConfig>,
    mut telemetry: ResMut<SimTelemetry>,
    mut manifest: ResMut<ManifestRegistry>,
    mut ship_q: Query<(&mut CargoShip, &mut Transform), (Without<ShipRadar>, Without<HarborTug>)>,
    mut tug_q: Query<(&HarborTug, &mut Transform), (Without<CargoShip>, Without<ShipRadar>)>,
    mut radar_q: Query<&mut Transform, (With<ShipRadar>, Without<CargoShip>, Without<HarborTug>)>,
) {
    if config.paused {
        return;
    }
    let dt = time.delta_secs() * config.speed;
    let t = time.elapsed_secs();

    for (mut ship, mut tf) in &mut ship_q {
        // Gentle maritime bobbing
        tf.translation.y = ship.base_y + (t * 0.95).sin() * 0.09;
        let roll = (t * 0.72).sin() * 0.011;
        let pitch = (t * 0.55).cos() * 0.005;
        tf.rotation = Quat::from_euler(EulerRot::XYZ, roll, 0.0, pitch);

        match ship.phase {
            ShipPhase::SailingIn => {
                let dist = SHIP_BERTH_X - tf.translation.x;
                if dist <= 0.15 {
                    tf.translation.x = SHIP_BERTH_X;
                    ship.speed = 0.0;
                    ship.phase = ShipPhase::BerthedUnloading;
                    ship.berth_timer = 38.0;
                    let vessel = format!("SHIP-{:02}", ship.number);
                    // Register 3 inbound containers on manifest when vessel docks
                    for _ in 0..3 {
                        manifest.register_item(
                            CargoCategory::Container,
                            &vessel,
                            "QUAY YARD / WAREHOUSE",
                            &vessel,
                            "Berthed for STS Unload",
                            telemetry.sim_seconds,
                        );
                    }
                    telemetry.push_log(format!(
                        "{} docked at Berth 1 with container manifest",
                        vessel
                    ));
                } else {
                    let target_spd = (dist * 0.22).clamp(1.6, 8.5);
                    ship.speed += (target_spd - ship.speed) * (dt * 2.0).min(1.0);
                    tf.translation.x += (ship.speed * dt).min(dist);
                }
            }
            ShipPhase::BerthedUnloading => {
                ship.berth_timer -= dt;
                if ship.berth_timer <= 0.0 {
                    ship.phase = ShipPhase::SailingOut;
                    telemetry.ships_completed += 1;
                    telemetry.push_log(format!(
                        "SHIP-{:02} unloading complete, sailing out to open sea",
                        ship.number
                    ));
                }
            }
            ShipPhase::SailingOut => {
                ship.speed = (ship.speed + dt * 1.8).min(9.5);
                tf.translation.x += ship.speed * dt;
                if tf.translation.x >= SHIP_EXIT_X {
                    ship.phase = ShipPhase::WaitingNext;
                    ship.berth_timer = 4.0;
                }
            }
            ShipPhase::WaitingNext => {
                ship.berth_timer -= dt;
                if ship.berth_timer <= 0.0 {
                    ship.number += 1;
                    ship.phase = ShipPhase::SailingIn;
                    ship.speed = 7.5;
                    tf.translation.x = SHIP_SPAWN_X;
                    telemetry.push_log(format!(
                        "SHIP-{:02} entering harbor channel toward Berth 1",
                        ship.number
                    ));
                }
            }
        }

        telemetry.ship_label = format!("SHIP-{:02}", ship.number);
        telemetry.ship_status = ship.phase.label().into();
    }

    for (tug, mut tf) in &mut tug_q {
        tf.translation.y = tug.base_y + (t * 1.45 + tug.phase).sin() * 0.08;
    }

    for mut radar_tf in &mut radar_q {
        radar_tf.rotate_y(dt * 2.4);
    }
}
