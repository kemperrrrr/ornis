//! The hierarchy walk's gates of the meshlet culling (#385): the DAG's
//! field (the `cluster_lod` module's) culled through the walk into the
//! first Hi-Z phase's deferred pairs and into the triangle stream. Either
//! way the walk's pairs together must be the DAG reference's but for its
//! ties, and the sink must split them as it splits the flat test's. The
//! walk's frustum test of a node must drop pairs, never one the pair test
//! keeps.

use std::collections::BTreeSet;

use glam::{Mat4, Vec3};
use ornis_render::meshlet_cull::{MeshletPair, MeshletScreen, MeshletView};

use super::cluster_lod::{dag_bench, dag_reference, dag_soup, lod_view};
use super::occlusion::{EARLY_WALL, LATE_WALL, assert_two_phases, two_phases, wall_pyramid};
use super::stream::{ROOMY, TARGET, TIE_RATIO, assert_record, stream_run, triangle_verdicts};
use super::{ALL_LEVELS, ALL_ROWS, assert_draws, field};

/// Asserts `pairs` hold no pair twice and differ from `reference` on
/// `ties` only (`what` names them).
fn assert_cut(
    pairs: &BTreeSet<MeshletPair>,
    (reference, ties): (&[MeshletPair], &BTreeSet<MeshletPair>),
    what: &str,
) {
    let cpu: BTreeSet<MeshletPair> = reference.iter().copied().collect();
    let stray: Vec<&MeshletPair> = pairs
        .symmetric_difference(&cpu)
        .filter(|pair| !ties.contains(pair))
        .collect();
    assert!(stray.is_empty(), "{what}: pairs off the ties: {stray:?}");
}

#[test]
fn gpu_parity_meshlet_walk_defers_the_dag_cut_behind_the_early_pyramid() {
    let instances = field(Vec3::ZERO);
    let view = lod_view();
    let Some((bench, dag)) = dag_bench(&instances) else {
        return;
    };
    let mut cull = bench.cull((ALL_ROWS, ALL_LEVELS));
    let (early, late) = (wall_pyramid(EARLY_WALL), wall_pyramid(LATE_WALL));
    let pyramids = (Some(early.as_slice()), late.as_slice());
    let Some(phases) = two_phases((&bench, &mut cull), (&instances, &view), pyramids) else {
        return;
    };
    assert!(cull.walked(), "the early phase walks the hierarchy");
    let (reference, ties) = dag_reference((&bench.set, &dag), (&instances, &phases.listed), &view);
    let reference_set: BTreeSet<MeshletPair> = reference.iter().copied().collect();
    let scene = (&bench.set, instances.as_slice(), &view);
    let (deferred, shown) = assert_two_phases(&phases, scene, pyramids, (&reference_set, &ties));
    assert!(deferred > 0, "the early wall hides clusters of the cut");
    assert!(shown < deferred, "the narrower late wall still hides some");
    assert!(
        !phases.early.pairs.is_empty(),
        "clusters right of the wall draw early"
    );
}

#[test]
fn gpu_parity_meshlet_walk_streams_the_dag_cut() {
    let instances = field(Vec3::ZERO);
    let plain = lod_view();
    let screen = MeshletScreen {
        view_proj: plain.view_proj,
        size: TARGET,
    };
    let view: MeshletView = plain.with_screen(screen);
    let Some((bench, dag)) = dag_bench(&instances) else {
        return;
    };
    let cull = bench.cull((ALL_ROWS, ALL_LEVELS));
    let positions = dag_soup().0;
    let Some(run) = stream_run((bench, cull), (&instances, &view, ROOMY), &positions) else {
        return;
    };
    assert!(run.walked, "the stream's frame walks the hierarchy");
    let (lists, stream) = (&run.run.snapshot.pairs, &run.stream.pairs);
    assert!(!stream.is_empty(), "the stream holds clusters of the cut");
    assert!(
        lists.is_empty() || stream.len() == ROOMY as usize,
        "a kept pair goes to its list only past the room"
    );
    let gpu: BTreeSet<MeshletPair> = lists.iter().chain(stream).copied().collect();
    assert_eq!(gpu.len(), lists.len() + stream.len(), "every pair once");
    let (reference, ties) = dag_reference((&run.set, &dag), (&instances, &run.run.listed), &view);
    assert_cut(&gpu, (&reference, &ties), "stream and lists");
    assert_draws(&run.run.snapshot, &run.set, run.run.listed.len());
    let (triangles, dropped, differ) = triangle_verdicts(&run, (&instances, &positions), &view);
    assert!(
        differ <= triangles / TIE_RATIO + 1,
        "{differ} of {triangles} verdicts differ"
    );
    assert!(dropped < triangles, "the stream keeps triangles");
    assert_record(&run, ROOMY);
}

/// Shrink of clip `x` and `y` that widens the field's 55° view to 160°
/// (`tan 27.5° / tan 80°`): from the same eye, the frustum then holds
/// every listed instance whole.
const WIDEN: f32 = 0.091_79;

#[test]
fn gpu_parity_meshlet_walk_drops_the_nodes_outside_the_frustum() {
    let instances = field(Vec3::ZERO);
    let view = lod_view();
    let Some((bench, dag)) = dag_bench(&instances) else {
        return;
    };
    let mut cull = bench.cull((ALL_ROWS, ALL_LEVELS));
    let frame = bench.frames(&mut cull, (&view, &instances), |cull, encoder| {
        cull.record((&bench.device, encoder), &bench.culler, &bench.geometry)
    });
    let (Some(run), Some(counts)) = (frame, cull.walk_counts(&bench.device, &bench.queue)) else {
        return;
    };
    assert!(cull.walked(), "the frame walks the hierarchy");
    let found = counts.last().copied().unwrap_or(0) as usize;
    let scene = (
        (&bench.set, &dag),
        (instances.as_slice(), run.listed.as_slice()),
    );
    // Every pair inside the frustum (the cone test off) is found...
    let frustum = MeshletView {
        backface: false,
        ..view
    };
    let (inside, inside_ties) = dag_reference(scene.0, scene.1, &frustum);
    assert!(
        found + inside_ties.len() >= inside.len(),
        "the walk found {found} pairs, the frustum holds {} ({} ties)",
        inside.len(),
        inside_ties.len()
    );
    // ...but not every pair of the instances' LOD cuts: those of nodes
    // wholly outside the frustum are dropped before their leaves.
    let wide = MeshletView {
        view_proj: Mat4::from_scale(Vec3::new(WIDEN, WIDEN, 1.0)) * view.view_proj,
        ..frustum
    };
    let (cut, cut_ties) = dag_reference(scene.0, scene.1, &wide);
    assert!(
        found + cut_ties.len() < cut.len(),
        "the walk found {found} of the cuts' {} pairs ({} ties): no node dropped",
        cut.len(),
        cut_ties.len()
    );
    let (reference, ties) = dag_reference(scene.0, scene.1, &view);
    let gpu: BTreeSet<MeshletPair> = run.snapshot.pairs.iter().copied().collect();
    assert_cut(&gpu, (&reference, &ties), "lists");
}
