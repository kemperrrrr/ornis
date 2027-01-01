//! The froxel grid definition, shared by the two froxel kernels.
//!
//! The grid is the volume the fog lives in: the screen cut into tiles and
//! every tile cut into exponential view-depth slices. The injection kernel
//! writes the grid, the integration kernel walks it, and both need the same
//! geometry — so the geometry lives here, in a crate without an entry of its
//! own. The fog profile both kernels read lives here for the same reason.
//!
//! The crate is separate from the kernels because a shader crate may only
//! link one crate per entry name: the injection links the shadow code and
//! the integration links the analytic fog, and those two define the same
//! fragment entry.

#![no_std]
#![warn(missing_docs)]

pub mod fog;
pub mod grid;
pub mod ray;

use ornis_gpu_shader::{GpuStruct, TYPE_TAG_U32, TYPE_TAG_VEC4};

/// The froxel grid parameters: the tile counts and the shadow state.
///
/// The tile counts follow the render resolution, so they cannot be compile
/// time constants; the slice distribution is fixed in [`grid`].
pub struct FroxelParams;

impl GpuStruct for FroxelParams {
    const ID: u32 = 7;
    const FIELD_TAGS: &'static [u8] = &[TYPE_TAG_U32; 4];
}

/// The fog parameters the injection reads.
///
/// The same 64 bytes as the host's fog block, mirrored under its own struct
/// id: the injection and the integration are separate modules, and each of
/// them numbers its uniform blocks on its own.
pub struct FroxelFog;

impl GpuStruct for FroxelFog {
    const ID: u32 = 8;
    const FIELD_TAGS: &'static [u8] = &[TYPE_TAG_VEC4; 4];
}
