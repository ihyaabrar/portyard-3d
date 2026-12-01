//! Painted lettering: a 5x7 bitmap font rendered into small alpha-masked textures and
//! shown on thin quads (container codes, ship name, signs, building names, rack labels).

use bevy::asset::RenderAssetUsages;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use std::f32::consts::{FRAC_PI_2, PI};
use std::sync::OnceLock;

/// Rows top to bottom, bit 4 is the leftmost column.
fn glyph(c: char) -> [u8; 7] {
    match c.to_ascii_uppercase() {
        '0' => [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
        '1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
        '2' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F],
        '3' => [0x1F, 0x02, 0x04, 0x02, 0x01, 0x11, 0x0E],
        '4' => [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
        '5' => [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E],
        '6' => [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E],
        '7' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
        '8' => [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
        '9' => [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C],
        'A' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
        'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
        'D' => [0x1C, 0x12, 0x11, 0x11, 0x11, 0x12, 0x1C],
        'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
        'F' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
        'G' => [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F],
        'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'I' => [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
        'J' => [0x07, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0C],
        'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
        'M' => [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11],
        'N' => [0x11, 0x11, 0x19, 0x15, 0x13, 0x11, 0x11],
        'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
        'Q' => [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D],
        'R' => [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],
        'S' => [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E],
        'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'V' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04],
        'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x15, 0x0A],
        'X' => [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11],
        'Y' => [0x11, 0x11, 0x11, 0x0A, 0x04, 0x04, 0x04],
        'Z' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F],
        '-' => [0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00],
        _ => [0; 7],
    }
}

const DOT: usize = 4;

/// Pixel size of the rendered text: 6 columns per glyph (5 + gap), 7 rows, 1-dot margin.
pub fn text_dims(text: &str) -> (usize, usize) {
    let cols = text.chars().count() * 6 + 1;
    (cols * DOT, 9 * DOT)
}

/// RGBA8 pixels: white glyph dots on a fully transparent background.
pub fn text_pixels(text: &str) -> Vec<u8> {
    let (w, h) = text_dims(text);
    let mut data = vec![0u8; w * h * 4];
    for (i, c) in text.chars().enumerate() {
        for (row, bits) in glyph(c).iter().enumerate() {
            for col in 0..5 {
                if bits & (0x10 >> col) == 0 {
                    continue;
                }
                let (x0, y0) = ((1 + i * 6 + col) * DOT, (1 + row) * DOT);
                for y in y0..y0 + DOT {
                    for x in x0..x0 + DOT {
                        data[(y * w + x) * 4..][..4].copy_from_slice(&[255, 255, 255, 255]);
                    }
                }
            }
        }
    }
    data
}

/// Mesh and material for one line of lettering, `height` metres tall.
#[derive(Clone)]
pub struct LabelArt {
    pub mesh: Handle<Mesh>,
    pub material: Handle<StandardMaterial>,
}

pub fn make_label(
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
    text: &str,
    color: Color,
    height: f32,
) -> LabelArt {
    let (w, h) = text_dims(text);
    let image = Image::new(
        Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 },
        TextureDimension::D2,
        text_pixels(text),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    LabelArt {
        mesh: meshes.add(Rectangle::new(height * w as f32 / h as f32, height)),
        material: materials.add(StandardMaterial {
            base_color: color,
            base_color_texture: Some(images.add(image)),
            // Blend reuses the pipeline variant the glass already compiles; Mask would add one
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.6,
            ..default()
        }),
    }
}

/// Spawns a label facing `facing` (+Z at yaw 0) at `pos`, under `parent` if given.
pub fn spawn_label(commands: &mut Commands, art: &LabelArt, pos: Vec3, yaw: f32, parent: Option<Entity>) -> Entity {
    let mut e = commands.spawn((
        NotShadowCaster,
        Mesh3d(art.mesh.clone()),
        MeshMaterial3d(art.material.clone()),
        Transform::from_translation(pos).with_rotation(Quat::from_rotation_y(yaw)),
    ));
    if let Some(p) = parent {
        e.insert(ChildOf(p));
    }
    e.id()
}

/// Yaw that turns a label's +Z normal to face the given world direction.
pub const FACE_POS_Z: f32 = 0.0;
pub const FACE_NEG_Z: f32 = PI;
pub const FACE_POS_X: f32 = FRAC_PI_2;
pub const FACE_NEG_X: f32 = -FRAC_PI_2;

static CONTAINER_CODES: OnceLock<Vec<LabelArt>> = OnceLock::new();

/// Fictional owner codes in ISO 6346 layout, shared by every container in the yard.
pub fn container_codes(
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
) -> &'static [LabelArt] {
    CONTAINER_CODES.get_or_init(|| {
        [
            "PYRU 204118 3",
            "BKWU 771052 6",
            "NSLU 390824 1",
            "TRDU 556017 9",
            "AXLU 118430 2",
            "KPCU 803265 5",
        ]
        .into_iter()
        .map(|code| make_label(meshes, materials, images, code, Color::srgb(0.96, 0.97, 0.98), 0.2))
        .collect()
    })
}

/// Owner code on both long walls and the door end of a container centred on its entity.
pub fn spawn_container_code(commands: &mut Commands, art: &LabelArt, container: Entity, len: f32, height: f32, width: f32) {
    let (hl, hw) = (len * 0.5, width * 0.5);
    let y = height * 0.32;
    spawn_label(commands, art, Vec3::new(-hl * 0.45, y, hw + 0.035), FACE_POS_Z, Some(container));
    spawn_label(commands, art, Vec3::new(hl * 0.45, y, -hw - 0.035), FACE_NEG_Z, Some(container));
    spawn_label(commands, art, Vec3::new(-hl - 0.09, height * 0.38, 0.0), FACE_NEG_X, Some(container));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_renders_lit_dots_inside_bounds() {
        let (w, h) = text_dims("A1");
        assert_eq!((w, h), (13 * DOT, 9 * DOT));
        let px = text_pixels("A1");
        assert_eq!(px.len(), w * h * 4);
        // 'A' top row is .###. so its first column is off and the second is on
        let alpha = |x: usize, y: usize| px[(y * w + x) * 4 + 3];
        assert_eq!(alpha(DOT, DOT), 0);
        assert_eq!(alpha(2 * DOT, DOT), 255);
        // Margins stay transparent; a space draws nothing
        assert_eq!(alpha(0, 0), 0);
        assert!(text_pixels(" ").iter().all(|&b| b == 0));
    }
}
