pub mod batching;
pub mod building_details;
pub mod buildings;
pub mod effects;
pub mod ground;
pub mod racks;
pub mod rail_station;
pub mod textures;
pub mod warehouse;

use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use crate::simulation::{LightingMode, SimConfig};

pub struct EnvironmentPlugin;

impl Plugin for EnvironmentPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<racks::RackRegistry>()
            .init_resource::<buildings::HiddenBuilding>()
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
                    buildings::animate_garage_doors,
                    buildings::update_cutaway,
                    skip_flat_shadow_casters,
                    batching::batch_static_meshes.after(skip_flat_shadow_casters),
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
    let dt = time.delta_secs();
    for (cloud, mut tf) in &mut cloud_q {
        tf.translation.x += cloud.speed * dt;
        if tf.translation.x > 115.0 {
            tf.translation.x = -115.0;
        }
    }
}

/// Paint, kerb-less roads, slabs, decals and the sea are too thin to throw a visible
/// shadow, so they are left out of the shadow pass.
fn skip_flat_shadow_casters(
    mut commands: Commands,
    added: Query<(Entity, &bevy::camera::primitives::Aabb), (Added<bevy::camera::primitives::Aabb>, Without<bevy::light::NotShadowCaster>)>,
) {
    for (entity, aabb) in &added {
        if aabb.half_extents.y < 0.06 {
            commands.entity(entity).insert(bevy::light::NotShadowCaster);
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

/// Target look for one lighting mode.
struct LightingPreset {
    sky: Color,
    ambient_color: Color,
    ambient_brightness: f32,
    sun_color: Color,
    sun_illuminance: f32,
    sun_pos: Vec3,
    flood_intensity: f32,
    bloom: f32,
}

fn lighting_preset(mode: LightingMode) -> LightingPreset {
    match mode {
        LightingMode::Day => LightingPreset {
            sky: Color::srgb(0.82, 0.91, 0.99),
            ambient_color: Color::srgb(0.92, 0.96, 1.0),
            ambient_brightness: 450.0,
            sun_color: Color::srgb(1.0, 0.99, 0.96),
            sun_illuminance: 14_500.0,
            sun_pos: Vec3::new(36.0, 48.0, 28.0),
            flood_intensity: 0.0,
            bloom: 0.0,
        },
        LightingMode::Sunset => LightingPreset {
            sky: Color::srgb(0.95, 0.78, 0.66),
            ambient_color: Color::srgb(0.98, 0.84, 0.74),
            ambient_brightness: 290.0,
            sun_color: Color::srgb(1.0, 0.74, 0.52),
            sun_illuminance: 8_500.0,
            sun_pos: Vec3::new(-42.0, 18.0, 22.0),
            flood_intensity: 400_000.0,
            bloom: 0.10,
        },
        LightingMode::Night => LightingPreset {
            sky: Color::srgb(0.05, 0.10, 0.18),
            ambient_color: Color::srgb(0.35, 0.52, 0.78),
            ambient_brightness: 140.0,
            sun_color: Color::srgb(0.65, 0.78, 1.0),
            sun_illuminance: 2_000.0,
            sun_pos: Vec3::new(24.0, 34.0, -20.0),
            flood_intensity: 1_600_000.0,
            bloom: 0.20,
        },
    }
}

fn mix_color(from: Color, to: Color, t: f32) -> Color {
    let a = from.to_linear();
    let b = to.to_linear();
    Color::LinearRgba(LinearRgba::new(
        a.red + (b.red - a.red) * t,
        a.green + (b.green - a.green) * t,
        a.blue + (b.blue - a.blue) * t,
        a.alpha + (b.alpha - a.alpha) * t,
    ))
}

/// Eases sky, ambient, sun, fog, and floodlights toward the selected mode over ~1.5s
/// instead of snapping, so switching Day/Sunset/Night reads as a time-of-day change.
fn update_lighting_mode(
    time: Res<Time<Real>>,
    config: Res<SimConfig>,
    mut blend: Local<Option<f32>>,
    mut clear_color: ResMut<ClearColor>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut sun_q: Query<(&mut DirectionalLight, &mut Transform), With<SunLight>>,
    mut flood_q: Query<(&mut PointLight, &mut Visibility), With<YardFloodLight>>,
    mut fog_q: Query<&mut DistanceFog>,
    mut bloom_q: Query<&mut Bloom>,
) {
    if config.is_changed() {
        *blend = Some(0.0);
    }
    let Some(progress) = *blend else {
        return;
    };
    let next = (progress + time.delta_secs() / 1.5).min(1.0);
    // Ease toward the target each frame; the step size shrinks so the motion settles
    let t = if next >= 1.0 { 1.0 } else { (time.delta_secs() * 3.0).min(1.0) };
    *blend = if next >= 1.0 { None } else { Some(next) };

    let target = lighting_preset(config.lighting);
    clear_color.0 = mix_color(clear_color.0, target.sky, t);
    ambient.color = mix_color(ambient.color, target.ambient_color, t);
    ambient.brightness += (target.ambient_brightness - ambient.brightness) * t;
    if let Ok((mut light, mut tf)) = sun_q.single_mut() {
        light.color = mix_color(light.color, target.sun_color, t);
        light.illuminance += (target.sun_illuminance - light.illuminance) * t;
        let goal = Transform::from_translation(target.sun_pos)
            .looking_at(Vec3::new(0.0, 0.0, 4.0), Vec3::Y);
        tf.translation = tf.translation.lerp(goal.translation, t);
        tf.rotation = tf.rotation.slerp(goal.rotation, t);
    }
    for (mut flood, mut vis) in &mut flood_q {
        flood.intensity += (target.flood_intensity - flood.intensity) * t;
        // A dark light still fills WebGL2's small clusterable-object list; hide it so it is skipped
        let want = if flood.intensity < 1.0 { Visibility::Hidden } else { Visibility::Inherited };
        if *vis != want {
            *vis = want;
        }
    }
    for mut fog in &mut fog_q {
        fog.color = mix_color(fog.color, target.sky, t);
    }
    for mut bloom in &mut bloom_q {
        bloom.intensity += (target.bloom - bloom.intensity) * t;
    }
}
