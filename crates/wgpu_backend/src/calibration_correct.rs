//! Persistent adjustment of calibrated thresholds from observed passes.

use super::{
    Calibration, CalibrationBand, CalibrationSample, CalibrationSpread, ClassCalibration,
    logarithmic_band,
};

/// Maximum number of online corrections stored in one calibration.
pub const MAX_ONLINE_CORRECTIONS: u32 = 8;
const LOWER_FRACTION_NUM: u64 = 3;
const LOWER_FRACTION_DEN: u64 = 4;

/// Sustained online observation that the alternative path is faster.
#[derive(Clone, Debug, PartialEq)]
pub struct OnlineCorrection {
    /// Workload class.
    pub class: String,
    /// Observed workload.
    pub workload: u64,
    /// Whether GPU won.
    pub on_gpu: bool,
    /// Observed CPU time in nanoseconds.
    pub cpu_ns: f64,
    /// Observed GPU time in nanoseconds.
    pub gpu_ns: f64,
    /// Consecutive supporting comparisons (CPU, GPU) in nanoseconds.
    /// A single observation never clears the recalibration flag.
    pub evidence: Vec<(f64, f64)>,
}

/// Number of consistent observations required to clear uncertainty.
const SUSTAINED_OBSERVATIONS: usize = 3;

impl OnlineCorrection {
    /// Update the affected class and size. Returns false if the limit of
    /// persistent corrections has been reached or the class does not exist.
    pub fn apply(&self, calibration: &mut Calibration) -> bool {
        if calibration.metadata.online_corrections >= MAX_ONLINE_CORRECTIONS {
            return false;
        }
        let was_uncertain = unstable(calibration);
        let Some(class) = calibration.classes.get_mut(&self.class) else {
            return false;
        };
        let sustained = self.sustained();
        self.update_sample(class, sustained.is_some(), sustained.as_ref());
        class.refit_models();
        if class.linear_models().is_none() {
            // Old cache entries and poorly linear classes keep the piecewise
            // threshold adjusted from the observed workload.
            class.band = self.band(class);
        }
        calibration.metadata.online_corrections += 1;
        if sustained.is_some() && was_uncertain && !unstable(calibration) {
            calibration.metadata.needs_recalibration = false;
        }
        true
    }

    fn observations(&self) -> (Vec<f64>, Vec<f64>) {
        self.evidence.iter().copied().unzip()
    }

    /// Statistics of a sustained correction that consistently confirms the
    /// chosen path. None for a single or inconsistent observation.
    fn sustained(&self) -> Option<CalibrationSpread> {
        if self.evidence.len() < SUSTAINED_OBSERVATIONS {
            return None;
        }
        let (cpu, gpu) = self.observations();
        let spread = CalibrationSpread::from_timings(&cpu, &gpu);
        let expected = if self.on_gpu {
            super::CalibrationWinner::Gpu
        } else {
            super::CalibrationWinner::Cpu
        };
        (super::stats::compare(
            super::stats::median(&cpu),
            super::stats::median(&gpu),
            Some(spread),
        ) == expected)
            .then_some(spread)
    }

    fn band(&self, class: &ClassCalibration) -> Option<CalibrationBand> {
        let w = self.workload.max(1);
        if self.on_gpu {
            let previous = class
                .samples
                .iter()
                .map(|s| s.workload)
                .filter(|&x| x > 0 && x < w)
                .max();
            let lower = previous.map_or(w * LOWER_FRACTION_NUM / LOWER_FRACTION_DEN, |p| {
                logarithmic_band(p, w).to_cpu
            });
            Some(CalibrationBand {
                to_cpu: lower.max(1).min(w),
                to_gpu: w,
            })
        } else {
            let next = class
                .samples
                .iter()
                .map(|s| s.workload)
                .filter(|&x| x > w)
                .min()?;
            Some(CalibrationBand {
                to_cpu: w + 1,
                to_gpu: next,
            })
        }
    }

    fn update_sample(
        &self,
        class: &mut ClassCalibration,
        sustained: bool,
        evidence: Option<&CalibrationSpread>,
    ) {
        let w = self.workload.max(1) as f64;
        let distance = |s: &CalibrationSample| (s.workload.max(1) as f64 / w).ln().abs();
        let nearest = class
            .samples
            .iter_mut()
            .min_by(|a, b| distance(a).total_cmp(&distance(b)));
        let Some(sample) = nearest else {
            return;
        };
        if sustained && let Some(spread) = evidence {
            let (cpu, gpu) = self.observations();
            sample.cpu_ns = super::stats::median(&cpu);
            sample.gpu_ns = super::stats::median(&gpu);
            sample.spread = Some(*spread);
        } else if !sample.is_unstable() {
            // Keep unstable measurements intact: one correction cannot turn
            // them into a certain result.
            let ratio = self.cpu_ns.max(1.0) / self.gpu_ns.max(1.0);
            let iterations = sample.spread.map_or(1, |s| s.iterations);
            sample.cpu_ns = self.cpu_ns;
            sample.gpu_ns = self.gpu_ns;
            sample.spread = Some(CalibrationSpread {
                iterations,
                cpu_iqr_ns: 0.0,
                gpu_iqr_ns: 0.0,
                ratio_low: ratio,
                ratio_high: ratio,
                median_ratio: ratio,
            });
        }
    }
}

fn unstable(calibration: &Calibration) -> bool {
    calibration
        .classes
        .values()
        .flat_map(|c| &c.samples)
        .any(CalibrationSample::needs_recalibration)
}
