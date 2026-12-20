//! The walk switch's gate (#385): under [`DagWalkMode::Auto`] the culling
//! of the DAG's field (the `cluster_lod` module's) chooses between the
//! hierarchy walk and the pair test by the listed count it reads back two
//! or three frames late. With the threshold below the field's pairs it
//! must turn the walk on within [`SWITCH_FRAMES`] frames and keep it on;
//! with the threshold above them it must keep testing every pair. Either
//! way the kept pairs must be the DAG reference's but for its ties.

use std::cell::RefCell;

use glam::Vec3;
use ornis_render::meshlet_cull::{DagWalkMode, MeshletCull};

use super::cluster_lod::{assert_dag_parity, dag_bench, lod_view};
use super::{ALL_LEVELS, ALL_ROWS, Run, field};

/// Frames the switch may take to turn: the copy of the count, its map,
/// its read at the next stage.
const SWITCH_FRAMES: usize = 4;
/// Runs of `Bench::frames` (two frames each): the switch's frames, then
/// as many that must hold its choice.
const AUTO_RUNS: usize = SWITCH_FRAMES;

/// A run of the field under [`DagWalkMode::Auto`] with `walk_pairs` as
/// its threshold, each frame recorded after the device finished the last
/// (as a presenting renderer's frames are): whether each frame walked,
/// and the last frame's output, asserted at parity with the DAG
/// reference. [`None`] without an adapter or when a readback failed.
fn auto_run(walk_pairs: u64) -> Option<Vec<bool>> {
    let instances = field(Vec3::ZERO);
    let view = lod_view();
    let (bench, dag) = dag_bench(&instances)?;
    let mut cull = bench.cull((ALL_ROWS, ALL_LEVELS));
    cull.set_dag_walk(DagWalkMode::Auto);
    cull.set_auto_walk_pairs(walk_pairs);
    let walked = RefCell::new(Vec::new());
    let record = |cull: &mut MeshletCull, encoder: &mut wgpu::CommandEncoder| {
        let _ = bench.device.poll(wgpu::PollType::wait_indefinitely());
        let recorded = cull.record((&bench.device, encoder), &bench.culler, &bench.geometry);
        walked.borrow_mut().push(cull.walked());
        recorded
    };
    let mut runs = Vec::with_capacity(AUTO_RUNS);
    for _ in 0..AUTO_RUNS {
        runs.push(bench.frames(&mut cull, (&view, &instances), &record)?);
    }
    let run: Run = runs.pop()?;
    assert_dag_parity(&run, &dag, &bench, &view);
    Some(walked.into_inner())
}

#[test]
fn gpu_parity_meshlet_auto_walk_turns_the_walk_on_past_its_threshold() {
    let Some(walked) = auto_run(1) else {
        return;
    };
    assert!(!walked[0], "the first frame has no count yet: {walked:?}");
    let first = walked.iter().position(|&walks| walks);
    assert!(
        first.is_some_and(|frame| frame <= SWITCH_FRAMES),
        "the walk turns on within {SWITCH_FRAMES} frames: {walked:?}"
    );
    let held = first.is_some_and(|frame| walked[frame..].iter().all(|&walks| walks));
    assert!(held, "and stays on: {walked:?}");
}

#[test]
fn gpu_parity_meshlet_auto_walk_keeps_the_pair_test_below_its_threshold() {
    let Some(walked) = auto_run(u64::MAX) else {
        return;
    };
    assert!(
        walked.iter().all(|&walks| !walks),
        "no frame walks: {walked:?}"
    );
}
