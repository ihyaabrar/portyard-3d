use bevy::prelude::*;
use crate::labels::{container_codes, make_label, spawn_container_code, spawn_label, FACE_NEG_X};
use crate::meshkit::{hull_band, HullSpec, Kit};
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
    mut images: ResMut<Assets<Image>>,
) {
    // Filled inside the ship's child closure, lettered once the entities exist
    let mut container_ents: Vec<Entity> = Vec::new();
    let mut name_spots: Vec<(Vec3, f32)> = Vec::new();
    // Vertex-coloured kit meshes (hull, superstructure) sit on a white base material
    let paint = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.45,
        metallic: 0.18,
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
    let ship_ent = commands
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
            // Shaped hull: red antifouling below the waterline, white boot line, blue topsides
            let spec = HullSpec {
                stern_x: -17.4,
                bow_x: 21.4,
                half_beam: 4.0,
                keel_y: -0.3,
                deck_y: 3.3,
                bow_rake: 3.2,
            };
            let red = Color::srgb(0.70, 0.16, 0.15);
            let blue = Color::srgb(0.03, 0.24, 0.48);
            let white = Color::srgb(0.97, 0.98, 1.0);
            let deck = Color::srgb(0.62, 0.66, 0.70);
            let steel = Color::srgb(0.18, 0.22, 0.28);
            let orange = Color::srgb(0.96, 0.42, 0.08);
            let mut hull = Kit::new();
            hull.part(hull_band(&spec, -0.3, 1.40, true, false), Transform::IDENTITY, red);
            hull.part(hull_band(&spec, 1.40, 1.56, false, false), Transform::IDENTITY, white);
            hull.part(hull_band(&spec, 1.56, 3.26, false, false), Transform::IDENTITY, blue);
            hull.part(hull_band(&spec, 3.26, 3.30, false, true), Transform::IDENTITY, deck);
            // Bulbous bow below the stem
            hull.part(
                Sphere::new(1.2).mesh().uv(20, 12),
                Transform::from_xyz(21.0, 0.2, 0.0).with_scale(Vec3::new(2.0, 0.8, 1.0)),
                red,
            );
            // Draft marks at bow and stern, anchors in their hawse pockets
            for (x, side) in [(20.2_f32, -1.0_f32), (20.2, 1.0), (-16.6, -1.0), (-16.6, 1.0)] {
                for m in 0..5 {
                    let y = 0.1 + m as f32 * 0.3;
                    let z = side * (spec.half_width_at_x(x, y) + 0.01);
                    hull.cube(Vec3::new(0.10, 0.05, 0.02), Vec3::new(x, y, z), white);
                }
            }
            for side in [-1.0_f32, 1.0] {
                let z = side * (spec.half_width_at_x(19.4, 2.6) + 0.02);
                hull.bevel(Vec3::new(0.9, 0.7, 0.06), 0.04, Transform::from_xyz(19.4, 2.6, z), steel);
                hull.cube(Vec3::new(0.12, 0.9, 0.1), Vec3::new(19.4, 2.3, z + side * 0.04), steel);
                hull.cube(Vec3::new(0.6, 0.12, 0.1), Vec3::new(19.4, 1.88, z + side * 0.04), steel);
            }
            // Hatch coamings under each container bay
            for col in 0..5 {
                let cx = -7.6 + (col as f32) * 4.85;
                hull.bevel(Vec3::new(4.7, 0.10, 7.2), 0.03, Transform::from_xyz(cx, 3.34, 0.0), steel);
            }
            // Forecastle with windlass, bollards along both edges, deck railing posts
            hull.bevel(Vec3::new(4.0, 0.75, 3.6), 0.08, Transform::from_xyz(19.8, 3.65, 0.0), white);
            hull.rod_z(0.22, 1.6, Vec3::new(20.4, 4.25, 0.0), steel);
            for z in [-0.95_f32, 0.95] {
                hull.rod_z(0.32, 0.3, Vec3::new(20.4, 4.25, z), steel);
            }
            for x in [-16.0_f32, -10.0, 13.6, 17.0] {
                for side in [-1.0_f32, 1.0] {
                    let z = side * (spec.half_width_at_x(x, 3.3) - 0.45);
                    for dx in [-0.25_f32, 0.25] {
                        hull.rod_y(0.11, 0.36, Vec3::new(x + dx, 3.48, z), steel);
                    }
                }
            }
            for side in [-1.0_f32, 1.0] {
                let z = side * 3.86;
                hull.cube(Vec3::new(30.0, 0.05, 0.05), Vec3::new(-1.6, 4.25, z), white);
                hull.cube(Vec3::new(30.0, 0.04, 0.04), Vec3::new(-1.6, 3.80, z), white);
                for p in 0..21 {
                    hull.cube(Vec3::new(0.05, 0.95, 0.05), Vec3::new(-16.6 + p as f32 * 1.5, 3.78, z), white);
                }
            }
            // Accommodation block, bridge deck with wings and roof overhang, funnel
            hull.bevel(Vec3::new(5.6, 5.2, 6.8), 0.12, Transform::from_xyz(-13.6, 5.9, 0.0), white);
            for wy in [4.7_f32, 6.2, 7.7] {
                hull.cube(Vec3::new(5.66, 0.06, 6.86), Vec3::new(-13.6, wy + 0.62, 0.0), Color::srgb(0.85, 0.88, 0.92));
            }
            hull.bevel(Vec3::new(3.6, 1.65, 9.2), 0.08, Transform::from_xyz(-12.9, 9.2, 0.0), white);
            hull.cube(Vec3::new(3.9, 0.12, 9.5), Vec3::new(-12.8, 10.08, 0.0), white);
            hull.bevel(Vec3::new(2.0, 2.8, 2.1), 0.1, Transform::from_xyz(-15.5, 10.2, 0.0), Color::srgb(0.02, 0.44, 0.72));
            hull.cube(Vec3::new(2.06, 0.45, 2.16), Vec3::new(-15.5, 11.0, 0.0), white);
            hull.cube(Vec3::new(2.06, 0.30, 2.16), Vec3::new(-15.5, 11.62, 0.0), Color::srgb(0.10, 0.11, 0.13));
            for ez in [-0.45_f32, 0.45] {
                hull.rod_y(0.24, 0.9, Vec3::new(-15.6, 12.0, ez), steel);
            }
            // Free-fall lifeboats on davit frames
            for lz in [-3.85_f32, 3.85] {
                hull.part(
                    Capsule3d::new(0.45, 1.8).mesh().longitudes(16).latitudes(8),
                    Transform::from_xyz(-13.4, 5.4, lz).with_rotation(Quat::from_rotation_z(FRAC_PI_2)),
                    orange,
                );
                for dx in [-1.0_f32, 1.0] {
                    hull.cube(Vec3::new(0.10, 1.4, 0.10), Vec3::new(-13.4 + dx, 5.6, lz * 0.94), steel);
                }
            }
            // Radar mast with crosstree, foremast
            hull.rod_y(0.14, 3.2, Vec3::new(-12.7, 11.4, 0.0), white);
            hull.cube(Vec3::new(0.14, 0.14, 2.6), Vec3::new(-12.7, 12.2, 0.0), white);
            hull.rod_y(0.11, 3.8, Vec3::new(22.2, 5.6, 0.0), white);
            ship.spawn((Mesh3d(meshes.add(hull.build())), MeshMaterial3d(paint.clone())));

            // Window panes: three decks of portholes, wraparound bridge glazing
            let mut glass = Kit::new();
            for wy in [4.7_f32, 6.2, 7.7] {
                for k in 0..7 {
                    let x = -15.9 + k as f32 * 0.76;
                    for side in [-1.0_f32, 1.0] {
                        glass.cube(Vec3::new(0.46, 0.44, 0.04), Vec3::new(x, wy, side * 3.41), Color::WHITE);
                    }
                }
                for k in 0..7 {
                    let z = -2.7 + k as f32 * 0.9;
                    glass.cube(Vec3::new(0.04, 0.44, 0.56), Vec3::new(-10.79, wy, z), Color::WHITE);
                }
            }
            for k in 0..11 {
                let z = -4.25 + k as f32 * 0.85;
                glass.cube(Vec3::new(0.04, 0.72, 0.70), Vec3::new(-11.09, 9.35, z), Color::WHITE);
            }
            for side in [-1.0_f32, 1.0] {
                glass.cube(Vec3::new(2.6, 0.72, 0.04), Vec3::new(-12.9, 9.35, side * 4.61), Color::WHITE);
            }
            ship.spawn((Mesh3d(meshes.add(glass.build())), MeshMaterial3d(glass_dark.clone())));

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
            ship.spawn((
                ShipRadar,
                Mesh3d(meshes.add(Cuboid::new(2.5, 0.18, 0.26))),
                MeshMaterial3d(accent_blue.clone()),
                Transform::from_xyz(-12.7, 13.1, 0.0),
            ));

            // 5 Bays of Detailed Ribbed Shipping Containers (2-3 tiers high!)
            let cont_mesh = meshes.add(crate::meshkit::container(4.4, 1.95, 2.1));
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
                        let ent = ship
                            .spawn((
                                Mesh3d(cont_mesh.clone()),
                                MeshMaterial3d(mat),
                                Transform::from_xyz(cx, cy, cz),
                            ))
                            .id();
                        container_ents.push(ent);
                    }
                }
            }

            // Ship name on both bows, lying flush with the flaring shell, and on the transom
            let (nx, ny) = (15.5_f32, 2.7_f32);
            let slope = spec.half_width_at_x(nx + 0.5, ny) - spec.half_width_at_x(nx - 0.5, ny);
            let hw = spec.half_width_at_x(nx, ny) + 0.05;
            name_spots.push((Vec3::new(nx, ny, hw), (-slope).atan2(1.0)));
            name_spots.push((Vec3::new(nx, ny, -hw), (-slope).atan2(-1.0)));
            name_spots.push((Vec3::new(spec.x_at(0.0, 2.9) - 0.05, 2.9, 0.0), FACE_NEG_X));
        })
        .id();

    let codes = container_codes(&mut meshes, &mut materials, &mut images);
    for (i, ent) in container_ents.into_iter().enumerate() {
        spawn_container_code(&mut commands, &codes[i % codes.len()], ent, 4.4, 1.95, 2.1);
    }
    let name = make_label(&mut meshes, &mut materials, &mut images, "PORTYARD STAR", Color::WHITE, 0.55);
    for (pos, yaw) in name_spots {
        spawn_label(&mut commands, &name, pos, yaw, Some(ship_ent));
    }
    let home = make_label(&mut meshes, &mut materials, &mut images, "JAKARTA", Color::WHITE, 0.32);
    spawn_label(&mut commands, &home, Vec3::new(-17.97, 2.3, 0.0), FACE_NEG_X, Some(ship_ent));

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
            let spec = HullSpec {
                stern_x: -3.6,
                bow_x: 3.0,
                half_beam: 1.6,
                keel_y: -0.1,
                deck_y: 1.2,
                bow_rake: 0.7,
            };
            let mut hull = Kit::new();
            hull.part(hull_band(&spec, -0.1, 0.85, true, false), Transform::IDENTITY, Color::srgb(0.03, 0.24, 0.48));
            hull.part(hull_band(&spec, 0.85, 1.12, false, false), Transform::IDENTITY, Color::srgb(0.10, 0.11, 0.12));
            hull.part(hull_band(&spec, 1.12, 1.2, false, true), Transform::IDENTITY, Color::srgb(0.62, 0.66, 0.70));
            hull.bevel(Vec3::new(2.8, 2.2, 2.2), 0.1, Transform::from_xyz(-0.4, 2.2, 0.0), Color::srgb(0.97, 0.98, 1.0));
            hull.rod_z(0.18, 1.6, Vec3::new(-2.9, 1.45, 0.0), Color::srgb(0.18, 0.22, 0.28));
            tug.spawn((Mesh3d(meshes.add(hull.build())), MeshMaterial3d(paint.clone())));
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
    let dt = time.delta_secs();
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
