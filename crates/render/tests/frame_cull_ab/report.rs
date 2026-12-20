//! Samples and the `frame ab` report lines of the frame A/B (see the
//! crate docs).

use std::time::Duration;

use ornis_render::meshlet_cull::MeshletStats;
use ornis_render::{FrameCullStats, MeshletDrawStatus, OcclusionCounts};

/// Percentile reported next to the median.
const PERCENTILE: usize = 99;

/// Timings of one frame.
#[derive(Debug, Clone, Copy)]
pub(super) struct Sample {
    pub(super) cpu: Duration,
    /// The instance upload inside `cpu`.
    pub(super) upload: Duration,
    /// What that upload wrote into the per-object buffer.
    pub(super) writes: Writes,
    pub(super) gbuffer: Duration,
    pub(super) shadows: Duration,
    /// GPU timestamps of the g-buffer and shadow passes, when measured.
    pub(super) gpu: Option<(Duration, Duration)>,
}

/// `queue.write_buffer` calls and bytes of one frame's instance upload
/// (#361): deterministic for a scene, unlike its time.
#[derive(Debug, Clone, Copy)]
pub(super) struct Writes {
    pub(super) calls: u64,
    pub(super) bytes: u64,
}

/// `p50` of the timings of one block (one round) of an arm, in
/// milliseconds: the unit of the paired round ratios the in-run gate reads
/// (the arms of a compared pair run back to back in every round, so a ratio
/// of two rounds is taken under the same machine load).
#[derive(Debug, Default, Clone, Copy)]
pub(super) struct Round {
    pub(super) cpu: f64,
    pub(super) upload: f64,
    /// The g-buffer submission's wall clock.
    pub(super) gbuffer: f64,
    /// cpu + gbuffer + shadows wall clock.
    pub(super) frame: f64,
}

/// Samples and the latest report of one mode.
#[derive(Debug, Default)]
pub(super) struct Series {
    pub(super) samples: Vec<Sample>,
    /// p50 of every block of this arm, one per round, in run order.
    pub(super) rounds: Vec<Round>,
    pub(super) stats: FrameCullStats,
    /// Hi-Z counts of the block's last frame, when the test ran.
    pub(super) occlusion: Option<OcclusionCounts>,
    /// The meshlet culling's last readback after the block, once it ran.
    pub(super) meshlets: Option<MeshletStats>,
    /// What the block's last g-buffer pass did with the meshlet culling.
    pub(super) meshlet_status: MeshletDrawStatus,
    /// What the block's first measured g-buffer pass (the first past the
    /// warm-up) did with it: the warm-up covered the arm switch.
    pub(super) first_status: MeshletDrawStatus,
    /// The triangle stream of the block's last frame, when it drew one:
    /// its pairs and kept triangles.
    pub(super) stream: Option<(usize, usize)>,
    /// Whether the block's last frame walked the DAG's hierarchy.
    pub(super) walked: bool,
    /// The counts of that walk (`MeshletCull::walk_counts`), when it ran.
    pub(super) walk: Option<Vec<u32>>,
}

/// The triangle stream of a block's last frame, for its `meshlets` line
/// (whose `kept` then counts the pairs past the stream's room), and the
/// entries its hierarchy walk queued per depth and the pairs it found
/// (#385); empty without either.
pub(super) fn meshlets_note(series: &Series) -> String {
    let stream = series
        .stream
        .map(|(pairs, triangles)| format!(", stream pairs {pairs} triangles {triangles}"));
    let walk = series.walk.as_ref().and_then(|counts| {
        let (found, queued) = counts.split_last()?;
        Some(format!(", walk queued {queued:?} found {found}"))
    });
    stream.into_iter().chain(walk).collect()
}

/// `p50 / p99` of `times` in milliseconds.
fn percentiles(mut times: Vec<Duration>) -> (f64, f64) {
    times.sort_unstable();
    let rank = |percent: usize| times[(times.len() - 1) * percent / 100].as_secs_f64() * 1e3;
    (rank(50), rank(PERCENTILE))
}

/// `p50` of `times` in milliseconds (the rank of [`percentiles`]); NaN
/// when there is no sample.
pub(super) fn p50(times: impl Iterator<Item = Duration>) -> f64 {
    let mut times: Vec<Duration> = times.collect();
    if times.is_empty() {
        return f64::NAN;
    }
    times.sort_unstable();
    times[(times.len() - 1) / 2].as_secs_f64() * 1e3
}

/// `p50 p99` of one column in milliseconds.
fn column(samples: impl Iterator<Item = Duration>) -> String {
    let (p50, p99) = percentiles(samples.collect());
    format!("{p50:.3} {p99:.3}")
}

/// `p50 max` of one counter column.
fn counts(samples: impl Iterator<Item = u64>) -> String {
    let mut counts: Vec<u64> = samples.collect();
    counts.sort_unstable();
    let p50 = counts
        .get((counts.len().max(1) - 1) / 2)
        .copied()
        .unwrap_or(0);
    let max = counts.last().copied().unwrap_or(0);
    format!("{p50} {max}")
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
         listed {} culled {} writes {} bytes {} slots {} disengaged {:?}",
        column(samples.iter().map(|s| s.cpu)),
        column(samples.iter().map(|s| s.upload)),
        column(samples.iter().map(|s| s.gbuffer)),
        column(samples.iter().map(|s| s.shadows)),
        gpu_columns(samples),
        samples.len(),
        stats.views,
        stats.listed,
        stats.culled,
        counts(samples.iter().map(|s| s.writes.calls)),
        counts(samples.iter().map(|s| s.writes.bytes)),
        stats.slots,
        stats.disengaged,
    )
}
