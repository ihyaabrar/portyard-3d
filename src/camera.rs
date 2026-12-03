use bevy::input::mouse::{MouseMotion, MouseScrollUnit, MouseWheel};
use std::f32::consts::{PI, TAU};
use bevy::camera::Hdr;
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use crate::simulation::{CameraPreset, SimConfig};
use crate::vehicles::VehicleTag;

pub struct CameraControlPlugin;

impl Plugin for CameraControlPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_orbit_camera).add_systems(
            Update,
            (apply_camera_presets, update_orbit_camera),
        );
    }
}

#[derive(Component)]
pub struct OrbitCamera {
    pub focus: Vec3,
    pub target_focus: Vec3,
    pub yaw: f32,
    pub target_yaw: f32,
    pub pitch: f32,
    pub target_pitch: f32,
    pub radius: f32,
    pub target_radius: f32,
    /// Smoothed offset `keep_eye_outside` adds to the orbit eye, so stepping in or out of a
    /// building glides instead of snapping
    pub eye_fix: Vec3,
}

impl Default for OrbitCamera {
    fn default() -> Self {
        Self {
            focus: Vec3::new(0.0, 3.0, 6.0),
            target_focus: Vec3::new(0.0, 3.0, 6.0),
            yaw: 0.62,
            target_yaw: 0.62,
            pitch: 0.54,
            target_pitch: 0.54,
            radius: 56.0,
            target_radius: 56.0,
            eye_fix: Vec3::ZERO,
        }
    }
}

fn spawn_orbit_camera(mut commands: Commands) {
    let mut cam = OrbitCamera::default();
    let tf = compute_camera_transform(&mut cam, 1.0, None);
    commands.spawn((
        Camera3d::default(),
        // HDR + bloom so beacons, floodlights and lighthouse read as light sources at night;
        // intensity follows the lighting mode (see environment::update_lighting_mode)
        Hdr,
        // Zero intensity skips the bloom passes; Sunset/Night raise it
        // (see environment::update_lighting_mode)
        Bloom {
            intensity: 0.0,
            ..Bloom::NATURAL
        },
        // The default 4x MSAA on an HDR target costs integrated GPUs most of a frame
        Msaa::Off,
        DistanceFog {
            color: Color::srgb(0.82, 0.91, 0.99),
            falloff: FogFalloff::Linear {
                start: 135.0,
                end: 320.0,
            },
            ..default()
        },
        // ANGLE/D3D11 needs ~20 s per PBR shader variant on a cold cache; the single-tap
        // hardware filter drops the unrolled Gaussian kernel from every one of them
        bevy::light::ShadowFilteringMethod::Hardware2x2,
        cam,
        tf,
    ));
}

/// `blend` is how far the building correction moves toward its new value this frame (1 = snap).
/// `hidden` is the cut-away building, which the eye may pass through.
fn compute_camera_transform(cam: &mut OrbitCamera, blend: f32, hidden: Option<&str>) -> Transform {
    let raw = orbit_eye(cam);
    let boxes = crate::picking::solid_building_boxes()
        .filter(|(id, ..)| Some(*id) != hidden)
        .map(|(_, c, h)| (c, h));
    let fixed = keep_eye_outside(cam.focus, raw, boxes);
    cam.eye_fix = cam.eye_fix.lerp(fixed - raw, blend);
    Transform::from_translation(raw + cam.eye_fix).looking_at(cam.focus, Vec3::Y)
}

fn orbit_eye(cam: &OrbitCamera) -> Vec3 {
    cam.focus + Quat::from_euler(EulerRot::YXZ, cam.yaw, -cam.pitch, 0.0) * Vec3::new(0.0, 0.0, cam.radius)
}

/// Keeps the eye out of enclosed buildings by sliding it along the focus->eye ray. A target
/// inside (a vehicle that drove indoors) backs the eye well clear of the wall and above the
/// roof so the whole building frames where it went; a target outside pulls the eye back in
/// front of the building so no wall blocks the view.
fn keep_eye_outside(focus: Vec3, mut eye: Vec3, boxes: impl Iterator<Item = (Vec3, Vec3)>) -> Vec3 {
    const PAD: f32 = 0.6;
    for (center, half) in boxes {
        let (lo, hi) = (center - half - Vec3::splat(PAD), center + half + Vec3::splat(PAD));
        let inside = |p: Vec3| p.cmpge(lo).all() && p.cmple(hi).all();
        if !inside(eye) {
            continue;
        }
        let span = eye - focus;
        let len = span.length();
        if len < 1e-3 {
            continue;
        }
        let dir = span / len;
        // Slab test: entry and exit distances of the focus->eye ray through the box
        let (mut t_in, mut t_out) = (f32::NEG_INFINITY, f32::INFINITY);
        for a in 0..3 {
            if dir[a].abs() < 1e-6 {
                continue;
            }
            let (t1, t2) = ((lo[a] - focus[a]) / dir[a], (hi[a] - focus[a]) / dir[a]);
            t_in = t_in.max(t1.min(t2));
            t_out = t_out.min(t1.max(t2));
        }
        if inside(focus) {
            eye = focus + dir * (t_out + 8.0);
            eye.y = eye.y.max(hi.y + 3.0);
        } else {
            eye = focus + dir * (t_in - 0.5).max(2.0);
        }
    }
    eye
}

fn apply_camera_presets(
    mut config: ResMut<SimConfig>,
    mut cam_q: Query<&mut OrbitCamera>,
    vehicle_q: Query<(&VehicleTag, &GlobalTransform)>,
) {
    let Ok(mut cam) = cam_q.single_mut() else {
        return;
    };

    if let Some(p) = config.focus_request.take() {
        cam.target_focus = Vec3::new(p.x.clamp(-125.0, 125.0), 2.0, p.y.clamp(-65.0, 110.0));
        cam.target_radius = cam.target_radius.min(40.0);
        return;
    }

    // Continuous follow if follow_target is active
    if let Some(ref target_id) = config.follow_target {
        for (tag, gtf) in &vehicle_q {
            if &tag.id == target_id {
                let p = gtf.translation();
                cam.target_focus = Vec3::new(p.x, p.y + 1.8, p.z);
                if config.camera_snap_requested {
                    match target_id.as_str() {
                        "SHIP-01" | "TRAIN-01" => {
                            cam.target_yaw = 0.68;
                            cam.target_pitch = 0.42;
                            cam.target_radius = 32.0;
                        }
                        "STS-01" | "STS-02" | "RMG-01" => {
                            cam.target_yaw = 0.82;
                            cam.target_pitch = 0.36;
                            cam.target_radius = 22.0;
                        }
                        "TRK-ACTIVE" | "REEFER-01" | "TANKER-01" | "RAIL-TRK-01" | "VAN-01" => {
                            cam.target_yaw = 0.52;
                            cam.target_pitch = 0.40;
                            cam.target_radius = 14.5;
                        }
                        _ => {
                            cam.target_yaw = 0.55;
                            cam.target_pitch = 0.48;
                            cam.target_radius = 10.5;
                        }
                    }
                    config.camera_snap_requested = false;
                }
                return;
            }
        }
    }

    if !config.camera_snap_requested {
        return;
    }
    config.camera_snap_requested = false;

    match config.camera_preset {
        CameraPreset::Overview => {
            cam.target_focus = Vec3::new(0.0, 3.0, 6.0);
            cam.target_yaw = 0.62;
            cam.target_pitch = 0.54;
            cam.target_radius = 56.0;
        }
        CameraPreset::PortShip => {
            cam.target_focus = Vec3::new(2.0, 4.0, -14.0);
            cam.target_yaw = 0.72;
            cam.target_pitch = 0.36;
            cam.target_radius = 34.0;
        }
        CameraPreset::LoadingBay => {
            cam.target_focus = Vec3::new(-1.2, 1.5, 4.0);
            cam.target_yaw = 0.48;
            cam.target_pitch = 0.46;
            // Keeps the eye below the warehouse roof purlins (y 7.6) so they don't fill the view
            cam.target_radius = 12.5;
        }
        CameraPreset::WarehouseRacks => {
            cam.target_focus = Vec3::new(0.0, 2.2, 14.5);
            cam.target_yaw = 0.42;
            cam.target_pitch = 0.52;
            cam.target_radius = 18.5;
        }
        CameraPreset::ControlTower => {
            cam.target_focus = Vec3::new(62.0, 10.0, -5.0);
            cam.target_yaw = 0.68;
            cam.target_pitch = 0.34;
            cam.target_radius = 28.0;
        }
        CameraPreset::AssemblyPlant => {
            cam.target_focus = Vec3::new(-46.0, 5.0, 17.5);
            cam.target_yaw = -0.58;
            cam.target_pitch = 0.42;
            cam.target_radius = 34.0;
        }
        CameraPreset::ColdStorage => {
            cam.target_focus = Vec3::new(42.0, 4.0, 17.5);
            cam.target_yaw = 0.52;
            cam.target_pitch = 0.44;
            cam.target_radius = 28.0;
        }
        CameraPreset::HqOffice => {
            cam.target_focus = Vec3::new(42.0, 5.5, 45.0);
            cam.target_yaw = 0.46;
            cam.target_pitch = 0.38;
            cam.target_radius = 30.0;
        }
        CameraPreset::FuelSolar => {
            cam.target_focus = Vec3::new(-42.0, 3.0, 46.0);
            cam.target_yaw = -0.48;
            cam.target_pitch = 0.44;
            cam.target_radius = 28.0;
        }
        CameraPreset::RailStation => {
            cam.target_focus = Vec3::new(0.0, 3.5, 78.0);
            cam.target_yaw = 0.55;
            cam.target_pitch = 0.42;
            cam.target_radius = 38.0;
        }
        CameraPreset::OilTerminal => {
            cam.target_focus = Vec3::new(-36.5, 2.5, 62.0);
            cam.target_yaw = -0.46;
            cam.target_pitch = 0.44;
            cam.target_radius = 26.0;
        }
        CameraPreset::FollowForklift | CameraPreset::FollowTruck | CameraPreset::Free => {}
    }
}

fn update_orbit_camera(
    // Real time: the camera must stay responsive while the simulation is paused
    time: Res<Time<Real>>,
    mut config: ResMut<SimConfig>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    mut motion_reader: MessageReader<MouseMotion>,
    mut wheel_reader: MessageReader<MouseWheel>,
    mut cam_q: Query<(&mut OrbitCamera, &mut Transform)>,
    mut hidden: Option<ResMut<crate::environment::buildings::HiddenBuilding>>,
) {
    let Ok((mut cam, mut tf)) = cam_q.single_mut() else {
        return;
    };

    let mut delta = Vec2::ZERO;
    for ev in motion_reader.read() {
        delta += ev.delta;
    }

    // Normalise to "zoom metres": line wheels send ~1 per notch, trackpads send pixels
    let mut scroll = 0.0_f32;
    for ev in wheel_reader.read() {
        scroll += match ev.unit {
            MouseScrollUnit::Line => ev.y * 2.4,
            MouseScrollUnit::Pixel => ev.y * 0.025,
        };
    }

    // Touch: one finger orbits, two fingers pinch-zoom and pan
    let active: Vec<_> = touches.iter().collect();
    let mut touch_pan = Vec2::ZERO;
    match active.as_slice() {
        [t] => {
            let d = t.delta();
            cam.target_yaw -= d.x * 0.0065;
            cam.target_pitch = (cam.target_pitch + d.y * 0.0055).clamp(0.14, 1.42);
        }
        [a, b, ..] => {
            let now = a.position().distance(b.position());
            let before = (a.position() - a.delta()).distance(b.position() - b.delta());
            scroll += (now - before) * 0.08;
            touch_pan = (a.delta() + b.delta()) * 0.5;
        }
        [] => {}
    }

    if mouse_buttons.pressed(MouseButton::Left) && delta.length_squared() > 0.0 {
        cam.target_yaw -= delta.x * 0.0065;
        cam.target_pitch = (cam.target_pitch + delta.y * 0.0055).clamp(0.14, 1.42);
    }

    let pan_delta = if mouse_buttons.pressed(MouseButton::Right) { delta } else { touch_pan };
    if pan_delta.length_squared() > 0.0 {
        let delta = pan_delta;
        // Detach follow target when user manually pans
        config.follow_target = None;
        config.camera_preset = CameraPreset::Free;
        let yaw_rot = Quat::from_rotation_y(cam.yaw);
        let right = yaw_rot * Vec3::X;
        let forward = yaw_rot * Vec3::Z;
        let pan_scale = cam.radius * 0.0018;
        cam.target_focus += (-right * delta.x - forward * delta.y) * pan_scale;
        cam.target_focus.x = cam.target_focus.x.clamp(-125.0, 125.0);
        cam.target_focus.z = cam.target_focus.z.clamp(-65.0, 110.0);
    }

    if scroll.abs() > 0.001 {
        cam.target_radius = (cam.target_radius - scroll).clamp(7.0, 175.0);
    }

    let lerp_t = (time.delta_secs() * 8.0).min(1.0);
    cam.focus = cam.focus.lerp(cam.target_focus, lerp_t);
    // Take the short way round so presets don't unwind every orbit the user made
    let yaw_delta = (cam.target_yaw - cam.yaw + PI).rem_euclid(TAU) - PI;
    cam.yaw += yaw_delta * lerp_t;
    cam.pitch += (cam.target_pitch - cam.pitch) * lerp_t;
    cam.radius += (cam.target_radius - cam.radius) * lerp_t;

    // ~0.4 s glide when the eye has to clear a building
    let blend = (time.delta_secs() * 6.0).min(1.0);
    // While following, cut away the building the vehicle is in, or else the one the eye
    // would sit in, instead of pulling the eye up against the vehicle
    let cut = config.follow_target.as_ref().and_then(|_| {
        crate::picking::solid_building_at(cam.focus).or_else(|| crate::picking::solid_building_at(orbit_eye(&cam)))
    });
    if let Some(h) = hidden.as_mut() {
        if h.0 != cut {
            h.0 = cut;
        }
    }
    *tf = compute_camera_transform(&mut cam, blend, cut);
}

#[cfg(test)]
mod tests {
    use super::*;

    const COLD: (Vec3, Vec3) = (Vec3::new(42.0, 3.8, 17.5), Vec3::new(13.0, 4.2, 8.2));

    fn inside(p: Vec3) -> bool {
        let (c, h) = COLD;
        (p - c).abs().cmple(h + Vec3::splat(0.6)).all()
    }

    #[test]
    fn eye_inside_building_moves_out() {
        // Target indoors: eye ends up past the wall on the same side
        let eye = keep_eye_outside(Vec3::new(42.0, 1.0, 14.0), Vec3::new(42.0, 3.0, 11.0), [COLD].into_iter());
        assert!(!inside(eye), "{eye:?}");
        assert!(eye.z < 11.0);
        // Target outdoors: eye pulled back in front of the building, toward the target
        let focus = Vec3::new(42.0, 1.0, 3.0);
        let eye = keep_eye_outside(focus, Vec3::new(42.0, 3.0, 12.0), [COLD].into_iter());
        assert!(!inside(eye) && eye.z < 9.0, "{eye:?}");
        // Clear eye is untouched
        let clear = Vec3::new(10.0, 5.0, 0.0);
        assert_eq!(keep_eye_outside(focus, clear, [COLD].into_iter()), clear);
    }

    #[test]
    fn vehicles_at_dock_doors_are_inside_their_building() {
        use crate::picking::solid_building_at;
        // Interior stops of REEFER-01 and VAN-01 (y +1 as in update_cutaway)
        assert_eq!(solid_building_at(Vec3::new(42.0, 1.0, 13.5)), Some("BLDG-COLD"));
        assert_eq!(solid_building_at(Vec3::new(-3.5, 1.0, 43.0)), Some("BLDG-SOUTH"));
        assert_eq!(solid_building_at(Vec3::new(-50.0, 1.0, 13.0)), Some("BLDG-FACTORY"));
        // On the road outside
        assert_eq!(solid_building_at(Vec3::new(-50.0, 1.0, 4.4)), None);
    }
}
