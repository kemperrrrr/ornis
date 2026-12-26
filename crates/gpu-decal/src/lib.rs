// qual:allow(srp, file_length=360) reason: "one kernel: the shared ABI, the camera reconstruction, the depth-normal helpers and the fragment"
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
//! One body serves both sample counts: it reads `@builtin(sample_index)`
//! (always 0 at 1x) and loads the depth of that sample, so the 4x artifact
//! shades every covered sample against its own surface instead of leaking
//! sample 0 across a silhouette. `--multisampled` only changes the declared
//! depth texture type.
//!
//! At 4x the pass needs `DownlevelFlags::MULTISAMPLED_SHADING` (per-sample
//! fragment invocations); a host on a downlevel backend keeps the frame at
//! 1x, where the same kernel reads the single sample.

#![no_std]
#![warn(missing_docs)]

use ornis_gpu_abi::decal::COLOR_ALPHA;
use ornis_gpu_abi::decal::COLOR_OFFSET;
use ornis_gpu_abi::decal::COS_EPS;
use ornis_gpu_abi::decal::DECAL_WORDS;
use ornis_gpu_abi::decal::EDGE_FADE;
use ornis_gpu_abi::decal::MASK_OFFSET;
use ornis_gpu_abi::decal::PARAM_CUTOFF;
use ornis_gpu_abi::decal::PARAM_METALLIC;
use ornis_gpu_abi::decal::PARAM_NORMAL_SCALE;
use ornis_gpu_abi::decal::PARAM_RECEIVER;
use ornis_gpu_abi::decal::PARAM_ROUGHNESS;
use ornis_gpu_abi::decal::PARAMS_OFFSET;
use ornis_gpu_abi::material_id::LAYER_SHIFT;
use ornis_gpu_openpbr::math::octahedral_encode;
use ornis_gpu_shader::DepthTexture2d;
use ornis_gpu_shader::GpuStruct;
use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::Sampler;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::TYPE_TAG_VEC4;
use ornis_gpu_shader::Texture2d;
use ornis_gpu_shader::Texture2dU32;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::Vec3;
use ornis_gpu_shader::cross_lane;
use ornis_gpu_shader::fragment_discard;
use ornis_gpu_shader::fragment_input_lane;
use ornis_gpu_shader::fragment_input_u32;
use ornis_gpu_shader::fragment_sample_index;
use ornis_gpu_shader::fragment_store_at;
use ornis_gpu_shader::gpu_entry;
use ornis_gpu_shader::instance_index;
use ornis_gpu_shader::normalize_lane;
use ornis_gpu_shader::smoothstep;
use ornis_gpu_shader::sqrt;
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
/// Octahedral normal attachment (`Rg16Float`).
const NORMAL_TARGET: u32 = 1;
/// Material parameters (roughness, metalness, emissive, coat).
const MAT_PARAMS_TARGET: u32 = 4;
/// Sampler binding of the decal material maps.
const DECAL_SAMPLER: u32 = 6;
/// Local `[-1, 1]` → footprint UV `[0, 1]`.
const LOCAL_TO_UV: f32 = 0.5;
/// Offset from a texel index to its centre.
const PIXEL_CENTER: f32 = 0.5;
/// Bit of `vertex_index` that selects the right column of the quad.
const COLUMN_BIT: u32 = 1;
/// Bit of `vertex_index` that selects the top row of the quad.
const ROW_BIT: u32 = 2;
/// Depth of the cleared buffer: no surface to project onto.
const CLEAR_DEPTH: f32 = 1.0;
/// `camera_pos.w` below this marks reverse-Z (`0` reverse, `1` standard).
const REVERSE_Z_W: f32 = 0.5;
/// Guard against a zero homogeneous divisor on background pixels.
const EPS: f32 = 1.0e-6;
/// Smallest squared length the surface-normal cross product normalizes.
///
/// The cross product of two pixel-sized world differences is tiny; the guard
/// keeps a degenerate (parallel or zero) pair at zero instead of `NaN`.
const MIN_NORMAL_LEN2: f32 = 1.0e-30;
/// First `vec4` column of `inv_view_proj` in the camera uniform.
const INV_VIEW_PROJ: usize = 4;
/// `CameraUniform` field of the transposed eye position.
const CAMERA_POS: usize = 8;
/// Lane of the homogeneous divisor in a `vec4`.
const W_LANE: usize = 3;
/// Words per matrix row (`vec4`).
const ROW_WORDS: u32 = 4;
/// First word of matrix row 1.
const ROW_1: u32 = ROW_WORDS;
/// First word of matrix row 2.
const ROW_2: u32 = ROW_WORDS * 2;
/// First word of matrix row 3.
const ROW_3: u32 = ROW_WORDS * 3;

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
// qual:allow(test_quality, untested) reason: "shader helper; it runs only on wasm32 and the artifact is the gate"
fn world_from_depth(camera: CameraUniform, u: f32, v: f32, depth: f32) -> Vec3 {
    let ndc_x = u * 2.0 - 1.0;
    let ndc_y = 1.0 - v * 2.0;
    let w = f32::max(inv_view_lane::<W_LANE>(camera, ndc_x, ndc_y, depth), EPS);
    Vec3::new(
        inv_view_lane::<0>(camera, ndc_x, ndc_y, depth) / w,
        inv_view_lane::<1>(camera, ndc_x, ndc_y, depth) / w,
        inv_view_lane::<2>(camera, ndc_x, ndc_y, depth) / w,
    )
}

/// Whether `first` is closer to `depth` than `second`.
#[inline(always)]
fn nearer(first: f32, second: f32, depth: f32) -> bool {
    f32::abs(first - depth) < f32::abs(second - depth)
}

/// Whether `depth` is the cleared far plane under the uploaded convention.
#[inline(always)]
fn is_background(camera: CameraUniform, depth: f32) -> bool {
    if camera.vec4_lane::<CAMERA_POS, W_LANE>() < REVERSE_Z_W {
        depth <= 0.0
    } else {
        depth >= CLEAR_DEPTH
    }
}

/// Whether `depth` belongs to a surface under the uploaded convention.
#[inline(always)]
fn is_surface(camera: CameraUniform, depth: f32) -> bool {
    !is_background(camera, depth)
}

/// Cross product of two world-space vectors.
#[inline(always)]
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    Vec3::new(
        cross_lane::<0>(a.x, a.y, a.z, b.x, b.y, b.z),
        cross_lane::<1>(a.x, a.y, a.z, b.x, b.y, b.z),
        cross_lane::<2>(a.x, a.y, a.z, b.x, b.y, b.z),
    )
}

/// Lane `LANE` of the unit surface normal.
///
/// No epsilon is added to one lane: a bias would tilt the normal toward world
/// +Z (the cross product is pixel-sized, so `1e-6` is a large fraction of it
/// at high resolution), and the cutoff would then drop or keep walls by
/// accident. A degenerate normal normalizes to zero instead.
#[inline(always)]
fn normal_lane<const LANE: u32>(normal: Vec3) -> f32 {
    let len2 = normal.x * normal.x + normal.y * normal.y + normal.z * normal.z;
    let inverse = if len2 > MIN_NORMAL_LEN2 {
        1.0 / sqrt(len2)
    } else {
        0.0
    };
    let lane = if LANE == 0 {
        normal.x
    } else if LANE == 1 {
        normal.y
    } else {
        normal.z
    };
    lane * inverse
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
/// One invocation per covered sample: `@builtin(sample_index)` picks the
/// depth sample read, so at 4x each sample of an edge pixel is tested
/// against its own surface (at 1x the index is always 0 and the load reads
/// the single sample). At 4x the fragment runs once per covered sample
/// inside the scissor rectangle, which bounds it to the decal's screen
/// footprint. The normal from depth differences is noisy on curved
/// surfaces until the normal layer is read (follow-up of #168). The
/// invocation is discarded as soon as the point is outside the box, on the
/// background, past the normal cutoff or fully transparent, so the normal
/// reconstruction and the material reads only run for pixels the decal can
/// paint.
#[gpu_entry(fragment)]
// qual:allow(complexity, magic_numbers) reason: "word offsets of the packed DecalInstance layout (mat4, color, params)"
// qual:allow(complexity, max_function_lines=239) reason: "one fragment: reconstruct the surface, project it into the decal, build the tangent frame and blend three layers"
// qual:allow(complexity, max_cognitive=22) reason: "one fragment: the box test, the 3-tap normal, the tangent frame and the three layer writes are sequential decisions"
// qual:allow(srp, max_parameters=8) reason: "one parameter per binding: depth, camera, storage, the three material maps, the sampler and the material id"
#[allow(clippy::too_many_arguments)]
pub fn fs_main(
    #[gpu(depth_texture_2d, group = 0, binding = 0)] depth_tex: DepthTexture2d,
    #[gpu(uniform, group = 0, binding = 1)] camera: Uniform<Camera>,
    #[gpu(storage_buffer, group = 0, binding = 2, read_only)] decals: Storage<f32>,
    #[gpu(texture_2d, group = 0, binding = 3)] base_color_tex: Texture2d,
    #[gpu(texture_2d, group = 0, binding = 4)] metallic_roughness_tex: Texture2d,
    #[gpu(texture_2d, group = 0, binding = 5)] normal_tex: Texture2d,
    #[gpu(sampler, group = 0, binding = 6)] material_sampler: Sampler,
    #[gpu(texture_2d_u32, group = 0, binding = 7)] material_id_tex: Texture2dU32,
) {
    let u = fragment_input_lane::<{ UV_LOCATION }, 2, 0>();
    let v = fragment_input_lane::<{ UV_LOCATION }, 2, 1>();
    let decal = fragment_input_u32::<{ DECAL_LOCATION }>();
    let sample = fragment_sample_index();
    let width = depth_tex.width() as u32;
    let height = depth_tex.height() as u32;
    let xi = f32::min(u * width as f32, width as f32 - 1.0) as u32;
    let yi = f32::min(v * height as f32, height as f32 - 1.0) as u32;
    let depth = depth_tex.load_at_sample(xi, yi, sample);
    let on_surface = if is_surface(camera, depth) { 1.0 } else { 0.0 };
    // Pixel-centre UV for every reconstructed point: the neighbour taps below
    // are pixel centres too, so the tangents do not mix a sample position with
    // centre positions (a per-sample invocation may shade a sample off the
    // centre).
    let world = world_from_depth(
        camera,
        (xi as f32 + PIXEL_CENTER) / width as f32,
        (yi as f32 + PIXEL_CENTER) / height as f32,
        depth,
    );

    let base = decal * DECAL_WORDS;
    let m0 = decals.load(base);
    let m1 = decals.load(base + 1);
    let m2 = decals.load(base + 2);
    let m4 = decals.load(base + ROW_1);
    let m5 = decals.load(base + ROW_1 + 1);
    let m6 = decals.load(base + ROW_1 + 2);
    let m8 = decals.load(base + ROW_2);
    let m9 = decals.load(base + ROW_2 + 1);
    let m10 = decals.load(base + ROW_2 + 2);
    let m12 = decals.load(base + ROW_3);
    let m13 = decals.load(base + ROW_3 + 1);
    let m14 = decals.load(base + ROW_3 + 2);
    let local_x = m0 * world.x + m4 * world.y + m8 * world.z + m12;
    let local_y = m1 * world.x + m5 * world.y + m9 * world.z + m13;
    let local_z = m2 * world.x + m6 * world.y + m10 * world.z + m14;
    let extent = f32::max(
        f32::max(f32::abs(local_x), f32::abs(local_y)),
        f32::abs(local_z),
    );
    let inside = if extent <= 1.0 { 1.0 } else { 0.0 };
    // Outside the box or on the background there is nothing to blend. A
    // discard alone only demotes the invocation (the rest would still run as
    // a helper lane), so the return is what actually skips the work.
    if inside * on_surface == 0.0 {
        fragment_discard();
        return;
    }

    // Receiver mask: the object's layer rides in the high bits of the g-buffer
    // material id, and the decal paints only the layers its mask names.
    let packed_id = material_id_tex.load_at_sample(xi, yi, sample);
    let layer = packed_id >> LAYER_SHIFT;
    let receiver_mask = decals.load(base + MASK_OFFSET + PARAM_RECEIVER) as u32;
    if ((1 << layer) & receiver_mask) == 0 {
        fragment_discard();
        return;
    }

    // Neighbouring depths give the surface normal without sampling the
    // normal layer this pass writes. Per axis, take the side with the
    // smaller depth jump and ignore a neighbour on the clear plane: on a
    // silhouette the background would otherwise tilt the normal.
    let left_x = f32::max(xi as f32 - 1.0, 0.0) as u32;
    let right_x = f32::min(xi as f32 + 1.0, width as f32 - 1.0) as u32;
    let depth_left = depth_tex.load_at_sample(left_x, yi, sample);
    let depth_right = depth_tex.load_at_sample(right_x, yi, sample);
    let left_surface = is_surface(camera, depth_left);
    let right_surface = is_surface(camera, depth_right);
    let prefer_left = nearer(depth_left, depth_right, depth);
    // A real surface beats the clear plane; between two surfaces take the
    // smaller depth jump.
    let use_left = if left_surface {
        if right_surface { prefer_left } else { true }
    } else {
        false
    };
    let neighbour_x = if use_left { left_x } else { right_x };
    let neighbour_depth_x = if use_left { depth_left } else { depth_right };
    let keep_x = if is_surface(camera, neighbour_depth_x) {
        1.0
    } else {
        0.0
    };
    let up_y = f32::max(yi as f32 - 1.0, 0.0) as u32;
    let down_y = f32::min(yi as f32 + 1.0, height as f32 - 1.0) as u32;
    let depth_up = depth_tex.load_at_sample(xi, up_y, sample);
    let depth_down = depth_tex.load_at_sample(xi, down_y, sample);
    let up_surface = is_surface(camera, depth_up);
    let down_surface = is_surface(camera, depth_down);
    let prefer_up = nearer(depth_up, depth_down, depth);
    let use_up = if up_surface {
        if down_surface { prefer_up } else { true }
    } else {
        false
    };
    let neighbour_y = if use_up { up_y } else { down_y };
    let neighbour_depth_y = if use_up { depth_up } else { depth_down };
    let keep_y = if is_surface(camera, neighbour_depth_y) {
        1.0
    } else {
        0.0
    };
    let right = world_from_depth(
        camera,
        (neighbour_x as f32 + PIXEL_CENTER) / width as f32,
        v,
        neighbour_depth_x,
    );
    let down = world_from_depth(
        camera,
        u,
        (neighbour_y as f32 + PIXEL_CENTER) / height as f32,
        neighbour_depth_y,
    );
    let tangent_x = (right.x - world.x) * keep_x;
    let tangent_y = (right.y - world.y) * keep_x;
    let tangent_z = (right.z - world.z) * keep_x;
    let bitangent_x = (down.x - world.x) * keep_y;
    let bitangent_y = (down.y - world.y) * keep_y;
    let bitangent_z = (down.z - world.z) * keep_y;
    let normal = cross(
        Vec3::new(tangent_x, tangent_y, tangent_z),
        Vec3::new(bitangent_x, bitangent_y, bitangent_z),
    );
    let normal_len2 = normal.x * normal.x + normal.y * normal.y + normal.z * normal.z;
    let surface_x = normal_lane::<0>(normal);
    let surface_y = normal_lane::<1>(normal);
    let surface_z = normal_lane::<2>(normal);

    let axis_x = normalize_lane::<0>(m2, m6, m10);
    let axis_y = normalize_lane::<1>(m2, m6, m10);
    let axis_z = normalize_lane::<2>(m2, m6, m10);
    let alignment = f32::abs(axis_x * surface_x + axis_y * surface_y + axis_z * surface_z);
    let cutoff = decals.load(base + PARAMS_OFFSET + PARAM_CUTOFF);
    let facing = if normal_len2 > MIN_NORMAL_LEN2 {
        if alignment + COS_EPS >= cutoff {
            1.0
        } else {
            0.0
        }
    } else {
        // Both neighbours are background: there is no surface to judge the
        // angle by, so keep the decal instead of punching a hole in thin
        // geometry.
        1.0
    };
    let fade = smoothstep(0.0, EDGE_FADE, 1.0 - extent);
    // Image rows run top-down (`v = 0` is the first row) and the decal's +Y is
    // up, so `v` is flipped: the top of the image lands on the decal's +Y.
    let uv_x = local_x * LOCAL_TO_UV + LOCAL_TO_UV;
    let uv_y = LOCAL_TO_UV - local_y * LOCAL_TO_UV;
    let base_alpha =
        base_color_tex.sample_lane::<0, DECAL_SAMPLER, 3>(material_sampler, uv_x, uv_y);
    let raw_alpha = decals.load(base + COLOR_OFFSET + COLOR_ALPHA)
        * base_alpha
        * fade
        * inside
        * facing
        * on_surface;
    // The material-params and normal targets are float textures: the blend
    // factor has to be in range here, the targets do not clamp it (the host
    // already drops non-finite instances).
    let alpha = raw_alpha.clamp(0.0, 1.0);
    if alpha == 0.0 {
        fragment_discard();
        return;
    }

    // Tangent frame of the box (rows of the inverse model), orthonormalized
    // against the surface normal, so the normal map is decal-relative.
    let raw_t_x = normalize_lane::<0>(m0, m4, m8);
    let raw_t_y = normalize_lane::<1>(m0, m4, m8);
    let raw_t_z = normalize_lane::<2>(m0, m4, m8);
    let along = surface_x * raw_t_x + surface_y * raw_t_y + surface_z * raw_t_z;
    let t_x = raw_t_x - surface_x * along;
    let t_y = raw_t_y - surface_y * along;
    let t_z = raw_t_z - surface_z * along;
    let t_len2 = t_x * t_x + t_y * t_y + t_z * t_z;
    let t_inverse = if t_len2 > MIN_NORMAL_LEN2 {
        1.0 / sqrt(t_len2)
    } else {
        0.0
    };
    let t_x = t_x * t_inverse;
    let t_y = t_y * t_inverse;
    let t_z = t_z * t_inverse;
    let bitangent = cross(
        Vec3::new(surface_x, surface_y, surface_z),
        Vec3::new(t_x, t_y, t_z),
    );
    let b_x = bitangent.x;
    let b_y = bitangent.y;
    let b_z = bitangent.z;
    let normal_map_x = normal_tex.sample_lane::<0, DECAL_SAMPLER, 0>(material_sampler, uv_x, uv_y);
    let normal_map_y = normal_tex.sample_lane::<0, DECAL_SAMPLER, 1>(material_sampler, uv_x, uv_y);
    let normal_scale = decals.load(base + PARAMS_OFFSET + PARAM_NORMAL_SCALE);
    let tangent_normal_x = (normal_map_x * 2.0 - 1.0) * normal_scale;
    let tangent_normal_y = (normal_map_y * 2.0 - 1.0) * normal_scale;
    let tangent_normal_z = sqrt(f32::max(
        1.0 - tangent_normal_x * tangent_normal_x - tangent_normal_y * tangent_normal_y,
        0.0,
    ));
    let shaded = Vec3::new(
        t_x * tangent_normal_x + b_x * tangent_normal_y + surface_x * tangent_normal_z,
        t_y * tangent_normal_x + b_y * tangent_normal_y + surface_y * tangent_normal_z,
        t_z * tangent_normal_x + b_z * tangent_normal_y + surface_z * tangent_normal_z,
    );
    let (encoded_x, encoded_y) = octahedral_encode(shaded);

    let base_r = base_color_tex.sample_lane::<0, DECAL_SAMPLER, 0>(material_sampler, uv_x, uv_y);
    let base_g = base_color_tex.sample_lane::<0, DECAL_SAMPLER, 1>(material_sampler, uv_x, uv_y);
    let base_b = base_color_tex.sample_lane::<0, DECAL_SAMPLER, 2>(material_sampler, uv_x, uv_y);
    let roughness_map =
        metallic_roughness_tex.sample_lane::<0, DECAL_SAMPLER, 1>(material_sampler, uv_x, uv_y);
    let metallic_map =
        metallic_roughness_tex.sample_lane::<0, DECAL_SAMPLER, 2>(material_sampler, uv_x, uv_y);
    let red = decals.load(base + COLOR_OFFSET) * base_r;
    let green = decals.load(base + COLOR_OFFSET + 1) * base_g;
    let blue = decals.load(base + COLOR_OFFSET + 2) * base_b;
    let roughness =
        (decals.load(base + PARAMS_OFFSET + PARAM_ROUGHNESS) * roughness_map).clamp(0.0, 1.0);
    let metallic =
        (decals.load(base + PARAMS_OFFSET + PARAM_METALLIC) * metallic_map).clamp(0.0, 1.0);
    // The albedo alpha (opacity) and the material-params z/w (emissive,
    // coat) are not this pass's: the pipeline masks them out.
    fragment_store_at::<{ ALBEDO_TARGET }>(red, green, blue, alpha);
    // The blend factor for material params and the normal is this
    // attachment's alpha, even though the write masks keep only RG: w must
    // carry the mask.
    fragment_store_at::<{ MAT_PARAMS_TARGET }>(roughness, metallic, 0.0, alpha);
    // The normal layer is only written when a normal map actually perturbs it:
    // without one, the reconstructed normal is noisier than the g-buffer's
    // vertex normal, so the blend must leave the layer untouched (alpha 0).
    let normal_alpha = if normal_scale > 0.0 { alpha } else { 0.0 };
    fragment_store_at::<{ NORMAL_TARGET }>(encoded_x, encoded_y, 0.0, normal_alpha);
}
