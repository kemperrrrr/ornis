//! 3D-texture probe for the stable Rust → LLVM IR → WGSL path.
//!
//! Not a render pass: one invocation samples a filtering `texture_3d<f32>`
//! at the volume centre and beyond its edge (clamp addressing), loads one
//! texel at valid coordinates and stores the three size axes into separate
//! words, so the translated artifact can be checked for axis layout mistakes
//! (a swapped y/z or width/depth changes the values) and for clamp behaviour.
//!
//! The checked-in artifact is
//! `crates/render/src/shaders/texture_3d_generated.wgsl`; `xtask
//! build-shaders` writes it and `--check` catches drift.

#![no_std]
#![warn(missing_docs)]

use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::ReadWrite;
use ornis_gpu_shader::Sampler;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::StorageTexture3d;
use ornis_gpu_shader::Texture3d;
use ornis_gpu_shader::gpu_entry;

/// Centre of a `[0, 1]` texture coordinate.
const CENTRE: f32 = 0.5;

/// A coordinate past the volume: clamp addressing returns the edge texel.
const OUTSIDE: f32 = 1.5;

/// Lane of the sampled value in one record.
pub const LANE_SAMPLED: u32 = 0;
/// Lane of the loaded texel.
pub const LANE_TEXEL: u32 = 1;
/// Lane of the width.
pub const LANE_WIDTH: u32 = 2;
/// Lane of the height.
pub const LANE_HEIGHT: u32 = 3;
/// Lane of the depth.
pub const LANE_DEPTH: u32 = 4;
/// Lane of the sample past the edge (clamped).
pub const LANE_CLAMPED: u32 = 5;

/// `f32` words one invocation writes: sample, texel, width, height, depth,
/// clamped sample.
pub const OUT_WORDS: u32 = 6;

/// One invocation per output record: sample, texel, width, height, depth,
/// clamped sample.
///
/// The texel is read at `id`-derived coordinates inside the volume, so the
/// load never goes out of bounds: `x = id % width`, `y = (id / width) %
/// height`, `z = (id / (width * height)) % depth`.
#[gpu_entry(compute(threads(8)))]
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main_texture_3d")]`.
pub fn cs_main_texture_3d(
    id: u32,
    #[gpu(texture_3d, group = 0, binding = 0)] volume: Texture3d,
    #[gpu(sampler, group = 0, binding = 1)] volume_sampler: Sampler,
    #[gpu(storage_buffer, group = 0, binding = 2)] output: Storage<f32, ReadWrite>,
) {
    let base = id * OUT_WORDS;
    if base + OUT_WORDS > output.len() {
        return;
    }
    let width = volume.width() as u32;
    let height = volume.height() as u32;
    let depth = volume.depth() as u32;
    let x = id % width;
    let y = (id / width) % height;
    let z = (id / (width * height)) % depth;
    let sampled = volume.sample_lane::<0, 1, 0>(volume_sampler, CENTRE, CENTRE, CENTRE);
    let clamped = volume.sample_lane::<0, 1, 0>(volume_sampler, OUTSIDE, OUTSIDE, OUTSIDE);
    let texel = volume.load::<0>(x, y, z);
    output.store(base + LANE_SAMPLED, sampled);
    output.store(base + LANE_TEXEL, texel);
    output.store(base + LANE_WIDTH, width as f32);
    output.store(base + LANE_HEIGHT, height as f32);
    output.store(base + LANE_DEPTH, depth as f32);
    output.store(base + LANE_CLAMPED, clamped);
}

/// Step of the written channels: one sixteenth is exact in `rgba16float`, so
/// the read-back value is the written one without rounding.
pub const STEP: f32 = 1.0 / 16.0;

/// `f32` words one invocation writes: red, green, blue, alpha.
pub const STORE_WORDS: u32 = 4;

/// Lane of the written red channel.
pub const LANE_RED: u32 = 0;
/// Lane of the written green channel.
pub const LANE_GREEN: u32 = 1;
/// Lane of the written blue channel.
pub const LANE_BLUE: u32 = 2;
/// Lane of the written alpha channel.
pub const LANE_ALPHA: u32 = 3;

/// One invocation per texel of a write-only `texture_storage_3d`.
///
/// The froxel injection contract: a compute pass writes the volume it lights,
/// and a later pass reads the same volume through a sampled `texture_3d`
/// binding. The size of the volume cannot be read from a storage texture —
/// `textureDimensions` does not apply to one — so the three axes arrive in a
/// read-only storage buffer, and the values written are reported back in a
/// read-write one, so a test can compare the intent with the texture.
///
/// The channels encode the texel coordinate, so a swapped axis or a dropped
/// slice changes a value.
#[gpu_entry(compute(threads(8)))]
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main_texture_3d_store")]`.
pub fn cs_main_texture_3d_store(
    id: u32,
    #[gpu(storage_texture_3d, group = 0, binding = 0)] volume: StorageTexture3d,
    #[gpu(storage_buffer, group = 0, binding = 1, read_only)] dims: Storage<f32>,
    #[gpu(storage_buffer, group = 0, binding = 2)] written: Storage<f32, ReadWrite>,
) {
    let base = id * STORE_WORDS;
    if base + STORE_WORDS > written.len() {
        return;
    }
    let width = dims.load(0) as u32;
    let height = dims.load(1) as u32;
    let depth = dims.load(2) as u32;
    if width == 0 || height == 0 || depth == 0 {
        return;
    }
    let x = id % width;
    let y = (id / width) % height;
    let z = id / (width * height);
    if z >= depth {
        return;
    }
    let r = x as f32 * STEP;
    let g = y as f32 * STEP;
    let b = z as f32 * STEP;
    volume.store(x, y, z, r, g, b, 1.0);
    written.store(base + LANE_RED, r);
    written.store(base + LANE_GREEN, g);
    written.store(base + LANE_BLUE, b);
    written.store(base + LANE_ALPHA, 1.0);
}
