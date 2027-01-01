//! Uploads one packed IK crowd into reused storage buffers.
//!
//! The roots buffer is exactly the record block, because its length is the
//! dispatch count. The other buffers grow and stay allocated across frames.
//! A block whose words did not change since the previous frame is not
//! rewritten.

use super::WORD_BYTES;
use super::crowd::IkCrowd;
use super::crowd_pack::Packed;
use super::stage::IkBuffers;

/// Storage buffers reused across crowd frames.
#[derive(Default)]
pub(super) struct CrowdBuffers {
    roots: Option<(wgpu::Buffer, u64)>,
    locals: Option<(wgpu::Buffer, u64)>,
    skeleton: Option<(wgpu::Buffer, u64)>,
    effectors: Option<(wgpu::Buffer, u64)>,
    scratch: Option<(wgpu::Buffer, u64)>,
    slots: Option<(wgpu::Buffer, u64)>,
}

impl CrowdBuffers {
    /// Writes `packed` into the reused crowd buffers.
    pub(super) fn upload(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        packed: &Packed,
    ) -> IkCrowd {
        let roots_bytes = ((packed.roots.len() as u64) * WORD_BYTES).max(WORD_BYTES);
        let roots_recreated = self
            .roots
            .as_ref()
            .is_none_or(|(_, size)| *size != roots_bytes);
        let roots = exact_buffer(device, "ik crowd roots", roots_bytes, &mut self.roots);
        let local_words = packed
            .locals
            .len()
            .max(usize::try_from(packed.sample_copy_bytes / WORD_BYTES).unwrap_or(usize::MAX));
        let locals = grow_buffer(device, "ik crowd locals", local_words, &mut self.locals);
        let skeleton_grew = grew(&self.skeleton, packed.skeleton.len());
        let skeleton = grow_buffer(
            device,
            "ik crowd skeleton",
            packed.skeleton.len(),
            &mut self.skeleton,
        );
        let effectors_grew = grew(&self.effectors, packed.effectors.len());
        let effectors = grow_buffer(
            device,
            "ik crowd effectors",
            packed.effectors.len(),
            &mut self.effectors,
        );
        let scratch_grew = grew(&self.scratch, packed.scratch.len());
        let scratch = grow_buffer(
            device,
            "ik crowd scratch",
            packed.scratch.len(),
            &mut self.scratch,
        );
        let slots_grew = grew(&self.slots, packed.side.len());
        let slots = grow_buffer(device, "ik crowd slots", packed.side.len(), &mut self.slots);
        if roots_recreated || packed.roots_changed {
            write(queue, &roots, &packed.roots);
        }
        let locals_covered = packed.sample_copy_bytes
            >= (packed.locals.len() as u64).saturating_mul(WORD_BYTES)
            && packed.sample_copy_bytes > 0;
        if !locals_covered {
            write(queue, &locals, &packed.locals);
        }
        if skeleton_grew || packed.skeleton_changed {
            write(queue, &skeleton, &packed.skeleton);
        }
        if effectors_grew || packed.effectors_changed {
            write(queue, &effectors, &packed.effectors);
        }
        // Node records are the only scratch words the host owns. The kernel
        // copies locals into the rest of scratch before it reads them.
        if packed.scratch_nodes || scratch_grew {
            write(queue, &scratch, &packed.scratch);
        }
        if slots_grew || packed.side_changed {
            write(queue, &slots, &packed.side);
        }
        IkCrowd {
            buffers: IkBuffers {
                roots,
                locals,
                skeleton,
                effectors,
                scratch,
                slots,
            },
            root_count: packed.root_count,
            sample_copy_bytes: packed.sample_copy_bytes,
            ragdoll: packed.ragdoll.clone(),
            palette_attaches: packed.palette_attaches,
        }
    }
}

fn write(queue: &wgpu::Queue, buffer: &wgpu::Buffer, words: &[u32]) {
    if !words.is_empty() {
        queue.write_buffer(buffer, 0, bytemuck::cast_slice(words));
    }
}

/// Roots binding length is the dispatch count, so the buffer is exactly the
/// record block and is recreated when that length changes.
fn exact_buffer(
    device: &wgpu::Device,
    label: &str,
    bytes: u64,
    slot: &mut Option<(wgpu::Buffer, u64)>,
) -> wgpu::Buffer {
    let bytes = bytes.max(WORD_BYTES);
    if let Some((buffer, size)) = slot
        && *size == bytes
    {
        return buffer.clone();
    }
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: bytes,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    *slot = Some((buffer.clone(), bytes));
    buffer
}

fn grew(slot: &Option<(wgpu::Buffer, u64)>, words: usize) -> bool {
    let bytes = ((words as u64) * WORD_BYTES).max(IkBuffers::MIN_BYTES);
    slot.as_ref().is_none_or(|(_, size)| *size < bytes)
}

fn grow_buffer(
    device: &wgpu::Device,
    label: &str,
    words: usize,
    slot: &mut Option<(wgpu::Buffer, u64)>,
) -> wgpu::Buffer {
    let bytes = ((words as u64) * WORD_BYTES).max(IkBuffers::MIN_BYTES);
    if let Some((buffer, size)) = slot
        && *size >= bytes
    {
        return buffer.clone();
    }
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: bytes,
        usage: wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::COPY_DST
            | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    *slot = Some((buffer.clone(), bytes));
    buffer
}
