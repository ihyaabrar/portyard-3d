pub mod crane;
pub mod forklift;
pub mod ship;
pub mod traffic;
pub mod train;
pub mod truck;

use bevy::prelude::*;
use crate::simulation::SimConfig;

pub struct VehiclesPlugin;

impl Plugin for VehiclesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Startup,
            (
                ship::spawn_cargo_ship,
                crane::spawn_sts_crane,
                train::spawn_freight_train,
                truck::spawn_initial_truck,
                forklift::spawn_forklifts,
                traffic::spawn_yard_traffic,
            ),
        )
        .add_systems(
            Update,
            (
                ship::animate_cargo_ship,
                crane::animate_sts_crane,
                train::update_freight_train,
                truck::update_truck_system,
                forklift::update_forklift_system,
                traffic::update_yard_traffic,
                animate_amber_beacons,
            ),
        );
    }
}

#[derive(Component)]
pub struct VehicleTag {
    pub id: String,
}

#[derive(Component)]
pub struct AmberBeacon {
    pub phase: f32,
}

/// Smoothly moves `transform` toward `target_xz` on the XZ plane.
/// Returns `(arrived, actual_speed)`.
pub fn move_towards_xz(
    transform: &mut Transform,
    target: Vec3,
    speed: f32,
    dt: f32,
    face_movement: bool,
) -> (bool, f32) {
    let current = Vec3::new(transform.translation.x, 0.0, transform.translation.z);
    let goal = Vec3::new(target.x, 0.0, target.z);
    let delta = goal - current;
    let dist = delta.length();
    if dist < 0.05 {
        transform.translation.x = target.x;
        transform.translation.z = target.z;
        return (true, 0.0);
    }

    let step = (speed * dt).min(dist);
    let dir = delta / dist;
    transform.translation.x += dir.x * step;
    transform.translation.z += dir.z * step;

    if face_movement && dist > 0.08 {
        let target_yaw = dir.x.atan2(dir.z);
        let target_rot = Quat::from_rotation_y(target_yaw);
        transform.rotation = transform.rotation.slerp(target_rot, (dt * 7.5).min(1.0));
    }

    (false, step / dt.max(0.0001))
}

pub fn rotate_towards_yaw(transform: &mut Transform, target_yaw: f32, dt: f32) -> bool {
    let target_rot = Quat::from_rotation_y(target_yaw);
    transform.rotation = transform.rotation.slerp(target_rot, (dt * 8.0).min(1.0));
    transform.rotation.angle_between(target_rot) < 0.04
}

fn animate_amber_beacons(
    time: Res<Time>,
    config: Res<SimConfig>,
    beacon_q: Query<(&AmberBeacon, &MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if config.paused {
        return;
    }
    let t = time.elapsed_secs() * config.speed;
    for (beacon, mat_handle) in &beacon_q {
        if let Some(mut mat) = materials.get_mut(&mat_handle.0) {
            let pulse = ((t * 6.5 + beacon.phase).sin() * 0.5 + 0.5).powf(2.0);
            mat.emissive = LinearRgba::new(2.8 * pulse, 1.6 * pulse, 0.1 * pulse, 1.0);
        }
    }
}
