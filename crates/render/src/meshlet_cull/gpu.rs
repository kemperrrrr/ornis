//! GPU side of the meshlet culling: the pipeline of the
//! `ornis-gpu-meshlet-cull` kernel, the instance lists and draw records it
//! fills, and the bind group over the culler's and the mesh's buffers
//! (rebuilt when one of them changes).
//!
//! A frame stages first ([`MeshletCull::stage`]): the level records go out
//! as queue writes, which land before every command of the next submit —
//! so one view is culled per submit. The commands are then recorded into
//! the frame's encoder ([`MeshletCull::record`]) after the instance
//! culler's compaction: the copy of the geometry's draw template over the
//! draw records, the args pass (`args`) sizing each dispatch from the
//! listed counts, the culling dispatched indirectly, and a copy of the draw
//! records for the readback (`readback`). The draw (`draw`) then issues one
//! indexed indirect draw per meshlet.

use std::num::NonZeroU64;

use super::{MeshletFrame, MeshletGeometry, MeshletParams, MeshletView};
use crate::gpu_culling::Culler;
use crate::lod::MAX_LOD_LEVELS;
use args::DispatchArgs;
use readback::KeptReadback;
use records::{level_records, record_bytes, record_stride, records_bytes};
use wiring::{buffer, dispatch, pipeline, storage_entry};

pub use readback::MeshletStats;

/// Entry point of the kernel.
const ENTRY: &str = "cs_main_meshlet";
/// Bytes of one level record.
const PARAMS_BYTES: u64 = std::mem::size_of::<MeshletParams>() as u64;
/// Invocations per workgroup along `x` (listed instances).
pub(super) const WORKGROUP: u32 = 64;
// The instance culler's workgroup bounds the listed instances (see
// `dispatch`).
const _: () = assert!(WORKGROUP == crate::gpu_culling::CULL_WORKGROUP_SIZE);
/// Bytes of one word.
const WORD_BYTES: u64 = std::mem::size_of::<u32>() as u64;
/// Word of a draw record's instance count.
pub(super) const INSTANCE_COUNT_WORD: usize = 1;
/// Bytes of the first draw buffer and output (they grow to the geometry
/// and the culler).
const INITIAL_BYTES: u64 = 256;
/// Binding of the level records (dynamic offset).
const PARAMS_BINDING: u32 = 0;
/// Storage buffers of the group.
const STORAGE_COUNT: usize = 6;
/// Storage buffers the culler and the mesh provide (the first four).
const BORROWED_COUNT: usize = 4;
/// Bindings of the storage buffers, in [`MeshletCull::group`]'s order:
/// records, visible slots, culler args, meshlet bounds, draw records,
/// instance lists.
const STORAGE_BINDINGS: [u32; STORAGE_COUNT] = [1, 2, 3, 5, 6, 7];
/// Which of [`STORAGE_BINDINGS`] the kernel writes.
const WRITTEN: [bool; STORAGE_COUNT] = [false, false, false, false, true, true];
/// Usage of the level records.
const PARAMS_USAGE: wgpu::BufferUsages =
    wgpu::BufferUsages::UNIFORM.union(wgpu::BufferUsages::COPY_DST);
/// Usage of the draw buffer: the kernel counts into it, the draws read it,
/// the template copy resets it, the readback and the gate copy it out.
const DRAW_USAGE: wgpu::BufferUsages = wgpu::BufferUsages::INDIRECT
    .union(wgpu::BufferUsages::STORAGE)
    .union(wgpu::BufferUsages::COPY_DST)
    .union(wgpu::BufferUsages::COPY_SRC);
/// Usage of the instance lists: the kernel writes them, the vertex stage
/// reads them, the gate reads them back.
const OUTPUT_USAGE: wgpu::BufferUsages =
    wgpu::BufferUsages::STORAGE.union(wgpu::BufferUsages::COPY_SRC);

/// How one frame lays out the instance lists.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct ListLayout {
    /// Slots of one culler region: the longest a list gets.
    region: u32,
    /// Words between two lists.
    stride: u32,
    /// Meshlets of the drawn levels (the first ones): the draws issued.
    drawn: u32,
}

/// Pipeline, instance lists and draw records of the meshlet culling.
pub struct MeshletCull {
    /// The kernel's pipeline.
    pipeline: wgpu::ComputePipeline,
    /// The args pass sizing each dispatch.
    args: DispatchArgs,
    /// Layout of its one group.
    layout: wgpu::BindGroupLayout,
    /// Bytes between two level records: [`PARAMS_BYTES`] rounded up to the
    /// uniform offset alignment.
    stride: u64,
    /// Most workgroup rows of one dispatch: a level of more meshlets runs
    /// in several dispatches, one record each.
    rows: u32,
    /// One record per dispatch, [`Self::stride`] apart; grows with them.
    params: wgpu::Buffer,
    /// One draw record per meshlet.
    draw: wgpu::Buffer,
    /// One instance list per meshlet.
    output: wgpu::Buffer,
    /// The lists of the last [`stage`](Self::stage).
    lists: ListLayout,
    /// The records of the last [`stage`](Self::stage), one per dispatch.
    records: Vec<MeshletParams>,
    /// The draw records' readback.
    readback: KeptReadback,
    /// What the last completed readback found.
    stats: Option<MeshletStats>,
    /// The group and the buffers it binds that can change: the borrowed
    /// ones, then the records, the draw buffer and the output.
    group: Option<(GroupKey, wgpu::BindGroup)>,
    /// The vertex stage's group per drawn meshlet (see `draw`).
    list_groups: Option<(ListGroupKey, Vec<wgpu::BindGroup>)>,
}

/// The buffers of a group that can change between two frames.
type GroupKey = ([wgpu::Buffer; BORROWED_COUNT], [wgpu::Buffer; OWNED_COUNT]);

/// What the list groups bind: the output under one layout.
type ListGroupKey = (wgpu::Buffer, ListLayout);

/// Changing buffers the culling owns in its group: records, draw buffer,
/// output.
const OWNED_COUNT: usize = 3;

/// Words between two instance lists of a culler with `region` slots per
/// region under `limits`: the region rounded up to the storage offset
/// alignment (each list binds at its own offset).
fn list_stride(limits: &wgpu::Limits, region: u32) -> u32 {
    let align = limits.min_storage_buffer_offset_alignment / WORD_BYTES as u32;
    region.max(1).next_multiple_of(align.max(1))
}

/// Bytes of the lists of `meshlets` meshlets `stride` words apart, when one
/// storage binding of `limits` holds them.
fn fitting_output(limits: &wgpu::Limits, meshlets: u32, stride: u32) -> Option<u64> {
    let bytes = u64::from(meshlets) * u64::from(stride) * WORD_BYTES;
    Some(bytes).filter(|&bytes| {
        bytes
            <= limits
                .max_storage_buffer_binding_size
                .min(limits.max_buffer_size)
    })
}

impl MeshletCull {
    /// Builds the pipeline; the draw buffer and the lists grow to the first
    /// staged geometry and culler.
    #[must_use]
    pub fn new(device: &wgpu::Device) -> Self {
        let limits = device.limits();
        let stride = record_stride(&limits);
        let layout = Self::layout(device);
        let params_bytes = records_bytes(stride, MAX_LOD_LEVELS);
        Self {
            pipeline: pipeline(device, &layout, ENTRY),
            args: DispatchArgs::new(device),
            layout,
            stride,
            rows: limits.max_compute_workgroups_per_dimension,
            params: buffer(device, "meshlet records", params_bytes, PARAMS_USAGE),
            draw: buffer(device, "meshlet draws", INITIAL_BYTES, DRAW_USAGE),
            output: buffer(device, "meshlet lists", INITIAL_BYTES, OUTPUT_USAGE),
            lists: ListLayout::default(),
            records: Vec::new(),
            readback: KeptReadback::new(device),
            stats: None,
            group: None,
            list_groups: None,
        }
    }

    /// Stages the culling of every level `culler` draws this frame against
    /// `geometry`'s meshlets under `view`: one record per dispatch, as
    /// queue writes. Call it once per submit, after the culler staged its
    /// frame and after the previous frame's submit (it also advances the
    /// readback). Whether it staged: [`false`] when the lists (a region's
    /// room per meshlet) pass one storage binding, and nothing is culled.
    ///
    /// The lists hold the pairs `view` keeps, for that view only: the cone
    /// test drops meshlets facing away from `view.eye`, so a pass from
    /// another point (a shadow map, a reflection) needs its own run, or
    /// `backface` off and a frustum covering it.
    pub fn stage(
        &mut self,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        culler: &Culler,
        geometry: &MeshletGeometry,
        view: &MeshletView,
    ) -> bool {
        self.advance_readback();
        let stride = self.fit_lists(device, culler.region(), geometry);
        stride
            .map(|stride| self.stage_records((device, queue), (culler, geometry, view), stride))
            .is_some()
    }

    /// Grows the lists to `geometry`'s meshlets at a stride holding
    /// `region` slots each, and the draw buffer to its records; the stride,
    /// or [`None`] (nothing grown) when the lists pass one storage binding.
    fn fit_lists(
        &mut self,
        device: &wgpu::Device,
        region: u32,
        geometry: &MeshletGeometry,
    ) -> Option<u32> {
        let limits = device.limits();
        let stride = list_stride(&limits, region);
        let output = fitting_output(&limits, geometry.meshlets, stride);
        output.map(|bytes| {
            let lists = ("meshlet lists", OUTPUT_USAGE);
            self.output = grown(device, (&self.output, bytes), lists);
            let draws = (&self.draw, geometry.draws.size());
            self.draw = grown(device, draws, ("meshlet draws", DRAW_USAGE));
            stride
        })
    }

    /// Writes the records of every level `culler` draws against
    /// `geometry`'s meshlets under `view`, their lists `stride` words apart.
    fn stage_records(
        &mut self,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        (culler, geometry, view): (&Culler, &MeshletGeometry, &MeshletView),
        stride: u32,
    ) {
        let frame = MeshletFrame {
            group_limit: device.limits().max_compute_workgroups_per_dimension,
            ..MeshletFrame::new(view, culler.region(), stride)
        };
        let drawn = culler.drawn_levels();
        let records = level_records(&frame, &geometry.levels, drawn, self.rows);
        self.fit_records(device, records.len());
        self.args.fit(device, records.len());
        queue.write_buffer(&self.params, 0, &record_bytes(&records, self.stride));
        self.records = records;
        self.lists = ListLayout {
            region: culler.region(),
            stride,
            drawn: drawn_meshlets(&geometry.levels, drawn),
        };
    }

    /// Records the commands of the last [`stage`](Self::stage) into
    /// `encoder`, after the instance culler's compaction (already recorded
    /// there): the reset of the draw records from `geometry`'s template,
    /// then one dispatch per level with meshlets (several for a level of
    /// more meshlets than a dispatch has rows), each sized by the args pass
    /// before them. Then the copy of the drawn meshlets' records for the
    /// readback, unless one is in flight.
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
            &geometry.bounds,
        ];
        let group = self.group(device, borrowed);
        encoder.copy_buffer_to_buffer(&geometry.draws, 0, &self.draw, 0, geometry.draws.size());
        self.args.record(
            (device, encoder),
            (&culler.args_buffer, &self.params),
            &self.records,
            self.stride,
        );
        dispatch(
            (encoder, &self.pipeline, &group),
            &self.records,
            self.stride,
            self.args.dispatches(),
        );
        self.readback
            .copy(device, encoder, (&self.draw, self.lists.drawn));
    }

    /// What the last completed readback found; [`None`] before the first.
    #[must_use]
    pub fn stats(&self) -> Option<MeshletStats> {
        self.stats
    }

    /// Advances the readback; a completed one sets [`Self::stats`].
    fn advance_readback(&mut self) {
        let meshlets = self.lists.drawn;
        let stats = self
            .readback
            .poll()
            .map(|kept| MeshletStats { kept, meshlets });
        stats.into_iter().for_each(|stats| self.stats = Some(stats));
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
            [self.params.clone(), self.draw.clone(), self.output.clone()],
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
}

/// The meshlets of the first `drawn` of `levels` (finest first, back to
/// back from meshlet `0`): one past the last one's.
fn drawn_meshlets(levels: &[std::ops::Range<u32>], drawn: u32) -> u32 {
    levels
        .iter()
        .take(drawn as usize)
        .map(|meshlets| meshlets.end)
        .max()
        .unwrap_or(0)
}

/// `current`, or a new buffer labelled `label` with `usage` of at least
/// `bytes` when `current` is shorter.
fn grown(
    device: &wgpu::Device,
    (current, bytes): (&wgpu::Buffer, u64),
    (label, usage): (&str, wgpu::BufferUsages),
) -> wgpu::Buffer {
    match current.size() < bytes {
        true => buffer(device, label, bytes, usage),
        false => current.clone(),
    }
}

mod args;
mod draw;
mod readback;
mod records;
#[cfg(feature = "test-util")]
mod snapshot;
mod wiring;

#[cfg(feature = "test-util")]
pub use snapshot::MeshletSnapshot;
