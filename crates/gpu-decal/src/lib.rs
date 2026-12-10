//! Deferred decal kernel for the stable Rust → LLVM IR → WGSL path.
//!
//! One instanced fullscreen quad per decal: the fragment reconstructs the
//! world position from depth, maps it into the decal's box and paints the
//! albedo and material-parameter g-buffer layers. The hardware blend
//! composites decals in instance order, so the shader never loops.
//!
//! The surface normal comes from neighbouring depth samples (the normal
//! layer is a colour attachment of this pass and cannot be sampled at the
//! same time); its angle to the box axis is the normal cutoff.
//!
//! At 4x the kernel reads sample 0 of the multisampled depth, like the SSAO
//! kernel: the declared texture types change, the body does not.

#![no_std]
#![warn(missing_docs)]

use ornis_gpu_shader::DepthTexture2d;
use ornis_gpu_shader::GpuStruct;
use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::TYPE_TAG_VEC4;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::Vec3;
use ornis_gpu_shader::cross_lane;
use ornis_gpu_shader::fragment_input_lane;
use ornis_gpu_shader::fragment_input_u32;
use ornis_gpu_shader::fragment_store_at;
use ornis_gpu_shader::gpu_entry;
use ornis_gpu_shader::instance_index;
use ornis_gpu_shader::normalize_lane;
use ornis_gpu_shader::smoothstep;
use ornis_gpu_shader::vertex_index;
use ornis_gpu_shader::vertex_position;
use ornis_gpu_shader::vertex_store_2;
use ornis_gpu_shader::vertex_store_u32;

/// Host camera uniform: thirteen `vec4` columns (`view_proj`,
/// `inv_view_proj`, `camera_pos`, `previous_view_proj`).
pub struct Camera;

impl GpuStruct for Camera {
    /// The camera uniform is struct 0.
    const ID: u32 = 0;
    /// Four matrices plus the eye position, all `vec4` columns.
    const FIELD_TAGS: &'static [u8] = &[TYPE_TAG_VEC4; 13];
}

/// Fragment interface location of the quad UV.
const UV_LOCATION: u32 = 0;
/// Fragment interface location of the decal instance index (flat `u32`).
const DECAL_LOCATION: u32 = 1;
/// Albedo colour attachment.
const ALBEDO_TARGET: u32 = 0;
/// Material parameters (roughness, metalness, emissive, coat).
const MAT_PARAMS_TARGET: u32 = 4;
/// `f32` words of one decal: `mat4` inverse model, `vec4` colour, `vec4` params.
pub const DECAL_WORDS: u32 = 24;
/// Bit of `vertex_index` that selects the right column of the quad.
const COLUMN_BIT: u32 = 1;
/// Bit of `vertex_index` that selects the top row of the quad.
const ROW_BIT: u32 = 2;
/// Depth of the cleared buffer: no surface to project onto.
const CLEAR_DEPTH: f32 = 1.0;
/// Guard against a zero homogeneous divisor on background pixels.
const EPS: f32 = 1.0e-6;
/// Width of the mask fade at the box walls, in local `[-1, 1]` units.
const EDGE_FADE: f32 = 0.15;
/// First `vec4` column of `inv_view_proj` in the camera uniform.
const INV_VIEW_PROJ: usize = 4;

type CameraUniform = Uniform<Camera, 0, 1>;

/// Lane `LANE` of `inv_view_proj · (x, y, z, 1)`.
#[inline(always)]
// qual:allow(complexity, magic_numbers) reason: "inv_view_proj is Camera fields 4..7; the indices are the host layout"
fn inv_view_lane<const LANE: usize>(camera: CameraUniform, x: f32, y: f32, z: f32) -> f32 {
    camera.vec4_lane::<{ INV_VIEW_PROJ }, LANE>() * x
        + camera.vec4_lane::<{ INV_VIEW_PROJ + 1 }, LANE>() * y
        + camera.vec4_lane::<{ INV_VIEW_PROJ + 2 }, LANE>() * z
        + camera.vec4_lane::<{ INV_VIEW_PROJ + 3 }, LANE>()
}

/// World position of the texel at `uv` with hardware `depth`.
#[inline(always)]
// qual:allow(complexity, magic_numbers) reason: "NDC remap of a depth sample, matching the lighting reconstruction"
// qual:allow(test_quality, untested) reason: "shader helper; it runs only on wasm32 and the artifact is the gate"
fn world_from_depth(camera: CameraUniform, u: f32, v: f32, depth: f32) -> Vec3 {
    let ndc_x = u * 2.0 - 1.0;
    let ndc_y = 1.0 - v * 2.0;
    let w = f32::max(inv_view_lane::<3>(camera, ndc_x, ndc_y, depth), EPS);
    Vec3::new(
        inv_view_lane::<0>(camera, ndc_x, ndc_y, depth) / w,
        inv_view_lane::<1>(camera, ndc_x, ndc_y, depth) / w,
        inv_view_lane::<2>(camera, ndc_x, ndc_y, depth) / w,
    )
}

/// Vertex stage: the fullscreen quad plus the decal instance index.
///
/// The instance index is a flat `u32` at the decal-location interface; the
/// pipeline draws one instance per decal.
#[gpu_entry(vertex)]
pub fn vs_main() {
    let index = vertex_index();
    let right = index & COLUMN_BIT != 0;
    let top = index & ROW_BIT != 0;
    vertex_position(
        if right { 1.0 } else { -1.0 },
        if top { 1.0 } else { -1.0 },
        0.0,
        1.0,
    );
    vertex_store_2::<{ UV_LOCATION }>(if right { 1.0 } else { 0.0 }, if top { 0.0 } else { 1.0 });
    vertex_store_u32::<{ DECAL_LOCATION }>(instance_index());
}

/// Fragment stage: project the depth surface into one decal and paint it.
///
/// Every pixel of the instance writes, but the mask is `0` outside the box,
/// past the normal cutoff, on the background or for a transparent decal, so
/// the blend leaves those pixels bit-identical.
#[gpu_entry(fragment)]
// qual:allow(complexity, magic_numbers) reason: "word offsets of the packed DecalInstance layout (mat4, color, params)"
// qual:allow(complexity, max_function_lines=105) reason: "one fragment: reconstruct the surface, project it into the decal and blend"
pub fn fs_main(
    #[gpu(depth_texture_2d, group = 0, binding = 0)] depth_tex: DepthTexture2d,
    #[gpu(uniform, group = 0, binding = 1)] camera: Uniform<Camera>,
    #[gpu(storage_buffer, group = 0, binding = 2, read_only)] decals: Storage<f32>,
) {
    let u = fragment_input_lane::<{ UV_LOCATION }, 2, 0>();
    let v = fragment_input_lane::<{ UV_LOCATION }, 2, 1>();
    let decal = fragment_input_u32::<{ DECAL_LOCATION }>();
    let width = depth_tex.width() as u32;
    let height = depth_tex.height() as u32;
    let xi = (u * width as f32) as u32;
    let yi = (v * height as f32) as u32;
    let depth = depth_tex.load(xi, yi);
    let on_surface = if depth < CLEAR_DEPTH { 1.0 } else { 0.0 };
    let world = world_from_depth(camera, u, v, depth);

    // Neighbouring depths give the surface normal without sampling the
    // normal layer this pass writes.
    let right_x = if xi + 1 < width { xi + 1 } else { width - 1 };
    let down_y = if yi + 1 < height { yi + 1 } else { height - 1 };
    let right = world_from_depth(
        camera,
        (right_x as f32 + 0.5) / width as f32,
        v,
        depth_tex.load(right_x, yi),
    );
    let down = world_from_depth(
        camera,
        u,
        (down_y as f32 + 0.5) / height as f32,
        depth_tex.load(xi, down_y),
    );
    let tangent_x = right.x - world.x;
    let tangent_y = right.y - world.y;
    let tangent_z = right.z - world.z;
    let bitangent_x = down.x - world.x;
    let bitangent_y = down.y - world.y;
    let bitangent_z = down.z - world.z;
    let normal_x = cross_lane::<0>(
        tangent_x,
        tangent_y,
        tangent_z,
        bitangent_x,
        bitangent_y,
        bitangent_z,
    );
    let normal_y = cross_lane::<1>(
        tangent_x,
        tangent_y,
        tangent_z,
        bitangent_x,
        bitangent_y,
        bitangent_z,
    );
    let normal_z = cross_lane::<2>(
        tangent_x,
        tangent_y,
        tangent_z,
        bitangent_x,
        bitangent_y,
        bitangent_z,
    ) + EPS;
    let surface_x = normalize_lane::<0>(normal_x, normal_y, normal_z);
    let surface_y = normalize_lane::<1>(normal_x, normal_y, normal_z);
    let surface_z = normalize_lane::<2>(normal_x, normal_y, normal_z);

    let base = decal * DECAL_WORDS;
    let m0 = decals.load(base);
    let m1 = decals.load(base + 1);
    let m2 = decals.load(base + 2);
    let m4 = decals.load(base + 4);
    let m5 = decals.load(base + 5);
    let m6 = decals.load(base + 6);
    let m8 = decals.load(base + 8);
    let m9 = decals.load(base + 9);
    let m10 = decals.load(base + 10);
    let m12 = decals.load(base + 12);
    let m13 = decals.load(base + 13);
    let m14 = decals.load(base + 14);
    let local_x = m0 * world.x + m4 * world.y + m8 * world.z + m12;
    let local_y = m1 * world.x + m5 * world.y + m9 * world.z + m13;
    let local_z = m2 * world.x + m6 * world.y + m10 * world.z + m14;
    let extent = f32::max(
        f32::max(f32::abs(local_x), f32::abs(local_y)),
        f32::abs(local_z),
    );
    let inside = if extent <= 1.0 { 1.0 } else { 0.0 };
    let axis_x = normalize_lane::<0>(m2, m6, m10);
    let axis_y = normalize_lane::<1>(m2, m6, m10);
    let axis_z = normalize_lane::<2>(m2, m6, m10);
    let alignment = f32::abs(axis_x * surface_x + axis_y * surface_y + axis_z * surface_z);
    let cutoff = decals.load(base + 22);
    let facing = if alignment >= cutoff { 1.0 } else { 0.0 };
    let fade = smoothstep(0.0, EDGE_FADE, 1.0 - extent);
    let alpha = decals.load(base + 19) * fade * inside * facing * on_surface;

    let red = decals.load(base + 16);
    let green = decals.load(base + 17);
    let blue = decals.load(base + 18);
    let roughness = decals.load(base + 20);
    let metallic = decals.load(base + 21);
    // The albedo alpha (opacity) and the material-params z/w (emissive,
    // coat) are not this pass's: the pipeline masks them out.
    fragment_store_at::<{ ALBEDO_TARGET }>(red, green, blue, alpha);
    // The blend factor for material params is this attachment's alpha, even
    // though the write mask keeps only RG: w must carry the mask.
    fragment_store_at::<{ MAT_PARAMS_TARGET }>(roughness, metallic, 0.0, alpha);
}
