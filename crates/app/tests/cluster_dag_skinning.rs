//! Research-only CPU experiment; no animated DAG is wired into the renderer.
//! Run: cargo test --release -p ornis-app --test cluster_dag_skinning -- --nocapture

use std::collections::{BTreeMap, HashMap};
use std::io::Write;
use std::path::PathBuf;

use glam::{Mat4, Vec3};
use ornis_animation::skinning::{blend_vertex_reference, canonical_staged_weights};
use ornis_animation::{SkelClip, Skeleton, compose_model_matrices, skinning_matrices};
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

fn palette(skeleton: &Skeleton, clip: Option<(&SkelClip, f32)>) -> Vec<Mat4> {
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

#[test]
fn mannequin_sampled_poses_probe_skinning_and_bounds() {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/starter/ual1_standard.glb");
    let model = ornis_gltf::load_path(&path).expect("load mannequin");
    assert_eq!(model.primitives.len(), 2);
    assert_eq!(model.primitives[0].node, model.primitives[1].node);
    let node = &model.nodes[model.primitives[0].node.index()];
    let skeleton = skeleton_from_loaded(&model.skins[node.skin.expect("skin")]);
    let mut poses = vec![("rest".to_owned(), palette(&skeleton, None))];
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
                palette(&skeleton, Some((&clip, clip.duration * fraction))),
            ));
        }
    }
    let mut all_skinned = Vec::new();
    for (primitive, data) in model.primitives.iter().enumerate() {
        let mesh = &data.mesh;
        assert!(mesh.morph_targets.is_empty(), "experiment excludes morphs");
        assert_eq!(mesh.positions.len(), mesh.joints.as_ref().unwrap().len());
        assert_eq!(mesh.positions.len(), mesh.weights.as_ref().unwrap().len());
        let dag = ClusterDag::build_with_attributes(
            &mesh.positions,
            &mesh.indices,
            &DagAttributes {
                normals: mesh.normals.as_deref(),
                uvs: mesh.uvs.as_deref(),
            },
        );
        let clusters = dag.clusters();
        assert!(clusters.levels.len() > 1, "fixture must simplify");
        let mut boxes = Vec::new();
        for cluster in &clusters.meshlets {
            let start = cluster.vertex_offset as usize;
            let end = start + cluster.vertex_count as usize;
            let vertices = &clusters.vertices[start..end];
            assert!(
                vertices
                    .iter()
                    .all(|&index| (index as usize) < mesh.positions.len())
            );
            boxes.push(joint_boxes(mesh, vertices, skeleton.parents.len()));
        }
        let finest = clusters
            .level(0)
            .unwrap()
            .iter()
            .flat_map(|c| clusters.corners(c))
            .flatten()
            .collect::<std::collections::BTreeSet<_>>();
        let last = clusters
            .level(clusters.levels.len() - 1)
            .unwrap()
            .iter()
            .flat_map(|c| clusters.corners(c))
            .flatten()
            .collect::<std::collections::BTreeSet<_>>();
        let removed = finest.difference(&last).count();
        assert!(removed > 0, "simplification must remove vertices");
        let mut skinned_poses = Vec::new();
        for (name, palette) in &poses {
            let skinned = skin(mesh, palette);
            let mut dynamic = Vec::new();
            let mut static_misses = 0usize;
            for (index, cluster) in clusters.meshlets.iter().enumerate() {
                let bounds = posed_bounds(&boxes[index], palette);
                for triangle in clusters.corners(cluster) {
                    for vertex in triangle {
                        let point = skinned[vertex as usize];
                        assert!(
                            bounds.contains(point, 1e-4),
                            "primitive={primitive} pose={name} cluster={index} vertex={vertex}"
                        );
                        if point.distance(Vec3::from_array(cluster.center)) > cluster.radius + 1e-4
                        {
                            static_misses += 1;
                        }
                    }
                }
                dynamic.push(bounds);
            }
            let bvh = dag.bvh();
            let mut nodes = vec![Bounds::empty(); bvh.nodes.len()];
            for index in (0..bvh.nodes.len()).rev() {
                match &bvh.nodes[index].children {
                    BvhChildren::Nodes(range) => {
                        for child in range.clone() {
                            let b = nodes[child as usize];
                            nodes[index].union(b);
                        }
                    }
                    BvhChildren::Clusters(range) => {
                        for member in range.clone() {
                            nodes[index].union(dynamic[bvh.clusters[member as usize] as usize]);
                        }
                    }
                }
            }
            for (index, node) in bvh.nodes.iter().enumerate() {
                match &node.children {
                    BvhChildren::Nodes(range) => {
                        for child in range.clone() {
                            let b = nodes[child as usize];
                            assert!(
                                nodes[index].contains(b.min, 1e-4)
                                    && nodes[index].contains(b.max, 1e-4)
                            );
                        }
                    }
                    BvhChildren::Clusters(range) => {
                        for member in range.clone() {
                            let b = dynamic[bvh.clusters[member as usize] as usize];
                            assert!(
                                nodes[index].contains(b.min, 1e-4)
                                    && nodes[index].contains(b.max, 1e-4)
                            );
                        }
                    }
                }
            }
            writeln!(
                std::io::stderr(),
                "skin primitive={primitive} pose={name} clusters={} removed_vertices={removed} static_sphere_corner_misses={static_misses}",
                clusters.meshlets.len()
            ).expect("write diagnostics");
            skinned_poses.push(skinned);
        }
        all_skinned.push(skinned_poses);
    }
    let meshes: Vec<_> = model.primitives.iter().map(|p| &p.mesh).collect();
    let mut points = BTreeMap::<[u32; 3], Vec<usize>>::new();
    for (i, &p) in meshes[0].positions.iter().enumerate() {
        points.entry(position_key(p)).or_default().push(i);
    }
    let mut pairs = Vec::new();
    for (j, &p) in meshes[1].positions.iter().enumerate() {
        if let Some(indices) = points.get(&position_key(p)) {
            for &i in indices {
                pairs.push((i, j));
            }
        }
    }
    assert!(!pairs.is_empty(), "fixture should have shared positions");
    for (pose, (name, _)) in poses.iter().enumerate() {
        let max_gap = pairs
            .iter()
            .map(|&(a, b)| all_skinned[0][pose][a].distance(all_skinned[1][pose][b]))
            .fold(0.0_f32, f32::max);
        writeln!(
            std::io::stderr(),
            "skin cross_primitive pose={name} coincident_pairs={} max_gap={max_gap:.8}",
            pairs.len()
        )
        .expect("write diagnostics");
    }
}
