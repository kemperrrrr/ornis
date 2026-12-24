//! 2D sprite probe: one atlas, several frames, layers, flips and both blend
//! modes recorded into an offscreen frame.
//!
//! Run from the workspace root:
//!   cargo run -p ornis-render --example sprite2d_probe
//!
//! Without a wgpu adapter it prints SKIP and exits 0; the pixel verification
//! lives in the `sprite2d` in-crate GPU gate, this probe is the runnable
//! demonstration of the API.

use std::error::Error;

use ornis_render::gpu_test;
use ornis_render::sprite2d::{
    Camera2d, FilterMode, Sprite, SpriteBatch, SpriteBlend, SpriteDraw, SpriteRenderer2D,
    SpriteSheet, clear_target,
};
use ornis_render::textures::{CpuImage, TextureCache, TextureRole};

/// Frame extent in pixels.
const WIDTH: u32 = 160;
/// Frame height in pixels.
const HEIGHT: u32 = 120;
/// Atlas edge in texels (four 8x8 frames in a 16x16 sheet).
const ATLAS: u32 = 16;
/// Frame edge in texels.
const FRAME: u32 = 8;
/// Bytes per RGBA8 pixel.
const BPP: u32 = 4;
/// Frames in the atlas (2x2).
const FRAMES: u32 = 4;
/// Distinct frame colours: red, green, blue, yellow.
const COLORS: [[u8; 4]; FRAMES as usize] = [
    [255, 0, 0, 255],
    [0, 255, 0, 255],
    [0, 0, 255, 255],
    [255, 255, 0, 255],
];
/// Top-left of the frame grid.
const GRID_ORIGIN: [f32; 2] = [24.0, 20.0];
/// Drawn size of one atlas frame.
const FRAME_SIZE: f32 = 32.0;
/// Distance between frame columns/rows.
const SPACING: f32 = 40.0;
/// Position of the flipped overlay.
const FLIP_POSITION: [f32; 2] = [120.0, 30.0];
/// Size of the flipped overlay.
const FLIP_SIZE: f32 = 16.0;
/// Position of the additive glow.
const GLOW_POSITION: [f32; 2] = [80.0, 80.0];
/// Size of the additive glow.
const GLOW_SIZE: f32 = 48.0;
/// Half-intensity tint of the glow.
const GLOW_TINT: [f32; 4] = [0.5, 0.5, 0.5, 1.0];

/// Atlas pixels: one solid colour per 8x8 frame.
fn atlas_pixels() -> Vec<u8> {
    let mut pixels = vec![0u8; (ATLAS * ATLAS) as usize * BPP as usize];
    for y in 0..ATLAS {
        for x in 0..ATLAS {
            let frame = (y / FRAME) * 2 + x / FRAME;
            let color = COLORS[frame as usize];
            let i = ((y * ATLAS + x) * BPP) as usize;
            pixels[i..i + BPP as usize].copy_from_slice(&color);
        }
    }
    pixels
}

/// The demo batch: every frame in the grid, one flipped overlay and one
/// additive glow on top.
fn scene(sheet: SpriteSheet) -> SpriteBatch {
    let mut batch = SpriteBatch::new(sheet);
    batch.filter = FilterMode::Nearest;
    for frame in 0..FRAMES {
        let x = GRID_ORIGIN[0] + (frame % 2) as f32 * SPACING;
        let y = GRID_ORIGIN[1] + (frame / 2) as f32 * SPACING;
        if let Some(uv) = sheet.frame(frame) {
            batch.push(Sprite::new(uv, [FRAME_SIZE; 2]).at([x, y]).on_layer(0));
        }
    }
    if let Some(uv) = sheet.frame(0) {
        batch.push(
            Sprite::new(uv, [FLIP_SIZE; 2])
                .at(FLIP_POSITION)
                .flipped(true, false)
                .on_layer(1),
        );
    }
    if let Some(uv) = sheet.frame(1) {
        batch.push(
            Sprite::new(uv, [GLOW_SIZE; 2])
                .at(GLOW_POSITION)
                .colored(GLOW_TINT)
                .blended(SpriteBlend::Additive)
                .on_layer(2),
        );
    }
    batch
}

fn main() -> Result<(), Box<dyn Error>> {
    if gpu_test::adapter().is_err() {
        eprintln!("SKIP: no wgpu adapter");
        return Ok(());
    }
    let (device, queue) =
        gpu_test::device(wgpu::Features::empty(), false).map_err(std::io::Error::other)?;
    let mut cache = TextureCache::new();
    let image = CpuImage::from_rgba8(ATLAS, ATLAS, atlas_pixels())?;
    let handle = cache.upload_cached(&device, &queue, &image, TextureRole::BaseColor)?;
    let sheet = SpriteSheet::new(handle, [ATLAS, ATLAS], [FRAME, FRAME])?;
    let batch = scene(sheet);
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("sprite2d probe target"),
        size: wgpu::Extent3d {
            width: WIDTH,
            height: HEIGHT,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let mut renderer = SpriteRenderer2D::new(&device, format, 1);
    let camera = Camera2d::from_viewport([WIDTH, HEIGHT])?;
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("sprite2d probe"),
    });
    clear_target(&mut encoder, &view, wgpu::Color::BLACK);
    renderer.draw(
        &device,
        &mut encoder,
        SpriteDraw {
            target: &view,
            camera: &camera,
            batch: &batch,
            atlas: cache.get(handle).ok_or("atlas handle unbound")?,
        },
    );
    queue.submit([encoder.finish()]);
    println!("drew {} sprites", batch.len());
    println!("PASS");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ornis_render::textures::TextureHandle;

    fn sheet() -> SpriteSheet {
        SpriteSheet::new(TextureHandle::from_raw(0), [ATLAS, ATLAS], [FRAME, FRAME]).expect("sheet")
    }

    #[test]
    fn atlas_has_four_distinct_frames() {
        let pixels = atlas_pixels();
        assert_eq!(pixels.len(), (ATLAS * ATLAS * BPP) as usize);
        let texel = |x: u32, y: u32| {
            let i = ((y * ATLAS + x) * BPP) as usize;
            pixels[i..i + BPP as usize].to_vec()
        };
        assert_eq!(texel(0, 0), COLORS[0]);
        assert_eq!(texel(FRAME, 0), COLORS[1]);
        assert_eq!(texel(0, FRAME), COLORS[2]);
        assert_eq!(texel(FRAME, FRAME), COLORS[3]);
    }

    #[test]
    fn scene_has_one_run_per_layer() {
        let prepared = scene(sheet()).prepare();
        assert_eq!(prepared.vertices().len(), (FRAMES + 2) as usize * 6);
        // Runs split on blend changes, not on layers: the four grid frames
        // and the flipped overlay are alpha, the additive glow is its own run.
        assert_eq!(prepared.runs().len(), 2);
        assert_eq!(prepared.runs()[0].blend, SpriteBlend::Alpha);
        assert_eq!(prepared.runs()[0].vertices, 0..(FRAMES + 1) * 6);
        assert_eq!(prepared.runs()[1].blend, SpriteBlend::Additive);
        assert!(
            prepared
                .runs()
                .windows(2)
                .all(|pair| pair[0].vertices.end == pair[1].vertices.start)
        );
    }
}
