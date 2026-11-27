use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

#[derive(Resource)]
pub struct ProceduralTextures {
    pub asphalt: Handle<Image>,
    pub concrete: Handle<Image>,
    pub ocean: Handle<Image>,
    pub container_rib: Handle<Image>,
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
    let mut img = Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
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
/// ocean ripple caustics, and corrugated container ribs) directly in Rust.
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

    // 4. Corrugated Shipping Container Ribbing Texture (multiplied with base_color)
    let mut rib_data = Vec::with_capacity((SZ * SZ * 4) as usize);
    for y in 0..SZ {
        for x in 0..SZ {
            let rib = ((x as f32 / 8.0) * std::f32::consts::TAU).sin();
            let border = !(5..=SZ - 6).contains(&y) || !(4..=SZ - 5).contains(&x);
            let shade = if border {
                210.0
            } else {
                228.0 + rib * 24.0
            };
            let v = shade.clamp(170.0, 255.0) as u8;
            rib_data.extend_from_slice(&[v, v, v, 255]);
        }
    }

    let textures = ProceduralTextures {
        asphalt: images.add(make_repeating_image(SZ, asphalt_data)),
        concrete: images.add(make_repeating_image(SZ, concrete_data)),
        ocean: images.add(make_repeating_image(SZ, ocean_data)),
        container_rib: images.add(make_repeating_image(SZ, rib_data)),
    };

    commands.insert_resource(textures);
}
