//! Posed bounds: containment under a pose, where the static bounds fail.

use std::collections::BTreeSet;

use super::skin::bone_grid;
use super::*;

/// Rounding slack of the containment checks.
const SLACK: f32 = 1.0e-5;

/// A weight sum at or below the runtime's normalization threshold.
const TINY_SUM: f32 = 1.0e-7;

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

/// Identity.
const IDENTITY: JointMatrix = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

/// Translated far from the origin.
const SHIFTED: JointMatrix = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [1000.0, -500.0, 250.0, 1.0],
];

/// Scaled by two in x (reflected), halved in y and z.
const MIRRORED: JointMatrix = [
    [-2.0, 0.0, 0.0, 0.0],
    [0.0, 0.5, 0.0, 0.0],
    [0.0, 0.0, 0.5, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

/// Quarter turn about Z, moved aside.
const TURNED: JointMatrix = [
    [0.0, 1.0, 0.0, 0.0],
    [-1.0, 0.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [10.0, 20.0, 30.0, 1.0],
];

/// The four-joint pose: identity, far translation, mirrored scale, turn.
fn blend_pose() -> Vec<JointMatrix> {
    vec![IDENTITY, SHIFTED, MIRRORED, TURNED]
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
    for (&weight, &joint) in weights.iter().zip(&joints) {
        if weight > 0.0 {
            let matrix = &palette[joint as usize];
            let scale = weight / sum;
            let turned = |lane: usize| {
                matrix[0][lane] * position[0]
                    + matrix[1][lane] * position[1]
                    + matrix[2][lane] * position[2]
                    + matrix[3][lane]
            };
            point[0] += scale * turned(0);
            point[1] += scale * turned(1);
            point[2] += scale * turned(2);
        }
    }
    point
}

/// Whether `sphere` holds `point` (with a rounding slack).
fn holds(sphere: &PosedSphere, point: [f32; 3]) -> bool {
    let offset = [
        point[0] - sphere.center[0],
        point[1] - sphere.center[1],
        point[2] - sphere.center[2],
    ];
    let distance = offset.iter().map(|lane| lane * lane).sum::<f32>().sqrt();
    distance <= sphere.radius + SLACK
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
    /// The pose: one matrix per joint index.
    palette: Vec<JointMatrix>,
}

impl Case {
    /// The case's skinning lanes.
    fn skin(&self) -> DagSkin<'_> {
        DagSkin {
            joints: &self.joints,
            weights: &self.weights,
        }
    }

    /// The posed spheres: of the clusters (`nodes` false) or the
    /// hierarchy (the pose inputs are valid).
    fn refit(&self, nodes: bool) -> Vec<PosedSphere> {
        let skin = self.skin();
        let result = if nodes {
            self.dag
                .posed_bvh_spheres(&self.positions, &skin, &self.palette)
        } else {
            self.dag
                .posed_spheres(&self.positions, &skin, &self.palette)
        };
        result.expect("the pose inputs are valid")
    }

    /// The posed vertex `vertex` under the case's pose.
    fn posed_point(&self, vertex: u32) -> [f32; 3] {
        let at = vertex as usize;
        skinned(
            self.positions[at],
            self.joints[at],
            self.weights[at],
            &self.palette,
        )
    }

    /// Asserts every posed vertex of `cluster` lies in `sphere`.
    fn assert_inside(&self, cluster: u32, sphere: &PosedSphere) {
        let meshlet = &self.dag.clusters.meshlets[cluster as usize];
        for &vertex in self.dag.clusters.meshlet_vertices(meshlet) {
            let point = self.posed_point(vertex);
            assert!(
                holds(sphere, point),
                "cluster {cluster} vertex {vertex} posed outside its sphere"
            );
        }
    }

    /// Asserts every cluster's posed vertices lie in their spheres.
    fn assert_all_inside(&self, spheres: &[PosedSphere]) {
        for (cluster, sphere) in spheres.iter().enumerate() {
            self.assert_inside(cluster as u32, sphere);
        }
    }

    /// How many posed vertices fall outside their cluster's bind sphere.
    fn static_misses(&self) -> usize {
        let mut misses = 0;
        for (cluster, lod) in self.dag.lods().iter().enumerate() {
            let statik = PosedSphere {
                center: lod.own.center,
                radius: lod.own.radius,
            };
            let meshlet = &self.dag.clusters.meshlets[cluster];
            for &vertex in self.dag.clusters.meshlet_vertices(meshlet) {
                misses += usize::from(!holds(&statik, self.posed_point(vertex)));
            }
        }
        misses
    }
}

/// The DAG of the flat grid under the two-bone skinning with `weights`.
fn skinned_case(weights: Vec<[f32; 4]>) -> Case {
    let ((positions, indices), _) = flat_grid(CELLS);
    let (joints, _) = bone_grid(CELLS);
    let dag = ClusterDag::build_with_attributes(
        &positions,
        &indices,
        &DagAttributes {
            normals: None,
            uvs: None,
            skin: Some(DagSkin {
                joints: &joints,
                weights: &weights,
            }),
        },
    );
    assert!(!dag.lods().is_empty(), "the skinning lanes are valid");
    Case {
        dag,
        positions,
        joints,
        weights,
        palette: pose().to_vec(),
    }
}

/// The `bone_grid` case: the flat grid under its two-bone skinning.
fn skinned_grid() -> Case {
    let (_, weights) = bone_grid(CELLS);
    skinned_case(weights)
}

/// Blending patterns cycled over the grid's vertices: joints and
/// weights, varied and partly unnormalized.
const BLEND_PATTERNS: [([u16; 4], [f32; 4]); 4] = [
    ([0, 1, 2, 3], [2.0, 1.0, 1.0, 0.0]),
    ([3, 2, 1, 0], [1.0, 1.0, 1.0, 1.0]),
    ([1, 1, 2, 3], [1.0, 0.0, 2.0, 1.0]),
    ([2, 3, 0, 1], [1.0, 2.0, 1.0, 2.0]),
];

/// The DAG of the flat grid under four-joint blending: every vertex
/// blends two to four joints.
fn blend_grid() -> Case {
    let ((positions, indices), _) = flat_grid(CELLS);
    let (joints, weights): (Vec<[u16; 4]>, Vec<[f32; 4]>) = (0..positions.len())
        .map(|vertex| BLEND_PATTERNS[vertex % BLEND_PATTERNS.len()])
        .unzip();
    let dag = ClusterDag::build_with_attributes(
        &positions,
        &indices,
        &DagAttributes {
            normals: None,
            uvs: None,
            skin: Some(DagSkin {
                joints: &joints,
                weights: &weights,
            }),
        },
    );
    let palette = blend_pose();
    assert!(!dag.lods().is_empty(), "the skinning lanes are valid");
    Case {
        dag,
        positions,
        joints,
        weights,
        palette,
    }
}

/// Asserts a refit call failed closed.
fn assert_none(result: Option<Vec<PosedSphere>>) {
    assert_eq!(result, None);
}

/// Asserts the refit fails closed for skinning `weights` over the case.
fn assert_weights_none(case: &Case, weights: &[[f32; 4]]) {
    let skin = DagSkin {
        joints: &case.joints,
        weights,
    };
    assert_none(
        case.dag
            .posed_spheres(&case.positions, &skin, &case.palette),
    );
}

#[test]
fn posed_spheres_hold_the_posed_geometry_the_static_spheres_miss() {
    let case = skinned_grid();
    let spheres = case.refit(false);
    assert_eq!(spheres.len(), case.dag.lods().len());
    case.assert_all_inside(&spheres);
    assert!(
        case.static_misses() > 0,
        "the static spheres miss the posed geometry"
    );
}

#[test]
fn blended_vertices_stay_inside_the_refit() {
    let case = blend_grid();
    case.assert_all_inside(&case.refit(false));
    assert!(
        case.static_misses() > 0,
        "the static spheres miss the blended geometry"
    );
}

#[test]
fn posed_bvh_spheres_hold_their_clusters() {
    let case = skinned_grid();
    let nodes = case.refit(true);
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

/// Weights scaled by two: the runtime blending in `skinned` normalizes,
/// and the refit reads only which lanes are positive, so the same
/// spheres bound the same posed geometry.
#[test]
fn scaled_weights_stay_inside_the_refit() {
    let (_, weights) = bone_grid(CELLS);
    let weights: Vec<[f32; 4]> = weights.iter().map(|lane| lane.map(|w| w * 2.0)).collect();
    let case = skinned_case(weights);
    case.assert_all_inside(&case.refit(false));
}

#[test]
fn invalid_pose_inputs_fail_closed() {
    let case = skinned_grid();
    let skin = case.skin();
    // A palette missing joint 1.
    assert_none(
        case.dag
            .posed_spheres(&case.positions, &skin, &case.palette[..1]),
    );
    assert_none(
        case.dag
            .posed_bvh_spheres(&case.positions, &skin, &case.palette[..1]),
    );
    // A non-finite matrix lane.
    let mut broken = case.palette.clone();
    broken[1][0][0] = f32::NAN;
    assert_none(case.dag.posed_spheres(&case.positions, &skin, &broken));
    // A palette matrix overflowing the bounds to inf.
    let mut huge = case.palette.clone();
    huge[0][0][0] = f32::MAX;
    assert_none(case.dag.posed_spheres(&case.positions, &skin, &huge));
    // Skinning lanes of another count than the positions.
    let short = DagSkin {
        joints: &case.joints[1..],
        weights: &case.weights,
    };
    assert_none(
        case.dag
            .posed_spheres(&case.positions, &short, &case.palette),
    );
    // A non-finite position.
    let mut holed = case.positions.clone();
    holed[1] = [f32::INFINITY, 0.0, 0.0];
    assert_none(case.dag.posed_spheres(&holed, &skin, &case.palette));
    // Weight lanes the runtime would not normalize as-is.
    let mut negative = case.weights.clone();
    negative[0][0] = -1.0;
    assert_weights_none(&case, &negative);
    let mut zeroed = case.weights.clone();
    zeroed[0] = [0.0, 0.0, 0.0, 0.0];
    assert_weights_none(&case, &zeroed);
    let mut nanned = case.weights.clone();
    nanned[0][1] = f32::NAN;
    assert_weights_none(&case, &nanned);
    let mut tiny = case.weights.clone();
    tiny[0] = [0.0, TINY_SUM, 0.0, 0.0];
    assert_weights_none(&case, &tiny);
    let mut overflowing = case.weights.clone();
    overflowing[0] = [f32::MAX, f32::MAX, 0.0, 0.0];
    assert_weights_none(&case, &overflowing);
    // Positions (with their lanes) shorter than the DAG's indices.
    let truncated = &case.positions[..case.positions.len() - 1];
    let short_skin = DagSkin {
        joints: &case.joints[..truncated.len()],
        weights: &case.weights[..truncated.len()],
    };
    assert_none(
        case.dag
            .posed_spheres(truncated, &short_skin, &case.palette),
    );
}

#[test]
fn zero_weight_lanes_may_reference_missing_joints() {
    let case = skinned_grid();
    let mut joints = case.joints.clone();
    let mut weights = case.weights.clone();
    for (joint, weight) in joints.iter_mut().zip(&mut weights) {
        joint[3] = 7;
        weight[3] = 0.0;
    }
    let skin = DagSkin {
        joints: &joints,
        weights: &weights,
    };
    let spheres = case
        .dag
        .posed_spheres(&case.positions, &skin, &case.palette)
        .expect("zero-weight lanes do not constrain the palette");
    assert_eq!(spheres, case.refit(false));
}

#[test]
fn empty_dag_refits_to_empty() {
    let dag = ClusterDag::build(&[], &[]);
    let skin = DagSkin {
        joints: &[],
        weights: &[],
    };
    assert_eq!(dag.posed_spheres(&[], &skin, &[]), Some(Vec::new()));
    assert_eq!(dag.posed_bvh_spheres(&[], &skin, &[]), Some(Vec::new()));
}

/// The group key of a bind sphere, as the refit groups by it.
fn sphere_bits(sphere: &LodSphere) -> ([u32; 3], u32, u32) {
    (
        sphere.center.map(f32::to_bits),
        sphere.radius.to_bits(),
        sphere.error.to_bits(),
    )
}

/// The skinned grid's posed LODs under its pose.
fn posed_grid_lods(case: &Case) -> Vec<ClusterLod> {
    let skin = case.skin();
    case.dag
        .posed_lods(&case.positions, &skin, &case.palette)
        .expect("the pose inputs are valid")
}

#[test]
fn posed_lods_mirror_the_bind_structure() {
    let case = skinned_grid();
    let posed = posed_grid_lods(&case);
    let bind = case.dag.lods();
    assert_eq!(posed.len(), bind.len());
    let level0 = case.dag.level(0).expect("level 0 exists");
    for (index, (got, want)) in posed.iter().zip(bind).enumerate() {
        let cluster = u32::try_from(index).expect("cluster index fits u32");
        if level0.contains(&cluster) {
            assert_eq!(got.own.error, 0.0, "level-0 own error stays zero");
        }
        assert!(got.own.center.iter().all(|lane| lane.is_finite()));
        assert!(got.own.radius.is_finite() && got.own.error.is_finite());
        if want.parent.error.is_infinite() {
            assert!(
                got.parent.error.is_infinite(),
                "a root parent stays infinite"
            );
            assert_eq!(got.parent.center, got.own.center);
            assert_eq!(got.parent.radius, got.own.radius);
        } else {
            assert!(
                got.parent.error.is_finite() && got.parent.error >= 0.0,
                "posed parent error is sane"
            );
            assert!(got.own.error >= 0.0, "posed own error is sane");
        }
    }
}

#[test]
fn posed_lods_share_group_errors() {
    let case = skinned_grid();
    let posed = posed_grid_lods(&case);
    let bind = case.dag.lods();
    let mut groups: std::collections::BTreeMap<([u32; 3], u32, u32), f32> =
        std::collections::BTreeMap::new();
    for (want, got) in bind.iter().zip(&posed) {
        if !want.parent.error.is_finite() {
            continue;
        }
        if let Some(previous) = groups.insert(sphere_bits(&want.parent), got.parent.error) {
            assert_eq!(
                previous, got.parent.error,
                "group members share the posed parent error"
            );
        }
    }
    assert!(!groups.is_empty(), "the grid DAG has simplified groups");
    let level0 = case.dag.level(0).expect("level 0 exists");
    for (index, (want, got)) in bind.iter().zip(&posed).enumerate() {
        let cluster = u32::try_from(index).expect("cluster index fits u32");
        if !level0.contains(&cluster) {
            assert_eq!(
                groups.get(&sphere_bits(&want.own)),
                Some(&got.own.error),
                "produced clusters carry their group's posed error as own"
            );
        }
    }
}

#[test]
fn posed_lods_follow_the_pose() {
    let case = skinned_grid();
    let posed = posed_grid_lods(&case);
    let bind = case.dag.lods();
    assert!(
        posed
            .iter()
            .zip(bind)
            .any(|(got, want)| got.parent.center != want.parent.center
                || got.parent.radius != want.parent.radius),
        "a turned joint moves some posed parent sphere"
    );
    // A rigid turn preserves distances, so the errors can match
    // the bind ones. A blended pose bends the surface itself —
    // the single-joint grid above only transforms affinely, flat
    // to flat, keeping every deviation at zero — so its errors
    // cannot match.
    let blended = blend_grid();
    let skin = blended.skin();
    let posed_blend = blended
        .dag
        .posed_lods(&blended.positions, &skin, &blended.palette)
        .expect("the blended pose inputs are valid");
    // TEMP-DIAG (remove before merge): surface the actual errors.
    let blend_bind = blended.dag.lods();
    let finite = |lods: &[ClusterLod]| {
        lods.iter()
            .map(|lod| lod.parent.error)
            .filter(|error| error.is_finite())
            .count()
    };
    let peak = |lods: &[ClusterLod]| {
        lods.iter()
            .map(|lod| lod.parent.error)
            .filter(|error| error.is_finite())
            .fold(0.0f32, f32::max)
    };
    let differing = posed_blend
        .iter()
        .zip(blend_bind)
        .filter(|(got, want)| got.parent.error != want.parent.error)
        .count();
    eprintln!(
        "TEMP-DIAG bind finite={} peak={} blend finite={} peak={} differing={} skinned peak={}",
        finite(blend_bind),
        peak(blend_bind),
        finite(&posed_blend),
        peak(&posed_blend),
        differing,
        peak(&posed),
    );
    assert!(
        posed_blend
            .iter()
            .zip(blended.dag.lods())
            .any(|(got, want)| {
                got.parent.error.is_finite() && got.parent.error != want.parent.error
            }),
        "a blended pose changes some posed parent error"
    );
}

#[test]
fn posed_lods_fail_closed() {
    let case = skinned_grid();
    let skin = case.skin();
    assert!(
        case.dag
            .posed_lods(&case.positions, &skin, &case.palette[..1])
            .is_none(),
        "a palette short of a referenced joint"
    );
    let mut bad = case.palette.clone();
    bad[1][0][0] = f32::NAN;
    assert!(
        case.dag.posed_lods(&case.positions, &skin, &bad).is_none(),
        "a non-finite matrix lane"
    );
    let weights = vec![[TINY_SUM, 0.0, 0.0, 0.0]; case.positions.len()];
    let lanes = DagSkin {
        joints: &case.joints,
        weights: &weights,
    };
    assert!(
        case.dag
            .posed_lods(&case.positions, &lanes, &case.palette)
            .is_none(),
        "a weight sum at the runtime threshold"
    );
}
