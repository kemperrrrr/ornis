//! Packs staged IK roots into one set of word blocks.
//!
//! Sampled roots keep the sample-scene locals offsets, so one copy fills the
//! shared locals buffer. Other blocks are concatenated as each root is staged
//! and the root records are rebased onto those blocks.

use super::IkEntry;
use super::crowd_blocks::{
    BlockBases, add_record, append_scratch, append_side, push_static, rebase,
};
use super::{META_JOINT_COUNT, WORD_BYTES};
use ornis_animation::SAMPLE_JOINT_WORDS;

/// Word of the local-pose block offset inside a root record.
pub(super) const META_LOCALS_OFFSET: u32 = 16;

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
    /// Skeleton words staged so far. The block itself stays empty while it
    /// still matches [`Self::prev_skeleton`].
    skeleton_words: u32,
    /// Effector words staged so far.
    effector_words: u32,
    /// Side-data words staged so far.
    pub(super) side_words: u32,
    /// Scratch words staged so far.
    pub(super) scratch_words: u32,
    /// Previous frame's static blocks, reused while every staged root matches.
    prev_skeleton: Vec<u32>,
    prev_effectors: Vec<u32>,
    pub(super) prev_side: Vec<u32>,
    /// Whether the static blocks still match the previous frame.
    pub(super) static_reuse: bool,
    /// Whether any staged root copied node words into scratch.
    pub(super) scratch_nodes: bool,
    /// Skeleton allocation of each staged root, used to skip a word compare.
    skeleton_keys: Vec<(usize, usize)>,
    prev_skeleton_keys: Vec<(usize, usize)>,
}

/// Word-block capacities kept across crowd frames.
#[derive(Default, Clone, Copy)]
pub(super) struct PackedCapacity {
    roots: usize,
    skeleton: usize,
    effectors: usize,
    scratch: usize,
    side: usize,
    cpu_locals: usize,
}

impl Default for Packed {
    fn default() -> Self {
        Self::new()
    }
}

impl Packed {
    /// Empty pack for one crowd frame.
    pub(super) fn new() -> Self {
        Self::with_capacity(PackedCapacity::default())
    }

    /// Empty pack that keeps the previous frame's allocations.
    pub(super) fn with_capacity(capacity: PackedCapacity) -> Self {
        Self {
            roots: Vec::with_capacity(capacity.roots),
            locals: Vec::new(),
            skeleton: Vec::with_capacity(capacity.skeleton),
            effectors: Vec::with_capacity(capacity.effectors),
            scratch: Vec::with_capacity(capacity.scratch),
            side: Vec::with_capacity(capacity.side),
            root_count: 0,
            sample_copy_bytes: 0,
            ragdoll: Vec::new(),
            palette_attaches: false,
            sample_words: 0,
            cpu_locals: Vec::with_capacity(capacity.cpu_locals),
            cpu_local_records: Vec::new(),
            skeleton_words: 0,
            effector_words: 0,
            side_words: 0,
            scratch_words: 0,
            prev_skeleton: Vec::new(),
            prev_effectors: Vec::new(),
            prev_side: Vec::new(),
            static_reuse: false,
            scratch_nodes: false,
            skeleton_keys: Vec::new(),
            prev_skeleton_keys: Vec::new(),
        }
    }

    /// Reuses last frame's static blocks while the staged roots still match.
    pub(super) fn reuse_static(&mut self, skeleton: Vec<u32>, effectors: Vec<u32>, side: Vec<u32>) {
        self.static_reuse = !skeleton.is_empty();
        self.prev_skeleton = skeleton;
        self.prev_effectors = effectors;
        self.prev_side = side;
    }

    /// Reuses last frame's skeleton keys so a steady root skips the word compare.
    pub(super) fn reuse_skeleton_keys(&mut self, keys: Vec<(usize, usize)>) {
        self.prev_skeleton_keys = keys;
    }

    /// Skeleton keys staged this frame.
    pub(super) fn skeleton_keys(&self) -> &[(usize, usize)] {
        &self.skeleton_keys
    }

    /// Capacities to reuse on the next frame.
    pub(super) fn capacity(&self) -> PackedCapacity {
        PackedCapacity {
            roots: self.roots.capacity(),
            skeleton: self.skeleton.capacity(),
            effectors: self.effectors.capacity(),
            scratch: self.scratch.capacity(),
            side: self.side.capacity(),
            cpu_locals: self.cpu_locals.capacity().max(self.locals.capacity()),
        }
    }

    /// Appends one staged root. `roots` and `nodes` are already patched.
    pub(super) fn append(
        &mut self,
        entry: &IkEntry,
        nodes: &[u32],
        slots: &[u32],
        palette_attaches: bool,
    ) {
        let record = self.roots.len();
        let locals = self.locals_offset(entry, &entry.roots, record);
        let skeleton = self.skeleton_words;
        self.push_static_skeleton(&entry.skeleton);
        let effectors = self.effector_words;
        self.push_static_effectors(&entry.effectors);
        let models = self.scratch_words;
        append_scratch(self, entry.scratch_words, &entry.roots, nodes);
        let side = self.side_words;
        append_side(self, entry, slots, side);
        self.roots.extend_from_slice(&entry.roots);
        if let Some(record_words) = self.roots.get_mut(record..) {
            super::entry::stage_roots_in_place(record_words, slots);
            rebase(
                record_words,
                BlockBases {
                    locals,
                    skeleton,
                    models,
                    effectors,
                    side,
                },
            );
        }
        self.root_count = self.root_count.saturating_add(entry.root_count);
        self.palette_attaches |= palette_attaches;
    }

    /// Places the sample region in front of the CPU locals and returns the pack.
    pub(super) fn finish(mut self) -> Self {
        self.sample_copy_bytes = u64::from(self.sample_words) * WORD_BYTES;
        if self.cpu_locals.is_empty() {
            // The sample copy fills the whole locals block. The upload sizes
            // the buffer from `sample_copy_bytes` and skips the host write.
            self.locals.clear();
            self.seal_static();
            return self;
        }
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
        self.locals = locals;
        self.seal_static();
        self
    }

    fn push_static_skeleton(&mut self, words: &[u32]) {
        let key = (words.as_ptr() as usize, words.len());
        let index = self.skeleton_keys.len();
        self.skeleton_keys.push(key);
        if self.static_reuse && self.prev_skeleton_keys.get(index) == Some(&key) {
            self.skeleton_words = self
                .skeleton_words
                .saturating_add(u32::try_from(words.len()).unwrap_or(u32::MAX));
            return;
        }
        push_static(
            &mut self.static_reuse,
            &mut self.skeleton,
            &self.prev_skeleton,
            &mut self.skeleton_words,
            words,
        );
    }

    fn push_static_effectors(&mut self, words: &[u32]) {
        push_static(
            &mut self.static_reuse,
            &mut self.effectors,
            &self.prev_effectors,
            &mut self.effector_words,
            words,
        );
    }

    fn seal_static(&mut self) {
        if self.static_reuse
            && self.prev_skeleton.len() == self.skeleton_words as usize
            && self.prev_effectors.len() == self.effector_words as usize
            && self.prev_side.len() == self.side_words as usize
        {
            self.skeleton = std::mem::take(&mut self.prev_skeleton);
            self.effectors = std::mem::take(&mut self.prev_effectors);
            self.side = std::mem::take(&mut self.prev_side);
            self.fit_scratch();
            return;
        }
        if self.skeleton.len() != self.skeleton_words as usize {
            self.skeleton
                .extend_from_slice(&self.prev_skeleton[self.skeleton.len()..]);
        }
        if self.effectors.len() != self.effector_words as usize {
            self.effectors
                .extend_from_slice(&self.prev_effectors[self.effectors.len()..]);
        }
        if self.side.len() != self.side_words as usize {
            self.side
                .extend_from_slice(&self.prev_side[self.side.len()..]);
        }
        self.fit_scratch();
    }

    fn fit_scratch(&mut self) {
        if self.scratch.len() != self.scratch_words as usize {
            self.scratch.resize(self.scratch_words as usize, 0);
        }
    }

    /// Keeps last frame's scratch allocation so a steady crowd does not
    /// zero the workspace again. The kernel refills it from locals.
    pub(super) fn reuse_scratch(&mut self, scratch: Vec<u32>) {
        self.scratch = scratch;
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
