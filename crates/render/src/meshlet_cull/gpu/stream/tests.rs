//! The stream's uniform and constants against the kernel's.

use std::mem::{offset_of, size_of};

use ornis_gpu_meshlet_cull::stream as kernel;

use super::{PAIR_VERTICES, PAIR_WORDS, STREAM_DRAW_WORDS, StreamParams};

/// Byte offset of `u32` field `index`.
const fn field(index: usize) -> usize {
    index * size_of::<u32>()
}

#[test]
fn the_uniform_matches_the_kernel_layout() {
    assert_eq!(size_of::<StreamParams>(), field(kernel::STREAM_WORDS));
    assert_eq!(offset_of!(StreamParams, room), field(kernel::ROOM_FIELD));
    assert_eq!(
        offset_of!(StreamParams, count_word),
        field(kernel::COUNT_WORD_FIELD)
    );
    assert_eq!(
        offset_of!(StreamParams, draw_word),
        field(kernel::DRAW_WORD_FIELD)
    );
    assert_eq!(offset_of!(StreamParams, slot), field(kernel::SLOT_FIELD));
    assert_eq!(
        offset_of!(StreamParams, triangles_at),
        field(kernel::TRIANGLES_AT_FIELD)
    );
    assert_eq!(
        offset_of!(StreamParams, vertices_at),
        field(kernel::VERTICES_AT_FIELD)
    );
    assert_eq!(
        offset_of!(StreamParams, stride),
        field(kernel::STRIDE_FIELD)
    );
    assert_eq!(offset_of!(StreamParams, row), field(kernel::ROW_FIELD));
}

#[test]
fn the_constants_match_the_kernel() {
    assert_eq!(PAIR_WORDS, u64::from(kernel::PAIR_WORDS));
    assert_eq!(PAIR_VERTICES, u64::from(kernel::MESHLET_VERTICES));
    // The pair count, then one `DrawIndexedIndirectArgs`.
    assert_eq!(
        STREAM_DRAW_WORDS,
        1 + crate::meshlet_cull::MESHLET_DRAW_WORDS as u64
    );
    assert_eq!(kernel::INDEX_COUNT_WORD, 0);
}
