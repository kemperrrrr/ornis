//! The write runs of one instance upload (#337): which parts of the
//! per-object buffer a frame's dirty records rewrite, chosen by the cost
//! of `queue.write_buffer` — a fixed cost per call plus a cost per byte.

use super::PerObjectGpu;
use crate::gpu_culling::{DirtyRange, merge_ranges_within, ranges_from_sorted_indices};

/// Bytes of one per-object record.
const RECORD_BYTES: usize = std::mem::size_of::<PerObjectGpu>();

/// The fixed cost of one `queue.write_buffer` call (validation, staging
/// allocation, the copy it records for the next submit), in bytes of
/// copy that cost the same. `tests/write_buffer_cost.rs` measures it
/// (`call_bytes`, the per-call cost over the per-byte cost, submit
/// included) on the frame A/B runners; the per-byte cost agrees
/// (~0.5 ns/B), the call cost does not: ~12 records on lavapipe (1.3 us
/// per call), ~620 on the macOS runner's virtualised Metal (72 us).
/// 256 sits near the bound that minimises the worst absolute loss over
/// both (~330: a wrongly merged gap costs at most ~26 us on lavapipe, a
/// wrongly split one at most ~40 us on Metal), so it stays.
const WRITE_CALL_BYTES: usize = 256 * RECORD_BYTES;

/// Longest clean gap (records) rewritten instead of splitting the write
/// around it: rewriting the gap costs its bytes, splitting it costs one
/// more call, so the bound is the call cost in records. Merging by this
/// bound gives the cheapest write set under the cost model; no run set
/// it yields costs more than one write over the whole frame.
pub(super) const MERGE_GAP_RECORDS: u32 = (WRITE_CALL_BYTES / RECORD_BYTES) as u32;

/// The write runs of one upload over `len` records: `dirty` holds the
/// ascending dirty indices, `None` means every record (see
/// [`whole_or_runs`] for the choice). The runs group the indices and
/// merge them across clean gaps up to [`MERGE_GAP_RECORDS`]; they are
/// only built when the choice needs them.
pub(super) fn upload_ranges(len: usize, dirty: Option<&[u32]>, full: bool) -> Vec<DirtyRange> {
    let indices = dirty.unwrap_or_default();
    let dirty_count = dirty.map_or(len, <[u32]>::len);
    whole_or_runs(len, dirty_count, full, || {
        merge_ranges_within(&ranges_from_sorted_indices(indices), MERGE_GAP_RECORDS)
    })
}

/// Picks the writes of an upload over `len` records with `dirty` dirty
/// ones:
///
/// - no dirty record (a static frame): nothing;
/// - `full`, or every record dirty (a rebuild): one run over the frame;
/// - otherwise the merged `runs`.
///
/// Writing a clean record is redundant, never wrong: the buffer already
/// holds the cached value ([`RecordCache`](super::RecordCache)).
fn whole_or_runs(
    len: usize,
    dirty: usize,
    full: bool,
    runs: impl FnOnce() -> Vec<DirtyRange>,
) -> Vec<DirtyRange> {
    // Record counts are bounded by `max_objects` (a u32); the clamp only
    // keeps the conversion total.
    let count = u32::try_from(len).unwrap_or(u32::MAX);
    if count == 0 || (dirty == 0 && !full) {
        Vec::new()
    } else if full || dirty >= len {
        vec![DirtyRange { start: 0, count }]
    } else {
        runs()
    }
}
