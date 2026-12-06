//! #239 CPU culling bench: linear [`compact_visible_indices`] versus
//! [`CullBvh`] on a deterministic 3D cloud of spheres at 10k and 100k
//! instances.
//!
//! Groups (Criterion ids `cull_bvh/<cell>/<size>/<visible %>`):
//! - `query_linear` / `query_bvh`: one camera query at 100 %, 10 %, and 1 %
//!   visible (field of view bisected to hit the share; the measured share
//!   goes to stderr at setup).
//! - `frame_bvh_jitter_1pct` / `frame_bvh_teleport_1pct`: dirty sync of a
//!   1 % mover subset (inside the fat box / to fresh random spots, churn
//!   rebalances amortized) plus the query.
//! - `frame_bvh_dense_sync`: dense sync from all instances (no change log)
//!   plus the query, the BVH worst case per frame.
//! - `build_bvh`: cold bulk build. `shadow6_linear` / `shadow6_bvh`: six
//!   point-shadow faces.
//!
//! Manual run: `cargo bench -p ornis-render --bench cull_bvh_bench`.

use criterion::measurement::WallTime;
use criterion::{BenchmarkGroup, Criterion, criterion_group, criterion_main};
use glam::{Mat4, Quat, Vec3};
use ornis_core::Meters;
use ornis_render::camera::Frustum;
use ornis_render::extraction::instance_sphere;
use ornis_render::{
    CullBvh, CullScratch, InstanceData, MaterialIdx, compact_visible_indices, shadow_views,
    sync_bvh_with_instances,
};

/// Scene sizes from the issue.
const SIZES: [usize; 2] = [10_000, 100_000];
/// Visible-share targets in percent.
const VISIBLE_PERCENT: [usize; 3] = [100, 10, 1];
/// Half extent (m) of the cubic sphere cloud centred at the origin.
const CLOUD_HALF: f32 = 200.0;
/// Smallest sphere radius (m).
const RADIUS_MIN: f32 = 0.3;
/// Radius span (m) above [`RADIUS_MIN`].
const RADIUS_SPAN: f32 = 2.5;
/// One mover per this many instances (1 %).
const MOVER_STRIDE: usize = 100;
/// Jitter (m) that stays inside the 0.25 m minimum fat-box margin.
const JITTER_DELTA: f32 = 0.05;
/// Camera distance from the cloud centre, in cloud half extents.
const EYE_DISTANCE_HALVES: f32 = 2.0;
/// Far plane, in cloud half extents (covers the far cloud face).
const FAR_HALVES: f32 = 4.0;
/// Near plane (m).
const NEAR: f32 = 0.1;
/// Frame aspect (16:9).
const ASPECT: f32 = 16.0 / 9.0;
/// Field-of-view search interval (radians).
const FOV_RANGE: (f32, f32) = (1.0e-4, 3.1);
/// Bisection steps for the field of view.
const FOV_STEPS: usize = 32;
/// Point-light range (m) for the six-face shadow cells.
const POINT_RANGE: f32 = 40.0;
/// Criterion samples per cell (keeps the full run in CI budget).
const SAMPLES: usize = 30;
/// Seed of the deterministic scene generator.
const SEED: u64 = 0x9E37_79B9_7F4A_7C15;
/// xorshift64* output multiplier.
const XORSHIFT_MUL: u64 = 0x2545_F491_4F6C_DD1D;
/// Low bits dropped when mapping a random word to `[0, 1)` (keeps 24).
const UNIT_SHIFT: u32 = 40;
/// xorshift64* shift triple.
const XORSHIFT: (u32, u32, u32) = (12, 25, 27);
/// Percent scale.
const PERCENT: usize = 100;

/// Deterministic xorshift64* generator.
struct Rng(u64);

impl Rng {
    // qual:allow(test_quality, untested) reason: "criterion helper runs only under cargo bench"
    /// Next value in `[0, 1)`.
    fn unit(&mut self) -> f32 {
        self.0 ^= self.0 >> XORSHIFT.0;
        self.0 ^= self.0 << XORSHIFT.1;
        self.0 ^= self.0 >> XORSHIFT.2;
        let word = self.0.wrapping_mul(XORSHIFT_MUL) >> UNIT_SHIFT;
        word as f32 / (1_u64 << (u64::BITS - UNIT_SHIFT)) as f32
    }

    // qual:allow(test_quality, untested) reason: "criterion helper runs only under cargo bench"
    /// Point uniformly inside the cloud cube.
    fn point(&mut self) -> Vec3 {
        let unit = Vec3::new(self.unit(), self.unit(), self.unit());
        unit * (2.0 * CLOUD_HALF) - Vec3::ONE * CLOUD_HALF
    }
}

// qual:allow(test_quality, untested) reason: "criterion helper runs only under cargo bench"
/// Instance whose [`instance_sphere`] is `(center, radius)`.
fn instance(center: Vec3, radius: f32) -> InstanceData {
    let scale = Vec3::ONE * radius;
    InstanceData {
        model_matrix: Mat4::from_scale_rotation_translation(scale, Quat::IDENTITY, center),
        normal_matrix: Mat4::IDENTITY,
        material_index: MaterialIdx::from_raw(0),
    }
}

// qual:allow(test_quality, untested) reason: "criterion helper runs only under cargo bench"
/// `count` instances scattered through the cloud.
fn cloud(count: usize, rng: &mut Rng) -> Vec<InstanceData> {
    (0..count)
        .map(|_| {
            let center = rng.point();
            instance(center, RADIUS_MIN + RADIUS_SPAN * rng.unit())
        })
        .collect()
}

// qual:allow(test_quality, untested) reason: "criterion helper runs only under cargo bench"
/// Camera view-projection looking at the cloud centre with `fov` radians.
fn camera(fov: f32) -> Mat4 {
    let eye = Vec3::new(0.0, 0.0, CLOUD_HALF * EYE_DISTANCE_HALVES);
    let view = glam::camera::rh::view::look_at_mat4(eye, Vec3::ZERO, Vec3::Y);
    let proj =
        glam::camera::rh::proj::directx::perspective(fov, ASPECT, NEAR, CLOUD_HALF * FAR_HALVES);
    proj * view
}

// qual:allow(test_quality, untested) reason: "criterion helper runs only under cargo bench"
/// Smallest field of view whose frustum keeps at least `percent` % of
/// `instances` (bisection over [`FOV_RANGE`]).
fn camera_for_share(instances: &[InstanceData], percent: usize) -> Mat4 {
    let wanted = (instances.len() * percent).div_ceil(PERCENT);
    let (mut lo, mut hi) = FOV_RANGE;
    for _ in 0..FOV_STEPS {
        let mid = (lo + hi) / 2.0;
        if compact_visible_indices(instances, &camera(mid)).len() >= wanted {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    camera(hi)
}

// qual:allow(test_quality, untested) reason: "criterion helper runs only under cargo bench"
/// Bounding spheres of `instances`.
fn spheres_of(instances: &[InstanceData]) -> Vec<(Vec3, f32)> {
    instances.iter().map(instance_sphere).collect()
}

// qual:allow(test_quality, untested) reason: "criterion helper runs only under cargo bench"
/// Every [`MOVER_STRIDE`]th slot.
fn movers(count: usize) -> Vec<u32> {
    (0..count as u32).step_by(MOVER_STRIDE).collect()
}

// qual:allow(test_quality, untested) reason: "criterion helper runs only under cargo bench"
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

// qual:allow(test_quality, untested) reason: "criterion helper runs only under cargo bench"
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

// qual:allow(test_quality, untested) reason: "criterion helper runs only under cargo bench"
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

// qual:allow(test_quality, untested) reason: "criterion helper runs only under cargo bench"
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

// qual:allow(test_quality, untested) reason: "criterion helper runs only under cargo bench"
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

// qual:allow(test_quality, untested) reason: "criterion helper runs only under cargo bench"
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

// qual:allow(test_quality, untested) reason: "criterion helper runs only under cargo bench"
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
    group.sample_size(SAMPLES);
    for size in SIZES {
        bench_size(&mut group, size, &mut rng);
    }
    group.finish();
}

criterion_group!(benches, bench_cull_bvh);
criterion_main!(benches);
