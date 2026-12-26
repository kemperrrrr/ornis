//! GPU environment bake: equirect → cube, Preetham cube, irradiance and
//! GGX prefilter. Every entry writes interleaved RGB into a storage buffer
//! the host copies into cube faces. Bindings are shared so `--entry all`
//! produces one module: texture 0, sampler 1, bake params 2, destination 3,
//! procedural params 4, environment cube 5.

#![no_std]
#![warn(missing_docs)]

use ornis_gpu_shader::GpuStruct;
use ornis_gpu_shader::ReadWrite;
use ornis_gpu_shader::Sampler;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::TYPE_TAG_F32;
use ornis_gpu_shader::TYPE_TAG_U32;
use ornis_gpu_shader::TYPE_TAG_VEC4;
use ornis_gpu_shader::Texture2d;
use ornis_gpu_shader::TextureCube;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::Vec3;
use ornis_gpu_shader::acos;
use ornis_gpu_shader::atan2;
use ornis_gpu_shader::clamp;
use ornis_gpu_shader::floor;
use ornis_gpu_shader::global_invocation_lane;
use ornis_gpu_shader::gpu_entry;
use ornis_gpu_shader::normalize_lane;

mod ibl;
mod preetham;

use ibl::{convolve_irradiance, convolve_specular};
use preetham::procedural_rgb;

/// Cube faces.
pub(crate) const CUBE_FACES: u32 = 6;
/// Hammersley / IBL sample count, matching the CPU bake.
pub(crate) const SAMPLE_COUNT: u32 = 32;
/// Reciprocal of [`SAMPLE_COUNT`].
pub(crate) const SAMPLE_COUNT_F: f32 = 32.0;
/// Van der Corput scale (`1 / 2^32`).
pub(crate) const VDC_SCALE: f32 = 2.328_306_4e-10;
/// π.
pub(crate) const PI: f32 = core::f32::consts::PI;
/// 2π.
pub(crate) const TAU: f32 = core::f32::consts::TAU;
/// Half.
pub(crate) const HALF: f32 = 0.5;
/// Smallest Perez cosine.
pub(crate) const PEREZ_EPS: f32 = 1.0e-4;
/// Minimum turbidity.
pub(crate) const MIN_TURBIDITY: f32 = 1.0;
/// Ground shade base.
pub(crate) const GROUND_BASE: f32 = 0.04;
/// Four ninths, Preetham χ.
pub(crate) const FOUR_NINTHS: f32 = 0.444_444_45;
/// Turbidity divisor of χ.
pub(crate) const ZENITH_T_DIV: f32 = 120.0;
/// Mirror roughness: prefilter copies the environment.
pub(crate) const MIRROR_ROUGHNESS: f32 = 1.0e-4;
/// Up-vector switch when the normal is nearly ±Z.
pub(crate) const UP_PARALLEL: f32 = 0.999;
/// Tiny length guard.
pub(crate) const EPS: f32 = 1.0e-6;
/// GGX sample clamp matching the CPU bake.
pub(crate) const XI_MAX: f32 = 0.999_999;
/// Bit width of the Van der Corput reverse.
pub(crate) const VDC_BITS: u32 = 32;
/// RGB stride of one stored texel.
pub(crate) const RGB: u32 = 3;
/// +X cube face.
const FACE_POS_X: u32 = 0;
/// −X cube face.
const FACE_NEG_X: u32 = 1;
/// +Y cube face.
const FACE_POS_Y: u32 = 2;
/// −Y cube face.
const FACE_NEG_Y: u32 = 3;
/// +Z cube face.
const FACE_POS_Z: u32 = 4;
/// Green lane of a sampled RGB texel.
const GREEN: u32 = 1;
/// Blue lane of a sampled RGB texel.
const BLUE: u32 = 2;
/// Roughness field of [`BakeParams`].
const ROUGHNESS_FIELD: usize = 2;

/// Bake params: face size, mip, roughness, mode.
pub struct BakeParams;

impl GpuStruct for BakeParams {
    const ID: u32 = 0;
    const FIELD_TAGS: &'static [u8] = &[TYPE_TAG_U32, TYPE_TAG_U32, TYPE_TAG_F32, TYPE_TAG_U32];
}

/// Procedural params: sun xyz + turbidity, intensity.
pub struct ProceduralParams;

impl GpuStruct for ProceduralParams {
    const ID: u32 = 1;
    const FIELD_TAGS: &'static [u8] = &[TYPE_TAG_VEC4, TYPE_TAG_VEC4];
}

/// Equirect → cube: one thread per cube texel, `z` selects the face.
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main_equirect")]`.
// qual:allow(srp, max_parameters=6) reason: "the shared bake layout is six bindings so --entry all stays one module"
#[gpu_entry(compute(threads(8, 8, 1)))]
pub fn cs_main_equirect(
    #[gpu(texture_2d, group = 0, binding = 0)] equirect: Texture2d,
    #[gpu(sampler, group = 0, binding = 1)] samp: Sampler,
    #[gpu(uniform, group = 0, binding = 2)] params: Uniform<BakeParams>,
    #[gpu(storage_buffer, group = 0, binding = 3)] dst: Storage<f32, ReadWrite>,
    #[gpu(uniform, group = 0, binding = 4)] _sky: Uniform<ProceduralParams>,
    #[gpu(texture_cube, group = 0, binding = 5)] _env: TextureCube,
) {
    let x = global_invocation_lane::<0>();
    let y = global_invocation_lane::<1>();
    let face = global_invocation_lane::<2>();
    let size = params.field_u32::<0>();
    if x < size && y < size && face < CUBE_FACES {
        let dir = cube_dir(face, x, y, size);
        let u = wrap01(atan2(dir.z, dir.x) / TAU + HALF);
        let v = clamp(acos(clamp(dir.y, -1.0, 1.0)) / PI, 0.0, 1.0);
        let r = equirect.sample_lane::<0, 1, 0>(samp, u, v);
        let g = equirect.sample_lane::<0, 1, { GREEN }>(samp, u, v);
        let b = equirect.sample_lane::<0, 1, { BLUE }>(samp, u, v);
        store_rgb(dst, rgb_index(face, x, y, size), Vec3::new(r, g, b));
    }
}

/// Cosine-weighted irradiance cube.
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main_irradiance")]`.
// qual:allow(srp, max_parameters=6) reason: "the shared bake layout is six bindings so --entry all stays one module"
#[gpu_entry(compute(threads(8, 8, 1)))]
pub fn cs_main_irradiance(
    #[gpu(texture_2d, group = 0, binding = 0)] _equirect: Texture2d,
    #[gpu(sampler, group = 0, binding = 1)] samp: Sampler,
    #[gpu(uniform, group = 0, binding = 2)] params: Uniform<BakeParams>,
    #[gpu(storage_buffer, group = 0, binding = 3)] dst: Storage<f32, ReadWrite>,
    #[gpu(uniform, group = 0, binding = 4)] _sky: Uniform<ProceduralParams>,
    #[gpu(texture_cube, group = 0, binding = 5)] env: TextureCube,
) {
    let x = global_invocation_lane::<0>();
    let y = global_invocation_lane::<1>();
    let face = global_invocation_lane::<2>();
    let size = params.field_u32::<0>();
    if x < size && y < size && face < CUBE_FACES {
        let n = cube_dir(face, x, y, size);
        let rgb = convolve_irradiance(env, samp, n);
        store_rgb(dst, rgb_index(face, x, y, size), rgb);
    }
}

/// GGX prefilter of one mip.
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main_prefilter")]`.
// qual:allow(srp, max_parameters=6) reason: "the shared bake layout is six bindings so --entry all stays one module"
#[gpu_entry(compute(threads(8, 8, 1)))]
pub fn cs_main_prefilter(
    #[gpu(texture_2d, group = 0, binding = 0)] _equirect: Texture2d,
    #[gpu(sampler, group = 0, binding = 1)] samp: Sampler,
    #[gpu(uniform, group = 0, binding = 2)] params: Uniform<BakeParams>,
    #[gpu(storage_buffer, group = 0, binding = 3)] dst: Storage<f32, ReadWrite>,
    #[gpu(uniform, group = 0, binding = 4)] _sky: Uniform<ProceduralParams>,
    #[gpu(texture_cube, group = 0, binding = 5)] env: TextureCube,
) {
    let x = global_invocation_lane::<0>();
    let y = global_invocation_lane::<1>();
    let face = global_invocation_lane::<2>();
    let size = params.field_u32::<0>();
    let roughness = params.field_f32::<{ ROUGHNESS_FIELD }>();
    if x < size && y < size && face < CUBE_FACES {
        let n = cube_dir(face, x, y, size);
        let rgb = convolve_specular(env, samp, n, roughness);
        store_rgb(dst, rgb_index(face, x, y, size), rgb);
    }
}

/// Procedural Preetham cube.
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main_procedural")]`.
// qual:allow(srp, max_parameters=6) reason: "the shared bake layout is six bindings so --entry all stays one module"
#[gpu_entry(compute(threads(8, 8, 1)))]
pub fn cs_main_procedural(
    #[gpu(texture_2d, group = 0, binding = 0)] _equirect: Texture2d,
    #[gpu(sampler, group = 0, binding = 1)] _samp: Sampler,
    #[gpu(uniform, group = 0, binding = 2)] bake: Uniform<BakeParams>,
    #[gpu(storage_buffer, group = 0, binding = 3)] dst: Storage<f32, ReadWrite>,
    #[gpu(uniform, group = 0, binding = 4)] params: Uniform<ProceduralParams>,
    #[gpu(texture_cube, group = 0, binding = 5)] _env: TextureCube,
) {
    let x = global_invocation_lane::<0>();
    let y = global_invocation_lane::<1>();
    let face = global_invocation_lane::<2>();
    let size = bake.field_u32::<0>();
    if x < size && y < size && face < CUBE_FACES {
        let dir = cube_dir(face, x, y, size);
        let rgb = procedural_rgb(dir, params);
        store_rgb(dst, rgb_index(face, x, y, size), rgb);
    }
}

// qual:allow(test_quality, untested) reason: "llvm2gpu helper; the GPU bake tests compare the cube"
#[inline(always)]
fn cube_dir(face: u32, x: u32, y: u32, size: u32) -> Vec3 {
    let u = ((x as f32 + HALF) / size as f32) * 2.0 - 1.0;
    let v = ((y as f32 + HALF) / size as f32) * 2.0 - 1.0;
    let raw = face_vec(face, u, v);
    Vec3::new(
        normalize_lane::<0>(raw.x, raw.y, raw.z),
        normalize_lane::<1>(raw.x, raw.y, raw.z),
        normalize_lane::<2>(raw.x, raw.y, raw.z),
    )
}

// qual:allow(test_quality, untested) reason: "llvm2gpu helper; the GPU bake tests compare the cube"
#[inline(always)]
fn face_vec(face: u32, u: f32, v: f32) -> Vec3 {
    if face == FACE_POS_X {
        return Vec3::new(1.0, -v, -u);
    }
    if face == FACE_NEG_X {
        return Vec3::new(-1.0, -v, u);
    }
    if face == FACE_POS_Y {
        return Vec3::new(u, 1.0, v);
    }
    if face == FACE_NEG_Y {
        return Vec3::new(u, -1.0, -v);
    }
    if face == FACE_POS_Z {
        return Vec3::new(u, -v, 1.0);
    }
    Vec3::new(-u, -v, -1.0)
}

#[inline(always)]
fn rgb_index(face: u32, x: u32, y: u32, size: u32) -> u32 {
    ((face * size + y) * size + x) * RGB
}

// qual:allow(test_quality, untested) reason: "llvm2gpu helper; the GPU bake tests compare the cube"
#[inline(always)]
fn store_rgb(dst: Storage<f32, 0, 3, ReadWrite>, i: u32, rgb: Vec3) {
    dst.store(i, rgb.x);
    dst.store(i + GREEN, rgb.y);
    dst.store(i + BLUE, rgb.z);
}

#[inline(always)]
fn wrap01(u: f32) -> f32 {
    let f = u - floor(u);
    if f >= 1.0 { 0.0 } else { f }
}
