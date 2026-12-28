//! Attach staging and motion history of the IK pre-pass (#532, #563).
//!
//! The node stage patches attached objects' per-object records (or their
//! target palettes) on the GPU after the host staged them. Their motion
//! vectors therefore need GPU-side history: the previous model and the
//! previous palette of a skinned target are copied from history buffers into
//! the records the passes read, and this frame's result is published back
//! afterwards. Every lookup is keyed by entity (slots reorder between
//! frames), never by a host copy of the pose.

use super::MATRIX_BYTES;
use crate::skinning::PALETTE_BYTE_SIZE;

/// One attached object staged into the node pass: where its instance record
/// lives and, for a skinned target drawing through a palette, which palette
/// the attach pass composes its node delta into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttachStage {
    /// Attached object.
    pub entity: ornis_core::Entity,
    /// Final per-object record slot (keys the attach motion history).
    pub instance_slot: u32,
    /// Palette target when the object draws skinned on the GPU; `None`
    /// keeps the per-object patch.
    pub palette: Option<AttachPalette>,
}

/// Palette a skinned attached object draws through: the slot and the joint
/// count the attach pass transforms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttachPalette {
    /// Palette slot of the target entry.
    pub slot: u32,
    /// Joints written into the slot (the attach pass transforms exactly
    /// these, never the unused tail).
    pub joints: u32,
}

/// Writes the palette fields of the kept attach records in `nodes`:
/// `node_count` node records come first, the kept attach records follow
/// contiguously and `targets` names them in the same order.
pub(super) fn patch_attach_palettes(nodes: &mut [u32], node_count: usize, targets: &[AttachStage]) {
    let attach_words = ornis_animation::IK_ATTACH_WORDS as usize;
    let base = node_count * ornis_animation::IK_NODE_WORDS as usize;
    for (index, target) in targets.iter().enumerate() {
        let Some(palette) = target.palette else {
            continue;
        };
        let at = base + index * attach_words;
        // Targets are the kept records in node order (the caller stages them
        // that way): a mismatch is a staging bug, not a frame to skip.
        debug_assert!(at + attach_words <= nodes.len());
        if at + attach_words > nodes.len() {
            return;
        }
        nodes[at + ornis_animation::IK_ATTACH_PALETTE as usize] = palette.slot;
        nodes[at + ornis_animation::IK_ATTACH_JOINTS as usize] = palette.joints;
    }
}

/// Records the previous-model copies of `pairs` `(previous, current)` from
/// the GPU attach history into their per-object records.
///
/// Runs before the solve overwrites the model: the record's `previous_model`
/// becomes the model the attached object was drawn with last frame, without a
/// readback of the pose to the host (the history never leaves the GPU).
pub fn copy_attach_previous_models(
    encoder: &mut wgpu::CommandEncoder,
    per_object: &wgpu::Buffer,
    history: &wgpu::Buffer,
    pairs: &[(u32, u32)],
) {
    let record_bytes = std::mem::size_of::<ornis_render_core::PerObjectGpu>() as u64;
    for (from, to) in pairs {
        copy_matrix(
            encoder,
            (history, u64::from(*from) * MATRIX_BYTES),
            (
                per_object,
                u64::from(*to) * record_bytes + super::PER_OBJECT_PREVIOUS_MODEL_BYTES,
            ),
        );
    }
}

/// Publishes the solved models at `slots` into the attach history for the
/// next frame's [`copy_attach_previous_models`].
///
/// Runs after the solve wrote the model: the history slot of each attached
/// object keeps the matrix it was drawn with this frame.
pub fn publish_attach_models(
    encoder: &mut wgpu::CommandEncoder,
    per_object: &wgpu::Buffer,
    history: &wgpu::Buffer,
    slots: &[u32],
) {
    let record_bytes = std::mem::size_of::<ornis_render_core::PerObjectGpu>() as u64;
    for slot in slots {
        copy_matrix(
            encoder,
            (
                per_object,
                u64::from(*slot) * record_bytes + super::PER_OBJECT_MODEL_BYTES,
            ),
            (history, u64::from(*slot) * MATRIX_BYTES),
        );
    }
}

/// Records the previous palettes of the skinned attached objects:
/// `(previous, current)` palette slots, copied from the GPU palette history
/// into the previous-palette buffer the skinned vertex stage reprojects
/// from.
///
/// A palette patched by the attach pass never reaches the host, so the CPU
/// previous palette cannot know the attach delta; the history buffer does.
/// Runs before the solve and after the host palette upload (queue writes
/// execute before the encoder), so it wins over the CPU copy of the same
/// slot.
pub fn copy_attach_previous_palettes(
    encoder: &mut wgpu::CommandEncoder,
    history: &wgpu::Buffer,
    previous: &wgpu::Buffer,
    pairs: &[(u32, u32)],
) {
    let slot_bytes = u64::from(PALETTE_BYTE_SIZE as u32);
    for (from, to) in pairs {
        copy_bytes(
            encoder,
            (history, u64::from(*from) * slot_bytes),
            (previous, u64::from(*to) * slot_bytes),
            slot_bytes,
        );
    }
}

/// Publishes the attach-patched palettes at `slots` into the palette history
/// for the next frame's [`copy_attach_previous_palettes`].
///
/// Runs after the attach pass (the delta is inside the palette) and after
/// the solve's own history publication: a slot owned by an IK draw keeps the
/// same bytes, a slot only the attach pass writes gets them here.
pub fn publish_attach_palettes(
    encoder: &mut wgpu::CommandEncoder,
    palette: &wgpu::Buffer,
    history: &wgpu::Buffer,
    slots: &[u32],
) {
    let slot_bytes = u64::from(PALETTE_BYTE_SIZE as u32);
    for slot in slots {
        copy_bytes(
            encoder,
            (palette, u64::from(*slot) * slot_bytes),
            (history, u64::from(*slot) * slot_bytes),
            slot_bytes,
        );
    }
}

/// Copies one model matrix between a per-object record and the attach
/// history: `source` and `target` are buffer plus byte offset.
fn copy_matrix(
    encoder: &mut wgpu::CommandEncoder,
    source: (&wgpu::Buffer, u64),
    target: (&wgpu::Buffer, u64),
) {
    copy_bytes(encoder, source, target, MATRIX_BYTES);
}

/// Copies `bytes` between two buffer ranges.
fn copy_bytes(
    encoder: &mut wgpu::CommandEncoder,
    source: (&wgpu::Buffer, u64),
    target: (&wgpu::Buffer, u64),
    bytes: u64,
) {
    encoder.copy_buffer_to_buffer(source.0, source.1, target.0, target.1, bytes);
}
