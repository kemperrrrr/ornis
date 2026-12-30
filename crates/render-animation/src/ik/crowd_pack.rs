//! Packs staged IK roots into one set of word blocks.
//!
//! Sampled roots keep the sample-scene locals offsets, so one copy fills the
//! shared locals buffer. Other blocks are concatenated as each root is staged
//! and the root records are rebased onto those blocks.

use super::IkEntry;
use super::{
    META_JOINT_COUNT, META_MODELS_OFFSET, META_NODE_OFFSET, META_SLOT_LIST_OFFSET, WORD_BYTES,
};
use ornis_animation::SAMPLE_JOINT_WORDS;

/// Word of the local-pose block offset inside a root record.
const META_LOCALS_OFFSET: u32 = 16;
/// Word of the skeleton block offset inside a root record.
const META_SKELETON_OFFSET: u32 = 17;
/// Word of the effector block offset inside a root record.
const META_EFFECTOR_OFFSET: u32 = 19;

/// Concatenated word blocks and the ragdoll copies that follow the upload.
pub(super) struct Packed {
    pub(super) roots: Vec<u32>,
    pub(super) locals: Vec<u32>,
    pub(super) skeleton: Vec<u32>,
    pub(super) effectors: Vec<u32>,
    pub(super) scratch: Vec<u32>,
    pub(super) side: Vec<u32>,
    pub(super) root_count: u32,
    pub(super) sample_copy_bytes: u64,
    pub(super) ragdoll: Vec<(super::RagdollPoseSource, u64)>,
    pub(super) palette_attaches: bool,
    /// Locals words covered by sampled roots, laid out like the sample scene.
    sample_words: u32,
    /// CPU locals, appended after the sample region once every root is staged.
    cpu_locals: Vec<u32>,
    /// Root-record starts whose locals offset is relative to [`Self::cpu_locals`].
    cpu_local_records: Vec<usize>,
}

impl Default for Packed {
    fn default() -> Self {
        Self::new()
    }
}

impl Packed {
    /// Empty pack for one crowd frame.
    pub(super) fn new() -> Self {
        Self {
            roots: Vec::new(),
            locals: Vec::new(),
            skeleton: Vec::new(),
            effectors: Vec::new(),
            scratch: Vec::new(),
            side: Vec::new(),
            root_count: 0,
            sample_copy_bytes: 0,
            ragdoll: Vec::new(),
            palette_attaches: false,
            sample_words: 0,
            cpu_locals: Vec::new(),
            cpu_local_records: Vec::new(),
        }
    }

    /// Appends one staged root. `roots` and `nodes` are already patched.
    pub(super) fn append(
        &mut self,
        entry: &IkEntry,
        mut roots: Vec<u32>,
        nodes: &[u32],
        slots: &[u32],
        palette_attaches: bool,
    ) {
        let record = self.roots.len();
        let locals = self.locals_offset(entry, &roots, record);
        let skeleton = self.skeleton.len() as u32;
        self.skeleton.extend_from_slice(&entry.skeleton);
        let effectors = self.effectors.len() as u32;
        self.effectors.extend_from_slice(&entry.effectors);
        let models = self.scratch.len() as u32;
        append_scratch(self, entry.scratch_words, &roots, nodes);
        let side = self.side.len() as u32;
        append_side(self, entry, slots, side);
        rebase(
            &mut roots,
            BlockBases {
                locals,
                skeleton,
                models,
                effectors,
                side,
            },
        );
        self.root_count = self.root_count.saturating_add(entry.root_count);
        self.roots.extend_from_slice(&roots);
        self.palette_attaches |= palette_attaches;
    }

    /// Places the sample region in front of the CPU locals and returns the pack.
    pub(super) fn finish(mut self) -> Self {
        let mut locals = vec![0; self.sample_words as usize];
        locals.append(&mut self.cpu_locals);
        for record in self.cpu_local_records.drain(..) {
            add_record(
                &mut self.roots,
                record,
                META_LOCALS_OFFSET,
                self.sample_words,
            );
        }
        self.sample_copy_bytes = u64::from(self.sample_words) * WORD_BYTES;
        self.locals = locals;
        self
    }

    fn locals_offset(&mut self, entry: &IkEntry, roots: &[u32], record: usize) -> u32 {
        if entry.sample_from_gpu {
            let joints = roots.get(META_JOINT_COUNT as usize).copied().unwrap_or(0);
            let end = entry
                .sample_joint_offset
                .saturating_add(joints)
                .saturating_mul(SAMPLE_JOINT_WORDS);
            self.sample_words = self.sample_words.max(end);
            entry.sample_joint_offset.saturating_mul(SAMPLE_JOINT_WORDS)
        } else {
            let at = self.cpu_locals.len() as u32;
            self.cpu_locals.extend_from_slice(&entry.locals);
            self.cpu_local_records.push(record);
            at
        }
    }
}

fn append_scratch(packed: &mut Packed, scratch_words: u32, roots: &[u32], nodes: &[u32]) {
    let scratch_words = scratch_words.max(nodes.len() as u32);
    let scratch_at = packed.scratch.len();
    packed
        .scratch
        .resize(scratch_at + scratch_words as usize, 0);
    let node_offset = roots.get(META_NODE_OFFSET as usize).copied().unwrap_or(0) as usize;
    let node_at = scratch_at + node_offset;
    let node_end = (node_at + nodes.len()).min(packed.scratch.len());
    if node_at < packed.scratch.len() {
        packed.scratch[node_at..node_end].copy_from_slice(&nodes[..node_end - node_at]);
    }
}

fn append_side(packed: &mut Packed, entry: &IkEntry, slots: &[u32], side: u32) {
    let slot_count = slots.len() as u32;
    packed.side.extend_from_slice(slots);
    packed.side.extend_from_slice(&entry.ragdoll);
    if let Some(pose) = &entry.ragdoll_pose {
        let offset = u64::from(side + slot_count) * WORD_BYTES;
        packed.ragdoll.push((pose.clone(), offset));
    }
}

/// Crowd bases added to one root record's block offsets.
struct BlockBases {
    locals: u32,
    skeleton: u32,
    models: u32,
    effectors: u32,
    side: u32,
}

fn rebase(roots: &mut [u32], bases: BlockBases) {
    for meta in roots.chunks_exact_mut(ornis_animation::IK_ROOT_META_WORDS as usize) {
        add(meta, META_LOCALS_OFFSET, bases.locals);
        add(meta, META_SKELETON_OFFSET, bases.skeleton);
        add(meta, META_MODELS_OFFSET, bases.models);
        add(meta, META_EFFECTOR_OFFSET, bases.effectors);
        add(meta, META_SLOT_LIST_OFFSET, bases.side);
    }
}

fn add(meta: &mut [u32], word: u32, base: u32) {
    if let Some(slot) = meta.get_mut(word as usize) {
        *slot = slot.saturating_add(base);
    }
}

fn add_record(roots: &mut [u32], record: usize, word: u32, base: u32) {
    if let Some(meta) = roots.get_mut(record..) {
        add(meta, word, base);
    }
}
