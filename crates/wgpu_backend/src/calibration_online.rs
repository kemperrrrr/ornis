//! Low-frequency monitoring of the execution path selected by calibration.
//!
//! Most passes only increment a counter. Periodically one pass measures the
//! selected path, and the following pass runs the alternative as a probe.

/// Initial passes between comparisons.
const PERIOD: u32 = 64;
/// Maximum passes between comparisons when the selected path is much faster.
const MAX_PERIOD: u32 = 2048;
/// The alternative is much slower if it takes at least this multiple.
const LARGE_DIFFERENCE: f64 = 1.5;
/// Maximum initial interval derived from calibration.
const INITIAL_MAX_PERIOD: u32 = 512;
/// Consecutive losing comparisons required before a correction.
const LOSSES_TO_CORRECT: u32 = 3;
/// The alternative must save at least this fraction of the selected time.
const LOSS_MARGIN: f64 = 0.10;
/// Two passes are comparable if their workloads differ by no more than this.
const WORKLOAD_TOLERANCE: f64 = 0.20;
/// Minimum number of passes between corrections.
const COOLDOWN: u32 = 256;

/// Action requested for the current pass.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MonitorAction {
    /// Normal pass without timing.
    #[default]
    None,
    /// Time the selected path.
    Measure,
    /// Run and time the alternative path, if the device supports it.
    Probe,
}

#[derive(Clone, Copy, Debug)]
struct Observed {
    ns: f64,
    workload: u64,
    on_gpu: bool,
    class: &'static str,
}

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

/// Cheap sampler and detector of sustained losses.
#[derive(Clone, Copy, Debug, Default)]
pub struct CalibrationMonitor {
    counter: u32,
    period: u32,
    cooldown: u32,
    losses: u32,
    selected: Option<Observed>,
    last: Option<(Observed, Observed)>,
    evidence: [(f64, f64); 3],
    context: Option<(&'static str, u64, bool)>,
    seeded: bool,
}

impl CalibrationMonitor {
    /// Advance by one pass and return what to do.
    #[inline]
    pub fn tick(&mut self) -> MonitorAction {
        let period = if self.period == 0 {
            PERIOD
        } else {
            self.period
        };
        self.counter += 1;
        self.cooldown = self.cooldown.saturating_sub(1);
        if self.counter == period - 1 {
            MonitorAction::Measure
        } else if self.counter >= period {
            self.counter = 0;
            if self.selected.is_some() {
                MonitorAction::Probe
            } else {
                MonitorAction::None
            }
        } else {
            MonitorAction::None
        }
    }

    /// Follow the current scene and seed the first interval from calibration.
    /// A large calibrated advantage delays even the first alternative probe.
    #[inline]
    pub fn track(
        &mut self,
        class: &'static str,
        workload: u64,
        on_gpu: bool,
        calibration: Option<&super::Calibration>,
    ) {
        let changed = self.context.is_none_or(|(c, w, g)| {
            c != class
                || g != on_gpu
                || w.abs_diff(workload) as f64 > w.max(workload).max(1) as f64 * WORKLOAD_TOLERANCE
        });
        if changed {
            self.context_changed(class, workload, on_gpu);
        }
        if !self.seeded
            && let Some(calibration) = calibration
        {
            self.seeded = true;
            self.seed(calibration, class, workload, on_gpu);
        }
    }

    #[cold]
    fn context_changed(&mut self, class: &'static str, workload: u64, on_gpu: bool) {
        self.context = Some((class, workload, on_gpu));
        self.period = PERIOD;
        self.seeded = false;
        self.losses = 0;
        // A probe may already be pending for the previous measured pass.
        if self.selected.is_none() {
            self.counter = 0;
        }
    }

    #[cold]
    fn seed(
        &mut self,
        calibration: &super::Calibration,
        class: &'static str,
        workload: u64,
        on_gpu: bool,
    ) {
        let Some(data) = calibration.classes.get(class) else {
            return;
        };
        let w = workload.max(1) as f64;
        let nearest = data.samples.iter().min_by(|a, b| {
            let x = (a.workload.max(1) as f64 / w).ln().abs();
            let y = (b.workload.max(1) as f64 / w).ln().abs();
            x.total_cmp(&y)
        });
        let Some(sample) = nearest else {
            return;
        };
        if sample.is_unstable() || self.selected.is_some() {
            return;
        }
        let ratio = sample
            .spread
            .map(|s| s.median_ratio)
            .filter(|r| *r > 0.0)
            .unwrap_or(sample.cpu_ns.max(1.0) / sample.gpu_ns.max(1.0))
            .max(f64::MIN_POSITIVE);
        let advantage = if on_gpu { ratio } else { 1.0 / ratio };
        let mut period = PERIOD;
        let mut remaining = advantage;
        // Initial delay is bounded below the maximum, so the calibration is
        // still verified by actual passes.
        while remaining >= LARGE_DIFFERENCE && period < INITIAL_MAX_PERIOD {
            period *= 2;
            remaining /= LARGE_DIFFERENCE;
        }
        self.period = period;
        self.counter = 0;
    }

    /// CPU and GPU times of the last comparison, in nanoseconds.
    pub fn last_times(&self) -> Option<(f64, f64)> {
        let (selected, probe) = self.last?;
        Some(if selected.on_gpu {
            (probe.ns, selected.ns)
        } else {
            (selected.ns, probe.ns)
        })
    }

    /// Consecutive comparisons that confirmed the last correction.
    pub fn correction_evidence(&self) -> Vec<(f64, f64)> {
        self.evidence.to_vec()
    }

    /// Forget observations, for example after changing thread count.
    pub fn reset(&mut self) {
        self.selected = None;
        self.losses = 0;
        self.context = None;
        self.seeded = false;
        self.period = 0;
        self.counter = 0;
    }

    /// Record a monitored pass. Returns true when the selected path has lost
    /// consistently and calibration should be checked again.
    pub fn record(&mut self, action: MonitorAction, pass: MonitorPass) -> bool {
        let observed = Observed {
            ns: pass.ns,
            workload: pass.workload,
            on_gpu: pass.on_gpu,
            class: pass.class,
        };
        match action {
            MonitorAction::None => false,
            MonitorAction::Measure => {
                self.selected = Some(observed);
                false
            }
            MonitorAction::Probe => {
                let Some(previous) = self.selected.take() else {
                    return false;
                };
                self.compare(previous, observed)
            }
        }
    }

    fn compare(&mut self, selected: Observed, probe: Observed) -> bool {
        let max = selected.workload.max(probe.workload).max(1) as f64;
        let difference = selected.workload.abs_diff(probe.workload) as f64;
        if selected.class != probe.class
            || selected.on_gpu == probe.on_gpu
            || difference > max * WORKLOAD_TOLERANCE
        {
            self.losses = 0;
            self.period = PERIOD;
            return false;
        }
        self.last = Some((selected, probe));
        if probe.ns < selected.ns * (1.0 - LOSS_MARGIN) {
            let index = (self.losses as usize).min(self.evidence.len() - 1);
            self.evidence[index] = if selected.on_gpu {
                (probe.ns, selected.ns)
            } else {
                (selected.ns, probe.ns)
            };
            self.losses += 1;
            self.period = PERIOD;
        } else {
            self.losses = 0;
            let period = if self.period == 0 {
                PERIOD
            } else {
                self.period
            };
            self.period = if probe.ns >= selected.ns * LARGE_DIFFERENCE {
                (period * 2).min(MAX_PERIOD)
            } else {
                PERIOD
            };
        }
        let correct = self.losses >= LOSSES_TO_CORRECT && self.cooldown == 0;
        if correct {
            self.losses = 0;
            self.cooldown = COOLDOWN;
        }
        correct
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pass(ns: f64, on_gpu: bool) -> MonitorPass {
        MonitorPass {
            workload: 1000,
            class: "work",
            on_gpu,
            ns,
        }
    }

    fn cycle(m: &mut CalibrationMonitor, selected: f64, probe: f64) -> bool {
        let mut corrected = false;
        let period = if m.period == 0 { PERIOD } else { m.period };
        for _ in 0..period {
            let action = m.tick();
            let value = match action {
                MonitorAction::Measure => pass(selected, false),
                MonitorAction::Probe => pass(probe, true),
                MonitorAction::None => continue,
            };
            corrected |= m.record(action, value);
        }
        corrected
    }

    #[test]
    fn sustained_loss_triggers_correction_but_noise_does_not() {
        let mut m = CalibrationMonitor::default();
        assert!(!cycle(&mut m, 100.0, 95.0));
        assert!(!cycle(&mut m, 100.0, 60.0));
        assert!(!cycle(&mut m, 100.0, 120.0));
        assert!(!cycle(&mut m, 100.0, 60.0));
        assert!(!cycle(&mut m, 100.0, 60.0));
        assert!(cycle(&mut m, 100.0, 60.0));
        assert!(!cycle(&mut m, 100.0, 60.0));
    }
}
