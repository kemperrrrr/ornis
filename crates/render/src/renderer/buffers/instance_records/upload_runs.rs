//! The write runs of one instance upload (#337 review F-03): which parts
//! of the per-object buffer a frame's dirty records rewrite.

use crate::gpu_culling::{DirtyRange, merge_close_ranges, ranges_from_sorted_indices};

/// The write runs of one upload over `len` records (#337 review F-03):
/// `dirty` holds the ascending dirty indices, `None` means every record
/// (see [`whole_or_runs`] for the choice). The runs group the indices and
/// merge them across small clean gaps ([`merge_close_ranges`], the GPU
/// culler's rule); they are only built when the choice needs them.
pub(super) fn upload_ranges(len: usize, dirty: Option<&[u32]>, full: bool) -> Vec<DirtyRange> {
    let indices = dirty.unwrap_or_default();
    let dirty_count = dirty.map_or(len, <[u32]>::len);
    whole_or_runs(len, dirty_count, full, || {
        merge_close_ranges(&ranges_from_sorted_indices(indices))
    })
}

/// Picks the writes of an upload over `len` records with `dirty` dirty
/// ones:
///
/// - no dirty record (a static frame): nothing;
/// - `full`, or every record dirty (a rebuild): one run over the frame;
/// - otherwise the merged `runs`, unless they cover half the frame or
///   more — then one run over the frame instead: a scattered mover set
///   (1 % on a stride) merges into nearly the whole buffer anyway, and
///   one `queue.write_buffer` beats many.
///
/// Writing a clean record is redundant, never wrong: the buffer already
/// holds the cached value ([`RecordCache`](super::RecordCache)).
fn whole_or_runs(
    len: usize,
    dirty: usize,
    full: bool,
    runs: impl FnOnce() -> Vec<DirtyRange>,
) -> Vec<DirtyRange> {
    let whole = DirtyRange {
        start: 0,
        count: len as u32,
    };
    if len == 0 || (dirty == 0 && !full) {
        return Vec::new();
    }
    if full || dirty >= len {
        return vec![whole];
    }
    let merged = runs();
    let covered: usize = merged.iter().map(|range| range.count as usize).sum();
    if covered * 2 >= len {
        vec![whole]
    } else {
        merged
    }
}
