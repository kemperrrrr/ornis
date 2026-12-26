//! Skybox fullscreen pass on the llvm2gpu SDK.
//!
//! Background pixels (cleared far depth, standard-Z `1` or reverse-Z `0`)
//! sample the radiance cube; covered pixels keep the lit HDR. Compute bakes
//! live in `ornis-gpu-sky-bake` so this module's bindings stay a single
//! graphics layout.

#![no_std]
#![warn(missing_docs)]

use ornis_gpu_quad::standard_quad;
use ornis_gpu_shader::DepthTexture2d;
use ornis_gpu_shader::GpuStruct;
use ornis_gpu_shader::Sampler;
use ornis_gpu_shader::TYPE_TAG_VEC4;
use ornis_gpu_shader::Texture2d;
use ornis_gpu_shader::TextureCube;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::Vec3;
use ornis_gpu_shader::fragment_store_at;
use ornis_gpu_shader::fragment_uv;
use ornis_gpu_shader::gpu_entry;
use ornis_gpu_shader::normalize_lane;

/// Inverse view-projection starts at this `CameraUniform` slot.
const INV_VIEW_PROJ: usize = 4;
/// Eye position slot.
const CAMERA_POS: usize = 8;
/// Homogeneous `w` lane.
const W_LANE: usize = 3;
/// `x` lane.
const X_LANE: usize = 0;
/// `y` lane.
const Y_LANE: usize = 1;
/// `z` lane.
const Z_LANE: usize = 2;
/// Last column of a `mat4`.
const LAST_COLUMN: usize = 3;
/// `camera_pos.w` below this marks reverse-Z.
const REVERSE_Z_W: f32 = 0.5;
/// Reverse-Z far stand-in so an infinite far plane still unprojects.
const REVERSE_Z_FAR_STANDIN: f32 = 1.0e-4;
/// Standard-Z background is depth `1`.
const STANDARD_FAR: f32 = 1.0;

/// Frame camera (thirteen `vec4` slots, same layout as lighting/fog).
pub struct Camera;

impl GpuStruct for Camera {
    const ID: u32 = 0;
    const FIELD_TAGS: &'static [u8] = &[
        TYPE_TAG_VEC4,
        TYPE_TAG_VEC4,
        TYPE_TAG_VEC4,
        TYPE_TAG_VEC4,
        TYPE_TAG_VEC4,
        TYPE_TAG_VEC4,
        TYPE_TAG_VEC4,
        TYPE_TAG_VEC4,
        TYPE_TAG_VEC4,
        TYPE_TAG_VEC4,
        TYPE_TAG_VEC4,
        TYPE_TAG_VEC4,
        TYPE_TAG_VEC4,
    ];
}

/// Skybox params: intensity in `x`.
pub struct SkyParams;

impl GpuStruct for SkyParams {
    const ID: u32 = 1;
    const FIELD_TAGS: &'static [u8] = &[TYPE_TAG_VEC4];
}

/// Skybox vertex stage.
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "vs_main")]`.
#[gpu_entry(vertex)]
pub fn vs_main() {
    standard_quad();
}

/// Skybox fragment: background pixels sample the radiance cube.
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "fs_main")]`.
// qual:allow(srp, max_parameters=6) reason: "HDR, sampler, depth, camera, cube and intensity are the skybox bind group"
#[gpu_entry(fragment)]
pub fn fs_main(
    #[gpu(texture_2d, group = 0, binding = 0)] hdr_tex: Texture2d,
    #[gpu(sampler, group = 0, binding = 1)] sky_sampler: Sampler,
    #[gpu(depth_texture_2d, group = 0, binding = 2)] depth_tex: DepthTexture2d,
    #[gpu(uniform, group = 0, binding = 3)] camera: Uniform<Camera>,
    #[gpu(texture_cube, group = 0, binding = 4)] sky_cube: TextureCube,
    #[gpu(uniform, group = 0, binding = 5)] sky_params: Uniform<SkyParams>,
) {
    let u = fragment_uv::<0>();
    let v = fragment_uv::<1>();
    let width = depth_tex.width() as f32;
    let height = depth_tex.height() as f32;
    let depth = depth_tex.load((u * width) as u32, (v * height) as u32);
    let hdr_r = hdr_tex.sample_lane::<0, 1, 0>(sky_sampler, u, v);
    let hdr_g = hdr_tex.sample_lane::<0, 1, 1>(sky_sampler, u, v);
    let hdr_b = hdr_tex.sample_lane::<0, 1, 2>(sky_sampler, u, v);
    if is_background(&camera, depth) {
        let dir = view_dir(&camera, u, v, depth);
        let intensity = sky_params.vec4_lane::<0, 0>();
        let r = sky_cube.sample_level_lane::<0, 1, 0>(sky_sampler, dir, 0.0) * intensity;
        let g = sky_cube.sample_level_lane::<0, 1, 1>(sky_sampler, dir, 0.0) * intensity;
        let b = sky_cube.sample_level_lane::<0, 1, 2>(sky_sampler, dir, 0.0) * intensity;
        fragment_store_at::<0>(r, g, b, 1.0);
    } else {
        fragment_store_at::<0>(hdr_r, hdr_g, hdr_b, 1.0);
    }
}

#[inline(always)]
fn is_background(camera: &Uniform<Camera, 0, 3>, depth: f32) -> bool {
    let reverse = camera.vec4_lane::<CAMERA_POS, W_LANE>() < REVERSE_Z_W;
    if reverse {
        depth <= 0.0
    } else {
        depth >= STANDARD_FAR
    }
}

#[inline(always)]
fn view_dir(camera: &Uniform<Camera, 0, 3>, u: f32, v: f32, depth: f32) -> Vec3 {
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
    let ndc = Vec3::new(u * 2.0 - 1.0, 1.0 - v * 2.0, sample_z);
    let world = unproject(camera, ndc);
    let eye = Vec3::new(
        camera.vec4_lane::<CAMERA_POS, X_LANE>(),
        camera.vec4_lane::<CAMERA_POS, Y_LANE>(),
        camera.vec4_lane::<CAMERA_POS, Z_LANE>(),
    );
    let delta = Vec3::new(world.x - eye.x, world.y - eye.y, world.z - eye.z);
    Vec3::new(
        normalize_lane::<0>(delta.x, delta.y, delta.z),
        normalize_lane::<1>(delta.x, delta.y, delta.z),
        normalize_lane::<2>(delta.x, delta.y, delta.z),
    )
}

#[inline(always)]
fn unproject(camera: &Uniform<Camera, 0, 3>, ndc: Vec3) -> Vec3 {
    let w = view_lane::<W_LANE>(camera, ndc.x, ndc.y, ndc.z);
    Vec3::new(
        view_lane::<X_LANE>(camera, ndc.x, ndc.y, ndc.z) / w,
        view_lane::<Y_LANE>(camera, ndc.x, ndc.y, ndc.z) / w,
        view_lane::<Z_LANE>(camera, ndc.x, ndc.y, ndc.z) / w,
    )
}

#[inline(always)]
fn view_lane<const LANE: usize>(camera: &Uniform<Camera, 0, 3>, x: f32, y: f32, z: f32) -> f32 {
    camera.vec4_lane::<{ INV_VIEW_PROJ }, { LANE }>() * x
        + camera.vec4_lane::<{ INV_VIEW_PROJ + Y_LANE }, { LANE }>() * y
        + camera.vec4_lane::<{ INV_VIEW_PROJ + Z_LANE }, { LANE }>() * z
        + camera.vec4_lane::<{ INV_VIEW_PROJ + LAST_COLUMN }, { LANE }>()
}
