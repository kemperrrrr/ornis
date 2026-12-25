//! A necessary, index-exact boundary check for every traced reduction.
//! This cannot prove geometric coverage, non-intersection, or skinning parity.
use ornis_assets::cluster_dag::{ClusterDag, DagProvenance};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Failure {
    Empty,
    Invalid,
    Winding,
    NonManifold,
    Changed,
}

/// Oriented boundary by original source-vertex indices. Split vertices are
/// intentionally *not* welded, even when positions currently coincide.
fn boundary(dag: &ClusterDag, clusters: &[u32]) -> Result<BTreeMap<(u32, u32), bool>, Failure> {
    if clusters.is_empty() {
        return Err(Failure::Empty);
    }
    let set = dag.clusters();
    let mut triangles = Vec::new();
    for &index in clusters {
        let meshlet = set.meshlets.get(index as usize).ok_or(Failure::Invalid)?;
        triangles.extend(set.corners(meshlet));
    }
    boundary_triangles(&triangles)
}

fn boundary_triangles(triangles: &[[u32; 3]]) -> Result<BTreeMap<(u32, u32), bool>, Failure> {
    if triangles.is_empty() {
        return Err(Failure::Empty);
    }
    let mut edges: BTreeMap<(u32, u32), (u32, u32)> = BTreeMap::new();
    for &[a, b, c] in triangles {
        for (from, to) in [(a, b), (b, c), (c, a)] {
            if from == to {
                return Err(Failure::Invalid);
            }
            let forward = from < to;
            let entry = edges.entry((from.min(to), from.max(to))).or_default();
            if forward {
                entry.0 += 1;
            } else {
                entry.1 += 1;
            }
        }
    }
    let mut border = BTreeMap::new();
    for (key, (forward, reverse)) in edges {
        match (forward, reverse) {
            (1, 1) => (),
            (1, 0) => {
                border.insert(key, true);
            }
            (0, 1) => {
                border.insert(key, false);
            }
            (2, 0) | (0, 2) => return Err(Failure::Winding),
            _ => return Err(Failure::NonManifold),
        }
    }
    Ok(border)
}

// Canonical cyclic rotation preserves orientation and multiplicity.
fn oriented_face([a, b, c]: [u32; 3]) -> [u32; 3] {
    [[a, b, c], [b, c, a], [c, a, b]].into_iter().min().unwrap()
}

fn same_faces(source: &[[u32; 3]], leaves: &[[u32; 3]]) -> bool {
    let canonical = |faces: &[[u32; 3]]| {
        let mut faces: Vec<_> = faces.iter().copied().map(oriented_face).collect();
        faces.sort_unstable();
        faces
    };
    !source.is_empty() && canonical(source) == canonical(leaves)
}

/// Exact source-to-leaf indexed triangle multiset, including orientation and
/// duplicate multiplicity; no positional welding or epsilon.
pub(super) fn source_leaves_match(
    dag: &ClusterDag,
    history: &DagProvenance,
    indices: &[u32],
) -> bool {
    if !indices.len().is_multiple_of(3) {
        return false;
    }
    let source: Vec<_> = indices
        .chunks_exact(3)
        .map(|t| [t[0], t[1], t[2]])
        .collect();
    let set = dag.clusters();
    let mut leaves = Vec::new();
    for index in history.leaves() {
        let Some(meshlet) = set.meshlets.get(index as usize) else {
            return false;
        };
        leaves.extend(set.corners(meshlet));
    }
    same_faces(&source, &leaves)
}

#[derive(Debug, Default)]
pub(super) struct Audit {
    pub groups: usize,
    pub passed: usize,
    pub first_failure: Option<Failure>,
    results: Vec<Result<(), Failure>>,
}

impl Audit {
    pub fn all_used_pass(&self, groups: &[usize]) -> bool {
        groups
            .iter()
            .all(|&index| self.results.get(index).is_some_and(Result::is_ok))
    }
}

pub(super) fn measure(dag: &ClusterDag, history: &DagProvenance) -> Audit {
    let mut report = Audit::default();
    for reduction in history.reductions() {
        report.groups += 1;
        let outputs: Vec<_> = reduction.outputs().collect();
        let outcome = boundary(dag, reduction.inputs()).and_then(|before| {
            if before == boundary(dag, &outputs)? {
                Ok(())
            } else {
                Err(Failure::Changed)
            }
        });
        report.results.push(outcome);
        match outcome {
            Ok(()) => report.passed += 1,
            Err(reason) => {
                report.first_failure.get_or_insert(reason);
            }
        }
    }
    report
}

#[test]
fn exact_index_boundary_detects_split_but_not_missing_closed_surface() {
    let patch = [[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]];
    let expected = boundary_triangles(&patch);
    for (candidate, should_match) in [
        (vec![[0, 1, 2], [0, 2, 3]], true),
        (vec![[0, 5, 2], [5, 1, 2], [0, 2, 3]], false),
    ] {
        assert_eq!(boundary_triangles(&candidate) == expected, should_match);
    }
    let shell = [[0, 2, 1], [0, 1, 3], [1, 2, 3], [2, 0, 3]];
    let both: Vec<_> = (0..2)
        .flat_map(|offset| shell.iter().map(move |tri| tri.map(|v| v + 4 * offset)))
        .collect();
    // Disjoint closed shell loss leaves no boundary; lineage alone also
    // cannot prove the replacement's geometric surface was preserved.
    assert_eq!(boundary_triangles(&both), boundary_triangles(&shell));
    assert_eq!(boundary_triangles(&[[0, 1, 1]]), Err(Failure::Invalid));
}

#[test]
fn source_leaf_comparison_preserves_winding_and_multiplicity() {
    let source = [[0, 1, 2], [2, 3, 0]];
    assert!(same_faces(&source, &[[3, 0, 2], [1, 2, 0]]));
    assert!(!same_faces(&source, &[[0, 2, 1], [2, 3, 0]]));
    assert!(!same_faces(&source, &[[0, 1, 2], [0, 1, 2]]));
    assert!(!same_faces(&source, &[[0, 1, 2]]));
    assert!(!same_faces(&[], &[]));
}
