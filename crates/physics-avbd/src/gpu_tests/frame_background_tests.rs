//! Frame-time impact of background calibration on the physics frame (#688).
//!
//! Ignored benchmark; meaningful timings need a release build on an idle
//! machine connected to power:
//!
//! ```text
//! ORNIS_REQUIRE_GPU=1 cargo test --release -p ornis-physics-avbd --features gpu --lib \
//!   physics_frame_with_background_calibration -- --ignored --nocapture --test-threads=1
//! ```
//!
//! The scenario is a dense 10x10x10 lattice of stable spheres stepped at
//! 60 frames per second (16.667 ms period). A frame is the full physics step
//! [`AvbdEngine::step_cpu`] with pair discovery on the CPU or on the device;
//! both paths are measured at 8 and 4 rayon threads, three times without
//! calibration and three times while a background calibration runs on the
//! same device and thread count. Runs alternate their order between repeats.
//! A run without calibration measures [`FRAMES`] frames; a run during
//! calibration measures frames until the calibration finishes, so every
//! measured frame overlaps it. The test prints machine load, median, p95,
//! maximum, the number of frames longer than 16.667 ms and calibration
//! duration. It also checks that three calibrations during frames and three
//! idle calibrations choose the same path for the scene.

use std::sync::Arc;
use std::time::{Duration, Instant};

use ornis_physics_gpu_avbd::GpuPairDiscovery;
use ornis_wgpu_backend::calibration::{Calibration, CalibrationHandle, CalibrationStatus};

use super::pair_discovery_tests::{build_dense_lattice, device};
use crate::{AvbdEngine, GpuPairDiscoveryMode};

/// Frame period of a 60 Hz cycle.
const FRAME_PERIOD: Duration = Duration::from_nanos(16_667_000);
/// Frame period in milliseconds, used for the long-frame counter.
const FRAME_PERIOD_MS: f64 = 16.667;
/// Physics step of one frame.
const FRAME_DT: f32 = 1.0 / 60.0;
/// Measured frames of a run without calibration (6 s at 60 Hz).
const FRAMES: usize = 360;
/// Safety cap for frames measured while a calibration runs (30 s).
const MAX_DURING_FRAMES: usize = 1_800;
/// Repeats of every combination.
const REPEATS: usize = 3;
/// Thread counts of the frame and of the calibration.
const THREAD_COUNTS: [usize; 2] = [8, 4];
/// Thread count of the accuracy comparison between during-frame and idle
/// calibrations.
const ACCURACY_THREADS: usize = 8;
/// Cubic lattice side: 10^3 = 1000 spheres.
const SIDE: usize = 10;
/// Upper bound for waiting for a calibration result.
const TIMEOUT: Duration = Duration::from_secs(600);
/// Percentile of the frame time reported as the tail latency.
const P95: f64 = 0.95;
/// Milliseconds in one second, for the calibration duration report.
const MS_PER_SECOND: f64 = 1_000.0;

/// Pair discovery path of a measured frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FramePath {
    Cpu,
    Gpu,
}

impl FramePath {
    fn label(self) -> &'static str {
        match self {
            Self::Cpu => "CPU",
            Self::Gpu => "GPU",
        }
    }
}

/// Whether a background calibration runs while the frames are measured.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Condition {
    WithoutCalibration,
    DuringCalibration,
}

impl Condition {
    fn label(self) -> &'static str {
        match self {
            Self::WithoutCalibration => "without",
            Self::DuringCalibration => "during",
        }
    }

    fn index(self) -> usize {
        match self {
            Self::WithoutCalibration => 0,
            Self::DuringCalibration => 1,
        }
    }

    /// Condition order of `repeat`, alternating so the order is balanced.
    fn order(repeat: usize) -> [Self; 2] {
        if repeat.is_multiple_of(2) {
            [Self::WithoutCalibration, Self::DuringCalibration]
        } else {
            [Self::DuringCalibration, Self::WithoutCalibration]
        }
    }
}

/// Summary of the frame times of one run.
#[derive(Clone, Copy, Debug)]
struct RunStats {
    frames: usize,
    median_ms: f64,
    p95_ms: f64,
    max_ms: f64,
    over_ms: usize,
}

impl RunStats {
    fn from_times(times: &[f64]) -> Self {
        let sorted = sorted(times);
        Self {
            frames: times.len(),
            median_ms: percentile(&sorted, 0.5),
            p95_ms: percentile(&sorted, P95),
            max_ms: sorted.last().copied().unwrap_or(0.0),
            over_ms: sorted.iter().filter(|&&t| t > FRAME_PERIOD_MS).count(),
        }
    }
}

/// Result of one measured condition.
struct ConditionRun {
    stats: RunStats,
    calibration: Option<Arc<Calibration>>,
}

/// GPU handles shared by the frame and calibration engines.
struct Gpu {
    device: Arc<wgpu::Device>,
    queue: Arc<wgpu::Queue>,
}

fn sorted(values: &[f64]) -> Vec<f64> {
    let mut v = values.to_vec();
    v.sort_by(f64::total_cmp);
    v
}

fn percentile(sorted: &[f64], q: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let index = (sorted.len() - 1) as f64 * q;
    let low = index.floor() as usize;
    let high = index.ceil() as usize;
    let a = sorted[low];
    let b = sorted[high];
    a + (b - a) * (index - low as f64)
}

/// Median of several repeat values.
fn median_of(values: &[f64]) -> f64 {
    percentile(&sorted(values), 0.5)
}

/// One-minute load average of the machine, for the report.
// qual:allow(dry, duplicate) reason: "the physics and synthetic frame benchmarks (#688) mirror the same reporting helpers by design; sharing them would expose a test-only public API in wgpu_backend"
// qual:allow(dry, fragment) reason: "reporting sequence shared with the twin frame benchmark (#688); both stay self-contained so each crate measures its own scenario"
fn load_average() -> String {
    if let Ok(text) = std::fs::read_to_string("/proc/loadavg") {
        let fields: Vec<&str> = text.split_whitespace().take(3).collect();
        if fields.len() == 3 {
            return fields.join(" / ");
        }
    }
    #[cfg(target_os = "macos")]
    if let Ok(output) = std::process::Command::new("sysctl")
        .args(["-n", "vm.loadavg"])
        .output()
    {
        let text = String::from_utf8_lossy(&output.stdout);
        let values: Vec<&str> = text
            .split_whitespace()
            .map(|token| token.trim_matches(|c| c == '{' || c == '}'))
            .filter(|token| !token.is_empty())
            .collect();
        if values.len() >= 3 {
            return values[..3].join(" / ");
        }
    }
    "n/a".to_owned()
}

impl Gpu {
    fn solver(&self) -> Arc<GpuPairDiscovery> {
        let bodies = SIDE * SIDE * SIDE;
        Arc::new(
            GpuPairDiscovery::new(
                self.device.clone(),
                self.queue.clone(),
                bodies + 1,
                bodies * 10,
            )
            .expect("solver"),
        )
    }

    /// Engine whose frames run pair discovery on the requested path.
    fn frame_engine(&self, path: FramePath) -> AvbdEngine {
        let solver = self.solver();
        let mut engine = build_dense_lattice(SIDE, false);
        engine.ensure_scratch();
        match path {
            FramePath::Cpu => {
                engine.set_adaptive_gpu_pair_discovery(solver);
                engine.set_gpu_pair_discovery_mode(GpuPairDiscoveryMode::Cpu);
            }
            FramePath::Gpu => {
                // Default mode of an attached generator is manual device mode.
                engine.set_gpu_pair_discovery(Some(solver));
            }
        }
        engine
    }

    /// Engine that triggers the background calibration of the scene.
    fn calibration_engine(&self) -> AvbdEngine {
        let solver = self.solver();
        let mut engine = build_dense_lattice(SIDE, false);
        engine.ensure_scratch();
        engine.set_adaptive_gpu_pair_discovery(solver);
        engine
    }
}

/// Run `f` on a rayon pool of exactly `threads` threads when the global pool
/// has a different size.
fn in_threads<R: Send>(pool: Option<&rayon::ThreadPool>, f: impl FnOnce() -> R + Send) -> R {
    match pool {
        Some(pool) => pool.install(f),
        None => f(),
    }
}

/// Rayon pool of `threads` threads when the global pool has another size.
fn thread_pool(threads: usize) -> Option<rayon::ThreadPool> {
    (threads != rayon::current_num_threads()).then(|| {
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .expect("rayon pool")
    })
}

/// Step one frame per period and collect the full physics step times.
///
/// Without a calibration handle the run measures [`FRAMES`] frames. With a
/// handle the run measures frames until the calibration finishes (capped at
/// [`MAX_DURING_FRAMES`]), so every measured frame overlaps it.
fn measure_frames(engine: &mut AvbdEngine, calibration: Option<&CalibrationHandle>) -> RunStats {
    let mut times = Vec::new();
    let mut next = Instant::now();
    loop {
        if let Some(handle) = calibration {
            if handle.is_finished() || times.len() >= MAX_DURING_FRAMES {
                break;
            }
        } else if times.len() >= FRAMES {
            break;
        }
        next += FRAME_PERIOD;
        let now = Instant::now();
        if next > now {
            std::thread::sleep(next - now);
        } else {
            next = now;
        }
        let start = Instant::now();
        engine.step_cpu(FRAME_DT);
        times.push(start.elapsed().as_secs_f64() * MS_PER_SECOND);
    }
    assert!(
        engine
            .bodies
            .iter()
            .all(|body| body.position.is_finite() && body.velocity.is_finite()),
        "scene became unstable"
    );
    RunStats::from_times(&times)
}

/// Wait for a calibration result and require it to be ready.
fn wait_ready(handle: CalibrationHandle, threads: usize) -> Arc<Calibration> {
    match handle.wait(TIMEOUT) {
        CalibrationStatus::Ready(calibration) => {
            assert_eq!(calibration.key.rayon_threads, threads);
            calibration
        }
        other => panic!("calibration at {threads} threads failed: {other:?}"),
    }
}

/// Path chosen by a calibration for a scene with `pairs` discovered pairs of
/// dense spheres.
// qual:allow(dry, fragment) reason: "reporting sequence shared with the twin frame benchmark (#688); both stay self-contained so each crate measures its own scenario"
fn chosen_path(calibration: &Calibration, pairs: u64) -> (&'static str, Option<(u64, u64)>) {
    let band = calibration.classes.get("spheres").and_then(|c| c.band);
    let path = match band {
        Some(band) if pairs >= band.to_gpu => "GPU",
        _ => "CPU",
    };
    (path, band.map(|band| (band.to_gpu, band.to_cpu)))
}

/// Start the background calibration of `engine` and return its handle.
fn start_calibration(engine: &AvbdEngine) -> CalibrationHandle {
    crate::gpu_pairs::recalibrate_for_benchmark(engine);
    engine
        .gpu_pair_calibration_handle()
        .expect("adaptive calibration handle")
}

/// Run one condition: fresh engines, optional background calibration, frames.
fn run_condition(
    gpu: &Gpu,
    pool: Option<&rayon::ThreadPool>,
    threads: usize,
    path: FramePath,
    condition: Condition,
) -> ConditionRun {
    let trigger_engine = match condition {
        Condition::WithoutCalibration => None,
        Condition::DuringCalibration => Some(gpu.calibration_engine()),
    };
    let (stats, handle) = in_threads(pool, || {
        let mut frame = gpu.frame_engine(path);
        let handle = trigger_engine.as_ref().map(start_calibration);
        let stats = measure_frames(&mut frame, handle.as_ref());
        (stats, handle)
    });
    let calibration = handle.map(|handle| wait_ready(handle, threads));
    ConditionRun { stats, calibration }
}

fn print_environment(gpu: &Gpu) {
    let adapter = gpu.device.adapter_info();
    eprintln!(
        "frame-background environment: os {} {}, adapter {} ({:?}, {:?}), logical cpus {}, \
         rayon global threads {}, debug_assertions {}, frame {:.3} ms, frames {}, repeats {}, \
         load {}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        adapter.name,
        adapter.backend,
        adapter.device_type,
        std::thread::available_parallelism().map_or(0, |n| n.get()),
        rayon::current_num_threads(),
        cfg!(debug_assertions),
        FRAME_PERIOD_MS,
        FRAMES,
        REPEATS,
        load_average(),
    );
}

fn print_run(
    threads: usize,
    path: FramePath,
    repeat: usize,
    condition: Condition,
    run: &ConditionRun,
) {
    let stats = run.stats;
    let calibration_ms = run
        .calibration
        .as_ref()
        .map_or(0.0, |c| c.metadata.duration_ns as f64 / MS_PER_SECOND);
    eprintln!(
        "frame-background run threads={threads} path={} repeat={} condition={} frames={} \
         median={:.3} p95={:.3} max={:.3} over={} calibration_ms={:.1} load={}",
        path.label(),
        repeat + 1,
        condition.label(),
        stats.frames,
        stats.median_ms,
        stats.p95_ms,
        stats.max_ms,
        stats.over_ms,
        calibration_ms,
        load_average(),
    );
}

/// Frame statistics of one condition aggregated over its repeats.
struct Aggregate {
    median_ms: f64,
    p95_ms: f64,
    max_ms: f64,
    over_ms: usize,
    frames: usize,
}

impl Aggregate {
    fn of(runs: &[RunStats]) -> Self {
        let medians: Vec<f64> = runs.iter().map(|s| s.median_ms).collect();
        let p95s: Vec<f64> = runs.iter().map(|s| s.p95_ms).collect();
        Self {
            median_ms: median_of(&medians),
            p95_ms: median_of(&p95s),
            max_ms: runs.iter().map(|s| s.max_ms).fold(0.0, f64::max),
            over_ms: runs.iter().map(|s| s.over_ms).sum(),
            frames: runs.iter().map(|s| s.frames).sum(),
        }
    }
}

fn print_summary(threads: usize, path: FramePath, without: &[RunStats], during: &[RunStats]) {
    let base = Aggregate::of(without);
    let busy = Aggregate::of(during);
    eprintln!(
        "frame-background summary threads={threads} path={} without_median={:.3} \
         without_p95={:.3} without_max={:.3} without_over={}/{} during_median={:.3} \
         during_p95={:.3} during_max={:.3} during_over={}/{} median_change={:+.1}% \
         p95_change={:+.1}% load={}",
        path.label(),
        base.median_ms,
        base.p95_ms,
        base.max_ms,
        base.over_ms,
        base.frames,
        busy.median_ms,
        busy.p95_ms,
        busy.max_ms,
        busy.over_ms,
        busy.frames,
        (busy.median_ms - base.median_ms) / base.median_ms * 100.0,
        (busy.p95_ms - base.p95_ms) / base.p95_ms * 100.0,
        load_average(),
    );
}

/// Three repeats of both conditions for one thread count and path.
fn measure_path(gpu: &Gpu, pool: Option<&rayon::ThreadPool>, threads: usize, path: FramePath) {
    let mut runs: [Vec<RunStats>; 2] = [Vec::new(), Vec::new()];
    for repeat in 0..REPEATS {
        for condition in Condition::order(repeat) {
            let run = run_condition(gpu, pool, threads, path, condition);
            print_run(threads, path, repeat, condition, &run);
            runs[condition.index()].push(run.stats);
        }
    }
    print_summary(threads, path, &runs[0], &runs[1]);
}

fn accuracy_during(
    gpu: &Gpu,
    pool: Option<&rayon::ThreadPool>,
    threads: usize,
    scene_pairs: u64,
) -> Vec<&'static str> {
    let mut paths = Vec::new();
    for _ in 0..REPEATS {
        let run = run_condition(
            gpu,
            pool,
            threads,
            FramePath::Cpu,
            Condition::DuringCalibration,
        );
        let calibration = run.calibration.expect("during-frame calibration");
        let (path, band) = chosen_path(&calibration, scene_pairs);
        eprintln!(
            "frame-background accuracy threads={threads} during path={path} band={band:?} \
             recalibration={} frames={} load={}",
            calibration.metadata.needs_recalibration,
            run.stats.frames,
            load_average(),
        );
        paths.push(path);
    }
    paths
}

fn accuracy_idle(
    gpu: &Gpu,
    pool: Option<&rayon::ThreadPool>,
    threads: usize,
    scene_pairs: u64,
) -> Vec<&'static str> {
    let mut paths = Vec::new();
    for _ in 0..REPEATS {
        let engine = gpu.calibration_engine();
        let handle = in_threads(pool, || start_calibration(&engine));
        let calibration = wait_ready(handle, threads);
        let (path, band) = chosen_path(&calibration, scene_pairs);
        eprintln!(
            "frame-background accuracy threads={threads} idle path={path} band={band:?} \
             recalibration={} load={}",
            calibration.metadata.needs_recalibration,
            load_average(),
        );
        paths.push(path);
    }
    paths
}

/// Accuracy: three calibrations during frames against three idle ones.
fn check_accuracy(gpu: &Gpu, scene_pairs: u64) {
    let threads = ACCURACY_THREADS;
    let pool = thread_pool(threads);
    let during_paths = accuracy_during(gpu, pool.as_ref(), threads, scene_pairs);
    let idle_paths = accuracy_idle(gpu, pool.as_ref(), threads, scene_pairs);
    let first = during_paths[0];
    assert!(
        during_paths.iter().all(|&path| path == first)
            && idle_paths.iter().all(|&path| path == first),
        "threads {threads}: during {during_paths:?} vs idle {idle_paths:?}"
    );
    eprintln!(
        "frame-background accuracy threads={threads} scene_pairs={scene_pairs} \
         chosen={first} during={during_paths:?} idle={idle_paths:?} load={}",
        load_average()
    );
}

#[test]
#[ignore = "benchmark"]
fn physics_frame_with_background_calibration() {
    let Some((device, queue)) = device() else {
        panic!("frame benchmark requires a GPU adapter");
    };
    let gpu = Gpu { device, queue };
    print_environment(&gpu);

    crate::gpu_pairs::allow_test_calibration();
    let mut reference = build_dense_lattice(SIDE, false);
    reference.ensure_scratch();
    reference.generate_pairs();
    let scene_pairs = reference.pairs.len() as u64;

    for threads in THREAD_COUNTS {
        let pool = thread_pool(threads);
        for path in [FramePath::Cpu, FramePath::Gpu] {
            measure_path(&gpu, pool.as_ref(), threads, path);
        }
    }
    check_accuracy(&gpu, scene_pairs);
    crate::gpu_pairs::disallow_test_calibration();
}
