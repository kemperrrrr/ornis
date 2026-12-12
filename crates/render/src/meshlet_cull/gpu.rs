//! GPU side of the meshlet culling: the pipeline of the
//! `ornis-gpu-meshlet-cull` kernel, the instance lists and draw records it
//! fills, and the bind group over the culler's and the mesh's buffers
//! (rebuilt when one of them changes).
//!
//! A frame stages first ([`MeshletCull::stage`]): the level records go out
//! as queue writes, which land before every command of the next submit —
//! so one view is culled per submit. The commands are then recorded into
//! the frame's encoder ([`MeshletCull::record`]) after the instance
//! culler's compaction, in one compute pass: the args dispatches (`args`)
//! resetting the culled meshlets' instance counts and sizing each culling
//! dispatch from the listed counts, then the culling dispatched
//! indirectly. The draw template is copied over the draw records only
//! when the geometry or the draw buffer changed (the counts are the only
//! words a frame changes). With the stats on, a copy of the draw records
//! for the readback (`readback`) follows. The draw (`draw`) then issues
//! one indexed indirect draw per meshlet.
//!
//! A level limit ([`MeshletCull::set_level_limit`]) culls only the finest
//! levels; the caller draws the coarser ones another way (the renderer
//! draws its LOD levels past the finest through the instance draw).

use std::num::NonZeroU64;
use std::sync::Arc;

use super::{MeshletFrame, MeshletGeometry, MeshletParams, MeshletView};
use crate::gpu_culling::Culler;
use crate::lod::MAX_LOD_LEVELS;
use args::DispatchArgs;
use lists::{ListLayout, ListLimits, drawn_meshlets};
use readback::KeptReadback;
use records::{level_records, record_bytes, record_stride, records_bytes};
use wiring::{buffer, dispatch, module, pipeline, storage_entry};

pub(crate) use draw::MeshletDraws;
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
/// the args kernel resets its counts, the template copy fills it, the
/// readback and the gate copy it out.
const DRAW_USAGE: wgpu::BufferUsages = wgpu::BufferUsages::INDIRECT
    .union(wgpu::BufferUsages::STORAGE)
    .union(wgpu::BufferUsages::COPY_DST)
    .union(wgpu::BufferUsages::COPY_SRC);
/// Usage of the instance lists: the kernel writes them, the vertex stage
/// reads them, the gate reads them back.
const OUTPUT_USAGE: wgpu::BufferUsages =
    wgpu::BufferUsages::STORAGE.union(wgpu::BufferUsages::COPY_SRC);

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
    /// The device's workgroup limit per dispatch dimension.
    group_limit: u32,
    /// Most levels culled, the finest first ([`Self::set_level_limit`]).
    level_limit: u32,
    /// What the lists may take of the device.
    list_limits: ListLimits,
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
    /// The draw template of the geometry the last [`stage`](Self::stage)
    /// staged, until [`record`](Self::record) consumes it: a record against
    /// other geometry would copy and draw past the staged records.
    staged: Option<wgpu::Buffer>,
    /// The draw template last copied into the draw buffer, and that
    /// buffer: the static words stand until either changes.
    templated: Option<(wgpu::Buffer, wgpu::Buffer)>,
    /// Whether [`record`](Self::record) copies the draw records out for the
    /// readback ([`Self::set_stats`]).
    stats_on: bool,
    /// The draw records' readback.
    readback: KeptReadback,
    /// What the last completed readback found.
    stats: Option<MeshletStats>,
    /// The group and the buffers it binds that can change: the borrowed
    /// ones, then the records, the draw buffer and the output.
    group: Option<(GroupKey, wgpu::BindGroup)>,
    /// The vertex stage's group per meshlet (see `draw`).
    list_groups: Option<(ListGroupKey, Arc<[wgpu::BindGroup]>)>,
}

/// The buffers of a group that can change between two frames.
type GroupKey = ([wgpu::Buffer; BORROWED_COUNT], [wgpu::Buffer; OWNED_COUNT]);

/// What the list groups bind: the output, the region and stride of its
/// lists, and the meshlets they have room for (one group each).
type ListGroupKey = (wgpu::Buffer, u32, u32, u32);

/// Changing buffers the culling owns in its group: records, draw buffer,
/// output.
const OWNED_COUNT: usize = 3;

impl MeshletCull {
    /// Builds the pipeline; the draw buffer and the lists grow to the first
    /// staged geometry and culler.
    #[must_use]
    pub fn new(device: &wgpu::Device) -> Self {
        let limits = device.limits();
        let stride = record_stride(&limits);
        let layout = Self::layout(device);
        let params_bytes = records_bytes(stride, MAX_LOD_LEVELS);
        let shader = module(device);
        Self {
            pipeline: pipeline(device, (&shader, &layout), ENTRY),
            args: DispatchArgs::new(device, &shader),
            layout,
            stride,
            rows: limits.max_compute_workgroups_per_dimension,
            group_limit: limits.max_compute_workgroups_per_dimension,
            level_limit: u32::MAX,
            list_limits: ListLimits::of(&limits),
            params: buffer(device, "meshlet records", params_bytes, PARAMS_USAGE),
            draw: buffer(device, "meshlet draws", INITIAL_BYTES, DRAW_USAGE),
            output: buffer(device, "meshlet lists", INITIAL_BYTES, OUTPUT_USAGE),
            lists: ListLayout::default(),
            records: Vec::new(),
            staged: None,
            templated: None,
            stats_on: false,
            readback: KeptReadback::new(device),
            stats: None,
            group: None,
            list_groups: None,
        }
    }

    /// Stages the culling of the levels `culler` draws this frame, up to
    /// the level limit, against `geometry`'s meshlets under `view`: one
    /// record per dispatch, as
    /// queue writes. Call it once per submit, after the culler staged its
    /// frame and after the previous frame's submit (it also advances the
    /// readback). Whether it staged: [`false`] when the lists (a region's
    /// room per meshlet) pass one storage binding (see the `lists`
    /// module), and nothing is culled.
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
        let staged = stride
            .map(|stride| self.stage_records((device, queue), (culler, geometry, view), stride));
        self.staged = staged.map(|()| geometry.draws.clone());
        self.staged.is_some()
    }

    /// Grows the lists to `geometry`'s meshlets of the levels up to the
    /// level limit at a stride holding `region` slots each, and the draw
    /// buffer to its records; the stride,
    /// or [`None`] (nothing grown) when the lists pass one storage binding.
    fn fit_lists(
        &mut self,
        device: &wgpu::Device,
        region: u32,
        geometry: &MeshletGeometry,
    ) -> Option<u32> {
        let stride = self.list_limits.stride(region);
        let room = drawn_meshlets(&geometry.levels, self.level_limit);
        let output = self.list_limits.output_bytes(room, stride);
        output.map(|bytes| {
            let lists = ("meshlet lists", OUTPUT_USAGE);
            self.output = grown(device, (&self.output, bytes), lists);
            let draws = (&self.draw, geometry.draws.size());
            self.draw = grown(device, draws, ("meshlet draws", DRAW_USAGE));
            stride
        })
    }

    /// Writes the records of the levels `culler` draws, up to the level
    /// limit, against `geometry`'s meshlets under `view`, their lists
    /// `stride` words apart.
    fn stage_records(
        &mut self,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        (culler, geometry, view): (&Culler, &MeshletGeometry, &MeshletView),
        stride: u32,
    ) {
        let frame = MeshletFrame {
            group_limit: self.group_limit,
            ..MeshletFrame::new(view, culler.region(), stride)
        };
        let levels = culler.drawn_levels().min(self.level_limit);
        let records = level_records(&frame, &geometry.levels, levels, self.rows);
        self.fit_records(device, records.len());
        self.args.fit(device, records.len());
        queue.write_buffer(&self.params, 0, &record_bytes(&records, self.stride));
        self.records = records;
        self.lists = ListLayout {
            region: culler.region(),
            stride,
            levels,
            drawn: drawn_meshlets(&geometry.levels, levels),
            room: drawn_meshlets(&geometry.levels, self.level_limit),
        };
    }

    /// Records the commands of the last [`stage`](Self::stage) into
    /// `encoder`, after the instance culler's compaction (already recorded
    /// there): the copy of `geometry`'s draw template when the draw buffer
    /// does not hold it yet, then one compute pass of the args dispatches
    /// (resetting the culled meshlets' counts) and one culling dispatch per
    /// level with meshlets (several for a level of more meshlets than a
    /// dispatch has rows), each sized by its args dispatch. Then, with
    /// [`Self::set_stats`] on, the copy of the drawn meshlets' records for
    /// the readback, unless one is in flight.
    ///
    /// Whether it recorded: [`false`] (nothing recorded) unless the last
    /// `stage` staged `geometry` and no `record` followed it.
    #[must_use]
    pub fn record(
        &mut self,
        (device, encoder): (&wgpu::Device, &mut wgpu::CommandEncoder),
        culler: &Culler,
        geometry: &MeshletGeometry,
    ) -> bool {
        if self.staged.take().as_ref() != Some(&geometry.draws) {
            return false;
        }
        let borrowed = [
            &culler.src_buffer,
            &culler.visible_indices,
            &culler.args_buffer,
            &geometry.bounds,
        ];
        let group = self.group(device, borrowed);
        self.copy_template(encoder, &geometry.draws);
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("meshlet cull"),
            timestamp_writes: None,
        });
        self.args.record(
            (device, &mut pass),
            (&culler.args_buffer, &self.params, &self.draw),
            &self.records,
            self.stride,
        );
        dispatch(
            (&mut pass, &self.pipeline, &group),
            &self.records,
            self.stride,
            self.args.dispatches(),
        );
        drop(pass);
        if self.stats_on {
            self.readback
                .copy(device, encoder, (&self.draw, self.lists.drawn));
        }
        true
    }

    /// Culls at most the first `levels` (at least one) of the levels the
    /// culler draws, the lists sized for their meshlets only; the caller
    /// draws the coarser levels another way. Default: every level.
    pub fn set_level_limit(&mut self, levels: u32) {
        self.level_limit = levels.max(1);
    }

    /// Levels the last [`stage`](Self::stage) culled: the first ones the
    /// culler draws.
    #[must_use]
    pub fn culled_levels(&self) -> u32 {
        self.lists.levels
    }

    /// Copies `template` (a geometry's draw template) over the draw records
    /// unless the draw buffer already holds it.
    fn copy_template(&mut self, encoder: &mut wgpu::CommandEncoder, template: &wgpu::Buffer) {
        let key = (template.clone(), self.draw.clone());
        if self.templated.as_ref() != Some(&key) {
            encoder.copy_buffer_to_buffer(template, 0, &self.draw, 0, template.size());
            self.templated = Some(key);
        }
    }

    /// Whether [`record`](Self::record) copies the draw records out for
    /// [`Self::stats`] (default off: a frame pays no copy). Turning it off
    /// clears the stats; a readback in flight still completes.
    pub fn set_stats(&mut self, on: bool) {
        self.stats_on = on;
        if !on {
            self.stats = None;
        }
    }

    /// What the last completed readback found; [`None`] before the first,
    /// and while [`Self::set_stats`] is off.
    #[must_use]
    pub fn stats(&self) -> Option<MeshletStats> {
        self.stats.filter(|_| self.stats_on)
    }

    /// Advances the readback; a completed one sets [`Self::stats`].
    fn advance_readback(&mut self) {
        let stats = self.readback.poll();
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
        let records = ("meshlet records", PARAMS_USAGE);
        self.params = grown(device, (&self.params, bytes), records);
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

/// `current`, or a new buffer labelled `label` with `usage` of at least
/// `bytes` when `current` is shorter.
pub(super) fn grown(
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
mod lists;
mod readback;
mod records;
#[cfg(feature = "test-util")]
mod snapshot;
mod wiring;

#[cfg(feature = "test-util")]
pub use snapshot::MeshletSnapshot;
