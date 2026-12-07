//! #337 F2 frame-time series: consecutive frames, each teleporting a fresh
//! 1 % of the instances (every `MOVER_STRIDE`th slot from a rotating
//! offset, so every slot moves once per 100 frames) and culling with one
//! camera. The linear scan ([`compact_visible_indices`]) and the BVH (dirty
//! sync plus query) are timed per frame, and p50 / p99 / max are printed: a
//! median hides a periodic rebuild spike, a p99 or a maximum does not.
//!
//! Acceptance (#337 F2): the BVH p99 is no worse than the linear p99. The
//! scene is the one of `benches/cull_bvh_bench` (shared `scene.rs`), and the
//! manual series uses only API that predates #337, so the same loop measures
//! the tree before and after. Run (ignored by default, release build):
//!
//! ```text
//! cargo test --release -p ornis-render --test cull_bvh_frames -- --ignored --nocapture
//! ```
//!
//! The short series below runs in CI as a smoke test of the same loop.

#[path = "../benches/cull_bvh_bench/scene.rs"]
mod scene;

use std::hint::black_box;
use std::time::{Duration, Instant};

use glam::{Mat4, Vec3};
use ornis_render::camera::Frustum;
use ornis_render::extraction::instance_sphere;
use ornis_render::{
    CullBvh, CullScratch, CullSyncMode, CullSyncStats, InstanceData, compact_visible_indices,
};

use scene::{
    MOVER_STRIDE, PERCENT, Rng, SEED, camera_for_share, cloud, random_instance, spheres_of,
};

/// Scene sizes of the manual series.
const SIZES: [usize; 2] = [10_000, 100_000];
/// Frames timed per manual series.
const FRAMES: usize = 2_000;
/// Leading frames left out of the statistics (cache warm-up).
const WARMUP: usize = 50;
/// Visible shares of the manual series, in percent.
const SERIES_PERCENT: [usize; 2] = [10, 100];
/// Percentile reported besides the median and the maximum.
const PERCENTILE: usize = 99;
/// Offset step between frames; coprime with `MOVER_STRIDE`, so the offsets
/// cycle through every residue.
const OFFSET_STEP: usize = 37;

/// Live state of one series: the scene, its BVH mirror, and reused buffers.
struct Series {
    /// Instances the linear path scans.
    instances: Vec<InstanceData>,
    /// Bounding spheres the BVH mirrors.
    spheres: Vec<(Vec3, f32)>,
    /// Slots teleported in the current frame.
    dirty: Vec<u32>,
    /// BVH over `spheres`, synced once per frame.
    bvh: CullBvh,
    /// Reused traversal scratch.
    scratch: CullScratch,
    /// Reused BVH query result.
    visible: Vec<u32>,
    /// Camera hitting the series' visible share.
    view_proj: Mat4,
}

impl Series {
    /// Series over a copy of `instances` with a camera showing `percent` %.
    fn new(instances: &[InstanceData], percent: usize) -> Self {
        let spheres = spheres_of(instances);
        Self {
            bvh: CullBvh::from_spheres(&spheres),
            view_proj: camera_for_share(instances, percent),
            instances: instances.to_vec(),
            spheres,
            dirty: Vec::new(),
            scratch: CullScratch::new(),
            visible: Vec::new(),
        }
    }

    /// Teleports a fresh 1 % of the instances for `frame` and lists them in
    /// `dirty`.
    fn teleport(&mut self, frame: usize, rng: &mut Rng) {
        let offset = frame * OFFSET_STEP % MOVER_STRIDE;
        let slots = (offset..self.instances.len()).step_by(MOVER_STRIDE);
        self.dirty.clear();
        self.dirty.extend(slots.map(|slot| slot as u32));
        for &slot in &self.dirty {
            self.instances[slot as usize] = random_instance(rng);
        }
    }

    /// Linear frame: one scan over every instance.
    fn linear_frame(&self) -> usize {
        compact_visible_indices(black_box(&self.instances), &self.view_proj).len()
    }

    /// BVH frame: refresh the dirty spheres, dirty sync, one query.
    fn bvh_frame(&mut self) -> CullSyncStats {
        for &slot in &self.dirty {
            self.spheres[slot as usize] = instance_sphere(&self.instances[slot as usize]);
        }
        let stats = self.bvh.sync_spheres_changed(&self.spheres, &self.dirty);
        let frustum = Frustum::from_view_proj(&self.view_proj);
        self.bvh
            .query_frustum_into(&frustum, &mut self.scratch, &mut self.visible);
        stats
    }

    /// Panics unless the last BVH answer equals the linear scan.
    fn assert_parity(&self, label: &str) {
        let linear = compact_visible_indices(&self.instances, &self.view_proj);
        assert_eq!(self.visible, linear, "BVH != linear ({label})");
    }
}

/// Wall time of one `frame` call; its result goes through `black_box`.
fn timed<T>(frame: impl FnOnce() -> T) -> Duration {
    let start = Instant::now();
    black_box(frame());
    start.elapsed()
}

/// `p50 / p99 / max` of `times`, sorted in place.
fn summary(times: &mut [Duration]) -> String {
    times.sort_unstable();
    let last = times.len() - 1;
    let rank = |percent: usize| times[last * percent / PERCENT];
    let (median, tail, max) = (rank(PERCENT / 2), rank(PERCENTILE), times[last]);
    format!("p50 {median:?} p{PERCENTILE} {tail:?} max {max:?}")
}

#[test]
#[ignore = "manual M1 benchmark; run with --release --ignored --nocapture"]
fn teleport_frame_series_reports_p99_and_max() {
    let mut rng = Rng(SEED);
    for size in SIZES {
        let instances = cloud(size, &mut rng);
        for percent in SERIES_PERCENT {
            let label = format!("{size}/{percent}pct");
            let mut series = Series::new(&instances, percent);
            let (mut linear, mut bvh) = (Vec::with_capacity(FRAMES), Vec::with_capacity(FRAMES));
            for frame in 0..FRAMES {
                series.teleport(frame, &mut rng);
                linear.push(timed(|| series.linear_frame()));
                bvh.push(timed(|| series.bvh_frame()));
            }
            series.assert_parity(&label);
            let (linear, bvh) = (summary(&mut linear[WARMUP..]), summary(&mut bvh[WARMUP..]));
            println!("cull_bvh frames {label} linear: {linear}");
            println!("cull_bvh frames {label} bvh:    {bvh}");
        }
    }
}

#[test]
fn short_teleport_series_stays_incremental_and_in_parity() {
    let mut rng = Rng(SEED);
    let instances = cloud(2_000, &mut rng);
    let mut series = Series::new(&instances, 10);
    let mut optimized = 0;
    for frame in 0..300 {
        series.teleport(frame, &mut rng);
        let stats = series.bvh_frame();
        assert_eq!(stats.mode, CullSyncMode::Incremental, "frame {frame}");
        optimized += stats.optimized;
        if frame % 50 == 49 {
            series.assert_parity(&format!("frame {frame}"));
        }
    }
    // 20 movers a frame, nearly all escaping their fat box: about 40 edits,
    // so the optimizer reinserts about 5 leaves a frame.
    assert!(optimized > 300 * 4, "{optimized}");
    let shape = series.bvh.validate().expect("tree validates");
    let fresh = CullBvh::from_spheres(&series.spheres)
        .validate()
        .expect("bulk tree validates");
    assert!(
        shape.sah_cost <= 1.25 * fresh.sah_cost,
        "{shape:?} vs {fresh:?}"
    );
}
