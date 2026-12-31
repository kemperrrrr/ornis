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
//! [`CalibrationAdapter::memory_kind`] derives a best-effort shared/dedicated
//! memory classification from the device type for policy decisions.
//!
//! Calibration measurements run only inside an explicit host window
//! ([`CalibrationManager::allow_calibration`], for example a loading screen,
//! menu, pause or idle state). The window is closed by default; while it is
//! closed automatic selection uses CPU or a previously ready result, and
//! never reads the cache or measures inside a game frame. Closing the window
//! waits for the pass in progress, discards the incomplete calibration and
//! prevents new passes. Online corrections are passive: real passes are
//! compared with natural observations of the other path and with the
//! calibrated expectation, and cache writes are deferred to the next allowed
//! window or shutdown. If the cache cannot be written, the result is kept in
//! memory for the lifetime of the process. On WebAssembly no background
//! thread is started, so this mechanism also stays on CPU.
//!
//! ## System load
//!
//! Before measuring, the manager samples foreign CPU load through a
//! [`SystemLoadSource`] (`PlatformLoad` by default) and defers automatic
//! calibration when the fraction of busy logical CPUs exceeds the configured
//! threshold (0.30 by default, [`CalibrationManager::set_load_threshold`]).
//! Own process CPU time is subtracted so the calibration itself is not taken
//! for foreign load. Load is checked again between workload sizes and after
//! the measurement; a rise above the threshold discards the result and keeps
//! the previous cache entry. A deferred attempt reports
//! [`CalibrationStatus::Deferred`] with the reason and measured load, does not
//! touch the cache and does not consume the recalibration limit; it is retried
//! once in the next allowed window. [`CalibratedSubsystem::recalibrate_forced`]
//! bypasses the gate and marks the result with `forced` in
//! [`CalibrationMetadata`]. Platforms without a probe, including WebAssembly,
//! report `unknown` and run automatic calibration without a load gate.
//!
//! See docs/adr/0003-calibrated-cpu-gpu-selection.md.

#[path = "calibration_cache.rs"]
pub mod cache;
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
#[path = "calibration_load_tests.rs"]
mod load_tests;
#[cfg(test)]
#[path = "calibration_tests.rs"]
mod tests;
#[cfg(test)]
#[path = "calibration_window_tests.rs"]
mod window_tests;

#[cfg(test)]
pub(crate) use runtime::test_manager;
pub use runtime::{
    CalibratedSubsystem, CalibrationHandle, CalibrationManager, CalibrationStatus,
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
        let info = device.adapter_info();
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
        Self {
            subsystem: benchmark.subsystem().to_owned(),
            version: benchmark.version(),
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

/// Measurements and threshold for one workload class.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ClassCalibration {
    /// Measured samples.
    pub samples: Vec<CalibrationSample>,
    /// None means CPU was faster at the largest measured size.
    pub band: Option<CalibrationBand>,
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
    /// Find the crossover to the final range in which GPU is faster.
    ///
    /// GPU is selected only if it is faster at the largest measured workload.
    /// If GPU already wins on the smallest measured workload, the upper
    /// threshold is that workload. Invalid or empty measurements leave the
    /// class on CPU.
    pub fn from_samples(mut samples: Vec<CalibrationSample>) -> Self {
        samples.sort_by_key(|s| s.workload);
        let valid = !samples.is_empty()
            && samples.iter().all(|s| {
                s.cpu_ns.is_finite() && s.gpu_ns.is_finite() && s.cpu_ns >= 0.0 && s.gpu_ns >= 0.0
            });
        let band = if valid { derive_band(&samples) } else { None };
        Self { samples, band }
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
    /// Uses the fitted time model when present, otherwise linearly
    /// interpolates between measured samples and scales outside their range.
    pub fn expected_ns(&self, workload: u64, on_gpu: bool) -> Option<f64> {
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
