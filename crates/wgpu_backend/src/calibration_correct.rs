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
}

impl OnlineCorrection {
    /// Update the affected class and size. Returns false if the limit of
    /// persistent corrections has been reached or the class does not exist.
    pub fn apply(&self, calibration: &mut Calibration) -> bool {
        if calibration.metadata.online_corrections >= MAX_ONLINE_CORRECTIONS {
            return false;
        }
        let Some(class) = calibration.classes.get_mut(&self.class) else {
            return false;
        };
        class.band = self.band(class);
        self.update_sample(class);
        calibration.metadata.online_corrections += 1;
        calibration.metadata.needs_recalibration = calibration
            .classes
            .values()
            .flat_map(|c| &c.samples)
            .any(CalibrationSample::is_unstable);
        true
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

    fn update_sample(&self, class: &mut ClassCalibration) {
        let w = self.workload.max(1) as f64;
        let distance = |s: &CalibrationSample| (s.workload.max(1) as f64 / w).ln().abs();
        let nearest = class
            .samples
            .iter_mut()
            .min_by(|a, b| distance(a).total_cmp(&distance(b)));
        if let Some(sample) = nearest {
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
