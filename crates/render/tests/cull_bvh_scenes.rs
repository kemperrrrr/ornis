//! #337 F8 and F1 measurements.
//!
//! F8: the BVH against the linear scans on three scenes — the uniform
//! cloud of `benches/cull_bvh_bench`, a clustered cloud, and a cloud whose
//! radii spread over two orders of magnitude. Each frame jitters 1 % of the
//! instances and refreshes the sphere mirrors every path reads (outside
//! the timing, as the renderer mirrors every upload in every mode), then
//! culls with one camera through five paths (#337 review F-05):
//!
//! - `linear`: the renderer's `Linear` / `Auto` scan ([`SphereLanes`]);
//! - `scalar`: the per-sphere scan of the array-of-structs mirror;
//! - `auto`: the renderer's default `Auto` scan
//!   ([`SphereLanes::scan_parallel`]: the `linear` scan on the rayon pool
//!   once the kept groups hold two chunks);
//! - `bvh`: the dirty sync of the moved slots plus the query;
//! - `matrices`: [`compact_visible_indices`], which derives every sphere
//!   from two matrices per call (the reference of the first F8 report;
//!   listed for context only).
//!
//! p50 / p99 / max per path are printed, plus `tighten`: the refit of the
//! group boxes the jitter widened (part of every upload of the renderer),
//! `auto tasks`: the frames the parallel scan actually ran on the pool
//! (the gate only holds `auto` to the tight ratio against `linear` when it
//! did; below two kept chunks it is the same single-thread scan plus the
//! kept-groups pass), and `ratio auto/linear` / `ratio linear/scalar`: the
//! paired per-frame ratios of the paths timed back to back, whose p50 the
//! gate reads instead of the ratio of two pooled p50s (a machine drifting
//! between the paths cannot skew it). CI gates the in-run ratios of
//! `linear` to `scalar` and of `auto` to `linear`
//! (`.github/scripts/cull-bvh-wall-check.py`).
//!
//! #233 review F1: the million series times `linear` against `auto` on the
//! uniform cloud (random slot order, so no group is skipped) at 10, 50, and
//! 100 % visible — the case the rayon pool is for.
//!
//! F1: the end-to-end host frame — ECS extract, the renderer's sphere mirror
//! diffed slot by slot, then either a dirty BVH sync plus one query or the
//! linear scan — on an ECS scene that moves 1 % of its entities per frame.
//!
//! Run (ignored by default, release build):
//!
//! ```text
//! cargo test --release -p ornis-render --test cull_bvh_scenes -- --ignored --nocapture
//! ```
//!
//! The short checks at the end run in CI: every path agrees on every scene,
//! and the host frame stays on the dirty path.

#[path = "../benches/cull_bvh_bench/f8.rs"]
mod f8;
#[allow(dead_code)]
#[path = "../benches/cull_bvh_bench/scene.rs"]
mod scene;

use std::hint::black_box;
use std::time::{Duration, Instant};

use glam::{Mat4, Vec3};
use ornis_assets::scene::{MaterialDesc, MeshDesc, TransformDesc};
use ornis_core::{Engine, Entity};
use ornis_render::camera::Frustum;
use ornis_render::extraction::{
    FrameUpload, cull_frame_upload, extract_render_data_with_changes, instance_sphere,
};
use ornis_render::{
    CullBvh, CullScratch, CullSyncMode, CullSyncStats, InstanceData, ScanParts, SphereLanes,
    compact_visible_indices,
};

use f8::{CLOUD_HALF, Cell, JITTER, instance_at, scenes};
use scene::{MOVER_STRIDE, PERCENT, Rng, SEED, camera_for_share, cloud, spheres_of};

/// Instances per manual scene.
const SIZE: usize = 100_000;
/// Frames timed per manual series.
const FRAMES: usize = 1_000;
/// Leading frames left out of the statistics.
const WARMUP: usize = 50;
/// Visible shares of the manual series, in percent.
const SHARES: [usize; 3] = [1, 10, 100];
/// Percentile reported besides the median and the maximum.
const PERCENTILE: usize = 99;
/// Entities of the manual end-to-end host series.
const ECS_SIZE: usize = 20_000;
/// The F8 paths, in timing and report order.
const PATHS: [&str; 5] = ["linear", "scalar", "auto", "bvh", "matrices"];
/// Instances of the million series.
const MILLION: usize = 1_000_000;
/// Frames timed per million series.
const MILLION_FRAMES: usize = 200;
/// Visible shares of the million series, in percent.
const MILLION_SHARES: [usize; 3] = [10, 50, 100];

/// Live state of one F8 series.
struct Series {
    instances: Vec<InstanceData>,
    spheres: Vec<(Vec3, f32)>,
    lanes: SphereLanes,
    dirty: Vec<u32>,
    bvh: CullBvh,
    scratch: CullScratch,
    visible: Vec<u32>,
    frustum: Frustum,
    view_proj: Mat4,
    parts: ScanParts,
}

impl Series {
    fn new(instances: &[InstanceData], percent: usize) -> Self {
        let spheres = spheres_of(instances);
        let view_proj = camera_for_share(instances, percent);
        Self {
            bvh: CullBvh::from_spheres(&spheres),
            lanes: SphereLanes::from_spheres(&spheres),
            instances: instances.to_vec(),
            spheres,
            dirty: Vec::new(),
            scratch: CullScratch::new(),
            visible: Vec::new(),
            frustum: Frustum::from_view_proj(&view_proj),
            view_proj,
            parts: ScanParts::default(),
        }
    }

    /// Jitters every [`MOVER_STRIDE`]th instance from a rotating offset and
    /// refreshes both sphere mirrors (shared by every path; the tree syncs
    /// inside [`Self::bvh`]).
    fn jitter(&mut self, frame: usize, rng: &mut Rng) {
        let offset = frame % MOVER_STRIDE;
        self.dirty.clear();
        let movers = (offset..self.instances.len()).step_by(MOVER_STRIDE);
        self.dirty.extend(movers.map(|slot| slot as u32));
        for &slot in &self.dirty {
            let slot = slot as usize;
            let (center, radius) = self.spheres[slot];
            let shift = (rng.point() / CLOUD_HALF) * JITTER;
            self.instances[slot] = instance_at(center + shift, radius);
            self.spheres[slot] = instance_sphere(&self.instances[slot]);
            self.lanes.set(slot, self.spheres[slot]);
        }
    }

    fn linear(&mut self) -> usize {
        let limit = self.lanes.len();
        self.lanes.scan(&self.frustum, limit, &mut self.visible);
        self.visible.len()
    }

    fn scalar(&mut self) -> usize {
        self.visible.clear();
        let frustum = &self.frustum;
        let visible = self
            .spheres
            .iter()
            .enumerate()
            .filter(|(_, sphere)| frustum.sphere_visible(sphere.0, sphere.1));
        self.visible.extend(visible.map(|(slot, _)| slot as u32));
        self.visible.len()
    }

    fn auto(&mut self) -> usize {
        let limit = self.lanes.len();
        self.lanes
            .scan_parallel(&self.frustum, limit, &mut self.parts, &mut self.visible);
        self.visible.len()
    }

    /// Refits the group boxes the jitter widened, as the renderer does
    /// after every upload.
    fn tighten(&mut self) -> usize {
        self.lanes.tighten();
        self.lanes.len()
    }

    fn bvh(&mut self) -> usize {
        self.bvh.sync_spheres_changed(&self.spheres, &self.dirty);
        self.bvh
            .query_frustum_into(&self.frustum, &mut self.scratch, &mut self.visible);
        self.visible.len()
    }

    fn matrices(&self) -> usize {
        compact_visible_indices(black_box(&self.instances), &self.view_proj).len()
    }

    /// Runs path `index` of [`PATHS`].
    fn run(&mut self, index: usize) -> usize {
        match index {
            0 => self.linear(),
            1 => self.scalar(),
            2 => self.auto(),
            3 => self.bvh(),
            _ => self.matrices(),
        }
    }

    /// Panics unless every path lists the slots of the matrix reference.
    fn assert_parity(&mut self, label: &str) {
        let reference = compact_visible_indices(&self.instances, &self.view_proj);
        for (index, path) in PATHS.iter().enumerate().take(PATHS.len() - 1) {
            self.run(index);
            assert_eq!(self.visible, reference, "{path} != matrices ({label})");
        }
    }
}

/// Wall time of one `frame` call.
fn timed<T>(frame: impl FnOnce() -> T) -> Duration {
    let start = Instant::now();
    black_box(frame());
    start.elapsed()
}

/// `p50 / p99 / max / mean` of `times`, sorted in place.
fn summary(times: &mut [Duration]) -> String {
    times.sort_unstable();
    let rank = |percent: usize| times[(times.len() - 1) * percent / PERCENT];
    let mean = times.iter().sum::<Duration>() / times.len() as u32;
    format!(
        "p50 {:?} p{PERCENTILE} {:?} max {:?} mean {mean:?}",
        rank(PERCENT / 2),
        rank(PERCENTILE),
        rank(PERCENT)
    )
}

/// `p50 / p99 / max / mean` of the per-frame ratios `times / reference`
/// (both warmup-trimmed), the paired statistic the gate reads: the two
/// paths run back to back in every frame, so the machine's drift between
/// them cancels instead of piling into one pooled p50.
fn ratio_summary(times: &[Duration], reference: &[Duration]) -> String {
    let mut ratios: Vec<f64> = times
        .iter()
        .zip(reference)
        .map(|(time, reference)| time.as_secs_f64() / reference.as_secs_f64())
        .collect();
    ratios.sort_by(f64::total_cmp);
    let rank = |percent: usize| ratios[(ratios.len() - 1) * percent / PERCENT];
    let mean = ratios.iter().sum::<f64>() / ratios.len() as f64;
    format!(
        "p50 {:.3} p{PERCENTILE} {:.3} max {:.3} mean {mean:.3}",
        rank(PERCENT / 2),
        rank(PERCENTILE),
        rank(PERCENT)
    )
}

/// One drawable sphere entity per position, for the host series.
fn ecs_scene(positions: &[Vec3]) -> (Engine, Vec<Entity>) {
    let mut engine = Engine::new();
    let store = engine.world_mut().store_mut().expect("store");
    let entities = positions
        .iter()
        .map(|&at| {
            let entity = store.create_entity();
            store.insert(entity, TransformDesc::from_translation(at));
            store.insert(entity, MeshDesc::default());
            store.insert(entity, MaterialDesc::default());
            entity
        })
        .collect();
    (engine, entities)
}

/// Moves every [`MOVER_STRIDE`]th entity (rotating offset) by a jitter.
fn move_entities(engine: &mut Engine, entities: &[Entity], frame: usize, rng: &mut Rng) {
    let store = engine.world_mut().store_mut().expect("store");
    let movers = entities.iter().skip(frame % MOVER_STRIDE);
    for &entity in movers.step_by(MOVER_STRIDE) {
        let at = rng.point();
        store.insert(entity, TransformDesc::from_translation(at));
    }
}

/// The renderer's frame culler on the host (#337): a sphere mirror of the
/// upload diffed slot by slot (array-of-structs and lanes), then a dirty
/// BVH sync over the changed slots plus one query, or the linear scan.
#[derive(Default)]
struct HostCuller {
    /// Bounding sphere of every instance of the last upload.
    spheres: Vec<(Vec3, f32)>,
    /// Lanes of [`Self::spheres`].
    lanes: SphereLanes,
    /// Ascending slots whose sphere changed in the last upload.
    changed: Vec<u32>,
    /// Tree over [`Self::spheres`].
    bvh: CullBvh,
    /// Query scratch.
    scratch: CullScratch,
    /// Visible slots of the last cull.
    visible: Vec<u32>,
}

impl HostCuller {
    /// Mirrors `upload`: densely when the instance count changed, else the
    /// slots whose sphere changed (then refits their lane groups, as the
    /// renderer does; `Series::jitter` leaves them widened).
    fn mirror(&mut self, upload: &FrameUpload) {
        self.changed.clear();
        if self.spheres.len() != upload.instances.len() {
            self.spheres = upload.instances.iter().map(instance_sphere).collect();
            self.lanes.rebuild(&self.spheres);
            self.changed.extend(0..self.spheres.len() as u32);
            return;
        }
        for (slot, instance) in upload.instances.iter().enumerate() {
            let sphere = instance_sphere(instance);
            if sphere != self.spheres[slot] {
                self.spheres[slot] = sphere;
                self.lanes.set(slot, sphere);
                self.changed.push(slot as u32);
            }
        }
        self.lanes.tighten();
    }

    /// Mirrors `upload` and syncs the tree over the changed slots.
    fn sync(&mut self, upload: &FrameUpload) -> CullSyncStats {
        let reshaped = self.spheres.len() != upload.instances.len();
        self.mirror(upload);
        match reshaped {
            true => self.bvh.sync_spheres(&self.spheres),
            false => self.bvh.sync_spheres_changed(&self.spheres, &self.changed),
        }
    }

    /// Ascending slots of the last sync visible in `view_proj`, by the tree.
    fn cull(&mut self, view_proj: &Mat4) -> &[u32] {
        let frustum = Frustum::from_view_proj(view_proj);
        self.bvh
            .query_frustum_into(&frustum, &mut self.scratch, &mut self.visible);
        &self.visible
    }

    /// Ascending slots of the last mirror visible in `view_proj`, by the
    /// linear scan.
    fn scan(&mut self, view_proj: &Mat4) -> &[u32] {
        let frustum = Frustum::from_view_proj(view_proj);
        let limit = self.lanes.len();
        self.lanes.scan(&frustum, limit, &mut self.visible);
        &self.visible
    }
}

/// One host frame through the BVH: extract, mirror and sync, query.
fn bvh_host_frame(engine: &Engine, culler: &mut HostCuller, view_proj: &Mat4) -> usize {
    let store = engine.world().store().expect("store");
    let (upload, _) = extract_render_data_with_changes(store);
    culler.sync(&upload);
    culler.cull(view_proj).len()
}

/// One host frame through the linear scan: extract, mirror, scan.
fn linear_host_frame(engine: &Engine, culler: &mut HostCuller, view_proj: &Mat4) -> usize {
    let store = engine.world().store().expect("store");
    let (upload, _) = extract_render_data_with_changes(store);
    culler.mirror(&upload);
    culler.scan(view_proj).len()
}

#[test]
#[ignore = "manual M1/x86 benchmark; run with --release --ignored --nocapture"]
fn scene_series_report_bvh_against_tuned_linear_passes() {
    let mut rng = Rng(SEED ^ 1);
    for (name, instances) in scenes(SIZE) {
        for percent in SHARES {
            let label = format!("{name}/{SIZE}/{percent}pct");
            let mut series = Series::new(&instances, percent);
            let mut times: [Vec<Duration>; PATHS.len()] = Default::default();
            let mut refits = Vec::new();
            let mut pool_frames = 0;
            for frame in 0..FRAMES {
                series.jitter(frame, &mut rng);
                refits.push(timed(|| series.tighten()));
                for (index, samples) in times.iter_mut().enumerate() {
                    samples.push(timed(|| series.run(index)));
                    pool_frames += usize::from(index == 2 && series.parts.tasks() >= 2);
                }
            }
            series.assert_parity(&label);
            let auto_vs_linear = ratio_summary(&times[2][WARMUP..], &times[0][WARMUP..]);
            let linear_vs_scalar = ratio_summary(&times[0][WARMUP..], &times[1][WARMUP..]);
            for (path, samples) in PATHS.iter().zip(&mut times) {
                let line = summary(&mut samples[WARMUP..]);
                println!("cull scenes {label} {path:8}: {line}");
            }
            let line = summary(&mut refits[WARMUP..]);
            println!("cull scenes {label} tighten : {line}");
            println!("cull scenes {label} ratio auto/linear: {auto_vs_linear}");
            println!("cull scenes {label} ratio linear/scalar: {linear_vs_scalar}");
            println!("cull scenes {label} auto tasks: {pool_frames} of {FRAMES}");
        }
    }
}

#[test]
#[ignore = "manual M1/x86 benchmark; run with --release --ignored --nocapture"]
fn million_series_report_auto_against_linear() {
    let mut rng = Rng(SEED ^ 5);
    let instances = cloud(MILLION, &mut Rng(SEED));
    for percent in MILLION_SHARES {
        let label = format!("uniform/{MILLION}/{percent}pct");
        let mut series = Series::new(&instances, percent);
        let (mut linear, mut auto, mut refits) = (Vec::new(), Vec::new(), Vec::new());
        let mut pool_frames = 0;
        for frame in 0..MILLION_FRAMES {
            series.jitter(frame, &mut rng);
            refits.push(timed(|| series.tighten()));
            linear.push(timed(|| series.linear()));
            auto.push(timed(|| series.auto()));
            if series.parts.tasks() >= 2 {
                pool_frames += 1;
            }
        }
        series.auto();
        let listed = series.visible.clone();
        series.linear();
        assert_eq!(series.visible, listed, "{label}");
        let auto_vs_linear = ratio_summary(&auto[WARMUP..], &linear[WARMUP..]);
        for (path, samples) in [
            ("linear", &mut linear),
            ("auto", &mut auto),
            ("tighten", &mut refits),
        ] {
            let line = summary(&mut samples[WARMUP..]);
            println!("cull scenes {label} {path:8}: {line}");
        }
        println!("cull scenes {label} ratio auto/linear: {auto_vs_linear}");
        println!("cull scenes {label} auto tasks: {pool_frames} of {MILLION_FRAMES}");
    }
}

#[test]
#[ignore = "manual M1/x86 benchmark; run with --release --ignored --nocapture"]
fn host_frame_series_reports_extract_sync_cull() {
    let mut rng = Rng(SEED ^ 2);
    let positions: Vec<Vec3> = (0..ECS_SIZE).map(|_| rng.point()).collect();
    let (mut engine, entities) = ecs_scene(&positions);
    let (warm, _) = extract_render_data_with_changes(engine.world().store().expect("store"));
    for percent in SHARES {
        let view_proj = camera_for_share(&warm.instances, percent);
        let (mut scanner, mut tree) = (HostCuller::default(), HostCuller::default());
        let (mut linear, mut bvh) = (Vec::new(), Vec::new());
        for frame in 0..FRAMES {
            move_entities(&mut engine, &entities, frame, &mut rng);
            bvh.push(timed(|| bvh_host_frame(&engine, &mut tree, &view_proj)));
            linear.push(timed(|| {
                linear_host_frame(&engine, &mut scanner, &view_proj)
            }));
        }
        let label = format!("{ECS_SIZE}/{percent}pct");
        let (linear, bvh) = (summary(&mut linear[WARMUP..]), summary(&mut bvh[WARMUP..]));
        println!("host frames {label} linear: {linear}");
        println!("host frames {label} bvh:    {bvh}");
    }
}

#[test]
fn every_path_agrees_on_every_scene() {
    let mut rng = Rng(SEED ^ 3);
    for (name, instances) in scenes(3_000) {
        for percent in SHARES {
            let mut series = Series::new(&instances, percent);
            for frame in 0..8 {
                series.jitter(frame, &mut rng);
                series.bvh();
            }
            series.assert_parity(&format!("{name}/{percent}pct"));
        }
    }
}

#[test]
fn spread_scene_spans_two_orders_of_magnitude() {
    let spheres = spheres_of(&scenes(2_000)[2].1);
    let (low, high) = spheres
        .iter()
        .fold((f32::MAX, 0.0_f32), |(low, high), &(_, r)| {
            (low.min(r), high.max(r))
        });
    assert!(high / low > 50.0, "radii {low}..{high}");
}

#[test]
fn host_frames_stay_on_the_dirty_path_and_match_the_linear_cull() {
    let mut rng = Rng(SEED ^ 4);
    let positions: Vec<Vec3> = (0..1_000).map(|_| rng.point()).collect();
    let (mut engine, entities) = ecs_scene(&positions);
    let (warm, _) = extract_render_data_with_changes(engine.world().store().expect("store"));
    let view_proj = camera_for_share(&warm.instances, 10);
    let mut culler = HostCuller::default();
    bvh_host_frame(&engine, &mut culler, &view_proj);
    for frame in 0..12 {
        move_entities(&mut engine, &entities, frame, &mut rng);
        let store = engine.world().store().expect("store");
        let (upload, _) = extract_render_data_with_changes(store);
        let stats = culler.sync(&upload);
        assert_eq!(stats.mode, CullSyncMode::Incremental, "frame {frame}");
        let most = upload.instances.len() * 9 / 10;
        assert!(stats.skipped >= most, "{stats:?}");
        let kept: Vec<_> = culler
            .cull(&view_proj)
            .iter()
            .map(|&slot| upload.instance_entities[slot as usize])
            .collect();
        let scanned = culler.scan(&view_proj).to_vec();
        assert_eq!(scanned, culler.cull(&view_proj), "frame {frame}");
        let mut linear = upload;
        cull_frame_upload(&mut linear, &view_proj);
        assert_eq!(kept, linear.instance_entities, "frame {frame}");
    }
}

#[test]
fn f8_cells_list_what_the_linear_passes_list() {
    for name in ["uniform", "clustered", "spread"] {
        for percent in [1, 10] {
            let mut cell = Cell::new(name, 2_000, percent);
            let reference = cell.reference();
            assert_eq!(cell.linear(), reference, "{name}/{percent}pct linear");
            assert_eq!(cell.scalar(), reference, "{name}/{percent}pct scalar");
            assert_eq!(cell.bvh_query(), reference, "{name}/{percent}pct query");
            assert!(
                reference * PERCENT >= 2_000 * percent,
                "{name}/{percent}pct share"
            );
            let moved = cell.reference_moved();
            assert_eq!(cell.bvh_frame(), moved, "{name}/{percent}pct bvh frame");
            assert_eq!(
                cell.linear_frame(),
                moved,
                "{name}/{percent}pct linear frame"
            );
        }
    }
}
