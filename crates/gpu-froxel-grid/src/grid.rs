//! The froxel grid: screen tiles by exponential view-depth slices.
//!
//! The grid is the volume the fog lives in: the screen is cut into tiles of
//! [`FROXEL_TILE_PIXELS`] pixels, and every tile is cut into
//! [`FROXEL_SLICES`] slices whose view depth grows exponentially from
//! [`FROXEL_DEPTH_NEAR`] to [`FROXEL_DEPTH_FAR`]. A froxel is one tile and one
//! slice; the slice bounds are the same shape as the light-cluster grid
//! (`ornis_gpu_cluster`), with a hard far edge instead of the cluster grid's
//! catch-all slice.
//!
//! The tile counts follow the render resolution, so they arrive in the
//! [`FroxelParams`](crate::FroxelParams) uniform; the slice distribution is
//! fixed and lives here as constants.

use ornis_gpu_shader::{clamp, exp};

/// Froxel slices along the view axis.
pub const FROXEL_SLICES: u32 = 64;

/// The near edge of the grid, in view depth (metres).
pub const FROXEL_DEPTH_NEAR: f32 = 0.5;

/// The far edge of the grid, in view depth (metres).
pub const FROXEL_DEPTH_FAR: f32 = 64.0;

/// `ln(far / near)`: the log ratio of the exponential slice distribution.
///
/// Pinned to the bits of `(FROXEL_DEPTH_FAR / FROXEL_DEPTH_NEAR).ln()` so the
/// host mirror and the shader agree exactly.
pub const FROXEL_LOG_RATIO: f32 = f32::from_bits(1_083_917_269);

/// The width of the transition band at the far edge, in view depth (metres).
///
/// Inside the band the froxel result fades into the analytic fog, so the
/// shadows the froxel injects do not stop at the grid edge.
pub const FROXEL_BAND: f32 = 16.0;

/// The tile edge in pixels: the screen is cut into tiles of this size.
pub const FROXEL_TILE_PIXELS: u32 = 8;

/// Half: the midpoint of a tile and of a slice.
const HALF: f32 = 0.5;

/// The far view depth of slice `index`.
///
/// Slice `index` covers the view depths from [`slice_near`](slice_near) to
/// this value, so the last slice ends exactly at [`FROXEL_DEPTH_FAR`].
#[inline(always)]
pub fn slice_far(index: u32) -> f32 {
    let along = (index as f32) / ((FROXEL_SLICES - 1) as f32);
    FROXEL_DEPTH_NEAR * exp(along * FROXEL_LOG_RATIO)
}

/// The near view depth of slice `index`: zero for the first slice.
#[inline(always)]
pub fn slice_near(index: u32) -> f32 {
    if index == 0 {
        0.0
    } else {
        slice_far(index - 1)
    }
}

/// The view depth a froxel of slice `index` is sampled at.
///
/// The arithmetic mean of the slice bounds: the injection reads the density
/// and the light there, and the integration walks the exact bounds.
#[inline(always)]
pub fn slice_depth(index: u32) -> f32 {
    (slice_near(index) + slice_far(index)) * HALF
}

/// The centre of tile `index` along x, in NDC.
///
/// The tiles count from the left edge of the screen, where NDC `x` is `-1`.
#[inline(always)]
pub fn tile_ndc_x(index: u32, tiles: u32) -> f32 {
    -1.0 + 2.0 * ((index as f32) + HALF) / (tiles as f32)
}

/// The centre of tile `index` along y, in NDC.
///
/// The tiles count from the top of the screen, where NDC `y` is `1`.
#[inline(always)]
pub fn tile_ndc_y(index: u32, tiles: u32) -> f32 {
    1.0 - 2.0 * ((index as f32) + HALF) / (tiles as f32)
}

/// The froxel weight inside the transition band: one below the band, zero at
/// the far edge of the grid.
#[inline(always)]
pub fn band_weight(depth: f32) -> f32 {
    let above = (FROXEL_DEPTH_FAR - depth) / FROXEL_BAND;
    clamp(above, 0.0, 1.0)
}
