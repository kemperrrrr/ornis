//! Two-phase Hi-Z occlusion of the meshlet culling (#235): the pipelines of
//! the `ornis-gpu-meshlet-cull` kernel's `occlusion` entries, their two
//! uniforms (one per phase), the deferred pairs, and the recording of both
//! phases into a frame's encoder.
//!
//! A frame stages as without occlusion ([`MeshletCull::stage`]), then
//! [`MeshletCull::stage_occlusion`] writes both phases' uniforms against
//! the pyramid's size and level counts. [`MeshletCull::record_early`]
//! records the culling with the early entry against the pyramid buffer
//! (still holding the previous frame's pyramid): a pair the pyramid hides
//! is deferred instead of listed. The caller draws the lists, rebuilds the
//! pyramid in place from that depth, and [`MeshletCull::record_late`]
//! records one compute pass of the late args (sizing the late dispatch from
//! the deferred count), the args dispatches (resetting the instance
//! counts) and the late entry, which lists the deferred pairs the new
//! pyramid does not hide — into the same lists and draw records, which the
//! caller then draws a second time.
//!
//! The deferred count lives in the word after the draw records (zeroed
//! before each early phase); the pairs in their own buffer, room for every
//! pair of the culled meshlets' lists, at most what one late dispatch
//! covers and one storage binding holds. A hidden pair past the room is
//! drawn early: the culling errs toward drawing.

use std::num::NonZeroU64;

use glam::Mat4;

use super::args::DISPATCH_BYTES;
use super::wiring::{buffer, module, storage_entry};
use super::{BORROWED_COUNT, MeshletCull, PARAMS_BINDING, PARAMS_BYTES, WORD_BYTES, grown};

/// Entry of the first phase.
const EARLY_ENTRY: &str = "cs_main_meshlet_early";
/// Entry of the second phase.
const LATE_ENTRY: &str = "cs_main_meshlet_late";
/// Entry sizing the second phase's dispatch.
const LATE_ARGS_ENTRY: &str = "cs_main_meshlet_late_args";
/// Binding of the phase's uniform.
const OCCLUSION_BINDING: u32 = 4;
/// Binding of the draw records (and the deferred count after them).
const DRAW_BINDING: u32 = 6;
/// Binding of the dispatch args the late args entry writes.
const DISPATCH_BINDING: u32 = 8;
/// Binding of the deferred pairs.
const DEFERRED_BINDING: u32 = 9;
/// Binding of the pyramid.
const PYRAMID_BINDING: u32 = 10;
/// Words of one deferred pair: the `PerObject` index, then the meshlet.
pub(super) const PAIR_WORDS: u64 = 2;
/// Bytes of one phase's uniform.
const OCCLUSION_BYTES: u64 = std::mem::size_of::<OcclusionParams>() as u64;
/// Storage bindings of the early entry and whether it writes them: the
/// culling's (records, visible slots, culler args, bounds, draw records,
/// lists), then the deferred pairs and the pyramid.
const EARLY_STORAGE: [(u32, bool); 8] = [
    (1, false),
    (2, false),
    (3, false),
    (5, false),
    (DRAW_BINDING, true),
    (7, true),
    (DEFERRED_BINDING, true),
    (PYRAMID_BINDING, false),
];
/// Storage bindings of the late entry: records, bounds, draw records,
/// lists, deferred pairs (declared writable by the early entry, so
/// writable here too), pyramid.
const LATE_STORAGE: [(u32, bool); 6] = [
    (1, false),
    (5, false),
    (DRAW_BINDING, true),
    (7, true),
    (DEFERRED_BINDING, true),
    (PYRAMID_BINDING, false),
];
/// Storage bindings of the late args entry: draw records, dispatch args,
/// deferred pairs.
const LATE_ARGS_STORAGE: [(u32, bool); 3] = [
    (DRAW_BINDING, true),
    (DISPATCH_BINDING, true),
    (DEFERRED_BINDING, true),
];
/// Uniforms of the early entry: the phase's (static), the level records
/// (dynamic offset).
const EARLY_UNIFORMS: [(u32, bool, u64); 2] = [
    (OCCLUSION_BINDING, false, OCCLUSION_BYTES),
    (PARAMS_BINDING, true, PARAMS_BYTES),
];
/// Uniforms of the late entries: the phase's.
const LATE_UNIFORMS: [(u32, bool, u64); 1] = [(OCCLUSION_BINDING, false, OCCLUSION_BYTES)];
/// Usage of a phase's uniform.
const UNIFORM_USAGE: wgpu::BufferUsages =
    wgpu::BufferUsages::UNIFORM.union(wgpu::BufferUsages::COPY_DST);
/// Usage of the deferred pairs: the kernel writes and reads them, the gate
/// reads them back.
const DEFERRED_USAGE: wgpu::BufferUsages =
    wgpu::BufferUsages::STORAGE.union(wgpu::BufferUsages::COPY_SRC);

/// One phase's uniform, laid out like the kernel's `MeshletOcclusion`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct OcclusionParams {
    /// Column-major view-projection the spheres are projected with.
    pub(crate) view_proj: [[f32; 4]; 4],
    /// The pyramid's base (depth) width in pixels.
    pub(crate) width: u32,
    /// The pyramid's base height in pixels.
    pub(crate) height: u32,
    /// Pyramid levels the phase reads; `0` keeps every pair.
    pub(crate) levels: u32,
    /// Deferred pairs the buffer has room for.
    pub(crate) room: u32,
    /// Word of the deferred count in the draw buffer.
    pub(crate) deferred_word: u32,
    /// Words between two meshlets' instance lists.
    pub(crate) list_stride: u32,
    /// Dispatch record of the late dispatch.
    pub(crate) slot: u32,
    /// The device's workgroup limit per dispatch dimension.
    pub(crate) group_limit: u32,
}

/// What both phases test against: the view and the Hi-Z pyramid of
/// `ornis-gpu-hiz` (its levels' layout, one `f32` storage buffer over a
/// depth of `size`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeshletOcclusionView {
    /// View-projection the pairs' spheres are projected with (the culled
    /// view's).
    pub view_proj: Mat4,
    /// The pyramid's base: the depth's width and height in pixels.
    pub size: (u32, u32),
    /// Levels of the pyramid the early phase reads (the previous frame's);
    /// `0` (no previous pyramid of this size) lists every pair early.
    pub early_levels: u32,
    /// Levels of the pyramid the late phase reads (this frame's).
    pub late_levels: u32,
}

/// What the culling lends one phase's uniform: the deferred room, the
/// deferred count's word, the list stride, the late dispatch's record and
/// the workgroup limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct OcclusionFrame {
    /// Deferred pairs the buffer has room for.
    room: u32,
    /// Word of the deferred count in the draw buffer.
    deferred_word: u32,
    /// Words between two lists.
    list_stride: u32,
    /// Dispatch record of the late dispatch: past the level records'.
    slot: u32,
    /// The device's workgroup limit per dispatch dimension.
    group_limit: u32,
}

/// A bind group over buffers, rebuilt when one of them changes.
#[derive(Default)]
struct CachedGroup(Option<(Vec<wgpu::Buffer>, wgpu::BindGroup)>);

/// One group entry: the binding, the buffer and the size it binds
/// ([`None`]: to the buffer's end).
type GroupEntry<'a> = (u32, &'a wgpu::Buffer, Option<NonZeroU64>);

impl CachedGroup {
    /// The group of `entries` under `layout`, cached until a buffer of it
    /// changes.
    fn get(
        &mut self,
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        entries: &[GroupEntry<'_>],
    ) -> wgpu::BindGroup {
        let key: Vec<wgpu::Buffer> = entries
            .iter()
            .map(|&(_, buffer, _)| buffer.clone())
            .collect();
        if let Some((_, group)) = self.0.as_ref().filter(|(cached, _)| *cached == key) {
            return group.clone();
        }
        let entries: Vec<wgpu::BindGroupEntry<'_>> = entries
            .iter()
            .map(|&(binding, buffer, size)| wgpu::BindGroupEntry {
                binding,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer,
                    offset: 0,
                    size,
                }),
            })
            .collect();
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("meshlet occlusion group"),
            layout,
            entries: &entries,
        });
        self.0 = Some((key, group.clone()));
        group
    }
}

/// One entry's pipeline, its group's layout and its cached group.
struct Stage {
    /// The entry's pipeline.
    pipeline: wgpu::ComputePipeline,
    /// Layout of its one group.
    layout: wgpu::BindGroupLayout,
    /// The group of the last frame.
    group: CachedGroup,
}

/// A storage binding of a [`Stage`]: its index, and whether it is written.
type StorageBinding = (u32, bool);
/// A uniform binding of a [`Stage`]: its index, whether it takes a dynamic
/// offset, and its bytes.
type UniformBinding = (u32, bool, u64);

impl Stage {
    /// The `entry` pipeline of `module` over a group of `storage` and
    /// `uniforms` buffers.
    fn new(
        device: &wgpu::Device,
        (module, entry): (&wgpu::ShaderModule, &str),
        (storage, uniforms): (&[StorageBinding], &[UniformBinding]),
    ) -> Self {
        let entries: Vec<wgpu::BindGroupLayoutEntry> = storage
            .iter()
            .map(|&(binding, written)| storage_entry(binding, written))
            .chain(
                uniforms
                    .iter()
                    .map(|&(binding, dynamic, bytes)| uniform_entry(binding, dynamic, bytes)),
            )
            .collect();
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some(entry),
            entries: &entries,
        });
        Self {
            pipeline: super::wiring::pipeline(device, (module, &layout), entry),
            layout,
            group: CachedGroup::default(),
        }
    }

    /// The pipeline and the group of `entries`.
    fn bind(
        &mut self,
        device: &wgpu::Device,
        entries: &[GroupEntry<'_>],
    ) -> (wgpu::ComputePipeline, wgpu::BindGroup) {
        let group = self.group.get(device, &self.layout, entries);
        (self.pipeline.clone(), group)
    }
}

/// A uniform binding at `binding` of at least `bytes`, at a dynamic offset
/// when `dynamic`.
fn uniform_entry(binding: u32, dynamic: bool, bytes: u64) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: dynamic,
            min_binding_size: NonZeroU64::new(bytes),
        },
        count: None,
    }
}

/// The two-phase state of a [`MeshletCull`]: the entries' pipelines, both
/// phases' uniforms, the deferred pairs and the frame's progress.
pub(super) struct OcclusionCull {
    /// `cs_main_meshlet_early`.
    early: Stage,
    /// `cs_main_meshlet_late`.
    late: Stage,
    /// `cs_main_meshlet_late_args`.
    late_args: Stage,
    /// The early phase's uniform, then the late phase's.
    params: [wgpu::Buffer; 2],
    /// The deferred pairs, then their clamped count.
    deferred: wgpu::Buffer,
    /// The last staged frame.
    frame: Option<OcclusionFrame>,
    /// Whether the staged frame awaits its early phase.
    armed: bool,
    /// The buffers the early phase's culling borrowed, until the late
    /// phase records.
    pending: Option<[wgpu::Buffer; BORROWED_COUNT]>,
}

impl OcclusionCull {
    /// Builds the three pipelines; the deferred pairs grow with the
    /// staged frames.
    fn new(device: &wgpu::Device) -> Self {
        let shader = module(device);
        let uniform = |label| buffer(device, label, OCCLUSION_BYTES, UNIFORM_USAGE);
        Self {
            early: Stage::new(
                device,
                (&shader, EARLY_ENTRY),
                (EARLY_STORAGE.as_slice(), EARLY_UNIFORMS.as_slice()),
            ),
            late: Stage::new(
                device,
                (&shader, LATE_ENTRY),
                (LATE_STORAGE.as_slice(), LATE_UNIFORMS.as_slice()),
            ),
            late_args: Stage::new(
                device,
                (&shader, LATE_ARGS_ENTRY),
                (LATE_ARGS_STORAGE.as_slice(), LATE_UNIFORMS.as_slice()),
            ),
            params: [
                uniform("meshlet occlusion early"),
                uniform("meshlet occlusion late"),
            ],
            deferred: buffer(device, "meshlet deferred pairs", WORD_BYTES, DEFERRED_USAGE),
            frame: None,
            armed: false,
            pending: None,
        }
    }

    /// Forgets the frame's progress (a frame staged without occlusion).
    fn disarm(&mut self) {
        self.frame = None;
        self.armed = false;
        self.pending = None;
    }

    /// Writes both phases' uniforms of `frame` under `view`, growing the
    /// deferred pairs to its room.
    fn stage(
        &mut self,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        view: &MeshletOcclusionView,
        frame: OcclusionFrame,
    ) {
        let bytes = (u64::from(frame.room) * PAIR_WORDS + 1) * WORD_BYTES;
        let deferred = ("meshlet deferred pairs", DEFERRED_USAGE);
        self.deferred = grown(device, (&self.deferred, bytes), deferred);
        let params = |levels| OcclusionParams {
            view_proj: view.view_proj.to_cols_array_2d(),
            width: view.size.0,
            height: view.size.1,
            levels,
            room: frame.room,
            deferred_word: frame.deferred_word,
            list_stride: frame.list_stride,
            slot: frame.slot,
            group_limit: frame.group_limit,
        };
        let [early, late] = &self.params;
        queue.write_buffer(early, 0, bytemuck::bytes_of(&params(view.early_levels)));
        queue.write_buffer(late, 0, bytemuck::bytes_of(&params(view.late_levels)));
        self.frame = Some(frame);
        self.armed = true;
        self.pending = None;
    }
}

impl MeshletCull {
    /// Stages the two-phase occlusion of the frame the last
    /// [`stage`](Self::stage) staged, against the pyramid `view` describes
    /// (see the `occlusion` module docs). Whether it staged: [`false`]
    /// when `stage` staged nothing; the frame then records without
    /// occlusion.
    pub fn stage_occlusion(
        &mut self,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        view: &MeshletOcclusionView,
    ) -> bool {
        if self.staged.is_none() {
            return false;
        }
        let slot = self.records.len();
        let frame = OcclusionFrame {
            room: self
                .list_limits
                .deferred_room((self.lists.drawn, self.lists.region), self.group_limit),
            deferred_word: self.deferred_word,
            list_stride: self.lists.stride,
            slot: u32::try_from(slot).unwrap_or(u32::MAX),
            group_limit: self.group_limit,
        };
        self.args.fit(device, slot + 1);
        let occlusion = self
            .occlusion
            .get_or_insert_with(|| OcclusionCull::new(device));
        occlusion.stage((device, queue), view, frame);
        true
    }

    /// Records the first phase of the frame [`stage_occlusion`] staged
    /// into `encoder`, after `culler`'s compaction: [`record`](Self::record)
    /// with the early entry against `pyramid` (the previous frame's
    /// levels), deferring the pairs it hides. Whether it recorded:
    /// [`false`] (nothing recorded) without a staged occlusion, or when
    /// `record` would not record.
    ///
    /// [`stage_occlusion`]: Self::stage_occlusion
    #[must_use]
    pub fn record_early(
        &mut self,
        (device, encoder): (&wgpu::Device, &mut wgpu::CommandEncoder),
        (culler, geometry): (&crate::gpu_culling::Culler, &super::MeshletGeometry),
        pyramid: &wgpu::Buffer,
    ) -> bool {
        let armed = self
            .occlusion
            .as_ref()
            .is_some_and(|occlusion| occlusion.armed);
        armed && self.record_with((device, encoder), (culler, geometry), Some(pyramid))
    }

    /// The early entry's pipeline and group over the culling's `borrowed`
    /// buffers and `pyramid`, the deferred count zeroed in `encoder`;
    /// [`None`] without a staged occlusion.
    pub(super) fn early_culling(
        &mut self,
        (device, encoder): (&wgpu::Device, &mut wgpu::CommandEncoder),
        borrowed: [&wgpu::Buffer; BORROWED_COUNT],
        pyramid: &wgpu::Buffer,
    ) -> Option<(wgpu::ComputePipeline, wgpu::BindGroup)> {
        let occlusion = self.occlusion.as_mut()?;
        let frame = occlusion.frame.filter(|_| occlusion.armed)?;
        occlusion.armed = false;
        let count_at = u64::from(frame.deferred_word) * WORD_BYTES;
        encoder.clear_buffer(&self.draw, count_at, Some(WORD_BYTES));
        let [objects, visible, counts, bounds] = borrowed;
        let entries = [
            (PARAMS_BINDING, &self.params, NonZeroU64::new(PARAMS_BYTES)),
            (OCCLUSION_BINDING, &occlusion.params[0], None),
            (1, objects, None),
            (2, visible, None),
            (3, counts, None),
            (5, bounds, None),
            (DRAW_BINDING, &self.draw, None),
            (7, &self.output, None),
            (DEFERRED_BINDING, &occlusion.deferred, None),
            (PYRAMID_BINDING, pyramid, None),
        ];
        let culling = occlusion.early.bind(device, &entries);
        occlusion.pending = Some(borrowed.map(Clone::clone));
        Some(culling)
    }

    /// Records the second phase of the frame [`record_early`] recorded
    /// into `encoder`, after the caller drew the lists and rebuilt
    /// `pyramid` from that depth: one compute pass sizing the late
    /// dispatch from the deferred count, resetting the instance counts and
    /// listing the deferred pairs `pyramid` does not hide. The caller then
    /// draws the same lists and draw records again. Whether
    /// it recorded: [`false`] (nothing recorded) unless `record_early`
    /// recorded and no `record_late` followed it.
    ///
    /// [`record_early`]: Self::record_early
    #[must_use]
    pub fn record_late(
        &mut self,
        (device, encoder): (&wgpu::Device, &mut wgpu::CommandEncoder),
        pyramid: &wgpu::Buffer,
    ) -> bool {
        let Some(occlusion) = self.occlusion.as_mut() else {
            return false;
        };
        let (Some(frame), Some([objects, _, counts, bounds])) =
            (occlusion.frame, occlusion.pending.take())
        else {
            return false;
        };
        let late_params = &occlusion.params[1];
        let sizing = [
            (OCCLUSION_BINDING, late_params, None),
            (DRAW_BINDING, &self.draw, None),
            (DISPATCH_BINDING, self.args.dispatches(), None),
            (DEFERRED_BINDING, &occlusion.deferred, None),
        ];
        let (sizer, sizer_group) = occlusion.late_args.bind(device, &sizing);
        let culling = [
            (OCCLUSION_BINDING, late_params, None),
            (1, &objects, None),
            (5, &bounds, None),
            (DRAW_BINDING, &self.draw, None),
            (7, &self.output, None),
            (DEFERRED_BINDING, &occlusion.deferred, None),
            (PYRAMID_BINDING, pyramid, None),
        ];
        let (late, late_group) = occlusion.late.bind(device, &culling);
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("meshlet occlusion late"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&sizer);
        pass.set_bind_group(0, &sizer_group, &[]);
        pass.dispatch_workgroups(1, 1, 1);
        self.args.record(
            (device, &mut pass),
            (&counts, &self.params, &self.draw),
            &self.records,
            self.stride,
        );
        pass.set_pipeline(&late);
        pass.set_bind_group(0, &late_group, &[]);
        pass.dispatch_workgroups_indirect(
            self.args.dispatches(),
            u64::from(frame.slot) * DISPATCH_BYTES,
        );
        true
    }

    /// Forgets the two-phase progress of an earlier frame (every
    /// [`stage`](Self::stage) starts here).
    pub(super) fn disarm_occlusion(&mut self) {
        self.occlusion.iter_mut().for_each(OcclusionCull::disarm);
    }

    /// The deferred pairs, the room and the deferred count's word of the
    /// last early phase (for the gate's readback).
    #[cfg(feature = "test-util")]
    pub(super) fn deferred_readback(&self) -> Option<(&wgpu::Buffer, u32, u32)> {
        let occlusion = self.occlusion.as_ref()?;
        let frame = occlusion.frame?;
        Some((&occlusion.deferred, frame.room, frame.deferred_word))
    }
}

#[cfg(test)]
mod tests {
    use std::mem::{offset_of, size_of};

    use ornis_gpu_meshlet_cull::occlusion as kernel;

    use super::{OcclusionParams, PAIR_WORDS};

    /// Bytes of the four view-projection columns before the `u32` fields.
    const COLUMNS: usize = size_of::<[[f32; 4]; 4]>();
    /// Fields of the four columns.
    const COLUMN_FIELDS: usize = 4;

    /// Byte offset of `u32` field `index`.
    const fn field(index: usize) -> usize {
        COLUMNS + (index - COLUMN_FIELDS) * size_of::<u32>()
    }

    #[test]
    fn the_uniform_matches_the_kernel_layout() {
        assert_eq!(
            size_of::<OcclusionParams>(),
            COLUMNS + kernel::OCCLUSION_WORDS * size_of::<u32>()
        );
        assert_eq!(
            offset_of!(OcclusionParams, width),
            field(kernel::WIDTH_FIELD)
        );
        assert_eq!(
            offset_of!(OcclusionParams, height),
            field(kernel::HEIGHT_FIELD)
        );
        assert_eq!(
            offset_of!(OcclusionParams, levels),
            field(kernel::LEVELS_FIELD)
        );
        assert_eq!(offset_of!(OcclusionParams, room), field(kernel::ROOM_FIELD));
        assert_eq!(
            offset_of!(OcclusionParams, deferred_word),
            field(kernel::DEFERRED_WORD_FIELD)
        );
        assert_eq!(
            offset_of!(OcclusionParams, list_stride),
            field(kernel::STRIDE_FIELD)
        );
        assert_eq!(offset_of!(OcclusionParams, slot), field(kernel::SLOT_FIELD));
        assert_eq!(
            offset_of!(OcclusionParams, group_limit),
            field(kernel::GROUP_LIMIT_FIELD)
        );
        assert_eq!(PAIR_WORDS, u64::from(kernel::PAIR_WORDS));
    }
}
