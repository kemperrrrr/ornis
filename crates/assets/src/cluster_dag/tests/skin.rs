//! Skinning-aware builds: the dominant-joint boundary and twin locks.

use std::collections::BTreeSet;

use super::*;

/// Rigid two-bone skinning of the flat grid: joint 0 at and left of the
/// middle column, joint 1 right of it.
pub(super) fn bone_grid(cells: u32) -> (Vec<[u16; 4]>, Vec<[f32; 4]>) {
    let row = cells + 1;
    let lanes = |vertex: u32| {
        let weights = if vertex % row > cells / 2 {
            [0.0, 1.0, 0.0, 0.0]
        } else {
            [1.0, 0.0, 0.0, 0.0]
        };
        ([0, 1, 0, 0], weights)
    };
    (0..row * row).map(lanes).unzip()
}

/// Every source vertex the clusters of `level` are drawn from.
fn level_vertices(dag: &ClusterDag, level: usize) -> BTreeSet<u32> {
    let set = &dag.clusters;
    let range = dag.level(level).expect("the level exists");
    range
        .flat_map(|cluster| {
            set.meshlet_vertices(&set.meshlets[cluster as usize])
                .iter()
                .copied()
        })
        .collect()
}

#[test]
fn skinning_locks_the_dominant_joint_boundary_at_every_level() {
    let ((positions, indices), _) = flat_grid(CELLS);
    let (joints, weights) = bone_grid(CELLS);
    let attributes = DagAttributes {
        normals: None,
        uvs: None,
        skin: Some(DagSkin {
            joints: &joints,
            weights: &weights,
        }),
    };
    let (dag, history) = ClusterDag::build_with_provenance(&positions, &indices, &attributes);
    assert!(!dag.lods().is_empty(), "the skinning lanes are valid");
    // The interior vertices either side of the joint seam: the outer rim
    // is locked by the open boundary either way, these are not.
    let row = CELLS + 1;
    let boundary: BTreeSet<u32> = (1..CELLS)
        .flat_map(|j| [j * row + CELLS / 2, j * row + CELLS / 2 + 1])
        .collect();
    for level in 0..dag.clusters().levels.len() {
        let present = level_vertices(&dag, level);
        assert!(
            boundary.iter().all(|vertex| present.contains(vertex)),
            "level {level} keeps the joint boundary"
        );
    }
    // Without the lanes the same plane collapses across the seam: the
    // build differs, and its cuts still verify as frontiers.
    let plain = ClusterDag::build(&positions, &indices);
    assert_ne!(plain.clusters(), dag.clusters());
    check_cuts(&dag, &(positions, indices));
    for distance in DISTANCES {
        let cut = dag.select(&view(distance, PIXELS));
        assert!(history.is_frontier(&cut), "distance {distance}");
    }
}

#[test]
fn skinning_locks_split_twins_with_different_lanes() {
    let ((mut positions, mut indices), _) = flat_grid(CELLS);
    let row = CELLS + 1;
    // Split copies of the middle column carry the other bone's lanes:
    // the right half's triangles use them, so no edge joins the copies
    // across the seam and only the twin lock can keep both sides.
    let first_twin = positions.len() as u32;
    for j in 0..row {
        let seam = j * row + CELLS / 2;
        positions.push(positions[seam as usize]);
    }
    for triangle in indices.chunks_exact_mut(CORNERS) {
        let right = triangle.iter().any(|&vertex| vertex % row > CELLS / 2);
        if right {
            for corner in triangle.iter_mut() {
                if *corner % row == CELLS / 2 {
                    *corner = first_twin + *corner / row;
                }
            }
        }
    }
    let (mut joints, mut weights) = bone_grid(CELLS);
    for _ in 0..row {
        joints.push([0, 1, 0, 0]);
        weights.push([0.0, 1.0, 0.0, 0.0]);
    }
    let attributes = DagAttributes {
        normals: None,
        uvs: None,
        skin: Some(DagSkin {
            joints: &joints,
            weights: &weights,
        }),
    };
    let dag = ClusterDag::build_with_attributes(&positions, &indices, &attributes);
    assert!(!dag.lods().is_empty(), "the skinning lanes are valid");
    let twins: BTreeSet<u32> = (1..CELLS)
        .flat_map(|j| [j * row + CELLS / 2, first_twin + j])
        .collect();
    for level in 0..dag.clusters().levels.len() {
        let present = level_vertices(&dag, level);
        assert!(
            twins.iter().all(|vertex| present.contains(vertex)),
            "level {level} keeps both seam copies"
        );
    }
    check_cuts(&dag, &(positions, indices));
}

#[test]
fn invalid_skinning_gives_an_empty_dag() {
    let ((positions, indices), _) = flat_grid(CELLS);
    let (joints, weights) = bone_grid(CELLS);
    let empty = ClusterDag::build(&positions, &[]);
    let mut negative = weights.clone();
    negative[1][0] = -1.0;
    let mut not_finite = weights.clone();
    not_finite[1][0] = f32::NAN;
    let silent = vec![[0.0; 4]; weights.len()];
    for (joints, weights) in [
        (&joints[1..], &weights[..]),
        (&joints[..], &weights[1..]),
        (&joints[..], &negative[..]),
        (&joints[..], &not_finite[..]),
        (&joints[..], &silent[..]),
    ] {
        let attributes = DagAttributes {
            normals: None,
            uvs: None,
            skin: Some(DagSkin { joints, weights }),
        };
        let dag = ClusterDag::build_with_attributes(&positions, &indices, &attributes);
        assert_eq!(dag, empty);
    }
}
