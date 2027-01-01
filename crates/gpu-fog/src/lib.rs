//! Exponential distance & height-fog pass with Henyey–Greenstein directional
//! sun inscattering on the stable Rust → LLVM IR → WGSL path (#165).

#![no_std]
#![warn(missing_docs)]

mod froxel;
mod math;

pub use froxel::fs_main_froxel_integrate;
pub use math::{
    ANISOTROPY_LANE, BASE_HEIGHT_LANE, BloomParams, Camera, DENSITY_LANE, FALLOFF_LANE, FOG_PARAMS,
    FogParams, HEIGHT_PARAMS, INSCATTER_LANE, SUN_COLOR, SUN_DIR, height_optical_depth,
    henyey_greenstein,
};
use math::{FOG_SAMPLER, X_LANE, Y_LANE, Z_LANE, aces_lane, evaluate_fog};
use ornis_gpu_quad::standard_quad;
use ornis_gpu_shader::{
    DepthTexture2d, Sampler, Texture2d, Uniform, fragment_input_lane, fragment_store_at, gpu_entry,
};

const ALPHA_LANE: u32 = 3;
const BLOOM_INTENSITY: usize = 1;
const BLOOM_MODE: usize = 2;
const BLOOM_MODE_FORWARD: u32 = 1;
const BLOOM_MODE_ADDITIVE: u32 = 2;

/// Fog vertex stage: the quad, straight from `vertex_index`.
// qual:api — wasm export declared by `#[gpu_entry]`.
#[gpu_entry(vertex)]
pub fn vs_main() {
    standard_quad();
}

/// Standalone fog fragment stage: HDR + depth → height-fog + sun inscattering → ACES.
// qual:api — wasm export declared by `#[gpu_entry]`.
#[gpu_entry(fragment)]
pub fn fs_main(
    #[gpu(texture_2d, group = 0, binding = 0)] hdr_tex: Texture2d,
    #[gpu(sampler, group = 0, binding = 1)] fog_sampler: Sampler,
    #[gpu(depth_texture_2d, group = 0, binding = 2)] depth_tex: DepthTexture2d,
    #[gpu(uniform, group = 0, binding = 3)] camera: Uniform<Camera>,
    #[gpu(uniform, group = 0, binding = 4)] fog_params: Uniform<FogParams>,
) {
    let u = fragment_input_lane::<0, 2, 0>();
    let v = fragment_input_lane::<0, 2, 1>();
    let (fog_r, fog_g, fog_b, factor) = evaluate_fog(u, v, &depth_tex, &camera, &fog_params);
    let hdr_r = hdr_tex.sample_lane::<0, { FOG_SAMPLER }, { X_LANE as u32 }>(fog_sampler, u, v);
    let hdr_g = hdr_tex.sample_lane::<0, { FOG_SAMPLER }, { Y_LANE as u32 }>(fog_sampler, u, v);
    let hdr_b = hdr_tex.sample_lane::<0, { FOG_SAMPLER }, { Z_LANE as u32 }>(fog_sampler, u, v);
    fragment_store_at::<0>(
        aces_lane(hdr_r + (fog_r - hdr_r) * factor),
        aces_lane(hdr_g + (fog_g - hdr_g) * factor),
        aces_lane(hdr_b + (fog_b - hdr_b) * factor),
        1.0,
    );
}

/// The HDR composite mix: the deferred layer, the forward layer and the bloom.
///
/// The fog pre-pass mixes the three layers before the fog is applied; the
/// froxel variant of the pass mixes them the same way, so the mix lives here
/// and both passes call it.
// qual:allow(srp, max_parameters=7) reason: "the three HDR layers, their sampler, the pixel and the bloom block: one pre-pass mix"
// qual:allow(test_quality, untested) reason: "shader helper; it runs only on wasm32 and the GPU parity gate runs the generated artifact"
#[allow(clippy::too_many_arguments)]
#[inline(always)]
pub fn hdr_mix(
    deferred_tex: &Texture2d<0, 0>,
    forward_tex: &Texture2d<0, 5>,
    bloom_tex: &Texture2d<0, 6>,
    fog_sampler: Sampler<0, 1>,
    u: f32,
    v: f32,
    bloom_params: &Uniform<BloomParams, 0, 7>,
) -> (f32, f32, f32) {
    let mode = bloom_params.field_u32::<BLOOM_MODE>();
    let dw = if mode == BLOOM_MODE_FORWARD { 0.0 } else { 1.0 };
    let fw = if mode == BLOOM_MODE_FORWARD || mode == BLOOM_MODE_ADDITIVE {
        1.0
    } else {
        0.0
    };
    let fwd_scale =
        forward_tex.sample_lane::<0, { FOG_SAMPLER }, { ALPHA_LANE }>(fog_sampler, u, v) * fw;
    let bi = bloom_params.field_f32::<BLOOM_INTENSITY>();
    let hdr_r = deferred_tex.sample_lane::<0, { FOG_SAMPLER }, 0>(fog_sampler, u, v) * dw
        + forward_tex.sample_lane::<0, { FOG_SAMPLER }, 0>(fog_sampler, u, v) * fwd_scale
        + bloom_tex.sample_lane::<0, { FOG_SAMPLER }, 0>(fog_sampler, u, v) * bi;
    let hdr_g = deferred_tex.sample_lane::<0, { FOG_SAMPLER }, 1>(fog_sampler, u, v) * dw
        + forward_tex.sample_lane::<0, { FOG_SAMPLER }, 1>(fog_sampler, u, v) * fwd_scale
        + bloom_tex.sample_lane::<0, { FOG_SAMPLER }, 1>(fog_sampler, u, v) * bi;
    let hdr_b = deferred_tex.sample_lane::<0, { FOG_SAMPLER }, 2>(fog_sampler, u, v) * dw
        + forward_tex.sample_lane::<0, { FOG_SAMPLER }, 2>(fog_sampler, u, v) * fwd_scale
        + bloom_tex.sample_lane::<0, { FOG_SAMPLER }, 2>(fog_sampler, u, v) * bi;
    (hdr_r, hdr_g, hdr_b)
}

/// Linear HDR fog pre-pass: mixes deferred, forward, and bloom, applies fog in linear HDR.
// qual:api — wasm export declared by `#[gpu_entry]`.
#[allow(clippy::too_many_arguments)]
#[gpu_entry(fragment)]
pub fn fs_main_hdr(
    #[gpu(texture_2d, group = 0, binding = 0)] deferred_tex: Texture2d,
    #[gpu(sampler, group = 0, binding = 1)] fog_sampler: Sampler,
    #[gpu(depth_texture_2d, group = 0, binding = 2)] depth_tex: DepthTexture2d,
    #[gpu(uniform, group = 0, binding = 3)] camera: Uniform<Camera>,
    #[gpu(uniform, group = 0, binding = 4)] fog_params: Uniform<FogParams>,
    #[gpu(texture_2d, group = 0, binding = 5)] forward_tex: Texture2d,
    #[gpu(texture_2d, group = 0, binding = 6)] bloom_tex: Texture2d,
    #[gpu(uniform, group = 0, binding = 7)] bloom_params: Uniform<BloomParams>,
) {
    let u = fragment_input_lane::<0, 2, 0>();
    let v = fragment_input_lane::<0, 2, 1>();
    let (hdr_r, hdr_g, hdr_b) = hdr_mix(
        &deferred_tex,
        &forward_tex,
        &bloom_tex,
        fog_sampler,
        u,
        v,
        &bloom_params,
    );
    let (fog_r, fog_g, fog_b, factor) = evaluate_fog(u, v, &depth_tex, &camera, &fog_params);
    fragment_store_at::<0>(
        hdr_r + (fog_r - hdr_r) * factor,
        hdr_g + (fog_g - hdr_g) * factor,
        hdr_b + (fog_b - hdr_b) * factor,
        1.0,
    );
}

#[cfg(test)]
mod tests {
    use super::aces_lane;
    #[test]
    fn aces_fit_is_monotonic_and_anchored() {
        assert!(aces_lane(0.0).abs() < 1e-9, "black must stay black");
        let mut previous = f32::NEG_INFINITY;
        for step in 0..64 {
            let mapped = aces_lane(step as f32 * 0.25);
            assert!(mapped > previous);
            previous = mapped;
        }
        assert!(aces_lane(1.0) > 0.7 && aces_lane(1.0) < 0.9);
    }
}
