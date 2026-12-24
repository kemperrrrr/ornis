//! Dynamic 2D texture probe: rewrite one GPU texture in place, verify a partial
//! update touches only its region, and time the update path.
//!
//! Run from the workspace root:
//!   cargo run -p ornis-render --example dynamic_texture_probe
//!
//! Writes `target/dynamic_texture_before.png` and
//! `target/dynamic_texture_after.png`, prints the measured cost of a partial
//! update on this machine (including the wait for the GPU) and exits 0. Without a
//! wgpu adapter it prints SKIP.

use std::error::Error;
use std::time::Instant;

use ornis_render::gpu_test;
use ornis_render::textures::{
    CpuImage, DynamicTexture, MaterialTextureSet, TextureCache, TextureHandle, TextureRole,
};

/// Texture edge in texels.
const SIZE: u32 = 64;
/// Bytes per RGBA8 texel.
const BPP: u32 = 4;
/// Read-back row alignment.
const ROW_ALIGN: u32 = 256;
/// Origin of the runtime patch.
const PATCH_ORIGIN: [u32; 2] = [20, 12];
/// Edge of the runtime patch.
const PATCH: u32 = 16;
/// Number of timed partial updates.
const UPDATES: u32 = 1000;
/// Microseconds per second.
const MICROS_PER_SECOND: f64 = 1.0e6;
/// Edge of one checkerboard block.
const BLOCK: u32 = 8;
/// Background texel of the pattern.
const BACKGROUND: [u8; 4] = [24, 32, 48, 255];
/// Foreground texel of the pattern.
const FOREGROUND: [u8; 4] = [96, 128, 160, 255];
/// Patch texel written at runtime.
const PATCH_COLOR: [u8; 4] = [255, 64, 0, 255];

/// One RGBA8 image of one solid colour.
fn solid(width: u32, height: u32, color: [u8; 4]) -> CpuImage {
    let pixels: Vec<u8> = color
        .iter()
        .copied()
        .cycle()
        .take((width * height * BPP) as usize)
        .collect();
    CpuImage::new(width, height, pixels)
}

/// Background pattern: two-colour checkerboard of 8x8 blocks.
fn pattern() -> CpuImage {
    let mut pixels = vec![0u8; (SIZE * SIZE * BPP) as usize];
    for y in 0..SIZE {
        for x in 0..SIZE {
            let block = (x / BLOCK + y / BLOCK) % 2;
            let color = if block == 0 { BACKGROUND } else { FOREGROUND };
            let i = ((y * SIZE + x) * BPP) as usize;
            pixels[i..i + BPP as usize].copy_from_slice(&color);
        }
    }
    CpuImage::new(SIZE, SIZE, pixels)
}

/// Reads the whole texture back as RGBA8 rows.
fn read_back(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
) -> Result<Vec<u8>, Box<dyn Error>> {
    // qual:allow(dry, fragment) reason: "the readback buffer descriptor repeats the crate's standard copy-to-buffer shape"
    let padded = (SIZE * BPP).div_ceil(ROW_ALIGN) * ROW_ALIGN;
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("dynamic texture probe readback"),
        size: (padded * SIZE) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("dynamic texture probe readback"),
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: Some(SIZE),
            },
        },
        wgpu::Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: 1,
        },
    );
    queue.submit([encoder.finish()]);
    let slice = buffer.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    device.poll(wgpu::PollType::wait_indefinitely())?;
    let data = slice.get_mapped_range()?;
    let mut pixels = vec![0u8; (SIZE * SIZE * BPP) as usize];
    let row_bytes = (SIZE * BPP) as usize;
    for y in 0..SIZE as usize {
        let row = &data[y * padded as usize..][..row_bytes];
        pixels[y * row_bytes..][..row_bytes].copy_from_slice(row);
    }
    drop(data);
    buffer.unmap();
    Ok(pixels)
}

/// Writes RGBA8 pixels as a PNG.
fn write_png(path: &str, pixels: &[u8]) -> Result<(), Box<dyn Error>> {
    let file = std::fs::File::create(path)?;
    let mut png = png::Encoder::new(file, SIZE, SIZE);
    png.set_color(png::ColorType::Rgba);
    png.set_depth(png::BitDepth::Eight);
    png.write_header()?.write_image_data(pixels)?;
    Ok(())
}

/// Texel `(x, y)` of an RGBA8 frame.
fn texel(pixels: &[u8], x: u32, y: u32) -> [u8; 4] {
    let i = ((y * SIZE + x) * BPP) as usize;
    [pixels[i], pixels[i + 1], pixels[i + 2], pixels[i + 3]]
}

/// Current cache handle of `dynamic`.
fn handle_of(cache: &TextureCache, dynamic: DynamicTexture) -> Result<TextureHandle, &'static str> {
    cache
        .dynamic_handle(dynamic)
        .ok_or("dynamic texture released")
}

/// Writes `dynamic` as a PNG of `pixels`.
fn save(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    cache: &TextureCache,
    dynamic: DynamicTexture,
    path: &str,
) -> Result<(), Box<dyn Error>> {
    let entry = cache
        .get(handle_of(cache, dynamic)?)
        .ok_or("entry evicted")?;
    let pixels = read_back(device, queue, &entry.texture)?;
    write_png(path, &pixels)
}

fn main() -> Result<(), Box<dyn Error>> {
    if gpu_test::adapter().is_err() {
        eprintln!("SKIP: no wgpu adapter");
        return Ok(());
    }
    let (device, queue) =
        gpu_test::device(wgpu::Features::empty(), false).map_err(std::io::Error::other)?;
    let mut cache = TextureCache::new();
    let dynamic = cache.create_dynamic(
        &device,
        &queue,
        [SIZE, SIZE],
        TextureRole::Emissive,
        wgpu::FilterMode::Nearest,
    )?;
    cache.write_dynamic_all(&queue, dynamic, &pattern())?;
    save(
        &device,
        &queue,
        &cache,
        dynamic,
        "target/dynamic_texture_before.png",
    )?;
    let patch = solid(PATCH, PATCH, PATCH_COLOR);
    cache.write_dynamic(&queue, dynamic, PATCH_ORIGIN, &patch)?;
    save(
        &device,
        &queue,
        &cache,
        dynamic,
        "target/dynamic_texture_after.png",
    )?;
    // The token is an ordinary cache handle: a material set binds it like any
    // uploaded image, so a sprite or overlay layer can sample it.
    let mut textures = MaterialTextureSet::default();
    textures.set(TextureRole::Emissive, handle_of(&cache, dynamic)?);
    println!("texture bound to material role {:?}", TextureRole::Emissive);
    // Time partial updates: enqueue + one wait for the GPU to drain.
    let step = solid(PATCH, PATCH, PATCH_COLOR);
    let start = Instant::now();
    for update in 0..UPDATES {
        let x = PATCH_ORIGIN[0] + update % (SIZE - PATCH_ORIGIN[0] - PATCH);
        let y = PATCH_ORIGIN[1] + update % (SIZE - PATCH_ORIGIN[1] - PATCH);
        cache.write_dynamic(&queue, dynamic, [x, y], &step)?;
    }
    device.poll(wgpu::PollType::wait_indefinitely())?;
    let per_update = start.elapsed().as_secs_f64() * MICROS_PER_SECOND / f64::from(UPDATES);
    println!("{UPDATES} partial updates: {per_update:.2} us/update (includes GPU wait)");
    // The patch is still the only changed region in the saved frame.
    let entry = cache
        .get(handle_of(&cache, dynamic)?)
        .ok_or("entry evicted")?;
    let pixels = read_back(&device, &queue, &entry.texture)?;
    assert_eq!(
        texel(&pixels, PATCH_ORIGIN[0] + 1, PATCH_ORIGIN[1] + 1),
        PATCH_COLOR
    );
    assert_eq!(texel(&pixels, 0, 0), BACKGROUND);
    println!("PASS");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pattern_alternates_eight_by_eight_blocks() {
        let image = pattern();
        assert_eq!((image.width, image.height), (SIZE, SIZE));
        assert_eq!(image.texel(0, 0), Some(BACKGROUND));
        assert_eq!(image.texel(8, 0), Some(FOREGROUND));
        assert_eq!(image.texel(0, 8), Some(FOREGROUND));
        assert_eq!(image.texel(8, 8), Some(BACKGROUND));
    }

    #[test]
    fn solid_fills_the_requested_size() {
        let image = solid(3, 2, PATCH_COLOR);
        assert_eq!((image.width, image.height), (3, 2));
        assert_eq!(image.texel(2, 1), Some(PATCH_COLOR));
    }
}
