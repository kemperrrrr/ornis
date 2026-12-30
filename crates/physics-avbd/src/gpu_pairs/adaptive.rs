//! Adaptive choice between CPU sweep-and-prune and device pair discovery.
//!
//! Thresholds come from the A/B benchmark on dense spheres, dense mixed and
//! sparse chains (1 000 / 4 096 / 10 648 bodies), on lavapipe and on Apple M1.
//! The common signal is the number of discovered pairs of the previous pass:
//! both paths discover the same pairs, whereas their candidate counts differ
//! because CPU sweep-and-prune and the device 3D grid enumerate candidates
//! differently. Each hysteresis band splits the logarithmic gap between two
//! measured scenes into three equal parts.

use crate::gpu_pairs::GpuPairFallbackReason;

/// How an attached device pair generator chooses its execution path.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GpuPairDiscoveryMode {
    /// Always try the attached device generator.
    #[default]
    Device,
    /// Use CPU sweep-and-prune for sparse scenes and the device when the
    /// previous pass shows enough dense work to pay for it.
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
    /// Adaptive mode: scenes containing boxes stay on CPU with a software
    /// adapter, where CPU won every measured mixed scene.
    SoftwareMixedCpu,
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

/// Sparse chains have about one discovered pair per body; dense lattices
/// 2.7 or more. Values are hundredths of a pair per body.
const DENSITY_TO_GPU: u64 = 194;
const DENSITY_TO_CPU: u64 = 139;
const DENSITY_SCALE: u64 = 100;

/// Enter/leave thresholds on discovered pairs.
#[derive(Clone, Copy, Debug)]
pub(super) struct PairThresholds {
    pub(super) to_gpu: u64,
    pub(super) to_cpu: u64,
}

/// Hardware adapter (Apple M1): all-sphere scenes already favour the device
/// at 1 000 bodies (2 700 pairs). The lower anchor is 999 pairs, the measured
/// 1 000-body chain.
const HARDWARE_SPHERES: PairThresholds = PairThresholds {
    to_gpu: 1_938,
    to_cpu: 1_392,
};
/// Hardware adapter (Apple M1): mixed scenes favour CPU at 4 176 pairs and
/// the device at 18 148 pairs.
const HARDWARE_MIXED: PairThresholds = PairThresholds {
    to_gpu: 11_121,
    to_cpu: 6_815,
};
/// Software adapter (lavapipe): all-sphere scenes favour CPU at 2 700 pairs
/// and the device at 11 520 pairs.
const SOFTWARE_SPHERES: PairThresholds = PairThresholds {
    to_gpu: 7_103,
    to_cpu: 4_379,
};

/// Previous-pass observation and hysteresis state.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct AdaptiveState {
    pub(super) mode: GpuPairDiscoveryMode,
    pub(super) software: bool,
    previous: Option<(u64, u64)>,
    on_device: bool,
}

fn thresholds(software: bool, mixed: bool) -> Option<PairThresholds> {
    match (software, mixed) {
        (true, true) => None,
        (true, false) => Some(SOFTWARE_SPHERES),
        (false, true) => Some(HARDWARE_MIXED),
        (false, false) => Some(HARDWARE_SPHERES),
    }
}

impl AdaptiveState {
    pub(super) fn choose(&mut self, boxes: impl FnOnce() -> bool) -> PairDiscoveryChoice {
        let Some((pairs, bodies)) = self.previous else {
            self.on_device = false;
            return PairDiscoveryChoice::InitialCpu;
        };
        let (next, choice) = match thresholds(self.software, boxes()) {
            None => (false, PairDiscoveryChoice::SoftwareMixedCpu),
            Some(t) => decide(pairs, bodies, self.on_device, t),
        };
        self.on_device = next;
        choice
    }

    pub(super) fn observe(&mut self, pairs: usize, bodies: usize) {
        self.previous = Some((pairs as u64, bodies as u64));
    }

    pub(super) fn clear_history(&mut self) {
        self.previous = None;
        self.on_device = false;
    }
}

fn decide(
    pairs: u64,
    bodies: u64,
    on_device: bool,
    t: PairThresholds,
) -> (bool, PairDiscoveryChoice) {
    let scaled = pairs.saturating_mul(DENSITY_SCALE);
    let bodies = bodies.max(1);
    let dense_enter = scaled >= bodies.saturating_mul(DENSITY_TO_GPU);
    let dense_keep = scaled >= bodies.saturating_mul(DENSITY_TO_CPU);
    if dense_enter && pairs >= t.to_gpu {
        (true, PairDiscoveryChoice::DenseDevice)
    } else if on_device && dense_keep && pairs >= t.to_cpu {
        (true, PairDiscoveryChoice::HysteresisDevice)
    } else if !dense_keep {
        (false, PairDiscoveryChoice::SparseCpu)
    } else if pairs < t.to_cpu {
        (false, PairDiscoveryChoice::SmallCpu)
    } else {
        (false, PairDiscoveryChoice::HysteresisCpu)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hysteresis_boundaries_hold_previous_path() {
        for software in [false, true] {
            for mixed in [false, true] {
                let Some(t) = thresholds(software, mixed) else {
                    continue;
                };
                let mut state = AdaptiveState {
                    software,
                    mode: GpuPairDiscoveryMode::Auto,
                    ..AdaptiveState::default()
                };
                assert_eq!(state.choose(|| mixed), PairDiscoveryChoice::InitialCpu);
                let bodies = 500;

                state.observe((t.to_gpu - 1) as usize, bodies);
                assert_eq!(state.choose(|| mixed), PairDiscoveryChoice::HysteresisCpu);
                state.observe(t.to_gpu as usize, bodies);
                assert_eq!(state.choose(|| mixed), PairDiscoveryChoice::DenseDevice);
                state.observe((t.to_gpu - 1) as usize, bodies);
                assert_eq!(
                    state.choose(|| mixed),
                    PairDiscoveryChoice::HysteresisDevice
                );
                state.observe(t.to_cpu as usize, bodies);
                assert_eq!(
                    state.choose(|| mixed),
                    PairDiscoveryChoice::HysteresisDevice
                );
                state.observe((t.to_cpu - 1) as usize, bodies);
                assert_eq!(state.choose(|| mixed), PairDiscoveryChoice::SmallCpu);
                state.observe(t.to_cpu as usize, bodies);
                assert_eq!(state.choose(|| mixed), PairDiscoveryChoice::HysteresisCpu);
            }
        }
    }

    #[test]
    fn measured_scenes_select_the_faster_path() {
        // (bodies, discovered pairs, mixed, GPU faster on M1, GPU faster on lavapipe)
        let scenes: [(usize, usize, bool, bool, bool); 9] = [
            (1_000, 2_700, false, true, false),
            (1_000, 4_176, true, false, false),
            (1_000, 999, false, false, false),
            (4_096, 11_520, false, true, true),
            (4_096, 18_148, true, true, false),
            (4_096, 4_095, false, false, false),
            (10_648, 30_492, false, true, true),
            (10_648, 48_523, true, true, false),
            (10_648, 10_647, false, false, false),
        ];
        for (bodies, pairs, mixed, m1, lavapipe) in scenes {
            for software in [false, true] {
                for was_device in [false, true] {
                    let mut state = AdaptiveState {
                        mode: GpuPairDiscoveryMode::Auto,
                        software,
                        previous: Some((pairs as u64, bodies as u64)),
                        on_device: was_device,
                    };
                    let expected = if software { lavapipe } else { m1 };
                    assert_eq!(
                        state.choose(|| mixed).is_device(),
                        expected,
                        "bodies {bodies}, pairs {pairs}, mixed {mixed}, software {software}"
                    );
                }
            }
        }
    }
}
