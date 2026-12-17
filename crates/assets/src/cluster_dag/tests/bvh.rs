//! The hierarchy over the groups (`cluster_dag::bvh`): its shape and
//! bounds, and walks that find the flat cut.

use super::*;

/// Pixels per unit of the walk views, from no error passing unseen to
/// every error passing unseen.
const WALK_PIXELS: [f32; 5] = [SHARP, 8_000.0, PIXELS, 80.0, BLURRED];

/// Directions of the walk eyes besides [`DIRECTION`] (unit length).
const DIRECTIONS: [[f32; 3]; 2] = [[-0.6, 0.0, 0.8], [0.0, -1.0, 0.0]];

/// Steps of the threshold views around the distance at which a group's
/// parent error projects to exactly one pixel, relative to that distance.
const NUDGES: [f32; 3] = [-1.0e-6, 0.0, 1.0e-6];

/// The DAGs the tests walk: the sphere, the sphere with sticky groups (so
/// groups mix levels), two spheres (two components), a flat grid (errors
/// near zero) and an open patch.
fn dags() -> Vec<ClusterDag> {
    let (positions, indices) = cube_sphere(CELLS);
    let sticky = DagOptions {
        stuck_ratio: STICKY,
        ..DagOptions::DEFAULT
    };
    let plain = DagAttributes::default();
    let (two, two_indices) = two_spheres();
    let ((flat, flat_indices), _) = flat_grid(CELLS);
    let (patch, patch_indices) = cube_faces(CELLS, &FACES[..1]);
    vec![
        ClusterDag::build(&positions, &indices),
        ClusterDag::build_with(&positions, &indices, &plain, &sticky),
        ClusterDag::build(&two, &two_indices),
        ClusterDag::build(&flat, &flat_indices),
        ClusterDag::build(&patch, &patch_indices),
    ]
}

/// Whether the sphere `inner` lies in `outer`, both as stored (the
/// distance in `f64`).
fn holds(outer: ([f32; 3], f32), inner: ([f32; 3], f32)) -> bool {
    let squared = |lane: usize| (f64::from(outer.0[lane]) - f64::from(inner.0[lane])).powi(2);
    let distance = (0..3).map(squared).sum::<f64>().sqrt();
    distance + f64::from(inner.1) <= f64::from(outer.1)
}

/// The LOD sphere of `lod` as a centre and a radius.
fn sphere(lod: &LodSphere) -> ([f32; 3], f32) {
    (lod.center, lod.radius)
}

/// Checks the shape and bounds of the hierarchy of `dag`: the root first,
/// every other node the child of one node before it, at most
/// [`BVH_WIDTH`] children, every cluster in one leaf with the parent of
/// its group, and spheres and errors that hold everything below.
fn check_bvh(dag: &ClusterDag) {
    let bvh = dag.bvh();
    let nodes = &bvh.nodes;
    let mut parents = vec![0; nodes.len()];
    let mut depths = vec![1; nodes.len()];
    let mut seen = vec![0; dag.lods.len()];
    for (index, node) in nodes.iter().enumerate() {
        let bounds = (node.center, node.radius);
        match &node.children {
            BvhChildren::Nodes(range) => {
                assert!(range.start as usize > index, "node {index}: {range:?}");
                assert!((1..=BVH_WIDTH).contains(&range.len()), "node {index}");
                for child in range.clone().map(|child| child as usize) {
                    let below = &nodes[child];
                    parents[child] += 1;
                    depths[child] = depths[index] + 1;
                    assert!(below.lod.error <= node.lod.error, "node {child}");
                    assert!(holds(sphere(&node.lod), sphere(&below.lod)), "node {child}");
                    assert!(holds(bounds, (below.center, below.radius)), "node {child}");
                }
            }
            BvhChildren::Clusters(range) => {
                let members = &bvh.clusters[range.start as usize..range.end as usize];
                let parent = members.first().map(|&c| dag.lods[c as usize].parent);
                let parent = parent.expect("a leaf holds a cluster");
                assert!(
                    members.len() <= DagOptions::DEFAULT.group_size,
                    "leaf {index}"
                );
                assert!(parent.error <= node.lod.error, "leaf {index}");
                assert!(holds(sphere(&node.lod), sphere(&parent)), "leaf {index}");
                for &cluster in members {
                    let meshlet = &dag.clusters.meshlets[cluster as usize];
                    seen[cluster as usize] += 1;
                    assert_eq!(dag.lods[cluster as usize].parent, parent, "leaf {index}");
                    assert!(
                        holds(bounds, (meshlet.center, meshlet.radius)),
                        "leaf {index}"
                    );
                }
            }
        }
    }
    assert!(
        parents.first().is_none_or(|&count| count == 0),
        "the root is no child"
    );
    assert!(
        parents.iter().skip(1).all(|&count| count == 1),
        "one parent each"
    );
    assert!(
        seen.iter().all(|&count| count == 1),
        "every cluster in one leaf"
    );
    assert_eq!(bvh.depth, depths.into_iter().max().unwrap_or(0));
}

/// Checks that walking `dag` under `view` finds the flat cut.
fn check_walk(dag: &ClusterDag, view: &DagView) {
    let walk = dag.walk(view);
    assert_eq!(walk.clusters, dag.select(view), "{view:?}");
    assert!(walk.tested <= dag.lods.len() && walk.nodes <= dag.bvh().nodes.len());
}

/// Views whose eye lies, along each test direction, where the parent error
/// of a group projects to the threshold, and nudged both ways: the walk
/// must skip exactly when the flat test does, rounding included.
fn threshold_views(dag: &ClusterDag) -> Vec<DagView> {
    let parents = dag.lods.iter().map(|lod| lod.parent);
    let finite: Vec<LodSphere> = parents.filter(|parent| parent.error.is_finite()).collect();
    let mut views = Vec::new();
    for parent in finite.iter().step_by(3) {
        for direction in std::iter::once(DIRECTION).chain(DIRECTIONS) {
            for nudge in NUDGES {
                let reach = parent.radius + parent.error * PIXELS;
                let distance = reach * (1.0 + nudge);
                let eye =
                    std::array::from_fn(|axis| parent.center[axis] + direction[axis] * distance);
                views.push(DagView {
                    eye,
                    pixels_per_unit: PIXELS,
                    threshold: 1.0,
                });
            }
        }
    }
    views
}

#[test]
fn the_hierarchy_holds_every_cluster_once_under_bounds_that_grow_upwards() {
    for dag in dags() {
        check_bvh(&dag);
        assert!(dag.bvh().depth > 1, "{} clusters", dag.lods.len());
    }
}

#[test]
fn walks_find_the_flat_cut() {
    for dag in dags() {
        for direction in std::iter::once(DIRECTION).chain(DIRECTIONS) {
            for (distance, pixels) in DISTANCES.into_iter().zip(WALK_PIXELS.iter().cycle()) {
                let eye = direction.map(|lane| lane * distance);
                for pixels_per_unit in [*pixels, PIXELS] {
                    let threshold = 1.0;
                    check_walk(
                        &dag,
                        &DagView {
                            eye,
                            pixels_per_unit,
                            threshold,
                        },
                    );
                }
            }
        }
        for view in threshold_views(&dag) {
            check_walk(&dag, &view);
        }
    }
}

#[test]
fn far_views_skip_the_fine_levels() {
    let (positions, indices) = cube_sphere(CELLS);
    let dag = ClusterDag::build(&positions, &indices);
    let finest = dag.level(0).map_or(0, |level| level.len());
    let sharp = dag.walk(&view(DISTANCES[3], SHARP));
    assert_eq!(sharp.clusters.len(), finest, "a sharp view draws level 0");
    let far = dag.walk(&view(DISTANCES[7], PIXELS));
    assert!(
        far.tested * 4 < dag.lods.len(),
        "a far view tests {} of {} clusters",
        far.tested,
        dag.lods.len()
    );
    let blurred = dag.walk(&view(DISTANCES[3], BLURRED));
    assert_eq!(
        blurred.tested,
        roots(&dag).len(),
        "a blurred view reaches the roots only"
    );
    assert_eq!(blurred.clusters, roots(&dag));
}

#[test]
fn empty_and_single_cluster_dags_have_trivial_hierarchies() {
    let empty = ClusterDag::build(&[], &[]);
    assert_eq!(empty.bvh(), &DagBvh::default());
    assert_eq!(empty.walk(&view(DISTANCES[0], SHARP)), DagWalk::default());
    let (positions, indices) = cube_sphere(1);
    let one = ClusterDag::build(&positions, &indices);
    assert_eq!(one.bvh().clusters, [0]);
    assert_eq!(one.bvh().depth, 1);
    assert_eq!(one.bvh().nodes[0].children, BvhChildren::Clusters(0..1));
    for pixels in [SHARP, BLURRED] {
        assert_eq!(one.walk(&view(DISTANCES[0], pixels)).clusters, [0]);
    }
}

#[test]
fn may_show_errs_toward_showing_around_the_threshold() {
    let view = view(DISTANCES[3], PIXELS);
    let sphere = |radius: f32, error: f32| LodSphere {
        center: [0.0; 3],
        radius,
        error,
    };
    let error = 0.01;
    // The eye lies `DISTANCES[3]` from the centre: the error projects to
    // the threshold with the sphere's surface `error · PIXELS` away.
    let edge = DISTANCES[3] - error * PIXELS;
    assert!(view.may_show(&sphere(edge, error)));
    assert!(view.may_show(&sphere(edge * (1.0 + 1.0e-6), error)));
    assert!(!view.may_show(&sphere(edge * (1.0 - 1.0e-3), error)));
    assert!(
        view.may_show(&sphere(0.0, f32::INFINITY)),
        "a root's parent"
    );
    assert!(!view.may_show(&sphere(1.0, 0.0)), "no error");
    assert!(view.may_show(&sphere(DISTANCES[7], 0.0)), "the eye inside");
    let negative = DagView {
        threshold: -1.0,
        ..view
    };
    assert!(
        negative.may_show(&sphere(1.0, 0.0)),
        "no cut to skip toward"
    );
}

/// The GPU records of the hierarchy hold every node's spheres and error
/// (a root's below as [`GPU_ROOT_ERROR`]) and links that resolve to its
/// children or members; the widths give the nodes of each depth, every
/// node's children at the next.
#[test]
fn the_gpu_records_mirror_the_hierarchy() {
    for dag in dags() {
        let (bvh, gpu) = (dag.bvh(), dag.gpu_bvh());
        assert_eq!(gpu.nodes.len(), bvh.nodes.len() * GPU_NODE_WORDS);
        assert_eq!(gpu.widths.len(), bvh.depth as usize);
        let mut starts = vec![0_u32];
        starts.extend(gpu.widths.iter().scan(0, |sum, width| {
            *sum += width;
            Some(*sum)
        }));
        assert_eq!(starts.last().copied(), Some(bvh.nodes.len() as u32));
        let depth_of = |node: u32| starts.iter().rposition(|&start| start <= node);
        for (index, node) in (0_u32..).zip(&bvh.nodes) {
            let record = &gpu.nodes[index as usize * GPU_NODE_WORDS..][..GPU_NODE_WORDS];
            let error = if node.lod.error.is_finite() {
                node.lod.error
            } else {
                GPU_ROOT_ERROR
            };
            assert_eq!(
                record[..4],
                [node.lod.center.as_slice(), &[node.lod.radius]].concat()
            );
            assert_eq!(
                record[4..8],
                [node.center.as_slice(), &[node.radius]].concat()
            );
            assert_eq!(record[8], error, "node {index}");
            let link = &gpu.tree[index as usize * GPU_LINK_WORDS..][..GPU_LINK_WORDS];
            let (first, span) = (link[0], link[1] & !GPU_LEAF_BIT);
            match &node.children {
                BvhChildren::Nodes(range) => {
                    assert_eq!(link[1] & GPU_LEAF_BIT, 0, "node {index}");
                    assert_eq!(first..first + span, *range, "node {index}");
                    let below = depth_of(index).map(|depth| depth + 1);
                    assert!(range.clone().all(|child| depth_of(child) == below));
                }
                BvhChildren::Clusters(range) => {
                    assert_eq!(link[1] & GPU_LEAF_BIT, GPU_LEAF_BIT, "leaf {index}");
                    let members = &gpu.tree[first as usize..(first + span) as usize];
                    let expected = &bvh.clusters[range.start as usize..range.end as usize];
                    assert_eq!(members, expected, "leaf {index}");
                }
            }
        }
    }
    assert_eq!(ClusterDag::build(&[], &[]).gpu_bvh(), GpuBvh::default());
}
