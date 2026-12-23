// qual:allow(srp, file_length=450) reason: "one GPU-IK seam on the render side: the record layout, the buffer cache, the compute pass, the ragdoll hand-off and the attach motion history are the whole contract"
//! GPU IK → FK → joint palette on the render path (issue #381).
//!
//! The CPU reference is [`ornis_animation`]'s `apply_ik_stack` →
//! `compose_model_matrices` → `skinning_matrices`: the sample stage solves IK
//! into [`JointPose`](ornis_animation::JointPose) and the extraction turns that pose into palette bytes.
//! This module stages the *pre-IK* pose instead and runs the compute pass
//! `ornis-gpu-ik` writes: `IK → FK → SkinJoint` straight into the palette
//! storage slot the skinned vertex stage reads at binding 3, then an attach
//! pass that composes skinned attached objects' node deltas into their
//! palettes after every solve, and a per-object model history that keeps
//! motion vectors off the CPU reference. An active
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

mod attach;
mod entry;
mod history;

use attach::patch_attach_palettes;
pub use attach::{
    AttachPalette, AttachStage, copy_attach_previous_models, copy_attach_previous_palettes,
    publish_attach_models, publish_attach_palettes,
};
pub use entry::IkEntry;
pub(crate) use history::HistoryAlignment;
pub use history::{
    HISTORY_MODELS_BINDING, HISTORY_SLOT_NONE, HISTORY_SOURCE_BINDING, HISTORY_SOURCE_COUNT,
    HISTORY_SOURCE_GENERATION, HISTORY_SOURCE_MAPPING, HISTORY_SOURCE_ORDER_KEPT,
    HISTORY_SOURCE_WORDS,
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
pub(crate) const WORD_BYTES: u64 = 4;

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
// qual:api reason: the record geometry is the contract shared with the kernel
pub const PER_OBJECT_WORDS: u32 = 52;
/// Word of the model matrix inside a per-object record.
pub const PER_OBJECT_MODEL: u32 = 0;
/// Word of the normal matrix inside a per-object record.
// qual:api reason: the field offset is the contract shared with the kernel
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
    // The per-object record is the one the kernel patches: its matrix offsets
    // are the staging contract both sides address.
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
            // `COPY_SRC` lets a gate read the device-side ragdoll hand-off
            // back (`IkDraw::record_ragdoll_pose`).
            slots: buffer(
                "ik palette slots and ragdoll",
                bytes[5].max(Self::MIN_BYTES),
                input | wgpu::BufferUsages::COPY_SRC,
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

/// Copies root words and patches their staged palette-slot metadata.
fn stage_roots(entry: &IkEntry, slots: &[u32]) -> Vec<u32> {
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
    roots
}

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
        let roots = stage_roots(entry, slots);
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
            ragdoll_words: entry.ragdoll.len() as u64,
            history,
            attach_targets: attach_targets.iter().map(|target| target.entity).collect(),
            attach_palette_slots: attach_targets
                .iter()
                .filter_map(|target| target.palette.map(|palette| (target.entity, palette.slot)))
                .collect(),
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

/// Uploaded GPU buffers of one entry's IK pass.
pub struct IkDraw {
    /// The root's cached buffers.
    pub buffers: Shared<IkBuffers>,
    /// Root records to dispatch.
    pub root_count: u32,
    /// Palette slots the solve writes, in slot order.
    pub palette_slots: Vec<u32>,
    /// Ragdoll pose words staged in the side-data buffer
    /// (`IkEntry::ragdoll.len()`): the region [`Self::record_ragdoll_pose`]
    /// can fill from the device.
    pub ragdoll_words: u64,
    /// Motion-vector history copies `(previous, current)` per slot: the
    /// palette lives only on the GPU, so the previous bytes come from the
    /// history buffer instead of a host rebuild. A first-seen slot has no
    /// entry and its motion stays invalid.
    pub history: Vec<(u32, u32)>,
    /// Attached objects the node stage patches, in record order: their
    /// per-object slots key the attach motion history, and a skinned target's
    /// palette is patched by [`IkDraw::palette_attaches`].
    pub attach_targets: Vec<ornis_core::Entity>,
    /// Palette slot of every skinned attached object, with its entity: the
    /// attach pass patches these slots after the solve, so their history is
    /// published here and copied back next frame keyed by entity (#563).
    pub attach_palette_slots: Vec<(ornis_core::Entity, u32)>,
    /// Whether any attachment of the group targets a palette: the attach
    /// pass is dispatched only then.
    pub palette_attaches: bool,
}

impl IkDraw {
    /// Byte offset of the ragdoll records inside the side-data buffer: the
    /// palette slot list comes first. Consumers of the GPU→GPU hand-off
    /// ([`Self::record_ragdoll_pose`]) address the region here.
    pub fn ragdoll_offset(&self) -> u64 {
        self.palette_slots.len() as u64 * WORD_BYTES
    }

    /// Records a GPU→GPU copy of `joints` ragdoll pose records from `source`
    /// into the side-data region of this draw: the hand-off point for a
    /// device-resident ragdoll chain. The chain's owner records this after
    /// its own dispatch and before [`IkCompute::record`] consumes the pass,
    /// so the pose never comes back to the CPU; `source` stays the
    /// producer's buffer.
    ///
    /// `source_offset` and the destination offset are 4-byte aligned;
    /// `source` needs `COPY_SRC` (the side-data buffer has `COPY_DST`).
    /// Returns `false` (recording nothing) when no ragdoll region was
    /// staged, `joints` does not fit it, or the source range is out of
    /// bounds.
    // qual:api — render-side hand-off point for a device-resident ragdoll;
    // its first in-tree reader is the GPU gate.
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
        if !source_offset.is_multiple_of(WORD_BYTES) || source_offset + size > source.size() {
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
    /// The per-object model history pass (`cs_main_history_*`, #563).
    history: history::HistoryCompute,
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
            history: history::HistoryCompute::new(device, &shader),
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

    /// Copies the per-object model history into the records' previous model,
    /// before the solve overwrites the model (#563). `source` carries the slot
    /// count and the order flag: an order that changed since the history was
    /// published skips the copy, because a slot may then hold another
    /// entity's matrix.
    // qual:allow(srp, max_parameters=6) reason: "the device, the encoder, the history source, the records, the history and the slot count: one dispatch's whole input"
    pub fn record_history_previous(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        source: &wgpu::Buffer,
        per_object: &wgpu::Buffer,
        history: &wgpu::Buffer,
        slots: u32,
    ) {
        self.history.record_previous(
            device,
            encoder,
            history::HistoryBuffers {
                source,
                per_object,
                history,
            },
            slots,
        );
    }

    /// Publishes this frame's solved per-object models as next frame's
    /// history, after the attach pass (#563).
    // qual:allow(srp, max_parameters=6) reason: "the device, the encoder, the history source, the records, the history and the slot count: one dispatch's whole input"
    pub fn record_history_publish(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        source: &wgpu::Buffer,
        per_object: &wgpu::Buffer,
        history: &wgpu::Buffer,
        slots: u32,
    ) {
        self.history.record_publish(
            device,
            encoder,
            history::HistoryBuffers {
                source,
                per_object,
                history,
            },
            slots,
        );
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
mod tests;
