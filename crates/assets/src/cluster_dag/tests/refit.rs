//! Posed bounds: containment under a pose, where the static bounds fail.

use std::collections::BTreeSet;

use super::skin::bone_grid;
use super::*;

/// The two-bone pose of `bone_grid`: joint 0 identity, joint 1 a quarter
/// turn about Z (column-major, translation in the last column).
fn pose() -> [JointMatrix; 2] {
    let identity: JointMatrix =
        std::array::from_fn(|column| std::array::from_fn(|lane| f32::from(column == lane)));
    let turned = [
        identity[1],
        identity[0].map(|lane| -lane),
        identity[2],
        identity[3],
    ];
    [identity, turned]
}

/// One vertex posed by normalized blending over `palette`, as a runtime
/// skinning stage computes it.
fn skinned(
    position: [f32; 3],
    joints: [u16; 4],
    weights: [f32; 4],
    palette: &[JointMatrix],
) -> [f32; 3] {
    let sum: f32 = weights.iter().sum();
    let mut point = [0.0; 3];
    for lane in 0..4 {
        if weights[lane] > 0.0 {
            let matrix = &palette[joints[lane] as usize];
            let weight = weights[lane] / sum;
            for axis in 0..3 {
                point[axis] += weight
                    * (matrix[0][axis] * position[0]
                        + matrix[1][axis] * position[1]
                        + matrix[2][axis] * position[2]
                        + matrix[3][axis]);
            }
        }
    }
    point
}

/// Whether `sphere` holds `point` (with a rounding slack).
fn holds(sphere: &PosedSphere, point: [f32; 3]) -> bool {
    let distance = std::array::from_fn(|lane| point[lane] - sphere.center[lane])
        .iter()
        .map(|lane| lane * lane)
        .sum::<f32>()
        .sqrt();
    distance <= sphere.radius + 1.0e-5
}

/// The posed vertex `vertex` of the `bone_grid` skinning under `palette`.
fn posed_vertex(
    vertex: u32,
    positions: &[[f32; 3]],
    joints: &[[u16; 4]],
    weights: &[[f32; 4]],
    palette: &[JointMatrix],
) -> [f32; 3] {
    let at = vertex as usize;
    skinned(positions[at], joints[at], weights[at], palette)
}

/// The DAG of the flat grid under the two-bone skinning, with its lanes.
fn skinned_grid() -> Case {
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
    let dag = ClusterDag::build_with_attributes(&positions, &indices, &attributes);
    assert!(!dag.lods().is_empty(), "the skinning lanes are valid");
    Case {
        dag,
        positions,
        joints,
        weights,
        palette: pose(),
    }
}

/// The posed checks' inputs: the DAG, its mesh, its lanes, one pose.
struct Case {
    /// The DAG under its two-bone skinning.
    dag: ClusterDag,
    /// The mesh positions.
    positions: Vec<[f32; 3]>,
    /// Per-vertex dominant joints.
    joints: Vec<[u16; 4]>,
    /// Per-vertex skinning weights.
    weights: Vec<[f32; 4]>,
    /// The pose: two joint matrices.
    palette: [JointMatrix; 2],
}

impl Case {
    /// Asserts every posed vertex of `cluster` lies in `sphere`.
    fn assert_inside(&self, cluster: u32, sphere: &PosedSphere) {
        let meshlet = &self.dag.clusters.meshlets[cluster as usize];
        for &vertex in self.dag.clusters.meshlet_vertices(meshlet) {
            let point = posed_vertex(
                vertex,
                &self.positions,
                &self.joints,
                &self.weights,
                &self.palette,
            );
            assert!(
                holds(sphere, point),
                "cluster {cluster} vertex {vertex} posed outside its sphere"
            );
        }
    }
}

#[test]
fn posed_spheres_hold_the_posed_geometry_the_static_spheres_miss() {
    let case = skinned_grid();
    let skin = DagSkin {
        joints: &case.joints,
        weights: &case.weights,
    };
    let spheres = case
        .dag
        .posed_spheres(&case.positions, &skin, &case.palette)
        .expect("the pose inputs are valid");
    assert_eq!(spheres.len(), case.dag.lods().len());
    let mut static_misses = 0;
    for (cluster, sphere) in spheres.iter().enumerate() {
        case.assert_inside(cluster as u32, sphere);
        let own = &case.dag.lods[cluster].own;
        let statik = PosedSphere {
            center: own.center,
            radius: own.radius,
        };
        let meshlet = &case.dag.clusters.meshlets[cluster];
        for &vertex in case.dag.clusters.meshlet_vertices(meshlet) {
            let point = posed_vertex(
                vertex,
                &case.positions,
                &case.joints,
                &case.weights,
                &case.palette,
            );
            static_misses += usize::from(!holds(&statik, point));
        }
    }
    assert!(static_misses > 0, "the static spheres miss the posed geometry");
}

#[test]
fn posed_bvh_spheres_hold_their_clusters() {
    let case = skinned_grid();
    let skin = DagSkin {
        joints: &case.joints,
        weights: &case.weights,
    };
    let nodes = case
        .dag
        .posed_bvh_spheres(&case.positions, &skin, &case.palette)
        .expect("the pose inputs are valid");
    assert_eq!(nodes.len(), case.dag.bvh().nodes.len());
    // The clusters below each node, by the hierarchy's own ranges.
    fn below(bvh: &DagBvh, node: u32, found: &mut BTreeSet<u32>) {
        match &bvh.nodes[node as usize].children {
            BvhChildren::Nodes(range) => {
                for child in range.clone() {
                    below(bvh, child, found);
                }
            }
            BvhChildren::Clusters(range) => {
                found.extend(&bvh.clusters[range.start as usize..range.end as usize]);
            }
        }
    }
    for (index, sphere) in nodes.iter().enumerate() {
        let mut members = BTreeSet::new();
        below(case.dag.bvh(), index as u32, &mut members);
        for &cluster in &members {
            case.assert_inside(cluster, sphere);
        }
    }
}

#[test]
fn unnormalized_blends_stay_inside_the_refit() {
    let ((positions, indices), _) = flat_grid(CELLS);
    let (joints, weights) = bone_grid(CELLS);
    let weights: Vec<[f32; 4]> = weights.iter().map(|lane| lane.map(|w| w * 2.0)).collect();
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
    let palette = pose();
    let skin = DagSkin {
        joints: &joints,
        weights: &weights,
    };
    let spheres = dag
        .posed_spheres(&positions, &skin, &palette)
        .expect("unnormalized weights are a valid pose input");
    for (cluster, sphere) in spheres.iter().enumerate() {
        let meshlet = &dag.clusters.meshlets[cluster];
        for &vertex in dag.clusters.meshlet_vertices(meshlet) {
            let point = posed_vertex(vertex, &positions, &joints, &weights, &palette);
            assert!(
                holds(sphere, point),
                "cluster {cluster} vertex {vertex} posed outside its refit sphere"
            );
        }
    }
}

#[test]
fn invalid_pose_inputs_fail_closed() {
    let case = skinned_grid();
    let skin = DagSkin {
        joints: &case.joints,
        weights: &case.weights,
    };
    // A palette missing joint 1.
    assert_eq!(case.dag.posed_spheres(&case.positions, &skin, &case.palette[..1]), None);
    assert_eq!(
        case.dag.posed_bvh_spheres(&case.positions, &skin, &case.palette[..1]),
        None
    );
    // A non-finite matrix lane.
    let mut broken = case.palette;
    broken[1][0][0] = f32::NAN;
    assert_eq!(case.dag.posed_spheres(&case.positions, &skin, &broken), None);
    // Skinning lanes of another count than the positions.
    let short = DagSkin {
        joints: &case.joints[1..],
        weights: &case.weights,
    };
    assert_eq!(case.dag.posed_spheres(&case.positions, &short, &case.palette), None);
    // A non-finite position.
    let mut holed = case.positions.clone();
    holed[1] = [f32::INFINITY, 0.0, 0.0];
    assert_eq!(case.dag.posed_spheres(&holed, &skin, &case.palette), None);
}
