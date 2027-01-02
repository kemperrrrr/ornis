//! Device-side broadphase/narrowphase pair generation for [`AvbdEngine`].
//!
//! Opt-in through [`AvbdEngine::set_gpu_pair_discovery`]. Supported scenes
//! (finite coordinates and `Sphere`/`Box` shapes only) run the whole
//! discovery pipeline on the device in one submission; any scene or capacity
//! the device cannot express falls back to the CPU reference with a typed
//! reason and an observable counter. The canonical `(ia, ib)` merge in
//! [`AvbdEngine::merge_discovered_pairs`] is shared by both paths.

use std::collections::BTreeSet;
use std::sync::Arc;

use glam::Vec3;

use ornis_physics_core::Shape;
use ornis_physics_gpu_avbd::GpuDiscoveredPair;
use ornis_physics_gpu_avbd::GpuExistingPair;
use ornis_physics_gpu_avbd::GpuPairBody;
use ornis_physics_gpu_avbd::GpuPairDiscovery;
use ornis_physics_gpu_avbd::GpuPairDiscoveryError;
use ornis_physics_gpu_avbd::GpuPairDiscoveryInput;

use crate::AvbdEngine;
use crate::Discovered;

#[path = "gpu_pairs/adaptive.rs"]
mod adaptive;
#[path = "gpu_pairs/calibrate.rs"]
mod calibrate;
#[path = "gpu_pairs/calibration.rs"]
mod calibration;
#[cfg(test)]
pub(crate) use adaptive::test_thresholds;
pub use calibrate::{measure_pair_discovery, pair_discovery_calibration_key};
pub use calibration::PAIR_DISCOVERY_CALIBRATION_VERSION;

pub use adaptive::{GpuPairDiscoveryMode, GpuPairDiscoveryStats, PairDiscoveryChoice};

/// State of the opt-in device pair generator, kept out of the engine's
/// simulation fields.
#[derive(Clone, Debug, Default)]
pub(super) struct GpuPairState {
    solver: Option<Arc<GpuPairDiscovery>>,
    stats: GpuPairDiscoveryStats,
    adaptive: adaptive::AdaptiveState,
}

impl GpuPairState {
    fn attach(
        &mut self,
        solver: Option<Arc<GpuPairDiscovery>>,
        mode: Option<GpuPairDiscoveryMode>,
    ) {
        self.adaptive.disconnect();
        if let Some(solver) = &solver {
            self.adaptive.mode = mode.unwrap_or_default();
            if self.adaptive.mode == GpuPairDiscoveryMode::Auto {
                let manager = calibration_manager();
                let benchmark = Arc::new(calibration::PairBenchmark::new(solver.clone()));
                let device = solver.device_and_queue().0;
                let subsystem = manager.register(
                    benchmark,
                    ornis_wgpu_backend::calibration::CalibrationAdapter::from_device(&device),
                );
                self.adaptive.connect(
                    subsystem,
                    ornis_wgpu_backend::calibration::GpuCapabilities::from_device(&device),
                );
            }
        }
        self.adaptive.clear_history();
        self.solver = solver;
    }

    #[cfg(test)]
    pub(crate) fn inject_test_calibration(&mut self, use_device: bool) {
        use ornis_wgpu_backend::calibration::{
            Calibration, CalibrationAdapter, CalibrationBand, CalibrationKey, CalibrationSample,
            ClassCalibration,
        };
        let band = use_device.then_some(CalibrationBand {
            to_cpu: 1_392,
            to_gpu: 1_938,
        });
        let samples = |density: u64| {
            vec![CalibrationSample {
                size: 1_000,
                workload: 1_000 * density / 100,
                items: 1_000,
                cpu_ns: 1.0,
                gpu_ns: 1.0,
                ..Default::default()
            }]
        };
        let classes = [
            ("spheres", 270),
            ("mixed", 418),
            ("sparse", 100),
            ("sparse_mixed", 100),
        ]
        .into_iter()
        .map(|(name, density)| {
            let class_band = if name.starts_with("sparse") {
                None
            } else {
                band
            };
            (
                name.to_owned(),
                ClassCalibration {
                    samples: samples(density),
                    band: class_band,
                    ..Default::default()
                },
            )
        })
        .collect();
        self.adaptive.injected = Some(Arc::new(Calibration {
            key: CalibrationKey {
                subsystem: "test".to_owned(),
                version: 1,
                adapter: CalibrationAdapter::default(),
                cpu: "test".to_owned(),
                logical_cpus: 1,
                rayon_threads: 1,
                debug_build: true,
                build_profile: String::new(),
            },
            classes,
            metadata: Default::default(),
        }));
    }

    fn record_adaptive(&mut self, pairs: usize, bodies: usize) {
        self.adaptive.observe(pairs, bodies);
        self.stats.last_adaptive_pairs = pairs as u64;
    }

    fn record_choice(&mut self, choice: PairDiscoveryChoice) {
        let previous = self.stats.last_choice;
        self.stats.last_choice = choice;
        let had_previous = !matches!(
            previous,
            PairDiscoveryChoice::DetachedCpu | PairDiscoveryChoice::Device
        );
        if self.adaptive.mode == GpuPairDiscoveryMode::Auto
            && had_previous
            && previous.is_device() != choice.is_device()
        {
            self.stats.adaptive_switches += 1;
        }
    }
}

/// Why device pair discovery declined a step and used the CPU reference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuPairFallbackReason {
    /// A body position, orientation, velocity or shape parameter is non-finite.
    ///
    /// The CPU exhaustive O(n²) fallback is counted separately in
    /// [`AvbdEngine::cpu_exhaustive_broadphase_steps`].
    NonFinitePosition,
    /// A shape has no exact device narrowphase (only `Sphere` and `Box`).
    UnsupportedShape,
    /// Body count or existing-pair table exceeds the device ABI/capacity.
    CapacityExceeded,
    /// A grid, candidate or discovery buffer overflowed.
    Overflow,
    /// Device command encoding, submission or readback failed.
    Dispatch,
    /// No device capabilities are available.
    NoAdapter,
    /// The device does not provide enough storage buffers or buffer size.
    StorageLimits,
}

impl GpuPairFallbackReason {
    fn from_error(error: &GpuPairDiscoveryError) -> Self {
        match error {
            GpuPairDiscoveryError::Overflow { .. } => Self::Overflow,
            GpuPairDiscoveryError::Capacity { .. } => Self::CapacityExceeded,
            GpuPairDiscoveryError::Dispatch(_) => Self::Dispatch,
        }
    }
}

#[cfg(test)]
static TEST_CALIBRATION: std::sync::OnceLock<ornis_wgpu_backend::calibration::CalibrationManager> =
    std::sync::OnceLock::new();

fn calibration_manager() -> ornis_wgpu_backend::calibration::CalibrationManager {
    #[cfg(test)]
    use ornis_wgpu_backend::calibration::CalibrationManager;
    #[cfg(test)]
    use ornis_wgpu_backend::calibration::cache::CalibrationCache;
    #[cfg(test)]
    {
        if std::env::var_os("ORNIS_PROFILER_CONFIG").is_none() {
            return TEST_CALIBRATION
                .get_or_init(|| {
                    let path = std::env::temp_dir()
                        .join(format!("ornis-physics-calibration-{}", std::process::id()))
                        .join("profiler_config.json");
                    let _ = std::fs::remove_file(&path);
                    let manager = CalibrationManager::new(CalibrationCache::new(path));
                    manager.set_load_source(std::sync::Arc::new(
                        ornis_wgpu_backend::calibration::UnknownLoad,
                    ));
                    manager
                })
                .clone();
        }
    }
    ornis_wgpu_backend::calibration::global_calibration_manager()
}

#[cfg(test)]
pub(crate) fn calibration_cache_path() -> std::path::PathBuf {
    calibration_manager().cache().path().to_path_buf()
}

#[cfg(test)]
pub(crate) fn allow_test_calibration() {
    calibration_manager().allow_calibration();
}

#[cfg(test)]
pub(crate) fn disallow_test_calibration() {
    calibration_manager().disallow_calibration();
}

#[cfg(test)]
pub(crate) fn calibration_prepare_count() -> usize {
    calibration::prepare_count()
}

#[cfg(test)]
pub(crate) fn reset_calibration_prepare_count() {
    calibration::reset_prepare_count();
}

#[cfg(test)]
pub(crate) fn recalibrate_for_benchmark(engine: &AvbdEngine) {
    if let Some(subsystem) = &engine.gpu_pair_state.adaptive.calibration {
        subsystem.recalibrate(rayon::current_num_threads());
    }
}

impl AvbdEngine {
    /// Attach (`Some`) or detach (`None`) the opt-in device pair generator.
    ///
    /// Supported scenes (finite poses and `Sphere`/`Box` shapes) generate
    /// broadphase candidates, narrowphase witnesses and contact manifolds on
    /// the device in one submission. The discovered records are read back once
    /// and sorted into canonical `(ia, ib)` order on the host, then fed to the
    /// same ordered merge as the CPU reference. Unsupported scenes
    /// and capacity overflows are never silently degraded: they increment
    /// [`GpuPairDiscoveryStats::fallback_steps`], record
    /// [`GpuPairDiscoveryStats::last_fallback_reason`], and run the CPU reference.
    ///
    /// **Default stays off.** The device generator is independent of
    /// [`Self::set_gpu_multi_solver`] and can be attached to either a CPU or
    /// device solver step.
    #[cfg(feature = "gpu")]
    // qual:api
    pub fn set_gpu_pair_discovery(&mut self, solver: Option<Arc<GpuPairDiscovery>>) {
        self.gpu_pair_state.attach(solver, None);
    }

    /// Attach a device pair generator in adaptive mode: sparse or small
    /// scenes run CPU sweep-and-prune, dense scenes with enough discovered
    /// pairs run on the device. If the engine already has contacts and a ready
    /// calibration selects the device for them, the first pass runs on the
    /// device. Otherwise the first pass runs on the CPU and records the
    /// discovered pair count. Later passes decide from the previous pass,
    /// with hysteresis between the two paths.
    ///
    /// Thresholds are measured on this device by running real CPU and GPU
    /// pair discovery on synthetic scenes. Separate thresholds are stored for
    /// dense spheres, dense mixed scenes, sparse spheres and sparse mixed
    /// scenes, and for every exact rayon thread count. Results are cached in
    /// the user's `profiler_config.json`.
    ///
    /// Hardware adapters and software adapters (including lavapipe), as well
    /// as adapters reported as `wgpu::DeviceType::Other`, are all calibrated
    /// by the same procedure; no adapter type has built-in thresholds.
    ///
    /// Loading the cache and calibration run in the background. Until a
    /// calibration for the current configuration is ready, and whenever
    /// calibration fails, adaptive mode runs on CPU. A previously unseen
    /// thread count starts its own calibration.
    ///
    /// Before using the device, the engine checks the adapter, storage-buffer
    /// limits, dispatcher capacity and scene support. If the device is
    /// unavailable or declines a pass, CPU runs that pass, hysteresis is
    /// reset, and the next adaptive pass also runs on CPU.
    #[cfg(feature = "gpu")]
    pub fn set_adaptive_gpu_pair_discovery(&mut self, solver: Arc<GpuPairDiscovery>) {
        self.gpu_pair_state
            .attach(Some(solver), Some(GpuPairDiscoveryMode::Auto));
    }

    /// Change how the attached device pair generator chooses its path.
    /// Manual CPU and manual GPU modes do not start calibration.
    /// Returns false and changes nothing if no device generator is attached.
    // qual:api
    pub fn set_gpu_pair_discovery_mode(&mut self, mode: GpuPairDiscoveryMode) -> bool {
        let Some(solver) = self.gpu_pair_state.solver.clone() else {
            return false;
        };
        self.gpu_pair_state.attach(Some(solver), Some(mode));
        true
    }

    /// Calibration handle for the current rayon thread count, or None when
    /// adaptive calibration is not connected. Waiting on the handle is
    /// intended only for command-line tools and tests.
    // qual:api
    pub fn gpu_pair_calibration_handle(
        &self,
    ) -> Option<ornis_wgpu_backend::calibration::CalibrationHandle> {
        self.gpu_pair_state
            .adaptive
            .request_calibration(rayon::current_num_threads())
    }

    fn adaptive_requirements(&self) -> ornis_wgpu_backend::calibration::GpuRequirements {
        let Some(solver) = self.gpu_pair_state.solver.as_ref() else {
            return ornis_wgpu_backend::calibration::GpuRequirements::default();
        };
        // Upper bound: staging removes duplicate pin edges between the same
        // bodies. Without duplicates this is the exact number of edges.
        let pin_count = self.gpu_pin_joints().count();
        let (storage_buffers, max_buffer_bytes) = solver.storage_requirements_for_pins(pin_count);
        ornis_wgpu_backend::calibration::GpuRequirements {
            storage_buffers,
            max_buffer_bytes,
            scene_supported: self.bodies.len() <= solver.max_bodies() as usize
                && self.gpu_pair_scene_supported().is_ok(),
        }
    }

    fn gpu_pin_joints(&self) -> impl Iterator<Item = &crate::AvbdJoint> {
        self.joints.iter().filter(|j| {
            matches!(
                j.kind,
                crate::AvbdJointKind::Ball
                    | crate::AvbdJointKind::Revolute
                    | crate::AvbdJointKind::Prismatic
                    | crate::AvbdJointKind::Distance
                    | crate::AvbdJointKind::Rope
                    | crate::AvbdJointKind::Spring
                    | crate::AvbdJointKind::Wheel
                    | crate::AvbdJointKind::Motor
            )
        })
    }

    /// Diagnostics of device and adaptive pair discovery: pass counters,
    /// fallback reason and the path chosen by the last pass.
    #[cfg(feature = "gpu")]
    // qual:api
    pub fn gpu_pair_stats(&self) -> GpuPairDiscoveryStats {
        self.gpu_pair_state.stats
    }

    /// Steps where the CPU broadphase had to use the exhaustive O(n²) scan
    /// because a body coordinate was non-finite.
    ///
    /// This counter is always available (even without the `gpu` feature) so
    /// the pathological fallback is never silent.
    // qual:api
    pub fn cpu_exhaustive_broadphase_steps(&self) -> u64 {
        self.cpu_exhaustive_broadphase_steps
    }

    /// Whether the current scene can be staged for device pair discovery.
    #[cfg(feature = "gpu")]
    pub fn gpu_pair_scene_supported(&self) -> Result<(), GpuPairFallbackReason> {
        for body in &self.bodies {
            if !body.position.is_finite()
                || !body.velocity.is_finite()
                || !body.orientation.to_array().iter().all(|v| v.is_finite())
            {
                return Err(GpuPairFallbackReason::NonFinitePosition);
            }
            match &body.shape {
                Shape::Sphere { radius } if radius.is_finite() && *radius > 0.0 => {}
                Shape::Box { half_extents } if half_extents.is_finite() => {}
                Shape::Sphere { .. } | Shape::Box { .. } => {
                    return Err(GpuPairFallbackReason::NonFinitePosition);
                }
                _ => return Err(GpuPairFallbackReason::UnsupportedShape),
            }
            if !body.friction.is_finite() || !body.friction_transverse.is_finite() {
                return Err(GpuPairFallbackReason::NonFinitePosition);
            }
        }
        if self.bodies.len() > ornis_gpu_avbd::broadphase::MAX_BODIES as usize {
            return Err(GpuPairFallbackReason::CapacityExceeded);
        }
        Ok(())
    }

    /// Stage one body for the device narrowphase.
    #[cfg(feature = "gpu")]
    fn gpu_pair_body(&self, index: usize) -> Option<GpuPairBody> {
        let body = &self.bodies[index];
        let (shape_kind, shape_param, bound_radius) = match &body.shape {
            Shape::Sphere { radius } => (0u32, Vec3::new(*radius, 0.0, 0.0), *radius),
            Shape::Box { half_extents } => (1u32, *half_extents, half_extents.length()),
            _ => return None,
        };
        Some(GpuPairBody {
            position: body.position,
            bound_radius,
            orientation: body.orientation.to_array(),
            velocity: body.velocity,
            shape_kind,
            shape_param,
            collision_layer: body.collision_layer,
            collision_mask: body.collision_mask,
            is_trigger: body.is_trigger,
            is_asleep: self.asleep.get(index).copied().unwrap_or(false),
            friction: body.friction,
            friction_transverse: body.friction_transverse,
            has_friction_dir: body.friction_dir.is_some(),
        })
    }

    /// Generate pairs on the device or, in adaptive mode, choose the path
    /// from the previous pass; fall back to the CPU reference with observable
    /// diagnostics. Returns the trigger overlaps for this step.
    #[cfg(feature = "gpu")]
    pub(super) fn generate_pairs_gpu_or_cpu(&mut self) -> BTreeSet<(usize, usize)> {
        let Some(solver) = self.gpu_pair_state.solver.as_ref() else {
            return self.generate_pairs();
        };
        if self.gpu_pair_state.adaptive.mode != GpuPairDiscoveryMode::Device {
            let choice = self
                .gpu_pair_state
                .adaptive
                .choose(&self.bodies, self.pairs.len());
            if choice.is_device() {
                let requirements = self.adaptive_requirements();
                if let Err(unavailable) = self
                    .gpu_pair_state
                    .adaptive
                    .check_capabilities(requirements)
                {
                    return self.run_unavailable_cpu(unavailable);
                }
            }
            return self.run_monitored_pass(choice);
        }
        let solver = solver.clone();
        self.run_device_pair_discovery(&solver, PairDiscoveryChoice::Device)
    }

    fn run_adaptive_choice(&mut self, choice: PairDiscoveryChoice) -> BTreeSet<(usize, usize)> {
        if choice.is_device() {
            // run_adaptive_choice is reached for GPU only after the capability
            // check, which already validated the current scene.
            let result = self.gpu_pair_stage_input().and_then(|input| {
                let solver = self
                    .gpu_pair_state
                    .solver
                    .as_ref()
                    .ok_or(GpuPairFallbackReason::NoAdapter)?;
                solver
                    .discover(&input)
                    .map_err(|error| GpuPairFallbackReason::from_error(&error))
            });
            return match result {
                Ok(output) => self.commit_gpu_pair_output(output, choice),
                Err(reason) => self.fallback_gpu_pairs_to_cpu(reason),
            };
        }
        self.gpu_pair_state.stats.last_fallback_reason = None;
        self.gpu_pair_state.stats.adaptive_cpu_steps += 1;
        self.gpu_pair_state.record_choice(choice);
        self.generate_cpu_pairs_recording()
    }

    fn run_monitored_pass(&mut self, choice: PairDiscoveryChoice) -> BTreeSet<(usize, usize)> {
        let start = std::time::Instant::now();
        let result = self.run_adaptive_choice(choice);
        const NANOS_PER_SECOND: f64 = 1_000_000_000.0;
        let ns = start.elapsed().as_secs_f64() * NANOS_PER_SECOND;
        let success = self.gpu_pair_state.stats.last_choice != PairDiscoveryChoice::FallbackCpu;
        self.gpu_pair_state
            .adaptive
            .finish_monitoring(choice.is_device(), ns, success);
        result
    }

    fn run_unavailable_cpu(
        &mut self,
        unavailable: ornis_wgpu_backend::calibration::GpuUnavailable,
    ) -> BTreeSet<(usize, usize)> {
        use ornis_wgpu_backend::calibration::GpuUnavailable;
        let reason = match unavailable {
            GpuUnavailable::NoAdapter => GpuPairFallbackReason::NoAdapter,
            GpuUnavailable::StorageLimits => GpuPairFallbackReason::StorageLimits,
            GpuUnavailable::UnsupportedScene => self
                .gpu_pair_scene_supported()
                .err()
                .unwrap_or(GpuPairFallbackReason::CapacityExceeded),
        };
        let state = &mut self.gpu_pair_state;
        state.stats.last_fallback_reason = Some(reason);
        state.stats.unavailable_steps += 1;
        state.stats.adaptive_cpu_steps += 1;
        state.record_choice(PairDiscoveryChoice::UnavailableCpu);
        self.generate_cpu_pairs_recording()
    }

    fn generate_cpu_pairs_recording(&mut self) -> BTreeSet<(usize, usize)> {
        let (triggers, discovered) = self.generate_pairs_counted();
        if self.gpu_pair_state.adaptive.mode == GpuPairDiscoveryMode::Auto {
            self.gpu_pair_state
                .record_adaptive(discovered, self.bodies.len());
        }
        triggers
    }

    fn run_device_pair_discovery(
        &mut self,
        solver: &GpuPairDiscovery,
        choice: PairDiscoveryChoice,
    ) -> BTreeSet<(usize, usize)> {
        match self.try_discover_pairs_on_device(solver) {
            Ok(output) => self.commit_gpu_pair_output(output, choice),
            Err(reason) => self.fallback_gpu_pairs_to_cpu(reason),
        }
    }

    #[cfg(feature = "gpu")]
    fn try_discover_pairs_on_device(
        &self,
        solver: &GpuPairDiscovery,
    ) -> Result<ornis_physics_gpu_avbd::GpuPairDiscoveryOutput, GpuPairFallbackReason> {
        self.gpu_pair_scene_supported()?;
        let input = self.gpu_pair_stage_input()?;
        solver
            .discover(&input)
            .map_err(|error| GpuPairFallbackReason::from_error(&error))
    }

    #[cfg(feature = "gpu")]
    fn commit_gpu_pair_output(
        &mut self,
        output: ornis_physics_gpu_avbd::GpuPairDiscoveryOutput,
        choice: PairDiscoveryChoice,
    ) -> BTreeSet<(usize, usize)> {
        let state = &mut self.gpu_pair_state;
        state.stats.last_fallback_reason = None;
        state.stats.device_steps += 1;
        state.stats.last_candidates = output.candidates as u64;
        state.stats.last_discovered = output.pairs.len() as u64;
        state.record_choice(choice);
        if state.adaptive.mode == GpuPairDiscoveryMode::Auto {
            state.record_adaptive(output.pairs.len(), self.bodies.len());
        }
        self.merge_gpu_discoveries(output.pairs)
    }

    #[cfg(feature = "gpu")]
    pub(crate) fn fallback_gpu_pairs_to_cpu(
        &mut self,
        reason: GpuPairFallbackReason,
    ) -> BTreeSet<(usize, usize)> {
        let state = &mut self.gpu_pair_state;
        state.stats.last_fallback_reason = Some(reason);
        state.stats.fallback_steps += 1;
        state.adaptive.reset_after_fallback();
        state.record_choice(PairDiscoveryChoice::FallbackCpu);
        self.generate_cpu_pairs_recording()
    }

    /// Pack body, pin-joint and existing-pair records for one device pass.
    #[cfg(feature = "gpu")]
    pub(super) fn gpu_pair_stage_input(
        &self,
    ) -> Result<GpuPairDiscoveryInput, GpuPairFallbackReason> {
        let bodies = (0..self.bodies.len())
            .map(|index| {
                self.gpu_pair_body(index)
                    .ok_or(GpuPairFallbackReason::UnsupportedShape)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut pin_edges: Vec<(u32, u32)> = self
            .gpu_pin_joints()
            .map(|j| (j.a.min(j.b) as u32, j.a.max(j.b) as u32))
            .collect();
        pin_edges.sort_unstable();
        pin_edges.dedup();
        let existing = self
            .pairs
            .iter()
            .map(|pair| GpuExistingPair {
                a: pair.a as u32,
                b: pair.b as u32,
                normal: pair.n,
            })
            .collect();
        Ok(GpuPairDiscoveryInput {
            bodies,
            pin_edges,
            existing,
        })
    }

    /// Feed the device discoveries into the shared merge.
    ///
    /// Contract: `records` must already be in canonical `(ia, ib)` order,
    /// strictly ascending with no duplicates, as guaranteed by
    /// `GpuPairDiscovery::discover` (see `GpuPairDiscoveryOutput::pairs`).
    /// The CPU path sorts its discoveries by `(ia, ib)` before the same merge,
    /// and new pairs are appended to `self.pairs` in discovery order, so an
    /// unordered input would change the stored pair order and break
    /// CPU/GPU determinism. The merge does not sort again; the contract is
    /// checked with a `debug_assert`.
    #[cfg(feature = "gpu")]
    fn merge_gpu_discoveries(
        &mut self,
        records: Vec<GpuDiscoveredPair>,
    ) -> BTreeSet<(usize, usize)> {
        debug_assert!(
            records
                .windows(2)
                .all(|w| (w[0].ia, w[0].ib) < (w[1].ia, w[1].ib)),
            "device discoveries must arrive in strictly ascending canonical (ia, ib) order"
        );
        let discovered: Vec<Discovered> = records
            .into_iter()
            .map(|record| Discovered {
                ia: record.ia as usize,
                ib: record.ib as usize,
                trigger: record.trigger,
                exists: record.exists,
                normal: record.normal,
                mu: [record.mu1, record.mu2],
                signed: record.signed,
                fresh: record.points.as_slice().to_vec(),
                wake_vote: record.wake_vote,
            })
            .collect();
        let pair_index = self.pair_index();
        self.merge_discovered_pairs(discovered, &pair_index)
    }
}

#[cfg(test)]
mod fallback_reason_tests {
    use super::*;

    #[test]
    fn discovery_errors_map_to_distinct_fallback_reasons() {
        assert_eq!(
            GpuPairFallbackReason::from_error(&GpuPairDiscoveryError::Overflow {
                candidates: 1,
                discovered: 2,
                capacity: 1,
            }),
            GpuPairFallbackReason::Overflow
        );
        assert_eq!(
            GpuPairFallbackReason::from_error(&GpuPairDiscoveryError::Capacity {
                resource: "test",
                needed: 2,
                capacity: 1,
            }),
            GpuPairFallbackReason::CapacityExceeded
        );
    }
}
