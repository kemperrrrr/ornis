//! GPU per-object model history of the IK pre-pass (issue #563).
//!
//! The IK node stage patches attached objects' per-object models on the GPU,
//! so the host cannot rebuild their `previous_model` from the CPU reference.
//! A per-slot model history lives on the GPU instead: before the solve the
//! history is copied into every record's `previous_model`, after the attach
//! pass the solved model is published as next frame's history. The kernel
//! (`cs_main_history_previous` / `cs_main_history_publish`, see
//! `ornis-gpu-ik::history`) reads a small source block: the slot count and an
//! order flag. When the dense slot order changed between frames, history slot
//! `i` may belong to another entity, so the copy is skipped for that frame
//! and the CPU-staged previous model stays; the publish re-aligns the history.

use super::{WORKGROUP, bind_entry, storage};

/// Entry point of the previous-model copy.
pub(super) const HISTORY_ENTRY_PREVIOUS: &str = "cs_main_history_previous";
/// Entry point of the history publication.
pub(super) const HISTORY_ENTRY_PUBLISH: &str = "cs_main_history_publish";

/// Binding of the history source words (count, order flag).
const SOURCE_BINDING: u32 = 0;
/// Binding of the per-slot model history.
const HISTORY_BINDING: u32 = 4;
/// Binding of the per-object records.
const PER_OBJECTS_BINDING: u32 = 7;

/// The three buffers one history dispatch binds: the source words, the
/// per-object records and the model history.
pub(super) struct HistoryBuffers<'a> {
    /// Source words: slot count, then the order flag.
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
