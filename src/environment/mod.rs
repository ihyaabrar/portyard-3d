pub mod buildings;
pub mod effects;
pub mod ground;
pub mod racks;
pub mod rail_station;
pub mod textures;
pub mod warehouse;

use bevy::prelude::*;
use crate::simulation::{LightingMode, SimConfig};

pub struct EnvironmentPlugin;

impl Plugin for EnvironmentPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<racks::RackRegistry>()
            .add_systems(
                Startup,
                (
                    textures::init_procedural_textures,
                    setup_lighting,
                    spawn_sky_clouds,
                    ground::spawn_ground_and_port,
                    warehouse::spawn_warehouse,
                    buildings::spawn_industrial_buildings,
                    rail_station::spawn_rail_station_and_oil_terminal,
                    effects::spawn_atmospheric_effects,
                    racks::spawn_storage_racks,
                )
                    .chain(),
            )
            .add_systems(
                Update,
                (
                    update_lighting_mode,
                    animate_sky_clouds,
                    ground::animate_ocean_surface,
                    buildings::animate_port_structures,
                    rail_station::animate_rmg_crane,
                    effects::animate_atmospheric_effects,
                    warehouse::update_dock_status_light,
                ),
            );
    }
}

#[derive(Component)]
pub struct SunLight;

#[derive(Component)]
pub struct YardFloodLight;

#[derive(Component)]
pub struct SkyCloud {
    pub speed: f32,
}

fn spawn_sky_clouds(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let cloud_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.98, 0.99, 1.0, 0.88),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 1.0,
        unlit: true,
        ..default()
    });
    let puff_mesh = meshes.add(Sphere::new(3.6));
    let cloud_positions: [(f32, f32, f32, f32); 7] = [
        (-72.0, 38.0, -58.0, 0.55),
        (-28.0, 42.0, -68.0, 0.45),
        (24.0, 36.0, -54.0, 0.62),
        (68.0, 44.0, -64.0, 0.48),
        (-54.0, 46.0, 32.0, 0.40),
        (12.0, 48.0, 56.0, 0.52),
        (78.0, 40.0, 22.0, 0.44),
    ];

    for (cx, cy, cz, speed) in cloud_positions {
        commands
            .spawn((
                SkyCloud { speed },
                Transform::from_xyz(cx, cy, cz),
                Visibility::default(),
            ))
            .with_children(|c| {
                c.spawn((
                    Mesh3d(puff_mesh.clone()),
                    MeshMaterial3d(cloud_mat.clone()),
                    Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::new(2.2, 0.65, 1.2)),
                ));
                c.spawn((
                    Mesh3d(puff_mesh.clone()),
                    MeshMaterial3d(cloud_mat.clone()),
                    Transform::from_xyz(-4.2, -0.5, 0.6).with_scale(Vec3::new(1.5, 0.55, 1.0)),
                ));
                c.spawn((
                    Mesh3d(puff_mesh.clone()),
                    MeshMaterial3d(cloud_mat.clone()),
                    Transform::from_xyz(4.4, -0.4, -0.4).with_scale(Vec3::new(1.6, 0.52, 0.95)),
                ));
            });
    }
}

fn animate_sky_clouds(
    time: Res<Time>,
    config: Res<SimConfig>,
    mut cloud_q: Query<(&SkyCloud, &mut Transform)>,
) {
    if config.paused {
        return;
    }
    let dt = time.delta_secs() * config.speed;
    for (cloud, mut tf) in &mut cloud_q {
        tf.translation.x += cloud.speed * dt;
        if tf.translation.x > 115.0 {
            tf.translation.x = -115.0;
        }
    }
}

fn setup_lighting(mut commands: Commands) {
    commands.insert_resource(ClearColor(Color::srgb(0.82, 0.91, 0.99)));
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.92, 0.96, 1.0),
        brightness: 450.0,
        affects_lightmapped_meshes: true,
    });

    commands.spawn((
        SunLight,
        DirectionalLight {
            color: Color::srgb(1.0, 0.99, 0.96),
            illuminance: 14_500.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(36.0, 48.0, 28.0).looking_at(Vec3::new(0.0, 0.0, 4.0), Vec3::Y),
    ));
}

fn update_lighting_mode(
    config: Res<SimConfig>,
    mut clear_color: ResMut<ClearColor>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut sun_q: Query<(&mut DirectionalLight, &mut Transform), With<SunLight>>,
    mut flood_q: Query<&mut PointLight, With<YardFloodLight>>,
) {
    if !config.is_changed() {
        return;
    }

    match config.lighting {
        LightingMode::Day => {
            clear_color.0 = Color::srgb(0.82, 0.91, 0.99);
            ambient.color = Color::srgb(0.92, 0.96, 1.0);
            ambient.brightness = 450.0;
            if let Ok((mut light, mut tf)) = sun_q.single_mut() {
                light.color = Color::srgb(1.0, 0.99, 0.96);
                light.illuminance = 14_500.0;
                *tf = Transform::from_xyz(36.0, 48.0, 28.0)
                    .looking_at(Vec3::new(0.0, 0.0, 4.0), Vec3::Y);
            }
            for mut flood in &mut flood_q {
                flood.intensity = 0.0;
            }
        }
        LightingMode::Sunset => {
            clear_color.0 = Color::srgb(0.95, 0.78, 0.66);
            ambient.color = Color::srgb(0.98, 0.84, 0.74);
            ambient.brightness = 290.0;
            if let Ok((mut light, mut tf)) = sun_q.single_mut() {
                light.color = Color::srgb(1.0, 0.74, 0.52);
                light.illuminance = 8_500.0;
                *tf = Transform::from_xyz(-42.0, 18.0, 22.0)
                    .looking_at(Vec3::new(0.0, 0.0, 4.0), Vec3::Y);
            }
            for mut flood in &mut flood_q {
                flood.intensity = 400_000.0;
            }
        }
        LightingMode::Night => {
            clear_color.0 = Color::srgb(0.05, 0.10, 0.18);
            ambient.color = Color::srgb(0.35, 0.52, 0.78);
            ambient.brightness = 140.0;
            if let Ok((mut light, mut tf)) = sun_q.single_mut() {
                light.color = Color::srgb(0.65, 0.78, 1.0);
                light.illuminance = 2_000.0;
                *tf = Transform::from_xyz(24.0, 34.0, -20.0)
                    .looking_at(Vec3::new(0.0, 0.0, 4.0), Vec3::Y);
            }
            for mut flood in &mut flood_q {
                flood.intensity = 1_600_000.0;
            }
        }
    }
}
