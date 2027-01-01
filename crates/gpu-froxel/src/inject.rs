//! The injection pass: one froxel per invocation.
//!
//! Every froxel gets the fog density at its own place in the world and the
//! visibility of the sun there. The volume stores the density in its red
//! channel and the sun visibility in its green one; the sun colour itself
//! comes from the fog block, so the shadowed light is the sun colour scaled
//! by the visibility.

use ornis_gpu_froxel_grid::fog as profile;
use ornis_gpu_froxel_grid::grid;
use ornis_gpu_froxel_grid::ray;
use ornis_gpu_froxel_grid::{FroxelFog, FroxelParams};
use ornis_gpu_pbr::{Camera, Lighting, csm_visibility};
use ornis_gpu_shader::{
    ComparisonSampler, DepthTexture2dArray, StorageTexture3d, Uniform, global_invocation_lane,
    gpu_entry,
};

/// Binding of the lighting block, which carries the cascades.
const LIGHTING: u32 = 2;
/// Binding of the cascaded shadow atlas.
const CSM_TEX: u32 = 3;
/// Binding of the shadow comparison sampler.
const SHADOW_SAMPLER: u32 = 4;

/// Field of the parameter block with the tile count along x.
const TILES_X: usize = 0;
/// Field of the parameter block with the tile count along y.
const TILES_Y: usize = 1;
/// Field of the parameter block that turns the cascades on.
const CSM_ENABLED: usize = 2;

// The lanes of the host's fog block, which the injection reads through its
// own mirror of it: the slot of the colour and the density, the slot of the
// height parameters, and the lane each value sits in.
const FOG_PARAMS: usize = 0;
const HEIGHT_PARAMS: usize = 1;
const DENSITY_LANE: usize = 3;
const FALLOFF_LANE: usize = 0;
const BASE_HEIGHT_LANE: usize = 1;

/// The height-fog density at a world height.
///
/// The same falloff the analytic fog uses, so the froxel density and the
/// analytic density agree where the two meet.
#[inline(always)]
fn fog_density<const G: u32, const B: u32>(fog: &Uniform<FroxelFog, G, B>, height: f32) -> f32 {
    let density = fog.vec4_lane::<FOG_PARAMS, DENSITY_LANE>();
    let falloff = fog.vec4_lane::<HEIGHT_PARAMS, FALLOFF_LANE>();
    let base = fog.vec4_lane::<HEIGHT_PARAMS, BASE_HEIGHT_LANE>();
    profile::fog_density(density, falloff, base, height)
}

/// One invocation per froxel: the density and the sun visibility of the cell.
///
/// The volume is write-only, so the size of the grid cannot be read back
/// from it; the tile counts arrive in the parameter block instead. The
/// cascades are optional: without them the sun is unshadowed.
///
/// The dispatch is three-dimensional: `x` walks the tiles of a row, `y` the
/// rows of tiles and `z` the slices. A workgroup covers 64 tiles along `x`,
/// so the last one may reach past the grid and is dropped.
// qual:allow(srp, max_parameters=8) reason: "one parameter per shader binding; `#[gpu_entry]` strips the zero-sized resources, so the compiled entry is `cs_main_froxel_inject(i32)`"
#[allow(clippy::too_many_arguments)]
#[gpu_entry(compute(threads(64)))]
pub fn cs_main_froxel_inject(
    id: u32,
    #[gpu(storage_texture_3d, group = 0, binding = 0)] volume: StorageTexture3d,
    #[gpu(uniform, group = 0, binding = 1)] camera: Uniform<Camera>,
    #[gpu(uniform, group = 0, binding = 2)] lighting: Uniform<Lighting>,
    #[gpu(depth_texture_2d_array, group = 0, binding = 3)] csm_tex: DepthTexture2dArray,
    #[gpu(comparison_sampler, group = 0, binding = 4)] shadow_sampler: ComparisonSampler,
    #[gpu(uniform, group = 0, binding = 5)] params: Uniform<FroxelParams>,
    #[gpu(uniform, group = 0, binding = 6)] fog: Uniform<FroxelFog>,
) {
    let tiles_x = params.field_u32::<TILES_X>();
    let tiles_y = params.field_u32::<TILES_Y>();
    if tiles_x == 0 || tiles_y == 0 {
        return;
    }
    let x = id;
    let y = global_invocation_lane::<1>();
    let slice = global_invocation_lane::<2>();
    if x >= tiles_x || y >= tiles_y || slice >= grid::FROXEL_SLICES {
        return;
    }
    // The world position of the froxel: the centre of its tile at the depth
    // of its slice.
    let world = ray::point_at_depth(
        &camera,
        grid::tile_ndc_x(x, tiles_x),
        grid::tile_ndc_y(y, tiles_y),
        grid::slice_depth(slice),
    );
    let density = fog_density(&fog, world.y);
    let visibility = if params.field_u32::<CSM_ENABLED>() != 0 {
        csm_visibility::<LIGHTING, CSM_TEX, SHADOW_SAMPLER>(
            &lighting,
            &csm_tex,
            shadow_sampler,
            world,
            ray::camera_position(&camera),
        )
    } else {
        1.0
    };
    volume.store(x, y, slice, density, visibility, 0.0, 1.0);
}
