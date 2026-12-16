//! The paired ratios of the frame A/B: per round, the p50 ratio of two arms
//! that ran back to back, and the lines that report them.

use super::arms::{ARMS, DAG_PAIRS};
use super::report::{Round, Series};

/// Median of `values` (the mean of the two middle ones for an even count);
/// NaN when empty.
fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    let middle = values.len() / 2;
    match values.len() % 2 {
        0 if middle > 0 => (values[middle - 1] + values[middle]) / 2.0,
        _ => values.get(middle).copied().unwrap_or(f64::NAN),
    }
}

/// The p50 ratio `a` / `b` of `column` in every round, in run order.
fn round_ratios(series: &[Series], a: &str, b: &str, column: fn(&Round) -> f64) -> Vec<f64> {
    let index = |name: &str| {
        ARMS.iter()
            .position(|arm| arm.name == name)
            .expect("compared arm")
    };
    let (a, b) = (&series[index(a)], &series[index(b)]);
    let rounds = a.rounds.iter().zip(&b.rounds);
    rounds.map(|(a, b)| column(a) / column(b)).collect()
}

/// Median over the rounds of the p50 ratio `a` / `b` of `column`: the arms
/// of a compared pair run back to back in every round, so one loaded round
/// cannot move it like a pool of all samples could.
fn round_ratio(series: &[Series], a: &str, b: &str, column: fn(&Round) -> f64) -> f64 {
    median(round_ratios(series, a, b, column))
}

/// The `frame ab <label> gbuffer pairs:` line of a `dag` scene's `series`:
/// for each pair of [`DAG_PAIRS`] the smallest, the median, and the
/// largest over the rounds of its g-buffer wall p50 ratio — the spread a
/// conclusion from the median has to clear.
pub(super) fn pairs_line(label: &str, series: &[Series]) -> String {
    let pairs = DAG_PAIRS.iter().map(|(a, b)| {
        let ratios = round_ratios(series, a.name, b.name, |round| round.gbuffer);
        let low = ratios.iter().copied().fold(f64::INFINITY, f64::min);
        let high = ratios.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let middle = median(ratios);
        format!(
            "{}/{} min {low:.3} p50 {middle:.3} max {high:.3}",
            a.name, b.name
        )
    });
    let pairs: Vec<String> = pairs.collect();
    format!("frame ab {label} gbuffer pairs: {}", pairs.join("; "))
}

/// The `frame ab <label> ratios:` line of a scene's `series` (one per
/// arm of [`ARMS`]): the gated median-of-rounds ratios.
pub(super) fn ratios_line(label: &str, series: &[Series]) -> String {
    format!(
        "frame ab {label} ratios: auto/linear cpu {:.3}; off/off_full upload {:.3}; \
         linear/off frame {:.3}; auto/off frame {:.3}; off/off_full frame {:.3}",
        round_ratio(series, "auto", "linear", |round| round.cpu),
        round_ratio(series, "off", "off_full", |round| round.upload),
        round_ratio(series, "linear", "off", |round| round.frame),
        round_ratio(series, "auto", "off", |round| round.frame),
        round_ratio(series, "off", "off_full", |round| round.frame),
    )
}
