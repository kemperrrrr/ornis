//! The integration: the view ray through the froxel volume.
//!
//! The pass walks the volume along the view ray: every slice of the tile the
//! pixel falls into contributes its density and its sun visibility. Inside
//! the grid the froxel replaces the analytic fog; past the far edge of the
//! grid the analytic fog continues, and the last slices fade into it so the
//! two meet without a seam.

use ornis_gpu_froxel_grid::FroxelParams;
use ornis_gpu_froxel_grid::fog as profile;
use ornis_gpu_froxel_grid::grid;
use ornis_gpu_froxel_grid::ray;
use ornis_gpu_shader::{
    DepthTexture2d, Sampler, Texture2d, Texture3d, Uniform, dot3, exp, fragment_input_lane,
    fragment_store_at, length3,
};

use crate::hdr_mix;
use crate::math::{
    ANISOTROPY_LANE, BASE_HEIGHT_LANE, BloomParams, Camera, DENSITY_LANE, FALLOFF_LANE, FOG_PARAMS,
    FogParams, HEIGHT_PARAMS, INSCATTER_LANE, SUN_COLOR, SUN_DIR, height_optical_depth,
    henyey_greenstein, ray_inputs,
};
use ornis_gpu_shader::gpu_entry;

/// The shortest ray the fog is applied to.
const MIN_RAY_DIST: f32 = 1.0e-5;

/// Field of the parameter block with the tile count along x.
const TILES_X: usize = 0;
/// Field of the parameter block with the tile count along y.
const TILES_Y: usize = 1;

/// The height-fog density at a world height.
///
/// The same falloff the analytic fog uses, so the froxel density and the
/// analytic density agree where the two meet.
#[inline(always)]
fn fog_density<const G: u32, const B: u32>(fog: &Uniform<FogParams, G, B>, height: f32) -> f32 {
    let density = fog.vec4_lane::<FOG_PARAMS, DENSITY_LANE>();
    let falloff = fog.vec4_lane::<HEIGHT_PARAMS, FALLOFF_LANE>();
    let base = fog.vec4_lane::<HEIGHT_PARAMS, BASE_HEIGHT_LANE>();
    profile::fog_density(density, falloff, base, height)
}

/// The optical depth of the analytic fog between the camera and a point.
#[inline(always)]
fn analytic_depth<const G: u32, const B: u32>(
    fog: &Uniform<FogParams, G, B>,
    cam_y: f32,
    world_y: f32,
    dist: f32,
) -> f32 {
    height_optical_depth(
        cam_y,
        world_y,
        dist,
        fog.vec4_lane::<FOG_PARAMS, DENSITY_LANE>(),
        fog.vec4_lane::<HEIGHT_PARAMS, FALLOFF_LANE>(),
        fog.vec4_lane::<HEIGHT_PARAMS, BASE_HEIGHT_LANE>(),
    )
}

/// The HDR fog pre-pass with a froxel volume: the same mix and the same
/// analytic fog, with the froxel volume taking over inside the grid.
// qual:allow(complexity, max_function_lines=109) reason: "one fragment stage: the three-layer mix, the view-ray reconstruction, the volume walk and the analytic tail, in the shader's order"
// qual:allow(srp, max_parameters=10) reason: "one parameter per shader binding; `#[gpu_entry]` strips the zero-sized resources, so the compiled entry is `fs_main_froxel_integrate()`"
#[allow(clippy::too_many_arguments)]
#[gpu_entry(fragment)]
pub fn fs_main_froxel_integrate(
    #[gpu(texture_2d, group = 0, binding = 0)] deferred_tex: Texture2d,
    #[gpu(sampler, group = 0, binding = 1)] fog_sampler: Sampler,
    #[gpu(depth_texture_2d, group = 0, binding = 2)] depth_tex: DepthTexture2d,
    #[gpu(uniform, group = 0, binding = 3)] camera: Uniform<Camera>,
    #[gpu(uniform, group = 0, binding = 4)] fog_params: Uniform<FogParams>,
    #[gpu(texture_2d, group = 0, binding = 5)] forward_tex: Texture2d,
    #[gpu(texture_2d, group = 0, binding = 6)] bloom_tex: Texture2d,
    #[gpu(uniform, group = 0, binding = 7)] bloom_params: Uniform<BloomParams>,
    #[gpu(texture_3d, group = 0, binding = 8)] volume: Texture3d,
    #[gpu(uniform, group = 0, binding = 9)] params: Uniform<FroxelParams>,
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
    let tiles_x = params.field_u32::<TILES_X>();
    let tiles_y = params.field_u32::<TILES_Y>();
    if tiles_x == 0 || tiles_y == 0 {
        fragment_store_at::<0>(hdr_r, hdr_g, hdr_b, 1.0);
        return;
    }
    // The scene point behind the pixel.
    let (sample_z, ndc_x, ndc_y) = ray_inputs(u, v, &depth_tex, &camera);
    let (world, scene_depth) = ray::unproject(&camera, ndc_x, ndc_y, sample_z);
    let eye = ray::camera_position(&camera);
    let dx = world.x - eye.x;
    let dy = world.y - eye.y;
    let dz = world.z - eye.z;
    let dist = length3(dx, dy, dz);
    if dist < MIN_RAY_DIST {
        fragment_store_at::<0>(hdr_r, hdr_g, hdr_b, 1.0);
        return;
    }
    // The view depth grows along the ray at this rate per metre.
    let slope = scene_depth / dist;
    let raw_x = (u * tiles_x as f32) as u32;
    let raw_y = (v * tiles_y as f32) as u32;
    let tile_x = if raw_x >= tiles_x { tiles_x - 1 } else { raw_x };
    let tile_y = if raw_y >= tiles_y { tiles_y - 1 } else { raw_y };
    // The walk through the volume: the optical depth of the froxels and the
    // sun visibility they carry, weighted by the length of the ray inside
    // each slice.
    let mut tau = 0.0;
    let mut sun = 0.0;
    let mut slice = 0u32;
    while slice < grid::FROXEL_SLICES && grid::slice_near(slice) < scene_depth {
        let far = grid::slice_far(slice);
        let reach = if far < scene_depth { far } else { scene_depth };
        let segment = (reach - grid::slice_near(slice)) / slope;
        let mut density = volume.load::<0>(tile_x, tile_y, slice);
        let mut visibility = volume.load::<1>(tile_x, tile_y, slice);
        // The band at the far edge of the grid: the froxel fades into the
        // analytic fog, so the shadows it carries do not stop at the edge.
        let weight = grid::band_weight(far);
        if weight < 1.0 {
            let height = eye.y + dy * (grid::slice_depth(slice) / scene_depth);
            let analytic = fog_density(&fog_params, height);
            density = weight * density + (1.0 - weight) * analytic;
            visibility = weight * visibility + (1.0 - weight);
        }
        tau += density * segment;
        sun += visibility * density * segment;
        slice += 1;
    }
    // Past the far edge of the grid the analytic fog continues.
    let mut beyond = 0.0;
    if scene_depth > grid::FROXEL_DEPTH_FAR {
        let along = grid::FROXEL_DEPTH_FAR / scene_depth;
        let total = analytic_depth(&fog_params, eye.y, world.y, dist);
        let inside = analytic_depth(&fog_params, eye.y, eye.y + dy * along, dist * along);
        beyond = total - inside;
        if beyond < 0.0 {
            beyond = 0.0;
        }
    }
    let optical_depth = tau + beyond;
    let factor = 1.0 - exp(0.0 - optical_depth);
    // The sun inscattering: the phase of the view ray against the sun, and
    // the visibility the sun had along the path.
    let inv_dist = 1.0 / dist;
    let cos_theta = dot3(
        dx * inv_dist,
        dy * inv_dist,
        dz * inv_dist,
        fog_params.vec4_lane::<SUN_DIR, { ray::X_LANE }>(),
        fog_params.vec4_lane::<SUN_DIR, { ray::Y_LANE }>(),
        fog_params.vec4_lane::<SUN_DIR, { ray::Z_LANE }>(),
    );
    let phase = henyey_greenstein(
        cos_theta,
        fog_params.vec4_lane::<HEIGHT_PARAMS, ANISOTROPY_LANE>(),
    );
    let inscatter = fog_params.vec4_lane::<HEIGHT_PARAMS, INSCATTER_LANE>();
    let visibility = if optical_depth > 0.0 {
        (sun + beyond) / optical_depth
    } else {
        1.0
    };
    let scale = phase * inscatter * visibility;
    let fog_r = fog_params.vec4_lane::<FOG_PARAMS, { ray::X_LANE }>()
        + fog_params.vec4_lane::<SUN_COLOR, { ray::X_LANE }>() * scale;
    let fog_g = fog_params.vec4_lane::<FOG_PARAMS, { ray::Y_LANE }>()
        + fog_params.vec4_lane::<SUN_COLOR, { ray::Y_LANE }>() * scale;
    let fog_b = fog_params.vec4_lane::<FOG_PARAMS, { ray::Z_LANE }>()
        + fog_params.vec4_lane::<SUN_COLOR, { ray::Z_LANE }>() * scale;
    fragment_store_at::<0>(
        hdr_r + (fog_r - hdr_r) * factor,
        hdr_g + (fog_g - hdr_g) * factor,
        hdr_b + (fog_b - hdr_b) * factor,
        1.0,
    );
}
