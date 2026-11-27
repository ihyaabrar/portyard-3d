use bevy::prelude::*;
use crate::simulation::SimConfig;
use crate::vehicles::ship::{CargoShip, ShipPhase};
use crate::vehicles::train::{FreightTrain, TrainPhase};

#[derive(Component)]
pub struct SmokePuff {
    pub origin: Vec3,
    pub age: f32,
    pub max_age: f32,
    pub is_train_puff: bool,
}

#[derive(Component)]
pub struct ShipWakeFoam {
    pub index: usize,
}

pub fn spawn_atmospheric_effects(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // 1. Soft rising white steam/smoke puffs for Manufacturing Plant twin stacks & Locomotive
    let smoke_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.95, 0.97, 1.0, 0.52),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 1.0,
        unlit: true,
        ..default()
    });
    let puff_mesh = meshes.add(Sphere::new(0.75));

    // Twin factory stack tops: world X = -52.5 & -49.8, Y = 14.8, Z = 27.1
    let stack_origins = [
        Vec3::new(-52.5, 14.8, 27.1),
        Vec3::new(-49.8, 14.8, 27.1),
    ];
    for origin in stack_origins {
        for i in 0..4 {
            commands.spawn((
                SmokePuff {
                    origin,
                    age: (i as f32) * 1.1,
                    max_age: 4.4,
                    is_train_puff: false,
                },
                Mesh3d(puff_mesh.clone()),
                MeshMaterial3d(smoke_mat.clone()),
                Transform::from_translation(origin),
            ));
        }
    }

    // 3 locomotive exhaust puffs that track the Freight Train dynamically
    for i in 0..3 {
        commands.spawn((
            SmokePuff {
                origin: Vec3::new(-138.0, 4.2, 81.2),
                age: (i as f32) * 0.8,
                max_age: 2.4,
                is_train_puff: true,
            },
            Mesh3d(puff_mesh.clone()),
            MeshMaterial3d(smoke_mat.clone()),
            Transform::from_xyz(-138.0, 4.2, 81.2),
        ));
    }

    // 2. Maritime Wake Foam strips trailing behind SHIP-01 when sailing
    let foam_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.92, 0.97, 1.0, 0.58),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.25,
        unlit: true,
        ..default()
    });
    let foam_mesh = meshes.add(Cuboid::new(5.5, 0.04, 1.15));
    for i in 0..4 {
        commands.spawn((
            ShipWakeFoam { index: i },
            Mesh3d(foam_mesh.clone()),
            MeshMaterial3d(foam_mat.clone()),
            Transform::from_xyz(-70.0, -1.28, -16.2),
            Visibility::Hidden,
        ));
    }
}

pub fn animate_atmospheric_effects(
    time: Res<Time>,
    config: Res<SimConfig>,
    ship_q: Query<(&CargoShip, &Transform), (Without<SmokePuff>, Without<ShipWakeFoam>)>,
    train_q: Query<(&FreightTrain, &Transform), (Without<SmokePuff>, Without<ShipWakeFoam>, Without<CargoShip>)>,
    mut puff_q: Query<(&mut SmokePuff, &mut Transform, &mut Visibility), Without<ShipWakeFoam>>,
    mut wake_q: Query<(&ShipWakeFoam, &mut Transform, &mut Visibility), Without<SmokePuff>>,
) {
    if config.paused {
        return;
    }
    let dt = time.delta_secs() * config.speed;

    let train_info = train_q.single().ok();

    for (mut puff, mut tf, mut vis) in &mut puff_q {
        if puff.is_train_puff {
            if let Some((train, t_tf)) = train_info {
                let moving = matches!(train.phase, TrainPhase::Arriving | TrainPhase::Departing);
                if !moving {
                    *vis = Visibility::Hidden;
                    continue;
                }
                *vis = Visibility::Visible;
                puff.origin = Vec3::new(t_tf.translation.x - 1.5, 4.2, t_tf.translation.z);
            } else {
                *vis = Visibility::Hidden;
                continue;
            }
        }

        puff.age += dt;
        if puff.age >= puff.max_age {
            puff.age -= puff.max_age;
        }
        let frac = puff.age / puff.max_age;
        let rise = if puff.is_train_puff { 3.2 } else { 7.5 };
        let drift_x = if puff.is_train_puff { -frac * 4.5 } else { frac * 2.8 };
        tf.translation = puff.origin + Vec3::new(drift_x, frac * rise, (frac * 3.0).sin() * 0.45);
        let scale = (0.45 + frac * 1.45) * (1.0 - frac * 0.45);
        tf.scale = Vec3::splat(scale.max(0.15));
    }

    if let Ok((ship, s_tf)) = ship_q.single() {
        let sailing = matches!(ship.phase, ShipPhase::SailingIn | ShipPhase::SailingOut);
        let t = time.elapsed_secs();
        for (wake, mut w_tf, mut w_vis) in &mut wake_q {
            if !sailing {
                *w_vis = Visibility::Hidden;
                continue;
            }
            *w_vis = Visibility::Visible;
            let offset_x = -20.0 - (wake.index as f32) * 5.8 - ((t * 2.4) % 1.0) * 1.8;
            let spread_z = if wake.index % 2 == 0 { 1.4 } else { -1.4 };
            w_tf.translation = Vec3::new(
                s_tf.translation.x + offset_x,
                -1.28,
                s_tf.translation.z + spread_z,
            );
            let widen = 1.0 + (wake.index as f32) * 0.35;
            w_tf.scale = Vec3::new(1.0, 1.0, widen);
        }
    }
}
