//! Pure math and fog evaluation helpers shared by `fs_main` and `fs_main_hdr`.

use ornis_gpu_shader::{DepthTexture2d, GpuStruct, Uniform, clamp, dot3, exp, length3, sqrt};

pub(crate) const FOG_SAMPLER: u32 = 1;
const INV_VIEW_PROJ: usize = 4;
const CAMERA_POS: usize = 8;
const W_LANE: usize = 3;
pub(crate) const X_LANE: usize = 0;
pub(crate) const Y_LANE: usize = 1;
pub(crate) const Z_LANE: usize = 2;
const LAST_COLUMN: usize = 3;
/// Slot of the fog colour and the base density.
pub const FOG_PARAMS: usize = 0;
/// Slot of the height falloff, the base height and the inscattering.
pub const HEIGHT_PARAMS: usize = 1;
/// Slot of the direction to the sun.
pub const SUN_DIR: usize = 2;
/// Slot of the colour of the sun.
pub const SUN_COLOR: usize = 3;
/// Lane of the base density in the colour slot.
pub const DENSITY_LANE: usize = 3;
/// Lane of the height falloff in the height slot.
pub const FALLOFF_LANE: usize = 0;
/// Lane of the base height in the height slot.
pub const BASE_HEIGHT_LANE: usize = 1;
/// Lane of the inscattering intensity in the height slot.
pub const INSCATTER_LANE: usize = 2;
/// Lane of the inscattering anisotropy in the height slot.
pub const ANISOTROPY_LANE: usize = 3;
const REVERSE_Z_W: f32 = 0.5;
const REVERSE_Z_FAR_STANDIN: f32 = 1.0e-4;
const MAX_EXPONENT: f32 = 80.0;
const SMALL_SLOPE_EPS: f32 = 1.0e-4;
const TAYLOR_HALF: f32 = 0.5;
const TAYLOR_INV_SIX: f32 = 1.0 / 6.0;
const MIN_RAY_DIST: f32 = 1.0e-5;
const FOUR_PI: f32 = 4.0 * core::f32::consts::PI;
const MAX_ANISOTROPY: f32 = 0.99;
const ACES_FIT_A: f32 = 2.51;
const ACES_FIT_B: f32 = 0.03;
const ACES_FIT_C: f32 = 2.43;
const ACES_FIT_D: f32 = 0.59;
const ACES_FIT_E: f32 = 0.14;

/// Frame camera uniform layout (thirteen `vec4` slots, matching `CameraUniform`).
pub struct Camera;
impl GpuStruct for Camera {
    const ID: u32 = 0;
    const FIELD_TAGS: &'static [u8] = &[ornis_gpu_shader::TYPE_TAG_VEC4; 13];
}

/// Fog parameters packed into four std140 `vec4` slots (64 bytes, `FogUniform`).
pub struct FogParams;
impl GpuStruct for FogParams {
    const ID: u32 = 1;
    const FIELD_TAGS: &'static [u8] = &[ornis_gpu_shader::TYPE_TAG_VEC4; 4];
}

/// `BloomParams`: threshold, intensity, mode word, pad (matching `BloomUniform`).
pub struct BloomParams;
impl GpuStruct for BloomParams {
    const ID: u32 = 2;
    const FIELD_TAGS: &'static [u8] = &[
        ornis_gpu_shader::TYPE_TAG_F32,
        ornis_gpu_shader::TYPE_TAG_F32,
        ornis_gpu_shader::TYPE_TAG_U32,
        ornis_gpu_shader::TYPE_TAG_F32,
    ];
}

#[inline(always)]
pub(crate) fn aces_lane(value: f32) -> f32 {
    value * (ACES_FIT_A * value + ACES_FIT_B)
        / (value * (ACES_FIT_C * value + ACES_FIT_D) + ACES_FIT_E)
}

/// The optical depth of the height fog between the camera and a point.
///
/// The density falls off exponentially with the height, so the depth along a
/// straight ray has a closed form. `dist` is the distance to the point and
/// `world_y` its height; the depth over a sub-segment of the ray is the
/// difference of two of these.
#[inline(always)]
pub fn height_optical_depth(
    cam_y: f32,
    world_y: f32,
    dist: f32,
    density: f32,
    falloff: f32,
    base_height: f32,
) -> f32 {
    if falloff <= 0.0 {
        return clamp(density * dist, 0.0, MAX_EXPONENT);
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
    clamp(
        density * dist * exp(clamped_max) * line_avg,
        0.0,
        MAX_EXPONENT,
    )
}

/// The Henyey–Greenstein phase of the sun inscattering.
///
/// `cos_theta` is the cosine of the angle between the view ray and the sun
/// direction; `anisotropy` is the phase's `g`.
#[inline(always)]
pub fn henyey_greenstein(cos_theta: f32, anisotropy: f32) -> f32 {
    let g = clamp(anisotropy, -MAX_ANISOTROPY, MAX_ANISOTROPY);
    let g2 = g * g;
    let c = clamp(cos_theta, -1.0, 1.0);
    let denom_base = 1.0 + g2 - 2.0 * g * c;
    (1.0 - g2) / (FOUR_PI * denom_base * sqrt(denom_base))
}

#[inline(always)]
fn view_lane<const LANE: usize>(camera: &Uniform<Camera, 0, 3>, x: f32, y: f32, z: f32) -> f32 {
    camera.vec4_lane::<{ INV_VIEW_PROJ }, { LANE }>() * x
        + camera.vec4_lane::<{ INV_VIEW_PROJ + Y_LANE }, { LANE }>() * y
        + camera.vec4_lane::<{ INV_VIEW_PROJ + Z_LANE }, { LANE }>() * z
        + camera.vec4_lane::<{ INV_VIEW_PROJ + LAST_COLUMN }, { LANE }>()
}

/// The depth behind the pixel `(u, v)` and the NDC coordinates of its ray.
///
/// The depth buffer is reverse-Z on some paths, so a zero depth means the
/// background; the unprojection then divides by a stand-in value.
// qual:allow(test_quality, untested) reason: "shader helper; it runs only on wasm32 and the GPU fog parity gate runs the generated artifact"
#[inline(always)]
pub(crate) fn ray_inputs(
    u: f32,
    v: f32,
    depth_tex: &DepthTexture2d<0, 2>,
    camera: &Uniform<Camera, 0, 3>,
) -> (f32, f32, f32) {
    let depth = depth_tex.load(
        (u * depth_tex.width() as f32) as u32,
        (v * depth_tex.height() as f32) as u32,
    );
    let reverse = camera.vec4_lane::<CAMERA_POS, W_LANE>() < REVERSE_Z_W;
    let sample_z = if reverse && depth <= 0.0 {
        REVERSE_Z_FAR_STANDIN
    } else {
        depth
    };
    let ndc_x = u * 2.0 - 1.0;
    let ndc_y = 1.0 - v * 2.0;
    (sample_z, ndc_x, ndc_y)
}

#[inline(always)]
pub(crate) fn evaluate_fog(
    u: f32,
    v: f32,
    depth_tex: &DepthTexture2d<0, 2>,
    camera: &Uniform<Camera, 0, 3>,
    fog_params: &Uniform<FogParams, 0, 4>,
) -> (f32, f32, f32, f32) {
    let (sample_z, ndc_x, ndc_y) = ray_inputs(u, v, depth_tex, camera);
    let w = view_lane::<W_LANE>(camera, ndc_x, ndc_y, sample_z);
    let cam_x = camera.vec4_lane::<CAMERA_POS, X_LANE>();
    let cam_y = camera.vec4_lane::<CAMERA_POS, Y_LANE>();
    let cam_z = camera.vec4_lane::<CAMERA_POS, Z_LANE>();
    let world_y = view_lane::<Y_LANE>(camera, ndc_x, ndc_y, sample_z) / w;
    let dx = view_lane::<X_LANE>(camera, ndc_x, ndc_y, sample_z) / w - cam_x;
    let dy = world_y - cam_y;
    let dz = view_lane::<Z_LANE>(camera, ndc_x, ndc_y, sample_z) / w - cam_z;
    let dist = length3(dx, dy, dz);
    let tau = height_optical_depth(
        cam_y,
        world_y,
        dist,
        fog_params.vec4_lane::<FOG_PARAMS, DENSITY_LANE>(),
        fog_params.vec4_lane::<HEIGHT_PARAMS, X_LANE>(),
        fog_params.vec4_lane::<HEIGHT_PARAMS, Y_LANE>(),
    );
    let factor = 1.0 - exp(0.0 - tau);
    let mut fog_r = fog_params.vec4_lane::<FOG_PARAMS, X_LANE>();
    let mut fog_g = fog_params.vec4_lane::<FOG_PARAMS, Y_LANE>();
    let mut fog_b = fog_params.vec4_lane::<FOG_PARAMS, Z_LANE>();
    let inscatter = fog_params.vec4_lane::<HEIGHT_PARAMS, Z_LANE>();
    if inscatter > 0.0 && dist > MIN_RAY_DIST {
        let inv_dist = 1.0 / dist;
        let cos_theta = dot3(
            dx * inv_dist,
            dy * inv_dist,
            dz * inv_dist,
            fog_params.vec4_lane::<SUN_DIR, X_LANE>(),
            fog_params.vec4_lane::<SUN_DIR, Y_LANE>(),
            fog_params.vec4_lane::<SUN_DIR, Z_LANE>(),
        );
        let scale = inscatter
            * henyey_greenstein(cos_theta, fog_params.vec4_lane::<HEIGHT_PARAMS, W_LANE>());
        fog_r += fog_params.vec4_lane::<SUN_COLOR, X_LANE>() * scale;
        fog_g += fog_params.vec4_lane::<SUN_COLOR, Y_LANE>() * scale;
        fog_b += fog_params.vec4_lane::<SUN_COLOR, Z_LANE>() * scale;
    }
    (fog_r, fog_g, fog_b, factor)
}
