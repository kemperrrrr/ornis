//! The stream's uniform and constants against the kernel's.

use ornis_gpu_meshlet_cull::stream as kernel;

use super::{
    PAIR_VERTICES, PAIR_WORDS, STREAM_DRAW_WORDS, StreamParams, TriangleStreamConfig, frame_params,
};

#[test]
fn the_uniform_lands_on_the_kernel_fields() {
    let config = TriangleStreamConfig {
        room: 900,
        stride: 13,
    };
    // Room capped at 500, the deferred count at word 40, rows of 7 pairs.
    let params = frame_params(config, (500, 40, 7), (11, 22));
    let words: &[u32] = bytemuck::cast_slice(std::slice::from_ref::<StreamParams>(&params));
    assert_eq!(words.len(), kernel::STREAM_WORDS);
    let expected = [
        (kernel::ROOM_FIELD, 500),
        (kernel::COUNT_WORD_FIELD, 41),
        (kernel::DRAW_WORD_FIELD, 42),
        (kernel::SLOT_FIELD, 0),
        (kernel::TRIANGLES_AT_FIELD, 11),
        (kernel::VERTICES_AT_FIELD, 22),
        (kernel::STRIDE_FIELD, 13),
        (kernel::ROW_FIELD, 7),
    ];
    for (field, value) in expected {
        assert_eq!(words[field], value, "field {field}");
    }
    let small = TriangleStreamConfig { room: 3, ..config };
    assert_eq!(frame_params(small, (500, 40, 7), (11, 22)).room, 3);
    assert_eq!(PAIR_WORDS, u64::from(kernel::PAIR_WORDS));
    assert_eq!(PAIR_VERTICES, u64::from(kernel::MESHLET_VERTICES));
    // The pair count, then one `DrawIndexedIndirectArgs`.
    let draw_words = 1 + crate::meshlet_cull::MESHLET_DRAW_WORDS as u64;
    assert_eq!(STREAM_DRAW_WORDS, draw_words);
    assert_eq!(kernel::INDEX_COUNT_WORD, 0);
}
