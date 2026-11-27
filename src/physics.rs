use bevy::prelude::*;

pub struct PhysicsPlugin;

impl Plugin for PhysicsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SpatialVehicleCache>()
            .add_systems(PreUpdate, update_spatial_vehicle_cache);
    }
}

/// Kinematic physics & anti-collision envelope for every road/yard vehicle.
#[derive(Component, Clone, Debug)]
pub struct VehiclePhysics {
    pub unit_id: String,
    pub speed: f32,
    pub max_speed: f32,
    pub accel: f32,
    pub brake_decel: f32,
    pub half_length: f32,
    pub half_width: f32,
    pub safety_gap: f32,
    pub yield_reason: Option<String>,
}

impl VehiclePhysics {
    pub fn truck(unit_id: impl Into<String>, max_speed: f32) -> Self {
        Self {
            unit_id: unit_id.into(),
            speed: 0.0,
            max_speed,
            accel: 4.5,
            brake_decel: 9.5,
            half_length: 3.6,
            half_width: 1.3,
            safety_gap: 2.8,
            yield_reason: None,
        }
    }

    pub fn forklift(unit_id: impl Into<String>, max_speed: f32) -> Self {
        Self {
            unit_id: unit_id.into(),
            speed: 0.0,
            max_speed,
            accel: 5.5,
            brake_decel: 11.0,
            half_length: 1.5,
            half_width: 0.75,
            safety_gap: 1.4,
            yield_reason: None,
        }
    }

    pub fn speed_kmh(&self) -> f32 {
        (self.speed * 3.6).abs()
    }
}

#[derive(Clone, Debug)]
pub struct VehicleBodySnapshot {
    pub entity: Entity,
    pub unit_id: String,
    pub pos: Vec3,
    pub forward: Vec3,
    pub half_length: f32,
    pub half_width: f32,
    /// Unit this body was yielding to last frame (used to break mutual waits).
    pub yielding_to: Option<String>,
}

#[derive(Resource, Default)]
pub struct SpatialVehicleCache {
    pub bodies: Vec<VehicleBodySnapshot>,
}

fn update_spatial_vehicle_cache(
    mut cache: ResMut<SpatialVehicleCache>,
    query: Query<(Entity, &VehiclePhysics, &GlobalTransform)>,
) {
    cache.bodies.clear();
    for (entity, phys, gtf) in &query {
        let (_, rot, pos) = gtf.to_scale_rotation_translation();
        let fwd = (rot * Vec3::Z).normalize_or_zero();
        cache.bodies.push(VehicleBodySnapshot {
            entity,
            unit_id: phys.unit_id.clone(),
            pos,
            forward: Vec3::new(fwd.x, 0.0, fwd.z).normalize_or_zero(),
            half_length: phys.half_length,
            half_width: phys.half_width,
            yielding_to: phys.yield_reason.clone(),
        });
    }
}

/// Checks if any other vehicle blocks the forward lookahead corridor of `self_entity`.
/// Returns `Some(blocking_unit_id)` when braking/yielding is required.
pub fn check_forward_obstacle(
    self_entity: Entity,
    pos: Vec3,
    move_dir: Vec3,
    phys: &VehiclePhysics,
    cache: &SpatialVehicleCache,
) -> Option<String> {
    let dir = Vec3::new(move_dir.x, 0.0, move_dir.z).normalize_or_zero();
    if dir.length_squared() < 0.01 {
        return None;
    }
    let right = Vec3::new(dir.z, 0.0, -dir.x);
    let braking_dist = (phys.speed * phys.speed) / (2.0 * phys.brake_decel.max(1.0));

    for other in &cache.bodies {
        if other.entity == self_entity {
            continue;
        }
        let rel = Vec3::new(other.pos.x - pos.x, 0.0, other.pos.z - pos.z);
        let forward_dist = rel.dot(dir);
        let lateral_dist = rel.dot(right).abs();

        let min_clear_forward =
            phys.half_length + other.half_length + phys.safety_gap + braking_dist;
        let min_clear_lateral = phys.half_width + other.half_width + 0.55;

        if forward_dist > 0.25 && forward_dist < min_clear_forward && lateral_dist < min_clear_lateral
        {
            // Deadlock prevention: when facing nearly head-on, or when both units are waiting
            // on each other, the lower entity index has right-of-way
            let head_on = dir.dot(other.forward) < -0.55;
            let mutual_wait = other.yielding_to.as_deref() == Some(phys.unit_id.as_str());
            if (head_on || mutual_wait) && self_entity.index() < other.entity.index() {
                continue;
            }
            return Some(other.unit_id.clone());
        }
    }
    None
}

/// Drives a vehicle smoothly toward `target` with kinematic acceleration, braking,
/// steering, and automatic anti-collision yielding. Returns `true` when arrived.
pub fn drive_with_physics(
    entity: Entity,
    transform: &mut Transform,
    phys: &mut VehiclePhysics,
    target: Vec3,
    desired_max: f32,
    dt: f32,
    face_movement: bool,
    cache: &SpatialVehicleCache,
) -> bool {
    let current = Vec3::new(transform.translation.x, 0.0, transform.translation.z);
    let goal = Vec3::new(target.x, 0.0, target.z);
    let delta = goal - current;
    let dist = delta.length();

    if dist < 0.08 {
        transform.translation.x = target.x;
        transform.translation.z = target.z;
        phys.speed = (phys.speed - phys.brake_decel * dt).max(0.0);
        phys.yield_reason = None;
        return true;
    }

    let dir = delta / dist;
    let obstacle = check_forward_obstacle(entity, transform.translation, dir, phys, cache);

    // Smooth deceleration when approaching target or yielding to another vehicle
    let stop_speed = (2.0 * phys.brake_decel * dist).sqrt();
    let target_speed = if obstacle.is_some() {
        0.0
    } else {
        desired_max.min(phys.max_speed).min(stop_speed.max(1.2))
    };

    phys.yield_reason = obstacle;

    if phys.speed < target_speed {
        phys.speed = (phys.speed + phys.accel * dt).min(target_speed);
    } else {
        phys.speed = (phys.speed - phys.brake_decel * dt).max(target_speed);
    }

    let step = (phys.speed * dt).min(dist);
    transform.translation.x += dir.x * step;
    transform.translation.z += dir.z * step;

    if face_movement && dist > 0.12 && phys.speed > 0.05 {
        let target_yaw = dir.x.atan2(dir.z);
        let target_rot = Quat::from_rotation_y(target_yaw);
        transform.rotation = transform.rotation.slerp(target_rot, (dt * 6.5).min(1.0));
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(index: u32, unit: &str, pos: Vec3, yielding_to: Option<&str>) -> VehicleBodySnapshot {
        VehicleBodySnapshot {
            entity: Entity::from_raw_u32(index).unwrap(),
            unit_id: unit.into(),
            pos,
            forward: Vec3::Z,
            half_length: 1.5,
            half_width: 0.75,
            yielding_to: yielding_to.map(Into::into),
        }
    }

    #[test]
    fn mutual_wait_gives_lower_index_right_of_way() {
        let a = body(1, "FL-01", Vec3::ZERO, Some("FL-02"));
        let b = body(2, "FL-02", Vec3::new(0.0, 0.0, 2.0), Some("FL-01"));
        let cache = SpatialVehicleCache { bodies: vec![a.clone(), b.clone()] };
        let pa = VehiclePhysics::forklift("FL-01", 4.8);
        let pb = VehiclePhysics::forklift("FL-02", 4.8);
        // A drives toward B (same heading, so not head-on): blocked unless mutual wait
        assert_eq!(check_forward_obstacle(a.entity, a.pos, Vec3::Z, &pa, &cache), None);
        // B drives toward A: still yields
        assert_eq!(
            check_forward_obstacle(b.entity, b.pos, -Vec3::Z, &pb, &cache),
            Some("FL-01".into())
        );
    }

    #[test]
    fn plain_queue_still_yields() {
        let a = body(1, "FL-01", Vec3::ZERO, None);
        let b = body(2, "FL-02", Vec3::new(0.0, 0.0, 2.0), None);
        let cache = SpatialVehicleCache { bodies: vec![a.clone(), b] };
        let pa = VehiclePhysics::forklift("FL-01", 4.8);
        assert_eq!(
            check_forward_obstacle(a.entity, a.pos, Vec3::Z, &pa, &cache),
            Some("FL-02".into())
        );
    }
}
