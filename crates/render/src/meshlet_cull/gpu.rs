//! GPU side of the meshlet culling: the pipeline of the
//! `ornis-gpu-meshlet-cull` kernel, the output and draw record it fills,
//! and the bind group over the culler's and the mesh's buffers (rebuilt
//! when one of them changes).
//!
//! The level records and the draw record's reset reach the GPU through a
//! staging buffer copied in the frame's encoder, ordered with the
//! dispatches they feed (a queue write would land before every command of
//! the next submit).

use std::num::NonZeroU64;

use wgpu::util::DeviceExt;

use super::{
    MESHLET_BLOCK_INDICES, MESHLET_SLOT_WORDS, MeshletFrame, MeshletGeometry, MeshletParams,
    MeshletView,
};
use crate::gpu_culling::Culler;
use crate::lod::MAX_LOD_LEVELS;

/// Generated from `crates/gpu-meshlet-cull` (`cs_main`) by
/// `cargo xtask build-shaders`; CI checks it for drift.
const CULL_WGSL: &str = include_str!("cull_generated.wgsl");
/// Entry point of the kernel.
const ENTRY: &str = "cs_main";
/// Bytes of one level record.
const PARAMS_BYTES: u64 = std::mem::size_of::<MeshletParams>() as u64;
/// Invocations per workgroup along `x` (listed instances).
pub(super) const WORKGROUP: u32 = 64;
/// Bytes of one word.
const WORD_BYTES: u64 = std::mem::size_of::<u32>() as u64;
/// Words of the draw record: the indirect args, the slot counter and two
/// of padding.
pub(super) const DRAW_WORDS: usize = 8;
/// Bytes of the draw record.
const DRAW_BYTES: u64 = DRAW_WORDS as u64 * WORD_BYTES;
/// The draw record before a frame: no index, one instance, no slot taken.
const DRAW_RESET: [u32; DRAW_WORDS] = [0, 1, 0, 0, 0, 0, 0, 0];
/// Word of the index count in the draw record.
#[cfg(any(test, feature = "test-util"))]
pub(super) const INDEX_COUNT_WORD: usize = 0;
/// Word of the slot counter in the draw record.
#[cfg(any(test, feature = "test-util"))]
pub(super) const SLOT_COUNTER_WORD: usize = 5;
/// Bytes one output slot takes: its record and its index block.
const SLOT_BYTES: u64 = (MESHLET_SLOT_WORDS + MESHLET_BLOCK_INDICES) as u64 * WORD_BYTES;
/// Binding of the level records (dynamic offset).
const PARAMS_BINDING: u32 = 0;
/// Storage buffers of the group.
const STORAGE_COUNT: usize = 7;
/// Storage buffers the culler and the mesh provide (the first five).
const BORROWED_COUNT: usize = 5;
/// Bindings of the storage buffers, in [`MeshletCull::group`]'s order:
/// records, visible slots, culler args, meshlet words, meshlet bounds,
/// draw record, output.
const STORAGE_BINDINGS: [u32; STORAGE_COUNT] = [1, 2, 3, 4, 5, 6, 7];
/// Which of [`STORAGE_BINDINGS`] the kernel writes.
const WRITTEN: [bool; STORAGE_COUNT] = [false, false, false, false, false, true, true];
/// Usage of the level records.
const PARAMS_USAGE: wgpu::BufferUsages =
    wgpu::BufferUsages::UNIFORM.union(wgpu::BufferUsages::COPY_DST);
/// Usage of the draw record: the kernel counts into it, the draw reads it,
/// the staging copy resets it and the gate reads it back.
const DRAW_USAGE: wgpu::BufferUsages = wgpu::BufferUsages::INDIRECT
    .union(wgpu::BufferUsages::STORAGE)
    .union(wgpu::BufferUsages::COPY_DST)
    .union(wgpu::BufferUsages::COPY_SRC);
/// Usage of the output: the kernel writes it, the draw reads its index
/// blocks and the gate reads it back.
const OUTPUT_USAGE: wgpu::BufferUsages = wgpu::BufferUsages::STORAGE
    .union(wgpu::BufferUsages::INDEX)
    .union(wgpu::BufferUsages::COPY_SRC);

/// Pipeline, output and draw record of the meshlet culling.
pub struct MeshletCull {
    /// The kernel's pipeline.
    pipeline: wgpu::ComputePipeline,
    /// Layout of its one group.
    layout: wgpu::BindGroupLayout,
    /// Bytes between two level records: [`PARAMS_BYTES`] rounded up to the
    /// uniform offset alignment.
    stride: u64,
    /// Output slots.
    capacity: u32,
    /// One record per level, [`Self::stride`] apart.
    params: wgpu::Buffer,
    /// The indirect args of the draw, then the slot counter.
    draw: wgpu::Buffer,
    /// The slot records, then the index blocks.
    output: wgpu::Buffer,
    /// The group and the borrowed buffers it binds.
    group: Option<([wgpu::Buffer; BORROWED_COUNT], wgpu::BindGroup)>,
}

/// The output slots of a requested `capacity` that fit one storage binding
/// of `limits` (at least one).
fn fitting_capacity(limits: &wgpu::Limits, capacity: u32) -> u32 {
    let fits =
        u32::try_from(limits.max_storage_buffer_binding_size / SLOT_BYTES).unwrap_or(u32::MAX);
    capacity.clamp(1, fits.max(1))
}

/// Bytes between two level records under `limits`.
fn record_stride(limits: &wgpu::Limits) -> u64 {
    PARAMS_BYTES.next_multiple_of(u64::from(limits.min_uniform_buffer_offset_alignment))
}

/// A compute buffer binding at `binding`, read-only unless `written`.
fn storage_entry(binding: u32, written: bool) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage {
                read_only: !written,
            },
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

/// A buffer of `bytes` labelled `label` with `usage`.
fn buffer(
    device: &wgpu::Device,
    label: &str,
    bytes: u64,
    usage: wgpu::BufferUsages,
) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: bytes,
        usage,
        mapped_at_creation: false,
    })
}

/// The staging bytes of one frame: the draw record's reset, then each of
/// `records` at `stride` bytes (at least one record's room).
fn staging_bytes(records: &[MeshletParams], stride: u64) -> Vec<u8> {
    let reset = bytemuck::bytes_of(&DRAW_RESET);
    let stride = usize::try_from(stride).unwrap_or(usize::MAX);
    let mut bytes = vec![0u8; reset.len() + stride * records.len().max(1)];
    bytes[..reset.len()].copy_from_slice(reset);
    for (chunk, record) in bytes[reset.len()..].chunks_exact_mut(stride).zip(records) {
        chunk[..size_of::<MeshletParams>()].copy_from_slice(bytemuck::bytes_of(record));
    }
    bytes
}

/// Records one dispatch per level of `records` with meshlets into
/// `encoder`: `x` over the `region` slots a level lists, `y` over its
/// meshlets, both capped at `max` workgroups.
fn dispatch(
    (encoder, pipeline, group): (
        &mut wgpu::CommandEncoder,
        &wgpu::ComputePipeline,
        &wgpu::BindGroup,
    ),
    records: &[MeshletParams],
    stride: u64,
    max: u32,
) {
    let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
        label: Some("meshlet cull"),
        timestamp_writes: None,
    });
    pass.set_pipeline(pipeline);
    for (level, record) in records.iter().enumerate() {
        if record.meshlets == 0 {
            continue;
        }
        // `MAX_LOD_LEVELS` records keep every offset far below `u32::MAX`.
        let offset = u32::try_from(level as u64 * stride).unwrap_or(u32::MAX);
        pass.set_bind_group(0, group, &[offset]);
        pass.dispatch_workgroups(
            record.region.div_ceil(WORKGROUP).min(max),
            record.meshlets.min(max),
            1,
        );
    }
}

impl MeshletCull {
    /// Builds the pipeline and an output of `capacity` slots, at most as
    /// many as one storage binding holds (and at least one).
    // qual:api — the frame wiring of stage 2b calls it; until then the
    // meshlet parity gate (separate crate root) does.
    #[must_use]
    pub fn new(device: &wgpu::Device, capacity: u32) -> Self {
        let limits = device.limits();
        let capacity = fitting_capacity(&limits, capacity);
        let stride = record_stride(&limits);
        let layout = Self::layout(device);
        let params_bytes = stride * MAX_LOD_LEVELS as u64;
        let output_bytes = SLOT_BYTES * u64::from(capacity);
        Self {
            pipeline: Self::pipeline(device, &layout),
            layout,
            stride,
            capacity,
            params: buffer(device, "meshlet records", params_bytes, PARAMS_USAGE),
            draw: buffer(device, "meshlet draw", DRAW_BYTES, DRAW_USAGE),
            output: buffer(device, "meshlet output", output_bytes, OUTPUT_USAGE),
            group: None,
        }
    }

    /// Output slots (the construction capacity after the binding limit).
    #[must_use]
    pub fn capacity(&self) -> u32 {
        self.capacity
    }

    /// The draw record: a `DrawIndexedIndirectArgs` at offset `0` over
    /// [`Self::output`]'s index blocks.
    #[must_use]
    pub fn draw_buffer(&self) -> &wgpu::Buffer {
        &self.draw
    }

    /// The output: [`Self::capacity`] slot records, then as many index
    /// blocks (the draw's index buffer from the first block's byte).
    #[must_use]
    pub fn output(&self) -> &wgpu::Buffer {
        &self.output
    }

    /// Records the culling of every level `culler` drew (its compaction
    /// already recorded into `encoder`) against `geometry`'s meshlets: the
    /// staging copies, then one dispatch per level with meshlets.
    // qual:api — the frame wiring of stage 2b calls it; until then the
    // meshlet parity gate (separate crate root) does.
    pub fn record(
        &mut self,
        (device, encoder): (&wgpu::Device, &mut wgpu::CommandEncoder),
        culler: &Culler,
        geometry: &MeshletGeometry,
        view: &MeshletView,
    ) {
        let frame = MeshletFrame::new(view, culler.region(), self.capacity);
        let records: Vec<MeshletParams> = geometry
            .levels
            .iter()
            .take(culler.drawn_levels() as usize)
            .zip(0..)
            .map(|(meshlets, level)| frame.level(level, meshlets))
            .collect();
        self.stage(device, encoder, &staging_bytes(&records, self.stride));
        let borrowed = [
            &culler.src_buffer,
            &culler.visible_indices,
            &culler.args_buffer,
            &geometry.words,
            &geometry.bounds,
        ];
        let group = self.group(device, borrowed);
        let max = device.limits().max_compute_workgroups_per_dimension;
        dispatch(
            (encoder, &self.pipeline, &group),
            &records,
            self.stride,
            max,
        );
    }

    /// Copies `bytes` ([`staging_bytes`]) into the draw record and the
    /// level records in `encoder`.
    fn stage(&self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder, bytes: &[u8]) {
        let staging = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("meshlet staging"),
            contents: bytes,
            usage: wgpu::BufferUsages::COPY_SRC,
        });
        encoder.copy_buffer_to_buffer(&staging, 0, &self.draw, 0, DRAW_BYTES);
        let records = staging.size() - DRAW_BYTES;
        encoder.copy_buffer_to_buffer(&staging, DRAW_BYTES, &self.params, 0, records);
    }

    /// The group over `borrowed` (see [`STORAGE_BINDINGS`]), the records,
    /// the draw record and the output; rebuilt when a borrowed buffer
    /// changed.
    fn group(
        &mut self,
        device: &wgpu::Device,
        borrowed: [&wgpu::Buffer; BORROWED_COUNT],
    ) -> wgpu::BindGroup {
        let owned = borrowed.map(Clone::clone);
        if let Some((_, group)) = self.group.as_ref().filter(|(cached, _)| *cached == owned) {
            return group.clone();
        }
        let storage = borrowed.into_iter().chain([&self.draw, &self.output]);
        let mut entries: Vec<wgpu::BindGroupEntry<'_>> = STORAGE_BINDINGS
            .into_iter()
            .zip(storage)
            .map(|(binding, buffer)| wgpu::BindGroupEntry {
                binding,
                resource: buffer.as_entire_binding(),
            })
            .collect();
        entries.push(wgpu::BindGroupEntry {
            binding: PARAMS_BINDING,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer: &self.params,
                offset: 0,
                size: NonZeroU64::new(PARAMS_BYTES),
            }),
        });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("meshlet cull group"),
            layout: &self.layout,
            entries: &entries,
        });
        self.group = Some((owned, group.clone()));
        group
    }

    /// The layout of the kernel's one group.
    fn layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
        let mut entries: Vec<_> = STORAGE_BINDINGS
            .into_iter()
            .zip(WRITTEN)
            .map(|(binding, written)| storage_entry(binding, written))
            .collect();
        entries.push(wgpu::BindGroupLayoutEntry {
            binding: PARAMS_BINDING,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: true,
                min_binding_size: NonZeroU64::new(PARAMS_BYTES),
            },
            count: None,
        });
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("meshlet cull layout"),
            entries: &entries,
        })
    }

    /// The kernel's pipeline over `layout`.
    fn pipeline(device: &wgpu::Device, layout: &wgpu::BindGroupLayout) -> wgpu::ComputePipeline {
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("meshlet cull pipeline layout"),
            bind_group_layouts: &[Some(layout)],
            immediate_size: 0,
        });
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("meshlet cull"),
            source: wgpu::ShaderSource::Wgsl(CULL_WGSL.into()),
        });
        device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("meshlet cull"),
            layout: Some(&pipeline_layout),
            module: &module,
            entry_point: Some(ENTRY),
            compilation_options: Default::default(),
            cache: None,
        })
    }
}

#[cfg(feature = "test-util")]
mod snapshot;

#[cfg(feature = "test-util")]
pub use snapshot::MeshletSnapshot;
