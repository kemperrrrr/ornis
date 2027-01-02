//! Concatenates one staged root's scratch, side data and static word blocks.
//!
//! Static blocks stay on last frame's words while every staged root still
//! matches. Scratch keeps its length; node records are the only host words
//! copied into it.

use super::IkEntry;
use super::crowd_pack::META_LOCALS_OFFSET;
use super::crowd_pack::Packed;
use super::{META_MODELS_OFFSET, META_NODE_OFFSET, META_SLOT_LIST_OFFSET, WORD_BYTES};

/// Word of the skeleton block offset inside a root record.
const META_SKELETON_OFFSET: u32 = 17;
/// Word of the effector block offset inside a root record.
const META_EFFECTOR_OFFSET: u32 = 19;

/// Records scratch length and copies node words when the root has any.
pub(super) fn append_scratch(
    packed: &mut Packed,
    scratch_words: u32,
    roots: &[u32],
    nodes: &[u32],
) {
    let scratch_words = scratch_words.max(nodes.len() as u32);
    let scratch_at = packed.scratch_words as usize;
    packed.scratch_words = packed.scratch_words.saturating_add(scratch_words);
    if nodes.is_empty() {
        return;
    }
    packed.scratch_nodes = true;
    packed.scratch.resize(packed.scratch_words as usize, 0);
    let node_offset = roots.get(META_NODE_OFFSET as usize).copied().unwrap_or(0) as usize;
    let node_at = scratch_at + node_offset;
    let node_end = (node_at + nodes.len()).min(packed.scratch.len());
    if node_at < packed.scratch.len() {
        packed.scratch[node_at..node_end].copy_from_slice(&nodes[..node_end - node_at]);
    }
}

/// Appends the palette slot list and any ragdoll records.
pub(super) fn append_side(packed: &mut Packed, entry: &IkEntry, slots: &[u32], side: u32) {
    let slot_count = slots.len() as u32;
    push_side(packed, slots, &entry.ragdoll);
    if let Some(pose) = &entry.ragdoll_pose {
        let offset = u64::from(side + slot_count) * WORD_BYTES;
        packed.ragdoll.push((pose.clone(), offset));
    }
}

/// Appends a static block, or keeps the previous frame's words while they match.
pub(super) fn push_static(
    reuse: &mut bool,
    block: &mut Vec<u32>,
    previous: &[u32],
    words: &mut u32,
    next: &[u32],
) {
    let at = *words as usize;
    let end = at + next.len();
    if *reuse && previous.get(at..end) == Some(next) {
        *words = u32::try_from(end).unwrap_or(u32::MAX);
        return;
    }
    if *reuse {
        block.extend_from_slice(previous.get(..at).unwrap_or(&[]));
        *reuse = false;
    }
    block.extend_from_slice(next);
    *words = u32::try_from(block.len()).unwrap_or(u32::MAX);
}

/// Crowd bases added to one root record's block offsets.
pub(super) struct BlockBases {
    pub(super) locals: u32,
    pub(super) skeleton: u32,
    pub(super) models: u32,
    pub(super) effectors: u32,
    pub(super) side: u32,
}

/// Rebases one root record onto the crowd block offsets.
pub(super) fn rebase(roots: &mut [u32], bases: BlockBases) {
    for meta in roots.chunks_exact_mut(ornis_animation::IK_ROOT_META_WORDS as usize) {
        add(meta, META_LOCALS_OFFSET, bases.locals);
        add(meta, META_SKELETON_OFFSET, bases.skeleton);
        add(meta, META_MODELS_OFFSET, bases.models);
        add(meta, META_EFFECTOR_OFFSET, bases.effectors);
        add(meta, META_SLOT_LIST_OFFSET, bases.side);
    }
}

pub(super) fn add_record(roots: &mut [u32], record: usize, word: u32, base: u32) {
    if let Some(meta) = roots.get_mut(record..) {
        add(meta, word, base);
    }
}

fn push_side(packed: &mut Packed, slots: &[u32], ragdoll: &[u32]) {
    let at = packed.side_words as usize;
    let mid = at + slots.len();
    let end = mid + ragdoll.len();
    if packed.static_reuse
        && packed.prev_side.get(at..mid) == Some(slots)
        && packed.prev_side.get(mid..end) == Some(ragdoll)
    {
        packed.side_words = u32::try_from(end).unwrap_or(u32::MAX);
        return;
    }
    if packed.static_reuse {
        packed
            .side
            .extend_from_slice(packed.prev_side.get(..at).unwrap_or(&[]));
        packed.static_reuse = false;
    }
    packed.side.extend_from_slice(slots);
    packed.side.extend_from_slice(ragdoll);
    packed.side_words = u32::try_from(packed.side.len()).unwrap_or(u32::MAX);
}

fn add(meta: &mut [u32], word: u32, base: u32) {
    if let Some(slot) = meta.get_mut(word as usize) {
        *slot = slot.saturating_add(base);
    }
}
