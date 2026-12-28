//! The DAG LOD gates of the meshlet culling (#385): the field drawn over
//! a sphere's cluster DAG ([`MeshletGeometry::of_cluster_dag`], every
//! cluster in the finest level, the coarse level empty) with the view's
//! LOD scale set. The kept pairs must be the CPU reference's
//! ([`meshlet_cull_dag_reference`]: the frustum and cone tests plus each
//! instance's LOD cut for the eye) but for the ties of every test, the
//! LOD test's included ([`meshlet_cull_dag_ties`]), and each meshlet's
//! draw record must cover its own triangles with its list's instances.

use std::collections::BTreeSet;

use glam::Vec3;
use ornis_assets::cluster_dag::ClusterDag;
use ornis_assets::meshlets::MeshletSet;
use ornis_render::mesh::sphere_soup;
use ornis_render::meshlet_cull::{
    CLUSTER_LOD_THRESHOLD, DagWalkMode, MeshletGeometry, MeshletPair, MeshletReferenceInput,
    MeshletView, cluster_dag_meshlets, meshlet_cull_dag_reference, meshlet_cull_dag_ties,
    meshlet_lod_scale,
};

use ornis_render::InstanceData;

use super::{
    ALL_LEVELS, ALL_ROWS, Bench, FEW_ROWS, LEVELS, Run, assert_draws, field, models, view,
};

/// Tessellation of the sphere the DAG is built from: fine enough for
/// several DAG levels.
const DAG_SPHERE: (u32, u32) = (64, 48);
/// Height of the target the LOD scale is set for: the field's near
/// spheres draw fine clusters, its far ones coarse ones.
const HEIGHT: u32 = 720;

/// The unit sphere's soup the DAG is built from.
pub(super) fn dag_soup() -> (Vec<[f32; 3]>, Vec<u32>) {
    sphere_soup(1.0, DAG_SPHERE.0, DAG_SPHERE.1)
}

/// The DAG of the unit sphere.
fn sphere_dag() -> ClusterDag {
    let (positions, indices) = dag_soup();
    ClusterDag::build(&positions, &indices)
}

/// The bench of `instances` over the DAG's geometry (its hierarchy
/// uploaded) and the DAG; [`None`] without an adapter.
pub(super) fn dag_bench(instances: &[InstanceData]) -> Option<(Bench, ClusterDag)> {
    let mut bench = Bench::new(instances)?;
    let dag = sphere_dag();
    (bench.geometry, bench.set) =
        MeshletGeometry::of_cluster_dag(&bench.device, &dag, LEVELS.len()).expect("the DAG splits");
    Some((bench, dag))
}

/// Runs the field at the origin over the DAG's geometry under `view`, at
/// most `rows` workgroup rows per dispatch, through the hierarchy walk or
/// (`walk` false) every pair; [`None`] without an adapter.
fn dag_run(view: &MeshletView, (rows, walk): (u32, bool)) -> Option<(Run, ClusterDag, Bench)> {
    let instances = field(Vec3::ZERO);
    let (bench, dag) = dag_bench(&instances)?;
    let mut cull = bench.cull((rows, ALL_LEVELS));
    cull.set_dag_walk(if walk {
        DagWalkMode::Walk
    } else {
        DagWalkMode::Flat
    });
    let run = bench.frames(&mut cull, (view, &instances), |cull, encoder| {
        cull.record((&bench.device, encoder), &bench.culler, &bench.geometry)
    })?;
    assert_eq!(cull.walked(), walk, "the frame walks exactly when asked");
    Some((run, dag, bench))
}

/// The reference's kept pairs of the DAG's clusters `set` over the
/// `listed` instances of `instances` under `view`, and their ties,
/// asserted few.
pub(super) fn dag_reference(
    (set, dag): (&MeshletSet, &ClusterDag),
    (instances, listed): (&[InstanceData], &[Vec<u32>]),
    view: &MeshletView,
) -> (Vec<MeshletPair>, BTreeSet<MeshletPair>) {
    let models = models(instances);
    let input = MeshletReferenceInput {
        set,
        lods: dag.lods(),
        models: &models,
        listed,
        view,
    };
    let reference = meshlet_cull_dag_reference(&input);
    let ties: BTreeSet<MeshletPair> = meshlet_cull_dag_ties(&input).into_iter().collect();
    assert!(
        ties.len() * 10 < reference.len().max(10),
        "few ties: {} of {}",
        ties.len(),
        reference.len()
    );
    (reference, ties)
}

/// Asserts the kernel's pairs of `run` differ from the reference's on
/// ties only; the reference's pairs.
pub(super) fn assert_dag_parity(
    run: &Run,
    dag: &ClusterDag,
    bench: &Bench,
    view: &MeshletView,
) -> Vec<MeshletPair> {
    let instances = field(Vec3::ZERO);
    let (reference, ties) = dag_reference((&bench.set, dag), (&instances, &run.listed), view);
    let gpu: BTreeSet<MeshletPair> = run.snapshot.pairs.iter().copied().collect();
    assert_eq!(
        gpu.len(),
        run.snapshot.pairs.len(),
        "every pair is written once"
    );
    let cpu: BTreeSet<MeshletPair> = reference.iter().copied().collect();
    let stray: Vec<&MeshletPair> = gpu
        .symmetric_difference(&cpu)
        .filter(|pair| !ties.contains(pair))
        .collect();
    assert!(
        stray.is_empty(),
        "{} of {} pairs differ off the {} ties: {stray:?}",
        stray.len(),
        cpu.len(),
        ties.len()
    );
    assert_draws(&run.snapshot, &bench.set, run.listed.len());
    reference
}

/// The view of the field with the cone test on and the LOD scale of a
/// [`HEIGHT`]-pixel target.
pub(super) fn lod_view() -> MeshletView {
    let view = view(Vec3::ZERO, true);
    MeshletView {
        lod_scale: meshlet_lod_scale(view.view_proj, HEIGHT, CLUSTER_LOD_THRESHOLD),
        ..view
    }
}

#[test]
fn gpu_parity_meshlet_cull_draws_the_dag_lod_cut() {
    let view = lod_view();
    let Some((run, dag, bench)) = dag_run(&view, (ALL_ROWS, true)) else {
        return;
    };
    let kept = assert_dag_parity(&run, &dag, &bench, &view);
    assert!(!kept.is_empty(), "the field draws clusters");
    // The cut spans several DAG levels: near spheres fine, far ones coarse.
    let levels: BTreeSet<usize> = kept
        .iter()
        .filter_map(|pair| {
            dag.clusters()
                .levels
                .iter()
                .position(|level| level.contains(&pair.meshlet))
        })
        .collect();
    assert!(
        levels.len() > 1,
        "clusters of several DAG levels: {levels:?}"
    );
    // At an unbounded LOD scale only clusters without error are drawn: the
    // leaves, or the coarsest clusters a lossless simplification made of
    // them (the soup's duplicated pole vertices collapse for free).
    let finest = MeshletView {
        lod_scale: Some(f32::MAX),
        ..view
    };
    let models = models(&field(Vec3::ZERO));
    let leaves = meshlet_cull_dag_reference(&MeshletReferenceInput {
        set: &bench.set,
        lods: dag.lods(),
        models: &models,
        listed: &run.listed,
        view: &finest,
    });
    assert!(
        kept.len() < leaves.len(),
        "the cut draws fewer clusters than the unbounded scale"
    );
    assert!(
        leaves
            .iter()
            .all(|pair| dag.lods()[pair.meshlet as usize].own.error == 0.0),
        "the unbounded scale draws lossless clusters only"
    );
}

#[test]
fn gpu_parity_meshlet_cull_draws_the_dag_lod_cut_in_chunks() {
    let view = lod_view();
    let Some((run, dag, bench)) = dag_run(&view, (FEW_ROWS, true)) else {
        return;
    };
    assert!(
        bench.set.levels[0].len() > FEW_ROWS as usize,
        "the DAG level takes several dispatches"
    );
    assert_dag_parity(&run, &dag, &bench, &view);
}

#[test]
fn gpu_parity_meshlet_cull_draws_the_dag_lod_cut_without_the_walk() {
    // The fallback: every pair of a listed instance and a cluster tested,
    // in the same chunks — the same cut as the walk's.
    let view = lod_view();
    for rows in [ALL_ROWS, FEW_ROWS] {
        let Some((run, dag, bench)) = dag_run(&view, (rows, false)) else {
            return;
        };
        let kept = assert_dag_parity(&run, &dag, &bench, &view);
        assert!(!kept.is_empty(), "the field draws clusters");
    }
}

#[test]
fn gpu_parity_meshlet_cull_without_lod_records_draws_every_cluster_level() {
    // The same clusters uploaded as plain meshlets: no LOD test, whatever
    // the view's scale — every DAG level drawn over each other.
    let view = lod_view();
    let instances = field(Vec3::ZERO);
    let Some(mut bench) = Bench::new(&instances) else {
        return;
    };
    let dag = sphere_dag();
    let set = cluster_dag_meshlets(&dag, LEVELS.len()).expect("the clusters fit");
    bench.geometry = MeshletGeometry::new(&bench.device, &set).expect("the clusters split");
    bench.set = set;
    let mut cull = bench.cull((ALL_ROWS, ALL_LEVELS));
    let Some(run) = bench.frames(&mut cull, (&view, &instances), |cull, encoder| {
        cull.record((&bench.device, encoder), &bench.culler, &bench.geometry)
    }) else {
        return;
    };
    let models = models(&instances);
    let cut = meshlet_cull_dag_reference(&MeshletReferenceInput {
        set: &bench.set,
        lods: dag.lods(),
        models: &models,
        listed: &run.listed,
        view: &view,
    });
    assert!(
        run.snapshot.pairs.len() > cut.len(),
        "without the records the kernel skips the LOD test: {} against {}",
        run.snapshot.pairs.len(),
        cut.len()
    );
}

#[test]
fn gpu_parity_meshlet_cull_refuses_a_dag_without_lod_scale() {
    // A DAG's geometry under a view without a LOD scale (an orthographic
    // camera's): the culling does not stage rather than guess a cut.
    let instances = field(Vec3::ZERO);
    let Some(bench) = Bench::new(&instances) else {
        return;
    };
    let (geometry, _) = MeshletGeometry::of_cluster_dag(&bench.device, &sphere_dag(), LEVELS.len())
        .expect("the DAG splits");
    let view = MeshletView {
        lod_scale: None,
        ..lod_view()
    };
    let mut cull = bench.cull((ALL_ROWS, ALL_LEVELS));
    bench
        .culler
        .compact(
            &bench.queue,
            &view.view_proj,
            bench.ranges.level(0).index_count,
            &instances,
        )
        .expect("the field fits");
    let staged = cull.stage(
        (&bench.device, &bench.queue),
        &bench.culler,
        &geometry,
        &view,
    );
    assert!(!staged, "no cut without a LOD scale");
    let scaled = cull.stage(
        (&bench.device, &bench.queue),
        &bench.culler,
        &geometry,
        &lod_view(),
    );
    assert!(scaled, "the same geometry stages with one");
}
