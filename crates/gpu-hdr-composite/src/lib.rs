// qual:allow(srp, file_length=440) reason: "one pass: the composite kernel, its source mix and the grade entry points (tone-curve selection, display-space grade, LUT domain)"
//! HDR composite pass on the stable Rust → LLVM IR → WGSL path.
//!
//! The pass draws one fullscreen quad, mixes the deferred and forward layers by
//! the bloom mode, adds the bloom layer scaled by its intensity, applies the
//! auto-exposure multiplier, and tone maps the result. The tone curve is
//! selectable (#164): ACES (the master default), AgX, Khronos PBR Neutral, or
//! none. When color grading is enabled the pass also applies white balance and
//! lift/gamma/gain before the curve, then contrast, saturation, an optional 3D
//! LUT (sampled in sRGB-encoded display space), vignette, chromatic aberration
//! and film grain. The disabled path is the master ACES expression verbatim.
//!
//! Everything lives in uniforms plus one `texture_3d` LUT, so the shader is a
//! straight-line mix with branches on the mode/grade words.
//!
//! `xtask build-shaders --package ornis-gpu-hdr-composite --entry all` compiles
//! the crate for `wasm32-unknown-unknown` and writes the checked-in
//! `crates/render/src/shaders/hdr_composite_generated.wgsl`.

#![no_std]
#![warn(missing_docs)]

mod fade;
mod tone;

use ornis_gpu_quad::standard_quad;
use ornis_gpu_shader::GpuStruct;
use ornis_gpu_shader::Sampler;
use ornis_gpu_shader::Texture2d;
use ornis_gpu_shader::Texture3d;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::Vec3;
use ornis_gpu_shader::clamp;
use ornis_gpu_shader::floor;
use ornis_gpu_shader::fragment_input_lane;
use ornis_gpu_shader::fragment_store_at;
use ornis_gpu_shader::gpu_entry;
use ornis_gpu_shader::pow;
use ornis_gpu_shader::sin;
use ornis_gpu_shader::smoothstep;
use tone::tonemap_color;

/// Composite sampler binding.
const COMPOSITE_SAMPLER: u32 = 2;
/// 3D LUT texture binding.
const COLOR_LUT: u32 = 7;

/// Lane of the forward layer's alpha, the coverage weight.
const ALPHA_LANE: u32 = 3;

/// Field index of the bloom intensity in [`BloomParams`].
const BLOOM_INTENSITY: usize = 1;
/// Field index of the bloom mode word in [`BloomParams`].
const BLOOM_MODE: usize = 2;

/// Field index of the exposure multiplier in [`ExposureParams`].
const EXPOSURE: usize = 0;

/// Field index of the flag slot in [`GradeParams`].
const GRADE_FLAGS: usize = 0;
/// Field index of the white-balance/contrast slot in [`GradeParams`].
const GRADE_WHITE_BALANCE: usize = 1;
/// Field index of the lift/saturation slot in [`GradeParams`].
const GRADE_LIFT_SATURATION: usize = 2;
/// Field index of the reciprocal-gamma/gain slot in [`GradeParams`].
const GRADE_GAMMA_GAIN: usize = 3;
/// Field index of the gain/vignette slot in [`GradeParams`].
const GRADE_GAIN_VIGNETTE: usize = 4;
/// Field index of the grain/aberration slot in [`GradeParams`].
const GRADE_EXTRAS: usize = 5;
/// Field index of the LUT-domain slot in [`GradeParams`].
const GRADE_LUT_DOMAIN: usize = 6;
/// Field index of the LUT-range slot in [`GradeParams`].
const GRADE_LUT_RANGE: usize = 7;

/// Lane of the enabled flag.
const ENABLED_LANE: usize = 0;
/// Lane of the tonemapper id.
const TONEMAPPER_LANE: usize = 1;
/// Lane of the LUT-enabled flag.
const LUT_LANE: usize = 2;
/// Lane of the vignette-enabled flag.
const VIGNETTE_LANE: usize = 3;

/// Lane of the contrast in the white-balance slot.
const CONTRAST_LANE: usize = 3;
/// Lane of the saturation in the lift slot.
const SATURATION_LANE: usize = 3;
/// Lane of the red gain in the gamma slot.
const GAIN_R_LANE: usize = 3;
/// Lane of the vignette intensity in the gain slot.
const VIGNETTE_INTENSITY_LANE: usize = 2;
/// Lane of the vignette softness in the gain slot.
const VIGNETTE_SOFTNESS_LANE: usize = 3;
/// Lane of the LUT edge length in the LUT-domain slot.
const LUT_SIZE_LANE: usize = 3;
/// Lane of the grain amount.
const GRAIN_AMOUNT_LANE: usize = 0;
/// Lane of the grain seed.
const GRAIN_SEED_LANE: usize = 1;
/// Lane of the chromatic-aberration amount.
const ABERRATION_LANE: usize = 2;

/// ACES fit coefficients (`x * (a·x + b) / (x · (c·x + d) + e)`).
const ACES_FIT_A: f32 = 2.51;
/// See [`ACES_FIT_A`].
const ACES_FIT_B: f32 = 0.03;
/// See [`ACES_FIT_A`].
const ACES_FIT_C: f32 = 2.43;
/// See [`ACES_FIT_A`].
const ACES_FIT_D: f32 = 0.59;
/// See [`ACES_FIT_A`].
const ACES_FIT_E: f32 = 0.14;

/// sRGB encode: linear cutoff of the slope segment (IEC 61966-2-1).
const SRGB_LINEAR_CUTOFF: f32 = 0.003_130_8;
/// sRGB decode: encoded cutoff of the slope segment.
const SRGB_ENCODED_CUTOFF: f32 = 0.040_45;
/// sRGB slope of the linear segment.
const SRGB_SLOPE: f32 = 12.92;
/// sRGB scale of the power segment.
const SRGB_SCALE: f32 = 1.055;
/// sRGB offset of the power segment.
const SRGB_OFFSET: f32 = 0.055;
/// sRGB exponent denominator.
const SRGB_EXPONENT: f32 = 2.4;

/// Half of the unit range: flag threshold, contrast pivot and grain midpoint.
const HALF: f32 = 0.5;
/// Rec.709 red luma weight.
const LUMA_R: f32 = 0.2126;
/// Rec.709 green luma weight.
const LUMA_G: f32 = 0.7152;
/// Rec.709 blue luma weight.
const LUMA_B: f32 = 0.0722;

/// Vignette radius normalization (corner radius² is `0.5`).
const VIGNETTE_RADIUS_SCALE: f32 = 2.0;

/// Grain hash: first coordinate weight.
const GRAIN_HASH_X: f32 = 12.9898;
/// Grain hash: second coordinate weight.
const GRAIN_HASH_Y: f32 = 78.233;
/// Grain hash: final scale.
const GRAIN_HASH_SCALE: f32 = 43_758.547;
/// Grain hash: midpoint of `[0, 1]`.
const GRAIN_MIDPOINT: f32 = 0.5;

/// Bloom mode: forward layer only, weighted by its alpha.
const BLOOM_MODE_FORWARD: u32 = 1;
/// Bloom mode: deferred plus the forward layer.
const BLOOM_MODE_ADDITIVE: u32 = 2;

/// `BloomParams`: threshold, intensity, mode word, pad.
///
/// The pad word is part of the host layout; the shader reads three fields.
pub struct BloomParams;

impl GpuStruct for BloomParams {
    const ID: u32 = 0;
    const FIELD_TAGS: &'static [u8] = &[
        ornis_gpu_shader::TYPE_TAG_F32,
        ornis_gpu_shader::TYPE_TAG_F32,
        ornis_gpu_shader::TYPE_TAG_U32,
        ornis_gpu_shader::TYPE_TAG_F32,
    ];
}

/// `ExposureParams`: the multiplier plus three pad words.
pub struct ExposureParams;

impl GpuStruct for ExposureParams {
    const ID: u32 = 1;
    const FIELD_TAGS: &'static [u8] = &[
        ornis_gpu_shader::TYPE_TAG_F32,
        ornis_gpu_shader::TYPE_TAG_F32,
        ornis_gpu_shader::TYPE_TAG_F32,
        ornis_gpu_shader::TYPE_TAG_F32,
    ];
}

/// `GradeParams`: six `vec4` slots of the color-grade chain.
///
/// Slot 0 `[enabled, tonemapper, LUT enabled, vignette enabled]`;
/// slot 1 `[white-balance r, g, b, contrast]`;
/// slot 2 `[lift r, g, b, saturation]`;
/// slot 3 `[1/gamma r, g, b, gain r]`;
/// slot 4 `[gain g, b, vignette intensity, vignette softness]`;
/// slot 5 `[grain amount, grain seed, chromatic aberration, reserved]`;
/// slot 6 `[LUT domain min r, g, b, LUT edge length]`;
/// slot 7 `[LUT domain scale r, g, b, reserved]`, slot 8 `[fade r, g, b, alpha]`.
pub struct GradeParams;

impl GpuStruct for GradeParams {
    const ID: u32 = 2;
    const FIELD_TAGS: &'static [u8] = &[
        ornis_gpu_shader::TYPE_TAG_VEC4,
        ornis_gpu_shader::TYPE_TAG_VEC4,
        ornis_gpu_shader::TYPE_TAG_VEC4,
        ornis_gpu_shader::TYPE_TAG_VEC4,
        ornis_gpu_shader::TYPE_TAG_VEC4,
        ornis_gpu_shader::TYPE_TAG_VEC4,
        ornis_gpu_shader::TYPE_TAG_VEC4,
        ornis_gpu_shader::TYPE_TAG_VEC4,
        ornis_gpu_shader::TYPE_TAG_VEC4,
    ];
}

/// `a` when it is larger, `b` otherwise.
#[inline(always)]
pub(crate) fn maxf(a: f32, b: f32) -> f32 {
    if a > b { a } else { b }
}

/// `a` when it is smaller, `b` otherwise.
#[inline(always)]
pub(crate) fn minf(a: f32, b: f32) -> f32 {
    if a < b { a } else { b }
}

/// One lane of the ACES fit.
#[inline(always)]
fn aces_lane(value: f32) -> f32 {
    value * (ACES_FIT_A * value + ACES_FIT_B)
        / (value * (ACES_FIT_C * value + ACES_FIT_D) + ACES_FIT_E)
}

/// The layer mix for one channel.
#[inline(always)]
fn layer_mix(deferred: f32, forward: f32, deferred_weight: f32, forward_weight: f32) -> f32 {
    deferred * deferred_weight + forward * forward_weight
}

/// Bloom intensity and exposure multiplier, read together (the two uniforms
/// both feed the source mix and the grade).
// qual:allow(test_quality, untested) reason: "reads the bloom and exposure uniforms; the composite parity gate in ornis-render runs it"
#[inline(always)]
fn bloom_exposure(
    bloom_params: &Uniform<BloomParams, 0, 4>,
    exposure_params: &Uniform<ExposureParams, 0, 5>,
) -> (f32, f32) {
    (
        bloom_params.field_f32::<BLOOM_INTENSITY>(),
        exposure_params.field_f32::<EXPOSURE>(),
    )
}

/// One exposed source channel at `(u, v)`: layer mix, bloom, exposure.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "samples GPU textures; the composite parity gate in ornis-render runs it"
// qual:allow(srp, max_parameters=11) reason: "the pass binds its six resources plus the two coordinates and the three mix weights; a bundle struct would only move the list"
#[allow(clippy::too_many_arguments)]
fn source_lane<const LANE: u32>(
    deferred_tex: &Texture2d<0, 0>,
    forward_tex: &Texture2d<0, 1>,
    sampler: Sampler<0, { COMPOSITE_SAMPLER }>,
    bloom_tex: &Texture2d<0, 3>,
    bloom_params: &Uniform<BloomParams, 0, 4>,
    exposure_params: &Uniform<ExposureParams, 0, 5>,
    u: f32,
    v: f32,
    deferred_weight: f32,
    forward_weight: f32,
    alpha: f32,
) -> f32 {
    let (intensity, exposure) = bloom_exposure(bloom_params, exposure_params);
    let combined = layer_mix(
        deferred_tex.sample_lane::<0, { COMPOSITE_SAMPLER }, LANE>(sampler, u, v),
        forward_tex.sample_lane::<0, { COMPOSITE_SAMPLER }, LANE>(sampler, u, v) * alpha,
        deferred_weight,
        forward_weight,
    );
    (combined + bloom_tex.sample_lane::<0, { COMPOSITE_SAMPLER }, LANE>(sampler, u, v) * intensity)
        * exposure
}

/// sRGB encode of one lane (linear → display-referred), the LUT input.
#[inline(always)]
fn srgb_encode_lane(value: f32) -> f32 {
    let v = maxf(value, 0.0);
    if v <= SRGB_LINEAR_CUTOFF {
        SRGB_SLOPE * v
    } else {
        SRGB_SCALE * pow(v, 1.0 / SRGB_EXPONENT) - SRGB_OFFSET
    }
}

/// sRGB decode of one lane (display-referred → linear), the LUT output.
#[inline(always)]
fn srgb_decode_lane(value: f32) -> f32 {
    if value <= SRGB_ENCODED_CUTOFF {
        value / SRGB_SLOPE
    } else {
        pow((value + SRGB_OFFSET) / SRGB_SCALE, SRGB_EXPONENT)
    }
}

/// Linear-light pre-curve grade: white balance then lift/gamma/gain.
// qual:allow(test_quality, untested) reason: "reads the grade uniform; the composite parity gate in ornis-render runs it"
#[inline(always)]
fn grade_pre(params: &Uniform<GradeParams, 0, 6>, color: Vec3) -> Vec3 {
    let lift_r = params.vec4_lane::<GRADE_LIFT_SATURATION, 0>();
    let lift_g = params.vec4_lane::<GRADE_LIFT_SATURATION, 1>();
    let lift_b = params.vec4_lane::<GRADE_LIFT_SATURATION, 2>();
    let gain_r = params.vec4_lane::<GRADE_GAMMA_GAIN, GAIN_R_LANE>();
    let gain_g = params.vec4_lane::<GRADE_GAIN_VIGNETTE, 0>();
    let gain_b = params.vec4_lane::<GRADE_GAIN_VIGNETTE, 1>();
    let inv_gamma_r = params.vec4_lane::<GRADE_GAMMA_GAIN, 0>();
    let inv_gamma_g = params.vec4_lane::<GRADE_GAMMA_GAIN, 1>();
    let inv_gamma_b = params.vec4_lane::<GRADE_GAMMA_GAIN, 2>();
    let r = maxf(color.x, 0.0) * params.vec4_lane::<GRADE_WHITE_BALANCE, 0>();
    let g = maxf(color.y, 0.0) * params.vec4_lane::<GRADE_WHITE_BALANCE, 1>();
    let b = maxf(color.z, 0.0) * params.vec4_lane::<GRADE_WHITE_BALANCE, 2>();
    Vec3::new(
        pow(maxf(r * gain_r + lift_r, 0.0), inv_gamma_r),
        pow(maxf(g * gain_g + lift_g, 0.0), inv_gamma_g),
        pow(maxf(b * gain_b + lift_b, 0.0), inv_gamma_b),
    )
}

/// Normalized texture coordinate of a `.cube` input.
///
/// The `.cube` nodes sit at `i / (N - 1)`, while hardware texel centers sit
/// at `(i + 0.5) / N`: the node address `c * (N - 1)` converts to the
/// coordinate `(c * (N - 1) + 0.5) / N`. Without the shift a non-identity LUT
/// is slightly compressed toward the center.
#[inline(always)]
fn lut_coordinate(normalized: f32, size: f32) -> f32 {
    let last = size - 1.0;
    (clamp(normalized, 0.0, 1.0) * last + HALF) / size
}

/// Trilinear LUT fetch in normalized texture coordinates.
///
/// The input is first normalized by the `.cube` domain from the uniform
/// (slot 6 holds `min`, slot 7 the reciprocal span), then mapped to the
/// texel-center coordinate of [`lut_coordinate`].
// qual:allow(test_quality, untested) reason: "samples the 3D LUT; the composite parity gate in ornis-render runs it"
#[inline(always)]
fn lut_sample(
    params: &Uniform<GradeParams, 0, 6>,
    lut: &Texture3d<0, { COLOR_LUT }>,
    sampler: Sampler<0, { COMPOSITE_SAMPLER }>,
    color: Vec3,
) -> Vec3 {
    let size = params.vec4_lane::<GRADE_LUT_DOMAIN, LUT_SIZE_LANE>();
    let u = lut_coordinate(
        (color.x - params.vec4_lane::<GRADE_LUT_DOMAIN, 0>())
            * params.vec4_lane::<GRADE_LUT_RANGE, 0>(),
        size,
    );
    let v = lut_coordinate(
        (color.y - params.vec4_lane::<GRADE_LUT_DOMAIN, 1>())
            * params.vec4_lane::<GRADE_LUT_RANGE, 1>(),
        size,
    );
    let w = lut_coordinate(
        (color.z - params.vec4_lane::<GRADE_LUT_DOMAIN, 2>())
            * params.vec4_lane::<GRADE_LUT_RANGE, 2>(),
        size,
    );
    Vec3::new(
        lut.sample_lane::<0, { COMPOSITE_SAMPLER }, 0>(sampler, u, v, w),
        lut.sample_lane::<0, { COMPOSITE_SAMPLER }, 1>(sampler, u, v, w),
        lut.sample_lane::<0, { COMPOSITE_SAMPLER }, 2>(sampler, u, v, w),
    )
}

/// Display-space post-curve grade: contrast, saturation, LUT, vignette, grain.
// qual:allow(test_quality, untested) reason: "reads the grade uniform and the LUT; the composite parity gate in ornis-render runs it"
#[inline(always)]
// qual:allow(srp, max_parameters=6) reason: "the params uniform, the LUT, the sampler, the color and the two coordinates; every one is a distinct binding or value"
fn grade_post(
    params: &Uniform<GradeParams, 0, 6>,
    lut: &Texture3d<0, { COLOR_LUT }>,
    sampler: Sampler<0, { COMPOSITE_SAMPLER }>,
    color: Vec3,
    u: f32,
    v: f32,
) -> Vec3 {
    let tonemapped = tonemap_color(params.vec4_lane::<GRADE_FLAGS, TONEMAPPER_LANE>(), color);
    // Contrast and saturation run in sRGB-encoded display space, the same
    // space as the LUT: there the 0.5 pivot is display mid-grey, while in
    // linear light it sits far above 18% grey and a contrast above one would
    // crush the shadows.
    let encoded = Vec3::new(
        srgb_encode_lane(tonemapped.x),
        srgb_encode_lane(tonemapped.y),
        srgb_encode_lane(tonemapped.z),
    );
    let contrast = params.vec4_lane::<GRADE_WHITE_BALANCE, CONTRAST_LANE>();
    let cr = (encoded.x - HALF) * contrast + HALF;
    let cg = (encoded.y - HALF) * contrast + HALF;
    let cb = (encoded.z - HALF) * contrast + HALF;
    let luma = LUMA_R * cr + LUMA_G * cg + LUMA_B * cb;
    let saturation = params.vec4_lane::<GRADE_LIFT_SATURATION, SATURATION_LANE>();
    let sr = luma + (cr - luma) * saturation;
    let sg = luma + (cg - luma) * saturation;
    let sb = luma + (cb - luma) * saturation;
    let graded_encoded = Vec3::new(sr, sg, sb);
    // The LUT reads and returns sRGB-encoded values; without one the graded
    // value is decoded directly so vignette and grain stay in linear light.
    let mut graded = Vec3::new(
        srgb_decode_lane(sr),
        srgb_decode_lane(sg),
        srgb_decode_lane(sb),
    );
    if params.vec4_lane::<GRADE_FLAGS, LUT_LANE>() > HALF {
        let sampled = lut_sample(params, lut, sampler, graded_encoded);
        graded = Vec3::new(
            srgb_decode_lane(sampled.x),
            srgb_decode_lane(sampled.y),
            srgb_decode_lane(sampled.z),
        );
    }
    if params.vec4_lane::<GRADE_FLAGS, VIGNETTE_LANE>() > HALF {
        let dx = u - HALF;
        let dy = v - HALF;
        let radius2 = clamp((dx * dx + dy * dy) * VIGNETTE_RADIUS_SCALE, 0.0, 1.0);
        let intensity = params.vec4_lane::<GRADE_GAIN_VIGNETTE, VIGNETTE_INTENSITY_LANE>();
        let softness = params.vec4_lane::<GRADE_GAIN_VIGNETTE, VIGNETTE_SOFTNESS_LANE>();
        let factor = 1.0 - intensity * smoothstep(1.0 - softness, 1.0, radius2);
        graded = Vec3::new(graded.x * factor, graded.y * factor, graded.z * factor);
    }
    let amount = params.vec4_lane::<GRADE_EXTRAS, GRAIN_AMOUNT_LANE>();
    if amount > 0.0 {
        let seed = params.vec4_lane::<GRADE_EXTRAS, GRAIN_SEED_LANE>();
        let hashed = sin((u + seed) * GRAIN_HASH_X + (v + seed) * GRAIN_HASH_Y) * GRAIN_HASH_SCALE;
        let noise = hashed - floor(hashed);
        graded = Vec3::new(
            graded.x + (noise - GRAIN_MIDPOINT) * amount,
            graded.y + (noise - GRAIN_MIDPOINT) * amount,
            graded.z + (noise - GRAIN_MIDPOINT) * amount,
        );
    }
    // The enabled chain is display-referred: clamp so grain (or a LUT that
    // overshoots) cannot depend on whether the target format clamps.
    Vec3::new(
        clamp(graded.x, 0.0, 1.0),
        clamp(graded.y, 0.0, 1.0),
        clamp(graded.z, 0.0, 1.0),
    )
}

/// Full enabled chain: linear-light pre-grade, tone curve, display-space grade.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "calls the uniform- and texture-reading grade helpers; the composite parity gate in ornis-render runs it"
// qual:allow(srp, max_parameters=6) reason: "the params uniform, the LUT, the sampler, the color and the two coordinates; every one is a distinct binding or value"
fn grade(
    params: &Uniform<GradeParams, 0, 6>,
    lut: &Texture3d<0, { COLOR_LUT }>,
    sampler: Sampler<0, { COMPOSITE_SAMPLER }>,
    color: Vec3,
    u: f32,
    v: f32,
) -> Vec3 {
    let pre = grade_pre(params, color);
    grade_post(params, lut, sampler, pre, u, v)
}

/// HDR composite vertex stage: the quad, straight from `vertex_index`.
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "vs_main")]`.
#[gpu_entry(vertex)]
pub fn vs_main() {
    standard_quad();
}

/// HDR composite fragment stage: layer mix, bloom, exposure, then the master
/// ACES curve or the enabled color-grade chain.
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "fs_main")]`.
// qual:allow(complexity, max_function_lines=130) reason: "one fragment entry: the master mix plus the optional grade chain"
// qual:allow(srp, max_parameters=8) reason: "the pass binds eight resources (three layers, one sampler, three uniforms, one LUT); the SDK binds each on its own parameter, and folding them into a fake bundle would only move the list"
#[allow(clippy::too_many_arguments)]
#[gpu_entry(fragment)]
pub fn fs_main(
    #[gpu(texture_2d, group = 0, binding = 0)] deferred_tex: Texture2d,
    #[gpu(texture_2d, group = 0, binding = 1)] forward_tex: Texture2d,
    #[gpu(sampler, group = 0, binding = 2)] composite_sampler: Sampler,
    #[gpu(texture_2d, group = 0, binding = 3)] bloom_tex: Texture2d,
    #[gpu(uniform, group = 0, binding = 4)] bloom_params: Uniform<BloomParams>,
    #[gpu(uniform, group = 0, binding = 5)] exposure_params: Uniform<ExposureParams>,
    #[gpu(uniform, group = 0, binding = 6)] grade_params: Uniform<GradeParams>,
    #[gpu(texture_3d, group = 0, binding = 7)] color_lut: Texture3d,
) {
    let u = fragment_input_lane::<0, 2, 0>();
    let v = fragment_input_lane::<0, 2, 1>();
    let mode = bloom_params.field_u32::<BLOOM_MODE>();
    let (deferred_weight, forward_weight) = if mode == BLOOM_MODE_FORWARD {
        (0.0, 1.0)
    } else if mode == BLOOM_MODE_ADDITIVE {
        (1.0, 1.0)
    } else {
        (1.0, 0.0)
    };
    let alpha = forward_tex.sample_lane::<0, { COMPOSITE_SAMPLER }, { ALPHA_LANE }>(
        composite_sampler,
        u,
        v,
    );
    let enabled = grade_params.vec4_lane::<GRADE_FLAGS, ENABLED_LANE>();
    let r;
    let g;
    let b;
    if enabled < HALF {
        // The master path: unchanged from before #164, so a disabled grade
        // is bit-identical to master. It is computed only on this branch;
        // the enabled branch samples the same layers through `source_lane`
        // (once per channel), so an enabled frame never reads them twice.
        let (intensity, exposure) = bloom_exposure(&bloom_params, &exposure_params);
        let combined_r = layer_mix(
            deferred_tex.sample_lane::<0, { COMPOSITE_SAMPLER }, 0>(composite_sampler, u, v),
            forward_tex.sample_lane::<0, { COMPOSITE_SAMPLER }, 0>(composite_sampler, u, v) * alpha,
            deferred_weight,
            forward_weight,
        );
        let combined_g = layer_mix(
            deferred_tex.sample_lane::<0, { COMPOSITE_SAMPLER }, 1>(composite_sampler, u, v),
            forward_tex.sample_lane::<0, { COMPOSITE_SAMPLER }, 1>(composite_sampler, u, v) * alpha,
            deferred_weight,
            forward_weight,
        );
        let combined_b = layer_mix(
            deferred_tex.sample_lane::<0, { COMPOSITE_SAMPLER }, 2>(composite_sampler, u, v),
            forward_tex.sample_lane::<0, { COMPOSITE_SAMPLER }, 2>(composite_sampler, u, v) * alpha,
            deferred_weight,
            forward_weight,
        );
        r = aces_lane(
            (combined_r
                + bloom_tex.sample_lane::<0, { COMPOSITE_SAMPLER }, 0>(composite_sampler, u, v)
                    * intensity)
                * exposure,
        );
        g = aces_lane(
            (combined_g
                + bloom_tex.sample_lane::<0, { COMPOSITE_SAMPLER }, 1>(composite_sampler, u, v)
                    * intensity)
                * exposure,
        );
        b = aces_lane(
            (combined_b
                + bloom_tex.sample_lane::<0, { COMPOSITE_SAMPLER }, 2>(composite_sampler, u, v)
                    * intensity)
                * exposure,
        );
    } else {
        // Chromatic aberration offsets the per-channel source sample
        // radially; zero offset is the exact same coordinate.
        let aberration = grade_params.vec4_lane::<GRADE_EXTRAS, ABERRATION_LANE>();
        let offset_u = (u - HALF) * aberration;
        let offset_v = (v - HALF) * aberration;
        let source_r = source_lane::<0>(
            &deferred_tex,
            &forward_tex,
            composite_sampler,
            &bloom_tex,
            &bloom_params,
            &exposure_params,
            u + offset_u,
            v + offset_v,
            deferred_weight,
            forward_weight,
            alpha,
        );
        let source_g = source_lane::<1>(
            &deferred_tex,
            &forward_tex,
            composite_sampler,
            &bloom_tex,
            &bloom_params,
            &exposure_params,
            u,
            v,
            deferred_weight,
            forward_weight,
            alpha,
        );
        let source_b = source_lane::<2>(
            &deferred_tex,
            &forward_tex,
            composite_sampler,
            &bloom_tex,
            &bloom_params,
            &exposure_params,
            u - offset_u,
            v - offset_v,
            deferred_weight,
            forward_weight,
            alpha,
        );
        let graded = grade(
            &grade_params,
            &color_lut,
            composite_sampler,
            Vec3::new(source_r, source_g, source_b),
            u,
            v,
        );
        r = graded.x;
        g = graded.y;
        b = graded.z;
    }
    let faded = fade::apply_screen_fade(Vec3::new(r, g, b), &grade_params);
    fragment_store_at::<0>(faded.x, faded.y, faded.z, 1.0);
}

#[cfg(test)]
mod tests {
    use super::{aces_lane, layer_mix, lut_coordinate, srgb_decode_lane, srgb_encode_lane};

    /// Layer mixing is a weighted sum: both weights zero is black, a full
    /// single-layer weight passes that layer through untouched.
    #[test]
    fn layer_mix_is_a_weighted_sum() {
        assert_eq!(layer_mix(0.25, 0.75, 0.0, 0.0), 0.0);
        assert_eq!(layer_mix(0.25, 0.75, 1.0, 0.0), 0.25);
        assert_eq!(layer_mix(0.25, 0.75, 0.0, 1.0), 0.75);
        assert_eq!(layer_mix(0.25, 0.75, 0.5, 0.5), 0.5);
    }

    /// The ACES fit is the master coefficients on the master expression.
    #[test]
    fn aces_lane_is_the_master_fit() {
        for value in [0.0, 0.18, 0.5, 1.0, 4.0] {
            let expected = value * (2.51 * value + 0.03) / (value * (2.43 * value + 0.59) + 0.14);
            assert_eq!(aces_lane(value), expected);
        }
    }

    /// The half-texel correction lands every `.cube` node on a texel center:
    /// node `i / (N - 1)` becomes address exactly `i` in `(i + 0.5) / N`.
    #[test]
    fn lut_coordinate_maps_nodes_to_texel_centers() {
        let size = 32.0;
        for node in 0..32 {
            let coordinate = lut_coordinate(node as f32 / (size - 1.0), size);
            let address = coordinate * size - 0.5;
            assert!(
                (address - node as f32).abs() < 1e-5,
                "node {node} landed at address {address}"
            );
        }
        assert_eq!(lut_coordinate(-1.0, size), 0.5 / size, "clamped low");
        assert_eq!(lut_coordinate(2.0, size), 1.0 - 0.5 / size, "clamped high");
    }

    /// The sRGB pair is the LUT domain round trip.
    #[test]
    fn srgb_roundtrips() {
        for value in [0.0, 0.01, 0.18, 0.5, 1.0] {
            assert!((srgb_decode_lane(srgb_encode_lane(value)) - value).abs() < 1e-5);
        }
    }
}
