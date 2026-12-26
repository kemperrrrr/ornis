//! The pyramid reduction entry ([`cs_main_pyramid`]) and its uniform.

use ornis_gpu_shader::DepthTexture2d;
use ornis_gpu_shader::GpuStruct;
use ornis_gpu_shader::ReadWrite;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::TYPE_TAG_U32;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::global_invocation_lane;
use ornis_gpu_shader::gpu_entry;

use crate::occluder;

/// Field index of the source level's first word in [`PyramidParams`].
pub const SRC_OFFSET_FIELD: usize = 0;
/// Field index of the source level's width in texels.
pub const SRC_WIDTH_FIELD: usize = 1;
/// Field index of the source level's height in texels.
pub const SRC_HEIGHT_FIELD: usize = 2;
/// Field index of the written level's first word.
pub const DST_OFFSET_FIELD: usize = 3;
/// Field index of the written level's width in texels.
pub const DST_WIDTH_FIELD: usize = 4;
/// Field index of the written level's height in texels.
pub const DST_HEIGHT_FIELD: usize = 5;
/// Field index of the source switch: non-zero reads the depth texture
/// (level 0), zero reads the source level of the pyramid buffer.
pub const FROM_DEPTH_FIELD: usize = 6;
/// Field index of the reverse-Z switch: non-zero reduces with `min`.
pub const REVERSE_Z_FIELD: usize = 7;

/// `u32` fields of [`PyramidParams`]: seven values and a pad word.
pub const PYRAMID_FIELDS: usize = 8;

/// One reduction step's uniform: source and written level (offset, width,
/// height), the depth-texture switch, and a pad word (`32` bytes).
pub struct PyramidParams;

impl GpuStruct for PyramidParams {
    /// The reduction uniform is struct 1.
    const ID: u32 = 1;
    /// Eight `u32`s, the last one padding.
    const FIELD_TAGS: &'static [u8] = &[TYPE_TAG_U32; PYRAMID_FIELDS];
}

/// `next` when it is still inside a `size`-texel axis, else `last`.
#[inline(always)]
fn clamped_next(last: u32, size: u32) -> u32 {
    if last + 1 < size { last + 1 } else { last }
}

/// Reduce one pyramid texel: the occluding depth of the 2×2 source texels
/// below it (the depth texture for level 0, the previous level otherwise).
/// Standard-Z keeps the farthest (largest) depth; reverse-Z keeps the
/// nearest (smallest) depth when `PyramidParams.pad` is non-zero.
///
/// Bindings: `0` [`PyramidParams`] uniform, `1` the g-buffer depth texture,
/// `2` the read-write pyramid buffer. One invocation per written texel.
#[gpu_entry(compute(threads(8, 8)))]
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main_pyramid")]`.
pub fn cs_main_pyramid(
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<PyramidParams>,
    #[gpu(depth_texture_2d, group = 0, binding = 1)] depth: DepthTexture2d,
    #[gpu(storage_buffer, group = 0, binding = 2)] pyramid: Storage<f32, ReadWrite>,
) {
    let x = global_invocation_lane::<0>();
    let y = global_invocation_lane::<1>();
    let dst_width = params.field_u32::<DST_WIDTH_FIELD>();
    if x >= dst_width {
        return;
    }
    if y >= params.field_u32::<DST_HEIGHT_FIELD>() {
        return;
    }
    let src_width = params.field_u32::<SRC_WIDTH_FIELD>();
    let left = x * 2;
    let top = y * 2;
    let right = clamped_next(left, src_width);
    let bottom = clamped_next(top, params.field_u32::<SRC_HEIGHT_FIELD>());
    let reverse = params.field_u32::<REVERSE_Z_FIELD>() != 0;
    let far = if params.field_u32::<FROM_DEPTH_FIELD>() == 0 {
        let upper = params.field_u32::<SRC_OFFSET_FIELD>() + top * src_width;
        let lower = params.field_u32::<SRC_OFFSET_FIELD>() + bottom * src_width;
        occluder(
            occluder(
                pyramid.load(upper + left),
                pyramid.load(upper + right),
                reverse,
            ),
            occluder(
                pyramid.load(lower + left),
                pyramid.load(lower + right),
                reverse,
            ),
            reverse,
        )
    } else {
        occluder(
            occluder(depth.load(left, top), depth.load(right, top), reverse),
            occluder(depth.load(left, bottom), depth.load(right, bottom), reverse),
            reverse,
        )
    };
    pyramid.store(
        params.field_u32::<DST_OFFSET_FIELD>() + y * dst_width + x,
        far,
    );
}
