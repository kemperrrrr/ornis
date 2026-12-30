//! Shared IK buffers for every staged root of one frame.
//!
//! One upload, one bind group and one locals copy replace the per-root
//! buffer set. Each root record keeps absolute offsets into the shared
//! blocks, so the kernel stays one invocation per root.

use super::crowd_pack::{Packed, PackedCapacity};
use super::stage::IkBuffers;
use super::{IkBufferCache, IkEntry, RagdollPoseSource, Shared, WORD_BYTES};

/// Placeholder buffers of a deferred draw: roots, locals, skeleton, effectors,
/// scratch and side data.
const PLACEHOLDER_BUFFERS: usize = 6;

/// Frame staging for one crowd. The reused GPU buffers live beside this state.
#[derive(Default)]
pub(super) struct CrowdState {
    /// When set, [`IkBufferCache::stage_group`] keeps CPU words and skips the
    /// per-root upload.
    pub(super) defer: bool,
    pack: Packed,
    placeholder: Option<Shared<IkBuffers>>,
    live: Option<IkCrowd>,
    buffers: super::crowd_upload::CrowdBuffers,
    /// Capacities of the previous pack, reused so a steady crowd does not
    /// grow its word blocks every frame.
    pack_capacity: PackedCapacity,
    /// Last frame's skeleton, effector and side words. A steady crowd keeps
    /// them instead of concatenating the same blocks again.
    prev_skeleton: Vec<u32>,
    prev_effectors: Vec<u32>,
    prev_side: Vec<u32>,
    prev_scratch: Vec<u32>,
    prev_skeleton_keys: Vec<(usize, usize)>,
}

/// Uploaded crowd of one frame: shared buffers and the dispatches that read them.
#[derive(Clone)]
pub struct IkCrowd {
    pub(super) buffers: IkBuffers,
    /// Root records in the shared roots buffer.
    pub root_count: u32,
    /// Sample-locals bytes to copy into the shared locals buffer. Zero when
    /// every root uploads CPU locals.
    pub(super) sample_copy_bytes: u64,
    pub(super) ragdoll: Vec<(RagdollPoseSource, u64)>,
    /// Whether any root has a palette attach target.
    pub palette_attaches: bool,
}

impl IkCrowd {
    /// Shared buffers of this crowd.
    pub fn buffers(&self) -> &IkBuffers {
        &self.buffers
    }

    /// Copies the sample locals of the whole scene into the shared locals
    /// buffer. Roots that were not sampled already have CPU locals uploaded.
    pub fn copy_sample_locals(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        sample_locals: &wgpu::Buffer,
    ) {
        let bytes = self
            .sample_copy_bytes
            .min(sample_locals.size())
            .min(self.buffers.locals.size());
        if bytes == 0 {
            return;
        }
        encoder.copy_buffer_to_buffer(sample_locals, 0, &self.buffers.locals, 0, bytes);
    }

    /// Copies each staged device ragdoll pose into the shared side-data buffer.
    pub fn record_ragdoll(&self, encoder: &mut wgpu::CommandEncoder) {
        for (pose, offset) in &self.ragdoll {
            let size = u64::from(pose.joints)
                * u64::from(ornis_animation::IK_RAGDOLL_JOINT_WORDS)
                * WORD_BYTES;
            if size == 0 {
                continue;
            }
            encoder.copy_buffer_to_buffer(
                &pose.source,
                pose.source_offset,
                &self.buffers.slots,
                *offset,
                size,
            );
        }
    }
}

impl CrowdState {
    /// Appends one staged root and returns the shared placeholder buffers.
    pub(super) fn stage(
        &mut self,
        device: &wgpu::Device,
        entry: &IkEntry,
        nodes: &[u32],
        slots: &[u32],
        palette_attaches: bool,
    ) -> Shared<IkBuffers> {
        self.pack.append(entry, nodes, slots, palette_attaches);
        self.placeholder
            .get_or_insert_with(|| {
                Shared::new(IkBuffers::with_sizes(
                    device,
                    &[IkBuffers::MIN_BYTES; PLACEHOLDER_BUFFERS],
                ))
            })
            .clone()
    }
}

impl IkBufferCache {
    /// Starts a crowd frame: later [`Self::stage_group`] calls keep CPU words
    /// and [`Self::upload_crowd`] writes the shared buffers once.
    pub fn begin_frame(&mut self) {
        self.crowd.defer = true;
        self.crowd.pack = Packed::with_capacity(self.crowd.pack_capacity);
        self.crowd.pack.reuse_static(
            std::mem::take(&mut self.crowd.prev_skeleton),
            std::mem::take(&mut self.crowd.prev_effectors),
            std::mem::take(&mut self.crowd.prev_side),
        );
        self.crowd
            .pack
            .reuse_scratch(std::mem::take(&mut self.crowd.prev_scratch));
        self.crowd
            .pack
            .reuse_skeleton_keys(std::mem::take(&mut self.crowd.prev_skeleton_keys));
        self.crowd.live = None;
    }

    /// Uploads every root staged since [`Self::begin_frame`] into shared buffers.
    /// Returns `None` when the frame staged no root.
    pub fn upload_crowd(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) -> Option<IkCrowd> {
        if self.crowd.pack.root_count == 0 {
            self.crowd.live = None;
            return None;
        }
        let packed = std::mem::take(&mut self.crowd.pack);
        self.crowd.pack_capacity = packed.capacity();
        let packed = packed.finish();
        self.crowd.prev_skeleton_keys = packed.skeleton_keys().to_vec();
        let crowd = self.crowd.buffers.upload(device, queue, &packed);
        self.crowd.prev_skeleton = packed.skeleton;
        self.crowd.prev_effectors = packed.effectors;
        self.crowd.prev_side = packed.side;
        self.crowd.prev_scratch = packed.scratch;
        self.crowd.live = Some(crowd.clone());
        Some(crowd)
    }

    /// Crowd uploaded for this frame, if [`Self::upload_crowd`] ran.
    pub fn crowd(&self) -> Option<IkCrowd> {
        self.crowd.live.clone()
    }
}
