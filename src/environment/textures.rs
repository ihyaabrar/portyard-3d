use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

#[derive(Resource)]
pub struct ProceduralTextures {
    pub asphalt: Handle<Image>,
    pub concrete: Handle<Image>,
    pub ocean: Handle<Image>,
    pub asphalt_normal: Handle<Image>,
    pub concrete_normal: Handle<Image>,
}

fn hash_u32(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    x
}

fn make_repeating_image(size: u32, data: Vec<u8>) -> Image {
    make_repeating_image_fmt(size, data, TextureFormat::Rgba8UnormSrgb)
}

/// Tangent-space normal map from a tiling height field; normal data must stay linear.
fn normal_map_from_height(size: u32, strength: f32, height: impl Fn(u32, u32) -> f32) -> Image {
    let h = |x: i64, y: i64| height(x.rem_euclid(size as i64) as u32, y.rem_euclid(size as i64) as u32);
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size as i64 {
        for x in 0..size as i64 {
            let dx = (h(x + 1, y) - h(x - 1, y)) * strength;
            let dy = (h(x, y + 1) - h(x, y - 1)) * strength;
            let n = Vec3::new(-dx, -dy, 1.0).normalize();
            let enc = |v: f32| ((v * 0.5 + 0.5) * 255.0).round() as u8;
            data.extend_from_slice(&[enc(n.x), enc(n.y), enc(n.z), 255]);
        }
    }
    make_repeating_image_fmt(size, data, TextureFormat::Rgba8Unorm)
}

fn make_repeating_image_fmt(size: u32, data: Vec<u8>, format: TextureFormat) -> Image {
    let mut img = Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        format,
        RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..default()
    });
    img
}

/// Generates crisp procedural textures (asphalt grain, concrete expansion tiles,
/// ocean ripple caustics) directly in Rust.
pub fn init_procedural_textures(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    const SZ: u32 = 128;

    // 1. Asphalt Road Texture (fine aggregate grain + subtle lane wear)
    let mut asphalt_data = Vec::with_capacity((SZ * SZ * 4) as usize);
    for y in 0..SZ {
        for x in 0..SZ {
            let n = (hash_u32(x.wrapping_mul(374761393) ^ y.wrapping_mul(668265263)) & 0xFF) as i32;
            let grain = (n - 128) / 14;
            let base = 58 + grain;
            let r = base.clamp(38, 84) as u8;
            let g = (base + 4).clamp(42, 88) as u8;
            let b = (base + 9).clamp(48, 96) as u8;
            asphalt_data.extend_from_slice(&[r, g, b, 255]);
        }
    }

    // 2. Clean Concrete Yard Expansion-Joint Tile Texture
    let mut concrete_data = Vec::with_capacity((SZ * SZ * 4) as usize);
    for y in 0..SZ {
        for x in 0..SZ {
            let n = (hash_u32(x.wrapping_mul(19349663) ^ y.wrapping_mul(83492791)) & 0xFF) as i32;
            let speckle = (n - 128) / 28;
            let is_joint = x < 2 || y < 2 || (63..=64).contains(&x) || (63..=64).contains(&y);
            let base = if is_joint { 196 } else { 234 + speckle };
            let r = base.clamp(175, 246) as u8;
            let g = (base + 4).clamp(180, 250) as u8;
            let b = (base + 8).clamp(186, 254) as u8;
            concrete_data.extend_from_slice(&[r, g, b, 255]);
        }
    }

    // 3. Maritime Ocean Wave Ripple Texture
    let mut ocean_data = Vec::with_capacity((SZ * SZ * 4) as usize);
    for y in 0..SZ {
        for x in 0..SZ {
            let fx = (x as f32 / SZ as f32) * std::f32::consts::TAU;
            let fy = (y as f32 / SZ as f32) * std::f32::consts::TAU;
            let w1 = (fx * 3.0 + fy * 1.0).sin();
            let w2 = (fx * 2.0 - fy * 4.0).cos();
            let crest = ((w1 * 0.5 + w2 * 0.5) * 0.5 + 0.5).powf(2.2);
            let r = (24.0 + crest * 52.0).clamp(0.0, 255.0) as u8;
            let g = (132.0 + crest * 64.0).clamp(0.0, 255.0) as u8;
            let b = (206.0 + crest * 42.0).clamp(0.0, 255.0) as u8;
            ocean_data.extend_from_slice(&[r, g, b, 255]);
        }
    }

    // Normal maps: aggregate grit for asphalt, fine trowel speckle plus sunken joints for concrete
    let grit = |x: u32, y: u32| (hash_u32(x.wrapping_mul(374761393) ^ y.wrapping_mul(668265263)) & 0xFF) as f32 / 255.0;
    let asphalt_normal = normal_map_from_height(SZ, 1.6, grit);
    let concrete_normal = normal_map_from_height(SZ, 1.2, |x, y| {
        let joint = x < 2 || y < 2 || (63..=64).contains(&x) || (63..=64).contains(&y);
        let speckle = (hash_u32(x.wrapping_mul(19349663) ^ y.wrapping_mul(83492791)) & 0xFF) as f32 / 255.0;
        if joint { -1.0 } else { speckle * 0.35 }
    });

    let textures = ProceduralTextures {
        asphalt_normal: images.add(asphalt_normal),
        concrete_normal: images.add(concrete_normal),
        asphalt: images.add(make_repeating_image(SZ, asphalt_data)),
        concrete: images.add(make_repeating_image(SZ, concrete_data)),
        ocean: images.add(make_repeating_image(SZ, ocean_data)),
    };

    commands.insert_resource(textures);
}
