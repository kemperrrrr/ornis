//! Indexed face identity for selection diagnostics.

pub(super) fn same_indexed_triangles(a: &[[u32; 3]], b: &[[u32; 3]]) -> bool {
    let sorted = |triangles: &[[u32; 3]]| {
        let mut triangles = triangles.to_vec();
        for triangle in &mut triangles {
            triangle.sort_unstable();
        }
        triangles.sort_unstable();
        triangles
    };
    sorted(a) == sorted(b)
}

#[test]
fn triangle_identity_check_preserves_multiplicity() {
    let a = [[0, 1, 2], [2, 3, 0]];
    assert!(same_indexed_triangles(&a, &[[3, 0, 2], [2, 1, 0]]));
    assert!(!same_indexed_triangles(&a, &[[0, 1, 2], [0, 1, 2]]));
    assert!(!same_indexed_triangles(&a, &[[0, 1, 2]]));
}
