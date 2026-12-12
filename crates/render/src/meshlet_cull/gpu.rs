//! GPU side of the meshlet culling: the pipeline of the
//! `ornis-gpu-meshlet-cull` kernel, the output and draw record it fills,
//! and the bind group over the culler's and the mesh's buffers (rebuilt
//! when one of them changes).
//!
//! A frame stages first ([`MeshletCull::stage`]): the level records and the
//! draw record's reset go out as queue writes, which land before every
//! command of the next submit — so one view is culled per submit. The
//! dispatches are then recorded into the frame's encoder
//! ([`MeshletCull::record`]) after the instance culler's compaction, with a
//! copy of the slot counter for the readback (`readback`) that grows the
//! output when a frame kept more pairs than it holds.

use std::num::NonZeroU64;

use super::{
    MESHLET_BLOCK_INDICES, MESHLET_SLOT_WORDS, MeshletFrame, MeshletGeometry, MeshletParams,
    MeshletView, meshlet_chunks,
};
use crate::gpu_culling::Culler;
use crate::lod::MAX_LOD_LEVELS;
use readback::KeptReadback;

/// Generated from `crates/gpu-meshlet-cull` (`cs_main`) by
/// `cargo xtask build-shaders`; CI checks it for drift.
const CULL_WGSL: &str = include_str!("cull_generated.wgsl");
/// Entry point of the kernel.
const ENTRY: &str = "cs_main";
/// Bytes of one level record.
const PARAMS_BYTES: u64 = std::mem::size_of::<MeshletParams>() as u64;
/// Invocations per workgroup along `x` (listed instances).
pub(super) const WORKGROUP: u32 = 64;
// The instance culler's workgroup bounds the listed instances (see
// `dispatch`).
const _: () = assert!(WORKGROUP == crate::gpu_culling::CULL_WORKGROUP_SIZE);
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
pub(super) const SLOT_COUNTER_WORD: usize = 5;
/// Byte offset of the slot counter in the draw record.
const SLOT_COUNTER_BYTES: u64 = SLOT_COUNTER_WORD as u64 * WORD_BYTES;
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
/// a queue write resets it, the readback and the gate copy it out.
const DRAW_USAGE: wgpu::BufferUsages = wgpu::BufferUsages::INDIRECT
    .union(wgpu::BufferUsages::STORAGE)
    .union(wgpu::BufferUsages::COPY_DST)
    .union(wgpu::BufferUsages::COPY_SRC);
/// Usage of the output: the kernel writes it, the draw reads its index
/// blocks and the vertex stage its slot records, the gate reads it back.
const OUTPUT_USAGE: wgpu::BufferUsages = wgpu::BufferUsages::STORAGE
    .union(wgpu::BufferUsages::INDEX)
    .union(wgpu::BufferUsages::COPY_SRC);

/// What the last completed readback found: the pairs one frame kept and
/// the output slots it had.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MeshletStats {
    /// Pairs the frame kept, the ones dropped past the capacity included.
    pub kept: u32,
    /// Output slots of that frame.
    pub capacity: u32,
}

impl MeshletStats {
    /// Whether the frame kept more pairs than its output held (the extra
    /// meshlets did not draw; the output grows for the next frames).
    #[must_use]
    pub fn overflowed(&self) -> bool {
        self.kept > self.capacity
    }
}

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
    /// Most workgroup rows of one dispatch: a level of more meshlets runs
    /// in several dispatches, one record each.
    rows: u32,
    /// One record per dispatch, [`Self::stride`] apart; grows with them.
    params: wgpu::Buffer,
    /// The indirect args of the draw, then the slot counter.
    draw: wgpu::Buffer,
    /// The slot records, then the index blocks.
    output: wgpu::Buffer,
    /// The records of the last [`stage`](Self::stage), one per dispatch.
    records: Vec<MeshletParams>,
    /// The slot counter's readback.
    readback: KeptReadback,
    /// What the last completed readback found.
    stats: Option<MeshletStats>,
    /// The group and the buffers it binds that can change: the borrowed
    /// ones, then the records and the output.
    group: Option<(GroupKey, wgpu::BindGroup)>,
    /// The vertex stage's group over the output, the meshlet words and the
    /// vertices (see `draw`).
    vertex_group: Option<(VertexGroupKey, wgpu::BindGroup)>,
}

/// The buffers of a group that can change between two frames.
type GroupKey = ([wgpu::Buffer; BORROWED_COUNT], [wgpu::Buffer; OWNED_COUNT]);

/// The buffers of the vertex stage's group: the output, the meshlet words,
/// the vertices.
type VertexGroupKey = [wgpu::Buffer; VERTEX_GROUP_COUNT];

/// Changing buffers the culling owns in its group: records, output.
const OWNED_COUNT: usize = 2;
/// Buffers of the vertex stage's group.
const VERTEX_GROUP_COUNT: usize = 3;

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

/// Bytes of a record buffer holding `count` records `stride` apart,
/// rounded up to a power of two of records (at least one).
fn records_bytes(stride: u64, count: usize) -> u64 {
    stride * (count.max(1) as u64).next_power_of_two()
}

/// The records of every drawn level of `levels` under `frame`: one per
/// chunk of at most `rows` meshlets ([`meshlet_chunks`]).
fn level_records(
    frame: &MeshletFrame,
    levels: &[std::ops::Range<u32>],
    drawn: u32,
    rows: u32,
) -> Vec<MeshletParams> {
    levels
        .iter()
        .take(drawn as usize)
        .zip(0..)
        .flat_map(|(meshlets, level)| {
            meshlet_chunks(meshlets, rows).map(move |chunk| frame.level(level, &chunk))
        })
        .collect()
}

/// Bytes of an output of `capacity` slots.
fn output_bytes(capacity: u32) -> u64 {
    SLOT_BYTES * u64::from(capacity)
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

/// The bytes of `records` at `stride` bytes each (at least one record's
/// room), as the record buffer holds them.
fn record_bytes(records: &[MeshletParams], stride: u64) -> Vec<u8> {
    let stride = usize::try_from(stride).unwrap_or(usize::MAX);
    let mut bytes = vec![0u8; stride * records.len().max(1)];
    for (chunk, record) in bytes.chunks_exact_mut(stride).zip(records) {
        chunk[..size_of::<MeshletParams>()].copy_from_slice(bytemuck::bytes_of(record));
    }
    bytes
}

/// The output slots after a frame kept `kept` pairs into `capacity`: the
/// next power of two holding them when they overflowed, at most what one
/// storage binding of `limits` holds.
fn grown_capacity(limits: &wgpu::Limits, capacity: u32, kept: u32) -> u32 {
    let wanted = Some(kept)
        .filter(|&kept| kept > capacity)
        .map_or(capacity, |kept| {
            kept.checked_next_power_of_two().unwrap_or(u32::MAX)
        });
    fitting_capacity(limits, wanted)
}

/// Records one dispatch per record of `records` with meshlets into
/// `encoder`: `x` over the `region` slots a level lists, `y` over the
/// record's meshlets (at most `max`: [`level_records`] chunks them). The
/// `x` cap is the instance culler's own: its dispatch covers a region's
/// instances in one dimension at the same 64 per workgroup, so a region
/// never lists more than `max` workgroups of them.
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
        // The record buffer stays far below `u32::MAX` bytes: a chunk per
        // 65 535 meshlets of a level.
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
    /// many as one storage binding holds (and at least one); the output
    /// grows when a frame keeps more pairs (see [`Self::stage`]).
    #[must_use]
    pub fn new(device: &wgpu::Device, capacity: u32) -> Self {
        let limits = device.limits();
        let capacity = fitting_capacity(&limits, capacity);
        let stride = record_stride(&limits);
        let layout = Self::layout(device);
        let params_bytes = records_bytes(stride, MAX_LOD_LEVELS);
        let output_bytes = output_bytes(capacity);
        Self {
            pipeline: Self::pipeline(device, &layout),
            layout,
            stride,
            capacity,
            rows: limits.max_compute_workgroups_per_dimension,
            params: buffer(device, "meshlet records", params_bytes, PARAMS_USAGE),
            draw: buffer(device, "meshlet draw", DRAW_BYTES, DRAW_USAGE),
            output: buffer(device, "meshlet output", output_bytes, OUTPUT_USAGE),
            records: Vec::new(),
            readback: KeptReadback::new(device),
            stats: None,
            group: None,
            vertex_group: None,
        }
    }

    /// Stages the culling of every level `culler` draws this frame against
    /// `geometry`'s meshlets under `view`: the draw record's reset and one
    /// record per dispatch, as queue writes. Call it once per submit, after
    /// the culler staged its frame and after the previous frame's submit
    /// (it also advances the readback, growing the output when an earlier
    /// frame overflowed it).
    ///
    /// The output holds the pairs `view` keeps, for that view only: the
    /// cone test drops meshlets facing away from `view.eye`, so a pass
    /// from another point (a shadow map, a reflection) needs its own run,
    /// or `backface` off and a frustum covering it.
    pub fn stage(
        &mut self,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        culler: &Culler,
        geometry: &MeshletGeometry,
        view: &MeshletView,
    ) {
        self.advance_readback(device);
        let frame = MeshletFrame::new(view, culler.region(), self.capacity);
        let records = level_records(&frame, &geometry.levels, culler.drawn_levels(), self.rows);
        self.fit_records(device, records.len());
        queue.write_buffer(&self.draw, 0, bytemuck::bytes_of(&DRAW_RESET));
        queue.write_buffer(&self.params, 0, &record_bytes(&records, self.stride));
        self.records = records;
    }

    /// Records the dispatches of the last [`stage`](Self::stage) into
    /// `encoder`, after the instance culler's compaction (already recorded
    /// there): one per level with meshlets, several for a level of more
    /// meshlets than a dispatch has rows. Then the copy of the slot counter
    /// for the readback, unless one is in flight.
    pub fn record(
        &mut self,
        (device, encoder): (&wgpu::Device, &mut wgpu::CommandEncoder),
        culler: &Culler,
        geometry: &MeshletGeometry,
    ) {
        let borrowed = [
            &culler.src_buffer,
            &culler.visible_indices,
            &culler.args_buffer,
            &geometry.words,
            &geometry.bounds,
        ];
        let group = self.group(device, borrowed);
        dispatch(
            (encoder, &self.pipeline, &group),
            &self.records,
            self.stride,
            self.rows,
        );
        self.readback
            .copy(encoder, (&self.draw, SLOT_COUNTER_BYTES));
    }

    /// What the last completed readback found; [`None`] before the first.
    #[must_use]
    pub fn stats(&self) -> Option<MeshletStats> {
        self.stats
    }

    /// Advances the readback; a completed one sets [`Self::stats`] and grows
    /// the output to hold what that frame kept (the groups follow it
    /// through their keys).
    fn advance_readback(&mut self, device: &wgpu::Device) {
        let Some(kept) = self.readback.poll() else {
            return;
        };
        let capacity = self.capacity;
        self.stats = Some(MeshletStats { kept, capacity });
        let grown = grown_capacity(&device.limits(), capacity, kept);
        if grown > capacity {
            self.capacity = grown;
            self.output = buffer(device, "meshlet output", output_bytes(grown), OUTPUT_USAGE);
        }
    }

    /// Lowers the workgroup rows of one dispatch to `rows` (at least one),
    /// so the device gate splits small levels into chunks.
    // qual:api — the meshlet parity gate (separate crate root) calls it.
    #[cfg(feature = "test-util")]
    #[doc(hidden)]
    pub fn limit_rows(&mut self, rows: u32) {
        self.rows = rows.clamp(1, self.rows);
    }

    /// Grows the record buffer to hold `count` records (the group follows
    /// it through its key).
    fn fit_records(&mut self, device: &wgpu::Device, count: usize) {
        let bytes = records_bytes(self.stride, count);
        let grown = Some(bytes)
            .filter(|&bytes| self.params.size() < bytes)
            .map(|bytes| buffer(device, "meshlet records", bytes, PARAMS_USAGE));
        grown.into_iter().for_each(|params| self.params = params);
    }

    /// The group over `borrowed` (see [`STORAGE_BINDINGS`]), the records,
    /// the draw record and the output; rebuilt when a borrowed buffer
    /// changed.
    fn group(
        &mut self,
        device: &wgpu::Device,
        borrowed: [&wgpu::Buffer; BORROWED_COUNT],
    ) -> wgpu::BindGroup {
        let owned = (
            borrowed.map(Clone::clone),
            [self.params.clone(), self.output.clone()],
        );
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

mod draw;
mod readback;
#[cfg(feature = "test-util")]
mod snapshot;

#[cfg(feature = "test-util")]
pub use snapshot::MeshletSnapshot;
