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

#[test]
fn indexed_experiment_preserves_each_accepted_group_boundary() {
    let (positions, indices) = cube_sphere(CELLS);
    let (dag, history) =
        ClusterDag::build_with_indexed_boundaries(&positions, &indices, &DagAttributes::default());
    assert!(
        history.reduction_count() > 0,
        "the test must exercise reductions"
    );
    for reduction in history.reductions() {
        let boundary = |clusters: &[u32]| {
            let corners: Vec<u32> = clusters
                .iter()
                .flat_map(|&i| dag.clusters().corners(&dag.clusters().meshlets[i as usize]))
                .flatten()
                .collect();
            super::super::reduce::indexed_boundary(&corners)
        };
        let outputs: Vec<_> = reduction.outputs().collect();
        let before = boundary(reduction.inputs());
        assert!(before.is_some());
        assert_eq!(before, boundary(&outputs));
    }
    for distance in DISTANCES {
        assert!(history.is_frontier(&dag.walk(&view(distance, PIXELS)).clusters));
    }
}
