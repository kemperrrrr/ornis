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
    /// adapter, where CPU won every measured mixed scene for this thread count.
    SoftwareMixedCpu,
    /// Adaptive mode: sphere scenes stay on CPU with a software adapter,
    /// where CPU won every measured sphere scene for this thread count.
    SoftwareCpu,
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

const fn band(to_cpu: u64, to_gpu: u64) -> PairThresholds {
    PairThresholds { to_gpu, to_cpu }
}

// Hardware adapter (Apple M1), 4 and 8 rayon threads.
/// Spheres: CPU at 2 700 pairs, device at 11 520 pairs.
const HARDWARE_SPHERES: PairThresholds = band(4_379, 7_103);
/// Mixed: CPU at 4 176 pairs, device at 18 148 pairs.
const HARDWARE_MIXED: PairThresholds = band(6_815, 11_121);
// One rayon thread: every dense scene favours the device. The lower anchor
// is 999 pairs, the measured 1 000-body chain.
const SINGLE_SPHERES: PairThresholds = band(1_392, 1_938);
const SINGLE_MIXED: PairThresholds = band(1_609, 2_592);
/// Software adapter (lavapipe), 2–5 threads: CPU at 11 520 pairs, device at
/// 30 492 pairs. With more threads every measured lavapipe scene favours CPU.
const SOFTWARE_MEDIUM_SPHERES: PairThresholds = band(15_935, 22_043);

/// Previous-pass observation and hysteresis state.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct AdaptiveState {
    pub(super) mode: GpuPairDiscoveryMode,
    pub(super) software: bool,
    previous: Option<(u64, u64)>,
    on_device: bool,
}

const SINGLE_THREAD: usize = 1;
const MEDIUM_THREADS: usize = 4;
const MANY_THREADS: usize = 8;
/// Largest pool size closer to 4 than to 8 on a logarithmic scale.
const MEDIUM_THREADS_LIMIT: usize = 5;

/// Nearest calibrated rayon pool size (1, 4 or 8) on a logarithmic scale.
/// 2 is equidistant from 1 and 4 and uses the parallel profile.
const fn calibrated_threads(threads: usize) -> usize {
    if threads <= SINGLE_THREAD {
        SINGLE_THREAD
    } else if threads <= MEDIUM_THREADS_LIMIT {
        MEDIUM_THREADS
    } else {
        MANY_THREADS
    }
}

pub(crate) fn thresholds(software: bool, mixed: bool, threads: usize) -> Option<PairThresholds> {
    match (software, mixed, calibrated_threads(threads)) {
        (_, false, 1) => Some(SINGLE_SPHERES),
        (_, true, 1) => Some(SINGLE_MIXED),
        (false, false, _) => Some(HARDWARE_SPHERES),
        (false, true, _) => Some(HARDWARE_MIXED),
        (true, false, MEDIUM_THREADS) => Some(SOFTWARE_MEDIUM_SPHERES),
        (true, _, _) => None,
    }
}

impl AdaptiveState {
    pub(super) fn choose(&mut self, boxes: impl FnOnce() -> bool) -> PairDiscoveryChoice {
        let Some((pairs, bodies)) = self.previous else {
            self.on_device = false;
            return PairDiscoveryChoice::InitialCpu;
        };
        let mixed = boxes();
        let threads = rayon::current_num_threads();
        let (next, choice) = match thresholds(self.software, mixed, threads) {
            None if pairs.saturating_mul(DENSITY_SCALE)
                < bodies.max(1).saturating_mul(DENSITY_TO_CPU) =>
            {
                (false, PairDiscoveryChoice::SparseCpu)
            }
            None if mixed => (false, PairDiscoveryChoice::SoftwareMixedCpu),
            None => (false, PairDiscoveryChoice::SoftwareCpu),
            Some(t) => decide(pairs, bodies, self.on_device, t),
        };
        self.on_device = next;
        choice
    }

    /// The device declined the pass: forget the sticky device state. The next
    /// pass keeps the recorded pair count and returns to the device only when
    /// both upper thresholds are reached.
    pub(super) fn reset_after_fallback(&mut self) {
        self.on_device = false;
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
pub(crate) fn test_thresholds(software: bool) -> Option<(usize, usize)> {
    thresholds(software, false, rayon::current_num_threads())
        .map(|t| (t.to_cpu as usize, t.to_gpu as usize))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hysteresis_boundaries_hold_previous_path() {
        for software in [false, true] {
            for threads in [1, 4, 8] {
                let pool = rayon::ThreadPoolBuilder::new()
                    .num_threads(threads)
                    .build()
                    .unwrap();
                pool.install(|| check_hysteresis(software, threads));
            }
        }
    }

    fn check_hysteresis(software: bool, threads: usize) {
        for mixed in [false, true] {
            let Some(t) = thresholds(software, mixed, threads) else {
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

    #[test]
    fn measured_scenes_select_the_faster_path() {
        let c = false;
        let g = true;
        // (bodies, discovered pairs, mixed)
        let scenes: [(usize, usize, bool); 9] = [
            (1_000, 2_700, false),
            (1_000, 4_176, true),
            (1_000, 999, false),
            (4_096, 11_520, false),
            (4_096, 18_148, true),
            (4_096, 4_095, false),
            (10_648, 30_492, false),
            (10_648, 48_523, true),
            (10_648, 10_647, false),
        ];
        // (software, rayon threads, GPU faster for each measured scene)
        let parallel_m1 = [c, c, c, g, g, c, g, g, c];
        let single = [g, g, c, g, g, c, g, g, c];
        let profiles: [(bool, usize, [bool; 9]); 6] = [
            (false, 1, single),
            (false, 4, parallel_m1),
            (false, 8, parallel_m1),
            (true, 1, single),
            (true, 4, [c, c, c, c, c, c, g, c, c]),
            (true, 8, [c; 9]),
        ];
        for (software, threads, expected) in profiles {
            let pool = rayon::ThreadPoolBuilder::new()
                .num_threads(threads)
                .build()
                .unwrap();
            pool.install(|| {
                for (index, &(bodies, pairs, mixed)) in scenes.iter().enumerate() {
                    for was_device in [false, true] {
                        let mut state = AdaptiveState {
                            mode: GpuPairDiscoveryMode::Auto,
                            software,
                            previous: Some((pairs as u64, bodies as u64)),
                            on_device: was_device,
                        };
                        assert_eq!(
                            state.choose(|| mixed).is_device(),
                            expected[index],
                            "software {software}, threads {threads}, bodies {bodies}, pairs {pairs}, mixed {mixed}"
                        );
                    }
                }
            });
        }
    }
}
