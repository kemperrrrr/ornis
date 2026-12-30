//! Adaptive choice between CPU sweep-and-prune and device pair discovery.
//!
//! Thresholds are calibrated on the current device by the shared
//! [ornis_wgpu_backend::calibration] mechanism. The signal is the number of
//! discovered pairs of the previous pass: both paths discover the same pairs.

use std::sync::Arc;

use ornis_wgpu_backend::calibration::{
    CalibratedSelector, CalibratedSubsystem, Calibration, CalibrationHandle, CalibrationStatus,
    GpuCapabilities, GpuRequirements,
};

use crate::gpu_pairs::GpuPairFallbackReason;

/// How an attached device pair generator chooses its execution path.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GpuPairDiscoveryMode {
    /// Always run CPU sweep-and-prune.
    Cpu,
    /// Always try the attached device generator.
    #[default]
    Device,
    /// Use CPU sweep-and-prune or the device according to the calibration of
    /// the current device and rayon thread count.
    Auto,
}

/// Path and reason of the last pair-generation pass.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PairDiscoveryChoice {
    /// No device generator was attached.
    #[default]
    DetachedCpu,
    /// Forced device mode.
    Device,
    /// Adaptive mode, first pass: no previous observation.
    InitialCpu,
    /// Adaptive mode: few discovered pairs per body.
    SparseCpu,
    /// Adaptive mode: the scene is dense but too small to offset device cost.
    SmallCpu,
    /// Adaptive mode: calibration found CPU faster for this workload class.
    CalibratedCpu,
    /// Adaptive mode: no calibration is available for the current device and
    /// thread count yet, or calibration failed.
    UncalibratedCpu,
    /// Adaptive mode: CPU pass immediately after a device failure.
    DeferredCpu,
    /// Adaptive mode: adapter, storage limits or scene support prevented GPU use.
    UnavailableCpu,
    /// Forced CPU mode.
    ManualCpu,
    /// Adaptive mode: dense scene with enough pairs.
    DenseDevice,
    /// Adaptive mode: kept CPU inside the hysteresis band.
    HysteresisCpu,
    /// Adaptive mode: kept the device inside the hysteresis band.
    HysteresisDevice,
    /// The device declined the pass and CPU ran instead.
    FallbackCpu,
}

impl PairDiscoveryChoice {
    /// Whether this pass generated its pairs on the device.
    pub fn is_device(self) -> bool {
        matches!(
            self,
            Self::Device | Self::DenseDevice | Self::HysteresisDevice
        )
    }
}

/// Observable diagnostics of pair discovery while a device generator is or
/// was attached.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GpuPairDiscoveryStats {
    /// Completed passes where the device generator produced the pairs.
    pub device_steps: u64,
    /// Completed passes where an attached device generator declined work and
    /// the CPU reference ran.
    pub fallback_steps: u64,
    /// Completed passes where adaptive mode deliberately ran the CPU path.
    pub adaptive_cpu_steps: u64,
    /// Number of changes between CPU and device in adaptive mode.
    pub adaptive_switches: u64,
    /// Last decline reason for device pair discovery.
    pub last_fallback_reason: Option<GpuPairFallbackReason>,
    /// Broadphase candidates of the last device pass.
    pub last_candidates: u64,
    /// Discovered pairs of the last device pass.
    pub last_discovered: u64,
    /// Discovered pairs recorded by the last adaptive pass, on either path.
    pub last_adaptive_pairs: u64,
    /// Path and reason of the last pass.
    pub last_choice: PairDiscoveryChoice,
}

/// Previous-pass observation and hysteresis state.
#[derive(Clone, Debug, Default)]
pub(super) struct AdaptiveState {
    pub(super) mode: GpuPairDiscoveryMode,
    previous: Option<(u64, u64)>,
    selector: CalibratedSelector,
    pub(super) calibration: Option<CalibratedSubsystem>,
    capabilities: Option<GpuCapabilities>,
    #[cfg(test)]
    pub(super) injected: Option<Arc<Calibration>>,
}

/// Current-scene information needed before selecting the device.
pub(super) struct SceneChoice {
    pub(super) mixed: bool,
    pub(super) requirements: GpuRequirements,
}

impl AdaptiveState {
    pub(super) fn connect(
        &mut self,
        calibration: CalibratedSubsystem,
        capabilities: GpuCapabilities,
    ) {
        self.calibration = Some(calibration);
        self.capabilities = Some(capabilities);
    }

    pub(super) fn disconnect(&mut self) {
        self.calibration = None;
        self.capabilities = None;
    }

    pub(super) fn request_calibration(&self, threads: usize) -> Option<CalibrationHandle> {
        self.calibration.as_ref()?.request(threads)
    }

    fn ready_calibration(&self, threads: usize) -> Option<Arc<Calibration>> {
        #[cfg(test)]
        if let Some(injected) = &self.injected {
            return Some(injected.clone());
        }
        match self.request_calibration(threads)?.status() {
            CalibrationStatus::Ready(calibration) => Some(calibration),
            CalibrationStatus::Pending | CalibrationStatus::Failed(_) => None,
        }
    }

    #[cfg(test)]
    pub(super) fn current_calibration(&self) -> Option<Arc<Calibration>> {
        self.ready_calibration(rayon::current_num_threads())
    }

    pub(super) fn choose(&mut self, scene: impl FnOnce() -> SceneChoice) -> PairDiscoveryChoice {
        use ornis_wgpu_backend::calibration::{
            AdaptiveExecution, CalibratedChoice as C, Selection,
        };

        if self.mode == GpuPairDiscoveryMode::Cpu {
            self.selector.reset();
            return PairDiscoveryChoice::ManualCpu;
        }
        let threads = rayon::current_num_threads();
        let calibration = self.ready_calibration(threads);
        let Some((pairs, bodies)) = self.previous else {
            self.selector.reset();
            return PairDiscoveryChoice::InitialCpu;
        };
        let scene = scene();
        let class = calibration
            .as_deref()
            .map_or(super::calibration::SPHERES, |c| {
                super::calibration::workload_class(
                    c,
                    pairs,
                    bodies,
                    scene.mixed,
                    self.selector.on_gpu(),
                )
            });
        let choice = self.selector.choose(
            Selection {
                mode: AdaptiveExecution::Auto,
                calibration: calibration.as_deref(),
                class,
                workload: pairs,
                capabilities: self.capabilities,
                requirements: scene.requirements,
            },
            threads,
        );
        let sparse = matches!(
            class,
            super::calibration::SPARSE | super::calibration::SPARSE_MIXED
        );
        match choice {
            C::Gpu => PairDiscoveryChoice::DenseDevice,
            C::HysteresisGpu => PairDiscoveryChoice::HysteresisDevice,
            C::HysteresisCpu => PairDiscoveryChoice::HysteresisCpu,
            C::UncalibratedCpu => PairDiscoveryChoice::UncalibratedCpu,
            C::DeferredCpu => PairDiscoveryChoice::DeferredCpu,
            C::Unavailable(_) => PairDiscoveryChoice::UnavailableCpu,
            C::CpuOnly | C::SmallCpu if sparse => PairDiscoveryChoice::SparseCpu,
            C::EmptyCpu => PairDiscoveryChoice::SparseCpu,
            C::CpuOnly => PairDiscoveryChoice::CalibratedCpu,
            C::SmallCpu | C::ManualCpu => PairDiscoveryChoice::SmallCpu,
            C::ManualGpu => PairDiscoveryChoice::Device,
        }
    }

    /// The device declined the pass: reset hysteresis and defer the device
    /// for at least the next adaptive pass.
    pub(super) fn reset_after_fallback(&mut self) {
        self.selector.record_fallback();
    }

    pub(super) fn observe(&mut self, pairs: usize, bodies: usize) {
        self.previous = Some((pairs as u64, bodies as u64));
    }

    pub(super) fn clear_history(&mut self) {
        self.previous = None;
        self.selector.reset();
    }
}

#[cfg(test)]
pub(crate) fn test_thresholds(engine: &crate::AvbdEngine) -> Option<(usize, usize)> {
    let cal = engine.gpu_pair_state.adaptive.current_calibration()?;
    let band = cal.classes.get(super::calibration::SPHERES)?.band?;
    Some((band.to_cpu as usize, band.to_gpu as usize))
}
