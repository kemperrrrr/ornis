//! The test's dispatch sizing entry ([`cs_main_hiz_args`]): one
//! `dispatch_workgroups_indirect` record per LOD level, covering that
//! level's candidates only.
//!
//! A level's candidate region holds a slot for every instance of the
//! culler, but a frame lists only the visible ones. Each phase of the test
//! is dispatched per level from the record this entry writes from the
//! level's candidate count — the culler's in the first phase, the deferred
//! count in the second — instead of over the whole region.

use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::ReadWrite;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::gpu_entry;

use crate::{COUNT_WORD_FIELD, OcclusionParams};

/// Words of one `dispatch_workgroups_indirect` record: `x`, `y`, `z`.
pub const DISPATCH_WORDS: u32 = 3;
/// Words between two LOD levels' args records in a candidate args buffer
/// (the culler's 256-byte level stride).
pub const LEVEL_WORDS: u32 = 64;
/// Invocations per workgroup of [`crate::cs_main_hiz`].
pub const TEST_WORKGROUP: u32 = 64;
/// Largest workgroup count per dispatch dimension every device supports
/// (the WebGPU default limit).
pub const GROUP_LIMIT: u32 = 65_535;

/// Workgroups of [`TEST_WORKGROUP`] invocations along `x` that cover
/// `count` candidates, at most [`GROUP_LIMIT`].
#[must_use]
pub fn test_groups(count: u32) -> u32 {
    let groups = count.div_ceil(TEST_WORKGROUP);
    if groups < GROUP_LIMIT {
        groups
    } else {
        GROUP_LIMIT
    }
}

/// The word of LOD level `level`'s candidate count in its args buffer,
/// the count's word in a level record being `count_word`.
#[must_use]
pub fn level_count_word(level: u32, count_word: u32) -> u32 {
    level * LEVEL_WORDS + count_word
}

/// Sizes one phase's test dispatch of LOD level `id`: [`test_groups`] of
/// the level's candidate count along `x`, into dispatch record `id`. A
/// level past the dispatch buffer is skipped, a count past the args
/// buffer sizes no workgroup.
///
/// Bindings: `0` the phase's [`OcclusionParams`] (its count word), `1` the
/// whole candidate args buffer (every level's record), `2` the dispatch
/// records, one per level. The host dispatches one workgroup.
#[gpu_entry(compute(threads(64)))]
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main_hiz_args")]`.
pub fn cs_main_hiz_args(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<OcclusionParams>,
    #[gpu(storage_buffer, group = 0, binding = 1, read_only)] counts: Storage<u32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 2)] dispatch: Storage<u32, ReadWrite>,
) {
    let count_word = params.field_u32::<COUNT_WORD_FIELD>();
    let at = id * DISPATCH_WORDS;
    if at + DISPATCH_WORDS > dispatch.len() {
        return;
    }
    let word = level_count_word(id, count_word);
    let groups = if word < counts.len() {
        test_groups(counts.load(word))
    } else {
        0
    };
    dispatch.store(at, groups);
    dispatch.store(at + 1, 1);
    dispatch.store(at + 2, 1);
}

#[cfg(test)]
mod tests;
