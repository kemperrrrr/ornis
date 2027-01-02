// qual:allow(srp, file_length=187) reason: "one cargo bench target by the harness contract: scene construction, timing, calibration and the comparison report are a single measurement harness; no production API"
// qual:allow(srp, max_independent_clusters=64) reason: "the same bench harness groups scene fixture, timing math, calibration setup and the text report as deliberately separate stages"
//! Game physics-step A/B: sequential impulse (the previous game solver),
//! AVBD CPU, and AVBD with calibrated `Auto` GPU pair discovery.
//!
//! All three step the same floor + grid-of-boxes scene through the same
//! [`ornis_physics::Engine`] orchestrator the app uses, so the numbers answer
//! the review question for PR #698: *does switching the game physics to AVBD
//! + `Auto` broadphase make a fixed step slower than the old SI step?*
//!
//! The `Auto` engine attaches the real [`GpuPairDiscovery`] in adaptive mode.
//! Before timing, one forced clean calibration writes the shared cache for
//! this adapter (the same `physics.pair_discovery` key the game uses), so the
//! adaptive path has a result exactly like a game launched after the loading
//! screen. Set `ORNIS_GAME_STEP_CALIBRATE=0` to skip that.
//!
//! ```text
//! cargo bench -p ornis-physics --features gpu --bench game_step_auto
//! ORNIS_GAME_STEP_BODIES=1000 ORNIS_GAME_STEP_STEPS=240 \
//!   cargo bench -p ornis-physics --features gpu --bench game_step_auto
//! ```
//!
//! Knobs: `ORNIS_GAME_STEP_BODIES` (default 256), `..._STEPS` (120),
//! `..._WARMUP` (10), `..._RUNS` (5, contiguous timed windows),
//! `ORNIS_GAME_STEP_CALIBRATE` (1), `ORNIS_REQUIRE_GPU=1` makes a missing
//! adapter a failure instead of a skipped bench.

use std::time::{Duration, Instant};

use glam::Vec3;
use ornis_physics::avbd::{GpuPairDiscoveryStats, measure_pair_discovery};
use ornis_physics::{Engine, PhysicsEngine, RigidBody, SolverKind};

const GRAVITY: Vec3 = Vec3::new(0.0, -9.81, 0.0);
const DT: f32 = 1.0 / 60.0;
const FLOOR_HALF: Vec3 = Vec3::new(50.0, 0.5, 50.0);
const BOX_HALF: f32 = 0.5;
const GRID_SPACING: f32 = 2.0;
const CALIBRATION_TIMEOUT: Duration = Duration::from_secs(300);
/// Nanoseconds in one microsecond for the per-step report.
const NS_PER_US: f64 = 1_000.0;
/// Median average of the two middle samples.
const HALF: f32 = 0.5;
/// Reported tail percentile.
const TAIL_PERCENTILE: f64 = 0.95;
/// Pair-record capacity per staged body (dense broadphase upper bound).
const PAIR_CAPACITY_PER_BODY: usize = 16;
/// Body-capacity headroom before rounding up to a power of two.
const CAPACITY_HEADROOM: usize = 64;
/// Storage-buffer stages the pair pipeline requires.
const REQUIRED_STORAGE_BUFFERS: u32 = 8;
/// Default scene and measurement sizes (overridable via the `ORNIS_GAME_STEP_*`
/// environment variables).
const DEFAULT_BODIES: usize = 256;
const DEFAULT_STEPS: usize = 120;
const DEFAULT_WARMUP: usize = 10;
const DEFAULT_RUNS: usize = 5;

fn env_usize(name: &str, default: usize) -> usize {
    std::env::var(name)
        .ok()
        .and_then(|value| value.parse().ok())
        .filter(|value| *value > 0)
        .unwrap_or(default)
}

fn env_enabled(name: &str, default: bool) -> bool {
    match std::env::var(name).ok().as_deref() {
        Some("0") | Some("false") | Some("off") => false,
        Some("1") | Some("true") | Some("on") => true,
        _ => default,
    }
}

/// Builds the shared game-like scene: one wide static floor plus `bodies`
/// dynamic boxes in a square grid resting on it.
// qual:allow(iosp) reason: "benchmark fixture: the nested grid loop is the scene data and the add_body calls are its only side effect"
fn build_scene(kind: SolverKind, bodies: usize) -> Engine {
    let mut engine = Engine::new(kind, GRAVITY);
    engine.add_body(RigidBody::new_box(
        Vec3::new(0.0, -FLOOR_HALF.y, 0.0),
        FLOOR_HALF,
        0.0,
    ));
    let columns = (bodies as f32).sqrt().ceil() as usize;
    let columns = columns.max(1);
    let offset = (columns.saturating_sub(1)) as f32 * GRID_SPACING * HALF;
    for index in 0..bodies {
        let column = index % columns;
        let row = index / columns;
        let position = Vec3::new(
            column as f32 * GRID_SPACING - offset,
            BOX_HALF,
            row as f32 * GRID_SPACING - offset,
        );
        engine.add_body(RigidBody::new_box(position, Vec3::splat(BOX_HALF), 1.0));
    }
    engine
}

/// Per-step wall time in microseconds after `warmup` untimed steps.
fn time_steps(engine: &mut Engine, warmup: usize, samples: usize) -> Vec<f64> {
    for _ in 0..warmup {
        engine.step(DT);
    }
    let mut timings = Vec::with_capacity(samples);
    for _ in 0..samples {
        let start = Instant::now();
        engine.step(DT);
        timings.push(start.elapsed().as_nanos() as f64 / NS_PER_US);
    }
    timings
}

fn median(samples: &mut [f64]) -> f64 {
    samples.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let mid = samples.len() / 2;
    if samples.len().is_multiple_of(2) {
        (samples[mid - 1] + samples[mid]) / 2.0
    } else {
        samples[mid]
    }
}

fn percentile(sorted: &[f64], q: f64) -> f64 {
    let index = ((sorted.len() as f64 * q).ceil() as usize).saturating_sub(1);
    sorted[index.min(sorted.len() - 1)]
}

fn report(label: &str, samples: &[f64], stats: Option<GpuPairDiscoveryStats>) {
    let mut sorted = samples.to_vec();
    let median_us = median(&mut sorted);
    let p95_us = percentile(&sorted, TAIL_PERCENTILE);
    println!(
        "{label:<22} median {:8.1} us   p95 {:8.1} us   ({} steps)",
        median_us,
        p95_us,
        samples.len()
    );
    if let Some(stats) = stats {
        println!(
            "{:<22} choice={:?} device={} adaptive_cpu={} fallback={} unavailable={} switches={}",
            "",
            stats.last_choice,
            stats.device_steps,
            stats.adaptive_cpu_steps,
            stats.fallback_steps,
            stats.unavailable_steps,
            stats.adaptive_switches
        );
    }
}

fn run() -> Result<(), String> {
    let bodies = env_usize("ORNIS_GAME_STEP_BODIES", DEFAULT_BODIES);
    let steps = env_usize("ORNIS_GAME_STEP_STEPS", DEFAULT_STEPS);
    let warmup = env_usize("ORNIS_GAME_STEP_WARMUP", DEFAULT_WARMUP);
    let runs = env_usize("ORNIS_GAME_STEP_RUNS", DEFAULT_RUNS);
    let samples = steps * runs;
    let calibrate = env_enabled("ORNIS_GAME_STEP_CALIBRATE", true);

    let context = match pollster::block_on(ornis_wgpu_backend::WgpuContext::try_new_with_limits(
        wgpu_limits(),
    )) {
        Ok(context) => context,
        Err(error) => {
            if env_enabled("ORNIS_REQUIRE_GPU", false) {
                return Err(format!("ORNIS_REQUIRE_GPU set but no adapter: {error}"));
            }
            println!("SKIPPED: no wgpu adapter ({error})");
            return Ok(());
        }
    };

    if calibrate {
        let threads = rayon::current_num_threads().max(1);
        let status = measure_pair_discovery(
            &context.device,
            &context.queue,
            threads,
            true,
            CALIBRATION_TIMEOUT,
        );
        println!("calibration: {}", describe(&status));
    }

    let capacities = (bodies + CAPACITY_HEADROOM).next_power_of_two();
    let pair_capacity = (bodies + 1) * PAIR_CAPACITY_PER_BODY;

    println!("\ngame physics step, {bodies} boxes + floor, dt = {DT:.4} s\n");

    let mut si = build_scene(SolverKind::SequentialImpulse, bodies);
    report(
        "SI",
        &time_steps(&mut si, warmup, samples),
        si.gpu_pair_discovery_stats(),
    );

    let mut avbd_cpu = build_scene(SolverKind::Avbd, bodies);
    report(
        "AVBD (CPU pairs)",
        &time_steps(&mut avbd_cpu, warmup, samples),
        avbd_cpu.gpu_pair_discovery_stats(),
    );

    let mut auto = build_scene(SolverKind::Avbd, bodies);
    auto.enable_adaptive_gpu_pair_discovery(
        &context.device,
        &context.queue,
        capacities,
        pair_capacity,
    )?;
    // The attached engine registers its subsystem on attach; the first steps
    // pick up the just-written cache entry.
    report(
        "AVBD + Auto",
        &time_steps(&mut auto, warmup, samples),
        auto.gpu_pair_discovery_stats(),
    );

    Ok(())
}

fn describe(status: &ornis_wgpu_backend::calibration::CalibrationStatus) -> String {
    use ornis_wgpu_backend::calibration::CalibrationStatus;
    match status {
        CalibrationStatus::Ready(calibration) => format!(
            "ready ({}, {} classes)",
            calibration.key.subsystem,
            calibration.classes.len()
        ),
        CalibrationStatus::Deferred(reason) => format!("deferred ({reason:?})"),
        CalibrationStatus::Failed(error) => format!("failed: {error}"),
        CalibrationStatus::Pending => "pending".to_owned(),
    }
}

/// Downlevel-safe limits with enough storage buffers for pair discovery.
fn wgpu_limits() -> wgpu::Limits {
    let mut limits = wgpu::Limits::downlevel_defaults();
    limits.max_storage_buffers_per_shader_stage = REQUIRED_STORAGE_BUFFERS;
    limits
}

fn main() {
    if let Err(error) = run() {
        eprintln!("game_step_auto failed: {error}");
        std::process::exit(1);
    }
}
