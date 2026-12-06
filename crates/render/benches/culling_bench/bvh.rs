//! #239 CPU BVH culling benchmark group (`culling_bvh`): compares [`CullBvh`]
//! camera compaction, shared 6-face point-shadow queries, and 1% dirty-slot
//! fat-AABB updates at 10k and 100k instances against the linear `cpu_*` baseline.

use criterion::{BenchmarkGroup, Criterion, measurement::WallTime};
use glam::{Mat4, Vec3};
use ornis_core::Meters;
use ornis_render::camera::Frustum;
use ornis_render::{
    CullBvh, InstanceData, ShadowQuery, compact_visible_indices, compact_visible_indices_with_bvh,
    sync_bvh_with_instances,
};

use super::{SIZE_10K, SIZE_100K, camera_view_proj, scene_line};

/// Stride for the 1% dynamic mover subset (`1 / 100` instances per frame).
const ONE_PERCENT_STRIDE: usize = 100;

/// Per-frame jitter amplitude (m) staying inside the fat-AABB margin (`0.25 m`).
const JITTER_DELTA_X: f32 = 0.05;

/// Point-light shadow range (m) covering the local neighbourhood near the origin.
const POINT_SHADOW_RANGE_M: f32 = 25.0;

// qual:allow(test_quality, untested) reason: "criterion entry runs only under cargo bench"
/// Benchmarks [`CullBvh`] frustum compaction, 6-face shadow queries, and 1%
/// incremental fat-AABB sync at 10k and 100k instances.
pub(super) fn bench_cpu_bvh(c: &mut Criterion) {
    let run = |crit: &mut Criterion| {
        let view_proj = camera_view_proj();
        let shadow_faces =
            ShadowQuery::point_all_faces(Vec3::ZERO, Meters::new(POINT_SHADOW_RANGE_M));
        let mut group = crit.benchmark_group("culling_bvh");
        for (count, label) in [(SIZE_10K, "10k"), (SIZE_100K, "100k")] {
            bench_one_size(&mut group, count, label, &view_proj, &shadow_faces);
        }
        group.finish();
    };
    run(c);
}

// qual:allow(test_quality, untested) reason: "criterion helper runs only under cargo bench"
/// Registers the CPU BVH query and sync benchmark cells for one scene size.
pub(super) fn bench_one_size(
    group: &mut BenchmarkGroup<'_, WallTime>,
    count: usize,
    label: &str,
    view_proj: &Mat4,
    shadow_faces: &[Frustum; 6],
) {
    let run = |grp: &mut BenchmarkGroup<'_, WallTime>| {
        let instances = scene_line(count);
        let expected = compact_visible_indices(&instances, view_proj);
        let mut bvh = CullBvh::new();
        sync_bvh_with_instances(&mut bvh, &instances);
        assert_eq!(
            compact_visible_indices_with_bvh(&instances, &bvh, view_proj),
            expected,
            "CullBvh must match linear compact_visible_indices ({label})"
        );
        grp.bench_function(format!("cpu_bvh_{label}"), |b| {
            b.iter(|| {
                std::hint::black_box(compact_visible_indices_with_bvh(
                    std::hint::black_box(&instances),
                    std::hint::black_box(&bvh),
                    view_proj,
                ))
            })
        });
        grp.bench_function(format!("cpu_bvh_point_shadow_6_faces_{label}"), |b| {
            b.iter(|| {
                let faces = std::hint::black_box(shadow_faces.as_slice());
                std::hint::black_box(bvh.query_many_frustums(faces))
            })
        });
        bench_jitter_sync(grp, &mut bvh, &instances, label);
    };
    run(group);
}

// qual:allow(test_quality, untested) reason: "criterion helper runs only under cargo bench"
/// Benchmarks `sync_spheres_changed` on a 1% mover subset inside fat AABBs.
pub(super) fn bench_jitter_sync(
    group: &mut BenchmarkGroup<'_, WallTime>,
    bvh: &mut CullBvh,
    instances: &[InstanceData],
    label: &str,
) {
    let run = |grp: &mut BenchmarkGroup<'_, WallTime>, tree: &mut CullBvh| {
        let base_spheres: Vec<(Vec3, f32)> = instances
            .iter()
            .map(ornis_render::extraction::instance_sphere)
            .collect();
        let mut jittered = base_spheres.clone();
        let dirty: Vec<u32> = (0..instances.len())
            .step_by(ONE_PERCENT_STRIDE)
            .map(|idx| idx as u32)
            .collect();
        for &slot in &dirty {
            jittered[slot as usize].0.x += JITTER_DELTA_X;
        }
        let mut toggle = false;
        grp.bench_function(format!("cpu_bvh_sync_1pct_jitter_{label}"), |b| {
            b.iter(|| {
                toggle = !toggle;
                let src = if toggle { &jittered } else { &base_spheres };
                std::hint::black_box(tree.sync_spheres_changed(src, &dirty))
            })
        });
    };
    run(group, bvh);
}
