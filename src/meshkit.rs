//! Procedural mesh kit: builds detailed props by merging many small primitives into one
//! vertex-coloured mesh, so a vehicle costs a handful of draw calls instead of dozens.
//!
//! Vertex colours multiply the material's `base_color`, so a kit painted in real colours
//! goes on a white material, and a kit painted in greys can be tinted per instance.

use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

/// Merges primitives into a single mesh, each part carrying its own vertex colour.
#[derive(Default)]
pub struct Kit {
    mesh: Option<Mesh>,
}

impl Kit {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn part(&mut self, shape: impl Into<Mesh>, tf: Transform, color: Color) -> &mut Self {
        let mut m: Mesh = shape.into();
        // Only position/normal/uv/colour are merged; extra attributes would desync vertex counts
        m.remove_attribute(Mesh::ATTRIBUTE_TANGENT);
        let n = m.count_vertices();
        m.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![color.to_linear().to_f32_array(); n]);
        m.transform_by(tf);
        match &mut self.mesh {
            None => self.mesh = Some(m),
            Some(base) => base.merge(&m).expect("kit parts share the same vertex layout"),
        }
        self
    }

    /// Axis-aligned box with chamfered edges, the cheapest way to make a block catch light.
    pub fn bevel(&mut self, size: Vec3, bevel: f32, tf: Transform, color: Color) -> &mut Self {
        self.part(chamfer_box(size, bevel), tf, color)
    }

    pub fn cube(&mut self, size: Vec3, at: Vec3, color: Color) -> &mut Self {
        self.part(Cuboid::from_size(size), Transform::from_translation(at), color)
    }

    /// Cylinder lying along local X.
    pub fn rod_x(&mut self, radius: f32, len: f32, at: Vec3, color: Color) -> &mut Self {
        let tf = Transform::from_translation(at).with_rotation(Quat::from_rotation_z(FRAC_PI_2));
        self.part(Cylinder::new(radius, len).mesh().resolution(14), tf, color)
    }

    /// Cylinder lying along local Z.
    pub fn rod_z(&mut self, radius: f32, len: f32, at: Vec3, color: Color) -> &mut Self {
        let tf = Transform::from_translation(at).with_rotation(Quat::from_rotation_x(FRAC_PI_2));
        self.part(Cylinder::new(radius, len).mesh().resolution(14), tf, color)
    }

    /// Upright cylinder.
    pub fn rod_y(&mut self, radius: f32, len: f32, at: Vec3, color: Color) -> &mut Self {
        self.part(
            Cylinder::new(radius, len).mesh().resolution(14),
            Transform::from_translation(at),
            color,
        )
    }

    pub fn build(self) -> Mesh {
        self.mesh.expect("kit has at least one part")
    }
}

/// Box with every edge cut at 45 degrees (6 faces, 12 bevel strips, 8 corner triangles).
pub fn chamfer_box(size: Vec3, bevel: f32) -> Mesh {
    let h = size * 0.5;
    let b = bevel.min(h.min_element() * 0.9);
    let i = h - Vec3::splat(b);
    let mut f = FaceMesh::default();
    // Main faces: axis `a` pinned at the full extent, the other two inset
    for a in 0..3 {
        for s in [-1.0_f32, 1.0] {
            let (u, v) = ((a + 1) % 3, (a + 2) % 3);
            let quad = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(su, sv)| {
                let mut p = Vec3::ZERO;
                p[a] = s * h[a];
                p[u] = su * i[u];
                p[v] = sv * i[v];
                p
            });
            f.face(&quad);
        }
    }
    // Edge strips: run along axis `a`, sit at the (u, v) corner of the cross-section
    for a in 0..3 {
        let (u, v) = ((a + 1) % 3, (a + 2) % 3);
        for su in [-1.0_f32, 1.0] {
            for sv in [-1.0_f32, 1.0] {
                let pt = |sa: f32, on_u: bool| {
                    let mut p = Vec3::ZERO;
                    p[a] = sa * i[a];
                    p[u] = su * if on_u { h[u] } else { i[u] };
                    p[v] = sv * if on_u { i[v] } else { h[v] };
                    p
                };
                f.face(&[pt(-1.0, true), pt(1.0, true), pt(1.0, false), pt(-1.0, false)]);
            }
        }
    }
    // Corner triangles
    for sx in [-1.0_f32, 1.0] {
        for sy in [-1.0_f32, 1.0] {
            for sz in [-1.0_f32, 1.0] {
                let s = Vec3::new(sx, sy, sz);
                f.face(&[
                    s * Vec3::new(h.x, i.y, i.z),
                    s * Vec3::new(i.x, h.y, i.z),
                    s * Vec3::new(i.x, i.y, h.z),
                ]);
            }
        }
    }
    f.build()
}

/// Flat-shaded convex faces; each face is wound outward from the origin.
#[derive(Default)]
struct FaceMesh {
    pos: Vec<[f32; 3]>,
    nrm: Vec<[f32; 3]>,
    idx: Vec<u32>,
}

impl FaceMesh {
    fn face(&mut self, pts: &[Vec3]) {
        let centroid = pts.iter().copied().sum::<Vec3>() / pts.len() as f32;
        let mut n = (pts[1] - pts[0]).cross(pts[2] - pts[0]).normalize_or_zero();
        let flip = n.dot(centroid) < 0.0;
        if flip {
            n = -n;
        }
        let base = self.pos.len() as u32;
        for p in pts {
            self.pos.push(p.to_array());
            self.nrm.push(n.to_array());
        }
        for k in 1..pts.len() as u32 - 1 {
            if flip {
                self.idx.extend([base, base + k + 1, base + k]);
            } else {
                self.idx.extend([base, base + k, base + k + 1]);
            }
        }
    }

    fn build(self) -> Mesh {
        let n = self.pos.len();
        Mesh::new(
            bevy::mesh::PrimitiveTopology::TriangleList,
            bevy::asset::RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.nrm)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0_f32, 0.0]; n])
        .with_inserted_indices(bevy::mesh::Indices::U32(self.idx))
    }
}

/// Ship hull lines: a pointed raked stem, full midbody and a rounded transom stern.
#[derive(Clone, Copy)]
pub struct HullSpec {
    pub stern_x: f32,
    pub bow_x: f32,
    pub half_beam: f32,
    pub keel_y: f32,
    pub deck_y: f32,
    /// How far the stem leans forward between keel and deck.
    pub bow_rake: f32,
}

impl HullSpec {
    fn height_frac(&self, y: f32) -> f32 {
        ((y - self.keel_y) / (self.deck_y - self.keel_y)).clamp(0.0, 1.0)
    }

    /// Half-width of the hull at station `t` (0 stern, 1 stem) and height `y`.
    pub fn half_width(&self, t: f32, y: f32) -> f32 {
        let h = self.height_frac(y);
        let plan = if t < 0.1 {
            0.80 + 0.20 * (t / 0.1 * FRAC_PI_2).sin()
        } else if t > 0.62 {
            let u = (t - 0.62) / 0.38;
            // Finer entry low down, fuller flare toward the deck
            1.0 - u.powf(1.3 + 1.2 * h)
        } else {
            1.0
        };
        let bilge = 1.0 - 0.22 * (1.0 - (h / 0.35).min(1.0)).powi(2);
        self.half_beam * plan * bilge
    }

    /// Half-width of the hull at a given length position, for placing fittings on the shell.
    pub fn half_width_at_x(&self, x: f32, y: f32) -> f32 {
        let (s, b) = (self.x_at(0.0, y), self.x_at(1.0, y));
        self.half_width(((x - s) / (b - s)).clamp(0.0, 1.0), y)
    }

    pub fn x_at(&self, t: f32, y: f32) -> f32 {
        let h = self.height_frac(y);
        let stern = self.stern_x - 0.6 * h;
        let bow = self.bow_x + self.bow_rake * h;
        stern + (bow - stern) * t
    }
}

/// One horizontal band of the hull between `y0` and `y1`, optionally closed below/above.
pub fn hull_band(spec: &HullSpec, y0: f32, y1: f32, cap_bottom: bool, cap_top: bool) -> Mesh {
    const STATIONS: usize = 36;
    const LEVELS: usize = 5;
    let mut pos: Vec<[f32; 3]> = Vec::new();
    let mut idx: Vec<u32> = Vec::new();
    let point = |t: f32, y: f32, side: f32| {
        Vec3::new(spec.x_at(t, y), y, side * spec.half_width(t, y))
    };
    // Wind each triangle so its face normal points toward `out`
    let tri = |pos: &mut Vec<[f32; 3]>, idx: &mut Vec<u32>, a: u32, b: u32, c: u32, out: Vec3| {
        let pa = Vec3::from(pos[a as usize]);
        let n = (Vec3::from(pos[b as usize]) - pa).cross(Vec3::from(pos[c as usize]) - pa);
        if n.dot(out) >= 0.0 {
            idx.extend([a, b, c]);
        } else {
            idx.extend([a, c, b]);
        }
    };

    // Shared-vertex side skins so normals smooth around the bilge and the bow
    for side in [-1.0_f32, 1.0] {
        let base = pos.len() as u32;
        for s in 0..=STATIONS {
            let t = s as f32 / STATIONS as f32;
            for l in 0..=LEVELS {
                let y = y0 + (y1 - y0) * l as f32 / LEVELS as f32;
                pos.push(point(t, y, side).to_array());
            }
        }
        let at = |s: usize, l: usize| base + (s * (LEVELS + 1) + l) as u32;
        for s in 0..STATIONS {
            for l in 0..LEVELS {
                let out = Vec3::new(0.0, 0.0, side);
                let (a, b, c, d) = (at(s, l), at(s + 1, l), at(s + 1, l + 1), at(s, l + 1));
                tri(&mut pos, &mut idx, a, b, c, out);
                tri(&mut pos, &mut idx, a, c, d, out);
            }
        }
    }
    let skin_verts = pos.len();

    let mut mesh = Mesh::new(
        bevy::mesh::PrimitiveTopology::TriangleList,
        bevy::asset::RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos.clone())
    .with_inserted_indices(bevy::mesh::Indices::U32(idx));
    mesh.compute_smooth_normals();
    let normals: Vec<[f32; 3]> = match mesh.attribute(Mesh::ATTRIBUTE_NORMAL) {
        Some(bevy::mesh::VertexAttributeValues::Float32x3(v)) => v.clone(),
        _ => vec![[0.0, 1.0, 0.0]; skin_verts],
    };
    let skin = mesh
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0_f32, 0.0]; skin_verts]);

    // Flat caps keep their own vertices so the keel, deck and transom edges stay crisp
    let mut caps = FlatStrip::default();
    for (y, enabled, up) in [(y0, cap_bottom, -1.0_f32), (y1, cap_top, 1.0)] {
        if !enabled {
            continue;
        }
        for s in 0..STATIONS {
            let t0 = s as f32 / STATIONS as f32;
            let t1 = (s + 1) as f32 / STATIONS as f32;
            caps.quad(
                [point(t0, y, -1.0), point(t1, y, -1.0), point(t1, y, 1.0), point(t0, y, 1.0)],
                Vec3::Y * up,
            );
        }
    }
    // Transom
    for l in 0..LEVELS {
        let ya = y0 + (y1 - y0) * l as f32 / LEVELS as f32;
        let yb = y0 + (y1 - y0) * (l + 1) as f32 / LEVELS as f32;
        caps.quad(
            [point(0.0, ya, -1.0), point(0.0, ya, 1.0), point(0.0, yb, 1.0), point(0.0, yb, -1.0)],
            Vec3::NEG_X,
        );
    }
    let mut out = skin;
    if !caps.pos.is_empty() {
        out.merge(&caps.build()).expect("hull caps share the skin layout");
    }
    out
}

#[derive(Default)]
struct FlatStrip {
    pos: Vec<[f32; 3]>,
    nrm: Vec<[f32; 3]>,
    idx: Vec<u32>,
}

impl FlatStrip {
    fn quad(&mut self, p: [Vec3; 4], out: Vec3) {
        let base = self.pos.len() as u32;
        for v in p {
            self.pos.push(v.to_array());
            self.nrm.push(out.to_array());
        }
        let n = (p[1] - p[0]).cross(p[2] - p[0]);
        if n.dot(out) >= 0.0 {
            self.idx.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
        } else {
            self.idx.extend([base, base + 2, base + 1, base, base + 3, base + 2]);
        }
    }

    fn build(self) -> Mesh {
        let n = self.pos.len();
        Mesh::new(
            bevy::mesh::PrimitiveTopology::TriangleList,
            bevy::asset::RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.nrm)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0_f32, 0.0]; n])
        .with_inserted_indices(bevy::mesh::Indices::U32(self.idx))
    }
}

/// Road or forklift wheel along local Z: rounded tyre, rim, hub and lug nuts.
pub fn wheel(radius: f32, width: f32, rim_frac: f32, tyre: Color, rim: Color) -> Mesh {
    let tube = (width * 0.5).min(radius * 0.45);
    let mut k = Kit::new();
    let along_z = Quat::from_rotation_x(FRAC_PI_2);
    // Torus gives the rounded shoulder; a cylinder fills the tread between the shoulders
    k.part(
        Torus::new(radius - 2.0 * tube, radius).mesh().minor_resolution(10).major_resolution(24),
        Transform::from_rotation(along_z).with_scale(Vec3::new(1.0, width / (2.0 * tube), 1.0)),
        tyre,
    );
    let rim_r = radius * rim_frac;
    k.part(
        Cylinder::new(rim_r, width * 0.92).mesh().resolution(20),
        Transform::from_rotation(along_z),
        rim,
    );
    let hub = darker(rim, 0.72);
    k.part(
        Cylinder::new(rim_r * 0.42, width * 1.02).mesh().resolution(12),
        Transform::from_rotation(along_z),
        hub,
    );
    let nut = Cuboid::new(rim_r * 0.12, rim_r * 0.12, width * 1.06);
    for n in 0..6 {
        let a = n as f32 / 6.0 * TAU;
        k.part(nut, Transform::from_xyz(a.cos() * rim_r * 0.62, a.sin() * rim_r * 0.62, 0.0), hub);
    }
    // Sidewall lettering on both faces: breaks the 6-fold symmetry so the roll direction reads
    let mark = Cuboid::new(radius * 0.34, (radius - rim_r) * 0.32, width * 1.04);
    let mark_r = (radius + rim_r) * 0.5;
    k.part(mark, Transform::from_xyz(0.0, mark_r, 0.0), Color::srgb(0.85, 0.86, 0.88));
    k.build()
}

/// ISO freight container along local X, painted white so the material colour tints it.
/// Corrugated walls, top and bottom rails, corner posts, castings and a rear door with
/// locking bars on the -X end.
pub fn container(len: f32, height: f32, width: f32) -> Mesh {
    let body = Color::WHITE;
    let frame = Color::srgb(0.72, 0.72, 0.74);
    let casting = Color::srgb(0.30, 0.31, 0.33);
    let (hl, hh, hw) = (len * 0.5, height * 0.5, width * 0.5);
    let mut k = Kit::new();
    k.cube(Vec3::new(len - 0.1, height - 0.16, width - 0.08), Vec3::ZERO, body);
    // Vertical corrugations on both long walls
    let ribs = ((len / 0.55) as usize).max(5);
    let pitch = (len - 0.5) / ribs as f32;
    for r in 0..ribs {
        let x = -hl + 0.25 + pitch * (r as f32 + 0.5);
        for side in [-1.0_f32, 1.0] {
            k.cube(Vec3::new(pitch * 0.45, height - 0.34, 0.05), Vec3::new(x, 0.0, side * hw), body);
        }
    }
    // Top and bottom side rails, end cross members
    for y in [-hh + 0.07, hh - 0.07] {
        for side in [-1.0_f32, 1.0] {
            k.cube(Vec3::new(len, 0.14, 0.1), Vec3::new(0.0, y, side * (hw - 0.02)), frame);
        }
        for x in [-hl + 0.05, hl - 0.05] {
            k.cube(Vec3::new(0.1, 0.14, width), Vec3::new(x, y, 0.0), frame);
        }
    }
    // Corner posts and the eight castings
    for x in [-hl + 0.08, hl - 0.08] {
        for z in [-hw + 0.08, hw - 0.08] {
            k.cube(Vec3::new(0.16, height - 0.2, 0.16), Vec3::new(x, 0.0, z), frame);
            for y in [-hh + 0.09, hh - 0.09] {
                k.cube(Vec3::new(0.2, 0.18, 0.2), Vec3::new(x, y, z), casting);
            }
        }
    }
    // Rear doors: split line, four locking bars with cams, handles and hinges
    let door_x = -hl - 0.02;
    k.cube(Vec3::new(0.03, height - 0.3, 0.03), Vec3::new(door_x, 0.0, 0.0), casting);
    for z in [-hw * 0.72, -hw * 0.22, hw * 0.22, hw * 0.72] {
        k.rod_y(0.025, height - 0.32, Vec3::new(door_x - 0.03, 0.0, z), frame);
        k.cube(Vec3::new(0.05, 0.05, 0.22), Vec3::new(door_x - 0.05, -hh * 0.15, z + 0.08), casting);
        for y in [-hh + 0.22, hh - 0.22] {
            k.cube(Vec3::new(0.06, 0.08, 0.08), Vec3::new(door_x - 0.03, y, z), casting);
        }
    }
    for z in [-hw + 0.14, hw - 0.14] {
        for y in [-hh * 0.6, 0.0, hh * 0.6] {
            k.cube(Vec3::new(0.05, 0.12, 0.05), Vec3::new(door_x, y, z), casting);
        }
    }
    k.build()
}

/// Tangents for flat, axis-aligned meshes (ground slabs, road strips) so normal maps work
/// without the mikktspace generator: each tangent runs perpendicular to the face normal.
pub fn with_planar_tangents(mut m: Mesh) -> Mesh {
    let Some(bevy::mesh::VertexAttributeValues::Float32x3(normals)) = m.attribute(Mesh::ATTRIBUTE_NORMAL) else {
        return m;
    };
    let tangents: Vec<[f32; 4]> = normals
        .iter()
        .map(|n| {
            let n = Vec3::from(*n);
            let hint = if n.y.abs() > 0.9 { Vec3::NEG_Z } else { Vec3::Y };
            let t = hint.cross(n).normalize_or_zero();
            [t.x, t.y, t.z, 1.0]
        })
        .collect();
    m.insert_attribute(Mesh::ATTRIBUTE_TANGENT, tangents);
    m
}

/// Scales a colour toward black, keeping alpha.
pub fn darker(c: Color, f: f32) -> Color {
    let l = c.to_linear();
    Color::linear_rgba(l.red * f, l.green * f, l.blue * f, l.alpha)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds(m: &Mesh) -> (Vec3, Vec3) {
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) = m.attribute(Mesh::ATTRIBUTE_POSITION) else {
            panic!("positions")
        };
        p.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), v| {
            (lo.min(Vec3::from(*v)), hi.max(Vec3::from(*v)))
        })
    }

    #[test]
    fn chamfer_box_keeps_size_and_faces_outward() {
        let m = chamfer_box(Vec3::new(2.0, 1.0, 0.5), 0.1);
        let (lo, hi) = bounds(&m);
        assert!((hi - Vec3::new(1.0, 0.5, 0.25)).abs().max_element() < 1e-5);
        assert!((lo + hi).abs().max_element() < 1e-5);
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) = m.attribute(Mesh::ATTRIBUTE_POSITION) else {
            panic!()
        };
        let Some(bevy::mesh::Indices::U32(idx)) = m.indices() else { panic!() };
        // Every triangle's winding normal points away from the centre
        for t in idx.chunks(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(p[i as usize]));
            let n = (b - a).cross(c - a);
            assert!(n.dot((a + b + c) / 3.0) > 0.0);
        }
    }

    #[test]
    fn hull_tapers_to_the_stem_and_stays_inside_beam() {
        let spec = HullSpec { stern_x: -17.0, bow_x: 21.0, half_beam: 4.0, keel_y: 0.0, deck_y: 3.0, bow_rake: 3.0 };
        assert!(spec.half_width(1.0, 1.5) < 1e-4);
        assert!((spec.half_width(0.4, 3.0) - 4.0).abs() < 1e-4);
        assert!(spec.half_width(0.4, 0.0) < spec.half_width(0.4, 3.0));
        let (lo, hi) = bounds(&hull_band(&spec, 0.0, 3.0, true, true));
        assert!(hi.z <= 4.0 + 1e-4 && lo.z >= -4.0 - 1e-4);
        assert!((hi.x - 24.0).abs() < 1e-3, "raked stem reaches bow_x + rake at the deck");
    }

    #[test]
    fn kit_merges_parts_with_colours() {
        let m = container(6.0, 2.4, 2.4);
        let n = m.count_vertices();
        assert!(matches!(m.attribute(Mesh::ATTRIBUTE_COLOR), Some(v) if v.len() == n));
        let w = wheel(0.5, 0.3, 0.6, Color::BLACK, Color::WHITE);
        let (lo, hi) = bounds(&w);
        // Axle on Z: round in X/Y, thin along Z
        assert!((hi.x - 0.5).abs() < 0.02 && (hi.y - 0.5).abs() < 0.02, "radius in XY, got {hi:?}");
        assert!(hi.z < 0.2, "thin along the axle, got {hi:?}");
    }
}
