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
                spin_wheels,
                add_number_plates,
            ),
        );
    }
}

/// Plate text, front plate centre and rear plate centre in the vehicle's local frame, and
/// whether the vehicle drives along +X (the flatbed) instead of +Z.
fn plate_spec(id: &str) -> Option<(&'static str, Vec3, Vec3, bool)> {
    // Chassis trucks share `traffic::spawn_chassis_and_wheels`: frame ends at z 3.25 / -3.45
    let chassis = |t| Some((t, Vec3::new(0.0, 0.66, 3.27), Vec3::new(0.0, 0.66, -3.47), false));
    match id {
        "TRK-ACTIVE" => Some(("B 9071 PYD", Vec3::new(3.59, 0.74, 0.0), Vec3::new(-3.53, 0.62, 0.0), true)),
        "REEFER-01" => chassis("B 9402 PYR"),
        "TANKER-01" => chassis("B 9517 PYT"),
        "RAIL-TRK-01" => chassis("B 9638 PYK"),
        "VAN-01" => Some(("B 9183 PYV", Vec3::new(0.0, 0.70, 2.59), Vec3::new(0.0, 0.55, -2.52), false)),
        _ => None,
    }
}

type PlateArt = (Handle<Mesh>, Handle<StandardMaterial>, Vec<(&'static str, crate::labels::LabelArt)>);

/// Front and rear number plates, added whenever a road vehicle spawns (the flatbed respawns
/// for every delivery).
fn add_number_plates(
    mut commands: Commands,
    added: Query<(Entity, &VehicleTag), Added<VehicleTag>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut art: Local<Option<PlateArt>>,
) {
    use crate::labels::{FACE_NEG_X, FACE_NEG_Z, FACE_POS_X, FACE_POS_Z};
    for (entity, tag) in &added {
        let Some((text, front, rear, x_forward)) = plate_spec(&tag.id) else {
            continue;
        };
        let (plate_mesh, plate_mat, texts) = art.get_or_insert_with(|| {
            (
                meshes.add(Cuboid::new(0.58, 0.15, 0.02)),
                materials.add(StandardMaterial {
                    base_color: Color::srgb(0.95, 0.96, 0.97),
                    perceptual_roughness: 0.6,
                    ..default()
                }),
                Vec::new(),
            )
        });
        if !texts.iter().any(|(t, _)| *t == text) {
            let label = crate::labels::make_label(&mut meshes, &mut materials, &mut images, text, Color::srgb(0.05, 0.05, 0.06), 0.06);
            texts.push((text, label));
        }
        let label = &texts.iter().find(|(t, _)| *t == text).unwrap().1;
        let (yaw_front, yaw_rear) = if x_forward { (FACE_POS_X, FACE_NEG_X) } else { (FACE_POS_Z, FACE_NEG_Z) };
        for (pos, yaw) in [(front, yaw_front), (rear, yaw_rear)] {
            let normal = Quat::from_rotation_y(yaw) * Vec3::Z;
            commands.spawn((
                Mesh3d(plate_mesh.clone()),
                MeshMaterial3d(plate_mat.clone()),
                Transform::from_translation(pos).with_rotation(Quat::from_rotation_y(yaw)),
                ChildOf(entity),
            ));
            crate::labels::spawn_label(&mut commands, label, pos + normal * 0.012, yaw, Some(entity));
        }
    }
}

#[derive(Component)]
pub struct VehicleTag {
    pub id: String,
}

/// Rolls a wheel whose axle is its local Z axis by the distance its centre travelled.
#[derive(Component)]
pub struct SpinWheel {
    pub radius: f32,
    pub last: Option<Vec3>,
}

impl SpinWheel {
    pub fn new(radius: f32) -> Self {
        Self { radius, last: None }
    }
}

/// Rolling without slip: v + w x r_contact = 0 with r_contact = -radius * Y, which gives
/// a turn about the axle of (travel . (axle x Y)) / radius.
pub fn roll_angle(axle: Vec3, travel: Vec3, radius: f32) -> f32 {
    travel.dot(axle.cross(Vec3::Y)) / radius
}

/// Six lug nuts repeat every 60 degrees; turning more than a third of that per frame
/// strobes (the wheel seems to stop or run backwards), so the visible spin is capped.
/// shortcut: fast wheels turn slower than true rolling, fine at yard speeds.
const MAX_SPIN_PER_FRAME: f32 = 0.3;

fn spin_wheels(mut q: Query<(&mut SpinWheel, &mut Transform, &GlobalTransform)>) {
    for (mut w, mut tf, gt) in &mut q {
        let p = gt.translation();
        if let Some(last) = w.last {
            let angle = roll_angle(*gt.back(), p - last, w.radius);
            // Ignore teleports (respawn, reset) so a wheel doesn't whirl once
            if angle.abs() < 3.0 {
                tf.rotate_local_z(angle.clamp(-MAX_SPIN_PER_FRAME, MAX_SPIN_PER_FRAME));
            }
        }
        w.last = Some(p);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wheel_rolls_forward_with_travel() {
        // Axle along +Z, driving toward +X: the top of the wheel moves forward, i.e. a
        // negative turn about +Z (right-hand rule), one radian per radius travelled.
        let a = roll_angle(Vec3::Z, Vec3::new(0.5, 0.0, 0.0), 0.5);
        assert!((a + 1.0).abs() < 1e-5);
        assert_eq!(roll_angle(Vec3::Z, Vec3::new(0.0, 0.0, 2.0), 0.5), 0.0);
    }

    #[test]
    fn spin_system_rolls_child_wheel_forward_and_keeps_it_upright() {
        let mut app = App::new();
        app.add_plugins(bevy::transform::TransformPlugin).add_systems(Update, spin_wheels);
        let truck = app.world_mut().spawn(Transform::default()).id();
        let wheel = app
            .world_mut()
            .spawn((SpinWheel::new(0.5), Transform::from_xyz(0.0, 0.5, 1.0), ChildOf(truck)))
            .id();
        app.update();
        for _ in 0..10 {
            app.world_mut().get_mut::<Transform>(truck).unwrap().translation.x += 0.05;
            app.update();
        }
        let rot = app.world().get::<Transform>(wheel).unwrap().rotation;
        assert!((rot * Vec3::Z - Vec3::Z).length() < 1e-4, "axle must stay on Z");
        let top = rot * Vec3::Y;
        assert!(top.x > 0.3, "top of the wheel moves forward with the truck, got {top:?}");
    }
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
    let t = time.elapsed_secs();
    for (beacon, mat_handle) in &beacon_q {
        if let Some(mut mat) = materials.get_mut(&mat_handle.0) {
            let pulse = ((t * 6.5 + beacon.phase).sin() * 0.5 + 0.5).powf(2.0);
            mat.emissive = LinearRgba::new(2.8 * pulse, 1.6 * pulse, 0.1 * pulse, 1.0);
        }
    }
}
