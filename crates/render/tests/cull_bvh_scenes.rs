//! #337 F8 and F1 measurements.
//!
//! F8: the BVH against tuned linear passes on three scenes — the uniform
//! cloud of `benches/cull_bvh_bench`, a clustered cloud, and a cloud whose
//! radii spread over two orders of magnitude. Each frame jitters 1 % of the
//! instances, then culls with one camera through four paths: the reference
//! linear scan ([`compact_visible_indices`]), a structure-of-arrays scan
//! the compiler vectorizes, the same scan split over the rayon pool, and the
//! BVH (dirty sync plus query). p50 / p99 / max per path are printed.
//!
//! F1: the end-to-end host frame — ECS extract, the renderer's sphere mirror
//! with a dirty BVH sync over the changed slots, one query — against extract
//! plus the linear cull, on an ECS scene that moves 1 % of its entities per
//! frame.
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
use std::ops::Range;
use std::time::{Duration, Instant};

use glam::{Mat4, Vec3, Vec4};
use ornis_assets::scene::{MaterialDesc, MeshDesc, TransformDesc};
use ornis_core::{Engine, Entity};
use ornis_render::camera::Frustum;
use ornis_render::extraction::{
    FrameUpload, cull_frame_upload, extract_render_data_with_changes, instance_sphere,
};
use ornis_render::{
    CullBvh, CullScratch, CullSyncMode, CullSyncStats, InstanceData, compact_visible_indices,
};
use rayon::iter::{IntoParallelIterator, ParallelIterator};

use f8::{CLOUD_HALF, Cell, JITTER, instance_at, scenes};
use scene::{MOVER_STRIDE, PERCENT, Rng, SEED, camera_for_share, spheres_of};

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
/// Lanes of one vectorized plane test.
const LANES: usize = 8;

/// Structure-of-arrays copy of the instance spheres.
#[derive(Default)]
struct Soa {
    x: Vec<f32>,
    y: Vec<f32>,
    z: Vec<f32>,
    r: Vec<f32>,
}

impl Soa {
    /// Writes the sphere of every listed slot.
    fn refresh(&mut self, spheres: &[(Vec3, f32)], slots: impl Iterator<Item = usize>) {
        for slot in slots {
            let (center, radius) = spheres[slot];
            (self.x[slot], self.y[slot], self.z[slot]) = (center.x, center.y, center.z);
            self.r[slot] = radius;
        }
    }

    /// SoA copy of `spheres`.
    fn of(spheres: &[(Vec3, f32)]) -> Self {
        let column = |pick: fn(&(Vec3, f32)) -> f32| spheres.iter().map(pick).collect();
        Self {
            x: column(|sphere| sphere.0.x),
            y: column(|sphere| sphere.0.y),
            z: column(|sphere| sphere.0.z),
            r: column(|sphere| sphere.1),
        }
    }

    /// Whether `slot` passes every plane, as [`Frustum::sphere_visible`]
    /// decides it for finite input.
    fn visible(&self, planes: &[Vec4; 6], slot: usize) -> bool {
        planes.iter().all(|plane| {
            let distance = plane.x * self.x[slot] + plane.y * self.y[slot] + plane.z * self.z[slot];
            distance + plane.w >= -self.r[slot]
        })
    }

    /// Appends the visible slots of `range` to `out`, [`LANES`] at a time
    /// through a branch-free mask the compiler vectorizes.
    fn scan(&self, planes: &[Vec4; 6], range: Range<usize>, out: &mut Vec<u32>) {
        let mut start = range.start;
        while start + LANES <= range.end {
            let lanes = start..start + LANES;
            let x = &self.x[lanes.clone()];
            let y = &self.y[lanes.clone()];
            let z = &self.z[lanes.clone()];
            let r = &self.r[lanes];
            let mut mask = [true; LANES];
            for plane in planes {
                for (lane, keep) in mask.iter_mut().enumerate() {
                    let d = plane.x * x[lane] + plane.y * y[lane] + plane.z * z[lane];
                    *keep &= d + plane.w >= -r[lane];
                }
            }
            let kept = mask.iter().enumerate().filter(|(_, keep)| **keep);
            out.extend(kept.map(|(lane, _)| (start + lane) as u32));
            start += LANES;
        }
        let tail = (start..range.end).filter(|&slot| self.visible(planes, slot));
        out.extend(tail.map(|slot| slot as u32));
    }

    /// [`Self::scan`] over every slot on the rayon pool: `threads`
    /// [`LANES`]-aligned chunks, each scanned into its own list, then
    /// concatenated in chunk order so the result stays ascending.
    fn scan_parallel(&self, planes: &[Vec4; 6], threads: usize, out: &mut Vec<u32>) {
        let len = self.r.len();
        let per_thread = len.div_ceil(threads.max(1));
        let chunk = per_thread.next_multiple_of(LANES).max(LANES);
        let parts: Vec<Vec<u32>> = (0..len.div_ceil(chunk))
            .into_par_iter()
            .map(|index| {
                let start = index * chunk;
                let mut part = Vec::new();
                self.scan(planes, start..(start + chunk).min(len), &mut part);
                part
            })
            .collect();
        out.clear();
        parts.iter().for_each(|part| out.extend_from_slice(part));
    }
}

/// Live state of one F8 series.
struct Series {
    instances: Vec<InstanceData>,
    spheres: Vec<(Vec3, f32)>,
    soa: Soa,
    dirty: Vec<u32>,
    bvh: CullBvh,
    scratch: CullScratch,
    visible: Vec<u32>,
    planes: [Vec4; 6],
    view_proj: Mat4,
    threads: usize,
}

impl Series {
    fn new(instances: &[InstanceData], percent: usize) -> Self {
        let spheres = spheres_of(instances);
        let view_proj = camera_for_share(instances, percent);
        Self {
            bvh: CullBvh::from_spheres(&spheres),
            soa: Soa::of(&spheres),
            instances: instances.to_vec(),
            spheres,
            dirty: Vec::new(),
            scratch: CullScratch::new(),
            visible: Vec::new(),
            planes: Frustum::from_view_proj(&view_proj).planes(),
            view_proj,
            threads: rayon::current_num_threads(),
        }
    }

    /// Jitters every [`MOVER_STRIDE`]th instance from a rotating offset and
    /// refreshes the sphere mirrors (shared by every path).
    fn jitter(&mut self, frame: usize, rng: &mut Rng) {
        let offset = frame % MOVER_STRIDE;
        self.dirty.clear();
        let movers = (offset..self.instances.len()).step_by(MOVER_STRIDE);
        self.dirty.extend(movers.map(|slot| slot as u32));
        for &slot in &self.dirty {
            let (center, radius) = self.spheres[slot as usize];
            let shift = (rng.point() / CLOUD_HALF) * JITTER;
            self.instances[slot as usize] = instance_at(center + shift, radius);
            self.spheres[slot as usize] = instance_sphere(&self.instances[slot as usize]);
        }
        let slots = self.dirty.iter().map(|&slot| slot as usize);
        self.soa.refresh(&self.spheres, slots);
    }

    fn linear(&self) -> usize {
        compact_visible_indices(black_box(&self.instances), &self.view_proj).len()
    }

    fn soa(&mut self) -> usize {
        self.visible.clear();
        let all = 0..self.spheres.len();
        self.soa.scan(&self.planes, all, &mut self.visible);
        self.visible.len()
    }

    fn parallel(&mut self) -> usize {
        let (planes, threads) = (&self.planes, self.threads);
        self.soa.scan_parallel(planes, threads, &mut self.visible);
        self.visible.len()
    }

    fn bvh(&mut self) -> usize {
        self.bvh.sync_spheres_changed(&self.spheres, &self.dirty);
        let frustum = Frustum::from_view_proj(&self.view_proj);
        self.bvh
            .query_frustum_into(&frustum, &mut self.scratch, &mut self.visible);
        self.visible.len()
    }

    /// Panics unless all four paths list the same slots.
    fn assert_parity(&mut self, label: &str) {
        let linear = compact_visible_indices(&self.instances, &self.view_proj);
        self.soa();
        assert_eq!(self.visible, linear, "soa != linear ({label})");
        self.parallel();
        assert_eq!(self.visible, linear, "parallel != linear ({label})");
        self.bvh();
        assert_eq!(self.visible, linear, "bvh != linear ({label})");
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
/// upload diffed slot by slot, a dirty BVH sync over the changed slots, and
/// one query per view.
#[derive(Default)]
struct HostCuller {
    /// Bounding sphere of every instance of the last upload.
    spheres: Vec<(Vec3, f32)>,
    /// Ascending slots whose sphere changed in the last upload.
    changed: Vec<u32>,
    /// Tree over [`Self::spheres`].
    bvh: CullBvh,
    /// Query scratch.
    scratch: CullScratch,
    /// Visible slots of the last query.
    visible: Vec<u32>,
}

impl HostCuller {
    /// Mirrors `upload` and syncs the tree: densely when the instance count
    /// changed, else over the slots whose sphere changed.
    fn sync(&mut self, upload: &FrameUpload) -> CullSyncStats {
        self.changed.clear();
        if self.spheres.len() != upload.instances.len() {
            self.spheres = upload.instances.iter().map(instance_sphere).collect();
            return self.bvh.sync_spheres(&self.spheres);
        }
        for (slot, instance) in upload.instances.iter().enumerate() {
            let sphere = instance_sphere(instance);
            if sphere != self.spheres[slot] {
                self.spheres[slot] = sphere;
                self.changed.push(slot as u32);
            }
        }
        self.bvh.sync_spheres_changed(&self.spheres, &self.changed)
    }

    /// Ascending slots of the last sync visible in `view_proj`.
    fn cull(&mut self, view_proj: &Mat4) -> &[u32] {
        let frustum = Frustum::from_view_proj(view_proj);
        self.bvh
            .query_frustum_into(&frustum, &mut self.scratch, &mut self.visible);
        &self.visible
    }
}

/// One host frame through the BVH: extract, mirror and sync, cull.
fn bvh_host_frame(engine: &Engine, culler: &mut HostCuller, view_proj: &Mat4) -> usize {
    let store = engine.world().store().expect("store");
    let (upload, _) = extract_render_data_with_changes(store);
    culler.sync(&upload);
    culler.cull(view_proj).len()
}

/// One host frame through the linear cull: extract, cull.
fn linear_host_frame(engine: &Engine, view_proj: &Mat4) -> usize {
    let store = engine.world().store().expect("store");
    let (mut upload, _) = extract_render_data_with_changes(store);
    cull_frame_upload(&mut upload, view_proj).kept
}

#[test]
#[ignore = "manual M1/x86 benchmark; run with --release --ignored --nocapture"]
fn scene_series_report_bvh_against_tuned_linear_passes() {
    let mut rng = Rng(SEED ^ 1);
    for (name, instances) in scenes(SIZE) {
        for percent in SHARES {
            let label = format!("{name}/{SIZE}/{percent}pct");
            let mut series = Series::new(&instances, percent);
            let mut times: [Vec<Duration>; 4] = Default::default();
            for frame in 0..FRAMES {
                series.jitter(frame, &mut rng);
                times[0].push(timed(|| series.linear()));
                times[1].push(timed(|| series.soa()));
                times[2].push(timed(|| series.parallel()));
                times[3].push(timed(|| series.bvh()));
            }
            series.assert_parity(&label);
            for (path, samples) in ["linear", "soa", "parallel", "bvh"].iter().zip(&mut times) {
                let line = summary(&mut samples[WARMUP..]);
                println!("cull scenes {label} {path:8}: {line}");
            }
        }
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
        let mut culler = HostCuller::default();
        let (mut linear, mut bvh) = (Vec::new(), Vec::new());
        for frame in 0..FRAMES {
            move_entities(&mut engine, &entities, frame, &mut rng);
            bvh.push(timed(|| bvh_host_frame(&engine, &mut culler, &view_proj)));
            linear.push(timed(|| linear_host_frame(&engine, &view_proj)));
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
        let mut linear = upload;
        cull_frame_upload(&mut linear, &view_proj);
        assert_eq!(kept, linear.instance_entities, "frame {frame}");
    }
}

#[test]
fn f8_cells_list_what_the_linear_passes_list() {
    for name in ["clustered", "spread"] {
        for percent in [1, 10] {
            let mut cell = Cell::new(name, 2_000, percent);
            let linear = cell.linear();
            assert_eq!(cell.bvh_query(), linear, "{name}/{percent}pct query");
            assert!(
                linear * PERCENT >= 2_000 * percent,
                "{name}/{percent}pct share"
            );
            assert_eq!(
                cell.bvh_frame(),
                cell.linear_moved(),
                "{name}/{percent}pct frame"
            );
        }
    }
}
