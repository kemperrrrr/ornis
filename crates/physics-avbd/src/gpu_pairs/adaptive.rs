//! Adaptive choice between CPU sweep-and-prune and device pair discovery.
//!
//! Thresholds are calibrated on the current device by the shared
//! [ornis_wgpu_backend::calibration] mechanism. The signal is the number of
//! discovered pairs of the previous pass: both paths discover the same pairs.

use std::sync::Arc;

use super::calibration::{MIXED, SPARSE, SPARSE_MIXED, SPHERES};
use ornis_wgpu_backend::calibration::{
    CalibratedSelector, CalibratedSubsystem, Calibration, CalibrationBand, CalibrationHandle,
    CalibrationMonitor, GpuCapabilities, GpuRequirements, GpuUnavailable, MonitorEvent,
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
    /// Adaptive passes that ran on CPU because the adapter, limits or scene
    /// did not allow GPU. The device was not tried, so these are not counted
    /// in fallback_steps.
    pub unavailable_steps: u64,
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
    prepared: Option<Prepared>,
    pending: Option<Pending>,
    generation: u32,
    mixed_hint: Option<usize>,
    class: usize,
    monitor: CalibrationMonitor,
    pub(super) unavailable: Option<GpuUnavailable>,
    #[cfg(test)]
    pub(super) injected: Option<Arc<Calibration>>,
}

const CLASS_NAMES: [&str; 4] = [SPHERES, MIXED, SPARSE, SPARSE_MIXED];

/// Calibration data prepared once, when a background result becomes ready.
#[derive(Clone, Debug)]
struct Prepared {
    calibration: Arc<Calibration>,
    threads: usize,
    density: [Option<CalibrationBand>; 2],
    source: Option<(CalibrationHandle, u32)>,
}

#[derive(Clone, Debug)]
struct Pending {
    handle: CalibrationHandle,
    threads: usize,
}

fn density_band(c: &Calibration, dense: &str, sparse: &str) -> Option<CalibrationBand> {
    const SCALE: f64 = 10_000.0;
    let high = c.classes.get(dense)?.median_density()?;
    let low = c.classes.get(sparse)?.median_density()?;
    (low > 0.0 && high > low).then(|| {
        ornis_wgpu_backend::calibration::logarithmic_band(
            (low * SCALE).round() as u64,
            (high * SCALE).round() as u64,
        )
    })
}

impl Prepared {
    fn new(calibration: Arc<Calibration>, threads: usize) -> Self {
        let density = [
            density_band(&calibration, SPHERES, SPARSE),
            density_band(&calibration, MIXED, SPARSE_MIXED),
        ];
        Self {
            calibration,
            threads,
            density,
            source: None,
        }
    }

    fn class(&self, pairs: u64, bodies: u64, mixed: usize, on_gpu: bool) -> usize {
        let Some(band) = self.density[mixed] else {
            return mixed;
        };
        const SCALE: f64 = 10_000.0;
        let scaled = (pairs as f64 / bodies.max(1) as f64 * SCALE).round() as u64;
        let threshold = if on_gpu { band.to_cpu } else { band.to_gpu };
        if scaled >= threshold {
            mixed
        } else {
            mixed + 2
        }
    }
}

impl Prepared {
    /// Pick up a correction made by another engine sharing this calibration.
    fn refresh(&mut self) {
        let Some((handle, revision)) = &self.source else {
            return;
        };
        if handle.revision() == *revision {
            return;
        }
        if let Some((current, latest)) = handle.updated() {
            let handle = handle.clone();
            if let Some(latest) = latest {
                let mut next = Prepared::new(latest, self.threads);
                next.source = Some((handle, current));
                *self = next;
            } else {
                self.source = Some((handle, current));
            }
        }
    }
}

fn map_choice(
    choice: ornis_wgpu_backend::calibration::CalibratedChoice,
    sparse: bool,
) -> PairDiscoveryChoice {
    use ornis_wgpu_backend::calibration::CalibratedChoice as C;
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

impl AdaptiveState {
    pub(super) fn connect(
        &mut self,
        calibration: CalibratedSubsystem,
        capabilities: GpuCapabilities,
    ) {
        self.generation = calibration.generation();
        self.calibration = Some(calibration);
        self.capabilities = Some(capabilities);
    }

    pub(super) fn disconnect(&mut self) {
        self.calibration = None;
        self.capabilities = None;
        self.prepared = None;
        self.pending = None;
    }

    pub(super) fn request_calibration(&self, threads: usize) -> Option<CalibrationHandle> {
        self.calibration.as_ref()?.request(threads)
    }

    fn sync_calibration(&mut self, threads: usize) {
        #[cfg(test)]
        if let Some(injected) = &self.injected {
            if !self
                .prepared
                .as_ref()
                .is_some_and(|p| Arc::ptr_eq(&p.calibration, injected))
            {
                self.prepared = Some(Prepared::new(injected.clone(), threads));
            }
            return;
        }
        let Some(subsystem) = &self.calibration else {
            return;
        };
        let generation = subsystem.generation();
        let threads_changed = self.prepared.as_ref().is_some_and(|p| p.threads != threads);
        if generation != self.generation || threads_changed {
            self.generation = generation;
            self.prepared = None;
            self.pending = None;
            self.monitor.reset();
        }
        let recalibration_needed = self
            .prepared
            .as_ref()
            .is_some_and(|p| p.calibration.metadata.needs_recalibration);
        if self.prepared.is_none() || self.pending.is_some() || recalibration_needed {
            self.update_calibration(threads);
        }
        if let Some(prepared) = &mut self.prepared {
            prepared.refresh();
        }
    }

    fn update_calibration(&mut self, threads: usize) {
        if self.pending.as_ref().is_none_or(|p| p.threads != threads) {
            self.pending = self
                .request_calibration(threads)
                .map(|handle| Pending { handle, threads });
        }
        if let Some(pending) = &self.pending
            && pending.handle.is_finished()
        {
            if let Some(cal) = pending.handle.completed() {
                let same = self
                    .prepared
                    .as_ref()
                    .is_some_and(|p| Arc::ptr_eq(&p.calibration, cal));
                if !same {
                    let mut prepared = Prepared::new(cal.clone(), threads);
                    prepared.source = Some((pending.handle.clone(), 0));
                    prepared.refresh();
                    self.prepared = Some(prepared);
                    self.selector.reset();
                    self.monitor.reset();
                }
            }
            self.pending = None;
        }
    }

    #[cfg(test)]
    pub(super) fn current_calibration(&self) -> Option<Arc<Calibration>> {
        if let Some(injected) = &self.injected {
            return Some(injected.clone());
        }
        use ornis_wgpu_backend::calibration::CalibrationStatus;
        match self
            .request_calibration(rayon::current_num_threads())?
            .status()
        {
            CalibrationStatus::Ready(calibration) => Some(calibration),
            CalibrationStatus::Pending
            | CalibrationStatus::Failed(_)
            | CalibrationStatus::Deferred(_) => None,
        }
    }

    fn mixed(&mut self, bodies: &[ornis_physics_core::body::RigidBody]) -> usize {
        use ornis_physics_core::Shape;
        if let Some(i) = self.mixed_hint
            && bodies
                .get(i)
                .is_some_and(|b| !matches!(b.shape, Shape::Sphere { .. }))
        {
            return 1;
        }
        self.mixed_hint = bodies
            .iter()
            .position(|b| !matches!(b.shape, Shape::Sphere { .. }));
        usize::from(self.mixed_hint.is_some())
    }

    /// Reuse contacts already present in the engine to start directly on GPU,
    /// avoiding an initial CPU pass that also disrupts subsequent GPU passes.
    fn seed_from_existing(
        &mut self,
        scene_bodies: &[ornis_physics_core::body::RigidBody],
        existing_pairs: usize,
    ) {
        if self.previous.is_some() || existing_pairs == 0 || self.prepared.is_none() {
            return;
        }
        let mixed = self.mixed(scene_bodies);
        let Some(prepared) = &self.prepared else {
            return;
        };
        let pairs = existing_pairs as u64;
        let bodies = scene_bodies.len() as u64;
        let class = prepared.class(pairs, bodies, mixed, false);
        let gpu = prepared
            .calibration
            .classes
            .get(CLASS_NAMES[class])
            .and_then(|c| c.band)
            .is_some_and(|band| pairs >= band.to_gpu);
        if gpu {
            self.previous = Some((pairs, bodies));
        }
    }

    pub(super) fn choose(
        &mut self,
        scene_bodies: &[ornis_physics_core::body::RigidBody],
        existing_pairs: usize,
    ) -> PairDiscoveryChoice {
        use ornis_wgpu_backend::calibration::{AdaptiveExecution, Selection};

        self.unavailable = None;
        if self.mode == GpuPairDiscoveryMode::Cpu {
            self.selector.reset();
            return PairDiscoveryChoice::ManualCpu;
        }
        let threads = rayon::current_num_threads();
        self.sync_calibration(threads);
        self.seed_from_existing(scene_bodies, existing_pairs);
        let Some((pairs, bodies)) = self.previous else {
            self.selector.reset();
            return PairDiscoveryChoice::InitialCpu;
        };

        let on_gpu = self.selector.on_gpu();
        let mixed = if self.prepared.is_some() {
            self.mixed(scene_bodies)
        } else {
            0
        };
        let class = self
            .prepared
            .as_ref()
            .map_or(0, |p| p.class(pairs, bodies, mixed, on_gpu));
        self.class = class;
        let choice = self.selector.choose(
            Selection {
                mode: AdaptiveExecution::Auto,
                calibration: self.prepared.as_ref().map(|p| p.calibration.as_ref()),
                class: CLASS_NAMES[class],
                workload: pairs,
                // Capabilities are checked only if this decision selects GPU.
                capabilities: Some(GpuCapabilities {
                    storage_buffers: u32::MAX,
                    max_buffer_bytes: u64::MAX,
                }),
                requirements: GpuRequirements {
                    storage_buffers: 0,
                    max_buffer_bytes: 0,
                    scene_supported: true,
                },
            },
            threads,
        );
        self.correct_and_monitor(map_choice(choice, class >= 2), pairs)
    }

    fn correct_and_monitor(
        &mut self,
        choice: PairDiscoveryChoice,
        pairs: u64,
    ) -> PairDiscoveryChoice {
        if matches!(
            choice,
            PairDiscoveryChoice::DeferredCpu
                | PairDiscoveryChoice::UncalibratedCpu
                | PairDiscoveryChoice::UnavailableCpu
        ) || pairs == 0
        {
            return choice;
        }
        #[cfg(test)]
        if self.injected.is_some() {
            return choice;
        }
        if cfg!(target_arch = "wasm32") {
            return choice;
        }
        self.monitor.track(CLASS_NAMES[self.class], pairs);
        choice
    }

    pub(super) fn check_capabilities(
        &mut self,
        requirements: GpuRequirements,
    ) -> Result<(), GpuUnavailable> {
        let result = requirements.check(self.capabilities);
        if let Err(reason) = result {
            self.unavailable = Some(reason);
            // Same hysteresis reset as a capability failure in the shared
            // selector; only the diagnostic counter differs.
            self.selector.record_fallback();
        }
        result
    }

    pub(super) fn finish_monitoring(&mut self, on_gpu: bool, ns: f64, success: bool) {
        #[cfg(test)]
        if self.injected.is_some() {
            return;
        }
        if !success {
            self.monitor.reset();
            return;
        }
        let Some(prepared) = &self.prepared else {
            return;
        };
        let workload = self.previous.map_or(0, |p| p.0);
        let event = self.monitor.record(
            ornis_wgpu_backend::calibration::MonitorPass {
                workload,
                class: CLASS_NAMES[self.class],
                on_gpu,
                ns,
            },
            Some(prepared.calibration.as_ref()),
        );
        match event {
            Some(MonitorEvent::Correction {
                on_gpu,
                cpu_ns,
                gpu_ns,
                evidence,
            }) => self.apply_correction(workload, on_gpu, cpu_ns, gpu_ns, evidence),
            Some(MonitorEvent::NeedsRecalibration) => self.mark_needs_recalibration(),
            None => {}
        }
    }

    fn apply_correction(
        &mut self,
        workload: u64,
        on_gpu: bool,
        cpu_ns: f64,
        gpu_ns: f64,
        evidence: Vec<(f64, f64)>,
    ) {
        let Some(prepared) = &self.prepared else {
            return;
        };
        let correction = ornis_wgpu_backend::calibration::OnlineCorrection {
            class: CLASS_NAMES[self.class].to_owned(),
            workload,
            on_gpu,
            cpu_ns,
            gpu_ns,
            evidence,
        };
        let updated = match (&self.calibration, &prepared.source) {
            (Some(subsystem), Some((handle, _))) => {
                subsystem.correct(handle, &prepared.calibration, correction)
            }
            _ => {
                let mut calibration = (*prepared.calibration).clone();
                correction
                    .apply(&mut calibration)
                    .then(|| Arc::new(calibration))
            }
        };
        if let Some(updated) = updated {
            let mut next = Prepared::new(updated, prepared.threads);
            next.source = prepared
                .source
                .as_ref()
                .map(|(handle, _)| (handle.clone(), handle.revision()));
            #[cfg(test)]
            if self.injected.is_some() {
                self.injected = Some(next.calibration.clone());
            }
            self.prepared = Some(next);
            self.selector.reset();
        }
    }

    fn mark_needs_recalibration(&mut self) {
        let Some(prepared) = &self.prepared else {
            return;
        };
        let updated = match (&self.calibration, &prepared.source) {
            (Some(subsystem), Some((handle, _))) => {
                subsystem.mark_needs_recalibration(handle, &prepared.calibration)
            }
            _ => {
                let mut calibration = (*prepared.calibration).clone();
                if calibration.metadata.needs_recalibration {
                    None
                } else {
                    calibration.metadata.needs_recalibration = true;
                    Some(Arc::new(calibration))
                }
            }
        };
        if let Some(updated) = updated {
            let mut next = Prepared::new(updated, prepared.threads);
            next.source = prepared
                .source
                .as_ref()
                .map(|(handle, _)| (handle.clone(), handle.revision()));
            #[cfg(test)]
            if self.injected.is_some() {
                self.injected = Some(next.calibration.clone());
            }
            self.prepared = Some(next);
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
        self.monitor.reset();
    }
}

#[cfg(test)]
pub(crate) fn test_thresholds(engine: &crate::AvbdEngine) -> Option<(usize, usize)> {
    let cal = engine.gpu_pair_state.adaptive.current_calibration()?;
    let band = cal.classes.get(SPHERES)?.band?;
    Some((band.to_cpu as usize, band.to_gpu as usize))
}
