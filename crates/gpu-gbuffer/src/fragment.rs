//! Fragment stage: one material record in, the five lighting targets and the
//! two temporal ones out.
//!
//! The encoded normal is the octahedral projection of the interpolated
//! world-space normal; the motion vector and the quantized previous depth come
//! from projecting the current and the previous world position through their
//! own matrices. A pixel without both projections on screen, or without a valid
//! previous position, keeps the `PREVIOUS_DEPTH_INVALID` marker — the temporal
//! resolve reads that as "no history".

use crate::layout::{
    ALBEDO_TARGET, BASE_COLOR_WORD, BASE_PARAMS_WORD, BLUE_LANE, COAT_PARAMS_WORD, Camera,
    DEPTH_ROUNDING_BIAS, DIRECTION, HANDEDNESS, HOMOGENEOUS, MAP_FACTORS_FIELD, MAT_PARAMS_TARGET,
    MATERIAL_ID_TARGET, MATERIAL_INDEX, MATERIAL_STRIDE, METALNESS_LANE, MOTION_TARGET,
    MOTION_VALID_THRESHOLD, MapFactors, NDC_TO_UV_HALF, NORMAL_TARGET, OCCLUSION_TARGET,
    OPACITY_LANE, PREVIOUS_DEPTH_INVALID, PREVIOUS_DEPTH_MAX, PREVIOUS_DEPTH_TARGET,
    PREVIOUS_WORLD_POSITION, ROUGHNESS_LANE, SAMPLER, SPECULAR_IOR_LANE, SPECULAR_PARAMS_WORD,
    UV_LOCATION, VEC2_LANES, VEC3_LANES, VEC4_LANES, W_LANE, WORLD_NORMAL, WORLD_POS_TARGET,
    WORLD_POSITION, WORLD_TANGENT, X_LANE, Y_LANE, Z_LANE, previous_view_lane, view_lane,
};
use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::Sampler;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::Texture2d;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::abs;
use ornis_gpu_shader::clamp;
use ornis_gpu_shader::cross_lane;
use ornis_gpu_shader::fragment_input_lane;
use ornis_gpu_shader::fragment_input_u32;
use ornis_gpu_shader::fragment_store_2_at;
use ornis_gpu_shader::fragment_store_at;
use ornis_gpu_shader::fragment_store_u32_at;
use ornis_gpu_shader::gpu_entry;
use ornis_gpu_shader::material_id::INDEX_MASK;
use ornis_gpu_shader::normalize_lane;
use ornis_gpu_shader::sign;
use ornis_gpu_shader::sqrt;

/// Lane `LANE` of the world-space position the vertex stage interpolated.
#[inline(always)]
fn world_lane<const LANE: u32>() -> f32 {
    fragment_input_lane::<{ WORLD_POSITION }, { VEC3_LANES }, LANE>()
}

/// Lane `LANE` of the previous-frame world position.
#[inline(always)]
fn previous_lane<const LANE: u32>() -> f32 {
    fragment_input_lane::<{ PREVIOUS_WORLD_POSITION }, { VEC4_LANES }, LANE>()
}

/// Fold one octahedral coordinate into `[-1, 1]` without a zero sign.
#[inline(always)]
fn fold(value: f32) -> f32 {
    let folded = sign(value);
    if folded == DIRECTION {
        HOMOGENEOUS
    } else {
        folded
    }
}

/// Decodes Z from RGB or reconstructs it for an explicit two-channel map.
#[inline(always)]
fn decode_normal_z(encoded_z: f32, sx: f32, sy: f32, format: f32) -> f32 {
    let rest = 1.0 - sx * sx - sy * sy;
    if format > DIRECTION {
        sqrt(if rest > DIRECTION { rest } else { DIRECTION })
    } else {
        encoded_z * 2.0 - 1.0
    }
}

/// G-buffer fragment stage: materials → albedo, normal, motion, previous depth.
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "fs_main")]`.
#[gpu_entry(fragment)]
pub fn fs_main(
    #[gpu(uniform, group = 0, binding = 0)] camera: Uniform<Camera>,
    #[gpu(storage_buffer, group = 0, binding = 2, read_only)] materials: Storage<f32>,
) {
    let packed_id = fragment_input_u32::<{ MATERIAL_INDEX }>();
    let material = packed_id & INDEX_MASK;
    let base = material * MATERIAL_STRIDE;
    let albedo_r = materials.load(base + BASE_COLOR_WORD + X_LANE as u32);
    let albedo_g = materials.load(base + BASE_COLOR_WORD + Y_LANE as u32);
    let albedo_b = materials.load(base + BASE_COLOR_WORD + BLUE_LANE);
    let opacity = materials.load(base + BASE_COLOR_WORD + OPACITY_LANE);
    let roughness = materials.load(base + SPECULAR_PARAMS_WORD + ROUGHNESS_LANE);
    let specular_ior = materials.load(base + SPECULAR_PARAMS_WORD + SPECULAR_IOR_LANE);
    let metalness = materials.load(base + BASE_PARAMS_WORD + METALNESS_LANE);
    let coat_weight = materials.load(base + COAT_PARAMS_WORD + X_LANE as u32);
    let normal_x = fragment_input_lane::<{ WORLD_NORMAL }, { VEC3_LANES }, { X_LANE as u32 }>();
    let normal_y = fragment_input_lane::<{ WORLD_NORMAL }, { VEC3_LANES }, { Y_LANE as u32 }>();
    let normal_z = fragment_input_lane::<{ WORLD_NORMAL }, { VEC3_LANES }, { Z_LANE as u32 }>();
    let world_x = world_lane::<{ X_LANE as u32 }>();
    let world_y = world_lane::<{ Y_LANE as u32 }>();
    let world_z = world_lane::<{ Z_LANE as u32 }>();
    let previous_x = previous_lane::<{ X_LANE as u32 }>();
    let previous_y = previous_lane::<{ Y_LANE as u32 }>();
    let previous_z = previous_lane::<{ Z_LANE as u32 }>();
    let clip_x = view_lane::<{ X_LANE }>(&camera, world_x, world_y, world_z, HOMOGENEOUS);
    let clip_y = view_lane::<{ Y_LANE }>(&camera, world_x, world_y, world_z, HOMOGENEOUS);
    let clip_w = view_lane::<{ W_LANE }>(&camera, world_x, world_y, world_z, HOMOGENEOUS);
    let previous_clip_x =
        previous_view_lane::<{ X_LANE }>(&camera, previous_x, previous_y, previous_z, HOMOGENEOUS);
    let previous_clip_y =
        previous_view_lane::<{ Y_LANE }>(&camera, previous_x, previous_y, previous_z, HOMOGENEOUS);
    let previous_clip_z =
        previous_view_lane::<{ Z_LANE }>(&camera, previous_x, previous_y, previous_z, HOMOGENEOUS);
    let previous_clip_w =
        previous_view_lane::<{ W_LANE }>(&camera, previous_x, previous_y, previous_z, HOMOGENEOUS);
    // Octahedral normal encoding: project onto the unit octahedron, then fold
    // the lower hemisphere onto it so two floats cover the whole sphere.
    let normal_scale = HOMOGENEOUS / (abs(normal_x) + abs(normal_y) + abs(normal_z));
    let octa_x = normal_x * normal_scale;
    let octa_y = normal_y * normal_scale;
    let mut encoded_x = octa_x;
    let mut encoded_y = octa_y;
    if normal_z < DIRECTION {
        encoded_x = (HOMOGENEOUS - abs(octa_y)) * fold(octa_x);
        encoded_y = (HOMOGENEOUS - abs(octa_x)) * fold(octa_y);
    }
    let mut motion_x = DIRECTION;
    let mut motion_y = DIRECTION;
    let mut previous_depth = PREVIOUS_DEPTH_INVALID;
    if clip_w > DIRECTION
        && previous_clip_w > DIRECTION
        && previous_lane::<{ W_LANE as u32 }>() > MOTION_VALID_THRESHOLD
    {
        let current_u = clip_x / clip_w * NDC_TO_UV_HALF + NDC_TO_UV_HALF;
        let current_v = NDC_TO_UV_HALF - clip_y / clip_w * NDC_TO_UV_HALF;
        let previous_u = previous_clip_x / previous_clip_w * NDC_TO_UV_HALF + NDC_TO_UV_HALF;
        let previous_v = NDC_TO_UV_HALF - previous_clip_y / previous_clip_w * NDC_TO_UV_HALF;
        motion_x = current_u - previous_u;
        motion_y = current_v - previous_v;
        let previous_ndc_z = previous_clip_z / previous_clip_w;
        previous_depth = (clamp(previous_ndc_z, DIRECTION, HOMOGENEOUS) * PREVIOUS_DEPTH_MAX
            + DEPTH_ROUNDING_BIAS) as u32;
    }
    fragment_store_at::<{ ALBEDO_TARGET }>(albedo_r, albedo_g, albedo_b, opacity);
    fragment_store_2_at::<{ NORMAL_TARGET }>(encoded_x, encoded_y);
    fragment_store_u32_at::<{ MATERIAL_ID_TARGET }>(packed_id);
    fragment_store_2_at::<{ WORLD_POS_TARGET }>(world_x, world_y);
    fragment_store_at::<{ MAT_PARAMS_TARGET }>(roughness, metalness, specular_ior, coat_weight);
    fragment_store_2_at::<{ MOTION_TARGET }>(motion_x, motion_y);
    fragment_store_u32_at::<{ PREVIOUS_DEPTH_TARGET }>(previous_depth);
}

/// Textured g-buffer: the same targets, with material maps folded in.
///
/// One draw binds base, metallic-roughness, emissive, normal and occlusion
/// textures plus one sampler. That stays under WebGPU's floor of
/// 16 sampled textures per stage; further materials are further draws rather
/// than a texture array, because array layers must share a size and glTF
/// images do not. An unbound normal uses scale `0`, which decodes a white
/// fallback to tangent-space `+Z` and leaves the geometric normal exact.
///
/// Location 7 is the occlusion factor in both lanes of an `Rg8Unorm` target.
/// Emissive map RGB is stored as linear factors in world-position XY and
/// material-params Z. The material's HDR emission colour and luminance remain
/// in the table. These lanes have different meanings in the legacy g-buffer.
/// The untextured entry is unchanged. This entry does not write motion.
// qual:allow(srp, max_parameters=8) reason: "one parameter per binding this entry declares"
#[gpu_entry(fragment)]
#[allow(clippy::too_many_arguments)]
pub fn fs_main_textured(
    #[gpu(storage_buffer, group = 0, binding = 2, read_only)] materials: Storage<f32>,
    #[gpu(texture_2d, group = 0, binding = 3)] base_color_tex: Texture2d,
    #[gpu(texture_2d, group = 0, binding = 4)] metallic_roughness_tex: Texture2d,
    #[gpu(texture_2d, group = 0, binding = 5)] emissive_tex: Texture2d,
    #[gpu(texture_2d, group = 0, binding = 6)] normal_tex: Texture2d,
    #[gpu(texture_2d, group = 0, binding = 7)] occlusion_tex: Texture2d,
    #[gpu(sampler, group = 0, binding = 8)] material_sampler: Sampler,
    #[gpu(uniform, group = 0, binding = 9)] map_factors: Uniform<MapFactors>,
) {
    let packed_id = fragment_input_u32::<{ MATERIAL_INDEX }>();
    let material = packed_id & INDEX_MASK;
    let base = material * MATERIAL_STRIDE;
    let u = fragment_input_lane::<{ UV_LOCATION }, { VEC2_LANES }, 0>();
    let v = fragment_input_lane::<{ UV_LOCATION }, { VEC2_LANES }, 1>();
    let base_r = base_color_tex.sample_auto_lane::<0, SAMPLER, 0>(material_sampler, u, v);
    let base_g = base_color_tex.sample_auto_lane::<0, SAMPLER, 1>(material_sampler, u, v);
    let base_b = base_color_tex.sample_auto_lane::<0, SAMPLER, 2>(material_sampler, u, v);
    let roughness_map =
        metallic_roughness_tex.sample_auto_lane::<0, SAMPLER, 1>(material_sampler, u, v);
    let metallic_map =
        metallic_roughness_tex.sample_auto_lane::<0, SAMPLER, 2>(material_sampler, u, v);
    let emission_r = emissive_tex.sample_auto_lane::<0, SAMPLER, 0>(material_sampler, u, v);
    let emission_g = emissive_tex.sample_auto_lane::<0, SAMPLER, 1>(material_sampler, u, v);
    let emission_b = emissive_tex.sample_auto_lane::<0, SAMPLER, 2>(material_sampler, u, v);
    let normal_x = normal_tex.sample_auto_lane::<0, SAMPLER, 0>(material_sampler, u, v);
    let normal_y = normal_tex.sample_auto_lane::<0, SAMPLER, 1>(material_sampler, u, v);
    let normal_z = normal_tex.sample_auto_lane::<0, SAMPLER, 2>(material_sampler, u, v);
    let occlusion_r = occlusion_tex.sample_auto_lane::<0, SAMPLER, 0>(material_sampler, u, v);
    let scale = map_factors.vec4_lane::<MAP_FACTORS_FIELD, { X_LANE }>();
    let strength = map_factors.vec4_lane::<MAP_FACTORS_FIELD, { Y_LANE }>();
    let format = map_factors.vec4_lane::<MAP_FACTORS_FIELD, { Z_LANE }>();
    let sx = (normal_x * 2.0 - 1.0) * scale;
    let sy = (normal_y * 2.0 - 1.0) * scale;
    let sz = decode_normal_z(normal_z, sx, sy, format);
    let ts_x = normalize_lane::<0>(sx, sy, sz);
    let ts_y = normalize_lane::<1>(sx, sy, sz);
    let ts_z = normalize_lane::<2>(sx, sy, sz);
    let in_nx = fragment_input_lane::<{ WORLD_NORMAL }, { VEC3_LANES }, 0>();
    let in_ny = fragment_input_lane::<{ WORLD_NORMAL }, { VEC3_LANES }, 1>();
    let in_nz = fragment_input_lane::<{ WORLD_NORMAL }, { VEC3_LANES }, 2>();
    let in_tx = fragment_input_lane::<{ WORLD_TANGENT }, { VEC3_LANES }, 0>();
    let in_ty = fragment_input_lane::<{ WORLD_TANGENT }, { VEC3_LANES }, 1>();
    let in_tz = fragment_input_lane::<{ WORLD_TANGENT }, { VEC3_LANES }, 2>();
    // Interpolation does not keep n and t unit, and an unnormalized cross
    // tilts the bitangent. Forward normalizes both before the same cross.
    let n_x = normalize_lane::<0>(in_nx, in_ny, in_nz);
    let n_y = normalize_lane::<1>(in_nx, in_ny, in_nz);
    let n_z = normalize_lane::<2>(in_nx, in_ny, in_nz);
    let t_x = normalize_lane::<0>(in_tx, in_ty, in_tz);
    let t_y = normalize_lane::<1>(in_tx, in_ty, in_tz);
    let t_z = normalize_lane::<2>(in_tx, in_ty, in_tz);
    let handed = fragment_input_lane::<{ HANDEDNESS }, { VEC2_LANES }, 0>();
    let b_x = cross_lane::<0>(n_x, n_y, n_z, t_x, t_y, t_z) * handed;
    let b_y = cross_lane::<1>(n_x, n_y, n_z, t_x, t_y, t_z) * handed;
    let b_z = cross_lane::<2>(n_x, n_y, n_z, t_x, t_y, t_z) * handed;
    // qual:allow(dry, fragment) reason: "the TBN multiply is the same three lanes as the forward entry; the two shaders cannot share a function"
    let world_nx = t_x * ts_x + b_x * ts_y + n_x * ts_z;
    let world_ny = t_y * ts_x + b_y * ts_y + n_y * ts_z;
    let world_nz = t_z * ts_x + b_z * ts_y + n_z * ts_z;
    let shade_x = normalize_lane::<0>(world_nx, world_ny, world_nz);
    let shade_y = normalize_lane::<1>(world_nx, world_ny, world_nz);
    let shade_z = normalize_lane::<2>(world_nx, world_ny, world_nz);
    let normal_scale = HOMOGENEOUS / (abs(shade_x) + abs(shade_y) + abs(shade_z));
    let octa_x = shade_x * normal_scale;
    let octa_y = shade_y * normal_scale;
    // qual:allow(dry, fragment) reason: "the octahedral fold matches the untextured entry; extracting it would change that entry's WGSL"
    let mut encoded_x = octa_x;
    let mut encoded_y = octa_y;
    if shade_z < DIRECTION {
        encoded_x = (HOMOGENEOUS - abs(octa_y)) * fold(octa_x);
        encoded_y = (HOMOGENEOUS - abs(octa_x)) * fold(octa_y);
    }
    let albedo_r = materials.load(base + BASE_COLOR_WORD + X_LANE as u32) * base_r;
    let albedo_g = materials.load(base + BASE_COLOR_WORD + Y_LANE as u32) * base_g;
    let albedo_b = materials.load(base + BASE_COLOR_WORD + BLUE_LANE) * base_b;
    let opacity = materials.load(base + BASE_COLOR_WORD + OPACITY_LANE);
    let roughness = materials.load(base + SPECULAR_PARAMS_WORD + ROUGHNESS_LANE) * roughness_map;
    let metalness = materials.load(base + BASE_PARAMS_WORD + METALNESS_LANE) * metallic_map;
    let coat_weight = materials.load(base + COAT_PARAMS_WORD + X_LANE as u32);
    let occlusion = HOMOGENEOUS + strength * (occlusion_r - HOMOGENEOUS);
    fragment_store_at::<{ ALBEDO_TARGET }>(albedo_r, albedo_g, albedo_b, opacity);
    fragment_store_2_at::<{ NORMAL_TARGET }>(encoded_x, encoded_y);
    fragment_store_u32_at::<{ MATERIAL_ID_TARGET }>(packed_id);
    fragment_store_2_at::<{ WORLD_POS_TARGET }>(emission_r, emission_g);
    fragment_store_at::<{ MAT_PARAMS_TARGET }>(roughness, metalness, emission_b, coat_weight);
    fragment_store_2_at::<{ OCCLUSION_TARGET }>(occlusion, occlusion);
}

/// Initialize the emissive factors of legacy pixels in an opt-in mixed frame.
/// The host pipeline masks the material-parameter write to the blue lane.
// qual:api — wasm export declared by `#[gpu_entry]`.
#[gpu_entry(fragment)]
pub fn fs_main_emissive_identity() {
    fragment_store_2_at::<{ WORLD_POS_TARGET }>(1.0, 1.0);
    fragment_store_at::<{ MAT_PARAMS_TARGET }>(1.0, 1.0, 1.0, 1.0);
}

#[cfg(test)]
mod tests {
    use super::decode_normal_z;

    #[test]
    fn normal_format_selects_rgb_or_reconstructed_z() {
        assert_eq!(decode_normal_z(0.0, 0.0, 0.0, 0.0), -1.0);
        assert_eq!(decode_normal_z(0.0, 0.0, 0.0, 1.0), 1.0);
        assert!((decode_normal_z(1.0, 0.6, 0.0, 1.0) - 0.8).abs() < 1e-6);
        assert_eq!(decode_normal_z(0.0, 2.0, 0.0, 1.0), 0.0);
        assert_eq!(decode_normal_z(1.0, 0.0, 0.0, 0.0), 1.0);
    }
}
