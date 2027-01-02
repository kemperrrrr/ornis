//! Frame-time impact of background calibration for a synthetic subsystem (#688).
//!
//! Ignored benchmark; meaningful timings need a release build on an idle
//! machine connected to power:
//!
//! ```text
//! ORNIS_REQUIRE_GPU=1 cargo test --release -p ornis-wgpu-backend --lib \
//!   synthetic_frame_with_background_calibration -- --ignored --nocapture --test-threads=1
//! ```
//!
//! The scenario matches the physics frame benchmark, but the subsystem is a
//! synthetic calibration benchmark unrelated to physics: one workload class
//! with five sizes, a rayon CPU kernel and a compute-shader GPU kernel. A
//! frame runs the same kernels at [`FRAME_SIZE`] at 60 frames per second
//! (16.667 ms period) on the CPU or GPU path, at 8 and 4 rayon threads, three
//! times without calibration and three times while a background calibration
//! of the same subsystem runs. Runs alternate their order between repeats.
//! The test prints machine load, median, p95, maximum, the number of frames
//! longer than 16.667 ms and calibration duration, and checks that three
//! calibrations during frames and three idle calibrations choose the same
//! path for the frame workload.

use std::sync::Arc;
use std::time::{Duration, Instant};

use super::cache::CalibrationCache;
use super::stats::{median, percentile, sorted};
use super::synthetic::{FRAME_SIZE, SUBSYSTEM, SyntheticBenchmark, with_worker_threads};
use super::{
    CalibratedSubsystem, Calibration, CalibrationAdapter, CalibrationHandle, CalibrationKernel,
    CalibrationStatus, test_manager,
};

/// Frame period of a 60 Hz cycle.
const FRAME_PERIOD: Duration = Duration::from_nanos(16_667_000);
/// Frame period in milliseconds, used for the long-frame counter.
const FRAME_PERIOD_MS: f64 = 16.667;
/// Measured frames of a run without calibration (6 s at 60 Hz).
const FRAMES: usize = 360;
/// Safety cap for frames measured while a calibration runs (30 s).
const MAX_DURING_FRAMES: usize = 1_800;
/// Repeats of every combination.
const REPEATS: usize = 3;
/// Thread counts of the frame and of the calibration.
const THREAD_COUNTS: [usize; 2] = [8, 4];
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
            median_ms: median(times),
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

/// Run one frame per period and collect its kernel times.
///
/// Without a calibration handle the run measures [`FRAMES`] frames. With a
/// handle the run measures frames until the calibration finishes (capped at
/// [`MAX_DURING_FRAMES`]), so every measured frame overlaps it.
fn measure_frames(
    kernel: &mut super::synthetic::SyntheticKernel,
    gpu: bool,
    calibration: Option<&CalibrationHandle>,
) -> RunStats {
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
        {
            let _foreground = super::calibration_foreground();
            let result = if gpu {
                kernel.run_gpu()
            } else {
                kernel.run_cpu()
            };
            result.expect("synthetic frame kernel");
        }
        times.push(start.elapsed().as_secs_f64() * MS_PER_SECOND);
    }
    RunStats::from_times(&times)
}

/// Wait for a calibration result and require it to be ready.
fn wait_ready(handle: CalibrationHandle, threads: usize) -> Arc<Calibration> {
    match handle.wait(TIMEOUT) {
        CalibrationStatus::Ready(calibration) => {
            assert_eq!(calibration.key.subsystem, SUBSYSTEM);
            assert_eq!(calibration.key.rayon_threads, threads);
            calibration
        }
        other => panic!("synthetic calibration at {threads} threads failed: {other:?}"),
    }
}

/// Path chosen by a calibration for the frame workload.
// qual:allow(dry, fragment) reason: "reporting sequence shared with the twin frame benchmark (#688); both stay self-contained so each crate measures its own scenario"
fn chosen_path(calibration: &Calibration) -> (&'static str, Option<(u64, u64)>) {
    let workload = FRAME_SIZE as u64;
    let band = calibration.classes.get("work").and_then(|class| class.band);
    let path = match band {
        Some(band) if workload >= band.to_gpu => "GPU",
        _ => "CPU",
    };
    (path, band.map(|band| (band.to_gpu, band.to_cpu)))
}

/// Run one condition: fresh frame kernel, optional background calibration.
fn run_condition(
    benchmark: &Arc<SyntheticBenchmark>,
    subsystem: &CalibratedSubsystem,
    threads: usize,
    path: FramePath,
    condition: Condition,
) -> ConditionRun {
    let (stats, handle) = with_worker_threads(threads, || {
        let mut frame = benchmark.kernel(FRAME_SIZE);
        let handle = match condition {
            Condition::WithoutCalibration => None,
            Condition::DuringCalibration => Some(subsystem.recalibrate(threads)),
        };
        let stats = measure_frames(&mut frame, path == FramePath::Gpu, handle.as_ref());
        (stats, handle)
    });
    let calibration = handle.map(|handle| wait_ready(handle, threads));
    ConditionRun { stats, calibration }
}

fn temp_cache() -> CalibrationCache {
    static SEQUENCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let sequence = SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let directory = std::env::temp_dir().join(format!(
        "ornis-calibration-frame-{}-{sequence}",
        std::process::id()
    ));
    CalibrationCache::new(directory.join("profiler_config.json"))
}

fn print_environment(device: &wgpu::Device) {
    let adapter = device.adapter_info();
    eprintln!(
        "synthetic-frame environment: os {} {}, adapter {} ({:?}, {:?}), logical cpus {}, \
         debug_assertions {}, frame {:.3} ms, frame size {}, frames {}, repeats {}, load {}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        adapter.name,
        adapter.backend,
        adapter.device_type,
        std::thread::available_parallelism().map_or(0, |n| n.get()),
        cfg!(debug_assertions),
        FRAME_PERIOD_MS,
        FRAME_SIZE,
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
        "synthetic-frame run threads={threads} path={} repeat={} condition={} frames={} \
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

fn print_summary(threads: usize, path: FramePath, without: &[RunStats], during: &[RunStats]) {
    let without_median: Vec<f64> = without.iter().map(|s| s.median_ms).collect();
    let without_p95: Vec<f64> = without.iter().map(|s| s.p95_ms).collect();
    let during_median: Vec<f64> = during.iter().map(|s| s.median_ms).collect();
    let during_p95: Vec<f64> = during.iter().map(|s| s.p95_ms).collect();
    let base_median = super::median_of(&without_median);
    let base_p95 = super::median_of(&without_p95);
    let busy_median = super::median_of(&during_median);
    let busy_p95 = super::median_of(&during_p95);
    eprintln!(
        "synthetic-frame summary threads={threads} path={} without_median={:.3} \
         without_p95={:.3} without_max={:.3} without_over={}/{} during_median={:.3} \
         during_p95={:.3} during_max={:.3} during_over={}/{} median_change={:+.1}% \
         p95_change={:+.1}% load={}",
        path.label(),
        base_median,
        base_p95,
        without.iter().map(|s| s.max_ms).fold(0.0, f64::max),
        without.iter().map(|s| s.over_ms).sum::<usize>(),
        without.iter().map(|s| s.frames).sum::<usize>(),
        busy_median,
        busy_p95,
        during.iter().map(|s| s.max_ms).fold(0.0, f64::max),
        during.iter().map(|s| s.over_ms).sum::<usize>(),
        during.iter().map(|s| s.frames).sum::<usize>(),
        (busy_median - base_median) / base_median * 100.0,
        (busy_p95 - base_p95) / base_p95 * 100.0,
        load_average(),
    );
}

/// Three repeats of both conditions for one thread count and path.
fn measure_path(
    benchmark: &Arc<SyntheticBenchmark>,
    subsystem: &CalibratedSubsystem,
    threads: usize,
    path: FramePath,
) {
    let mut without = Vec::new();
    let mut during = Vec::new();
    for repeat in 0..REPEATS {
        let order = if repeat.is_multiple_of(2) {
            [Condition::WithoutCalibration, Condition::DuringCalibration]
        } else {
            [Condition::DuringCalibration, Condition::WithoutCalibration]
        };
        for condition in order {
            let run = run_condition(benchmark, subsystem, threads, path, condition);
            print_run(threads, path, repeat, condition, &run);
            match condition {
                Condition::WithoutCalibration => without.push(run.stats),
                Condition::DuringCalibration => during.push(run.stats),
            }
        }
    }
    print_summary(threads, path, &without, &during);
}

fn accuracy_during(
    benchmark: &Arc<SyntheticBenchmark>,
    subsystem: &CalibratedSubsystem,
    threads: usize,
) -> Vec<&'static str> {
    let mut paths = Vec::new();
    for _ in 0..REPEATS {
        let run = run_condition(
            benchmark,
            subsystem,
            threads,
            FramePath::Cpu,
            Condition::DuringCalibration,
        );
        let calibration = run.calibration.expect("during-frame calibration");
        let (path, band) = chosen_path(&calibration);
        eprintln!(
            "synthetic-frame accuracy threads={threads} during path={path} band={band:?} \
             recalibration={} frames={} load={}",
            calibration.metadata.needs_recalibration,
            run.stats.frames,
            load_average(),
        );
        paths.push(path);
    }
    paths
}

fn accuracy_idle(subsystem: &CalibratedSubsystem, threads: usize) -> Vec<&'static str> {
    let mut paths = Vec::new();
    for _ in 0..REPEATS {
        let calibration = wait_ready(subsystem.recalibrate(threads), threads);
        let (path, band) = chosen_path(&calibration);
        eprintln!(
            "synthetic-frame accuracy threads={threads} idle path={path} band={band:?} \
             recalibration={} load={}",
            calibration.metadata.needs_recalibration,
            load_average(),
        );
        paths.push(path);
    }
    paths
}

/// Accuracy: three calibrations during frames against three idle ones.
fn check_accuracy(
    benchmark: &Arc<SyntheticBenchmark>,
    subsystem: &CalibratedSubsystem,
    threads: usize,
) {
    let during_paths = accuracy_during(benchmark, subsystem, threads);
    let idle_paths = accuracy_idle(subsystem, threads);
    let first = during_paths[0];
    assert!(
        during_paths.iter().all(|&path| path == first)
            && idle_paths.iter().all(|&path| path == first),
        "threads {threads}: during {during_paths:?} vs idle {idle_paths:?}"
    );
    eprintln!(
        "synthetic-frame accuracy threads={threads} frame_size={FRAME_SIZE} chosen={first} \
         during={during_paths:?} idle={idle_paths:?} load={}",
        load_average()
    );
}

#[test]
#[ignore = "benchmark"]
fn synthetic_frame_with_background_calibration() {
    let Some((device, queue)) = crate::test_gpu::for_tests_or_skip(
        wgpu::Features::empty(),
        wgpu::Limits::downlevel_defaults(),
    ) else {
        return;
    };
    print_environment(&device);
    let benchmark = Arc::new(SyntheticBenchmark::new(device.clone(), queue.clone()));
    let manager = test_manager(temp_cache());
    manager.allow_calibration();
    let subsystem = manager.register(benchmark.clone(), CalibrationAdapter::from_device(&device));
    for threads in THREAD_COUNTS {
        for path in [FramePath::Cpu, FramePath::Gpu] {
            measure_path(&benchmark, &subsystem, threads, path);
        }
    }
    for threads in THREAD_COUNTS {
        check_accuracy(&benchmark, &subsystem, threads);
    }
    manager.disallow_calibration();
}
