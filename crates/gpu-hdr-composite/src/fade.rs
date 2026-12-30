//! Fullscreen transition fade overlay (#502).
//!
//! Runs as its own optional pass at the very end of the frame (after composite,
//! outline, AA, fog, and debug overlays), so a disabled fade records zero GPU
//! work and leaves the frame bit-identical. With hardware alpha blending on an
//! sRGB target, the linear RGB fade color blends in linear light.

use ornis_gpu_shader::GpuStruct;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::fragment_store_at;
use ornis_gpu_shader::gpu_entry;

/// Lane of the fade opacity in the fade uniform.
const ALPHA_LANE: usize = 3;

/// Uniform payload for [`fs_main_fade`]: one `vec4<f32>` holding
/// `[linear r, linear g, linear b, alpha]`.
pub struct FadeParams;

impl GpuStruct for FadeParams {
    const ID: u32 = 3;
    const FIELD_TAGS: &'static [u8] = &[ornis_gpu_shader::TYPE_TAG_VEC4];
}

/// Fullscreen fade fragment stage: emits the linear RGB fade color and alpha
/// for hardware `SrcAlpha` / `OneMinusSrcAlpha` blending over the target.
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "fs_main_fade")]`.
#[gpu_entry(fragment)]
pub fn fs_main_fade(#[gpu(uniform, group = 0, binding = 8)] fade_params: Uniform<FadeParams>) {
    fragment_store_at::<0>(
        fade_params.vec4_lane::<0, 0>(),
        fade_params.vec4_lane::<0, 1>(),
        fade_params.vec4_lane::<0, 2>(),
        fade_params.vec4_lane::<0, ALPHA_LANE>(),
    );
}
