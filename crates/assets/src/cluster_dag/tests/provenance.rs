use super::*;

#[test]
fn traced_build_preserves_dag_and_checks_real_frontiers() {
    let (positions, indices) = cube_sphere(CELLS);
    let plain = ClusterDag::build(&positions, &indices);
    let (traced, history) =
        ClusterDag::build_with_provenance(&positions, &indices, &DagAttributes::default());
    assert_eq!(
        plain, traced,
        "instrumentation must not alter the built DAG"
    );
    assert!(history.reduction_count() > 0);
    for distance in DISTANCES {
        let cut = traced.walk(&view(distance, PIXELS)).clusters;
        assert!(history.is_frontier(&cut), "cut at {distance}: {cut:?}");
        let mut missing = cut.clone();
        missing.pop();
        assert!(!history.is_frontier(&missing));
        let mut duplicate = cut.clone();
        duplicate.push(cut[0]);
        assert!(!history.is_frontier(&duplicate));
    }
    let empty = ClusterDag::build_with_provenance(&[], &[], &DagAttributes::default()).1;
    assert!(!empty.is_frontier(&[]));
}
