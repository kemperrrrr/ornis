//! Host mirrors of the `ornis-gpu-hiz` layouts (#233): the two uniforms,
//! the args words the kernels count into, and the packing of the pyramid
//! levels in their storage buffer.

/// Words of one `draw_indexed_indirect` args record.
pub(crate) const ARGS_WORDS: usize = 5;
/// Word of a list's count in its args buffer: the first record's instance
/// count (kept), then the second record's (occluded).
pub(crate) const KEPT_COUNT_WORD: u32 = 1;
/// Word of the occluded count in a phase's args buffer.
pub(crate) const HIDDEN_COUNT_WORD: u32 = (ARGS_WORDS + 1) as u32;
/// Bytes of one phase's args buffer: the kept and the occluded record.
pub(crate) const PHASE_ARGS_BYTES: u64 = (2 * ARGS_WORDS * std::mem::size_of::<u32>()) as u64;
/// Bytes of one `dispatch_workgroups_indirect` record the sizing entry
/// (`cs_main_hiz_args`) writes per LOD level: `x`, `y`, `z`.
pub(crate) const DISPATCH_RECORD_BYTES: u64 = (3 * std::mem::size_of::<u32>()) as u64;

/// The test kernel's uniform (`OcclusionParams` of `ornis-gpu-hiz`).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct OcclusionParams {
    /// Column-major view-projection the candidates are projected with.
    pub(crate) view_proj: [[f32; 4]; 4],
    /// Depth texture width in pixels.
    pub(crate) width: u32,
    /// Depth texture height in pixels.
    pub(crate) height: u32,
    /// Pyramid levels in the buffer; `0` keeps every candidate.
    pub(crate) levels: u32,
    /// Word of the candidate args buffer holding the candidate count.
    pub(crate) count_word: u32,
}

/// The pyramid kernel's uniform (`PyramidParams` of `ornis-gpu-hiz`).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct PyramidParams {
    /// First word of the source level (unused for level 0).
    pub(crate) src_offset: u32,
    /// Source width: the depth texture's for level 0.
    pub(crate) src_width: u32,
    /// Source height.
    pub(crate) src_height: u32,
    /// First word of the written level.
    pub(crate) dst_offset: u32,
    /// Written width.
    pub(crate) dst_width: u32,
    /// Written height.
    pub(crate) dst_height: u32,
    /// `1` reads the depth texture (level 0), `0` the level below.
    pub(crate) from_depth: u32,
    /// Pad to eight words.
    pub(crate) pad: u32,
}

/// One pyramid level: its first word in the buffer and its texel size.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct PyramidLevel {
    /// First word of the level.
    pub(crate) offset: u32,
    /// Width in texels.
    pub(crate) width: u32,
    /// Height in texels.
    pub(crate) height: u32,
}

/// The levels of a pyramid over a `width × height` depth: level 0 half
/// the size (rounded up), each next level half the last, down to 1×1,
/// packed back to back. Empty for an empty depth.
pub(crate) fn pyramid_levels(width: u32, height: u32) -> Vec<PyramidLevel> {
    let mut levels = Vec::new();
    let mut level = halved(0, (width, height));
    while level.width > 0 && level.height > 0 {
        levels.push(level);
        if level.width == 1 && level.height == 1 {
            break;
        }
        level = halved(
            level.offset + level.width * level.height,
            (level.width, level.height),
        );
    }
    levels
}

/// The level at `offset` that halves a `width × height` one (rounded up).
fn halved(offset: u32, (width, height): (u32, u32)) -> PyramidLevel {
    PyramidLevel {
        offset,
        width: width.div_ceil(2),
        height: height.div_ceil(2),
    }
}

/// The reduction uniform writing `levels[index]` from the level below it
/// (the `width × height` depth texture for level 0).
pub(crate) fn pyramid_params(
    levels: &[PyramidLevel],
    index: usize,
    (width, height): (u32, u32),
) -> PyramidParams {
    let dst = levels[index];
    let src = index.checked_sub(1).map_or(
        PyramidLevel {
            offset: 0,
            width,
            height,
        },
        |below| levels[below],
    );
    PyramidParams {
        src_offset: src.offset,
        src_width: src.width,
        src_height: src.height,
        dst_offset: dst.offset,
        dst_width: dst.width,
        dst_height: dst.height,
        from_depth: u32::from(index == 0),
        pad: 0,
    }
}

/// [`pyramid_params`] with reverse-Z reduction (`pad = 1`).
pub(crate) fn pyramid_params_ex(
    levels: &[PyramidLevel],
    index: usize,
    size: (u32, u32),
    reverse_z: bool,
) -> PyramidParams {
    let mut params = pyramid_params(levels, index, size);
    params.pad = u32::from(reverse_z);
    params
}
