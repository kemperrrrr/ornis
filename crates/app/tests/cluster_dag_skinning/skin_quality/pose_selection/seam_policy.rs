//! Research-only guard: without a validated adjacency certificate, never
//! assemble a mixed cut. Uniform cuts are not asserted to be watertight.
#[derive(Debug, PartialEq, Eq)]
enum MixedDecision {
    Source,
    Uniform,
}

fn decide(levels: &[usize]) -> MixedDecision {
    if !levels.is_empty() && levels.iter().all(|&level| level == levels[0]) {
        MixedDecision::Uniform
    } else {
        MixedDecision::Source
    }
}

#[test]
fn mixed_within_one_primitive_rejected_even_when_gap_is_closed() {
    use super::super::{junctions, seams::MeshView};
    use glam::Vec3;
    // Left coarse triangle uses one long edge; the right fine triangles use
    // two edges with a midpoint, all in one primitive but different owners.
    let raw = [
        [0., 0., 0.],
        [2., 0., 0.],
        [0., 1., 0.],
        [2., 0., 0.],
        [1., 0., 0.],
        [2., -1., 0.],
        [1., 0., 0.],
        [0., 0., 0.],
        [0., -1., 0.],
    ];
    let triangles = [[0, 1, 2], [3, 4, 5], [6, 7, 8]];
    let owners = [0, 1, 1];
    let mut posed: Vec<_> = raw.iter().copied().map(Vec3::from_array).collect();
    let view = |posed: &[Vec3]| {
        junctions::measure(&[MeshView {
            raw: &raw,
            posed,
            triangles: &triangles,
            owners: Some(&owners),
        }])
    };
    let closed = view(&posed);
    assert!(closed.cluster_candidates > 0);
    assert_eq!(closed.cluster_gaps, 0);
    assert_eq!(decide(&[2, 0, 0]), MixedDecision::Source);
    posed[4].z = 0.25;
    posed[6].z = 0.25;
    let open = view(&posed);
    assert!(open.cluster_gaps > 0);
    assert!((open.max_cluster - 0.25).abs() < 1e-6);
    assert_eq!(decide(&[2, 0, 0]), MixedDecision::Source);
    assert_eq!(decide(&[0, 0]), MixedDecision::Uniform);
    assert_eq!(decide(&[]), MixedDecision::Source);
}
