//! #337: frame A/B of the CPU frame-culling modes and of the dirty-run
//! instance upload, through the renderer itself.
//!
//! - `vertex`: 1M static unit spheres (24×16 segments) on a grid, the
//!   camera sees well under 5 % of them, one shadowed directional light.
//!   The GPU vertex work of the off-screen instances dominates `Off`.
//! - `cpu`: 100k low-poly spheres, 1 % of them move every frame through
//!   the ECS change feed, shadowed directional, spot, and point lights
//!   (nine culled views per frame: camera, two layers, six cube faces).
//! - `cluster`: the `cpu` grid with only the directional light, 1 % of
//!   it moving in ten contiguous blocks: the sparse write runs.
//! - `occluded` (#233 M1): 250k static `vertex` spheres seen through the
//!   same camera, with one large sphere in front of it hiding most of
//!   what the frustum keeps.
//! - `dense` (#235 stage 2b): 40k static finely tessellated spheres
//!   (96×48 segments, ~140 meshlets each) through the `cpu` camera: the
//!   instance culler keeps whole spheres, the meshlet culling drops the
//!   half facing away — the case meshlets are for, which the low-poly
//!   scenes above (a few wide meshlets per sphere) do not have.
//! - `dag` (#385): the `dense` grid and camera over 64×32 spheres whose
//!   finest level also has a cluster DAG (`ornis_assets::cluster_dag`).
//!   It runs the `_dag` arms and the GPU arms they are measured against
//!   (see `arms::runs`), not the CPU-list arms, and adds three lines: the
//!   `gbuffer pairs` line (min / median / max over the rounds of the
//!   g-buffer ratio of each `_dag` arm to its mesh LOD chain arm), the
//!   `select` line (the DAG's size and checksum, then the CPU selection
//!   of the DAG for the instances the camera keeps, the fallback the GPU
//!   cut replaces, with its clusters, triangles, levels, and time), and
//!   the `quality` line (triangles and screen error of the mesh LOD
//!   chain's levels against the DAG cut's, see the `dag` module). The
//!   `_dag` arms' `gbuffer` columns contain the GPU cut: the meshlet
//!   culling is recorded into the g-buffer encoder.
//!
//! Every frame runs the production upload (`upload_instances_with_changes`
//! through the `profile_upload_changed` hook: changed-only record build,
//! the write of its dirty runs, frame-cull mirror sync), the camera upload, and the
//! g-buffer and shadow encodes. `cpu` times exactly that CPU part, and
//! `upload` the instance upload inside it; `writes` / `bytes` count the
//! `queue.write_buffer` calls and bytes that upload put into the
//! per-object buffer (#361), the clock-free measure of the dirty runs. The two
//! encoders are then submitted one at a time: `gbuffer` / `shadows` run
//! from submit to device idle (wall clock, every platform), and with
//! `wgpu::Features::TIMESTAMP_QUERY` `gbuffer_gpu` / `shadows_gpu` are the
//! GPU timestamps between a one-thread compute bracket before and after
//! the renderer's passes in the same encoder. Lighting and composite do
//! not depend on culling and stay out. The arms run in interleaved blocks
//! on one renderer (`ROUNDS` × [`ARMS`], see [`round_order`]): the four
//! culling modes (`auto`, the default, scans on the rayon pool; `linear`
//! is its single-thread reference), plus `off_full` — `Off` with the
//! instance upload forced back to a whole-frame write, the in-run
//! reference of the dirty-run upload — and `indirect`: `auto` with the
//! camera draw compacted on the GPU (#233), and `occlusion`: `indirect`
//! with the two-phase Hi-Z test on (its `armed` line adds the last
//! frame's early / deferred / late / culled counts), and `meshlet`:
//! `indirect` with the g-buffer drawing only the meshlets of the
//! compacted batch inside the frustum and facing the eye (#235, stage 2b;
//! its `meshlets` line gives the pairs the block's last readback kept and
//! the meshlet draws of that frame), and `meshlet_nopx`: `meshlet`
//! without its pixel test, the meshlets that cover no pixel centre
//! drawn too, and `indirect_lod` / `meshlet_lod`:
//! the two with the camera list split by mesh level (`meshlet_lod` culls
//! and draws only level 0 through meshlets, the coarse levels whole), and
//! `meshlet_hiz` / `meshlet_lod_hiz`: `meshlet` / `meshlet_lod` with the
//! Hi-Z occlusion culling, whose two phases the meshlets take over, and
//! `meshlet_dag` / `meshlet_dag_stream` / `meshlet_dag_hiz` (the `dag`
//! scene only): `meshlet` / `meshlet_stream` / `meshlet_hiz` over the
//! clusters of the scene's DAG, each instance's LOD cut chosen on the GPU
//! in the meshlet culling (#385), and
//! `meshlet_stream` / `meshlet_lod_stream`: `meshlet` / `meshlet_lod`
//! with the kept meshlets culled triangle by triangle into one index
//! stream drawn by a single `draw_indexed_indirect` (#235; the scene's
//! `stream_room`, above its kept meshlets; their `meshlets` line adds the
//! stream's pairs and triangles of the block's last frame), and
//! `lod`: `linear`
//! with the camera list split by mesh level (#126; the scene's sphere
//! carries halved levels, see `sphere_lod_chain`, and its caster lists
//! draw each caster's camera level, #373), and `lod_full`: `lod` with the
//! shadow views at level 0, the frame before #373 (the `triangles` lines
//! of `lod_full`, `lod`, and `linear` give the camera and the shadow
//! triangles of a block's last frame). The first `WARM_FRAMES` of each block (the dense re-mirror after the mode
//! switch, the BVH bulk build) are left out. On the `cpu` scene one extra
//! `bvh_audit` block runs the BVH past its first periodic audit round, so
//! its p99 carries the audit.
//!
//! Output: one `frame ab` line per scene and mode (milliseconds), plus one
//! `frame ab <scene> ratios:` line: the median over the rounds of the
//! per-round p50 ratios (auto/linear CPU, off/off_full upload, linear/off and
//! auto/off frame), which `.github/scripts/frame-cull-ab-check.py` gates
//! instead of a pool of all samples (the arms of a pair run back to back, so
//! a load spike moves one round, not the ratio). The script turns the lines
//! into the run summary and the in-run gates (`Auto` against `Linear` CPU
//! time, `off` against `off_full` written bytes and calls, upload time on the
//! dense scene, and frame time, `linear` and `auto` frame against `off`). On
//! a CPU adapter (lavapipe) the GPU columns measure the software rasterizer.
//!
//! ```text
//! cargo test --release -p ornis-render --features test-util --test frame_cull_ab \
//!     -- --include-ignored --nocapture --test-threads=1
//! ```
//!
//! A separate test runs the `custom` scene (#126, step 3, see the
//! `custom` module): rigid custom meshes through the production staging,
//! drawn at their source mesh (`off`) and at their per-entity LOD (`lod`).
//!
//! `ORNIS_FRAME_AB_SCENES=cpu` (or `vertex`, `cluster`, `occluded`, `dense`, `dag`,
//! `custom`, a comma list) runs those scenes only.

#![cfg(feature = "test-util")]

#[path = "frame_cull_ab/arms.rs"]
mod arms;
#[path = "frame_cull_ab/custom.rs"]
mod custom;
#[path = "frame_cull_ab/dag.rs"]
mod dag;
#[path = "frame_cull_ab/report.rs"]
mod report;
#[path = "frame_cull_ab/scene.rs"]
mod scene;
#[path = "frame_cull_ab/stamps.rs"]
mod stamps;

use std::time::{Duration, Instant};

use arms::{ARMS, Arm, BENCH_LOD, BVH, DAG_PAIRS, round_order, runs};
use glam::{Mat4, Vec3};
use ornis_assets::cluster_dag::ClusterDag;
use ornis_assets::meshlets::MeshletSet;
use ornis_core::{ComponentChanges, Entity};
use ornis_render::gpu_culling::LevelRanges;
use ornis_render::{
    CullDisengaged, FrameCullStats, FrameCulling, InstanceData, LodSelection, MAX_LOD_LEVELS, Mesh,
    MeshletDrawStatus, Renderer3D, ShadowLod, create_sphere_lods, sphere_lod_chain,
    sphere_lod_meshlets,
};
use report::{Round, Sample, Series, Writes, p50, report};
use scene::{
    EYE, RADIUS, SCENES, SPACING, SceneSpec, camera, grid, lights, lit_renderer, movers, occluder,
};
use stamps::{Stamps, timed_passes};

/// Mode blocks per scene, each mode once per round.
const ROUNDS: usize = 6;
/// Frames per mode block.
const BLOCK_FRAMES: usize = 10;
/// Leading frames of a block left out of the statistics.
const WARM_FRAMES: usize = 2;
/// Frames of the `bvh_audit` block: past the first audit round (upload
/// 240 checks the mirror, the following uploads one volume each).
const AUDIT_FRAMES: usize = 270;
/// Scene filter variable (`vertex`, `cpu`, `cluster`; unset runs all).
const SCENES_ENV: &str = "ORNIS_FRAME_AB_SCENES";
/// GPU objects and scene state of one A/B run.
struct Bench {
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: Renderer3D,
    mesh: Mesh,
    /// The meshlets of the mesh's levels.
    meshlets: MeshletSet,
    /// The cluster DAG of the mesh's finest level, on a `dag` scene.
    dag: Option<ClusterDag>,
    /// Which meshlets the batch shares ([`None`] before [`Self::new`]
    /// shares the levels').
    shared: Option<Shared>,
    instances: Vec<InstanceData>,
    entities: Vec<Entity>,
    spec: SceneSpec,
    view_proj: Mat4,
    step: usize,
    stamps: Option<Stamps>,
    /// Frames of the current block that drew an armed indirect batch.
    armed: usize,
}

/// The meshlets the batch shares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shared {
    /// The meshlets of the mesh's levels.
    Levels,
    /// The clusters of the scene's DAG.
    Dag,
}

/// Wall time from submitting `encoder` to an idle device.
fn submit_and_wait(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    encoder: wgpu::CommandEncoder,
) -> Duration {
    let clock = Instant::now();
    queue.submit([encoder.finish()]);
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    clock.elapsed()
}

impl Bench {
    /// The scene of `spec` on a fresh renderer, lights and camera uploaded.
    fn new(device: wgpu::Device, queue: wgpu::Queue, spec: SceneSpec) -> Self {
        let (renderer, view_proj) = lit_renderer(&device, &queue, spec.far, spec.all_lights);
        let chain = sphere_lod_chain(spec.tessellation);
        let mesh = create_sphere_lods(&device, 1.0, &chain);
        let meshlets = sphere_lod_meshlets(1.0, &chain);
        renderer.set_meshlet_stats(true);
        let mut instances = grid(spec.count);
        instances.extend(spec.occluded.then(occluder));
        let mut bench = Self {
            mesh,
            meshlets,
            dag: spec.dag.then(|| dag::sphere_dag(spec.tessellation)),
            shared: None,
            entities: (0..instances.len() as u32).map(Entity::new).collect(),
            instances,
            stamps: Stamps::new(&device, &queue),
            device,
            queue,
            renderer,
            spec,
            view_proj,
            step: 0,
            armed: 0,
        };
        bench.share(Shared::Levels);
        bench
    }

    /// Moves this frame's 1 % ([`movers`] of the scene's motion,
    /// drifting in place) and returns the change feed of the frame.
    fn motion(&mut self) -> ComponentChanges {
        let first = self.step == 0;
        let drift = if self.step.is_multiple_of(2) {
            0.25
        } else {
            -0.25
        };
        let moved = movers(self.spec.motion, self.step, self.instances.len());
        self.step += 1;
        let mut ids = Vec::with_capacity(moved.len());
        for index in moved {
            let model = &mut self.instances[index].model_matrix;
            *model = Mat4::from_translation(Vec3::new(drift, 0.0, 0.0)) * *model;
            ids.push(self.entities[index]);
        }
        ComponentChanges {
            ids,
            exhaustive: first,
        }
    }

    /// One frame: upload, camera, both encodes (timed together), then the
    /// g-buffer and shadow submissions (timed apart), then the timestamps.
    fn frame(&mut self) -> Sample {
        let changes = self.motion();
        let count = self.instances.len() as u32;
        let (device, queue, renderer) = (&self.device, &self.queue, &self.renderer);
        let stamps = self.stamps.as_ref();
        let clock = Instant::now();
        let frame = (self.instances.as_slice(), self.entities.as_slice());
        let (calls_before, bytes_before) = renderer.profile_record_writes();
        let upload_clock = Instant::now();
        renderer.profile_upload_changed(device, queue, frame, &changes);
        let upload = upload_clock.elapsed();
        let (calls_after, bytes_after) = renderer.profile_record_writes();
        renderer.set_camera(queue, &self.view_proj.to_cols_array_2d(), EYE);
        // Every level: the GPU compaction splits by them under the `lod`
        // arms' selection (one region otherwise).
        let indirect = (self.instances.len(), LevelRanges::of(&self.mesh));
        let armed = renderer.profile_prepare_indirect(device, queue, self.view_proj, indirect);
        let mut gbuffer = device.create_command_encoder(&Default::default());
        let targets = renderer.profile_gbuffer_targets();
        timed_passes(stamps, &mut gbuffer, 0, |encoder| {
            renderer.render_gbuffer_with_custom(device, encoder, &targets, &self.mesh, count, &[]);
        });
        let mut shadows = device.create_command_encoder(&Default::default());
        timed_passes(stamps, &mut shadows, 1, |encoder| {
            renderer.render_shadows(device, encoder, &self.mesh, count);
        });
        let cpu = clock.elapsed();
        if let Some(stamps) = stamps {
            stamps.resolve(&mut shadows);
        }
        let gbuffer = submit_and_wait(device, queue, gbuffer);
        let shadows = submit_and_wait(device, queue, shadows);
        self.armed += usize::from(armed);
        Sample {
            cpu,
            upload,
            writes: Writes {
                calls: calls_after - calls_before,
                bytes: bytes_after - bytes_before,
            },
            gbuffer,
            shadows,
            gpu: stamps.and_then(|stamps| stamps.read(device, queue)),
        }
    }

    /// Whether the device writes GPU timestamps, and their period.
    fn timestamp_note(&self) -> String {
        let feature = wgpu::Features::TIMESTAMP_QUERY;
        let period = self.queue.get_timestamp_period();
        let adapter = self.device.features().contains(feature);
        format!("TIMESTAMP_QUERY {adapter}, period {period} ns")
    }

    /// Shares `meshlets` as the batch's meshlets unless they already are
    /// (the upload happens before the block's frames, its first frames
    /// in the warm-up). Panics when the upload is refused, or asked for
    /// the DAG of a scene without one.
    fn share(&mut self, meshlets: Shared) {
        if self.shared == Some(meshlets) {
            return;
        }
        let (device, mesh, label) = (&self.device, &self.mesh, self.spec.label);
        let shared = match meshlets {
            Shared::Levels => self
                .renderer
                .set_shared_meshlets(device, mesh, &self.meshlets),
            Shared::Dag => {
                let cluster_dag = self.dag.as_ref().expect("a scene with a DAG");
                self.renderer
                    .set_shared_cluster_dag(device, mesh, cluster_dag)
            }
        };
        assert!(shared, "{label}: {meshlets:?} shared as the meshlets");
        self.shared = Some(meshlets);
    }

    /// Meshlet draws a frame through the DAG's clusters records: one per
    /// cluster; [`None`] without a DAG.
    fn dag_draws(&self) -> Option<u32> {
        let dag = self.dag.as_ref()?;
        u32::try_from(dag.clusters().meshlets.len()).ok()
    }

    /// A block of `frames` frames under `arm`, the warm-up left out.
    fn block(&mut self, arm: Arm, frames: usize, series: &mut Series) {
        self.share(if arm.dag { Shared::Dag } else { Shared::Levels });
        self.renderer.set_frame_culling(arm.mode);
        self.renderer.profile_force_full_upload(arm.full_upload);
        self.renderer.set_indirect_draw(arm.indirect);
        self.renderer.set_occlusion_culling(arm.occlusion);
        self.renderer.set_meshlet_culling(arm.meshlet);
        self.renderer.set_meshlet_pixel_culling(arm.pixel);
        let lod = if arm.lod {
            BENCH_LOD
        } else {
            LodSelection::OFF
        };
        self.renderer.set_lod_selection(lod);
        self.renderer.set_shadow_lod(arm.shadow_lod);
        let room = if arm.stream { self.spec.stream_room } else { 0 };
        self.renderer.set_meshlet_triangle_stream(room);
        self.armed = 0;
        let first = series.samples.len();
        for index in 0..frames {
            let sample = self.frame();
            if index == WARM_FRAMES {
                series.first_status = self.renderer.meshlet_draw_status();
            }
            if index >= WARM_FRAMES {
                series.samples.push(sample);
            }
        }
        let block = &series.samples[first..];
        series.rounds.push(Round {
            cpu: p50(block.iter().map(|sample| sample.cpu)),
            upload: p50(block.iter().map(|sample| sample.upload)),
            gbuffer: p50(block.iter().map(|sample| sample.gbuffer)),
            frame: p50(block
                .iter()
                .map(|sample| sample.cpu + sample.gbuffer + sample.shadows)),
        });
        series.stats = self.renderer.frame_cull_stats();
        series.occlusion = self
            .renderer
            .read_occlusion_counts(&self.device, &self.queue);
        series.meshlets = self.renderer.meshlet_stats();
        series.meshlet_status = self.renderer.meshlet_draw_status();
        // Only the meshlet culling records a stream (a meshlet arm without
        // one must have dropped it).
        let stream = arm
            .meshlet
            .then(|| self.renderer.read_meshlet_stream(&self.device, &self.queue));
        series.stream = stream
            .flatten()
            .map(|stream| (stream.pairs.len(), stream.triangles.len()));
    }
}

/// Panics unless the block of `arm` drew as its arm asks: a meshlet arm's
/// first measured and last frame through the meshlets (a stream arm's
/// through a stream that kept triangles), with a readback since the block
/// turned the culling on — a `_dag` arm's with one draw per cluster of the
/// DAG (`dag_draws`), so a block that kept the levels' meshlets cannot pass
/// for the DAG; any other arm's through the instance draw.
fn assert_meshlets(spec: SceneSpec, arm: Arm, series: &Series, dag_draws: Option<u32>) {
    let expected = match (arm.meshlet, arm.stream) {
        (true, true) => MeshletDrawStatus::Streamed,
        (true, false) => MeshletDrawStatus::Drawn,
        (false, _) => MeshletDrawStatus::Off,
    };
    let (first, status) = (series.first_status, series.meshlet_status);
    let read = series.meshlets.is_some();
    let kept = series.stream.map_or(0, |(_, triangles)| triangles);
    assert!(
        first == expected && status == expected && read == arm.meshlet && (kept > 0) == arm.stream,
        "{} {}: meshlets {first:?} then {status:?}, readback {read}, stream triangles {kept}",
        spec.label,
        arm.name
    );
    let draws = series.meshlets.map(|stats| stats.meshlets);
    assert!(
        !arm.dag || (draws.is_some() && draws == dag_draws),
        "{} {}: {draws:?} meshlet draws, the DAG has {dag_draws:?} clusters",
        spec.label,
        arm.name
    );
}

/// Panics unless `arm` culled with nothing disengaged (`Off`: never
/// culled; `indirect`: the camera draw left to the GPU compaction while
/// it is armed), so a silently unculled mode cannot pass for a
/// measurement.
fn assert_engaged(spec: SceneSpec, arm: Arm, stats: FrameCullStats) {
    let mode = arm.mode;
    if mode == FrameCulling::Off {
        assert_eq!(
            stats,
            FrameCullStats::default(),
            "{}: off culls nothing",
            spec.label
        );
        return;
    }
    let indirect = arm.indirect.then_some(CullDisengaged::IndirectPath);
    assert!(
        stats.disengaged.is_none() || stats.disengaged == indirect,
        "{} {}: {stats:?}",
        spec.label,
        arm.name
    );
    // The camera and at least one shadow view, or only the shadow views
    // when the camera draw went to the GPU compaction.
    let views = if arm.indirect { 1 } else { 2 };
    assert!(
        stats.culled > 0 && stats.views >= views,
        "{} {}: {stats:?}",
        spec.label,
        arm.name
    );
    assert_eq!(
        stats.bvh,
        mode == FrameCulling::Bvh,
        "{} {mode:?}",
        spec.label
    );
    // The GPU compaction splits the camera draw of `indirect_lod` and
    // `meshlet_lod` by level, out of the CPU lists' counts.
    if arm.indirect && arm.lod {
        return;
    }
    // The `lod` arms split the whole camera list, and `lod` every caster
    // list (#373); the others never do.
    let split: usize = stats.lod_listed.iter().sum();
    let expected = if arm.lod { stats.camera.listed } else { 0 };
    let shadow_split: usize = stats.shadow_lod_listed.iter().sum();
    let shadows = arm.lod && arm.shadow_lod != ShadowLod::Full;
    let shadow_expected = if shadows { stats.shadow.listed } else { 0 };
    assert!(
        split == expected
            && (!arm.lod || split > 0)
            && shadow_split == shadow_expected
            && (!shadows || shadow_split > 0),
        "{} {}: {stats:?}",
        spec.label,
        arm.name
    );
}

/// Triangles of one kind of view in the last frame of a block (#126,
/// #373): each level's `levels` slots times its triangles, or the
/// `listed` slots times the full mesh when the lists were not split.
fn listed_triangles(mesh: &Mesh, listed: usize, levels: &[usize; MAX_LOD_LEVELS]) -> usize {
    if levels.iter().all(|&count| count == 0) {
        return listed * mesh.lod(0).triangles() as usize;
    }
    let levels = levels.iter().enumerate();
    levels
        .map(|(level, &count)| count * mesh.lod(level).triangles() as usize)
        .sum()
}

/// Median of `values` (the mean of the two middle ones for an even count);
/// NaN when empty.
fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    let middle = values.len() / 2;
    match values.len() % 2 {
        0 if middle > 0 => (values[middle - 1] + values[middle]) / 2.0,
        _ => values.get(middle).copied().unwrap_or(f64::NAN),
    }
}

/// The p50 ratio `a` / `b` of `column` in every round, in run order.
fn round_ratios(series: &[Series], a: &str, b: &str, column: fn(&Round) -> f64) -> Vec<f64> {
    let index = |name: &str| {
        ARMS.iter()
            .position(|arm| arm.name == name)
            .expect("compared arm")
    };
    let (a, b) = (&series[index(a)], &series[index(b)]);
    let rounds = a.rounds.iter().zip(&b.rounds);
    rounds.map(|(a, b)| column(a) / column(b)).collect()
}

/// Median over the rounds of the p50 ratio `a` / `b` of `column`: the arms
/// of a compared pair run back to back in every round, so one loaded round
/// cannot move it like a pool of all samples could.
fn round_ratio(series: &[Series], a: &str, b: &str, column: fn(&Round) -> f64) -> f64 {
    median(round_ratios(series, a, b, column))
}

/// The `frame ab <label> gbuffer pairs:` line of a `dag` scene's `series`:
/// for each pair of [`DAG_PAIRS`] the smallest, the median, and the
/// largest over the rounds of its g-buffer wall p50 ratio — the spread a
/// conclusion from the median has to clear.
fn pairs_line(label: &str, series: &[Series]) -> String {
    let pairs = DAG_PAIRS.iter().map(|(a, b)| {
        let ratios = round_ratios(series, a.name, b.name, |round| round.gbuffer);
        let low = ratios.iter().copied().fold(f64::INFINITY, f64::min);
        let high = ratios.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let middle = median(ratios);
        format!(
            "{}/{} min {low:.3} p50 {middle:.3} max {high:.3}",
            a.name, b.name
        )
    });
    let pairs: Vec<String> = pairs.collect();
    format!("frame ab {label} gbuffer pairs: {}", pairs.join("; "))
}

/// The lines only a scene with a cluster DAG prints: its arms' paired
/// g-buffer spread ([`pairs_line`]), the CPU selection of its DAG
/// (`dag::cpu_cut_line`), and the screen error of the DAG cut against the
/// mesh LOD chain (`dag::quality_line`).
fn report_dag(bench: &Bench, series: &[Series]) {
    let Some(cluster_dag) = &bench.dag else {
        return;
    };
    let label = bench.spec.label;
    let camera = dag::DagCamera::new(&bench.instances, bench.view_proj);
    let mesh = (&bench.mesh, bench.spec.tessellation);
    println!("{}", pairs_line(label, series));
    println!("{}", dag::cpu_cut_line(label, cluster_dag, &camera));
    println!("{}", dag::quality_line(label, cluster_dag, mesh, &camera));
}

/// The `frame ab <label> ratios:` line of a scene's `series` (one per
/// arm of [`ARMS`]): the gated median-of-rounds ratios.
fn ratios_line(label: &str, series: &[Series]) -> String {
    format!(
        "frame ab {label} ratios: auto/linear cpu {:.3}; off/off_full upload {:.3}; \
         linear/off frame {:.3}; auto/off frame {:.3}; off/off_full frame {:.3}",
        round_ratio(series, "auto", "linear", |round| round.cpu),
        round_ratio(series, "off", "off_full", |round| round.upload),
        round_ratio(series, "linear", "off", |round| round.frame),
        round_ratio(series, "auto", "off", |round| round.frame),
        round_ratio(series, "off", "off_full", |round| round.frame),
    )
}

/// Runs every mode of `spec` (its arms, `arms::runs`) and prints one line
/// per mode.
fn run_scene(device: wgpu::Device, queue: wgpu::Queue, spec: SceneSpec) {
    let mut bench = Bench::new(device, queue, spec);
    let mut series: [Series; ARMS.len()] = std::array::from_fn(|_| Series::default());
    let mut armed = [0; ARMS.len()];
    for round in 0..ROUNDS {
        for index in round_order(round, spec.dag) {
            let arm = ARMS[index];
            bench.block(arm, BLOCK_FRAMES, &mut series[index]);
            assert_engaged(spec, arm, series[index].stats);
            armed[index] += bench.armed;
            assert_meshlets(spec, arm, &series[index], bench.dag_draws());
        }
    }
    println!(
        "frame ab {} timestamps: {}",
        spec.label,
        bench.timestamp_note()
    );
    let ran = |&(arm, _): &(&Arm, &Series)| runs(arm, spec.dag);
    for (arm, series) in ARMS.iter().zip(&series).filter(ran) {
        println!("{}", report(spec.label, arm.name, series));
    }
    // The gated ratios compare CPU-list arms, which a `dag` scene skips.
    if !spec.dag {
        println!("{}", ratios_line(spec.label, &series));
    }
    for (arm, series) in ARMS.iter().zip(&series).filter(ran) {
        if arm.mode == FrameCulling::Linear {
            let stats = &series.stats;
            println!(
                "frame ab {} {} triangles: camera {} levels {:?} shadow {} levels {:?}",
                spec.label,
                arm.name,
                listed_triangles(&bench.mesh, stats.camera.listed, &stats.lod_listed),
                stats.lod_listed,
                listed_triangles(&bench.mesh, stats.shadow.listed, &stats.shadow_lod_listed),
                stats.shadow_lod_listed
            );
        }
    }
    let frames = ROUNDS * BLOCK_FRAMES;
    for ((arm, armed), series) in ARMS.iter().zip(armed).zip(&series) {
        if arm.indirect && runs(arm, spec.dag) {
            println!(
                "frame ab {} {} armed: {armed} of {frames}{}",
                spec.label,
                arm.name,
                occlusion_note(series)
            );
        }
    }
    for (arm, series) in ARMS.iter().zip(&series).filter(ran) {
        if let (true, Some(stats)) = (arm.meshlet, series.meshlets) {
            println!(
                "frame ab {} {} meshlets: kept {} draws {}{}",
                spec.label,
                arm.name,
                stats.kept,
                stats.meshlets,
                stream_note(series)
            );
        }
    }
    report_dag(&bench, &series);
    if spec.audit {
        let mut audit = Series::default();
        bench.block(BVH, AUDIT_FRAMES, &mut audit);
        assert_engaged(spec, BVH, audit.stats);
        println!("{}", report(spec.label, "bvh_audit", &audit));
    }
}

/// The triangle stream of a block's last frame, for its `meshlets` line
/// (whose `kept` then counts the pairs past the stream's room); empty
/// without one.
fn stream_note(series: &Series) -> String {
    series
        .stream
        .map_or_else(String::new, |(pairs, triangles)| {
            format!(", stream pairs {pairs} triangles {triangles}")
        })
}

/// The Hi-Z counts of a block's last frame, for its `armed` line; empty
/// when occlusion culling did not run.
fn occlusion_note(series: &Series) -> String {
    series.occlusion.map_or_else(String::new, |counts| {
        format!(
            ", hi-z early {} deferred {} late {} culled {}",
            counts.early, counts.deferred, counts.late, counts.culled
        )
    })
}

#[test]
#[ignore = "frame A/B on a GPU; run with --release --features test-util --ignored --nocapture"]
fn frame_ab_reports_every_culling_mode() {
    let filter = std::env::var(SCENES_ENV).unwrap_or_default();
    for spec in SCENES {
        if !filter.is_empty() && !filter.split(',').any(|name| name == spec.label) {
            println!("frame ab {}: skipped by {SCENES_ENV}={filter}", spec.label);
            continue;
        }
        let Some((device, queue)) = ornis_render::try_profile_headless_device() else {
            println!("SKIP frame ab: no wgpu adapter");
            return;
        };
        let record_bytes = std::mem::size_of::<ornis_render::PerObjectGpu>() as u64;
        let needed = spec.count.next_power_of_two() as u64 * record_bytes;
        let limit = device.limits().max_storage_buffer_binding_size;
        if needed > limit {
            println!(
                "frame ab {}: skipped, {needed} B records > binding limit {limit} B",
                spec.label
            );
            continue;
        }
        run_scene(device, queue, spec);
    }
}

#[test]
#[ignore = "frame A/B on a GPU; run with --release --features test-util --ignored --nocapture"]
fn frame_ab_reports_the_custom_mesh_lod() {
    let filter = std::env::var(SCENES_ENV).unwrap_or_default();
    if !filter.is_empty() && !filter.split(',').any(|name| name == "custom") {
        println!("frame ab custom: skipped by {SCENES_ENV}={filter}");
        return;
    }
    let Some((device, queue)) = ornis_render::try_profile_headless_device() else {
        println!("SKIP frame ab custom: no wgpu adapter");
        return;
    };
    custom::run_custom(device, queue);
}

#[test]
fn grid_and_camera_keep_the_scene_premises() {
    let instances = grid(40_000);
    let edge = 199.0 * SPACING;
    let last = instances[39_999].model_matrix.w_axis;
    assert_eq!((last.x, last.z), (edge, edge));
    for spec in SCENES {
        let frustum = ornis_render::camera::Frustum::from_view_proj(&camera(spec.far));
        let visible: Vec<Vec3> = instances
            .iter()
            .map(|instance| instance.model_matrix.w_axis.truncate())
            .filter(|&center| frustum.sphere_visible(center, RADIUS))
            .collect();
        assert!(
            !visible.is_empty(),
            "{}: the camera sees the grid",
            spec.label
        );
        // The footprint stays inside this grid, so every larger grid shows
        // the same instances: under 5 % of the scene.
        let inside = visible
            .iter()
            .all(|center| center.x < edge && center.z < edge);
        assert!(
            inside,
            "{}: the footprint reaches the grid edge",
            spec.label
        );
        let share = visible.len() * 100;
        assert!(
            share < spec.count * 5,
            "{}: {} visible",
            spec.label,
            visible.len()
        );
    }
    assert_eq!(lights(true).len(), 3);
    assert_eq!(lights(false).len(), 1);
}
