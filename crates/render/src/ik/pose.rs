//! Device pose hand-off of a GPU ragdoll chain into the IK pass's side-data
//! region: the source record the extraction attaches to a root's entry and
//! the GPU→GPU copies the pre-pass records before the solve.

use super::{IkDraw, WORD_BYTES};

/// Device-resident ragdoll pose of one skeleton root, staged as a hot lane by
/// the chain's owner (the app's GPU ragdoll system) and attached to the root's
/// [`IkEntry`](super::IkEntry) by the extraction: the producer's pose buffer,
/// the byte offset of its first record and the joint count, in the
/// [`IkRagdollJoint`](ornis_animation::IkRagdollJoint) layout of the IK pass.
///
/// [`IkDraw::record_ragdoll_pose`] copies it GPU→GPU into the side-data region
/// before the solve, so the pose never comes back to the CPU. The lane is
/// native-only at the store (wgpu handles are `!Send` on wasm), exactly like
/// the renderer's GPU resources.
#[derive(Debug, Clone, PartialEq)]
pub struct RagdollPoseSource {
    /// The chain owner's pose buffer (`COPY_SRC`).
    pub source: wgpu::Buffer,
    /// Byte offset of the first pose record (4-byte aligned).
    pub source_offset: u64,
    /// Pose records, one per skeleton joint.
    pub joints: u32,
}

impl RagdollPoseSource {
    /// Whether this source overwrites exactly the `joints` pose records of an
    /// IK entry, at an offset the GPU copy accepts: the extraction's admission
    /// check before attaching it to a root. The range is checked here too, so
    /// a source that shrank after staging is never attached.
    pub fn fits(&self, joints: u32) -> bool {
        if self.joints != joints || joints == 0 || !self.source_offset.is_multiple_of(WORD_BYTES) {
            return false;
        }
        let size =
            u64::from(joints) * u64::from(ornis_animation::IK_RAGDOLL_JOINT_WORDS) * WORD_BYTES;
        self.source_offset
            .checked_add(size)
            .is_some_and(|end| end <= self.source.size())
    }
}

impl IkDraw {
    /// Records a GPU→GPU copy of `joints` ragdoll pose records from `source`
    /// into the side-data region of this draw: the hand-off point for a
    /// device-resident ragdoll chain. The chain's owner records this after
    /// its own dispatch and before [`IkCompute::record`](super::IkCompute::record)
    /// consumes the pass, so the pose never comes back to the CPU; `source`
    /// stays the producer's buffer.
    ///
    /// `source_offset` and the destination offset are 4-byte aligned;
    /// `source` needs `COPY_SRC` (the side-data buffer has `COPY_DST`).
    /// Returns `false` (recording nothing) when no ragdoll region was
    /// staged, `joints` does not fit it, or the source range is out of
    /// bounds.
    pub fn record_ragdoll_pose(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        source: &wgpu::Buffer,
        source_offset: u64,
        joints: u32,
    ) -> bool {
        let size =
            u64::from(joints) * u64::from(ornis_animation::IK_RAGDOLL_JOINT_WORDS) * WORD_BYTES;
        if size == 0 || size > self.ragdoll_words * WORD_BYTES {
            return false;
        }
        // A wrapping `offset + size` would pass the bound check of an
        // oversized offset; the contract is `false` on any out-of-range copy.
        let Some(end) = source_offset.checked_add(size) else {
            return false;
        };
        if !source_offset.is_multiple_of(WORD_BYTES) || end > source.size() {
            return false;
        }
        encoder.copy_buffer_to_buffer(
            source,
            source_offset,
            &self.buffers.slots,
            self.ragdoll_offset(),
            size,
        );
        true
    }

    /// Records the staged device pose ([`Self::ragdoll_pose`]) into the
    /// side-data region, if the root's chain owner staged one: the hand-off
    /// [`IkCompute::record`](super::IkCompute::record) relies on, so the
    /// kernel blends the GPU pose instead of the CPU-packed one. Returns
    /// whether a copy was recorded.
    pub fn record_ragdoll_source(&self, encoder: &mut wgpu::CommandEncoder) -> bool {
        let Some(pose) = &self.ragdoll_pose else {
            return false;
        };
        self.record_ragdoll_pose(encoder, &pose.source, pose.source_offset, pose.joints)
    }
}
