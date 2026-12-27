//! Particle sprite atlas blit, translated from stable Rust through LLVM IR.
//!
//! Each tile of the frame atlas is rendered by a fullscreen quad that
//! `textureSampleLevel`s one source material texture at explicit level `0`.
//! The host binds a single-mip view of the source's own mip chain, so level
//! `0` of the view is source mip `m` — no hand-written WGSL and no mip-level
//! uniform are needed. The host clips the pass to the tile's viewport, so
//! neighbouring tiles never bleed into each other's mip chain.
//!
//! The pair is one crate and one checked-in module
//! (`crates/render/src/shaders/particle_atlas_generated.wgsl`), like
//! [`ornis_gpu_blit`] for the stats panel.
//!
//! [`ornis_gpu_blit`]: https://docs.rs/ornis-gpu-blit

#![no_std]
#![warn(missing_docs)]

use ornis_gpu_quad::standard_quad;
use ornis_gpu_shader::Sampler;
use ornis_gpu_shader::Texture2d;
use ornis_gpu_shader::fragment_input_lane;
use ornis_gpu_shader::fragment_store;
use ornis_gpu_shader::gpu_entry;

/// Binding of the source sampler, named by `sample_lane` calls.
const SRC_SAMPLER: u32 = 1;
/// Lane of alpha in a four-channel texel.
const ALPHA_LANE: u32 = 3;

/// Fullscreen-quad vertex stage covering the tile's viewport.
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "vs_main")]`.
#[gpu_entry(vertex)]
pub fn vs_main() {
    standard_quad();
}

/// One texel of the source mip sampled at the quad's interpolated UV.
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "fs_main")]`.
#[gpu_entry(fragment)]
pub fn fs_main(
    #[gpu(texture_2d, group = 0, binding = 0)] src: Texture2d,
    #[gpu(sampler, group = 0, binding = 1)] src_sampler: Sampler,
) {
    let u = fragment_input_lane::<0, 2, 0>();
    let v = fragment_input_lane::<0, 2, 1>();
    let r = src.sample_lane::<0, { SRC_SAMPLER }, 0>(src_sampler, u, v);
    let g = src.sample_lane::<0, { SRC_SAMPLER }, 1>(src_sampler, u, v);
    let b = src.sample_lane::<0, { SRC_SAMPLER }, 2>(src_sampler, u, v);
    let a = src.sample_lane::<0, { SRC_SAMPLER }, { ALPHA_LANE }>(src_sampler, u, v);
    fragment_store(r, g, b, a);
}
