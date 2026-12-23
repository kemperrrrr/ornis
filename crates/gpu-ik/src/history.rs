//! Per-object model history rotation of the IK pre-pass.
//!
//! The node stage patches attached objects' per-object models on the GPU
//! after the host staged them, so the host can no longer rebuild
//! `previous_model` from the CPU reference for those slots. This pass keeps
//! one model matrix per per-object slot on the GPU instead: before the solve
//! it copies the last published model into every record's `previous_model`,
//! after the attach pass it publishes the solved model as next frame's
//! history.
//!
//! The source buffer carries the slot count, an order flag and a mapping of
//! current dense slot → dense slot at publication. When the dense slot order
//! did not change, history slot `i` belongs to the entity at slot `i` and the
//! previous-model copy is the identity. When it changed, the mapping restores
//! the per-entity correspondence: slot `i`'s previous model is the history of
//! the slot its entity occupied at the last publication (which may be older
//! than the previous frame), or the copy is skipped when the entity has no
//! published history (the CPU-staged previous model stays). The publish then
//! re-aligns the history to the new order.
//!
//! Both entries are part of the `ornis-gpu-ik` artifact (`--entry all`).

use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::ReadWrite;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::StorageAccess;
use ornis_gpu_shader::gpu_entry;

use crate::layout::{
    HISTORY_SLOT_NONE, HISTORY_SOURCE_COUNT, HISTORY_SOURCE_MAPPING, HISTORY_SOURCE_ORDER_KEPT,
    PER_OBJECT_MODEL, PER_OBJECT_PREVIOUS_MODEL, PER_OBJECT_WORDS,
};

/// Words of one model matrix (four `vec4` columns).
pub const MATRIX_WORDS: u32 = 16;

/// Copies one matrix from `source` into `dest`: both are word-addressed
/// storage and the matrix occupies [`MATRIX_WORDS`] words.
// qual:allow(test_quality, untested) reason: "shader helper; the render history gate runs the generated WGSL on a device against the CPU copies"
fn copy_matrix<const S: u32, const D: u32, A: StorageAccess>(
    source: &Storage<u32, 0, S, A>,
    source_at: u32,
    dest: &Storage<u32, 0, D, ReadWrite>,
    dest_at: u32,
) {
    let mut word = 0u32;
    while word < MATRIX_WORDS {
        dest.store(dest_at + word, source.load(source_at + word));
        word += 1;
    }
}

/// Rotates the history of slot `id`: history → previous model (identity or
/// through the mapping when the dense order changed), or model → history when
/// `publish` is set.
// qual:allow(test_quality, untested) reason: "shader helper; the render history gate runs the generated WGSL on a device against the CPU copies"
fn rotate<const S: u32, const H: u32, const P: u32>(
    id: u32,
    source: &Storage<u32, 0, S>,
    history: &Storage<u32, 0, H, ReadWrite>,
    per_objects: &Storage<u32, 0, P, ReadWrite>,
    publish: u32,
) {
    if id >= source.load(HISTORY_SOURCE_COUNT) {
        return;
    }
    if publish != 0 {
        copy_matrix(
            per_objects,
            id * PER_OBJECT_WORDS + PER_OBJECT_MODEL,
            history,
            id * MATRIX_WORDS,
        );
    } else if source.load(HISTORY_SOURCE_ORDER_KEPT) == 0 {
        copy_matrix(
            history,
            id * MATRIX_WORDS,
            per_objects,
            id * PER_OBJECT_WORDS + PER_OBJECT_PREVIOUS_MODEL,
        );
    } else {
        // The dense order changed: the mapping names the slot this slot's
        // entity occupied at publication, or the sentinel when the entity has
        // no history (a new one, or one past the published block).
        let from = source.load(HISTORY_SOURCE_MAPPING + id);
        if from != HISTORY_SLOT_NONE {
            copy_matrix(
                history,
                from * MATRIX_WORDS,
                per_objects,
                id * PER_OBJECT_WORDS + PER_OBJECT_PREVIOUS_MODEL,
            );
        }
    }
}

/// Copies the per-object history into `previous_model` for every slot: the
/// identity when the dense order is unchanged, the source's slot mapping
/// when it changed (the source's order flag decides).
#[gpu_entry(compute(threads(64)))]
pub fn cs_main_history_previous(
    id: u32,
    #[gpu(storage_buffer, group = 0, binding = 0, read_only)] source: Storage<u32>,
    #[gpu(storage_buffer, group = 0, binding = 4)] history: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 7)] per_objects: Storage<u32, ReadWrite>,
) {
    rotate(id, &source, &history, &per_objects, 0);
}

/// Publishes the solved per-object models as next frame's history.
#[gpu_entry(compute(threads(64)))]
pub fn cs_main_history_publish(
    id: u32,
    #[gpu(storage_buffer, group = 0, binding = 0, read_only)] source: Storage<u32>,
    #[gpu(storage_buffer, group = 0, binding = 4)] history: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 7)] per_objects: Storage<u32, ReadWrite>,
) {
    rotate(id, &source, &history, &per_objects, 1);
}
