//! Statistical comparison of interleaved CPU and GPU calibration timings.

use serde::{Deserialize, Serialize};

/// Minimum relative advantage required to prefer GPU.
const MIN_ADVANTAGE: f64 = 0.05;
const QUARTILE_TO_SIGMA: f64 = 1.349;
const MEDIAN_EFFICIENCY: f64 = 1.253;
const CONFIDENCE_Z: f64 = 1.96;
const Q1: f64 = 0.25;
const Q3: f64 = 0.75;

/// Comparison of CPU and GPU for one workload.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum CalibrationWinner {
    /// CPU is significantly faster.
    #[default]
    Cpu,
    /// GPU is significantly faster.
    Gpu,
    /// The difference is not significant; CPU is the conservative choice.
    Tie,
}

/// Spread and confidence of one calibration sample.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CalibrationSpread {
    /// Number of timed iterations of each path.
    pub iterations: usize,
    /// Interquartile range of CPU times in nanoseconds.
    pub cpu_iqr_ns: f64,
    /// Interquartile range of GPU times in nanoseconds.
    pub gpu_iqr_ns: f64,
    /// Lower confidence bound of CPU time divided by GPU time.
    pub ratio_low: f64,
    /// Upper confidence bound of CPU time divided by GPU time.
    pub ratio_high: f64,
}

pub(super) fn percentile(sorted: &[f64], q: f64) -> f64 {
    let index = (sorted.len().saturating_sub(1)) as f64 * q;
    let low = index.floor() as usize;
    let high = index.ceil() as usize;
    let a = sorted.get(low).copied().unwrap_or(0.0);
    let b = sorted.get(high).copied().unwrap_or(a);
    a + (b - a) * (index - low as f64)
}

pub(super) fn sorted(values: &[f64]) -> Vec<f64> {
    let mut v = values.to_vec();
    v.sort_by(f64::total_cmp);
    v
}

pub(super) fn median(values: &[f64]) -> f64 {
    const MEDIAN: f64 = 0.5;
    percentile(&sorted(values), MEDIAN)
}

fn iqr(values: &[f64]) -> f64 {
    let v = sorted(values);
    percentile(&v, Q3) - percentile(&v, Q1)
}

impl CalibrationSpread {
    /// Compute spread from paired, interleaved timings.
    pub fn from_timings(cpu: &[f64], gpu: &[f64]) -> Self {
        let logs: Vec<f64> = cpu
            .iter()
            .zip(gpu)
            .map(|(&c, &g)| (c.max(1.0) / g.max(1.0)).ln())
            .collect();
        let center = median(&logs);
        let n = logs.len().max(1) as f64;
        let error = CONFIDENCE_Z * MEDIAN_EFFICIENCY * iqr(&logs) / QUARTILE_TO_SIGMA / n.sqrt();
        // The central interval of the observed ratios also limits confidence:
        // a comparison is significant only if most paired observations agree.
        let v = sorted(&logs);
        let inner_low = percentile(&v, Q1);
        let inner_high = percentile(&v, Q3);
        Self {
            iterations: logs.len(),
            cpu_iqr_ns: iqr(cpu),
            gpu_iqr_ns: iqr(gpu),
            ratio_low: (center - error).min(inner_low).exp(),
            ratio_high: (center + error).max(inner_high).exp(),
        }
    }
}

/// Compare medians and spread. GPU must be significantly faster by a margin.
pub fn compare(cpu_ns: f64, gpu_ns: f64, spread: Option<CalibrationSpread>) -> CalibrationWinner {
    let gpu = gpu_ns < cpu_ns * (1.0 - MIN_ADVANTAGE) && spread.is_none_or(|s| s.ratio_low > 1.0);
    let cpu = cpu_ns < gpu_ns * (1.0 - MIN_ADVANTAGE) && spread.is_none_or(|s| s.ratio_high < 1.0);
    match (gpu, cpu) {
        (true, _) => CalibrationWinner::Gpu,
        (_, true) => CalibrationWinner::Cpu,
        _ => CalibrationWinner::Tie,
    }
}
