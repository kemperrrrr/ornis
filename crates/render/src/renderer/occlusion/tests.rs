//! Host checks of the Hi-Z pyramid layout and the uniforms the
//! `ornis-gpu-hiz` kernels read; the GPU behavior is pinned by
//! `tests/occlusion_parity.rs`.

use super::layout::{
    DISPATCH_RECORD_BYTES, HIDDEN_COUNT_WORD, KEPT_COUNT_WORD, OcclusionParams, PHASE_ARGS_BYTES,
    PyramidLevel, PyramidParams, pyramid_levels, pyramid_params,
};
use crate::gpu_culling::LEVEL_ARGS_BYTES;

/// Bytes of the kernel's `OcclusionParams`: four `vec4` columns, four `u32`s.
const OCCLUSION_PARAMS_BYTES: usize = 80;
/// Bytes of a `u32` word.
const WORD_BYTES: u64 = 4;
/// Bytes of the kernel's `PyramidParams`: eight `u32`s.
const PYRAMID_PARAMS_BYTES: usize = 32;
/// Bytes of two `draw_indexed_indirect` records.
const TWO_ARGS_RECORDS: u64 = 40;
/// Word of the second record's instance count.
const SECOND_RECORD_COUNT: u32 = 6;
/// Bytes of one dispatch record (`DISPATCH_WORDS` of the sizing entry).
const DISPATCH_RECORD: u64 = 12;
/// Words between two levels' args records (`LEVEL_WORDS` of the sizing
/// entry).
const LEVEL_WORDS: u64 = 64;

#[test]
fn levels_halve_each_axis_rounding_up_down_to_one_texel() {
    let levels = pyramid_levels(320, 181);
    assert_eq!(
        levels[0],
        PyramidLevel {
            offset: 0,
            width: 160,
            height: 91,
        }
    );
    for pair in levels.windows(2) {
        let (below, above) = (pair[0], pair[1]);
        assert_eq!(above.offset, below.offset + below.width * below.height);
        assert_eq!(above.width, below.width.div_ceil(2), "{levels:?}");
        assert_eq!(above.height, below.height.div_ceil(2), "{levels:?}");
    }
    let top = levels.last().copied().unwrap_or_default();
    assert_eq!((top.width, top.height), (1, 1), "{levels:?}");
    assert_eq!(levels.len(), 9, "160×91 halves eight times to 1×1");
}

#[test]
fn a_degenerate_depth_has_no_levels_and_a_pixel_has_one() {
    assert!(pyramid_levels(0, 64).is_empty());
    assert!(pyramid_levels(64, 0).is_empty());
    let single = PyramidLevel {
        offset: 0,
        width: 1,
        height: 1,
    };
    assert_eq!(pyramid_levels(1, 1), vec![single]);
    assert_eq!(pyramid_levels(2, 1), vec![single]);
}

#[test]
fn level_zero_reduces_the_depth_and_later_levels_the_level_below() {
    let size = (7, 5);
    let levels = pyramid_levels(size.0, size.1);
    let first = pyramid_params(&levels, 0, size);
    assert_eq!(
        first,
        PyramidParams {
            src_offset: 0,
            src_width: 7,
            src_height: 5,
            dst_offset: 0,
            dst_width: 4,
            dst_height: 3,
            from_depth: 1,
            pad: 0,
        }
    );
    let second = pyramid_params(&levels, 1, size);
    assert_eq!(
        second,
        PyramidParams {
            src_offset: 0,
            src_width: 4,
            src_height: 3,
            dst_offset: 12,
            dst_width: 2,
            dst_height: 2,
            from_depth: 0,
            pad: 0,
        }
    );
}

#[test]
fn uniforms_and_args_match_the_kernel_layout() {
    assert_eq!(
        std::mem::size_of::<OcclusionParams>(),
        OCCLUSION_PARAMS_BYTES
    );
    let params: PyramidParams = pyramid_params(&pyramid_levels(1, 1), 0, (1, 1));
    assert_eq!(bytemuck::bytes_of(&params).len(), PYRAMID_PARAMS_BYTES);
    assert_eq!(PHASE_ARGS_BYTES, TWO_ARGS_RECORDS);
    assert_eq!(KEPT_COUNT_WORD, 1);
    assert_eq!(HIDDEN_COUNT_WORD, SECOND_RECORD_COUNT);
    assert_eq!(DISPATCH_RECORD_BYTES, DISPATCH_RECORD);
    assert_eq!(LEVEL_ARGS_BYTES / WORD_BYTES, LEVEL_WORDS);
}
