//! Shared IK buffers for every staged root of one frame.
//!
//! One upload, one bind group and one locals copy replace the per-root
//! buffer set. Each root record keeps absolute offsets into the shared
//! blocks, so the kernel stays one invocation per root.

use super::crowd_pack::Packed;
use super::stage::IkBuffers;
use super::{IkBufferCache, IkEntry, RagdollPoseSource, Shared, WORD_BYTES};

/// Frame staging and the reused crowd buffers.
#[derive(Default)]
pub(super) struct CrowdState {
    /// When set, [`IkBufferCache::stage_group`] keeps CPU words and skips the
    /// per-root upload.
    pub(super) defer: bool,
    pack: Packed,
    placeholder: Option<Shared<IkBuffers>>,
    live: Option<IkCrowd>,
    pub(super) roots: Option<(wgpu::Buffer, u64)>,
    pub(super) locals: Option<(wgpu::Buffer, u64)>,
    pub(super) skeleton: Option<(wgpu::Buffer, u64)>,
    pub(super) effectors: Option<(wgpu::Buffer, u64)>,
    pub(super) scratch: Option<(wgpu::Buffer, u64)>,
    pub(super) slots: Option<(wgpu::Buffer, u64)>,
    pub(super) uploaded_skeleton: Vec<u32>,
    pub(super) uploaded_effectors: Vec<u32>,
    pub(super) uploaded_side: Vec<u32>,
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
    /// Appends one staged root to the crowd pack.
    pub(super) fn stage(
        &mut self,
        entry: &IkEntry,
        roots: Vec<u32>,
        nodes: Vec<u32>,
        slots: &[u32],
        palette_attaches: bool,
    ) {
        self.pack
            .append(entry, roots, &nodes, slots, palette_attaches);
    }

    /// One shared placeholder so a deferred [`super::IkDraw`] still has buffers.
    pub(super) fn placeholder(&mut self, device: &wgpu::Device) -> Shared<IkBuffers> {
        self.placeholder
            .get_or_insert_with(|| Shared::new(IkBuffers::with_sizes(device, &[4, 4, 4, 4, 4, 4])))
            .clone()
    }
}

impl IkBufferCache {
    /// Starts a crowd frame: later [`Self::stage_group`] calls keep CPU words
    /// and [`Self::upload_crowd`] writes the shared buffers once.
    pub fn begin_frame(&mut self) {
        self.crowd.defer = true;
        self.crowd.pack = Packed::new();
        self.crowd.live = None;
    }

    /// Uploads every root staged since [`Self::begin_frame`] into shared buffers.
    /// Returns `None` when the frame staged no root.
    pub fn upload_crowd(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) -> Option<IkCrowd> {
        if self.crowd.pack.root_count == 0 {
            self.crowd.live = None;
            return None;
        }
        let packed = std::mem::take(&mut self.crowd.pack).finish();
        let crowd = self.crowd.upload(device, queue, packed);
        self.crowd.live = Some(crowd.clone());
        Some(crowd)
    }

    /// Crowd uploaded for this frame, if [`Self::upload_crowd`] ran.
    pub fn crowd(&self) -> Option<IkCrowd> {
        self.crowd.live.clone()
    }
}
