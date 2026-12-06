//! #239 CPU culling bench: linear [`compact_visible_indices`] versus
//! [`CullBvh`] on a deterministic 3D cloud of spheres at 10k and 100k
//! instances.
//!
//! Groups (Criterion ids `cull_bvh/<cell>/<size>/<visible %>`):
//! - `query_linear` / `query_bvh`: one camera query at 100 %, 10 %, and 1 %
//!   visible (field of view bisected to hit the share; the measured share
//!   goes to stderr at setup).
//! - `frame_bvh_jitter_1pct` / `frame_bvh_teleport_1pct`: dirty sync of a
//!   1 % mover subset (inside the fat box / to fresh random spots) plus the
//!   query.
//! - `frame_bvh_dense_sync`: dense sync from all instances (no change log)
//!   plus the query, the BVH worst case per frame.
//! - `build_bvh`: cold bulk build. `shadow6_linear` / `shadow6_bvh`: six
//!   point-shadow faces.
//!
//! After the Criterion groups, [`frames`] prints p50 / p99 / max frame
//! times of a long teleport series (#337 F2), which a median would hide.
//!
//! Manual run: `cargo bench -p ornis-render --bench cull_bvh_bench`.

mod frames;
mod scene;

use criterion::measurement::WallTime;
use criterion::{BenchmarkGroup, Criterion, criterion_group, criterion_main};
use glam::{Mat4, Vec3};
use ornis_core::Meters;
use ornis_render::camera::Frustum;
use ornis_render::{
    CullBvh, CullScratch, InstanceData, compact_visible_indices, shadow_views,
    sync_bvh_with_instances,
};

use scene::{MOVER_STRIDE, Rng, SEED, camera_for_share, cloud, spheres_of};

/// Scene sizes from the issue.
const SIZES: [usize; 2] = [10_000, 100_000];
/// Visible-share targets in percent.
const VISIBLE_PERCENT: [usize; 3] = [100, 10, 1];
/// Jitter (m) that stays inside the 0.25 m minimum fat-box margin.
const JITTER_DELTA: f32 = 0.05;
/// Point-light range (m) for the six-face shadow cells.
const POINT_RANGE: f32 = 40.0;
/// Criterion samples per cell (keeps the full run in CI budget).
const SAMPLES: usize = 30;

/// Every [`MOVER_STRIDE`]th slot.
fn movers(count: usize) -> Vec<u32> {
    (0..count as u32).step_by(MOVER_STRIDE).collect()
}

/// Copy of `spheres` with each `dirty` center replaced by `place(center)`.
fn moved(
    spheres: &[(Vec3, f32)],
    dirty: &[u32],
    mut place: impl FnMut(Vec3) -> Vec3,
) -> Vec<(Vec3, f32)> {
    let mut out = spheres.to_vec();
    for &slot in dirty {
        let sphere = &mut out[slot as usize];
        sphere.0 = place(sphere.0);
    }
    out
}

/// One scene size with its camera for one visible share.
struct Cell<'a> {
    /// Criterion id suffix `<size>/<visible %>`.
    label: String,
    /// Scene instances.
    instances: &'a [InstanceData],
    /// Camera view-projection hitting the visible share.
    view_proj: Mat4,
}

/// Linear and BVH single-query cells.
fn bench_queries(group: &mut BenchmarkGroup<'_, WallTime>, cell: &Cell<'_>, bvh: &CullBvh) {
    let mut scratch = CullScratch::new();
    let mut out = Vec::new();
    group.bench_function(format!("query_linear/{}", cell.label), |b| {
        b.iter(|| compact_visible_indices(std::hint::black_box(cell.instances), &cell.view_proj));
    });
    group.bench_function(format!("query_bvh/{}", cell.label), |b| {
        b.iter(|| {
            let frustum = Frustum::from_view_proj(std::hint::black_box(&cell.view_proj));
            bvh.query_frustum_into(&frustum, &mut scratch, &mut out);
            out.len()
        });
    });
}

/// Dirty-sync-plus-query frame alternating between two sphere sets.
fn bench_dirty_frame(
    group: &mut BenchmarkGroup<'_, WallTime>,
    id: String,
    cell: &Cell<'_>,
    sets: [Vec<(Vec3, f32)>; 2],
) {
    let dirty = movers(cell.instances.len());
    let [mut current, mut next] = sets;
    let mut bvh = CullBvh::from_spheres(&current);
    let (mut scratch, mut out) = (CullScratch::new(), Vec::new());
    group.bench_function(id, |b| {
        b.iter(|| {
            std::mem::swap(&mut current, &mut next);
            bvh.sync_spheres_changed(&current, &dirty);
            let frustum = Frustum::from_view_proj(&cell.view_proj);
            bvh.query_frustum_into(&frustum, &mut scratch, &mut out);
            out.len()
        });
    });
}

/// Dense-sync-plus-query frame alternating between two instance sets.
fn bench_dense_frame(group: &mut BenchmarkGroup<'_, WallTime>, cell: &Cell<'_>) {
    let dirty = movers(cell.instances.len());
    let mut current = cell.instances.to_vec();
    let mut next = current.clone();
    for &slot in &dirty {
        next[slot as usize].model_matrix.w_axis.x += JITTER_DELTA;
    }
    let mut bvh = CullBvh::new();
    sync_bvh_with_instances(&mut bvh, &current);
    let (mut scratch, mut out) = (CullScratch::new(), Vec::new());
    group.bench_function(format!("frame_bvh_dense_sync/{}", cell.label), |b| {
        b.iter(|| {
            std::mem::swap(&mut current, &mut next);
            sync_bvh_with_instances(&mut bvh, &current);
            let frustum = Frustum::from_view_proj(&cell.view_proj);
            bvh.query_frustum_into(&frustum, &mut scratch, &mut out);
            out.len()
        });
    });
}

/// All cells for one size and visible share.
fn bench_cell(group: &mut BenchmarkGroup<'_, WallTime>, cell: &Cell<'_>, rng: &mut Rng) {
    let spheres = spheres_of(cell.instances);
    let bvh = CullBvh::from_spheres(&spheres);
    let visible = compact_visible_indices(cell.instances, &cell.view_proj);
    let mut bvh_visible = Vec::new();
    let frustum = Frustum::from_view_proj(&cell.view_proj);
    bvh.query_frustum_into(&frustum, &mut CullScratch::new(), &mut bvh_visible);
    let (label, shown, total) = (&cell.label, visible.len(), cell.instances.len());
    assert_eq!(bvh_visible, visible, "BVH != linear ({label})");
    eprintln!("cull_bvh {label}: {shown} of {total} visible");
    bench_queries(group, cell, &bvh);

    let dirty = movers(spheres.len());
    let jitter = moved(&spheres, &dirty, |center| center + Vec3::X * JITTER_DELTA);
    let jitter_id = format!("frame_bvh_jitter_1pct/{}", cell.label);
    bench_dirty_frame(group, jitter_id, cell, [spheres.clone(), jitter]);
    let teleport = [
        moved(&spheres, &dirty, |_| rng.point()),
        moved(&spheres, &dirty, |_| rng.point()),
    ];
    let teleport_id = format!("frame_bvh_teleport_1pct/{}", cell.label);
    bench_dirty_frame(group, teleport_id, cell, teleport);
    bench_dense_frame(group, cell);
}

/// Cold build and six-face point-shadow cells for one size.
fn bench_size_extras(group: &mut BenchmarkGroup<'_, WallTime>, instances: &[InstanceData]) {
    let size = instances.len();
    let spheres = spheres_of(instances);
    group.bench_function(format!("build_bvh/{size}"), |b| {
        b.iter(|| CullBvh::from_spheres(std::hint::black_box(&spheres)));
    });
    let faces = shadow_views::point_all_faces(Vec3::ZERO, Meters::new(POINT_RANGE));
    group.bench_function(format!("shadow6_linear/{size}"), |b| {
        b.iter(|| {
            faces.each_ref().map(|face| {
                spheres
                    .iter()
                    .filter(|&&(center, radius)| face.sphere_visible(center, radius))
                    .count()
            })
        });
    });
    let bvh = CullBvh::from_spheres(&spheres);
    let (mut scratch, mut outs) = (CullScratch::new(), Vec::new());
    group.bench_function(format!("shadow6_bvh/{size}"), |b| {
        b.iter(|| bvh.query_frustums_into(&faces, &mut scratch, &mut outs));
    });
}

/// Registers every cell for one scene size.
fn bench_size(group: &mut BenchmarkGroup<'_, WallTime>, size: usize, rng: &mut Rng) {
    let instances = cloud(size, rng);
    for percent in VISIBLE_PERCENT {
        let cell = Cell {
            label: format!("{size}/{percent}pct"),
            instances: &instances,
            view_proj: camera_for_share(&instances, percent),
        };
        bench_cell(group, &cell, rng);
    }
    bench_size_extras(group, &instances);
}

// qual:api — criterion entry; called only by the generated harness, invisible to the call graph.
/// Criterion entry of the `cull_bvh` group.
fn bench_cull_bvh(c: &mut Criterion) {
    let mut rng = Rng(SEED);
    let mut group = c.benchmark_group("cull_bvh");
    for size in SIZES {
        bench_size(&mut group, size, &mut rng);
    }
    group.finish();
    frames::report_frame_series(&mut rng);
}

criterion_group! {
    name = benches;
    config = Criterion::default().sample_size(SAMPLES);
    targets = bench_cull_bvh
}
criterion_main!(benches);
