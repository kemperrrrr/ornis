//! Samples and the `frame ab` report lines of the frame A/B (see the
//! crate docs).

use std::time::Duration;

use ornis_render::{FrameCullStats, OcclusionCounts};

/// Percentile reported next to the median.
const PERCENTILE: usize = 99;

/// Timings of one frame.
#[derive(Debug, Clone, Copy)]
pub(super) struct Sample {
    pub(super) cpu: Duration,
    /// The instance upload inside `cpu`.
    pub(super) upload: Duration,
    pub(super) gbuffer: Duration,
    pub(super) shadows: Duration,
    /// GPU timestamps of the g-buffer and shadow passes, when measured.
    pub(super) gpu: Option<(Duration, Duration)>,
}

/// Samples and the latest report of one mode.
#[derive(Debug, Default)]
pub(super) struct Series {
    pub(super) samples: Vec<Sample>,
    pub(super) stats: FrameCullStats,
    /// Hi-Z counts of the block's last frame, when the test ran.
    pub(super) occlusion: Option<OcclusionCounts>,
}

/// `p50 / p99` of `times` in milliseconds.
fn percentiles(mut times: Vec<Duration>) -> (f64, f64) {
    times.sort_unstable();
    let rank = |percent: usize| times[(times.len() - 1) * percent / 100].as_secs_f64() * 1e3;
    (rank(50), rank(PERCENTILE))
}

/// `p50 p99` of one column in milliseconds.
fn column(samples: impl Iterator<Item = Duration>) -> String {
    let (p50, p99) = percentiles(samples.collect());
    format!("{p50:.3} {p99:.3}")
}

/// `p50 p99` of both GPU columns, or `unmeasured` when any frame lacks
/// its timestamps.
fn gpu_columns(samples: &[Sample]) -> String {
    let gpu: Option<Vec<(Duration, Duration)>> = samples.iter().map(|s| s.gpu).collect();
    match gpu {
        Some(gpu) if !gpu.is_empty() => format!(
            "gbuffer_gpu {} shadows_gpu {}",
            column(gpu.iter().map(|pair| pair.0)),
            column(gpu.iter().map(|pair| pair.1))
        ),
        _ => "gbuffer_gpu unmeasured shadows_gpu unmeasured".to_owned(),
    }
}

/// The `frame ab` line of one scene and mode.
pub(super) fn report(scene: &str, mode: &str, series: &Series) -> String {
    let samples = &series.samples;
    let stats = series.stats;
    format!(
        "frame ab {scene} {mode}: cpu {} upload {} gbuffer {} shadows {} {} samples {} views {} \
         listed {} culled {} slots {} disengaged {:?}",
        column(samples.iter().map(|s| s.cpu)),
        column(samples.iter().map(|s| s.upload)),
        column(samples.iter().map(|s| s.gbuffer)),
        column(samples.iter().map(|s| s.shadows)),
        gpu_columns(samples),
        samples.len(),
        stats.views,
        stats.listed,
        stats.culled,
        stats.slots,
        stats.disengaged,
    )
}
