//! Research-only CPU experiment; no animated DAG is wired into the renderer.
//! Run: cargo test --release -p ornis-app --test cluster_dag_skinning -- --nocapture

use std::collections::{BTreeMap, HashMap};
use std::io::Write;
use std::path::PathBuf;

use glam::{Mat4, Vec3};
use ornis_animation::skinning::{blend_vertex_reference, canonical_staged_weights};
use ornis_animation::{JointTrs, SkelClip, Skeleton, compose_model_matrices, skinning_matrices};
use ornis_app::anim_wiring::{skel_clip_from_loaded, skeleton_from_loaded};
use ornis_assets::cluster_dag::{BvhChildren, ClusterDag, DagAttributes};
use ornis_gltf::LoadedMesh;

#[derive(Clone, Copy, Debug)]
struct Bounds {
    min: Vec3,
    max: Vec3,
}

impl Bounds {
    fn empty() -> Self {
        Self {
            min: Vec3::splat(f32::INFINITY),
            max: Vec3::splat(f32::NEG_INFINITY),
        }
    }
    fn include(&mut self, point: Vec3) {
        self.min = self.min.min(point);
        self.max = self.max.max(point);
    }
    fn union(&mut self, other: Self) {
        if other.min.x.is_finite() {
            self.include(other.min);
            self.include(other.max);
        }
    }
    fn contains(self, point: Vec3, tolerance: f32) -> bool {
        (point.cmpge(self.min - Vec3::splat(tolerance))
            & point.cmple(self.max + Vec3::splat(tolerance)))
        .all()
    }
    fn transform(self, matrix: Mat4) -> Self {
        let mut result = Self::empty();
        for x in [self.min.x, self.max.x] {
            for y in [self.min.y, self.max.y] {
                for z in [self.min.z, self.max.z] {
                    result.include(matrix.transform_point3(Vec3::new(x, y, z)));
                }
            }
        }
        result
    }
}

// This deliberately accepts a smaller input domain than the runtime:
// the convex-hull argument does not hold for negative weights. Reject
// malformed/zero-sum data and out-of-range indices instead of guessing.
fn positive_influences(joints: [u16; 4], weights: [f32; 4], count: usize) -> Option<Vec<usize>> {
    let sum: f32 = weights.iter().sum();
    if weights.iter().any(|w| !w.is_finite() || *w < 0.0) || !sum.is_finite() || sum <= 1e-6 {
        return None;
    }
    let weights = canonical_staged_weights(weights);
    let mut result = Vec::new();
    for lane in 0..4 {
        if weights[lane] > 0.0 {
            let joint = joints[lane] as usize;
            if joint >= count {
                return None;
            }
            result.push(joint);
        }
    }
    Some(result)
}

// Bind-space boxes of vertices with a positive influence on each joint.
fn joint_boxes(mesh: &LoadedMesh, vertices: &[u32], count: usize) -> Vec<Bounds> {
    let joints = mesh.joints.as_ref().unwrap();
    let weights = mesh.weights.as_ref().unwrap();
    let mut boxes = vec![Bounds::empty(); count];
    for &vertex in vertices {
        let index = vertex as usize;
        for joint in
            positive_influences(joints[index], weights[index], count).expect("supported influence")
        {
            boxes[joint].include(Vec3::from_array(mesh.positions[index]));
        }
    }
    boxes
}

// Union of each joint box's eight transformed corners. In exact arithmetic,
// each weighted vertex lies in this AABB because normalized nonnegative
// influences form a convex combination. This experiment does not implement
// outward rounding or supply a production floating-point error bound.
fn posed_bounds(boxes: &[Bounds], palette: &[Mat4]) -> Bounds {
    let mut result = Bounds::empty();
    for (bounds, matrix) in boxes.iter().zip(palette) {
        if bounds.min.x.is_finite() {
            result.union(bounds.transform(*matrix));
        }
    }
    result
}

fn sample_locals(skeleton: &Skeleton, clip: Option<(&SkelClip, f32)>) -> Vec<JointTrs> {
    let mut locals = skeleton.rest.to_vec();
    if let Some((clip, time)) = clip {
        let mut seen = vec![false; locals.len()];
        for track in &clip.tracks {
            let index = track.joint.index();
            if index >= locals.len() || seen[index] {
                continue;
            }
            seen[index] = true;
            let local = &mut locals[index];
            local.translation = track.translation.sample(time).unwrap_or(local.translation);
            local.rotation = track.rotation.sample(time).unwrap_or(local.rotation);
            local.scale = track.scale.sample(time).unwrap_or(local.scale);
        }
    }
    locals
}

fn palette_from_locals(skeleton: &Skeleton, locals: &[JointTrs]) -> Vec<Mat4> {
    let matrices: Vec<_> = locals
        .iter()
        .map(|local| {
            Mat4::from_scale_rotation_translation(local.scale, local.rotation, local.translation)
        })
        .collect();
    let mut models = Vec::new();
    compose_model_matrices(skeleton, &matrices, &Mat4::IDENTITY, &mut models)
        .expect("valid skeleton");
    skinning_matrices(&models, &skeleton.inverse_bind)
}

fn palette(skeleton: &Skeleton, clip: Option<(&SkelClip, f32)>) -> Vec<Mat4> {
    palette_from_locals(skeleton, &sample_locals(skeleton, clip))
}

fn skin(mesh: &LoadedMesh, palette: &[Mat4]) -> Vec<Vec3> {
    let joints = mesh.joints.as_ref().unwrap();
    let weights = mesh.weights.as_ref().unwrap();
    mesh.positions
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            let (position, _) =
                blend_vertex_reference(palette, joints[i], weights[i], p, [0.0, 1.0, 0.0]);
            Vec3::from_array(position)
        })
        .collect()
}

fn position_key(p: [f32; 3]) -> [u32; 3] {
    p.map(|v| if v == 0.0 { 0 } else { v.to_bits() })
}

#[test]
fn coincident_vertices_can_separate_and_negative_weights_break_convexity() {
    let matrices = [Mat4::IDENTITY, Mat4::from_translation(Vec3::X)];
    let deform = |joints, weights| {
        Vec3::from_array(
            blend_vertex_reference(&matrices, joints, weights, [0.0; 3], [0.0, 1.0, 0.0]).0,
        )
    };
    let first = deform([0, 0, 0, 0], [1.0, 0.0, 0.0, 0.0]);
    let second = deform([1, 0, 0, 0], [1.0, 0.0, 0.0, 0.0]);
    assert_eq!((second - first).length(), 1.0);
    let negative = [2.0, -1.0, 0.0, 0.0];
    assert!(positive_influences([0, 1, 0, 0], negative, 2).is_none());
    assert_eq!(deform([0, 1, 0, 0], negative), -Vec3::X);
    assert!(positive_influences([2, 0, 0, 0], [1.0, 0.0, 0.0, 0.0], 2).is_none());
    assert!(positive_influences([0; 4], [0.0; 4], 2).is_none());
}

type Pose = (String, Vec<Mat4>);

fn sampled_poses(model: &ornis_gltf::Model, skeleton: &Skeleton) -> Vec<Pose> {
    let mut poses = vec![("rest".to_owned(), palette(skeleton, None))];
    for name in ["Idle_Loop", "Dance_Loop", "Sprint_Loop"] {
        let source = model
            .skel_clips
            .iter()
            .find(|clip| clip.name == name)
            .expect("clip");
        let clip = skel_clip_from_loaded(source, &HashMap::new());
        for fraction in [0.0, 0.37, 0.73] {
            poses.push((
                format!("{name}@{fraction}"),
                palette(skeleton, Some((&clip, clip.duration * fraction))),
            ));
        }
    }
    poses
}

fn build_boxes(mesh: &LoadedMesh, dag: &ClusterDag, count: usize) -> Vec<Vec<Bounds>> {
    let clusters = dag.clusters();
    clusters
        .meshlets
        .iter()
        .map(|cluster| {
            let start = cluster.vertex_offset as usize;
            let end = start + cluster.vertex_count as usize;
            let vertices = &clusters.vertices[start..end];
            assert!(
                vertices
                    .iter()
                    .all(|&index| (index as usize) < mesh.positions.len())
            );
            joint_boxes(mesh, vertices, count)
        })
        .collect()
}

fn removed_vertices(dag: &ClusterDag) -> usize {
    let clusters = dag.clusters();
    assert!(clusters.levels.len() > 1, "fixture must simplify");
    let indices = |level| {
        clusters
            .level(level)
            .unwrap()
            .iter()
            .flat_map(|c| clusters.corners(c))
            .flatten()
            .collect::<std::collections::BTreeSet<_>>()
    };
    let finest = indices(0);
    let last = indices(clusters.levels.len() - 1);
    let removed = finest.difference(&last).count();
    assert!(removed > 0, "simplification must remove vertices");
    removed
}

fn child_bounds(
    dag: &ClusterDag,
    index: usize,
    nodes: &[Bounds],
    clusters: &[Bounds],
) -> Vec<Bounds> {
    let bvh = dag.bvh();
    match &bvh.nodes[index].children {
        BvhChildren::Nodes(range) => range.clone().map(|child| nodes[child as usize]).collect(),
        BvhChildren::Clusters(range) => range
            .clone()
            .map(|member| clusters[bvh.clusters[member as usize] as usize])
            .collect(),
    }
}

fn check_refit(dag: &ClusterDag, clusters: &[Bounds]) {
    let mut nodes = vec![Bounds::empty(); dag.bvh().nodes.len()];
    for index in (0..nodes.len()).rev() {
        for child in child_bounds(dag, index, &nodes, clusters) {
            nodes[index].union(child);
        }
    }
    for index in 0..nodes.len() {
        for child in child_bounds(dag, index, &nodes, clusters) {
            assert!(
                nodes[index].contains(child.min, 1e-4) && nodes[index].contains(child.max, 1e-4)
            );
        }
    }
}

fn check_pose(
    mesh: &LoadedMesh,
    dag: &ClusterDag,
    boxes: &[Vec<Bounds>],
    pose: &Pose,
    primitive: usize,
) -> (Vec<Vec3>, usize) {
    let (name, palette) = pose;
    let skinned = skin(mesh, palette);
    let clusters = dag.clusters();
    let mut dynamic = Vec::new();
    let mut static_misses = 0usize;
    for (index, cluster) in clusters.meshlets.iter().enumerate() {
        let bounds = posed_bounds(&boxes[index], palette);
        for vertex in clusters.corners(cluster).flatten() {
            let point = skinned[vertex as usize];
            assert!(
                bounds.contains(point, 1e-4),
                "primitive={primitive} pose={name} cluster={index} vertex={vertex}"
            );
            if point.distance(Vec3::from_array(cluster.center)) > cluster.radius + 1e-4 {
                static_misses += 1;
            }
        }
        dynamic.push(bounds);
    }
    check_refit(dag, &dynamic);
    (skinned, static_misses)
}

fn check_primitive(
    mesh: &LoadedMesh,
    skeleton: &Skeleton,
    poses: &[Pose],
    primitive: usize,
) -> Vec<Vec<Vec3>> {
    assert!(mesh.morph_targets.is_empty(), "experiment excludes morphs");
    assert_eq!(mesh.positions.len(), mesh.joints.as_ref().unwrap().len());
    assert_eq!(mesh.positions.len(), mesh.weights.as_ref().unwrap().len());
    let dag = ClusterDag::build_with_attributes(
        &mesh.positions,
        &mesh.indices,
        &DagAttributes {
            normals: mesh.normals.as_deref(),
            uvs: mesh.uvs.as_deref(),
            skin: None,
        },
    );
    let boxes = build_boxes(mesh, &dag, skeleton.parents.len());
    let removed = removed_vertices(&dag);
    let outcomes: Vec<_> = poses
        .iter()
        .map(|pose| check_pose(mesh, &dag, &boxes, pose, primitive))
        .collect();
    let summaries: Vec<_> = poses
        .iter()
        .zip(&outcomes)
        .map(|((name, _), (_, misses))| format!("{name}:{misses}"))
        .collect();
    writeln!(std::io::stderr(), "::notice title=Cluster DAG skinning::primitive={primitive} clusters={} removed_vertices={removed} static_sphere_corner_misses={}", dag.clusters().meshlets.len(), summaries.join(",")).expect("write diagnostics");
    outcomes.into_iter().map(|(skinned, _)| skinned).collect()
}

fn report_shared_positions(meshes: &[&LoadedMesh], poses: &[Pose], skinned: &[Vec<Vec<Vec3>>]) {
    let mut points = BTreeMap::<[u32; 3], Vec<usize>>::new();
    for (i, &p) in meshes[0].positions.iter().enumerate() {
        points.entry(position_key(p)).or_default().push(i);
    }
    let mut pairs = Vec::new();
    for (j, &p) in meshes[1].positions.iter().enumerate() {
        if let Some(indices) = points.get(&position_key(p)) {
            pairs.extend(indices.iter().map(|&i| (i, j)));
        }
    }
    assert!(!pairs.is_empty(), "fixture should have shared positions");
    let mut summaries = Vec::new();
    for (pose, (name, _)) in poses.iter().enumerate() {
        let max_gap = pairs
            .iter()
            .map(|&(a, b)| skinned[0][pose][a].distance(skinned[1][pose][b]))
            .fold(0.0_f32, f32::max);
        summaries.push(format!("{name}:{max_gap:.8}"));
    }
    writeln!(
        std::io::stderr(),
        "::notice title=Cluster DAG skinning::cross_primitive coincident_pairs={} max_gap={}",
        pairs.len(),
        summaries.join(",")
    )
    .expect("write diagnostics");
}

#[test]
fn mannequin_sampled_poses_probe_skinning_and_bounds() {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/starter/ual1_standard.glb");
    let model = ornis_gltf::load_path(&path).expect("load mannequin");
    assert_eq!(model.primitives.len(), 2);
    assert_eq!(model.primitives[0].node, model.primitives[1].node);
    let node = &model.nodes[model.primitives[0].node.index()];
    let skeleton = skeleton_from_loaded(&model.skins[node.skin.expect("skin")]);
    let poses = sampled_poses(&model, &skeleton);
    let meshes: Vec<_> = model
        .primitives
        .iter()
        .map(|primitive| &primitive.mesh)
        .collect();
    let skinned: Vec<_> = meshes
        .iter()
        .enumerate()
        .map(|(i, mesh)| check_primitive(mesh, &skeleton, &poses, i))
        .collect();
    report_shared_positions(&meshes, &poses, &skinned);
}

#[path = "cluster_dag_skinning/skin_quality/mod.rs"]
mod skin_quality;
