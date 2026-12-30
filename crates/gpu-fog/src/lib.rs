//! Exponential distance & height-fog pass with Henyey–Greenstein directional
//! sun inscattering on the stable Rust → LLVM IR → WGSL path (#165).
//!
//! The pass reconstructs the world position of every covered pixel from the
//! hardware depth buffer and the camera's inverse view-projection, integrates
//! exponential height-dependent density `density * exp(-falloff * (y - base_height))`
//! analytically along the view ray (degrading identically to classic
//! `1 - exp(-density * distance)` when `falloff <= 0`), adds optional
//! Henyey–Greenstein forward scattering toward the directional sun, and
//! applies the composite's ACES curve.
//!
//! `xtask build-shaders --package ornis-gpu-fog --entry all` writes the
//! single-sample artifact; `--multisampled-textures 0:2` writes the one whose
//! g-buffer depth is a multisampled image (it has no resolve target, so it is
//! the only texture in the pass that changes).

#![no_std]
#![warn(missing_docs)]

use ornis_gpu_quad::standard_quad;
use ornis_gpu_shader::DepthTexture2d;
use ornis_gpu_shader::GpuStruct;
use ornis_gpu_shader::Sampler;
use ornis_gpu_shader::Texture2d;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::clamp;
use ornis_gpu_shader::dot3;
use ornis_gpu_shader::exp;
use ornis_gpu_shader::fragment_input_lane;
use ornis_gpu_shader::fragment_store_at;
use ornis_gpu_shader::gpu_entry;
use ornis_gpu_shader::length3;
use ornis_gpu_shader::sqrt;

/// Composite sampler binding (the HDR fetch).
const FOG_SAMPLER: u32 = 1;

/// `CameraUniform` field of the inverse view-projection's first row.
const INV_VIEW_PROJ: usize = 4;
/// `CameraUniform` field of the transposed eye position.
const CAMERA_POS: usize = 8;
/// Lane of the homogeneous `w` a projection matrix puts in the fourth row.
const W_LANE: usize = 3;
/// Lane of the `x` component of a clip-space position.
const X_LANE: usize = 0;
/// Lane of the `y` component of a clip-space position.
const Y_LANE: usize = 1;
/// Lane of the `z` component of a clip-space position.
const Z_LANE: usize = 2;
/// Offset of the last column in a `mat4x4` uniform: four `vec4` slots.
const LAST_COLUMN: usize = 3;
/// `FogUniform` field holding colour and density in the first std140 slot.
const FOG_PARAMS: usize = 0;
/// `FogUniform` field holding `[height_falloff, base_height, inscatter_intensity, anisotropy]`.
const HEIGHT_PARAMS: usize = 1;
/// `FogUniform` field holding the unit direction toward the sun.
const SUN_DIR: usize = 2;
/// `FogUniform` field holding the linear sun inscattering colour.
const SUN_COLOR: usize = 3;
/// Lane of `FOG_PARAMS` the density sits in.
const DENSITY_LANE: usize = 3;
/// `camera_pos.w` below this marks reverse-Z (`0` reverse, `1` standard).
const REVERSE_Z_W: f32 = 0.5;
/// Reverse-Z background is depth `0`; unprojecting it is undefined at an
/// infinite far plane, so fog reconstructs this tiny positive stand-in.
const REVERSE_Z_FAR_STANDIN: f32 = 1.0e-4;
/// Clamp for `exp` arguments so extreme heights never overflow `f32`.
const MAX_EXPONENT: f32 = 80.0;
/// Threshold for `|falloff * dy|` below which `(1 - exp(-t)) / t` uses its
/// quadratic Taylor series `1 - t/2 + t^2/6` (error < 4e-11, well below `f32` ulp).
const SMALL_SLOPE_EPS: f32 = 1.0e-4;
/// Linear coefficient of the Taylor series `(1 - exp(-t)) / t = 1 - t/2 + t^2/6`.
const TAYLOR_HALF: f32 = 0.5;
/// Quadratic coefficient `1/6` of the Taylor series `(1 - exp(-t)) / t`.
const TAYLOR_INV_SIX: f32 = 1.0 / 6.0;
/// Minimum ray distance below which view direction normalization is skipped.
const MIN_RAY_DIST: f32 = 1.0e-5;
/// `4 * pi` normalization constant for the Henyey–Greenstein phase function.
const FOUR_PI: f32 = 4.0 * core::f32::consts::PI;
/// Maximum absolute anisotropy `|g|` so the phase denominator stays positive.
const MAX_ANISOTROPY: f32 = 0.99;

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

/// Frame camera: two view-projection matrices, the eye position, the previous
/// frame's matrix.
///
/// Only the inverse view-projection and the eye position are read here; the
/// tags still describe the whole host struct so the layout matches byte for
/// byte (thirteen `vec4` slots).
pub struct Camera;

impl GpuStruct for Camera {
    const ID: u32 = 0;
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
        ornis_gpu_shader::TYPE_TAG_VEC4,
        ornis_gpu_shader::TYPE_TAG_VEC4,
        ornis_gpu_shader::TYPE_TAG_VEC4,
        ornis_gpu_shader::TYPE_TAG_VEC4,
    ];
}

/// Fog colour, density, height falloff, and sun inscattering parameters
/// packed into four std140 `vec4` slots (64 bytes, matching `FogUniform`).
pub struct FogParams;

impl GpuStruct for FogParams {
    const ID: u32 = 1;
    const FIELD_TAGS: &'static [u8] = &[
        ornis_gpu_shader::TYPE_TAG_VEC4,
        ornis_gpu_shader::TYPE_TAG_VEC4,
        ornis_gpu_shader::TYPE_TAG_VEC4,
        ornis_gpu_shader::TYPE_TAG_VEC4,
    ];
}

/// One lane of the ACES fit.
#[inline(always)]
fn aces_lane(value: f32) -> f32 {
    value * (ACES_FIT_A * value + ACES_FIT_B)
        / (value * (ACES_FIT_C * value + ACES_FIT_D) + ACES_FIT_E)
}

/// Analytical optical depth of exponential height fog along a ray from
/// `cam_y` to `world_y` of Euclidean length `dist`.
///
/// Uses the symmetric identity
/// `(exp(u0) - exp(u1)) / (u0 - u1) = exp(max(u0, u1)) * (1 - exp(-|u0 - u1|)) / |u0 - u1|`
/// so the inner exponential argument is always `<= 0` (never overflows) and
/// switches to the quadratic Taylor series when `|u0 - u1| < 1e-4`.
#[inline(always)]
fn height_optical_depth(
    cam_y: f32,
    world_y: f32,
    dist: f32,
    density: f32,
    falloff: f32,
    base_height: f32,
) -> f32 {
    if falloff <= 0.0 {
        return density * dist;
    }
    let u0 = -falloff * (cam_y - base_height);
    let u1 = -falloff * (world_y - base_height);
    let max_u = if u0 >= u1 { u0 } else { u1 };
    let diff = if u0 >= u1 { u0 - u1 } else { u1 - u0 };
    let clamped_max = clamp(max_u, -MAX_EXPONENT, MAX_EXPONENT);
    let line_avg = if diff < SMALL_SLOPE_EPS {
        1.0 - TAYLOR_HALF * diff + (diff * diff) * TAYLOR_INV_SIX
    } else {
        (1.0 - exp(0.0 - diff)) / diff
    };
    let tau = density * dist * exp(clamped_max) * line_avg;
    clamp(tau, 0.0, MAX_EXPONENT)
}

/// Normalized Henyey–Greenstein phase function `p(cos_theta, g)` whose
/// integral over the unit sphere is `1.0`.
#[inline(always)]
fn henyey_greenstein(cos_theta: f32, anisotropy: f32) -> f32 {
    let g = clamp(anisotropy, -MAX_ANISOTROPY, MAX_ANISOTROPY);
    let g2 = g * g;
    let c = clamp(cos_theta, -1.0, 1.0);
    let denom_base = 1.0 + g2 - 2.0 * g * c;
    let denom = denom_base * sqrt(denom_base);
    (1.0 - g2) / (FOUR_PI * denom)
}

/// One lane of `inv_view_proj * (x, y, z, 1)`.
///
/// The host matrix is column-major, and so is a WGSL `mat4x4`: uniform slots
/// 4..8 hold the four *columns*, so lane `LANE` of the product is
/// `c0[LANE]·x + c1[LANE]·y + c2[LANE]·z + c3[LANE]`. Reading the slots as rows
/// would silently transpose the matrix — the translation would land in the
/// wrong place and the fog would still look plausible.
#[inline(always)]
fn view_lane<const LANE: usize>(camera: &Uniform<Camera, 0, 3>, x: f32, y: f32, z: f32) -> f32 {
    camera.vec4_lane::<{ INV_VIEW_PROJ }, { LANE }>() * x
        + camera.vec4_lane::<{ INV_VIEW_PROJ + Y_LANE }, { LANE }>() * y
        + camera.vec4_lane::<{ INV_VIEW_PROJ + Z_LANE }, { LANE }>() * z
        + camera.vec4_lane::<{ INV_VIEW_PROJ + LAST_COLUMN }, { LANE }>()
}

/// Fog vertex stage: the quad, straight from `vertex_index`.
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "vs_main")]`.
#[gpu_entry(vertex)]
pub fn vs_main() {
    standard_quad();
}

/// Fog fragment stage: HDR + depth → world position → height-fog integral +
/// sun inscattering → ACES.
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "fs_main")]`.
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
    // Texel of the depth buffer under this pixel: `uv * dimensions`, truncated.
    let width = depth_tex.width() as f32;
    let height = depth_tex.height() as f32;
    let depth = depth_tex.load((u * width) as u32, (v * height) as u32);
    // Reverse-Z clears to 0; the infinite far plane cannot unproject that
    // sample, so fog treats it as a distant stand-in. Standard-Z keeps the
    // raw depth, including the historical clear of 1.
    let reverse = camera.vec4_lane::<CAMERA_POS, W_LANE>() < REVERSE_Z_W;
    let sample_z = if reverse {
        if depth <= 0.0 {
            REVERSE_Z_FAR_STANDIN
        } else {
            depth
        }
    } else {
        depth
    };
    // NDC from the UV (y flips) and the depth, back to world space by `w`.
    let ndc_x = u * 2.0 - 1.0;
    let ndc_y = 1.0 - v * 2.0;
    let w = view_lane::<W_LANE>(&camera, ndc_x, ndc_y, sample_z);
    let world_x = view_lane::<X_LANE>(&camera, ndc_x, ndc_y, sample_z) / w;
    let world_y = view_lane::<Y_LANE>(&camera, ndc_x, ndc_y, sample_z) / w;
    let world_z = view_lane::<Z_LANE>(&camera, ndc_x, ndc_y, sample_z) / w;
    let cam_x = camera.vec4_lane::<CAMERA_POS, X_LANE>();
    let cam_y = camera.vec4_lane::<CAMERA_POS, Y_LANE>();
    let cam_z = camera.vec4_lane::<CAMERA_POS, Z_LANE>();
    let dx = world_x - cam_x;
    let dy = world_y - cam_y;
    let dz = world_z - cam_z;
    let dist = length3(dx, dy, dz);
    let density = fog_params.vec4_lane::<FOG_PARAMS, DENSITY_LANE>();
    let falloff = fog_params.vec4_lane::<HEIGHT_PARAMS, X_LANE>();
    let base_height = fog_params.vec4_lane::<HEIGHT_PARAMS, Y_LANE>();
    let optical_depth = height_optical_depth(cam_y, world_y, dist, density, falloff, base_height);
    let factor = 1.0 - exp(0.0 - optical_depth);
    let mut fog_r = fog_params.vec4_lane::<FOG_PARAMS, X_LANE>();
    let mut fog_g = fog_params.vec4_lane::<FOG_PARAMS, Y_LANE>();
    let mut fog_b = fog_params.vec4_lane::<FOG_PARAMS, Z_LANE>();
    let inscatter_intensity = fog_params.vec4_lane::<HEIGHT_PARAMS, Z_LANE>();
    if inscatter_intensity > 0.0 && dist > MIN_RAY_DIST {
        let inv_dist = 1.0 / dist;
        let sun_x = fog_params.vec4_lane::<SUN_DIR, X_LANE>();
        let sun_y = fog_params.vec4_lane::<SUN_DIR, Y_LANE>();
        let sun_z = fog_params.vec4_lane::<SUN_DIR, Z_LANE>();
        let cos_theta = dot3(
            dx * inv_dist,
            dy * inv_dist,
            dz * inv_dist,
            sun_x,
            sun_y,
            sun_z,
        );
        let anisotropy = fog_params.vec4_lane::<HEIGHT_PARAMS, W_LANE>();
        let scale = inscatter_intensity * henyey_greenstein(cos_theta, anisotropy);
        fog_r += fog_params.vec4_lane::<SUN_COLOR, X_LANE>() * scale;
        fog_g += fog_params.vec4_lane::<SUN_COLOR, Y_LANE>() * scale;
        fog_b += fog_params.vec4_lane::<SUN_COLOR, Z_LANE>() * scale;
    }
    let hdr_r = hdr_tex.sample_lane::<0, { FOG_SAMPLER }, { X_LANE as u32 }>(fog_sampler, u, v);
    let hdr_g = hdr_tex.sample_lane::<0, { FOG_SAMPLER }, { Y_LANE as u32 }>(fog_sampler, u, v);
    let hdr_b = hdr_tex.sample_lane::<0, { FOG_SAMPLER }, { Z_LANE as u32 }>(fog_sampler, u, v);
    let r = aces_lane(hdr_r + (fog_r - hdr_r) * factor);
    let g = aces_lane(hdr_g + (fog_g - hdr_g) * factor);
    let b = aces_lane(hdr_b + (fog_b - hdr_b) * factor);
    fragment_store_at::<0>(r, g, b, 1.0);
}

#[cfg(test)]
mod tests {
    use super::aces_lane;

    /// The ACES fit is monotonic and anchored: black stays black, and a
    /// mid-grey lands on the film curve's shoulder rather than on a straight
    /// line. The render gate compares pixels; this pins the curve itself.
    #[test]
    fn aces_fit_is_monotonic_and_anchored() {
        assert!(aces_lane(0.0).abs() < 1e-9, "black must stay black");
        let mut previous = f32::NEG_INFINITY;
        for step in 0..64 {
            let value = step as f32 * 0.25;
            let mapped = aces_lane(value);
            assert!(mapped > previous, "ACES fit must be strictly increasing");
            previous = mapped;
        }
        assert!(
            aces_lane(1.0) > 0.7 && aces_lane(1.0) < 0.9,
            "mid-grey shoulder"
        );
    }
}
