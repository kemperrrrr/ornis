//! Device-specific calibration shared by all subsystems.
//!
//! A subsystem registers a [`CalibrationBenchmark`](crate::calibration::CalibrationBenchmark) that runs its real CPU and
//! GPU work. The result is stored per subsystem, adapter, CPU, rayon thread
//! count and subsystem calibration version in the user's profiler_config.json,
//! next to the legacy [crate::AutoProfiler] data.

//!
//! ## Registering a subsystem
//!
//! Implement CalibrationBenchmark, register it with
//! CalibrationManager::register (or global_calibration_manager), and call
//! CalibratedSubsystem::request for the current thread count. Each pass calls
//! CalibratedSelector with the capabilities, workload and current calibration.
//!
//! ## Adapters and missing measurements
//!
//! Hardware adapters, software adapters such as lavapipe, and adapters with
//! an unknown device type are calibrated identically, without device-specific
//! thresholds. The adapter device type is part of the cache key, so results
//! measured on an integrated adapter are never reused for a discrete one.
//! [`CalibrationAdapter::memory_kind`](crate::calibration::CalibrationAdapter::memory_kind) derives a best-effort shared/dedicated
//! memory classification from the device type for policy decisions.
//!
//! Calibration measurements run only inside an explicit host window
//! ([`CalibrationManager::allow_calibration`](crate::calibration::CalibrationManager::allow_calibration), for example a loading screen,
//! menu, pause or idle state). The window is closed by default; while it is
//! closed automatic selection uses CPU or a result previously preloaded into
//! memory by [`CalibrationManager::preload_cache`](crate::calibration::CalibrationManager::preload_cache) (the cache is
//! always read first at startup, before the first game frame), and never
//! reads the cache file or measures inside a game frame. Closing the window
//! waits for the pass in progress, discards the incomplete calibration and
//! prevents new passes. Online corrections are passive: real passes are
//! compared with natural observations of the other path and with the
//! calibrated expectation, and cache writes are deferred to the next allowed
//! window or shutdown. If the cache cannot be written, the result is kept in
//! memory for the lifetime of the process. Hosts can request calibration for
//! every registered subsystem while the window is open
//! ([`CalibrationManager::request_registered`](crate::calibration::CalibrationManager::request_registered)) and flush queued
//! writes at exit ([`CalibrationManager::flush_pending`](crate::calibration::CalibrationManager::flush_pending)).
//!
//! ## WebAssembly
//!
//! There is no background thread in the browser: [`CalibratedSubsystem::request`](crate::calibration::CalibratedSubsystem::request)
//! and [`CalibratedSubsystem::request_stepped`](crate::calibration::CalibratedSubsystem::request_stepped) queue a job advanced only by
//! explicit [`CalibrationManager::step_calibration`](crate::calibration::CalibrationManager::step_calibration) calls (one kernel pass or
//! one cache/finalize action per call). The host drives it from a loading
//! screen and yields to the event loop between steps; on WebAssembly
//! `drive_stepped_calibration` (wasm32 only) does this asynchronously with a zero-delay
//! timer. Timing uses the monotonic browser `performance.now()` clock
//! (`std::time::Instant` is not implemented on `wasm32-unknown-unknown`);
//! coarse browser timers are handled by repeating a timed series and
//! dividing by its repeat count. The cache lives in `localStorage` under
//! `ornis.profiler_config:<path>` with the same JSON format and key; corrupt
//! content is backed up to a `.corrupt` key, and unavailable or full storage
//! falls back to process memory until the page is reloaded. System load is
//! reported as unknown, so there is no load gate in the browser.
//!
//! ## Time model
//!
//! Each class stores a linear time model `T(N) = a + bN` for CPU and GPU,
//! fitted with a robust non-negative weighted least squares over the
//! measured samples ([`TimeModel`](crate::calibration::TimeModel)). `N` is the subsystem workload signal
//! (discovered pairs for physics). Coefficients, measured range and median
//! relative fit error are persisted in [`ClassCalibration`](crate::calibration::ClassCalibration). The hysteresis
//! band is derived from the two models: GPU is selected only when its
//! predicted time is more than 5% below CPU, CPU is selected when GPU is
//! more than 5% slower, and the current path is kept inside that band.
//! Below the measured range CPU is kept; above it the decision at the
//! largest measured workload is kept. Fewer than three valid points, invalid
//! data or non-finite values leave the class on CPU. When the linear fit
//! error exceeds 15%, selection falls back to the piecewise band between
//! measured samples. Online corrections refit the stored models.
//!
//! ## System load
//!
//! Before measuring, the manager samples foreign CPU load through a
//! [`SystemLoadSource`](crate::calibration::SystemLoadSource) (`PlatformLoad` by default) and defers automatic
//! calibration when the fraction of busy logical CPUs exceeds the configured
//! threshold (0.30 by default, [`CalibrationManager::set_load_threshold`](crate::calibration::CalibrationManager::set_load_threshold)).
//! Own process CPU time is subtracted so the calibration itself is not taken
//! for foreign load. Load is checked again between workload sizes and after
//! the measurement; a rise above the threshold discards the result and keeps
//! the previous cache entry. A deferred attempt reports
//! [`CalibrationStatus::Deferred`](crate::calibration::CalibrationStatus::Deferred) with the reason and measured load, does not
//! touch the cache and does not consume the recalibration limit; it is retried
//! once in the next allowed window. [`CalibratedSubsystem::recalibrate_forced`](crate::calibration::CalibratedSubsystem::recalibrate_forced)
//! bypasses the gate and marks the result with `forced` in
//! [`CalibrationMetadata`](crate::calibration::CalibrationMetadata). Platforms without a probe, including WebAssembly,
//! report `unknown` and run automatic calibration without a load gate.
//!
//! See docs/adr/0003-calibrated-cpu-gpu-selection.md.

#[path = "calibration_cache.rs"]
pub mod cache;
#[path = "calibration_clock.rs"]
mod clock;
#[path = "calibration_load.rs"]
pub mod load;
#[path = "calibration_runtime.rs"]
mod runtime;
#[path = "calibration_select.rs"]
mod select;
#[path = "calibration_stats.rs"]
mod stats;
pub use stats::{CalibrationSpread, CalibrationWinner};
#[path = "calibration_correct.rs"]
mod correct;
pub use correct::{MAX_ONLINE_CORRECTIONS, OnlineCorrection};
#[path = "calibration_foreground.rs"]
mod foreground;
pub use foreground::{CalibrationForegroundGuard, calibration_foreground};
#[path = "calibration_online.rs"]
mod online;
pub use load::{PlatformLoad, SystemLoadSource, UnknownLoad};
pub use online::{CalibrationMonitor, MonitorEvent, MonitorPass};
pub use select::*;
#[cfg(test)]
#[path = "calibration_frame_tests.rs"]
mod frame_tests;
#[cfg(test)]
#[path = "calibration_load_tests.rs"]
mod load_tests;
#[cfg(test)]
#[path = "calibration_model_tests.rs"]
mod model_tests;
#[cfg(test)]
#[path = "calibration_stepped_tests.rs"]
mod stepped_tests;
#[cfg(test)]
#[path = "calibration_synthetic.rs"]
mod synthetic;
#[cfg(test)]
#[path = "calibration_test_rng.rs"]
mod test_rng;
#[cfg(test)]
#[path = "calibration_tests.rs"]
mod tests;
#[cfg(test)]
#[path = "calibration_window_tests.rs"]
mod window_tests;

#[cfg(target_arch = "wasm32")]
pub use runtime::drive_stepped_calibration;
#[cfg(test)]
pub(crate) use runtime::test_manager;
pub use runtime::{
    CalibratedSubsystem, CalibrationHandle, CalibrationManager, CalibrationStatus, CalibrationStep,
    DEFAULT_LOAD_THRESHOLD, DeferredReason, global_calibration_manager,
};

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Hardware type of the graphics adapter, stored as a stable snake_case string.
///
/// Older cache entries without this field decode as [`Self::Unknown`] and are
/// never treated as a known adapter type.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AdapterDeviceType {
    /// The adapter did not report a type, or the cache entry predates the field.
    #[default]
    Unknown,
    /// Discrete graphics adapter with its own video memory.
    DiscreteGpu,
    /// Integrated graphics adapter that shares system memory.
    IntegratedGpu,
    /// Virtualized GPU.
    VirtualGpu,
    /// Software or CPU adapter, for example lavapipe.
    Cpu,
    /// Any other adapter type.
    Other,
}

impl AdapterDeviceType {
    /// Map the type reported by wgpu.
    // qual:allow(dry, boilerplate) reason: "one-to-one mapping of wgpu::DeviceType variants; a lookup table would be less clear"
    pub fn from_wgpu(kind: wgpu::DeviceType) -> Self {
        match kind {
            wgpu::DeviceType::DiscreteGpu => Self::DiscreteGpu,
            wgpu::DeviceType::IntegratedGpu => Self::IntegratedGpu,
            wgpu::DeviceType::VirtualGpu => Self::VirtualGpu,
            wgpu::DeviceType::Cpu => Self::Cpu,
            wgpu::DeviceType::Other => Self::Other,
        }
    }

    /// Stable string value stored in the cache key.
    // qual:api - public calibration API: hosts drive the window, load gate and stepped jobs
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::DiscreteGpu => "discrete_gpu",
            Self::IntegratedGpu => "integrated_gpu",
            Self::VirtualGpu => "virtual_gpu",
            Self::Cpu => "cpu",
            Self::Other => "other",
        }
    }
}

/// How the adapter's memory relates to system RAM.
///
/// The device type is only an indicator, not proof: discrete adapters are
/// assumed to have dedicated memory, integrated and CPU adapters share system
/// memory, virtual and unknown adapters stay unknown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AdapterMemory {
    /// Shared system memory (integrated GPU, CPU adapter).
    Shared,
    /// Dedicated video memory (discrete GPU).
    Dedicated,
    /// The memory relation is unknown.
    #[default]
    Unknown,
}

/// Adapter identity used by the calibration cache.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CalibrationAdapter {
    /// PCI vendor identifier.
    pub vendor: u32,
    /// PCI device identifier.
    pub device: u32,
    /// Driver name.
    pub driver: String,
    /// Driver version or additional driver information.
    pub driver_info: String,
    /// Adapter name, useful when PCI identifiers are unavailable (for example Metal).
    pub name: String,
    /// Graphics backend.
    pub backend: String,
    /// Hardware type reported by wgpu; missing in older cache entries.
    #[serde(default)]
    pub device_type: AdapterDeviceType,
}

impl Default for CalibrationAdapter {
    fn default() -> Self {
        Self {
            vendor: 0,
            device: 0,
            driver: String::new(),
            driver_info: String::new(),
            name: String::new(),
            backend: String::new(),
            device_type: AdapterDeviceType::Unknown,
        }
    }
}

impl CalibrationAdapter {
    /// Capture the identity of the adapter behind a device.
    pub fn from_device(device: &wgpu::Device) -> Self {
        Self::from_info(device.adapter_info())
    }

    /// Build the identity from adapter information reported by wgpu, without
    /// a device. Hosts use it to check the cache before creating a device.
    pub fn from_info(info: wgpu::AdapterInfo) -> Self {
        Self {
            vendor: info.vendor,
            device: info.device,
            driver: info.driver,
            driver_info: info.driver_info,
            name: info.name,
            backend: format!("{:?}", info.backend),
            device_type: AdapterDeviceType::from_wgpu(info.device_type),
        }
    }

    /// Best-effort memory relation derived from the adapter type.
    // qual:api - public calibration API: hosts drive the window, load gate and stepped jobs
    pub fn memory_kind(&self) -> AdapterMemory {
        match self.device_type {
            AdapterDeviceType::IntegratedGpu | AdapterDeviceType::Cpu => AdapterMemory::Shared,
            AdapterDeviceType::DiscreteGpu => AdapterMemory::Dedicated,
            AdapterDeviceType::VirtualGpu
            | AdapterDeviceType::Other
            | AdapterDeviceType::Unknown => AdapterMemory::Unknown,
        }
    }
}

/// Complete calibration cache key. Any difference requires a separate calibration.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CalibrationKey {
    /// Subsystem name, for example physics.pair_discovery.
    pub subsystem: String,
    /// Manually incremented subsystem calibration version. Increment it whenever
    /// a change to CPU or GPU code, calibration scenes or selection logic
    /// changes their relative performance.
    pub version: u32,
    /// Graphics adapter.
    pub adapter: CalibrationAdapter,
    /// CPU model and architecture.
    pub cpu: String,
    /// Logical CPU count available to the process.
    pub logical_cpus: usize,
    /// Exact number of threads in the rayon pool that runs the workload.
    pub rayon_threads: usize,
    /// Whether the engine was built with debug assertions.
    pub debug_build: bool,
    /// Build profile and optimization level of the backend.
    #[serde(default)]
    pub build_profile: String,
}

impl CalibrationKey {
    /// Build a key for the current machine. This may query the operating
    /// system and is intended for a background calibration worker.
    pub fn current(
        benchmark: &dyn CalibrationBenchmark,
        adapter: CalibrationAdapter,
        rayon_threads: usize,
    ) -> Self {
        Self::for_subsystem(
            benchmark.subsystem(),
            benchmark.version(),
            adapter,
            rayon_threads,
        )
    }

    /// Build a key from an explicit subsystem identity. Hosts use it to check
    /// the cache before creating the benchmark or a device.
    pub fn for_subsystem(
        subsystem: &str,
        version: u32,
        adapter: CalibrationAdapter,
        rayon_threads: usize,
    ) -> Self {
        Self {
            subsystem: subsystem.to_owned(),
            version,
            adapter,
            cpu: cpu_identity(),
            logical_cpus: std::thread::available_parallelism().map_or(1, usize::from),
            rayon_threads: rayon_threads.max(1),
            debug_build: cfg!(debug_assertions),
            build_profile: env!("ORNIS_CALIBRATION_BUILD_PROFILE").to_owned(),
        }
    }
}

fn cpu_identity() -> String {
    static CPU: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    CPU.get_or_init(|| {
        let arch = format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH);
        let model = cpu_model();
        format!("{arch}:{model}")
    })
    .clone()
}

fn cpu_model() -> String {
    if cfg!(target_os = "macos") {
        return std::process::Command::new("sysctl")
            .args(["-n", "machdep.cpu.brand_string"])
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
            .unwrap_or_default();
    }
    if let Ok(info) = std::fs::read_to_string("/proc/cpuinfo") {
        for key in ["model name", "Hardware", "Processor", "cpu model"] {
            if let Some(value) = info.lines().find_map(|line| {
                let (k, v) = line.split_once(':')?;
                (k.trim() == key).then(|| v.trim().to_owned())
            }) {
                return value;
            }
        }
        let mut ids: Vec<String> = info
            .lines()
            .filter(|line| line.starts_with("CPU implementer") || line.starts_with("CPU part"))
            .map(|line| line.trim().to_owned())
            .collect();
        ids.sort();
        ids.dedup();
        return ids.join(";");
    }
    std::env::var("PROCESSOR_IDENTIFIER").unwrap_or_default()
}

/// Work reported by one benchmark operation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalibrationWork {
    /// Comparable signal on which the threshold is based, such as discovered pairs.
    pub units: u64,
    /// Number of input items, used to describe density.
    pub items: u64,
}

/// One prepared synthetic workload.
pub trait CalibrationKernel {
    /// Run the CPU implementation once.
    fn run_cpu(&mut self) -> Result<CalibrationWork, String>;
    /// Run the GPU implementation once, including transfers and readback.
    fn run_gpu(&mut self) -> Result<CalibrationWork, String>;

    #[cfg(test)]
    /// Synthetic time used by deterministic measurement tests.
    fn synthetic_ns(&self) -> Option<f64> {
        None
    }
}

/// Real benchmark kernel registered by a subsystem.
pub trait CalibrationBenchmark: Send + Sync {
    /// Stable subsystem identifier.
    fn subsystem(&self) -> &'static str;
    /// Increment this constant whenever performance-relevant CPU or GPU code changes.
    fn version(&self) -> u32;
    /// Workload classes measured independently.
    fn classes(&self) -> &'static [&'static str];
    /// Synthetic input sizes, in increasing order.
    fn sizes(&self) -> &'static [usize];
    /// Prepare a workload outside the timed region.
    fn prepare(&self, class: &str, size: usize) -> Result<Box<dyn CalibrationKernel>, String>;

    /// Release resources retained between workloads after a calibration.
    fn finish(&self) {}

    /// Run the calibration job in the CPU execution context whose thread
    /// count was requested. Subsystems with parallel CPU code override this
    /// to enter the corresponding worker pool.
    fn run_with_threads(
        &self,
        _threads: usize,
        job: &mut (dyn FnMut() -> Result<(), String> + Send),
    ) -> Result<(), String> {
        job()
    }
}

/// Median timing of one synthetic workload.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CalibrationSample {
    /// Synthetic input size.
    pub size: usize,
    /// Work units produced by the CPU pass.
    pub workload: u64,
    /// Input items.
    pub items: u64,
    /// Median CPU time in nanoseconds.
    pub cpu_ns: f64,
    /// Median GPU time in nanoseconds.
    pub gpu_ns: f64,
    /// Spread of the measured timings.
    #[serde(default)]
    pub spread: Option<CalibrationSpread>,
}

impl CalibrationSample {
    /// Statistical classification of the confidence interval.
    pub fn winner(&self) -> CalibrationWinner {
        stats::compare(self.cpu_ns, self.gpu_ns, self.spread)
    }

    /// Resolved execution path. Uncertainty itself never selects a path:
    /// an uncertain interval is resolved by the median ratio of block medians.
    pub fn decision(&self) -> CalibrationWinner {
        stats::resolve(self.cpu_ns, self.gpu_ns, self.spread)
    }

    fn gpu_faster(&self) -> bool {
        self.decision() == CalibrationWinner::Gpu
    }

    /// Whether this sample remained uncertain after all measurements.
    pub fn is_unstable(&self) -> bool {
        self.spread.is_some() && self.winner() == CalibrationWinner::Uncertain
    }

    /// Whether another path could be more than 5% faster than the resolved
    /// decision. An uncertain result whose decision is already safe does not
    /// require another calibration.
    pub fn needs_recalibration(&self) -> bool {
        if !self.is_unstable() {
            return false;
        }
        let Some(spread) = self.spread else {
            return false;
        };
        stats::decision_may_lose(self.decision(), spread)
    }
}

/// Hysteresis thresholds derived from measurements.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalibrationBand {
    /// Return to CPU below this workload.
    pub to_cpu: u64,
    /// Switch to GPU at or above this workload.
    pub to_gpu: u64,
}

/// Linear time model `T(N) = a + b*N` of one execution path.
///
/// `N` is the workload signal of the subsystem (for physics, discovered
/// pairs). The model is fitted on measured samples and predicts the time of a
/// pass for any workload. Coefficients are non-negative; `fit_error` is the
/// median relative residual over the measured points.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct TimeModel {
    /// Fixed overhead `a` in nanoseconds.
    pub a_ns: f64,
    /// Cost per workload unit `b` in nanoseconds.
    pub b_ns_per_unit: f64,
    /// Smallest workload used for the fit.
    pub min_workload: u64,
    /// Largest workload used for the fit.
    pub max_workload: u64,
    /// Median relative fit error over the measured points.
    pub fit_error: f64,
    /// Number of samples used for the fit.
    #[serde(default)]
    pub points: u32,
}

/// Relative difference within which CPU is kept unless the current path is
/// already GPU.
const TIE_MARGIN: f64 = 0.05;
/// Above this median relative residual the linear model is not trusted for
/// selection and the piecewise band is used instead.
const MAX_LINEAR_FIT_ERROR: f64 = 0.15;
/// Fewer valid points cannot produce a reliable linear model.
const MODEL_MIN_POINTS: usize = 3;
/// Determinant guard of the weighted normal equations, relative to the
/// matrix scale; below it the slope is not identifiable and only the
/// intercept is fitted.
const DETERMINANT_EPSILON: f64 = 1e-12;
/// Iteration cap of the Huber reweighting loop.
const HUBER_ITERATIONS: usize = 12;
/// Scale factor converting the median absolute residual to a normal-
/// consistent standard deviation estimate.
const MAD_SCALE: f64 = 1.4826;
/// Lower bound of the residual scale so a perfect fit does not collapse the
/// Huber cutoff to zero.
const MIN_RESIDUAL_SCALE: f64 = 1e-4;
/// Huber cutoff in units of the residual scale.
const HUBER_CUTOFF: f64 = 1.5;
/// Weight change below which the Huber loop counts as converged.
const WEIGHT_EPSILON: f64 = 1e-6;

fn median_of(values: &[f64]) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    match sorted.len() {
        0 => 0.0,
        n if n % 2 == 1 => sorted[n / 2],
        n => (sorted[n / 2 - 1] + sorted[n / 2]) / 2.0,
    }
}

fn weighted_fit(points: &[(f64, f64)], huber: &[f64]) -> Option<(f64, f64)> {
    let (mut s, mut sx, mut sxx, mut sy, mut sxy) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for ((x, y), h) in points.iter().zip(huber) {
        let w = h / (y * y).max(1.0);
        s += w;
        sx += w * x;
        sxx += w * x * x;
        sy += w * y;
        sxy += w * x * y;
    }
    if s <= 0.0 || !s.is_finite() {
        return None;
    }
    let det = s * sxx - sx * sx;
    let (mut a, mut b) = if det.abs() > DETERMINANT_EPSILON * s * sxx {
        ((sy * sxx - sx * sxy) / det, (s * sxy - sx * sy) / det)
    } else {
        (sy / s, 0.0)
    };
    if a < 0.0 && b < 0.0 {
        return None;
    }
    if a < 0.0 {
        a = 0.0;
        b = if sxx > 0.0 { sxy / sxx } else { 0.0 };
    } else if b < 0.0 {
        b = 0.0;
        a = sy / s;
    }
    (a.is_finite() && b.is_finite() && a >= 0.0 && b >= 0.0).then_some((a, b))
}

impl TimeModel {
    /// Whether the model has finite non-negative coefficients and a valid
    /// measured range.
    pub fn is_valid(&self) -> bool {
        self.a_ns.is_finite()
            && self.b_ns_per_unit.is_finite()
            && self.a_ns >= 0.0
            && self.b_ns_per_unit >= 0.0
            && self.fit_error.is_finite()
            && self.fit_error >= 0.0
            && self.min_workload >= 1
            && self.max_workload >= self.min_workload
    }

    /// Predicted time in nanoseconds at any workload, including outside the
    /// measured range. Zero workload yields the fixed overhead `a`.
    pub fn predict(&self, workload: u64) -> Option<f64> {
        self.is_valid().then(|| {
            let time = self.a_ns + self.b_ns_per_unit * workload as f64;
            time.max(0.0)
        })
    }

    /// Fit a robust non-negative linear model to the valid samples of one
    /// path. Returns None when there are fewer than three valid points, fewer
    /// than two distinct workloads, non-finite values or no non-negative
    /// solution.
    fn fit(samples: &[CalibrationSample], on_gpu: bool) -> Option<Self> {
        let mut points: Vec<(f64, f64)> = samples
            .iter()
            .filter_map(|sample| {
                let time = if on_gpu { sample.gpu_ns } else { sample.cpu_ns };
                (sample.workload > 0 && time.is_finite() && time > 0.0)
                    .then_some((sample.workload as f64, time))
            })
            .collect();
        if points.len() < MODEL_MIN_POINTS {
            return None;
        }
        points.sort_by(|a, b| a.0.total_cmp(&b.0));
        let distinct = points
            .windows(2)
            .filter(|pair| pair[0].0 != pair[1].0)
            .count()
            + 1;
        if distinct < 2 {
            return None;
        }
        let min_workload = points[0].0.round().max(1.0) as u64;
        let max_workload = points[points.len() - 1].0.round().max(1.0) as u64;
        if max_workload < min_workload {
            return None;
        }
        let mut huber = vec![1.0_f64; points.len()];
        let (mut a, mut b) = (0.0, 0.0);
        for iteration in 0..HUBER_ITERATIONS {
            let (next_a, next_b) = weighted_fit(&points, &huber)?;
            a = next_a;
            b = next_b;
            let residuals: Vec<f64> = points
                .iter()
                .map(|(x, y)| ((a + b * x - y) / y.max(1.0)).abs())
                .collect();
            let scale = (MAD_SCALE * median_of(&residuals)).max(MIN_RESIDUAL_SCALE);
            let cutoff = HUBER_CUTOFF * scale;
            let mut changed = false;
            for (weight, residual) in huber.iter_mut().zip(&residuals) {
                let next = if *residual <= cutoff {
                    1.0
                } else {
                    cutoff / residual.max(f64::MIN_POSITIVE)
                };
                if (next - *weight).abs() > WEIGHT_EPSILON {
                    changed = true;
                }
                *weight = next;
            }
            if !changed && iteration > 0 {
                break;
            }
        }
        if !a.is_finite() || !b.is_finite() || a < 0.0 || b < 0.0 {
            return None;
        }
        let errors: Vec<f64> = points
            .iter()
            .map(|(x, y)| (a + b * x - y).abs() / y.max(1.0))
            .collect();
        let fit_error = median_of(&errors);
        if !fit_error.is_finite() || fit_error < 0.0 {
            return None;
        }
        Some(Self {
            a_ns: a,
            b_ns_per_unit: b,
            min_workload,
            max_workload,
            fit_error,
            points: points.len() as u32,
        })
    }
}

/// Derive hysteresis thresholds from linear models.
///
/// GPU wins when its predicted time is at least 5% below CPU; CPU wins when
/// GPU is at least 5% slower. Below the smallest measured workload the model
/// is not extrapolated and CPU is kept; above the largest measured workload
/// the decision at the largest measured workload is kept (band thresholds are
/// clamped to the measured range). None means CPU is kept at every workload.
fn band_from_models(cpu: &TimeModel, gpu: &TimeModel) -> Option<CalibrationBand> {
    if !cpu.is_valid() || !gpu.is_valid() {
        return None;
    }
    let min = cpu.min_workload.min(gpu.min_workload).max(1);
    let max = cpu.max_workload.max(gpu.max_workload);
    if max < min {
        return None;
    }
    let cpu_at = |n: u64| cpu.a_ns + cpu.b_ns_per_unit * n as f64;
    let gpu_at = |n: u64| gpu.a_ns + gpu.b_ns_per_unit * n as f64;
    let wins = |n: u64, margin: f64| {
        let cpu_time = cpu_at(n).max(f64::MIN_POSITIVE);
        gpu_at(n) < cpu_time * margin
    };
    if !wins(max, 1.0 - TIE_MARGIN) {
        return None;
    }
    let threshold = |margin: f64| -> u64 {
        if wins(min, margin) {
            return min;
        }
        let (mut low, mut high) = (min, max);
        while low + 1 < high {
            let mid = low + (high - low) / 2;
            if wins(mid, margin) {
                high = mid;
            } else {
                low = mid;
            }
        }
        high
    };
    let to_gpu = threshold(1.0 - TIE_MARGIN);
    let to_cpu = threshold(1.0 + TIE_MARGIN).min(to_gpu);
    Some(CalibrationBand {
        to_cpu: to_cpu.max(1),
        to_gpu: to_gpu.max(1),
    })
}

/// Measurements, time models and hysteresis threshold for one workload class.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ClassCalibration {
    /// Measured samples.
    pub samples: Vec<CalibrationSample>,
    /// Hysteresis thresholds. None means CPU is kept for this class.
    pub band: Option<CalibrationBand>,
    /// Fitted CPU time model, when enough valid samples exist.
    #[serde(default)]
    pub cpu_model: Option<TimeModel>,
    /// Fitted GPU time model, when enough valid samples exist.
    #[serde(default)]
    pub gpu_model: Option<TimeModel>,
}

/// Persistence metadata and elapsed time of a calibration.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CalibrationMetadata {
    /// Duration of the measurement, in nanoseconds.
    pub duration_ns: u64,
    /// Some samples remained uncertain and were resolved by their median.
    /// The next load measures again.
    pub needs_recalibration: bool,
    /// Number of persistent corrections learned from actual passes.
    #[serde(default)]
    pub online_corrections: u32,
    /// Automatic recalibrations performed for this key because the result
    /// remained uncertain.
    #[serde(default)]
    pub recalibrations: u32,
    /// Foreign CPU load fraction before calibration, or None when unknown.
    #[serde(default)]
    pub load_before: Option<f64>,
    /// Foreign CPU load fraction after calibration, or None when unknown.
    #[serde(default)]
    pub load_after: Option<f64>,
    /// Maximum foreign CPU load allowed for an automatic calibration.
    #[serde(default)]
    pub load_threshold: f64,
    /// Identifier of the load probe used for this calibration.
    #[serde(default)]
    pub load_source: String,
    /// The calibration was started explicitly by the user, bypassing the
    /// load gate.
    #[serde(default)]
    pub forced: bool,
}

/// Maximum automatic recalibrations for one calibration key.
pub const MAX_RECALIBRATIONS: u32 = 2;

impl CalibrationMetadata {
    /// Whether a later load reuses this calibration. After the retry limit,
    /// the median-based decision is trusted until the key changes.
    pub fn reusable(&self) -> bool {
        !self.needs_recalibration || self.recalibrations >= MAX_RECALIBRATIONS
    }

    fn report(&self, subsystem: &str) {
        if !self.needs_recalibration {
            return;
        }
        let action = if self.recalibrations >= MAX_RECALIBRATIONS {
            "retry limit reached, using median-based decision"
        } else {
            "result will be measured again on next load"
        };
        eprintln!("ornis: unstable calibration for {subsystem}; {action}");
    }
}

/// Persisted calibration of one subsystem.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Calibration {
    /// Environment in which the measurements were made.
    pub key: CalibrationKey,
    /// Results by workload class.
    pub classes: BTreeMap<String, ClassCalibration>,
    /// Measurement duration and cache validity.
    #[serde(default)]
    pub metadata: CalibrationMetadata,
}

const BAND_PARTS: f64 = 3.0;

/// Divide the logarithmic interval between two workloads into three parts.
pub fn logarithmic_band(low: u64, high: u64) -> CalibrationBand {
    let low = low.max(1);
    let high = high.max(low);
    if low == high {
        return CalibrationBand {
            to_cpu: low,
            to_gpu: high,
        };
    }
    let ratio = high as f64 / low as f64;
    let lower = (low as f64 * ratio.powf(1.0 / BAND_PARTS)).round() as u64;
    let upper = (low as f64 * ratio.powf(2.0 / BAND_PARTS)).round() as u64;
    CalibrationBand {
        to_cpu: lower.clamp(low, high),
        to_gpu: upper.clamp(low, high).max(lower),
    }
}

impl ClassCalibration {
    /// Fit time models and derive the hysteresis threshold from samples.
    ///
    /// Each path is fitted with a robust non-negative linear model
    /// `T(N) = a + bN`. GPU is selected only when its predicted time is more
    /// than 5% below CPU at the largest measured workload. When the linear fit
    /// error exceeds 15% for either path, the class falls back to the
    /// piecewise band between measured samples. Fewer than three valid points
    /// or invalid measurements leave the class on CPU.
    pub fn from_samples(mut samples: Vec<CalibrationSample>) -> Self {
        samples.sort_by_key(|s| s.workload);
        let mut class = Self {
            samples,
            band: None,
            cpu_model: None,
            gpu_model: None,
        };
        class.refit_models();
        class
    }

    /// Recompute time models and the threshold from current samples.
    pub(crate) fn refit_models(&mut self) {
        let valid = !self.samples.is_empty()
            && self.samples.iter().all(|s| {
                s.cpu_ns.is_finite() && s.gpu_ns.is_finite() && s.cpu_ns >= 0.0 && s.gpu_ns >= 0.0
            });
        if !valid {
            self.cpu_model = None;
            self.gpu_model = None;
            self.band = None;
            return;
        }
        self.cpu_model = TimeModel::fit(&self.samples, false);
        self.gpu_model = TimeModel::fit(&self.samples, true);
        self.band = match (self.cpu_model.as_ref(), self.gpu_model.as_ref()) {
            (Some(cpu), Some(gpu)) if cpu.is_valid() && gpu.is_valid() => {
                if cpu.fit_error <= MAX_LINEAR_FIT_ERROR && gpu.fit_error <= MAX_LINEAR_FIT_ERROR {
                    band_from_models(cpu, gpu)
                } else {
                    derive_band(&self.samples)
                }
            }
            _ => None,
        };
    }

    /// Linear models of both paths when both are valid and fit the class well.
    pub fn linear_models(&self) -> Option<(&TimeModel, &TimeModel)> {
        match (self.cpu_model.as_ref(), self.gpu_model.as_ref()) {
            (Some(cpu), Some(gpu))
                if cpu.is_valid()
                    && gpu.is_valid()
                    && cpu.fit_error <= MAX_LINEAR_FIT_ERROR
                    && gpu.fit_error <= MAX_LINEAR_FIT_ERROR =>
            {
                Some((cpu, gpu))
            }
            _ => None,
        }
    }

    /// Time model of one path, if it was fitted.
    // qual:api - public calibration API: hosts drive the window, load gate and stepped jobs
    pub fn model(&self, on_gpu: bool) -> Option<&TimeModel> {
        if on_gpu {
            self.gpu_model.as_ref()
        } else {
            self.cpu_model.as_ref()
        }
    }

    /// Median density (work units per input item) over the measured samples.
    pub fn median_density(&self) -> Option<f64> {
        let mut values: Vec<f64> = self
            .samples
            .iter()
            .map(|s| s.workload as f64 / s.items.max(1) as f64)
            .collect();
        values.sort_by(f64::total_cmp);
        values.get(values.len() / 2).copied()
    }

    /// Expected time of one path at a workload, in nanoseconds.
    ///
    /// Uses the fitted linear model when it describes the class well,
    /// otherwise linearly interpolates between measured samples and scales
    /// outside their range.
    pub fn expected_ns(&self, workload: u64, on_gpu: bool) -> Option<f64> {
        if let Some((cpu, gpu)) = self.linear_models() {
            let model = if on_gpu { gpu } else { cpu };
            if let Some(time) = model.predict(workload.max(1)) {
                return Some(time);
            }
        }
        let time = |sample: &CalibrationSample| {
            if on_gpu { sample.gpu_ns } else { sample.cpu_ns }
        };
        let w = workload.max(1) as f64;
        let mut samples: Vec<&CalibrationSample> = self
            .samples
            .iter()
            .filter(|s| {
                let t = time(s);
                t.is_finite() && t > 0.0 && s.workload > 0
            })
            .collect();
        if samples.is_empty() {
            return None;
        }
        samples.sort_by_key(|s| s.workload);
        let first = samples[0];
        let last = samples[samples.len() - 1];
        if w <= first.workload as f64 {
            return Some(time(first) * w / first.workload as f64);
        }
        if w >= last.workload as f64 {
            return Some(time(last) * w / last.workload as f64);
        }
        for pair in samples.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let (wa, wb) = (a.workload as f64, b.workload as f64);
            if w <= wb {
                let fraction = (w - wa) / (wb - wa).max(1.0);
                return Some(time(a) + (time(b) - time(a)) * fraction);
            }
        }
        None
    }
}

fn derive_band(samples: &[CalibrationSample]) -> Option<CalibrationBand> {
    match samples.iter().rposition(|s| !s.gpu_faster()) {
        None => {
            let first = samples.first()?.workload.max(1);
            let second = samples.get(1).map_or(first, |s| s.workload.max(first));
            let spacing = second as f64 / first as f64;
            let lower = (first as f64 / spacing.powf(1.0 / BAND_PARTS)).round() as u64;
            Some(CalibrationBand {
                to_cpu: lower.clamp(1, first),
                to_gpu: first,
            })
        }
        Some(index) => {
            let cpu = samples[index].workload;
            let gpu = samples.get(index + 1)?.workload;
            if cpu >= gpu {
                Some(CalibrationBand {
                    to_cpu: gpu.max(1),
                    to_gpu: gpu.max(1),
                })
            } else {
                Some(logarithmic_band(cpu, gpu))
            }
        }
    }
}

#[cfg(test)]
use runtime::test_measure;
