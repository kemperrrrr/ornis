//! #337 F2 frame-time series: [`FRAMES`] consecutive frames, each teleporting
//! a fresh 1 % of the instances (every [`MOVER_STRIDE`]th slot from a random
//! offset) and culling with one camera. The linear scan
//! ([`compact_visible_indices`]) and the BVH (dirty sync plus query) are
//! timed per frame and their p50 / p99 / max go to stderr: a median hides a
//! periodic rebuild spike, a p99 or a maximum does not.
//!
//! Acceptance (#337 F2): the BVH p99 is no worse than the linear p99.

use std::hint::black_box;
use std::time::{Duration, Instant};

use glam::{Mat4, Vec3};
use ornis_render::camera::Frustum;
use ornis_render::extraction::instance_sphere;
use ornis_render::{CullBvh, CullScratch, InstanceData, compact_visible_indices};

use crate::SIZES;
use crate::scene::{
    MOVER_STRIDE, PERCENT, Rng, camera_for_share, cloud, random_instance, spheres_of,
};

/// Frames timed per series.
const FRAMES: usize = 2_000;
/// Leading frames left out of the statistics (cache warm-up).
const WARMUP: usize = 50;
/// Visible shares of the series, in percent.
const SERIES_PERCENT: [usize; 2] = [10, 100];
/// Percentile reported besides the median and the maximum.
const PERCENTILE: usize = 99;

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

    /// Teleports a fresh 1 % of the instances and lists them in `dirty`.
    fn teleport(&mut self, rng: &mut Rng) {
        let offset = rng.below(MOVER_STRIDE);
        let slots = (offset..self.instances.len()).step_by(MOVER_STRIDE);
        self.dirty.clear();
        self.dirty.extend(slots.map(|slot| slot as u32));
        let instances = &mut self.instances;
        self.dirty
            .iter()
            .for_each(|&slot| instances[slot as usize] = random_instance(rng));
    }

    /// Linear frame: one scan over every instance.
    fn linear_frame(&self) -> usize {
        compact_visible_indices(black_box(&self.instances), &self.view_proj).len()
    }

    /// BVH frame: refresh the dirty spheres, dirty sync, one query.
    fn bvh_frame(&mut self) -> usize {
        let (instances, spheres) = (&self.instances, &mut self.spheres);
        self.dirty
            .iter()
            .for_each(|&slot| spheres[slot as usize] = instance_sphere(&instances[slot as usize]));
        self.bvh.sync_spheres_changed(&self.spheres, &self.dirty);
        let frustum = Frustum::from_view_proj(&self.view_proj);
        self.bvh
            .query_frustum_into(&frustum, &mut self.scratch, &mut self.visible);
        self.visible.len()
    }

    /// Panics unless the last BVH answer equals the linear scan.
    fn assert_parity(&self, label: &str) {
        let linear = compact_visible_indices(&self.instances, &self.view_proj);
        assert_eq!(
            self.visible, linear,
            "BVH != linear after the series ({label})"
        );
    }
}

/// Wall time of one `frame` call; its result goes through `black_box`.
fn timed(frame: impl FnOnce() -> usize) -> Duration {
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

/// Runs one series and prints both frame-time summaries.
fn run_series(instances: &[InstanceData], percent: usize, rng: &mut Rng) {
    let mut series = Series::new(instances, percent);
    let (mut linear, mut bvh) = (Vec::with_capacity(FRAMES), Vec::with_capacity(FRAMES));
    for _ in 0..FRAMES {
        series.teleport(rng);
        linear.push(timed(|| series.linear_frame()));
        bvh.push(timed(|| series.bvh_frame()));
    }
    let label = format!("{}/{percent}pct", instances.len());
    series.assert_parity(&label);
    let (linear, bvh) = (summary(&mut linear[WARMUP..]), summary(&mut bvh[WARMUP..]));
    eprintln!("cull_bvh frames {label} linear: {linear}");
    eprintln!("cull_bvh frames {label} bvh:    {bvh}");
}

/// Prints the teleport frame-time series for every size and visible share.
pub(crate) fn report_frame_series(rng: &mut Rng) {
    for size in SIZES {
        let instances = cloud(size, rng);
        for percent in SERIES_PERCENT {
            run_series(&instances, percent, rng);
        }
    }
}
