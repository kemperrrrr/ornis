//! Statistical comparison of CPU and GPU calibration block timings.

use serde::{Deserialize, Serialize};

/// Lower equivalence bound of CPU time divided by GPU time.
const EQUIVALENCE_LOW: f64 = 0.95;
/// Upper equivalence bound of CPU time divided by GPU time.
const EQUIVALENCE_HIGH: f64 = 1.05;
const BOOTSTRAP_RESAMPLES: usize = 400;
const BOOTSTRAP_SEED: u64 = 0x5eed_0675_1234_abcd;
const Q1: f64 = 0.25;
const Q3: f64 = 0.75;

/// Comparison of CPU and GPU for one workload.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum CalibrationWinner {
    /// CPU is faster.
    #[default]
    Cpu,
    /// GPU is faster.
    Gpu,
    /// CPU and GPU are equivalent within 5%.
    Tie,
    /// The confidence interval does not establish equivalence or a winner.
    Uncertain,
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
    /// Median of CPU/GPU ratios of paired block medians.
    #[serde(default)]
    pub median_ratio: f64,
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

struct Random(u64);

impl Random {
    fn index(&mut self, len: usize) -> usize {
        let mut x = self.0;
        const SHIFT_A: u32 = 13;
        const SHIFT_B: u32 = 7;
        const SHIFT_C: u32 = 17;
        x ^= x << SHIFT_A;
        x ^= x >> SHIFT_B;
        x ^= x << SHIFT_C;
        self.0 = x;
        (x % len as u64) as usize
    }
}

/// Deterministic percentile bootstrap interval of the median paired log ratio.
fn bootstrap(logs: &[f64]) -> (f64, f64) {
    const LOW: f64 = 0.025;
    const HIGH: f64 = 0.975;
    if logs.is_empty() {
        return (0.0, 0.0);
    }
    let mut random = Random(BOOTSTRAP_SEED);
    let mut resample = vec![0.0; logs.len()];
    let mut medians = Vec::with_capacity(BOOTSTRAP_RESAMPLES);
    for _ in 0..BOOTSTRAP_RESAMPLES {
        for value in &mut resample {
            *value = logs[random.index(logs.len())];
        }
        resample.sort_unstable_by(f64::total_cmp);
        medians.push(percentile(&resample, Q1 * 2.0));
    }
    medians.sort_unstable_by(f64::total_cmp);
    (percentile(&medians, LOW), percentile(&medians, HIGH))
}

/// Two-sided 95% critical values of Student's t distribution for 1..=16
/// degrees of freedom.
const STUDENT_T: [f64; 16] = [
    12.706, 4.303, 3.182, 2.776, 2.571, 2.447, 2.365, 2.306, 2.262, 2.228, 2.201, 2.179, 2.160,
    2.145, 2.131, 2.120,
];
const NORMAL_95: f64 = 1.96;

/// Percentile bootstrap does not extrapolate beyond the observed samples.
/// With three samples even their whole range covers the median only 75% of
/// the time. Extend the interval by a small-sample t interval of log ratios.
fn small_sample_interval(logs: &[f64], boot: (f64, f64)) -> (f64, f64) {
    let n = logs.len();
    if n < 2 || n > STUDENT_T.len() + 1 {
        return boot;
    }
    let count = n as f64;
    let mean = logs.iter().sum::<f64>() / count;
    let variance = logs.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / (count - 1.0);
    let critical = STUDENT_T.get(n - 2).copied().unwrap_or(NORMAL_95);
    let margin = critical * (variance / count).sqrt();
    (boot.0.min(mean - margin), boot.1.max(mean + margin))
}

impl CalibrationSpread {
    /// Compute spread from paired CPU and GPU block medians.
    pub fn from_timings(cpu: &[f64], gpu: &[f64]) -> Self {
        let logs: Vec<f64> = cpu
            .iter()
            .zip(gpu)
            .map(|(&c, &g)| (c.max(1.0) / g.max(1.0)).ln())
            .collect();
        let (low, high) = small_sample_interval(&logs, bootstrap(&logs));
        Self {
            iterations: logs.len(),
            cpu_iqr_ns: iqr(cpu),
            gpu_iqr_ns: iqr(gpu),
            ratio_low: low.exp(),
            ratio_high: high.exp(),
            median_ratio: median(&logs).exp(),
        }
    }
}

/// Classify the confidence interval. Only an interval entirely inside the
/// equivalence bounds is a tie.
pub fn compare(cpu_ns: f64, gpu_ns: f64, spread: Option<CalibrationSpread>) -> CalibrationWinner {
    let ratio = cpu_ns.max(1.0) / gpu_ns.max(1.0);
    let (low, high) = spread.map_or((ratio, ratio), |s| (s.ratio_low, s.ratio_high));
    if low >= EQUIVALENCE_LOW && high <= EQUIVALENCE_HIGH {
        CalibrationWinner::Tie
    } else if low > EQUIVALENCE_HIGH {
        CalibrationWinner::Gpu
    } else if high < EQUIVALENCE_LOW {
        CalibrationWinner::Cpu
    } else {
        CalibrationWinner::Uncertain
    }
}

/// Resolve a comparison to an execution path. An uncertain comparison uses
/// the median of its paired ratios.
pub fn resolve(cpu_ns: f64, gpu_ns: f64, spread: Option<CalibrationSpread>) -> CalibrationWinner {
    match compare(cpu_ns, gpu_ns, spread) {
        CalibrationWinner::Uncertain => {
            let ratio = spread
                .map(|s| s.median_ratio)
                .filter(|r| *r > 0.0)
                .unwrap_or(cpu_ns.max(1.0) / gpu_ns.max(1.0));
            if ratio > 1.0 {
                CalibrationWinner::Gpu
            } else {
                CalibrationWinner::Cpu
            }
        }
        winner => winner,
    }
}

/// Whether the confidence interval permits the alternative path to beat the
/// resolved decision by more than the equivalence margin.
pub(super) fn decision_may_lose(decision: CalibrationWinner, spread: CalibrationSpread) -> bool {
    match decision {
        CalibrationWinner::Gpu => spread.ratio_low < EQUIVALENCE_LOW,
        CalibrationWinner::Cpu => spread.ratio_high > EQUIVALENCE_HIGH,
        CalibrationWinner::Tie => false,
        CalibrationWinner::Uncertain => true,
    }
}
