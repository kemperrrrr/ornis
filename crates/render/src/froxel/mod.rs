//! The froxel grid on the host, and the CPU reference of the volumetric fog
//! (#165, phase 2).
//!
//! Three things live here. The first is the geometry of the grid — the tile
//! counts and the exponential slice distribution — mirrored from the shader
//! crate `ornis-gpu-froxel-grid`. The parity test checks the mirror against
//! the shader crate, so the two cannot drift apart.
//!
//! The second is the CPU image of the volume: the grid the injection writes
//! on the GPU, kept on the host so the reference can walk it.
//!
//! The third is the CPU reference of the volumetric fog: the walk along a
//! view ray through the volume that the integration shader performs, and the
//! mix it produces. The reference assumes an unshadowed sun, so it matches
//! the GPU when the cascades are off.

mod grid;
mod ray;
mod reference;
mod volume;

#[cfg(test)]
mod tests;

pub use grid::{
    FROXEL_BAND, FROXEL_DEPTH_FAR, FROXEL_DEPTH_NEAR, FROXEL_LOG_RATIO, FROXEL_SLICES,
    FROXEL_TILE_PIXELS, band_weight, slice_depth, slice_far, slice_near, tile_counts, tile_ndc_x,
    tile_ndc_y,
};
pub use reference::{FroxelRay, apply_froxel_fog, froxel_ray};
pub use volume::FroxelVolume;
