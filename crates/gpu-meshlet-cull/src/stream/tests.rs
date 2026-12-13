//! Host tests of the stream's sizing and layout helpers.

use super::{CORNER_BITS, MESHLET_VERTICES, triangle_groups};

#[test]
fn triangle_groups_fill_rows_then_add_them() {
    assert_eq!(triangle_groups(0, 8), (0, 0));
    assert_eq!(triangle_groups(5, 8), (5, 1));
    assert_eq!(triangle_groups(8, 8), (8, 1));
    assert_eq!(triangle_groups(9, 8), (8, 2));
    assert_eq!(triangle_groups(17, 8), (8, 3));
}

#[test]
fn triangle_groups_take_a_zero_row_as_one() {
    assert_eq!(triangle_groups(3, 0), (1, 3));
}

#[test]
fn a_corner_fits_its_bits() {
    assert!(MESHLET_VERTICES <= 1 << CORNER_BITS);
}
