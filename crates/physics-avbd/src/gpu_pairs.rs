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
#[cfg(test)]
pub(crate) use adaptive::test_thresholds;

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
        if let Some(solver) = &solver {
            self.adaptive.software = solver.software_adapter();
            self.adaptive.mode = mode.unwrap_or_default();
        }
        self.adaptive.clear_history();
        self.solver = solver;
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
    /// pairs run on the device. The first pass runs on the CPU and records
    /// the discovered pair count; later passes decide from the previous
    /// pass, with hysteresis between the two paths.
    #[cfg(feature = "gpu")]
    // qual:api
    pub fn set_adaptive_gpu_pair_discovery(&mut self, solver: Arc<GpuPairDiscovery>) {
        self.gpu_pair_state
            .attach(Some(solver), Some(GpuPairDiscoveryMode::Auto));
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
        let Some(solver) = self.gpu_pair_state.solver.clone() else {
            return self.generate_pairs();
        };
        if self.gpu_pair_state.adaptive.mode == GpuPairDiscoveryMode::Auto {
            let bodies = &self.bodies;
            let choice = self.gpu_pair_state.adaptive.choose(|| {
                bodies
                    .iter()
                    .any(|b| !matches!(b.shape, Shape::Sphere { .. }))
            });
            if choice.is_device() {
                return self.run_device_pair_discovery(&solver, choice);
            }
            self.gpu_pair_state.stats.last_fallback_reason = None;
            self.gpu_pair_state.stats.adaptive_cpu_steps += 1;
            self.gpu_pair_state.record_choice(choice);
            return self.generate_cpu_pairs_recording();
        }
        self.run_device_pair_discovery(&solver, PairDiscoveryChoice::Device)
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
    fn fallback_gpu_pairs_to_cpu(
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
            .joints
            .iter()
            .filter(|j| {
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
