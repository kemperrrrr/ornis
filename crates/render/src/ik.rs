// qual:allow(srp, file_length=580) reason: "one GPU-IK seam on the render side: the record layout, the buffer cache, the compute pass and the attach motion history are the whole contract"
//! GPU IK → FK → joint palette on the render path (issue #381).
//!
//! The CPU reference is [`ornis_animation`]'s `apply_ik_stack` →
//! `compose_model_matrices` → `skinning_matrices`: the sample stage solves IK
//! into [`JointPose`](ornis_animation::JointPose) and the extraction turns that pose into palette bytes.
//! This module stages the *pre-IK* pose instead and runs the compute pass
//! `ornis-gpu-ik` writes: `IK → FK → SkinJoint` straight into the palette
//! storage slot the skinned vertex stage reads at binding 3, then an attach
//! pass that composes skinned attached objects' node deltas into their
//! palettes after every solve. An active
//! ragdoll is blended between IK and FK when the root opts into
//! [`RagdollCompute::Gpu`](ornis_animation::RagdollCompute): its physical
//! pose is uploaded, never read back.
//!
//! # What runs where
//!
//! [`IkEntry`](crate::ik::IkEntry) is extraction data: the packed word blocks of one root (see
//! `ornis_animation`'s `ik_gpu` records) built only when
//! [`IkGpuRequest::admit`](ornis_animation::IkGpuRequest::admit) accepts the
//! root. [`IkDraw`](crate::ik::IkDraw) owns the uploaded GPU buffers, and [`IkCompute`](crate::ik::IkCompute) is the
//! pipeline: one invocation per root record, recorded by
//! [`Renderer3D::render_custom_prepasses`](crate::renderer::Renderer3D::render_custom_prepasses)
//! before the shadow and g-buffer passes that read the palette.
//!
//! # Fallback
//!
//! Any failed admission or staging keeps the whole entry on the CPU path
//! (pre-skinned rows plus a palette built from `JointPose`) — never a partial
//! GPU result. The extraction decides, this module only stages what it was
//! given.

use ornis_animation::{
    IK_BASE_PULL_WORDS, IK_EFFECTOR_WORDS, IK_JOINT_LOCAL_WORDS, IK_RAGDOLL_JOINT_WORDS,
    IK_ROOT_META_WORDS, IK_SKELETON_JOINT_WORDS,
};

/// Entry point of the translated IK kernel (`ornis-gpu-ik`).
pub const IK_ENTRY: &str = "cs_main";
/// Entry point of the attach pass: composes skinned attached objects' node
/// deltas into their palettes after every solve (#563). Named with the
/// `cs_main` prefix so the shader translator recognizes it as a compute
/// entry.
pub const ATTACH_ENTRY: &str = "cs_main_attach";

/// Words per palette slot (16 KiB), the stride of [`PaletteHandle`](crate::skinning::PaletteHandle).
// qual:api reason: the palette slot geometry is the contract shared with the kernel and the upload bytes
pub const PALETTE_SLOT_WORDS: u32 = 4096;
/// Words per palette joint: skin matrix then normal matrix.
// qual:api reason: the per-joint stride is the contract shared with the kernel
pub const PALETTE_JOINT_WORDS: u32 = 32;
/// Words of solver scratch per joint.
pub const SCRATCH_JOINT_WORDS: u32 = 36;
/// Words of solver scratch appended per root (the two-bone aim).
pub const SCRATCH_AIM_WORDS: u32 = 16;

/// Invocations per workgroup: the kernel's `@workgroup_size(64)`.
const WORKGROUP: u32 = 64;

/// Bytes per storage word.
const WORD_BYTES: u64 = 4;

/// Word of the palette slot inside a root record (`IkRootMeta::palette_slot`).
pub const META_PALETTE_SLOT: u32 = 22;

/// Bind-group bindings, matching the translated module.
const ROOTS_BINDING: u32 = 0;
const LOCALS_BINDING: u32 = 1;
const SKELETON_BINDING: u32 = 2;
const EFFECTORS_BINDING: u32 = 3;
const SCRATCH_BINDING: u32 = 4;
const PALETTES_BINDING: u32 = 5;
const SLOTS_BINDING: u32 = 6;
const PER_OBJECTS_BINDING: u32 = 7;

/// Word of the palette slot list offset inside a root record
/// (`IkRootMeta::slot_list_offset`).
pub const META_SLOT_LIST_OFFSET: u32 = 26;
/// Word of the palette slot count inside a root record
/// (`IkRootMeta::slot_count`).
pub const META_SLOT_COUNT: u32 = 27;
/// Word of the ragdoll blend flag inside a root record
/// (`IkRootMeta::ragdoll_enabled`).
pub const META_RAGDOLL_ENABLED: u32 = 28;
/// Word of the node-record offset inside a root record
/// (`IkRootMeta::node_offset`, relative to the root's scratch base).
pub const META_NODE_OFFSET: u32 = 29;
/// Word of the node-record count inside a root record.
pub const META_NODE_COUNT: u32 = 30;
/// Word of the attachment-record count inside a root record (the records
/// start at `node_offset + node_count · IK_NODE_WORDS`).
pub const META_ATTACH_COUNT: u32 = 31;
/// Word of the scratch base offset inside a root record
/// (`IkRootMeta::models_offset`).
pub const META_MODELS_OFFSET: u32 = 18;
/// Word of the solved joint count inside a root record
/// (`IkRootMeta::joint_count`): the palette joints a root writes.
pub const META_JOINT_COUNT: u32 = 21;

/// Words per per-object record (mirrors `PerObjectGpu`: model, normal,
/// previous model, material id, motion flag, padding).
pub const PER_OBJECT_WORDS: u32 = 52;
/// Word of the model matrix inside a per-object record.
pub const PER_OBJECT_MODEL: u32 = 0;
/// Word of the normal matrix inside a per-object record.
pub const PER_OBJECT_NORMAL: u32 = 16;
/// Word of the previous-model matrix inside a per-object record.
pub const PER_OBJECT_PREVIOUS_MODEL: u32 = 32;

/// Bytes of one matrix (four `vec4` columns).
pub(crate) const MATRIX_BYTES: u64 = 64;
/// Byte offset of the model matrix inside a per-object record.
pub const PER_OBJECT_MODEL_BYTES: u64 =
    std::mem::offset_of!(crate::renderer::PerObjectGpu, model) as u64;
/// Byte offset of the previous-model matrix inside a per-object record.
pub const PER_OBJECT_PREVIOUS_MODEL_BYTES: u64 =
    std::mem::offset_of!(crate::renderer::PerObjectGpu, previous_model) as u64;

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
    assert!(PER_OBJECT_PREVIOUS_MODEL as u64 * WORD_BYTES == PER_OBJECT_PREVIOUS_MODEL_BYTES);
    assert!(PER_OBJECT_MODEL as u64 * WORD_BYTES == PER_OBJECT_MODEL_BYTES);
    // The attach record's palette fields are the staging contract the
    // kernel reads at the same word offsets.
    assert!(
        ornis_animation::IK_ATTACH_PALETTE as u64 * WORD_BYTES
            == std::mem::offset_of!(ornis_animation::IkAttachGpu, palette_slot) as u64
    );
    assert!(
        ornis_animation::IK_ATTACH_JOINTS as u64 * WORD_BYTES
            == std::mem::offset_of!(ornis_animation::IkAttachGpu, palette_joints) as u64
    );
};

/// The translated IK compute module (checked in, `--check`ed in CI).
pub fn wgsl_source() -> String {
    include_str!("shaders/ik_generated.wgsl").to_string()
}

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
    /// [`META_RAGDOLL_ENABLED`] flag then stays `0`.
    ///
    /// They ride the side-data buffer after the palette slot list (binding 6),
    /// so the per-object buffer keeps binding 7 for the attach patch.
    pub ragdoll: Vec<u32>,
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
            nodes: Vec::new(),
            node_entities: Vec::new(),
            attach_targets: Vec::new(),
            scratch_words: 0,
            root_count: 0,
            root: ornis_core::Entity::new(0),
        }
    }
}

/// GPU storage buffers of one root, kept across frames and rewritten in
/// place: the local pose changes every frame, the allocations should not.
pub struct IkBuffers {
    roots: wgpu::Buffer,
    locals: wgpu::Buffer,
    skeleton: wgpu::Buffer,
    effectors: wgpu::Buffer,
    scratch: wgpu::Buffer,
    slots: wgpu::Buffer,
}

impl IkBuffers {
    /// Smallest allocation of the data buffers, so a tiny skeleton never asks
    /// for a zero-sized buffer (wgpu rejects those). The roots binding is the
    /// exception: its length is the dispatch count (`arrayLength / meta`), so
    /// it must be exactly the record block.
    const MIN_BYTES: u64 = 256;

    /// Set sized for `bytes` (roots exact, the rest at least the minimum).
    fn with_sizes(device: &wgpu::Device, bytes: &[u64; 6]) -> Self {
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
            slots: buffer(
                "ik palette slots and ragdoll",
                bytes[5].max(Self::MIN_BYTES),
                input,
            ),
        }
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
    fn fits(&self, bytes: &[u64; 6]) -> bool {
        self.roots.size() == bytes[0]
            && self.locals.size() >= bytes[1]
            && self.skeleton.size() >= bytes[2]
            && self.effectors.size() >= bytes[3]
            && self.scratch.size() >= bytes[4]
            && self.slots.size() >= bytes[5]
    }
}

/// Per-root buffer cache of the IK pre-pass: one [`IkBuffers`] per skeleton
/// root, reused while the frame's data fits.
#[derive(Default)]
pub struct IkBufferCache(
    std::collections::HashMap<ornis_core::Entity, crate::ik::Shared<IkBuffers>>,
);

impl IkBufferCache {
    /// Stages one root group: patches the record's slot list, uploads the
    /// words into the root's cached buffers (recreating them on growth) and
    /// returns the draw record.
    pub fn stage(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        entry: &IkEntry,
        slots: &[u32],
        history: Vec<(u32, u32)>,
    ) -> IkDraw {
        self.stage_with_nodes(device, queue, entry, &entry.nodes, slots, history)
    }

    /// [`Self::stage`] with the node/attachment words supplied by the caller:
    /// the extraction packs them, but the attachment slots are only final
    /// once the per-object staging knows which entries were drawn, so the
    /// renderer patches them on the way here.
    // qual:allow(srp, max_parameters=6) reason: "the device, the queue, the entry, its patched node words and the two per-root lists: one staging call"
    pub fn stage_with_nodes(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        entry: &IkEntry,
        nodes: &[u32],
        slots: &[u32],
        history: Vec<(u32, u32)>,
    ) -> IkDraw {
        self.stage_group(
            device,
            queue,
            IkStage {
                entry,
                nodes,
                slots,
                history,
                attach_targets: Vec::new(),
            },
        )
    }

    /// [`Self::stage_with_nodes`] carrying the attached objects the node
    /// stage patches: their entities reach the draw record so the motion
    /// history of their per-object slots rotates on the GPU.
    pub fn stage_group(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        stage: IkStage<'_>,
    ) -> IkDraw {
        let IkStage {
            entry,
            nodes,
            slots,
            history,
            attach_targets,
        } = stage;
        let mut roots = entry.roots.clone();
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
        // The attach records follow the node block in record order, and the
        // stage list is filtered the same way `nodes_with_slots` dropped
        // unresolved targets, so entry `i` of the list is record `i` of the
        // block. Skinned targets carry the palette the attach pass patches.
        let mut nodes = nodes.to_vec();
        let node_count = roots.get(META_NODE_COUNT as usize).copied().unwrap_or(0) as usize;
        patch_attach_palettes(&mut nodes, node_count, &attach_targets);
        let bytes = [
            (roots.len() as u64) * WORD_BYTES,
            (entry.locals.len() as u64) * WORD_BYTES,
            (entry.skeleton.len() as u64) * WORD_BYTES,
            (entry.effectors.len() as u64) * WORD_BYTES,
            (entry.scratch_words as u64) * WORD_BYTES,
            // Side data: the palette slot list, then the ragdoll records.
            ((slots.len() + entry.ragdoll.len()) as u64) * WORD_BYTES,
        ];
        let buffers = self
            .0
            .entry(entry.root)
            .or_insert_with(|| crate::ik::Shared::new(IkBuffers::with_sizes(device, &bytes)));
        if !buffers.fits(&bytes) {
            *buffers = crate::ik::Shared::new(IkBuffers::with_sizes(device, &bytes));
        }
        let buffers = crate::ik::Shared::clone(buffers);
        // An empty block (an effector-less stack) has nothing to upload;
        // `write_buffer` rejects empty data.
        let write = |buffer: &wgpu::Buffer, words: &[u32]| {
            if !words.is_empty() {
                queue.write_buffer(buffer, 0, bytemuck::cast_slice(words));
            }
        };
        write(&buffers.roots, &roots);
        write(&buffers.locals, &entry.locals);
        write(&buffers.skeleton, &entry.skeleton);
        write(&buffers.effectors, &entry.effectors);
        // Palette slot list, then the ragdoll records: one side-data buffer
        // (binding 6), so the attach patch keeps binding 7.
        let mut side: Vec<u32> = slots.to_vec();
        side.extend_from_slice(&entry.ragdoll);
        write(&buffers.slots, &side);
        // The node/attachment records live after the per-joint and aim blocks
        // of the scratch; the kernel addresses them through the meta offsets.
        if !nodes.is_empty() {
            let at = (roots.get(META_MODELS_OFFSET as usize).copied().unwrap_or(0)
                + roots.get(META_NODE_OFFSET as usize).copied().unwrap_or(0))
                as u64
                * WORD_BYTES;
            queue.write_buffer(&buffers.scratch, at, bytemuck::cast_slice(&nodes));
        }
        IkDraw {
            buffers,
            root_count: entry.root_count,
            palette_slots: slots.to_vec(),
            history,
            attach_targets: attach_targets.iter().map(|target| target.entity).collect(),
            palette_attaches: attach_targets.iter().any(|target| target.palette.is_some()),
        }
    }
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
fn patch_attach_palettes(nodes: &mut [u32], node_count: usize, targets: &[AttachStage]) {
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

/// Uploaded GPU buffers of one entry's IK pass.
pub struct IkDraw {
    /// The root's cached buffers.
    pub buffers: Shared<IkBuffers>,
    /// Root records to dispatch.
    pub root_count: u32,
    /// Palette slots the solve writes, in slot order.
    pub palette_slots: Vec<u32>,
    /// Motion-vector history copies `(previous, current)` per slot: the
    /// palette lives only on the GPU, so the previous bytes come from the
    /// history buffer instead of a host rebuild. A first-seen slot has no
    /// entry and its motion stays invalid.
    pub history: Vec<(u32, u32)>,
    /// Attached objects the node stage patches, in record order: their
    /// per-object slots key the attach motion history, and a skinned target's
    /// palette is patched by [`IkDraw::palette_attaches`].
    pub attach_targets: Vec<ornis_core::Entity>,
    /// Whether any attachment of the group targets a palette: the attach
    /// pass is dispatched only then.
    pub palette_attaches: bool,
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
    let record_bytes = std::mem::size_of::<crate::renderer::PerObjectGpu>() as u64;
    for (from, to) in pairs {
        copy_attach_matrix(
            encoder,
            (history, u64::from(*from) * MATRIX_BYTES),
            (
                per_object,
                u64::from(*to) * record_bytes + PER_OBJECT_PREVIOUS_MODEL_BYTES,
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
    let record_bytes = std::mem::size_of::<crate::renderer::PerObjectGpu>() as u64;
    for slot in slots {
        copy_attach_matrix(
            encoder,
            (
                per_object,
                u64::from(*slot) * record_bytes + PER_OBJECT_MODEL_BYTES,
            ),
            (history, u64::from(*slot) * MATRIX_BYTES),
        );
    }
}

/// Copies one model matrix between a per-object record and the attach
/// history: `source` and `target` are buffer plus byte offset.
fn copy_attach_matrix(
    encoder: &mut wgpu::CommandEncoder,
    source: (&wgpu::Buffer, u64),
    target: (&wgpu::Buffer, u64),
) {
    encoder.copy_buffer_to_buffer(source.0, source.1, target.0, target.1, MATRIX_BYTES);
}

/// Storage-buffer binding type of the pass.
fn storage(read_only: bool) -> wgpu::BindingType {
    wgpu::BindingType::Buffer {
        ty: wgpu::BufferBindingType::Storage { read_only },
        has_dynamic_offset: false,
        min_binding_size: None,
    }
}

/// Shared ownership of a staged record: `Arc` on native (the frame can record
/// passes in parallel), `Rc` on wasm (one thread there, and wgpu handles are
/// not `Send`/`Sync`, which only trips `arc_with_non_send_sync`).
#[cfg(not(target_arch = "wasm32"))]
pub type Shared<T> = std::sync::Arc<T>;
/// Single-threaded twin of the native `Arc` alias (wasm: one render thread).
#[cfg(target_arch = "wasm32")]
pub type Shared<T> = std::rc::Rc<T>;

/// The IK compute pass: pipeline plus bind-group layout.
pub struct IkCompute {
    pipeline: wgpu::ComputePipeline,
    /// The attach pass (`cs_main_attach`): composes the skinned attached objects'
    /// node deltas into their palettes after every solve (#563).
    attach_pipeline: wgpu::ComputePipeline,
    layout: wgpu::BindGroupLayout,
}

impl IkCompute {
    /// Builds the pipeline and bind-group layout (one call per device).
    pub fn new(device: &wgpu::Device) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ik pre-pass"),
            source: wgpu::ShaderSource::Wgsl(wgsl_source().into()),
        });
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty,
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ik pre-pass layout"),
            entries: &[
                entry(ROOTS_BINDING, storage(true)),
                entry(LOCALS_BINDING, storage(true)),
                entry(SKELETON_BINDING, storage(true)),
                entry(EFFECTORS_BINDING, storage(true)),
                entry(SCRATCH_BINDING, storage(false)),
                entry(PALETTES_BINDING, storage(false)),
                entry(SLOTS_BINDING, storage(true)),
                entry(PER_OBJECTS_BINDING, storage(false)),
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ik pre-pass pipeline layout"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let create = |label: &str, entry: &str| {
            device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some(label),
                layout: Some(&pipeline_layout),
                module: &shader,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                cache: None,
            })
        };
        let pipeline = create("ik pre-pass", IK_ENTRY);
        let attach_pipeline = create("ik attach pre-pass", ATTACH_ENTRY);
        Self {
            pipeline,
            attach_pipeline,
            layout,
        }
    }

    /// Records the pass for one entry: the compute reads the staged inputs
    /// and writes the palette slots its root records name.
    ///
    /// `palette` is the shared palette storage buffer the skinned vertex
    /// stage also binds; the pass must be recorded before any pass draws the
    /// entries it feeds. A zero root count records nothing.
    pub fn record(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        draw: &IkDraw,
        palette: &wgpu::Buffer,
        per_object: &wgpu::Buffer,
    ) {
        if draw.root_count == 0 {
            return;
        }
        let bind = self.bind_group(device, draw, palette, per_object);
        dispatch(encoder, &self.pipeline, &bind, draw.root_count);
    }

    /// Records the attach pass for one entry, **after every solve** of the
    /// frame: it composes the skinned attached objects' node deltas into
    /// their palettes (#563). The delta of each target is what the solve
    /// stored in its attach record, so running after all solves is what makes
    /// the result independent of the root dispatch order. A draw without a
    /// palette target records nothing.
    pub fn record_attach(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        draw: &IkDraw,
        palette: &wgpu::Buffer,
        per_object: &wgpu::Buffer,
    ) {
        if draw.root_count == 0 || !draw.palette_attaches {
            return;
        }
        let bind = self.bind_group(device, draw, palette, per_object);
        dispatch(encoder, &self.attach_pipeline, &bind, draw.root_count);
    }

    /// The bind group of both entries: every binding of the shared layout, so
    /// one group serves the solve and the attach pass.
    fn bind_group(
        &self,
        device: &wgpu::Device,
        draw: &IkDraw,
        palette: &wgpu::Buffer,
        per_object: &wgpu::Buffer,
    ) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ik pre-pass bind group"),
            layout: &self.layout,
            entries: &[
                bind_entry(ROOTS_BINDING, draw.buffers.roots.as_entire_binding()),
                bind_entry(LOCALS_BINDING, draw.buffers.locals.as_entire_binding()),
                bind_entry(SKELETON_BINDING, draw.buffers.skeleton.as_entire_binding()),
                bind_entry(
                    EFFECTORS_BINDING,
                    draw.buffers.effectors.as_entire_binding(),
                ),
                bind_entry(SCRATCH_BINDING, draw.buffers.scratch.as_entire_binding()),
                bind_entry(PALETTES_BINDING, palette.as_entire_binding()),
                bind_entry(SLOTS_BINDING, draw.buffers.slots.as_entire_binding()),
                bind_entry(PER_OBJECTS_BINDING, per_object.as_entire_binding()),
            ],
        })
    }
}

/// One bind-group entry: the binding constant and the resource it names.
fn bind_entry<'a>(binding: u32, resource: wgpu::BindingResource<'a>) -> wgpu::BindGroupEntry<'a> {
    wgpu::BindGroupEntry { binding, resource }
}

/// Records one compute dispatch of `pipeline` over `root_count` root records
/// at [`WORKGROUP`] threads each.
fn dispatch(
    encoder: &mut wgpu::CommandEncoder,
    pipeline: &wgpu::ComputePipeline,
    bind: &wgpu::BindGroup,
    root_count: u32,
) {
    let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor::default());
    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, bind, &[]);
    pass.dispatch_workgroups(root_count.div_ceil(WORKGROUP), 1, 1);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::skinning::{PALETTE_BYTE_SIZE, SkinJoint};

    fn assert_valid_wgsl(name: &str, source: &str) {
        let module = naga::front::wgsl::parse_str(source)
            .unwrap_or_else(|e| panic!("{name} must parse: {e}"));
        let mut validator = naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        );
        validator
            .validate(&module)
            .unwrap_or_else(|e| panic!("{name} must validate: {e}"));
    }

    #[test]
    fn the_kernel_validates_with_naga() {
        assert_valid_wgsl("ik", &wgsl_source());
    }

    #[test]
    fn the_module_declares_every_binding() {
        use crate::shaders::declared_bindings;
        let module = naga::front::wgsl::parse_str(&wgsl_source()).expect("ik module");
        let bindings = declared_bindings(&module);
        for binding in [
            ROOTS_BINDING,
            LOCALS_BINDING,
            SKELETON_BINDING,
            EFFECTORS_BINDING,
            SCRATCH_BINDING,
            PALETTES_BINDING,
            SLOTS_BINDING,
            PER_OBJECTS_BINDING,
        ] {
            assert!(
                bindings.contains(&(0, binding)),
                "missing binding {binding}"
            );
        }
        assert!(wgsl_source().contains(&format!("fn {IK_ENTRY}(")));
    }

    #[test]
    fn attachment_slots_patch_and_unresolved_ones_drop() {
        use ornis_animation::{
            IK_ATTACH_SLOT, IK_ATTACH_WORDS, IK_NODE_ATTACH_COUNT, IK_NODE_ATTACH_OFFSET,
            IK_NODE_WORDS,
        };
        use ornis_core::Entity;
        let node_offset = 8u32;
        let kept = Entity::new(3);
        let dropped = Entity::new(4);
        let mut nodes = vec![0u32; (IK_NODE_WORDS + 2 * IK_ATTACH_WORDS) as usize];
        nodes[IK_NODE_ATTACH_OFFSET as usize] = node_offset + IK_NODE_WORDS;
        nodes[IK_NODE_ATTACH_COUNT as usize] = 2;
        nodes[IK_NODE_WORDS as usize + IK_ATTACH_SLOT as usize] = 5;
        nodes[(IK_NODE_WORDS + IK_ATTACH_WORDS) as usize + IK_ATTACH_SLOT as usize] = 6;
        let mut roots = vec![0u32; IK_ROOT_META_WORDS as usize];
        roots[META_NODE_OFFSET as usize] = node_offset;
        roots[META_NODE_COUNT as usize] = 1;
        let entry = IkEntry {
            roots,
            nodes,
            attach_targets: vec![kept, dropped],
            ..Default::default()
        };
        let mut slots = std::collections::HashMap::new();
        slots.insert(kept, 7u32);
        let patched = entry.nodes_with_slots(&slots);
        assert_eq!(
            patched[IK_NODE_ATTACH_COUNT as usize], 1,
            "only the resolved attachment survives"
        );
        assert_eq!(
            patched[IK_NODE_ATTACH_OFFSET as usize],
            node_offset + IK_NODE_WORDS,
            "the kept record moves to the attachment block"
        );
        assert_eq!(
            patched[(IK_NODE_WORDS + IK_ATTACH_SLOT) as usize],
            7,
            "the slot is the staged one, not the extracted guess"
        );
    }

    #[test]
    fn attach_history_rotates_on_the_gpu() {
        use crate::renderer::PerObjectGpu;
        use ornis_core::Entity;
        let Ok((device, queue)) = crate::gpu_test::device(wgpu::Features::empty(), false) else {
            eprintln!("SKIPPED (attach_history_rotates_on_the_gpu): no wgpu adapter");
            return;
        };
        let record_bytes = std::mem::size_of::<PerObjectGpu>() as u64;
        let records: usize = 4;
        let per_object = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("attach history per-object"),
            size: record_bytes * records as u64,
            usage: wgpu::BufferUsages::STORAGE
                | wgpu::BufferUsages::COPY_DST
                | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let history = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("attach history"),
            size: MATRIX_BYTES * records as u64,
            usage: wgpu::BufferUsages::STORAGE
                | wgpu::BufferUsages::COPY_DST
                | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let initial: Vec<PerObjectGpu> = (0..records)
            .map(|slot| {
                let mut record: PerObjectGpu = bytemuck::Zeroable::zeroed();
                record.model = glam::Mat4::from_translation(glam::Vec3::new(slot as f32, 0.0, 0.0))
                    .to_cols_array_2d();
                record
            })
            .collect();
        queue.write_buffer(&per_object, 0, bytemuck::cast_slice(&initial));
        // The entity was drawn at slot 1 last frame.
        let previous_matrix = glam::Mat4::from_translation(glam::Vec3::new(41.0, 0.0, 0.0));
        queue.write_buffer(
            &history,
            MATRIX_BYTES,
            bytemuck::cast_slice(&previous_matrix.to_cols_array()),
        );
        let entity = Entity::new(7);
        let previous = std::collections::HashMap::from([(entity, 1u32)]);
        let current = std::collections::HashMap::from([(entity, 3u32)]);
        // The solve's output at the new slot (written by the IK compute in a
        // real frame; a queue write here).
        let solved = glam::Mat4::from_translation(glam::Vec3::new(99.0, 0.0, 0.0));
        queue.write_buffer(
            &per_object,
            record_bytes * 3 + PER_OBJECT_MODEL_BYTES,
            bytemuck::cast_slice(&solved.to_cols_array()),
        );
        let pairs: Vec<(u32, u32)> = previous
            .iter()
            .filter_map(|(entity, from)| current.get(entity).map(|to| (*from, *to)))
            .collect();
        let slots: Vec<u32> = current.values().copied().collect();
        let mut encoder = device.create_command_encoder(&Default::default());
        copy_attach_previous_models(&mut encoder, &per_object, &history, &pairs);
        publish_attach_models(&mut encoder, &per_object, &history, &slots);
        queue.submit(Some(encoder.finish()));

        let record =
            crate::read_bytes_back(&device, &queue, &per_object, record_bytes * records as u64)
                .expect("per-object readback");
        let record: &[PerObjectGpu] = bytemuck::cast_slice(&record);
        assert_eq!(
            glam::Mat4::from_cols_array_2d(&record[3].previous_model),
            previous_matrix,
            "the record reprojects from last frame's GPU model"
        );
        assert_eq!(
            glam::Mat4::from_cols_array_2d(&record[1].previous_model),
            glam::Mat4::ZERO,
            "another slot's record is untouched"
        );
        let history_bytes =
            crate::read_bytes_back(&device, &queue, &history, MATRIX_BYTES * records as u64)
                .expect("history readback");
        let history_models: &[[[f32; 4]; 4]] = bytemuck::cast_slice(&history_bytes);
        assert_eq!(
            glam::Mat4::from_cols_array_2d(&history_models[3]),
            solved,
            "the solved model becomes the next frame's history"
        );
    }

    /// The palette fields land on the kept attach records only, in the
    /// list's order: a non-skinned record keeps its zero target and the
    /// node block is untouched.
    #[test]
    fn patch_attach_palettes_writes_the_kept_records_in_order() {
        use ornis_animation::{
            IK_ATTACH_JOINTS, IK_ATTACH_PALETTE, IK_ATTACH_WORDS, IK_NODE_WORDS,
        };
        let node_count = 1usize;
        let mut nodes =
            vec![0u32; node_count * IK_NODE_WORDS as usize + 2 * IK_ATTACH_WORDS as usize];
        let attach_at =
            |index: usize| node_count * IK_NODE_WORDS as usize + index * IK_ATTACH_WORDS as usize;
        let targets = [
            AttachStage {
                entity: ornis_core::Entity::new(1),
                instance_slot: 4,
                palette: Some(AttachPalette { slot: 7, joints: 3 }),
            },
            AttachStage {
                entity: ornis_core::Entity::new(2),
                instance_slot: 5,
                palette: None,
            },
        ];
        patch_attach_palettes(&mut nodes, node_count, &targets);
        assert_eq!(nodes[attach_at(0) + IK_ATTACH_PALETTE as usize], 7);
        assert_eq!(nodes[attach_at(0) + IK_ATTACH_JOINTS as usize], 3);
        assert_eq!(
            nodes[attach_at(1) + IK_ATTACH_PALETTE as usize],
            0,
            "a non-skinned target keeps the per-object patch"
        );
        assert_eq!(nodes[attach_at(1) + IK_ATTACH_JOINTS as usize], 0);
        assert!(
            nodes[..node_count * IK_NODE_WORDS as usize]
                .iter()
                .all(|word| *word == 0),
            "the node block is not touched"
        );
    }

    #[test]
    fn attach_pass_composes_the_node_delta_into_the_palette() {
        use ornis_animation::{
            IK_ATTACH_LOCAL, IK_ATTACH_WORDS, IK_NODE_ATTACH_COUNT, IK_NODE_ATTACH_OFFSET,
            IK_NODE_WORDS, IK_ROOT_META_WORDS,
        };
        use ornis_core::Entity;
        let Ok((device, queue)) = crate::gpu_test::device(wgpu::Features::empty(), false) else {
            eprintln!(
                "SKIPPED (attach_pass_composes_the_node_delta_into_the_palette): no wgpu adapter"
            );
            return;
        };
        // One root, one node, one attached object drawing through palette
        // slot 0 with two joints. The attach local is the correction; the
        // main pass would have stored `node_global · correction` there.
        let mut roots = vec![0u32; IK_ROOT_META_WORDS as usize];
        roots[META_MODELS_OFFSET as usize] = 0;
        roots[META_NODE_OFFSET as usize] = 0;
        roots[META_NODE_COUNT as usize] = 1;
        let attach_at = IK_NODE_WORDS as usize;
        let mut nodes = vec![0u32; (IK_NODE_WORDS + IK_ATTACH_WORDS) as usize];
        nodes[IK_NODE_ATTACH_OFFSET as usize] = IK_NODE_WORDS;
        nodes[IK_NODE_ATTACH_COUNT as usize] = 1;
        let delta = glam::Mat4::from_rotation_translation(
            glam::Quat::from_rotation_z(0.3),
            glam::Vec3::new(1.0, 2.0, 3.0),
        );
        for (word, value) in delta.to_cols_array().iter().enumerate() {
            nodes[attach_at + IK_ATTACH_LOCAL as usize + word] = value.to_bits();
        }
        let entry = IkEntry {
            roots,
            nodes,
            scratch_words: IK_NODE_WORDS + IK_ATTACH_WORDS,
            root_count: 1,
            root: Entity::new(1),
            ..Default::default()
        };
        let targets = vec![AttachStage {
            entity: Entity::new(2),
            instance_slot: 0,
            palette: Some(AttachPalette { slot: 0, joints: 2 }),
        }];
        let mut cache = IkBufferCache::default();
        let draw = cache.stage_group(
            &device,
            &queue,
            IkStage {
                entry: &entry,
                nodes: &entry.nodes,
                slots: &[0],
                history: Vec::new(),
                attach_targets: targets,
            },
        );
        assert_eq!(
            draw.attach_targets,
            vec![Entity::new(2)],
            "the draw keeps the attached entity for the motion history"
        );
        let initial = [
            glam::Mat4::from_translation(glam::Vec3::X),
            glam::Mat4::from_scale(glam::Vec3::splat(2.0)),
        ];
        let palette = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("attach pass palette"),
            size: PALETTE_BYTE_SIZE as u64,
            usage: wgpu::BufferUsages::STORAGE
                | wgpu::BufferUsages::COPY_SRC
                | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut bytes = vec![0u8; PALETTE_BYTE_SIZE];
        for (index, matrix) in initial.iter().enumerate() {
            let at = index * std::mem::size_of::<SkinJoint>();
            bytes[at..at + MATRIX_BYTES as usize]
                .copy_from_slice(bytemuck::cast_slice(&matrix.to_cols_array()));
        }
        queue.write_buffer(&palette, 0, &bytes);
        let per_object = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("attach pass per-object"),
            size: std::mem::size_of::<crate::renderer::PerObjectGpu>() as u64,
            usage: wgpu::BufferUsages::STORAGE,
            mapped_at_creation: false,
        });
        let compute = IkCompute::new(&device);
        let mut encoder = device.create_command_encoder(&Default::default());
        compute.record_attach(&device, &mut encoder, &draw, &palette, &per_object);
        queue.submit(Some(encoder.finish()));
        let raw = crate::read_bytes_back(&device, &queue, &palette, PALETTE_BYTE_SIZE as u64)
            .expect("palette readback");
        let joints: &[SkinJoint] = bytemuck::cast_slice(&raw);
        for (index, matrix) in initial.iter().enumerate() {
            let expected = delta * *matrix;
            let got = glam::Mat4::from_cols_array_2d(&joints[index].matrix);
            assert!(
                got.abs_diff_eq(expected, ornis_animation::CPU_GPU_TOLERANCE),
                "joint {index} drifts\n gpu {got:?}\n cpu {expected:?}"
            );
            let normal = glam::Mat4::from_cols_array_2d(&joints[index].normal_matrix);
            let expected_normal = ornis_animation::joint_normal_matrix(&expected);
            assert!(
                normal.abs_diff_eq(expected_normal, ornis_animation::CPU_GPU_TOLERANCE),
                "joint {index} normal drifts\n gpu {normal:?}\n cpu {expected_normal:?}"
            );
        }
        assert_eq!(
            joints[2].matrix, [[0.0; 4]; 4],
            "joints past the target count stay untouched"
        );
    }

    #[test]
    // qual:allow(test_quality, no_sut) reason: "the constants are the subject: the test asserts the documented palette geometry"
    fn palette_words_match_the_skin_joint_layout() {
        // The kernel writes one `SkinJoint` per joint: matrix then normal
        // matrix, 32 words, 128 joints per 16 KiB slot.
        assert_eq!(
            PALETTE_JOINT_WORDS * 4,
            std::mem::size_of::<SkinJoint>() as u32
        );
        assert_eq!(PALETTE_SLOT_WORDS * 4, PALETTE_BYTE_SIZE as u32);
        assert_eq!(PALETTE_JOINT_WORDS * 128, PALETTE_SLOT_WORDS);
        // The scratch stride holds the working local, the FK frame and the
        // model matrix; per root the aim follows.
        const { assert!(SCRATCH_JOINT_WORDS >= 20 + 16) };
        const { assert!(SCRATCH_AIM_WORDS >= 16) };
        // The per-object record the node stage patches is the renderer's.
        assert_eq!(
            PER_OBJECT_WORDS as usize * 4,
            std::mem::size_of::<crate::renderer::PerObjectGpu>()
        );
        assert_eq!(
            std::mem::offset_of!(crate::renderer::PerObjectGpu, normal_matrix) as u32 / 4,
            PER_OBJECT_NORMAL
        );
    }
}
