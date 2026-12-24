//! GPU per-object model history of the IK pre-pass (issue #563).
//!
//! The IK node stage patches attached objects' per-object models on the GPU,
//! so the host cannot rebuild their `previous_model` from the CPU reference.
//! A per-slot model history lives on the GPU instead: before the solve the
//! history is copied into every record's `previous_model`, after the attach
//! pass the solved model is published as next frame's history. The kernel
//! (`cs_main_history_previous` / `cs_main_history_publish`, see
//! `ornis-gpu-ik::history`) reads a small source block: the slot count, an
//! order flag and a mapping of current dense slot → dense slot at
//! publication (a publication-generation word rides along for diagnostics;
//! the kernel keys off the order flag). When the dense slot order did not
//! change, history slot `i` belongs to the entity at slot `i` and the copy is
//! the identity. When it changed, the mapping restores the per-entity
//! correspondence: slot `i` reprojects from the history of the slot its
//! entity occupied at the last publication, and a slot without published
//! history keeps the CPU-staged previous model. The publish re-aligns the
//! history to the new order.

use super::{WORKGROUP, bind_entry, storage};

/// Entry point of the previous-model copy.
pub(super) const HISTORY_ENTRY_PREVIOUS: &str = "cs_main_history_previous";
/// Entry point of the history publication.
pub(super) const HISTORY_ENTRY_PUBLISH: &str = "cs_main_history_publish";

/// Binding of the history source block in the history entries: the same slot
/// as the main pass's root records, bound to a different buffer.
pub const HISTORY_SOURCE_BINDING: u32 = super::ROOTS_BINDING;
/// Binding of the per-slot model history in the history entries: the same
/// slot as the main pass's solver scratch, bound to a different buffer.
pub const HISTORY_MODELS_BINDING: u32 = super::SCRATCH_BINDING;

/// Header words of the history source block: the slot count, the order flag
/// and the publication generation (mirrors `ornis_gpu_ik::layout`). The slot
/// mapping follows, one word per slot.
pub const HISTORY_SOURCE_WORDS: u32 = 3;
/// Word of the slot count in the history source block.
pub const HISTORY_SOURCE_COUNT: u32 = 0;
/// Word of the order flag: `0` means the dense slot order did not change
/// since the history was published, so the mapping is not read; any other
/// value makes the previous-model copy use it.
pub const HISTORY_SOURCE_ORDER_KEPT: u32 = 1;
/// Word of the publication generation the mapping was computed against.
/// Diagnostic only: the kernel keys the mapping path off the order flag and
/// never reads this word; the host decides alignment with its own generation
/// counter and writes the word for readback and tests.
pub const HISTORY_SOURCE_GENERATION: u32 = 2;
/// First word of the slot mapping: word `HISTORY_SOURCE_MAPPING + i` holds
/// the dense index slot `i`'s entity occupied when the history was published,
/// or [`HISTORY_SLOT_NONE`].
pub const HISTORY_SOURCE_MAPPING: u32 = 3;
/// Mapping sentinel: the entity at this slot has no published history.
pub const HISTORY_SLOT_NONE: u32 = u32::MAX;

const _: () = {
    // The header is fixed: the mapping starts right after the three words the
    // shader reads by name.
    assert!(HISTORY_SOURCE_WORDS == HISTORY_SOURCE_MAPPING);
    assert!(HISTORY_SOURCE_COUNT == 0);
    assert!(HISTORY_SOURCE_ORDER_KEPT == 1);
    assert!(HISTORY_SOURCE_GENERATION == 2);
};

/// Binding of the history source block (header words, then the mapping).
const SOURCE_BINDING: u32 = HISTORY_SOURCE_BINDING;
/// Binding of the per-slot model history.
const HISTORY_BINDING: u32 = HISTORY_MODELS_BINDING;
/// Binding of the per-object records.
const PER_OBJECTS_BINDING: u32 = super::PER_OBJECTS_BINDING;

/// The dense entity order the per-object history was last published for, its
/// inverse lookup, and the publication generation the snapshot belongs to.
///
/// The history buffer is slot-aligned: a frame whose dense order differs from
/// this snapshot can only reproject slot `i` from the slot the entity at `i`
/// occupied here. [`Renderer3D::upload_records`] writes the mapping into the
/// history source; a buffer growth clears the snapshot and bumps the
/// generation, so no upload can claim an alignment that a recreated empty
/// history cannot honour.
///
/// [`Renderer3D::upload_records`]: crate::renderer::Renderer3D::upload_records
#[derive(Debug, Default)]
pub(crate) struct HistoryAlignment {
    /// Entity at each dense slot, in slot order.
    pub(crate) entities: Vec<ornis_core::Entity>,
    /// Entity → dense slot of [`Self::entities`].
    pub(crate) index: std::collections::HashMap<ornis_core::Entity, u32>,
    /// Generation of the publication that produced the snapshot.
    pub(crate) generation: u32,
}

/// The three buffers one history dispatch binds: the source block, the
/// per-object records and the model history.
pub(super) struct HistoryBuffers<'a> {
    /// Source block: header words, then the slot mapping.
    pub source: &'a wgpu::Buffer,
    /// Per-object records (the previous model is read or written here).
    pub per_object: &'a wgpu::Buffer,
    /// One model matrix per per-object slot.
    pub history: &'a wgpu::Buffer,
}

/// The history pass: two pipelines over one bind-group layout.
pub(super) struct HistoryCompute {
    previous: wgpu::ComputePipeline,
    publish: wgpu::ComputePipeline,
    layout: wgpu::BindGroupLayout,
}

impl HistoryCompute {
    /// Builds the pipelines and the layout over the already-created IK
    /// shader module (one call per device).
    pub(super) fn new(device: &wgpu::Device, shader: &wgpu::ShaderModule) -> Self {
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty,
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("per-object history layout"),
            entries: &[
                entry(SOURCE_BINDING, storage(true)),
                entry(HISTORY_BINDING, storage(false)),
                entry(PER_OBJECTS_BINDING, storage(false)),
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("per-object history pipeline layout"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let create = |label: &str, entry: &str| {
            device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some(label),
                layout: Some(&pipeline_layout),
                module: shader,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                cache: None,
            })
        };
        Self {
            previous: create("per-object history previous", HISTORY_ENTRY_PREVIOUS),
            publish: create("per-object history publish", HISTORY_ENTRY_PUBLISH),
            layout,
        }
    }

    /// Copies the history into the records' previous model (order kept).
    pub(super) fn record_previous(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        buffers: HistoryBuffers<'_>,
        slots: u32,
    ) {
        self.record(device, encoder, &self.previous, buffers, slots);
    }

    /// Publishes the solved models as next frame's history.
    pub(super) fn record_publish(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        buffers: HistoryBuffers<'_>,
        slots: u32,
    ) {
        self.record(device, encoder, &self.publish, buffers, slots);
    }

    /// Records one dispatch of `pipeline` over `slots` records.
    fn record(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        pipeline: &wgpu::ComputePipeline,
        buffers: HistoryBuffers<'_>,
        slots: u32,
    ) {
        if slots == 0 {
            return;
        }
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("per-object history bind group"),
            layout: &self.layout,
            entries: &[
                bind_entry(SOURCE_BINDING, buffers.source.as_entire_binding()),
                bind_entry(HISTORY_BINDING, buffers.history.as_entire_binding()),
                bind_entry(PER_OBJECTS_BINDING, buffers.per_object.as_entire_binding()),
            ],
        });
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor::default());
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &bind, &[]);
        pass.dispatch_workgroups(slots.div_ceil(WORKGROUP), 1, 1);
    }
}
