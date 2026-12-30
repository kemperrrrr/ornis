//! Staging of one IK root group: the caller's inputs, the node words patched
//! with the attach palette metadata (the root record is patched by
//! `stage_roots` in `entry.rs` before it gets here), the buffer set and the
//! upload bundle.

use super::attach::patch_attach_palettes;
use super::{AttachStage, IkEntry, META_NODE_COUNT};

/// The node block with the attach records' palette fields patched: the
/// attach records follow the node block in record order, and the stage list
/// is filtered the same way `nodes_with_slots` dropped unresolved targets,
/// so entry `i` of the list is record `i` of the block. Skinned targets
/// carry the palette the attach pass patches.
pub(super) fn patched_nodes(
    nodes: &[u32],
    roots: &[u32],
    attach_targets: &[AttachStage],
) -> Vec<u32> {
    let mut nodes = nodes.to_vec();
    let node_count = roots.get(META_NODE_COUNT as usize).copied().unwrap_or(0) as usize;
    patch_attach_palettes(&mut nodes, node_count, attach_targets);
    nodes
}

/// One staged group's word blocks, ready to upload: the root record patched
/// with the slot-list metadata, the node/attachment words patched with the
/// attach palette fields, and the palette slots the solve writes.
pub(super) struct StagedWords<'a> {
    /// The root's packed record.
    pub(super) roots: &'a [u32],
    /// Node and attachment words with the palette fields patched.
    pub(super) nodes: &'a [u32],
    /// Palette slots the solve writes, in slot order.
    pub(super) slots: &'a [u32],
}

/// One root group's staging inputs of the IK pre-pass: the packed record,
/// its node/attachment words already patched with the final per-object
/// slots, the palette slots the solve writes, and the motion history the
/// pass rotates.
pub struct IkStage<'a> {
    /// The root's packed GPU-IK record.
    pub entry: &'a IkEntry,
    /// Node and attachment words with resolved per-object slots.
    pub nodes: &'a [u32],
    /// Palette slots the solve writes, in slot order.
    pub slots: &'a [u32],
    /// Palette history copies `(previous, current)` per slot.
    pub history: Vec<(u32, u32)>,
    /// Attached objects the node stage patches (or, when skinned, whose
    /// palettes the attach pass patches), in record order.
    pub attach_targets: Vec<AttachStage>,
}

/// GPU storage buffers of one root, kept across frames and rewritten in
/// place: the local pose changes every frame, the allocations should not.
#[derive(Clone)]
pub struct IkBuffers {
    pub(crate) roots: wgpu::Buffer,
    pub(crate) locals: wgpu::Buffer,
    pub(crate) skeleton: wgpu::Buffer,
    pub(crate) effectors: wgpu::Buffer,
    pub(crate) scratch: wgpu::Buffer,
    pub(crate) slots: wgpu::Buffer,
}

impl IkBuffers {
    /// Smallest allocation of the data buffers, so a tiny skeleton never asks
    /// for a zero-sized buffer (wgpu rejects those). The roots binding is the
    /// exception: its length is the dispatch count (`arrayLength / meta`), so
    /// it must be exactly the record block.
    pub(crate) const MIN_BYTES: u64 = 256;

    /// Set sized for `bytes` (roots exact, the rest at least the minimum).
    pub(crate) fn with_sizes(device: &wgpu::Device, bytes: &[u64; 6]) -> Self {
        let buffer = |label: &str, size: u64, usage: wgpu::BufferUsages| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage,
                mapped_at_creation: false,
            })
        };
        let input = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST;
        Self {
            roots: buffer("ik root records", bytes[0], input),
            locals: buffer("ik local pose", bytes[1].max(Self::MIN_BYTES), input),
            skeleton: buffer("ik skeleton topology", bytes[2].max(Self::MIN_BYTES), input),
            effectors: buffer("ik effectors", bytes[3].max(Self::MIN_BYTES), input),
            // `COPY_SRC` lets a gate read the node stage's output back; the
            // node poses live only in the scratch.
            scratch: buffer(
                "ik solver scratch",
                bytes[4].max(Self::MIN_BYTES),
                input | wgpu::BufferUsages::COPY_SRC,
            ),
            // Palette slot list, then the ragdoll records (side data).
            // `COPY_SRC` lets a gate read the device-side ragdoll hand-off
            // back (`IkDraw::record_ragdoll_pose`).
            slots: buffer(
                "ik palette slots and ragdoll",
                bytes[5].max(Self::MIN_BYTES),
                input | wgpu::BufferUsages::COPY_SRC,
            ),
        }
    }

    /// The pre-IK locals buffer the solve reads.
    pub fn locals(&self) -> &wgpu::Buffer {
        &self.locals
    }

    /// The solver scratch buffer: per joint the working pose and FK frames,
    /// then the aim words and the node/attachment records (see
    /// [`IkEntry::nodes`]). The node stage writes its global TRS here, so a
    /// reader can inspect it without a readback pass.
    pub fn scratch(&self) -> &wgpu::Buffer {
        &self.scratch
    }

    /// Whether every buffer is big enough for `bytes` and the roots binding is
    /// exactly `bytes[0]` (a larger one would inflate the root count).
    pub(super) fn fits(&self, bytes: &[u64; 6]) -> bool {
        self.roots.size() == bytes[0]
            && self.locals.size() >= bytes[1]
            && self.skeleton.size() >= bytes[2]
            && self.effectors.size() >= bytes[3]
            && self.scratch.size() >= bytes[4]
            && self.slots.size() >= bytes[5]
    }
}
