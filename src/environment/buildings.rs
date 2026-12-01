use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;
use crate::simulation::SimConfig;

#[derive(Component)]
pub struct TowerRadar;

#[derive(Component)]
pub struct LighthouseBeam;

/// Part of an enclosed building that is hidden while the followed vehicle is inside it,
/// so the camera sees the vehicle instead of a solid block. Holds the picking box id.
#[derive(Component)]
pub struct Cutaway(pub &'static str);

/// The building currently cut away; set by the follow camera, which then stops dodging its walls.
#[derive(Resource, Default)]
pub struct HiddenBuilding(pub Option<&'static str>);

/// Applies the camera's choice of `HiddenBuilding` to the tagged parts.
pub fn update_cutaway(hidden: Res<HiddenBuilding>, mut parts: Query<(&Cutaway, &mut Visibility)>) {
    if !hidden.is_changed() {
        return;
    }
    for (part, mut vis) in &mut parts {
        *vis = if Some(part.0) == hidden.0 { Visibility::Hidden } else { Visibility::Inherited };
    }
}

/// Roller door that coils up toward its lintel while a yard vehicle is close.
#[derive(Component)]
pub struct GarageDoor {
    pub center_y: f32,
    pub height: f32,
    pub open: f32,
}

impl GarageDoor {
    pub fn new(center_y: f32, height: f32) -> Self {
        Self { center_y, height, open: 0.0 }
    }
}

/// Opens within 9 m of a yard vehicle, closes when it has left; the curtain shrinks into
/// the coil so its top edge stays at the lintel.
pub fn animate_garage_doors(
    time: Res<Time>,
    vehicles: Query<&GlobalTransform, With<crate::vehicles::traffic::YardTrafficVehicle>>,
    mut doors: Query<(&mut GarageDoor, &mut Transform, &GlobalTransform)>,
) {
    let dt = time.delta_secs();
    for (mut door, mut tf, gt) in &mut doors {
        let at = gt.translation();
        let near = vehicles.iter().any(|v| {
            let d = v.translation() - at;
            d.x * d.x + d.z * d.z < 81.0
        });
        let target = if near { 1.0 } else { 0.0 };
        door.open += (target - door.open).clamp(-dt * 0.8, dt * 0.8);
        let s = 1.0 - 0.9 * door.open;
        tf.scale.y = s;
        tf.translation.y = door.center_y + door.height * 0.5 * (1.0 - s);
    }
}

pub fn spawn_industrial_buildings(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let white_clean = materials.add(StandardMaterial {
        base_color: Color::srgb(0.97, 0.98, 1.0),
        perceptual_roughness: 0.42,
        ..default()
    });
    let off_white = materials.add(StandardMaterial {
        base_color: Color::srgb(0.90, 0.93, 0.97),
        perceptual_roughness: 0.55,
        ..default()
    });
    let maritime_blue = materials.add(StandardMaterial {
        base_color: Color::srgb(0.02, 0.41, 0.66),
        perceptual_roughness: 0.32,
        metallic: 0.55,
        ..default()
    });
    let sky_blue = materials.add(StandardMaterial {
        base_color: Color::srgb(0.16, 0.64, 0.89),
        perceptual_roughness: 0.32,
        metallic: 0.25,
        ..default()
    });
    let glass_blue = materials.add(StandardMaterial {
        base_color: Color::srgb(0.12, 0.34, 0.54),
        perceptual_roughness: 0.08,
        metallic: 0.65,
        ..default()
    });
    let steel_silver = materials.add(StandardMaterial {
        base_color: Color::srgb(0.76, 0.81, 0.86),
        perceptual_roughness: 0.30,
        metallic: 0.80,
        ..default()
    });
    let solar_cell_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.06, 0.20, 0.42),
        perceptual_roughness: 0.14,
        metallic: 0.55,
        ..default()
    });
    let beacon_red = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.22, 0.18),
        emissive: LinearRgba::new(2.6, 0.25, 0.2, 1.0),
        ..default()
    });
    let dark_metal = materials.add(StandardMaterial {
        base_color: Color::srgb(0.18, 0.22, 0.28),
        perceptual_roughness: 0.55,
        metallic: 0.6,
        ..default()
    });

    // =========================================================================
    // BUILDING 1: PORT CONTROL TOWER (east quay past the crane rails, clear of the truck road)
    // =========================================================================
    commands
        .spawn((Transform::from_xyz(62.0, 0.0, -5.0), Visibility::default()))
        .with_children(|t| {
            // Base podium & entrance hall
            t.spawn((
                Mesh3d(meshes.add(Cuboid::new(9.0, 3.6, 8.0))),
                MeshMaterial3d(white_clean.clone()),
                Transform::from_xyz(0.0, 1.8, 0.0),
            ));
            t.spawn((
                Mesh3d(meshes.add(Cuboid::new(9.2, 0.55, 8.2))),
                MeshMaterial3d(maritime_blue.clone()),
                Transform::from_xyz(0.0, 3.65, 0.0),
            ));
            // Tall tapered cylindrical shaft + vertical blue fins
            t.spawn((
                Mesh3d(meshes.add(Cylinder::new(2.2, 14.0))),
                MeshMaterial3d(white_clean.clone()),
                Transform::from_xyz(0.0, 10.6, 0.0),
            ));
            let fin_mesh = meshes.add(Cuboid::new(0.28, 13.5, 4.9));
            t.spawn((
                Mesh3d(fin_mesh.clone()),
                MeshMaterial3d(maritime_blue.clone()),
                Transform::from_xyz(0.0, 10.6, 0.0),
            ));
            t.spawn((
                Mesh3d(fin_mesh),
                MeshMaterial3d(maritime_blue.clone()),
                Transform::from_xyz(0.0, 10.6, 0.0)
                    .with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
            ));
            // 360-degree Observation Control Deck
            t.spawn((
                Mesh3d(meshes.add(Cylinder::new(4.2, 0.65))),
                MeshMaterial3d(white_clean.clone()),
                Transform::from_xyz(0.0, 17.8, 0.0),
            ));
            t.spawn((
                Mesh3d(meshes.add(Cylinder::new(3.85, 2.5))),
                MeshMaterial3d(glass_blue.clone()),
                Transform::from_xyz(0.0, 19.35, 0.0),
            ));
            // Cantilevered overhanging observation roof
            t.spawn((
                Mesh3d(meshes.add(Cylinder::new(4.9, 0.55))),
                MeshMaterial3d(maritime_blue.clone()),
                Transform::from_xyz(0.0, 20.85, 0.0),
            ));
            // Radar radome & spinning scanner
            t.spawn((
                Mesh3d(meshes.add(Sphere::new(1.15))),
                MeshMaterial3d(white_clean.clone()),
                Transform::from_xyz(-1.2, 22.1, 0.0),
            ));
            t.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.14, 2.8))),
                MeshMaterial3d(steel_silver.clone()),
                Transform::from_xyz(1.4, 22.5, 0.0),
            ));
            t.spawn((
                TowerRadar,
                Mesh3d(meshes.add(Cuboid::new(2.8, 0.22, 0.30))),
                MeshMaterial3d(sky_blue.clone()),
                Transform::from_xyz(1.4, 23.9, 0.0),
            ));
            t.spawn((
                Mesh3d(meshes.add(Sphere::new(0.20))),
                MeshMaterial3d(beacon_red.clone()),
                Transform::from_xyz(1.4, 24.3, 0.0),
            ));
        });

    // =========================================================================
    // BUILDING 2: MANUFACTURING ASSEMBLY PLANT & 3 SILOS (West Zone: X = -44.0, Z = +17.5)
    // =========================================================================
    commands
        .spawn((Cutaway("BLDG-FACTORY"), Transform::from_xyz(-44.0, 0.0, 17.5), Visibility::default()))
        .with_children(|f| {
            // Main factory production hall
            f.spawn((
                Mesh3d(meshes.add(Cuboid::new(24.0, 8.8, 17.0))),
                MeshMaterial3d(white_clean.clone()),
                Transform::from_xyz(0.0, 4.4, 0.0),
            ));
            // Sawtooth skylight roof bays (3 pitched modules)
            let saw_mesh = meshes.add(Cuboid::new(7.4, 2.2, 16.6));
            for sx in [-7.6_f32, 0.0, 7.6] {
                f.spawn((
                    Mesh3d(saw_mesh.clone()),
                    MeshMaterial3d(off_white.clone()),
                    Transform::from_xyz(sx, 9.6, 0.0)
                        .with_rotation(Quat::from_rotation_z(0.18)),
                ));
            }
            // Maritime blue industrial header band
            f.spawn((
                Mesh3d(meshes.add(Cuboid::new(24.3, 1.1, 17.3))),
                MeshMaterial3d(maritime_blue.clone()),
                Transform::from_xyz(0.0, 8.3, 0.0),
            ));
            // Clerestory factory windows along North & East sides
            f.spawn((
                Mesh3d(meshes.add(Cuboid::new(21.0, 1.8, 17.16))),
                MeshMaterial3d(glass_blue.clone()),
                Transform::from_xyz(0.0, 6.1, 0.0),
            ));
            // Twin tall clean exhaust stacks on rear corner
            let stack_mesh = meshes.add(Cylinder::new(0.62, 14.5));
            for sx in [-8.5_f32, -5.8] {
                f.spawn((
                    Mesh3d(stack_mesh.clone()),
                    MeshMaterial3d(steel_silver.clone()),
                    Transform::from_xyz(sx, 7.25, 9.6),
                ));
                f.spawn((
                    Mesh3d(meshes.add(Cylinder::new(0.68, 1.0))),
                    MeshMaterial3d(maritime_blue.clone()),
                    Transform::from_xyz(sx, 13.8, 9.6),
                ));
            }
            // 3 Tall Cylindrical Material Silos on West side + overhead pipe bridge
            let silo_mesh = meshes.add(Cylinder::new(2.2, 11.2));
            let dome_mesh = meshes.add(Sphere::new(2.2));
            for sz in [-5.2_f32, 0.0, 5.2] {
                f.spawn((
                    Mesh3d(silo_mesh.clone()),
                    MeshMaterial3d(steel_silver.clone()),
                    Transform::from_xyz(-15.5, 5.6, sz),
                ));
                f.spawn((
                    Mesh3d(dome_mesh.clone()),
                    MeshMaterial3d(white_clean.clone()),
                    Transform::from_xyz(-15.5, 11.2, sz)
                        .with_scale(Vec3::new(1.0, 0.45, 1.0)),
                ));
                // Blue ring band
                f.spawn((
                    Mesh3d(meshes.add(Cylinder::new(2.28, 0.65))),
                    MeshMaterial3d(maritime_blue.clone()),
                    Transform::from_xyz(-15.5, 9.2, sz),
                ));
            }
            // Overhead catwalk & material conveyor pipe connecting silos to factory
            f.spawn((
                Mesh3d(meshes.add(Cuboid::new(6.0, 0.75, 1.4))),
                MeshMaterial3d(maritime_blue.clone()),
                Transform::from_xyz(-13.0, 9.6, 0.0),
            ));
        });

    // =========================================================================
    // BUILDING 3: COLD STORAGE & REEFER FACILITY (East Zone: X = +42.0, Z = +17.5)
    // =========================================================================
    commands
        .spawn((Cutaway("BLDG-COLD"), Transform::from_xyz(42.0, 0.0, 17.5), Visibility::default()))
        .with_children(|c| {
            // Insulated pure-white cryo building
            c.spawn((
                Mesh3d(meshes.add(Cuboid::new(22.0, 7.4, 15.0))),
                MeshMaterial3d(white_clean.clone()),
                Transform::from_xyz(0.0, 3.7, 0.0),
            ));
            // Cryo sky-blue horizontal cooling stripe
            c.spawn((
                Mesh3d(meshes.add(Cuboid::new(22.25, 0.9, 15.25))),
                MeshMaterial3d(sky_blue.clone()),
                Transform::from_xyz(0.0, 6.7, 0.0),
            ));
            // 3 Recessed insulated dock doors on North face
            let door_mesh = meshes.add(Cuboid::new(3.2, 3.8, 0.35));
            let doorway = meshes.add(Cuboid::new(3.1, 3.7, 0.02));
            for dx in [-6.0_f32, 0.0, 6.0] {
                c.spawn((
                    GarageDoor::new(1.9, 3.8),
                    Mesh3d(door_mesh.clone()),
                    MeshMaterial3d(maritime_blue.clone()),
                    Transform::from_xyz(dx, 1.9, -7.52),
                ));
                c.spawn((
                    Mesh3d(doorway.clone()),
                    MeshMaterial3d(dark_metal.clone()),
                    Transform::from_xyz(dx, 1.9, -7.505),
                ));
            }
            // External Refrigeration Chiller Units & Silver Pipe Manifold on East side
            let chiller_mesh = meshes.add(Cuboid::new(2.2, 2.2, 3.4));
            for cz in [-4.0_f32, 0.5, 5.0] {
                c.spawn((
                    Mesh3d(chiller_mesh.clone()),
                    MeshMaterial3d(steel_silver.clone()),
                    Transform::from_xyz(12.8, 1.1, cz),
                ));
                // Top fan shroud
                c.spawn((
                    Mesh3d(meshes.add(Cylinder::new(0.75, 0.35))),
                    MeshMaterial3d(dark_metal.clone()),
                    Transform::from_xyz(12.8, 2.35, cz),
                ));
            }
            // Insulated overhead cooling pipe header
            c.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.28, 13.0))),
                MeshMaterial3d(steel_silver.clone()),
                Transform::from_xyz(12.2, 3.2, 0.5)
                    .with_rotation(Quat::from_rotation_x(FRAC_PI_2)),
            ));
        });

    // =========================================================================
    // BUILDING 4: CUSTOMS & LOGISTICS HQ OFFICE (South-East: X = +42.0, Z = +46.0)
    // =========================================================================
    commands
        .spawn((Transform::from_xyz(42.0, 0.0, 46.0), Visibility::default()))
        .with_children(|o| {
            // 3-Story modern clean white & blue glass curtain-wall HQ
            o.spawn((
                Mesh3d(meshes.add(Cuboid::new(24.0, 11.4, 13.0))),
                MeshMaterial3d(white_clean.clone()),
                Transform::from_xyz(0.0, 5.7, 0.0),
            ));
            // 3 Glass curtain-wall bands wrapping all sides
            let floor_glass = meshes.add(Cuboid::new(24.2, 2.2, 13.2));
            for fy in [2.1_f32, 5.6, 9.1] {
                o.spawn((
                    Mesh3d(floor_glass.clone()),
                    MeshMaterial3d(glass_blue.clone()),
                    Transform::from_xyz(0.0, fy, 0.0),
                ));
            }
            // Rooftop crown & helipad/mechanical penthouse
            o.spawn((
                Mesh3d(meshes.add(Cuboid::new(24.5, 0.65, 13.5))),
                MeshMaterial3d(maritime_blue.clone()),
                Transform::from_xyz(0.0, 11.6, 0.0),
            ));
            o.spawn((
                Mesh3d(meshes.add(Cuboid::new(8.5, 2.0, 5.5))),
                MeshMaterial3d(off_white.clone()),
                Transform::from_xyz(-4.0, 12.6, 0.0),
            ));
            // Cantilevered main entrance canopy facing North road
            o.spawn((
                Mesh3d(meshes.add(Cuboid::new(8.0, 0.35, 3.6))),
                MeshMaterial3d(maritime_blue.clone()),
                Transform::from_xyz(0.0, 3.6, -8.2),
            ));
        });

    // =========================================================================
    // BUILDING 5: FUEL DEPOT & SOLAR ENERGY STATION (South-West: X = -42.0, Z = +46.0)
    // =========================================================================
    commands
        .spawn((Transform::from_xyz(-42.0, 0.0, 46.0), Visibility::default()))
        .with_children(|e| {
            // 3 Horizontal Cylindrical Fuel Storage Tanks on concrete cradles
            let tank_mesh = meshes.add(Cylinder::new(1.8, 9.5));
            for tz in [-4.5_f32, 0.0, 4.5] {
                e.spawn((
                    Mesh3d(tank_mesh.clone()),
                    MeshMaterial3d(white_clean.clone()),
                    Transform::from_xyz(-6.5, 2.2, tz)
                        .with_rotation(Quat::from_rotation_z(FRAC_PI_2)),
                ));
                e.spawn((
                    Mesh3d(meshes.add(Cylinder::new(1.86, 0.6))),
                    MeshMaterial3d(maritime_blue.clone()),
                    Transform::from_xyz(-6.5, 2.2, tz)
                        .with_rotation(Quat::from_rotation_z(FRAC_PI_2)),
                ));
            }
            // Truck Refueling Canopy Station (pillars placed on North/South edges so TANKER-01 drives cleanly underneath!)
            e.spawn((
                Mesh3d(meshes.add(Cuboid::new(11.0, 0.45, 7.6))),
                MeshMaterial3d(maritime_blue.clone()),
                Transform::from_xyz(6.5, 4.9, -3.5),
            ));
            let col_mesh = meshes.add(Cuboid::new(0.42, 4.9, 0.42));
            for cx in [2.2_f32, 10.8] {
                for cz in [-6.8_f32, -0.2] {
                    e.spawn((
                        Mesh3d(col_mesh.clone()),
                        MeshMaterial3d(white_clean.clone()),
                        Transform::from_xyz(cx, 2.45, cz),
                    ));
                }
            }
            // 2 Rows of Angled Blue Solar Photovoltaic Panel Arrays
            let panel_mesh = meshes.add(Cuboid::new(11.0, 0.14, 3.2));
            // Rows sit between the canopy (z <= 46.3) and the oil bund (z >= 53.9)
            for sz in [2.2_f32, 5.6] {
                e.spawn((
                    Mesh3d(panel_mesh.clone()),
                    MeshMaterial3d(solar_cell_mat.clone()),
                    Transform::from_xyz(6.5, 2.1, sz)
                        .with_rotation(Quat::from_rotation_x(0.32)),
                ));
                e.spawn((
                    Mesh3d(meshes.add(Cuboid::new(10.2, 1.8, 0.22))),
                    MeshMaterial3d(steel_silver.clone()),
                    Transform::from_xyz(6.5, 0.9, sz),
                ));
            }
        });

    // =========================================================================
    // BUILDING 6: SOUTH OUTBOUND DISPATCH WAREHOUSE (Center South: X = 0.0, Z = +47.0)
    // =========================================================================
    commands
        .spawn((Cutaway("BLDG-SOUTH"), Transform::from_xyz(0.0, 0.0, 47.0), Visibility::default()))
        .with_children(|w| {
            w.spawn((
                Mesh3d(meshes.add(Cuboid::new(30.0, 7.2, 15.0))),
                MeshMaterial3d(white_clean.clone()),
                Transform::from_xyz(0.0, 3.6, 0.0),
            ));
            w.spawn((
                Mesh3d(meshes.add(Cuboid::new(30.4, 0.95, 15.4))),
                MeshMaterial3d(maritime_blue.clone()),
                Transform::from_xyz(0.0, 6.9, 0.0),
            ));
            // Rooftop solar array covering South Dispatch Warehouse
            let roof_solar = meshes.add(Cuboid::new(26.0, 0.14, 4.2));
            for rz in [-3.4_f32, 3.4] {
                w.spawn((
                    Mesh3d(roof_solar.clone()),
                    MeshMaterial3d(solar_cell_mat.clone()),
                    Transform::from_xyz(0.0, 7.65, rz)
                        .with_rotation(Quat::from_rotation_x(0.14)),
                ));
            }
            // 4 Roll-up loading bay doors facing South Ring Road
            let bay_door = meshes.add(Cuboid::new(3.8, 4.2, 0.3));
            let bay_opening = meshes.add(Cuboid::new(3.7, 4.1, 0.02));
            for bx in [-10.5_f32, -3.5, 3.5, 10.5] {
                w.spawn((
                    GarageDoor::new(2.1, 4.2),
                    Mesh3d(bay_door.clone()),
                    MeshMaterial3d(off_white.clone()),
                    Transform::from_xyz(bx, 2.1, -7.52),
                ));
                w.spawn((
                    Mesh3d(bay_opening.clone()),
                    MeshMaterial3d(dark_metal.clone()),
                    Transform::from_xyz(bx, 2.1, -7.505),
                ));
                w.spawn((
                    Mesh3d(meshes.add(Cuboid::new(4.2, 0.35, 1.4))),
                    MeshMaterial3d(sky_blue.clone()),
                    Transform::from_xyz(bx, 4.45, -8.1),
                ));
            }
        });

    crate::environment::building_details::spawn_building_details(&mut commands, &mut meshes, &mut materials);
    // Names on each building's front band, all facing north toward the roads
    for (text, pos, h, cut) in [
        ("CUSTOMS HQ", Vec3::new(42.0, 11.6, 39.22), 0.45, None),
        ("COLD STORAGE", Vec3::new(42.0, 6.7, 9.85), 0.5, Some("BLDG-COLD")),
        ("ASSEMBLY PLANT", Vec3::new(-44.0, 8.3, 8.82), 0.6, Some("BLDG-FACTORY")),
        ("DISPATCH CENTER", Vec3::new(0.0, 6.9, 39.27), 0.55, Some("BLDG-SOUTH")),
        ("PORT CONTROL", Vec3::new(62.0, 3.65, -9.13), 0.35, None),
    ] {
        let art = crate::labels::make_label(&mut meshes, &mut materials, &mut images, text, Color::WHITE, h);
        let label = crate::labels::spawn_label(&mut commands, &art, pos, crate::labels::FACE_NEG_Z, None);
        if let Some(id) = cut {
            commands.entity(label).insert((Cutaway(id), Visibility::default()));
        }
    }

    // =========================================================================
    // HARBOR BREAKWATER PIER & LIGHTHOUSE (Far North-West: X = -64.0, Z = -46.0)
    // =========================================================================
    commands
        .spawn((Transform::from_xyz(-64.0, -1.3, -46.0), Visibility::default()))
        .with_children(|lh| {
            // Stone/concrete breakwater jetty
            lh.spawn((
                Mesh3d(meshes.add(Cuboid::new(48.0, 2.4, 6.5))),
                MeshMaterial3d(off_white.clone()),
                Transform::from_xyz(-16.0, 0.6, 0.0),
            ));
            // Classic white-and-blue coastal lighthouse tower
            lh.spawn((
                Mesh3d(meshes.add(Cylinder::new(2.0, 12.5))),
                MeshMaterial3d(white_clean.clone()),
                Transform::from_xyz(5.0, 7.6, 0.0),
            ));
            lh.spawn((
                Mesh3d(meshes.add(Cylinder::new(2.08, 2.6))),
                MeshMaterial3d(maritime_blue.clone()),
                Transform::from_xyz(5.0, 7.6, 0.0),
            ));
            lh.spawn((
                Mesh3d(meshes.add(Cylinder::new(2.4, 0.45))),
                MeshMaterial3d(maritime_blue.clone()),
                Transform::from_xyz(5.0, 13.9, 0.0),
            ));
            // Lantern room + glowing rotating beacon
            lh.spawn((
                LighthouseBeam,
                Mesh3d(meshes.add(Cylinder::new(1.3, 1.8))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::srgb(1.0, 0.96, 0.78),
                    emissive: LinearRgba::new(2.8, 2.5, 1.6, 1.0),
                    ..default()
                })),
                Transform::from_xyz(5.0, 15.0, 0.0),
            ));
            lh.spawn((
                Mesh3d(meshes.add(Sphere::new(1.55))),
                MeshMaterial3d(maritime_blue),
                Transform::from_xyz(5.0, 16.0, 0.0)
                    .with_scale(Vec3::new(1.0, 0.65, 1.0)),
            ));
        });
}

pub fn animate_port_structures(
    time: Res<Time>,
    config: Res<SimConfig>,
    mut radar_q: Query<&mut Transform, With<TowerRadar>>,
) {
    if config.paused {
        return;
    }
    let dt = time.delta_secs();
    for mut tf in &mut radar_q {
        tf.rotate_y(dt * 1.9);
    }
}
