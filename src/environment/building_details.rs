//! Facade and site detail layered onto the industrial buildings: window grids, mullions,
//! doors with dock seals, panel seams, rooftop plant, fire escape, tank bund and catwalk,
//! fuel pumps, tower balcony, lighthouse gallery and parked cars. Everything here is
//! static, so it merges into one painted mesh plus one glass mesh.

use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};
use crate::environment::buildings::Cutaway;
use crate::meshkit::{darker, Kit};

const WHITE: Color = Color::srgb(0.97, 0.98, 1.0);
const SEAM: Color = Color::srgb(0.84, 0.87, 0.91);
const BLUE: Color = Color::srgb(0.02, 0.41, 0.66);
const SKY: Color = Color::srgb(0.16, 0.64, 0.89);
const DARK: Color = Color::srgb(0.18, 0.22, 0.28);
const RUBBER: Color = Color::srgb(0.07, 0.08, 0.09);
const STEEL: Color = Color::srgb(0.70, 0.75, 0.80);
const YELLOW: Color = Color::srgb(0.96, 0.78, 0.10);
const CONCRETE: Color = Color::srgb(0.78, 0.80, 0.82);
const GLASS: Color = Color::WHITE;

pub fn spawn_building_details(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let mut k = Kit::new();
    let mut g = Kit::new();
    hq(&mut k, &mut g);
    tower(&mut k, &mut g);
    fuel_depot(&mut k);
    lighthouse(&mut k, &mut g);

    // Factory shutter curtains coil up when a yard vehicle comes to the door
    let curtain = meshes.add(shutter_curtain(4.0, 4.4));
    let opening = meshes.add(Cuboid::new(3.9, 4.3, 0.02));
    let curtain_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.5,
        metallic: 0.3,
        ..default()
    });
    let opening_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.10, 0.12, 0.15),
        perceptual_roughness: 0.9,
        ..default()
    });
    for x in FACTORY_SHUTTERS {
        commands.spawn((
            Cutaway("BLDG-FACTORY"),
            Visibility::default(),
            crate::environment::buildings::GarageDoor::new(2.2, 4.4),
            Mesh3d(curtain.clone()),
            MeshMaterial3d(curtain_mat.clone()),
            Transform::from_xyz(x, 2.2, 8.96),
        ));
        commands.spawn((
            Cutaway("BLDG-FACTORY"),
            Visibility::default(),
            Mesh3d(opening.clone()),
            MeshMaterial3d(opening_mat.clone()),
            Transform::from_xyz(x, 2.2, 8.99),
        ));
    }

    let paint = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.5,
        metallic: 0.2,
        ..default()
    });
    let glass = materials.add(StandardMaterial {
        base_color: Color::srgb(0.12, 0.34, 0.54),
        perceptual_roughness: 0.08,
        metallic: 0.65,
        ..default()
    });
    let mut put = |kit: Kit, mat: &Handle<StandardMaterial>, cut: Option<&'static str>| {
        let mut e = commands.spawn((bevy::light::NotShadowCaster, Mesh3d(meshes.add(kit.build())), MeshMaterial3d(mat.clone())));
        if let Some(id) = cut {
            e.insert((Cutaway(id), Visibility::default()));
        }
    };
    put(k, &paint, None);
    put(g, &glass, None);
    // Buildings vehicles drive into get their own meshes so the cutaway can hide them
    let (mut fk, mut fg, mut ck, mut cg, mut ok) = (Kit::new(), Kit::new(), Kit::new(), Kit::new(), Kit::new());
    factory(&mut fk, &mut fg);
    cold_storage(&mut ck, &mut cg);
    outbound(&mut ok);
    put(fk, &paint, Some("BLDG-FACTORY"));
    put(fg, &glass, Some("BLDG-FACTORY"));
    put(ck, &paint, Some("BLDG-COLD"));
    put(cg, &glass, Some("BLDG-COLD"));
    put(ok, &paint, Some("BLDG-SOUTH"));
}

/// Vertical panel joints on a wall facing -Z (or +Z) between x0..x1.
fn seams_z(k: &mut Kit, z: f32, x0: f32, x1: f32, h: f32, pitch: f32) {
    let mut x = x0 + pitch;
    while x < x1 - 0.2 {
        k.cube(Vec3::new(0.05, h, 0.03), Vec3::new(x, h * 0.5, z), SEAM);
        x += pitch;
    }
}

/// Vertical panel joints on a wall facing +-X between z0..z1.
fn seams_x(k: &mut Kit, x: f32, z0: f32, z1: f32, h: f32, pitch: f32) {
    let mut z = z0 + pitch;
    while z < z1 - 0.2 {
        k.cube(Vec3::new(0.03, h, 0.05), Vec3::new(x, h * 0.5, z), SEAM);
        z += pitch;
    }
}

/// Roller shutter on a wall facing -Z: frame, slat lines, bottom rail and coil box.
/// Roller shutter frame on a wall facing -Z: guide posts and coil box. The curtain itself
/// is a separate animated entity (see `shutter_curtain`).
fn shutter(k: &mut Kit, cx: f32, z: f32, w: f32, h: f32) {
    for s in [-1.0_f32, 1.0] {
        k.cube(Vec3::new(0.12, h + 0.3, 0.12), Vec3::new(cx + s * (w * 0.5 + 0.06), (h + 0.3) * 0.5, z), DARK);
    }
    k.bevel(Vec3::new(w + 0.3, 0.5, 0.45), 0.06, Transform::from_xyz(cx, h + 0.25, z - 0.2), BLUE);
}

/// Shutter curtain centred on its own origin: slatted panel with a dark bottom rail.
fn shutter_curtain(w: f32, h: f32) -> Mesh {
    let mut k = Kit::new();
    k.cube(Vec3::new(w, h, 0.05), Vec3::ZERO, Color::srgb(0.80, 0.84, 0.88));
    let mut y = 0.25;
    while y < h - 0.1 {
        k.cube(Vec3::new(w, 0.025, 0.06), Vec3::new(0.0, y - h * 0.5, 0.0), Color::srgb(0.62, 0.67, 0.72));
        y += 0.22;
    }
    k.cube(Vec3::new(w, 0.1, 0.08), Vec3::new(0.0, 0.05 - h * 0.5, 0.0), DARK);
    k.build()
}

/// Factory shutter positions (x) on the north wall at z 8.98; 4 m wide, 4.4 m tall.
const FACTORY_SHUTTERS: [f32; 2] = [-50.0, -38.0];

/// Dock seal, bumpers and wheel guides in front of a dock door facing -Z.
fn dock_seal(k: &mut Kit, cx: f32, z: f32, w: f32, h: f32) {
    k.cube(Vec3::new(w + 0.7, 0.45, 0.3), Vec3::new(cx, h + 0.1, z - 0.15), RUBBER);
    for s in [-1.0_f32, 1.0] {
        k.cube(Vec3::new(0.35, h + 0.2, 0.3), Vec3::new(cx + s * (w * 0.5 + 0.17), (h + 0.2) * 0.5, z - 0.15), RUBBER);
        k.bevel(Vec3::new(0.25, 0.45, 0.2), 0.04, Transform::from_xyz(cx + s * (w * 0.5 - 0.3), 0.9, z - 0.4), RUBBER);
        k.bevel(Vec3::new(0.18, 0.2, 3.0), 0.04, Transform::from_xyz(cx + s * 1.4, 0.1, z - 1.9), YELLOW);
    }
    // Dock light on a swing arm
    k.rod_y(0.04, 0.6, Vec3::new(cx + w * 0.5 + 0.7, h * 0.7, z - 0.1), DARK);
    k.bevel(Vec3::new(0.2, 0.2, 0.3), 0.03, Transform::from_xyz(cx + w * 0.5 + 0.7, h * 0.7 + 0.3, z - 0.3), DARK);
}

/// Rooftop condenser or AC unit with fan grilles.
fn roof_unit(k: &mut Kit, at: Vec3, w: f32, d: f32, fans: usize) {
    k.bevel(Vec3::new(w, 1.0, d), 0.06, Transform::from_translation(at + Vec3::Y * 0.5), Color::srgb(0.86, 0.89, 0.92));
    for f in 0..fans {
        let x = at.x - w * 0.5 + w * (f as f32 + 0.5) / fans as f32;
        k.rod_y(d * 0.32, 0.06, Vec3::new(x, at.y + 1.02, at.z), DARK);
        k.rod_y(d * 0.08, 0.08, Vec3::new(x, at.y + 1.04, at.z), STEEL);
    }
}

/// Grid of window panes on a wall facing -Z (sign -1) or +Z (sign +1).
fn panes_z(g: &mut Kit, z: f32, xs: impl Iterator<Item = f32>, ys: &[f32], size: Vec2) {
    for x in xs {
        for &y in ys {
            g.cube(Vec3::new(size.x, size.y, 0.04), Vec3::new(x, y, z), GLASS);
        }
    }
}

fn panes_x(g: &mut Kit, x: f32, zs: impl Iterator<Item = f32>, ys: &[f32], size: Vec2) {
    for z in zs {
        for &y in ys {
            g.cube(Vec3::new(0.04, size.y, size.x), Vec3::new(x, y, z), GLASS);
        }
    }
}

fn step_range(from: f32, to: f32, step: f32) -> impl Iterator<Item = f32> {
    let n = ((to - from) / step).floor() as usize;
    (0..=n).map(move |i| from + i as f32 * step)
}

/// Assembly plant: hall spans x -56..-32, z 9..26.
fn factory(k: &mut Kit, g: &mut Kit) {
    let (z_n, x_e) = (8.98_f32, -31.98_f32);
    seams_z(k, z_n, -56.0, -32.0, 7.7, 2.0);
    seams_x(k, x_e, 9.0, 26.0, 7.7, 2.0);
    for x in FACTORY_SHUTTERS {
        shutter(k, x, z_n - 0.02, 4.0, 4.4);
    }
    // Personnel door with canopy
    k.cube(Vec3::new(1.1, 2.3, 0.06), Vec3::new(-44.0, 1.15, z_n - 0.02), DARK);
    k.cube(Vec3::new(2.0, 0.12, 1.1), Vec3::new(-44.0, 2.7, z_n - 0.55), BLUE);
    let lower = step_range(-54.4, -33.5, 2.4).filter(|x| (x + 50.0).abs() > 2.6 && (x + 38.0).abs() > 2.6 && (x + 44.0).abs() > 1.2);
    panes_z(g, z_n - 0.03, lower, &[3.4], Vec2::new(1.5, 1.1));
    panes_x(g, x_e + 0.03, step_range(10.5, 24.5, 2.4), &[3.4], Vec2::new(1.5, 1.1));
    // Fire escape on the east wall: two landings, zig-zag flights, railings
    let fx = -31.2_f32;
    for (y, z) in [(3.0_f32, 15.0_f32), (6.0, 19.0)] {
        k.cube(Vec3::new(1.4, 0.08, 1.6), Vec3::new(fx, y, z), DARK);
        k.cube(Vec3::new(0.04, 1.0, 1.6), Vec3::new(fx + 0.7, y + 0.5, z), YELLOW);
        for dz in [-0.8_f32, 0.8] {
            k.rod_y(0.03, y, Vec3::new(fx + 0.68, y * 0.5, z + dz), DARK);
        }
    }
    for (y0, y1, z0, z1) in [(0.0_f32, 3.0_f32, 10.8_f32, 14.2_f32), (3.0, 6.0, 15.8, 18.2)] {
        let len = ((y1 - y0).powi(2) + (z1 - z0).powi(2)).sqrt();
        let ang = ((y1 - y0) / (z1 - z0)).atan();
        k.part(
            Cuboid::new(1.0, 0.08, len),
            Transform::from_xyz(fx, (y0 + y1) * 0.5, (z0 + z1) * 0.5).with_rotation(Quat::from_rotation_x(-ang)),
            DARK,
        );
        k.part(
            Cuboid::new(0.04, 0.04, len),
            Transform::from_xyz(fx + 0.5, (y0 + y1) * 0.5 + 0.9, (z0 + z1) * 0.5).with_rotation(Quat::from_rotation_x(-ang)),
            YELLOW,
        );
    }
    // Downpipes at the front corners
    for x in [-55.8_f32, -32.2] {
        k.rod_y(0.09, 8.6, Vec3::new(x, 4.3, z_n - 0.12), SEAM);
    }
}

/// Cold store: spans x 31..53, z 10..25, dock doors at x 36/42/48 on the north face.
fn cold_storage(k: &mut Kit, g: &mut Kit) {
    let z_n = 9.98_f32;
    seams_z(k, z_n, 31.0, 53.0, 6.2, 1.2);
    seams_x(k, 30.98, 10.0, 25.0, 6.2, 1.2);
    for x in [36.0_f32, 42.0, 48.0] {
        dock_seal(k, x, z_n - 0.2, 3.2, 3.8);
    }
    panes_z(g, z_n - 0.03, [32.2_f32, 33.4].into_iter(), &[3.1], Vec2::new(0.9, 0.9));
    k.cube(Vec3::new(1.0, 2.2, 0.06), Vec3::new(33.0, 1.1, z_n - 0.03), DARK);
    for x in [35.0_f32, 41.0, 47.0] {
        roof_unit(k, Vec3::new(x, 7.4, 18.0), 3.0, 1.6, 2);
    }
    k.cube(Vec3::new(22.3, 0.2, 0.25), Vec3::new(42.0, 7.5, z_n), WHITE);
}

/// HQ: spans x 30..54, z 39.5..52.5; glass bands at y 2.1/5.6/9.1.
fn hq(k: &mut Kit, g: &mut Kit) {
    let (x0, x1, z0, z1) = (29.88_f32, 54.12_f32, 39.38_f32, 52.62_f32);
    for y in [2.1_f32, 5.6, 9.1] {
        for x in step_range(30.6, 53.4, 1.5) {
            for z in [z0, z1] {
                k.cube(Vec3::new(0.07, 2.2, 0.06), Vec3::new(x, y, z), DARK);
            }
        }
        for z in step_range(40.2, 51.8, 1.5) {
            for x in [x0, x1] {
                k.cube(Vec3::new(0.06, 2.2, 0.07), Vec3::new(x, y, z), DARK);
            }
        }
        // Floor slab edge line
        k.cube(Vec3::new(24.26, 0.08, 13.26), Vec3::new(42.0, y + 1.12, 46.0), SEAM);
    }
    // Entrance under the canopy: glass double doors in a dark frame
    k.cube(Vec3::new(3.0, 2.6, 0.08), Vec3::new(42.0, 1.3, z0 - 0.05), DARK);
    g.cube(Vec3::new(1.3, 2.3, 0.04), Vec3::new(41.32, 1.2, z0 - 0.1), GLASS);
    g.cube(Vec3::new(1.3, 2.3, 0.04), Vec3::new(42.68, 1.2, z0 - 0.1), GLASS);
    for x in [39.0_f32, 45.0] {
        k.rod_y(0.12, 3.4, Vec3::new(x, 1.7, 36.2), WHITE);
    }
    for x in [47.0_f32, 50.5] {
        roof_unit(k, Vec3::new(x, 11.9, 46.0), 2.4, 1.8, 2);
    }
    // Flagpoles and parking bay lines in the plaza
    for (i, x) in [27.9_f32, 29.1, 30.3].into_iter().enumerate() {
        k.rod_y(0.05, 8.0, Vec3::new(x, 4.0, 38.6), STEEL);
        let flag = [BLUE, WHITE, SKY][i];
        k.cube(Vec3::new(1.2, 0.75, 0.02), Vec3::new(x + 0.62, 7.5, 38.6), flag);
    }
    for x in [31.8_f32, 35.1, 38.4, 45.6, 48.9, 52.2] {
        k.cube(Vec3::new(0.1, 0.016, 4.6), Vec3::new(x, 0.035, 36.6), WHITE);
    }
    for (i, x) in [33.5_f32, 36.8, 47.2, 50.5].into_iter().enumerate() {
        // Parked clear of the ring road kerb (z 34.1)
        car(k, g, Vec3::new(x, 0.0, 36.6), if i % 2 == 0 { WHITE } else { SKY });
    }
}

/// Sedan facing -Z: bevelled body, glasshouse, wheels, lamps.
fn car(k: &mut Kit, g: &mut Kit, at: Vec3, paint: Color) {
    let t = |x: f32, y: f32, z: f32| Transform::from_translation(at + Vec3::new(x, y, z));
    k.bevel(Vec3::new(1.8, 0.62, 4.2), 0.14, t(0.0, 0.62, 0.0), paint);
    k.bevel(Vec3::new(1.6, 0.52, 2.2), 0.16, t(0.0, 1.16, 0.25), paint);
    g.cube(Vec3::new(1.64, 0.4, 2.0), at + Vec3::new(0.0, 1.16, 0.25), GLASS);
    for (x, z) in [(-0.82_f32, -1.3_f32), (0.82, -1.3), (-0.82, 1.35), (0.82, 1.35)] {
        k.rod_x(0.33, 0.24, at + Vec3::new(x, 0.33, z), RUBBER);
        k.rod_x(0.18, 0.26, at + Vec3::new(x, 0.33, z), STEEL);
    }
    for x in [-0.6_f32, 0.6] {
        k.cube(Vec3::new(0.38, 0.12, 0.04), at + Vec3::new(x, 0.75, -2.1), Color::srgb(1.0, 0.97, 0.85));
        k.cube(Vec3::new(0.38, 0.12, 0.04), at + Vec3::new(x, 0.75, 2.1), Color::srgb(0.85, 0.12, 0.12));
    }
    k.cube(Vec3::new(1.82, 0.08, 4.22), at + Vec3::new(0.0, 0.42, 0.0), darker(paint, 0.6));
}

/// Outbound warehouse: spans x -15..15, z 39.5..54.5, doors at x -10.5/-3.5/3.5/10.5.
fn outbound(k: &mut Kit) {
    let z_n = 39.48_f32;
    seams_z(k, z_n - 0.01, -15.0, 15.0, 6.4, 1.5);
    for x in [-10.5_f32, -3.5, 3.5, 10.5] {
        let mut y = 0.3;
        while y < 4.1 {
            k.cube(Vec3::new(3.8, 0.03, 0.04), Vec3::new(x, y, z_n - 0.18), Color::srgb(0.70, 0.74, 0.78));
            y += 0.25;
        }
        for s in [-1.0_f32, 1.0] {
            k.bevel(Vec3::new(0.25, 0.4, 0.22), 0.04, Transform::from_xyz(x + s * 1.6, 0.8, z_n - 0.3), RUBBER);
            k.bevel(Vec3::new(0.18, 0.2, 2.6), 0.04, Transform::from_xyz(x + s * 1.5, 0.1, z_n - 1.8), YELLOW);
        }
    }
    for x in [-14.8_f32, 14.8] {
        k.rod_y(0.09, 7.0, Vec3::new(x, 3.5, z_n - 0.12), SEAM);
    }
    for x in [-12.0_f32, 0.0, 12.0] {
        k.rod_y(0.35, 0.9, Vec3::new(x, 7.8, 47.0), STEEL);
        k.rod_y(0.45, 0.12, Vec3::new(x, 8.3, 47.0), DARK);
    }
}

/// Control tower at (62, -5): balcony rail and mullions on the observation deck.
fn tower(k: &mut Kit, g: &mut Kit) {
    let c = Vec3::new(62.0, 0.0, -5.0);
    k.part(
        Torus::new(4.06, 4.14).mesh().minor_resolution(6).major_resolution(40),
        Transform::from_translation(c + Vec3::Y * 19.0),
        STEEL,
    );
    for i in 0..24 {
        let a = i as f32 / 24.0 * TAU;
        k.rod_y(0.03, 0.9, c + Vec3::new(a.cos() * 4.1, 18.55, a.sin() * 4.1), STEEL);
    }
    for i in 0..16 {
        let a = i as f32 / 16.0 * TAU;
        k.part(
            Cuboid::new(0.1, 2.5, 0.1),
            Transform::from_translation(c + Vec3::new(a.cos() * 3.88, 19.35, a.sin() * 3.88)),
            DARK,
        );
    }
    // Podium window bands and entrance
    panes_z(g, c.z - 4.03, step_range(c.x - 3.5, c.x + 3.5, 1.4), &[2.2], Vec2::new(1.0, 1.0));
    k.cube(Vec3::new(1.6, 2.4, 0.08), c + Vec3::new(0.0, 1.2, -4.03), DARK);
    k.rod_y(0.06, 3.0, c + Vec3::new(-2.0, 22.5, 1.5), STEEL);
}

/// Fuel depot at (-42, 46): tank saddles, bund wall, catwalk, pipework and pump islands.
fn fuel_depot(k: &mut Kit) {
    let tx = -48.5_f32;
    for tz in [41.5_f32, 46.0, 50.5] {
        for dx in [-3.0_f32, 3.0] {
            k.bevel(Vec3::new(0.7, 0.9, 3.0), 0.05, Transform::from_xyz(tx + dx, 0.45, tz), CONCRETE);
        }
        k.rod_y(0.12, 1.2, Vec3::new(tx, 4.4, tz), STEEL);
    }
    // Bund wall around the tank farm
    for (size, at) in [
        (Vec3::new(12.0, 0.8, 0.25), Vec3::new(tx, 0.4, 38.2)),
        (Vec3::new(12.0, 0.8, 0.25), Vec3::new(tx, 0.4, 53.8)),
        (Vec3::new(0.25, 0.8, 15.6), Vec3::new(tx - 6.0, 0.4, 46.0)),
        (Vec3::new(0.25, 0.8, 15.6), Vec3::new(tx + 6.0, 0.4, 46.0)),
    ] {
        k.cube(size, at, CONCRETE);
    }
    // Catwalk across the tank tops with railings, stair at the south end
    k.cube(Vec3::new(1.0, 0.08, 11.0), Vec3::new(tx, 4.1, 46.0), DARK);
    for s in [-0.5_f32, 0.5] {
        k.cube(Vec3::new(0.04, 0.04, 11.0), Vec3::new(tx + s, 5.0, 46.0), YELLOW);
        for z in step_range(40.5, 51.5, 1.5) {
            k.cube(Vec3::new(0.04, 0.9, 0.04), Vec3::new(tx + s, 4.55, z), YELLOW);
        }
    }
    k.part(
        Cuboid::new(1.0, 0.08, 5.6),
        Transform::from_xyz(tx, 2.05, 54.0).with_rotation(Quat::from_rotation_x(0.82)),
        DARK,
    );
    // Product line to the canopy
    for dz in [-0.3_f32, 0.3] {
        k.rod_x(0.12, 9.0, Vec3::new(-38.0, 0.5, 46.0 + dz), Color::srgb(0.90, 0.72, 0.15));
    }
    // Pump islands beside the canopy pillars, clear of the tanker lane
    for (x, z) in [(-38.0_f32, 39.9_f32), (-33.0, 39.9), (-38.0, 45.1), (-33.0, 45.1)] {
        k.bevel(Vec3::new(2.4, 0.2, 0.9), 0.04, Transform::from_xyz(x, 0.1, z), YELLOW);
        k.bevel(Vec3::new(0.8, 1.7, 0.5), 0.06, Transform::from_xyz(x, 1.05, z), WHITE);
        k.cube(Vec3::new(0.82, 0.35, 0.52), Vec3::new(x, 1.75, z), BLUE);
        k.cube(Vec3::new(0.4, 0.25, 0.53), Vec3::new(x, 1.3, z), DARK);
        k.rod_y(0.03, 0.9, Vec3::new(x + 0.45, 0.9, z), RUBBER);
    }
}

/// Lighthouse at (-59, -1.3, -46): gallery railing, door and stair windows.
fn lighthouse(k: &mut Kit, g: &mut Kit) {
    let c = Vec3::new(-59.0, -1.3, -46.0);
    k.part(
        Torus::new(2.32, 2.4).mesh().minor_resolution(6).major_resolution(32),
        Transform::from_translation(c + Vec3::Y * 14.85),
        STEEL,
    );
    for i in 0..16 {
        let a = i as f32 / 16.0 * TAU;
        k.rod_y(0.03, 0.8, c + Vec3::new(a.cos() * 2.36, 14.5, a.sin() * 2.36), STEEL);
    }
    k.cube(Vec3::new(0.08, 2.2, 1.0), c + Vec3::new(-2.02, 2.9, 0.0), BLUE);
    for (i, y) in [4.5_f32, 7.0, 9.5, 12.0].into_iter().enumerate() {
        let a = FRAC_PI_2 + i as f32 * 1.3;
        g.part(
            Cuboid::new(0.06, 0.6, 0.4),
            Transform::from_translation(c + Vec3::new(a.cos() * 2.02, y, a.sin() * 2.02))
                .with_rotation(Quat::from_rotation_y(-a)),
            GLASS,
        );
    }
}
