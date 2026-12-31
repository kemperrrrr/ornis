//! Passive monitoring of the execution path selected by calibration.
//!
//! Passes are never redirected to the alternative path. The monitor only
//! observes real passes: it compares the chosen path with a recent natural
//! observation of the other path at a similar workload, and it detects a
//! sustained deviation of the chosen path from the calibrated expectation.
//! Corrections are applied at most eight times per calibration, with at
//! least 256 passes between them.

/// Minimum number of passes between corrections.
const COOLDOWN: u32 = 256;
/// Consecutive losing comparisons required before a correction.
const LOSSES_TO_CORRECT: u32 = 3;
/// The other path must save at least this fraction of the current time.
const LOSS_MARGIN: f64 = 0.10;
/// Two passes are comparable if their workloads differ by no more than this.
const WORKLOAD_TOLERANCE: f64 = 0.20;
/// Natural observations further apart than this are not compared.
const RECENT_WINDOW: u64 = 8;
/// A chosen path slower than its prediction by this factor is a deviation.
const DEVIATION_FACTOR: f64 = 1.5;
/// Consecutive deviating passes required to request recalibration.
const DEVIATION_STREAK: u32 = 3;

/// Comparison recorded by the monitor.
#[derive(Clone, Copy, Debug)]
pub struct MonitorPass {
    /// Workload of the pass.
    pub workload: u64,
    /// Workload class.
    pub class: &'static str,
    /// Whether this pass used GPU.
    pub on_gpu: bool,
    /// Elapsed time in nanoseconds.
    pub ns: f64,
}

/// Request produced by a monitored pass.
#[derive(Clone, Debug, PartialEq)]
pub enum MonitorEvent {
    /// A sustained loss against a natural observation of the other path.
    Correction {
        /// Whether the other path (GPU) was faster.
        on_gpu: bool,
        /// Observed CPU time in nanoseconds.
        cpu_ns: f64,
        /// Observed GPU time in nanoseconds.
        gpu_ns: f64,
        /// Consecutive supporting comparisons (CPU, GPU) in nanoseconds.
        evidence: Vec<(f64, f64)>,
    },
    /// The chosen path deviated from its calibrated expectation for long
    /// enough to need a recalibration in the next allowed window.
    NeedsRecalibration,
}

#[derive(Clone, Copy, Debug)]
struct Observed {
    ns: f64,
    workload: u64,
    on_gpu: bool,
    class: &'static str,
}

/// Cheap passive detector of sustained losses and prediction drift.
#[derive(Clone, Copy, Debug, Default)]
pub struct CalibrationMonitor {
    context: Option<(&'static str, u64)>,
    recent: [Option<(u64, Observed)>; 2],
    sequence: u64,
    cooldown: u32,
    losses: u32,
    evidence: [(f64, f64); LOSSES_TO_CORRECT as usize],
    evidence_len: usize,
    deviation_streak: u32,
}

impl CalibrationMonitor {
    /// Follow the current scene. Changing the workload class or jumping far
    /// in workload drops comparisons from the previous context; a natural
    /// switch of path keeps them so the two paths can be compared.
    #[inline]
    // qual:api - public calibration API: hosts drive the window, load gate and stepped jobs
    pub fn track(&mut self, class: &'static str, workload: u64) {
        let changed = self.context.is_none_or(|(c, w)| {
            c != class
                || w.abs_diff(workload) as f64 > w.max(workload).max(1) as f64 * WORKLOAD_TOLERANCE
        });
        if changed {
            self.context = Some((class, workload));
            self.recent = [None, None];
            self.losses = 0;
            self.evidence_len = 0;
            self.deviation_streak = 0;
        }
    }

    /// Record a real pass. Returns a request when the observations show a
    /// sustained loss or a sustained deviation from the prediction.
    // qual:api - public calibration API: hosts drive the window, load gate and stepped jobs
    pub fn record(
        &mut self,
        pass: MonitorPass,
        calibration: Option<&super::Calibration>,
    ) -> Option<MonitorEvent> {
        let observed = Observed {
            ns: pass.ns,
            workload: pass.workload,
            on_gpu: pass.on_gpu,
            class: pass.class,
        };
        if !observed.ns.is_finite() || observed.ns <= 0.0 {
            return None;
        }
        self.sequence = self.sequence.wrapping_add(1);
        let sequence = self.sequence;
        self.cooldown = self.cooldown.saturating_sub(1);
        let index = usize::from(observed.on_gpu);
        let other = self.recent[1 - index].and_then(|(seq, other)| {
            let recent = sequence.wrapping_sub(seq) <= RECENT_WINDOW;
            let comparable = other.class == observed.class
                && other.on_gpu != observed.on_gpu
                && other.workload.abs_diff(observed.workload) as f64
                    <= other.workload.max(observed.workload).max(1) as f64 * WORKLOAD_TOLERANCE;
            (recent && comparable).then_some(other)
        });
        self.recent[index] = Some((sequence, observed));
        if let Some(event) = other.and_then(|other| self.compare(other, observed, calibration)) {
            return Some(event);
        }
        let expected = calibration
            .and_then(|c| c.classes.get(observed.class))
            .and_then(|c| c.expected_ns(observed.workload, observed.on_gpu))?;
        if observed.ns > expected * DEVIATION_FACTOR {
            self.deviation_streak += 1;
            if self.deviation_streak >= DEVIATION_STREAK && self.cooldown == 0 {
                self.deviation_streak = 0;
                self.cooldown = COOLDOWN;
                return Some(MonitorEvent::NeedsRecalibration);
            }
        } else {
            self.deviation_streak = 0;
        }
        None
    }

    fn compare(
        &mut self,
        first: Observed,
        second: Observed,
        calibration: Option<&super::Calibration>,
    ) -> Option<MonitorEvent> {
        let (cpu_ns, gpu_ns) = if first.on_gpu {
            (second.ns, first.ns)
        } else {
            (first.ns, second.ns)
        };
        let class = calibration?.classes.get(first.class)?;
        let recommended_gpu = class.band.is_some_and(|band| first.workload >= band.to_gpu);
        let faster_gpu = gpu_ns < cpu_ns * (1.0 - LOSS_MARGIN);
        let faster_cpu = cpu_ns < gpu_ns * (1.0 - LOSS_MARGIN);
        let loss = (recommended_gpu && faster_cpu) || (!recommended_gpu && faster_gpu);
        if !loss {
            self.losses = 0;
            self.evidence_len = 0;
            return None;
        }
        let slot = (self.losses as usize).min(self.evidence.len() - 1);
        self.evidence[slot] = (cpu_ns, gpu_ns);
        self.losses += 1;
        self.evidence_len = (self.losses as usize).min(self.evidence.len());
        if self.losses < LOSSES_TO_CORRECT || self.cooldown > 0 {
            return None;
        }
        self.losses = 0;
        self.cooldown = COOLDOWN;
        let evidence = self.evidence[..self.evidence_len].to_vec();
        self.evidence_len = 0;
        Some(MonitorEvent::Correction {
            on_gpu: faster_gpu,
            cpu_ns,
            gpu_ns,
            evidence,
        })
    }

    /// Forget observations, for example after changing thread count.
    // qual:api - public calibration API: hosts drive the window, load gate and stepped jobs
    pub fn reset(&mut self) {
        *self = Self {
            cooldown: self.cooldown,
            sequence: self.sequence,
            ..Self::default()
        };
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Calibration, CalibrationSample, ClassCalibration};
    use super::*;

    fn pass(ns: f64, on_gpu: bool) -> MonitorPass {
        MonitorPass {
            workload: 1000,
            class: "work",
            on_gpu,
            ns,
        }
    }

    fn cpu_only() -> Calibration {
        let mut cal = Calibration {
            key: Default::default(),
            classes: Default::default(),
            metadata: Default::default(),
        };
        cal.classes.insert(
            "work".to_owned(),
            ClassCalibration::from_samples(vec![
                CalibrationSample {
                    size: 1000,
                    workload: 1000,
                    items: 1000,
                    cpu_ns: 100.0,
                    gpu_ns: 100.0,
                    ..Default::default()
                },
                CalibrationSample {
                    size: 2000,
                    workload: 2000,
                    items: 2000,
                    cpu_ns: 100.0,
                    gpu_ns: 200.0,
                    ..Default::default()
                },
            ]),
        );
        cal
    }

    #[test]
    fn sustained_loss_on_natural_switches_triggers_one_correction_per_cooldown() {
        let cal = cpu_only();
        let mut m = CalibrationMonitor::default();
        m.track("work", 1000);
        assert_eq!(m.record(pass(100.0, false), Some(&cal)), None);
        assert_eq!(m.record(pass(120.0, true), Some(&cal)), None);
        assert_eq!(m.record(pass(100.0, false), Some(&cal)), None);
        assert_eq!(m.record(pass(60.0, true), Some(&cal)), None);
        assert_eq!(m.record(pass(100.0, false), Some(&cal)), None);
        let event = m.record(pass(60.0, true), Some(&cal)).expect("correction");
        match event {
            MonitorEvent::Correction {
                on_gpu,
                cpu_ns,
                gpu_ns,
                evidence,
            } => {
                assert!(on_gpu);
                assert_eq!((cpu_ns, gpu_ns), (100.0, 60.0));
                assert_eq!(evidence, vec![(100.0, 60.0); 3]);
            }
            other => panic!("unexpected {other:?}"),
        }
        // Inside the cooldown another sustained loss does not correct again.
        for _ in 0..100 {
            m.record(pass(100.0, false), Some(&cal));
            assert_eq!(m.record(pass(60.0, true), Some(&cal)), None);
        }
    }

    #[test]
    fn noise_does_not_trigger_correction() {
        let cal = cpu_only();
        let mut m = CalibrationMonitor::default();
        m.track("work", 1000);
        for i in 0..100 {
            m.record(pass(100.0, false), Some(&cal));
            let gpu = if i % 2 == 0 { 95.0 } else { 105.0 };
            assert_eq!(m.record(pass(gpu, true), Some(&cal)), None);
        }
    }

    #[test]
    fn sustained_prediction_deviation_requests_recalibration() {
        let cal = cpu_only();
        let mut m = CalibrationMonitor::default();
        m.track("work", 1000);
        assert_eq!(m.record(pass(300.0, false), Some(&cal)), None);
        assert_eq!(m.record(pass(300.0, false), Some(&cal)), None);
        assert_eq!(
            m.record(pass(300.0, false), Some(&cal)),
            Some(MonitorEvent::NeedsRecalibration)
        );
    }
}
