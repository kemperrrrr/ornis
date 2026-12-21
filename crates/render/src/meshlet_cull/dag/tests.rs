//! Host checks of the DAG geometry (#385): the flattened levels, the
//! view's LOD scale, the reference's LOD cut against the DAG's own CPU
//! selection, and the walk's seeds.

use std::collections::BTreeSet;

use glam::{Mat4, Vec2, Vec3};
use ornis_assets::cluster_dag::{ClusterDag, ClusterLod, DagView, GPU_LEAF_BIT};
use ornis_assets::meshlets::MeshletSet;

use super::seeds::{MAX_SEEDS, walk_seeds};
use super::{CLUSTER_LOD_THRESHOLD, cluster_dag_meshlets, has_lod_cut, meshlets_in_bounds};
use crate::cluster_lod::cluster_lod_scale;
use crate::meshlet_cull::reference::{
    MeshletPair, MeshletReferenceInput, meshlet_cull_dag_reference, meshlet_cull_dag_ties,
};
use crate::meshlet_cull::{MeshletView, meshlet_lod_scale};

/// Vertical field of view of the test views (90°: `tan(fov / 2) = 1`).
const FOV_Y: f32 = std::f32::consts::FRAC_PI_2;
/// Height of the test target in pixels.
const HEIGHT: u32 = 1080;

/// The DAG of a unit sphere fine enough for several levels.
fn sphere_dag() -> ClusterDag {
    let (positions, indices) = crate::mesh::sphere_soup(1.0, 64, 48);
    ClusterDag::build(&positions, &indices)
}

/// The test projection ([`FOV_Y`], square) and the look from `eye`
/// towards the origin.
fn camera(eye: Vec3) -> [Mat4; 2] {
    [
        glam::camera::rh::proj::directx::perspective(FOV_Y, 1.0, 0.1, 100.0),
        glam::camera::rh::view::look_at_mat4(eye, Vec3::ZERO, Vec3::Y),
    ]
}

/// A view from `eye` towards the origin, its LOD scale for [`HEIGHT`].
fn view_from(eye: Vec3) -> MeshletView {
    let [proj, look] = camera(eye);
    let view_proj = proj * look;
    MeshletView {
        lod_scale: meshlet_lod_scale(view_proj, HEIGHT, CLUSTER_LOD_THRESHOLD),
        ..MeshletView::of_camera(view_proj, false)
    }
}

#[test]
fn every_cluster_lands_in_the_first_level() {
    let dag = sphere_dag();
    let clusters = dag.clusters().meshlets.len() as u32;
    assert!(dag.clusters().levels.len() > 2, "several DAG levels");
    let set = cluster_dag_meshlets(&dag, 3).expect("the clusters fit");
    assert_eq!(
        set.levels,
        [0..clusters, clusters..clusters, clusters..clusters]
    );
    assert_eq!(
        set.meshlets,
        dag.clusters().meshlets,
        "meshlet i is cluster i"
    );
    let first = cluster_dag_meshlets(&dag, 0)
        .expect("the clusters fit")
        .levels;
    assert_eq!(first.len(), 1, "at least one level");
    assert_eq!(first[0], 0..clusters, "every cluster in it");
}

#[test]
fn the_view_s_lod_scale_is_the_field_of_view_s() {
    // A rotated, offset view: the scale comes from the projection alone.
    let view = view_from(Vec3::new(3.0, 4.0, -7.0));
    let scale = meshlet_lod_scale(view.view_proj, HEIGHT, CLUSTER_LOD_THRESHOLD);
    assert_eq!(view.lod_scale, scale, "the view's own scale");
    assert_fov_scale(view.view_proj, "rotated");
    let unset = MeshletView::of_camera(Mat4::IDENTITY, false);
    assert_eq!(unset.lod_scale, None, "no LOD scale until asked");
}

/// The LOD scale of `view_proj` against the field of view's: they agree
/// to `f32` rounding.
fn assert_fov_scale(view_proj: Mat4, what: &str) {
    let expected = cluster_lod_scale(HEIGHT as f32, FOV_Y, CLUSTER_LOD_THRESHOLD);
    let scale = meshlet_lod_scale(view_proj, HEIGHT, CLUSTER_LOD_THRESHOLD)
        .unwrap_or_else(|| panic!("{what}: a perspective view has a LOD scale"));
    assert!(
        (scale - expected).abs() <= expected * 1.0e-5,
        "{what}: {scale} against {expected}"
    );
}

/// A TAA jitter and an off-centre projection move the clip `x`/`y` rows
/// along the clip `w` row (the `y` row reads the depth, `P[1][2]`): the
/// LOD scale stays the field of view's, as `cluster_lod_scale` gives it
/// for the same camera. The length of the `y` row alone would grow with
/// the offset.
#[test]
fn jitter_and_an_off_centre_projection_keep_the_lod_scale() {
    let [proj, look] = camera(Vec3::new(3.0, 4.0, -7.0));
    let view_proj = proj * look;
    let extent = (HEIGHT, HEIGHT);
    let jittered = crate::antialias::jittered_projection(view_proj, Vec2::new(0.37, -0.41), extent);
    assert_fov_scale(jittered, "jittered");
    let mut off_centre = proj;
    off_centre.z_axis.x += 0.25;
    off_centre.z_axis.y -= 0.4;
    assert_fov_scale(off_centre * look, "off-centre");
    let row = glam::Vec4::truncate((off_centre * look).row(1)).length();
    assert!(row > 1.05, "the offset shows in the y row's length ({row})");
}

#[test]
fn no_lod_scale_without_a_perspective_or_a_target() {
    let perspective = view_from(Vec3::new(0.0, 0.0, 5.0)).view_proj;
    let threshold = CLUSTER_LOD_THRESHOLD;
    let orthographic =
        glam::camera::rh::proj::directx::orthographic(-1.0, 1.0, -1.0, 1.0, 0.1, 9.0);
    assert_eq!(
        meshlet_lod_scale(orthographic, HEIGHT, threshold),
        None,
        "orthographic"
    );
    assert_eq!(
        meshlet_lod_scale(perspective, 0, threshold),
        None,
        "no target"
    );
    assert_eq!(
        meshlet_lod_scale(perspective, HEIGHT, 0.0),
        None,
        "a zero threshold"
    );
    assert_eq!(
        meshlet_lod_scale(perspective, HEIGHT, -1.0),
        None,
        "a negative one"
    );
    assert_eq!(
        meshlet_lod_scale(Mat4::NAN, HEIGHT, threshold),
        None,
        "not finite"
    );
}

#[test]
fn a_dag_is_culled_only_under_a_finite_eye_and_lod_scale() {
    let view = view_from(Vec3::new(0.0, 0.0, 5.0));
    assert!(has_lod_cut(&view), "a perspective camera's view");
    let roots = MeshletView {
        lod_scale: Some(0.0),
        ..view
    };
    assert!(
        has_lod_cut(&roots),
        "a zero scale draws the roots on purpose"
    );
    for lod_scale in [None, Some(f32::NAN), Some(f32::INFINITY), Some(-1.0)] {
        let refused = MeshletView { lod_scale, ..view };
        assert!(!has_lod_cut(&refused), "{lod_scale:?}");
    }
    let lost = MeshletView {
        eye: Vec3::NAN,
        ..view
    };
    assert!(!has_lod_cut(&lost), "an eye that is not finite");
}

/// A named way to break a meshlet set.
type Break<'a> = (&'a str, &'a dyn Fn(&mut MeshletSet));

/// The DAG's clusters lie within their arrays; a meshlet whose triangles,
/// vertices or local vertices run past them is refused (no geometry
/// instead of a panic in `meshlet_indices`).
#[test]
fn malformed_clusters_are_refused() {
    let dag = sphere_dag();
    let set = cluster_dag_meshlets(&dag, 1).expect("the clusters fit");
    assert!(meshlets_in_bounds(&set), "a built DAG");
    let last = set.meshlets.len() - 1;
    let past_triangles = set.triangles.len() as u32;
    let past_vertices = set.vertices.len() as u32;
    let outside = u8::try_from(set.meshlets[0].vertex_count).expect("a meshlet's vertices fit u8");
    let breaks: &[Break<'_>] = &[
        ("triangles from past the end", &|set| {
            set.meshlets[last].triangle_offset = past_triangles;
        }),
        ("triangles running past the end", &|set| {
            set.meshlets[last].triangle_count = past_triangles + 1;
        }),
        ("vertices from past the end", &|set| {
            set.meshlets[last].vertex_offset = past_vertices;
        }),
        ("vertices running past the end", &|set| {
            set.meshlets[last].vertex_count = past_vertices + 1;
        }),
        ("a local vertex past the meshlet's", &|set| {
            set.triangles[0] = [0, 0, outside];
        }),
    ];
    for (what, change) in breaks {
        let mut broken = set.clone();
        change(&mut broken);
        assert!(!meshlets_in_bounds(&broken), "{what}");
    }
}

/// The reference input of one unscaled instance at the origin (`listed`
/// names its `PerObject` index `0`) over `set` with the LOD bounds `lods`.
fn one_instance<'a>(
    set: &'a MeshletSet,
    lods: &'a [ClusterLod],
    listed: &'a [Vec<u32>],
    view: &'a MeshletView,
) -> MeshletReferenceInput<'a> {
    MeshletReferenceInput {
        set,
        lods,
        models: &[Mat4::IDENTITY],
        listed,
        view,
    }
}

/// The reference's clusters for one instance at the origin seen from
/// `eye`, the ties among them, and the DAG's own CPU selection.
fn cuts(dag: &ClusterDag, eye: Vec3) -> [BTreeSet<u32>; 3] {
    let view = view_from(eye);
    let listed = [vec![0]];
    let meshlets = |pairs: Vec<MeshletPair>| -> BTreeSet<u32> {
        pairs.into_iter().map(|pair| pair.meshlet).collect()
    };
    let dag_view = DagView {
        eye: eye.to_array(),
        pixels_per_unit: HEIGHT as f32 / 2.0,
        threshold: CLUSTER_LOD_THRESHOLD,
    };
    let set = cluster_dag_meshlets(dag, 1).expect("the clusters fit");
    let input = one_instance(&set, dag.lods(), &listed, &view);
    [
        meshlets(meshlet_cull_dag_reference(&input)),
        meshlets(meshlet_cull_dag_ties(&input)),
        dag.select(&dag_view).into_iter().collect(),
    ]
}

#[test]
fn the_reference_draws_the_dag_s_own_cut() {
    let dag = sphere_dag();
    let mut sizes = Vec::new();
    for distance in [2.0, 6.0, 20.0, 90.0] {
        let [kept, ties, selected] = cuts(&dag, Vec3::new(0.0, 0.0, distance));
        assert!(!kept.is_empty(), "{distance}: a cut draws something");
        let stray: Vec<_> = kept
            .symmetric_difference(&selected)
            .filter(|cluster| !ties.contains(cluster))
            .collect();
        assert!(
            stray.is_empty(),
            "{distance}: {stray:?} off the CPU selection"
        );
        sizes.push(kept.len());
    }
    assert!(
        sizes.first() > sizes.last(),
        "the far cut is coarser: {sizes:?}"
    );
}

/// The clusters the reference draws for one unscaled instance seen from
/// `z = 5` at `lod_scale`.
fn kept_at(dag: &ClusterDag, lod_scale: f32) -> Vec<u32> {
    let view = MeshletView {
        lod_scale: Some(lod_scale),
        ..view_from(Vec3::new(0.0, 0.0, 5.0))
    };
    let set = cluster_dag_meshlets(dag, 1).expect("the clusters fit");
    let listed = [vec![0]];
    meshlet_cull_dag_reference(&one_instance(&set, dag.lods(), &listed, &view))
        .into_iter()
        .map(|pair| pair.meshlet)
        .collect()
}

/// The clusters whose LOD bounds pass `keep`, in order.
fn clusters_where(dag: &ClusterDag, keep: impl Fn(&ClusterLod) -> bool) -> Vec<u32> {
    (0..)
        .zip(dag.lods())
        .filter(|(_, lod)| keep(lod))
        .map(|(cluster, _)| cluster)
        .collect()
}

#[test]
fn a_zero_lod_scale_draws_the_roots_only() {
    let dag = sphere_dag();
    let roots = clusters_where(&dag, |lod| lod.parent.error == f32::INFINITY);
    assert_eq!(kept_at(&dag, 0.0), roots);
}

#[test]
fn an_unbounded_lod_scale_draws_the_lossless_cut() {
    // Every margin overflows to infinity: only clusters without error stay
    // (the leaves, or what a lossless simplification made of them), under
    // a parent with one.
    let dag = sphere_dag();
    let lossless = clusters_where(&dag, |lod| lod.own.error == 0.0 && lod.parent.error > 0.0);
    assert!(!lossless.is_empty(), "the cut draws something");
    assert_eq!(kept_at(&dag, f32::MAX), lossless);
}

#[test]
#[should_panic(expected = "one LOD bound per meshlet")]
fn the_reference_refuses_lod_bounds_that_miss_meshlets() {
    let dag = sphere_dag();
    let set = cluster_dag_meshlets(&dag, 1).expect("the clusters fit");
    let view = view_from(Vec3::new(0.0, 0.0, 5.0));
    let listed = [vec![0]];
    let short = one_instance(&set, &dag.lods()[1..], &listed, &view);
    let _ = meshlet_cull_dag_reference(&short);
}

/// The meshlet walk reads a node's bounds (its frustum test) at the
/// kernel's words of the hierarchy's records: there the assets crate must
/// write the sphere bounding every cluster below.
#[test]
fn the_walk_reads_each_node_s_bounds_from_its_record() {
    use ornis_gpu_cluster_lod::walk::{NODE_BOUNDS_RADIUS_WORD, NODE_BOUNDS_WORD, NODE_WORDS};
    let dag = sphere_dag();
    let records = dag.gpu_bvh().nodes;
    let nodes = &dag.bvh().nodes;
    assert!(nodes.len() > 1, "the sphere's hierarchy has inner nodes");
    assert_eq!(records.len(), nodes.len() * NODE_WORDS as usize);
    for (record, node) in records.chunks(NODE_WORDS as usize).zip(nodes) {
        let at = NODE_BOUNDS_WORD as usize;
        assert_eq!(record[at..at + 3], node.center);
        assert_eq!(record[NODE_BOUNDS_RADIUS_WORD as usize], node.radius);
    }
}

/// A tree's links (see `walk_seeds`): `(first, count)` per node, the leaf
/// bit on a leaf's count.
fn links(nodes: &[(u32, u32, bool)]) -> Vec<u32> {
    nodes
        .iter()
        .flat_map(|&(first, count, leaf)| [first, count | if leaf { GPU_LEAF_BIT } else { 0 }])
        .collect()
}

#[test]
fn the_walk_starts_at_the_deepest_narrow_depth_with_the_leaves_above() {
    // The root, three children (the first a leaf), four grandchildren.
    let tree = links(&[
        (1, 3, false),
        (0, 2, true),
        (4, 2, false),
        (6, 2, false),
        (2, 1, true),
        (3, 1, true),
        (4, 1, true),
        (5, 1, true),
    ]);
    let (seeds, widths) = walk_seeds(&[1, 3, 4], &tree).expect("a hierarchy");
    assert_eq!(
        seeds,
        [1, 4, 5, 6, 7],
        "the leaf above, then the deepest depth"
    );
    assert_eq!(widths, [5], "one pass, over the seeds");
    // Past the most seeds the walk starts above, and walks the rest.
    let wide = [1, 8, MAX_SEEDS + 1, 10];
    let nodes = wide.iter().sum::<u32>() as usize;
    let tree = links(&vec![(0, 1, false); nodes]);
    let (seeds, widths) = walk_seeds(&wide, &tree).expect("a hierarchy");
    assert_eq!(seeds, (1..9).collect::<Vec<u32>>());
    assert_eq!(widths, [8, MAX_SEEDS + 1, 10]);
    assert_eq!(walk_seeds(&[], &[]), None, "no root");
    assert_eq!(walk_seeds(&[1, 3], &tree[..4]), None, "links missing");
}

#[test]
fn the_seeds_cover_every_leaf_of_a_dag_once() {
    let bvh = sphere_dag().gpu_bvh();
    let (seeds, widths) = walk_seeds(&bvh.widths, &bvh.tree).expect("a hierarchy");
    assert!(seeds.len() as u32 <= MAX_SEEDS && !seeds.is_empty());
    assert_eq!(widths[0], seeds.len() as u32);
    assert!(widths.len() < bvh.widths.len(), "the seeds skip passes");
    let span = |node: u32| (bvh.tree[node as usize * 2], bvh.tree[node as usize * 2 + 1]);
    let leaves = |from: Vec<u32>| {
        let (mut stack, mut found) = (from, Vec::new());
        while let Some(node) = stack.pop() {
            match span(node) {
                (_, count) if count >= GPU_LEAF_BIT => found.push(node),
                (first, count) => stack.extend(first..first + count),
            }
        }
        found.sort_unstable();
        found
    };
    let all = leaves(vec![0]);
    assert_eq!(leaves(seeds), all, "each leaf under exactly one seed");
}
