//! One root's packed GPU-IK inputs and their staging-time slot resolution.

use super::{
    META_NODE_COUNT, META_NODE_OFFSET, META_PALETTE_SLOT, META_SLOT_COUNT, META_SLOT_LIST_OFFSET,
};
use ornis_animation::{
    IK_BASE_PULL_WORDS, IK_EFFECTOR_WORDS, IK_JOINT_LOCAL_WORDS, IK_RAGDOLL_JOINT_WORDS,
    IK_ROOT_META_WORDS, IK_SKELETON_JOINT_WORDS,
};

/// One root's packed GPU-IK inputs, staged by the extraction.
///
/// Word layouts are the records of `ornis_animation::ik_gpu`; every block
/// is concatenated in root order and addressed by the offsets in its
/// [`IkRootMeta`](ornis_animation::IkRootMeta) record.
#[derive(Debug, Clone, PartialEq)]
pub struct IkEntry {
    /// Per-root dispatch records ([`IK_ROOT_META_WORDS`] words each).
    pub roots: Vec<u32>,
    /// Pre-IK local pose records ([`IK_JOINT_LOCAL_WORDS`] words each).
    pub locals: Vec<u32>,
    /// Skeleton topology records ([`IK_SKELETON_JOINT_WORDS`] words each).
    pub skeleton: Vec<u32>,
    /// Packed effector records ([`IK_EFFECTOR_WORDS`] words each).
    pub effectors: Vec<u32>,
    /// Ragdoll blend records ([`IK_RAGDOLL_JOINT_WORDS`]
    /// words each, indexed by joint): staged only when the root opts into
    /// [`RagdollCompute::Gpu`](ornis_animation::RagdollCompute) and the blend
    /// is packable. Empty otherwise; the root record's
    /// [`META_RAGDOLL_ENABLED`](super::META_RAGDOLL_ENABLED) flag then stays
    /// `0`.
    ///
    /// They ride the side-data buffer after the palette slot list (binding 6),
    /// so the per-object buffer keeps binding 7 for the attach patch.
    pub ragdoll: Vec<u32>,
    /// Device-resident pose of a GPU ragdoll chain that overwrites
    /// [`Self::ragdoll`] GPU→GPU before the solve (the handler is
    /// [`IkDraw::record_ragdoll_pose`](super::IkDraw::record_ragdoll_pose)):
    /// the chain's owner stages one [`RagdollPoseSource`](super::RagdollPoseSource)
    /// per skeleton root, and the extraction attaches it here when it fits
    /// the packed region. `None` keeps the CPU-packed blend.
    pub ragdoll_pose: Option<super::RagdollPoseSource>,
    /// Node and attachment records appended to the solver scratch
    /// ([`IK_NODE_WORDS`](ornis_animation::IK_NODE_WORDS) /
    /// [`IK_ATTACH_WORDS`](ornis_animation::IK_ATTACH_WORDS) each): the
    /// pre-solved node inputs, the kernel's node global-TRS output and the
    /// attached objects' records.
    pub nodes: Vec<u32>,
    /// Hierarchy node of each node record, in record order (parent records
    /// precede their children). Extraction-only: the kernel addresses records
    /// by index.
    pub node_entities: Vec<ornis_core::Entity>,
    /// Entity each attachment record places, parallel to the attachment
    /// records in [`Self::nodes`] (in record order). Staging resolves them to
    /// their final per-object slot, which the extraction can only predict.
    pub attach_targets: Vec<ornis_core::Entity>,
    /// Solver scratch words the records address.
    pub scratch_words: u32,
    /// Number of root records (the dispatch size).
    pub root_count: u32,
    /// Skeleton root the record belongs to: the per-root buffer cache key and
    /// the grouping identity across a root's meshes.
    pub root: ornis_core::Entity,
    /// When set, the sample pass writes [`Self::locals`] on the GPU and the
    /// host skips the per-frame pose upload.
    pub sample_from_gpu: bool,
    /// Joint offset of this root inside the sample locals buffer.
    pub sample_joint_offset: u32,
    /// Allocation identity of the skeleton [`Self::skeleton`] was packed
    /// from: a matching key skips re-comparing the packed skeleton words.
    pub skeleton_key: SkeletonKey,
}

/// Allocation identity of the [`Skeleton`](ornis_animation::Skeleton) an
/// [`IkEntry`] was packed from.
///
/// Two keys are equal when the skeleton's parent, inverse-bind and rest
/// buffers are the same allocations with the same joint count; the packed
/// skeleton words are then unchanged. A different allocation falls back to
/// comparing the packed words, so a rebuilt skeleton with equal words still
/// matches. The source `Arc`s stay alive in the key: their addresses cannot
/// be reused by a replacement skeleton, and `Arc::make_mut` clones instead
/// of mutating the arrays behind the cache's back.
#[derive(Debug, Clone, Default)]
pub struct SkeletonKey {
    parents: std::sync::Arc<[Option<ornis_animation::JointId>]>,
    inverse_bind: std::sync::Arc<[glam::Mat4]>,
    rest: std::sync::Arc<[ornis_animation::JointTrs]>,
    joints: usize,
}

impl PartialEq for SkeletonKey {
    fn eq(&self, other: &Self) -> bool {
        self.joints == other.joints
            && std::sync::Arc::ptr_eq(&self.parents, &other.parents)
            && std::sync::Arc::ptr_eq(&self.inverse_bind, &other.inverse_bind)
            && std::sync::Arc::ptr_eq(&self.rest, &other.rest)
    }
}

impl Eq for SkeletonKey {}

impl SkeletonKey {
    /// Key of `skeleton`.
    pub fn of(skeleton: &ornis_animation::Skeleton) -> Self {
        Self {
            parents: std::sync::Arc::clone(&skeleton.parents),
            inverse_bind: std::sync::Arc::clone(&skeleton.inverse_bind),
            rest: std::sync::Arc::clone(&skeleton.rest),
            joints: skeleton.parents.len(),
        }
    }
}

impl IkEntry {
    /// The node/attachment words with every attachment slot resolved through
    /// `slots` (entity → final per-object slot).
    ///
    /// The extraction can only predict the custom slots (they follow the
    /// sphere instances in staged order); staging knows which entries were
    /// actually drawn, so it patches the records here. Attachments whose
    /// target did not stage are dropped (their node record counts shrink), so
    /// the pass never writes a slot that belongs to another object.
    pub fn nodes_with_slots(
        &self,
        slots: &std::collections::HashMap<ornis_core::Entity, u32>,
    ) -> Vec<u32> {
        use ornis_animation::{
            IK_ATTACH_SLOT, IK_ATTACH_WORDS, IK_NODE_ATTACH_COUNT, IK_NODE_ATTACH_OFFSET,
            IK_NODE_WORDS,
        };
        let node_count = self
            .roots
            .get(META_NODE_COUNT as usize)
            .copied()
            .unwrap_or(0) as usize;
        if node_count == 0 || self.attach_targets.is_empty() {
            return self.nodes.clone();
        }
        let node_words = node_count * IK_NODE_WORDS as usize;
        if self.nodes.len() < node_words {
            return self.nodes.clone();
        }
        let node_offset = self
            .roots
            .get(META_NODE_OFFSET as usize)
            .copied()
            .unwrap_or(0);
        let mut out: Vec<u32> = self.nodes[..node_words].to_vec();
        let mut target = 0usize;
        for node in 0..node_count {
            let record = node * IK_NODE_WORDS as usize;
            // The record stores the absolute scratch offset; the words here
            // start at the node block.
            let offset = (self.nodes[record + IK_NODE_ATTACH_OFFSET as usize] as usize)
                .saturating_sub(node_offset as usize);
            let count = self.nodes[record + IK_NODE_ATTACH_COUNT as usize] as usize;
            let first = out.len();
            for attach in 0..count {
                let source = offset + attach * IK_ATTACH_WORDS as usize;
                let resolved = self
                    .attach_targets
                    .get(target)
                    .and_then(|entity| slots.get(entity))
                    .copied();
                target += 1;
                let Some(slot) = resolved else {
                    continue;
                };
                let start = source.min(self.nodes.len());
                let end = (source + IK_ATTACH_WORDS as usize).min(self.nodes.len());
                let mut words = self.nodes[start..end].to_vec();
                words.resize(IK_ATTACH_WORDS as usize, 0);
                words[IK_ATTACH_SLOT as usize] = slot;
                out.extend_from_slice(&words);
            }
            let kept = (out.len() - first) / IK_ATTACH_WORDS as usize;
            out[record + IK_NODE_ATTACH_OFFSET as usize] = node_offset + first as u32;
            out[record + IK_NODE_ATTACH_COUNT as usize] = kept as u32;
        }
        out
    }
}

impl Default for IkEntry {
    fn default() -> Self {
        Self {
            roots: Vec::new(),
            locals: Vec::new(),
            skeleton: Vec::new(),
            effectors: Vec::new(),
            ragdoll: Vec::new(),
            ragdoll_pose: None,
            nodes: Vec::new(),
            node_entities: Vec::new(),
            attach_targets: Vec::new(),
            scratch_words: 0,
            root_count: 0,
            root: ornis_core::Entity::new(0),
            sample_from_gpu: false,
            sample_joint_offset: 0,
            skeleton_key: SkeletonKey::default(),
        }
    }
}

const _: () = {
    // The record widths come from the animation contract; the kernel crate
    // repeats them in its own layout module and the parity test compares the
    // two WGSL-visible sides.
    assert!(IK_JOINT_LOCAL_WORDS == 12);
    assert!(IK_RAGDOLL_JOINT_WORDS == 12);
    assert!(IK_EFFECTOR_WORDS == 16);
    assert!(IK_SKELETON_JOINT_WORDS == 20);
    assert!(IK_ROOT_META_WORDS == 32);
    assert!(IK_BASE_PULL_WORDS == 4);
    assert!(ornis_animation::IK_NODE_WORDS == 36);
    assert!(ornis_animation::IK_ATTACH_WORDS == 20);
};

/// Copies root words and patches their staged palette-slot metadata.
pub(super) fn stage_roots(entry: &IkEntry, slots: &[u32]) -> Vec<u32> {
    let mut roots = entry.roots.clone();
    stage_roots_in_place(&mut roots, slots);
    roots
}

/// Patches palette-slot metadata on root words already copied for staging.
pub(super) fn stage_roots_in_place(roots: &mut [u32], slots: &[u32]) {
    if let Some(first) = slots.first() {
        // The slot list lives in its own binding, so its offset is zero.
        if let Some(count) = roots.get_mut(META_SLOT_COUNT as usize) {
            *count = slots.len() as u32;
        }
        if let Some(offset) = roots.get_mut(META_SLOT_LIST_OFFSET as usize) {
            *offset = 0;
        }
        if let Some(slot) = roots.get_mut(META_PALETTE_SLOT as usize) {
            *slot = *first;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ornis_animation::{JointId, JointTrs, Skeleton};

    fn sample_skeleton() -> Skeleton {
        Skeleton::new(
            vec![None, Some(JointId::from_raw(0))],
            vec![glam::Mat4::IDENTITY; 2],
            vec!["root".to_string(), "child".to_string()],
        )
        .with_rest(vec![JointTrs::IDENTITY; 2])
    }

    #[test]
    fn skeleton_key_keeps_source_allocations_alive_after_drop() {
        let skeleton = sample_skeleton();
        let key = SkeletonKey::of(&skeleton);
        let parents = std::sync::Arc::as_ptr(&skeleton.parents);
        let inverse_bind = std::sync::Arc::as_ptr(&skeleton.inverse_bind);
        let rest = std::sync::Arc::as_ptr(&skeleton.rest);
        drop(skeleton);
        let replacement = sample_skeleton();
        assert_ne!(key, SkeletonKey::of(&replacement));
        assert_ne!(std::sync::Arc::as_ptr(&replacement.parents), parents);
        assert_ne!(
            std::sync::Arc::as_ptr(&replacement.inverse_bind),
            inverse_bind
        );
        assert_ne!(std::sync::Arc::as_ptr(&replacement.rest), rest);
    }

    #[test]
    fn skeleton_key_detects_arc_make_mut_mutation() {
        let mut skeleton = sample_skeleton();
        let key = SkeletonKey::of(&skeleton);
        std::sync::Arc::make_mut(&mut skeleton.inverse_bind)[1] =
            glam::Mat4::from_translation(glam::Vec3::Y);
        assert_ne!(key, SkeletonKey::of(&skeleton));
    }
}
