//! Host tests of the stream's sizing and layout helpers.

use super::{CORNER_BITS, MESHLET_VERTICES, triangle_groups};

#[test]
fn triangle_groups_fill_rows_then_add_them() {
    // (pairs, pairs per row) → (x, y) workgroups.
    let cases = [
        ((0, 8), (0, 0)),
        ((5, 8), (5, 1)),
        ((8, 8), (8, 1)),
        ((9, 8), (8, 2)),
        ((17, 8), (8, 3)),
        ((3, 0), (1, 3)),
    ];
    for ((pairs, row), groups) in cases {
        assert_eq!(
            triangle_groups(pairs, row),
            groups,
            "{pairs} pairs, rows of {row}"
        );
    }
    assert!(
        MESHLET_VERTICES <= 1 << CORNER_BITS,
        "a corner fits its bits"
    );
}
