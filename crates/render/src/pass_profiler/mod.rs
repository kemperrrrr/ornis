//! Opt-in GPU timings for frame-plan nodes (#162).
//!
//! Each profiled frame brackets every graph node with encoder timestamp
//! queries (`TIMESTAMP_QUERY` + `TIMESTAMP_QUERY_INSIDE_ENCODERS`): one
//! stamp before the node, one after, plus a stamp around the whole
//! frame. A node can record several render or compute passes, so the
//! bracket sits on the command encoder rather than inside one
//! `timestamp_writes` (`TIMESTAMP_QUERY_INSIDE_PASSES` only covers a
//! single inner pass).
//!
//! Without those features nothing is recorded and [`frame_gpu_times`] is
//! the only entry point that still runs: the command stream is unchanged.
//! Readback is a three-slot ring. A slot is mapped on a later poll that
//! never waits on the GPU — the sample shows up once a subsequent device
//! poll has finished the copy.

mod ring;
pub(crate) use ring::PassProfiler;

/// Slots in the readback ring. One frame occupies a slot until its map
/// completes, so a tight loop can keep profiling while two earlier frames
/// are still in flight.
const RING_FRAMES: usize = 3;
/// Most nodes a single profiled frame will time. A larger plan records
/// the frame without timestamps instead of growing the query set.
const MAX_PROFILED_PASSES: usize = 32;
/// Query words reserved for every slot: frame begin, two per node, frame end.
const QUERIES_PER_FRAME: u32 = 2 + 2 * MAX_PROFILED_PASSES as u32;
/// Bytes of one resolved timestamp (`u64`).
const TIMESTAMP_WORD_BYTES: usize = 8;
/// `resolve_query_set` destination offset alignment (bytes).
const QUERY_RESOLVE_ALIGNMENT: u64 = 256;
/// Nanoseconds in one millisecond. Timestamp periods are in nanoseconds.
const NS_PER_MS: f64 = 1_000_000.0;
/// Query index of the stamp written before the first node.
const FRAME_BEGIN_QUERY: u32 = 0;
/// `map_async` has not finished.
const MAP_PENDING: u8 = 0;
/// `map_async` succeeded; the buffer is mapped.
const MAP_OK: u8 = 1;
/// `map_async` failed; the buffer is not mapped.
const MAP_ERR: u8 = 2;

/// One graph node's GPU time.
#[derive(Debug, Clone, PartialEq)]
pub struct PassGpuTime {
    /// Pass name from the frame layout.
    pub name: String,
    /// `end - begin` of that node's timestamp pair, in milliseconds.
    /// Never negative: a backwards pair contributes zero.
    pub milliseconds: f64,
}

/// GPU times for one recorded frame.
#[derive(Debug, Clone, PartialEq)]
pub struct FrameGpuTimes {
    /// Nodes in the order they were recorded.
    pub passes: Vec<PassGpuTime>,
    /// Milliseconds from the stamp before the first node to the stamp
    /// after the last. Zero when that pair runs backwards.
    pub frame_ms: f64,
}

/// Turns resolved timestamp words into per-node milliseconds.
///
/// `stamps` is `[frame_begin, pass0_begin, pass0_end, …, frame_end]` —
/// `2 + 2 * names.len()` little-endian `u64` ticks. `period_ns` is
/// [`wgpu::Queue::get_timestamp_period`]. Returns `None` when the slice
/// length does not match `names` or `period_ns` is negative or non-finite.
pub fn frame_gpu_times<S: AsRef<str>>(
    names: &[S],
    stamps: &[u64],
    period_ns: f32,
) -> Option<FrameGpuTimes> {
    if !period_usable(period_ns) || stamps.len() != stamp_len(names.len())? {
        return None;
    }
    let passes = names
        .iter()
        .enumerate()
        .map(|(index, name)| PassGpuTime {
            name: name.as_ref().to_owned(),
            milliseconds: interval_ms(stamps, index, period_ns),
        })
        .collect();
    let frame_ms = ticks_to_ms(
        stamps[stamps.len() - 1].saturating_sub(stamps[0]),
        period_ns,
    );
    Some(FrameGpuTimes { passes, frame_ms })
}

fn period_usable(period_ns: f32) -> bool {
    period_ns.is_finite() && period_ns >= 0.0
}

fn stamp_len(pass_count: usize) -> Option<usize> {
    pass_count.checked_mul(2)?.checked_add(2)
}

fn interval_ms(stamps: &[u64], index: usize, period_ns: f32) -> f64 {
    let begin = stamps[1 + index * 2];
    let end = stamps[2 + index * 2];
    ticks_to_ms(end.saturating_sub(begin), period_ns)
}

fn ticks_to_ms(ticks: u64, period_ns: f32) -> f64 {
    ticks as f64 * f64::from(period_ns) / NS_PER_MS
}

fn frame_end_query(passes: u32) -> u32 {
    1 + passes * 2
}

fn pass_begin_query(ordinal: u32) -> u32 {
    1 + ordinal * 2
}

fn resolved_bytes(passes: u32) -> u64 {
    u64::from(frame_end_query(passes) + 1) * TIMESTAMP_WORD_BYTES as u64
}

fn resolve_buffer_size() -> u64 {
    let words = u64::from(QUERIES_PER_FRAME) * TIMESTAMP_WORD_BYTES as u64;
    words.div_ceil(QUERY_RESOLVE_ALIGNMENT) * QUERY_RESOLVE_ALIGNMENT
}

/// Borrowed query set and resolve buffers for the frame being recorded.
pub(crate) struct StampView<'a> {
    queries: &'a wgpu::QuerySet,
    resolve: &'a wgpu::Buffer,
    readback: &'a wgpu::Buffer,
    passes: u32,
}

/// Writes the frame-begin stamp when `stamp` is `Some`.
pub(crate) fn stamp_frame_begin(encoder: &mut wgpu::CommandEncoder, stamp: Option<&StampView<'_>>) {
    let Some(stamp) = stamp else {
        return;
    };
    encoder.write_timestamp(stamp.queries, FRAME_BEGIN_QUERY);
}

/// Brackets `body` with the node's begin/end stamps when `stamp` is `Some`.
pub(crate) fn stamp_pass(
    encoder: &mut wgpu::CommandEncoder,
    stamp: Option<&StampView<'_>>,
    ordinal: u32,
    body: impl FnOnce(&mut wgpu::CommandEncoder),
) {
    if let Some(stamp) = stamp {
        encoder.write_timestamp(stamp.queries, pass_begin_query(ordinal));
    }
    body(encoder);
    if let Some(stamp) = stamp {
        encoder.write_timestamp(stamp.queries, pass_begin_query(ordinal) + 1);
    }
}

/// Writes the frame-end stamp, resolves the queries and copies them to the
/// mapped readback buffer. No commands when `stamp` is `None`.
pub(crate) fn stamp_frame_end(encoder: &mut wgpu::CommandEncoder, stamp: Option<&StampView<'_>>) {
    let Some(stamp) = stamp else {
        return;
    };
    let end = frame_end_query(stamp.passes);
    encoder.write_timestamp(stamp.queries, end);
    let count = end + 1;
    encoder.resolve_query_set(stamp.queries, 0..count, stamp.resolve, 0);
    encoder.copy_buffer_to_buffer(
        stamp.resolve,
        0,
        stamp.readback,
        0,
        resolved_bytes(stamp.passes),
    );
}

/// Where a node sits in the frame, for per-encoder recording.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct NodePlace {
    /// Zero-based node index. Selects the timestamp pair.
    pub ordinal: u32,
    /// Write the frame-begin stamp before this node.
    pub first: bool,
    /// Resolve and copy timestamps after this node.
    pub last: bool,
}

/// One node's stamps on its own encoder: frame begin on the first node,
/// frame end (resolve + copy) on the last, pass brackets on every node.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn bracket_node(
    encoder: &mut wgpu::CommandEncoder,
    stamp: Option<&StampView<'_>>,
    place: NodePlace,
    body: impl FnOnce(&mut wgpu::CommandEncoder),
) {
    if place.first {
        stamp_frame_begin(encoder, stamp);
    }
    stamp_pass(encoder, stamp, place.ordinal, body);
    if place.last {
        stamp_frame_end(encoder, stamp);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One tick equals one nanosecond, so millisecond values are
    /// `ticks / NS_PER_MS` with no period scaling.
    const PERIOD_NS: f32 = 1.0;
    const PASS_A_BEGIN: u64 = 1_000;
    const PASS_A_END: u64 = 3_000;
    const PASS_B: u64 = 4_000;
    const FRAME_END: u64 = 5_000;

    #[test]
    fn monotonic_stamps_are_non_negative_and_fit_in_the_frame() {
        let stamps = [0, PASS_A_BEGIN, PASS_A_END, PASS_B, PASS_B, FRAME_END];
        let Some(times) = frame_gpu_times(&["gbuffer", "lighting"], &stamps, PERIOD_NS) else {
            panic!("monotonic stamps must parse");
        };
        assert_eq!(times.passes.len(), 2);
        assert_eq!(times.passes[0].name, "gbuffer");
        assert_eq!(times.passes[1].name, "lighting");
        assert!(times.passes.iter().all(|pass| pass.milliseconds >= 0.0));
        assert!(times.frame_ms >= 0.0);
        let sum: f64 = times.passes.iter().map(|pass| pass.milliseconds).sum();
        assert!(sum <= times.frame_ms);
        assert_eq!(
            times.passes[0].milliseconds,
            ticks_to_ms(PASS_A_END - PASS_A_BEGIN, PERIOD_NS)
        );
        assert_eq!(times.passes[1].milliseconds, 0.0);
        assert_eq!(times.frame_ms, ticks_to_ms(FRAME_END, PERIOD_NS));
    }

    #[test]
    fn backwards_pair_contributes_zero() {
        let stamps = [10, 50, 40, 80];
        let Some(times) = frame_gpu_times(&["forward"], &stamps, PERIOD_NS) else {
            panic!("a complete stamp pair must parse");
        };
        assert_eq!(times.passes[0].milliseconds, 0.0);
        assert_eq!(times.frame_ms, ticks_to_ms(80 - 10, PERIOD_NS));
    }

    #[test]
    fn mismatched_or_unusable_period_is_none() {
        assert!(frame_gpu_times(&["gbuffer"], &[0, 1, 2], PERIOD_NS).is_none());
        assert!(frame_gpu_times(&["gbuffer"], &[0, 1, 2, 3], -PERIOD_NS).is_none());
        assert!(frame_gpu_times::<&str>(&[], &[], PERIOD_NS).is_none());
        assert!(frame_gpu_times(&["gbuffer"], &[0, 1, 2, 3], f32::NAN).is_none());
    }
}
