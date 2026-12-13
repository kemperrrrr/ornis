//! The per-layout lists and args of the Hi-Z occlusion pass (#233): the
//! four candidate lists, both phases' args, dispatch records and uniforms,
//! and the drawn lists' bind groups, laid out in the culler's LOD regions
//! (#126, see [`crate::gpu_culling::lod`]).

use super::bind::{binding_group, buffer};
use super::layout::{ARGS_WORDS, DISPATCH_RECORD_BYTES, OcclusionParams, PHASE_ARGS_BYTES};
use crate::gpu_culling::lod::{level_args, level_args_offset, level_record};
use crate::gpu_culling::{Culler, LevelRanges, region_binding};

/// One list a phase draws: its vertex-stage indices group and its args.
#[derive(Debug, Clone)]
pub(crate) struct OcclusionList {
    /// Group 1 of the indirect vertex entry over the list's indices (one
    /// level's region of them).
    pub(crate) indices: wgpu::BindGroup,
    /// The phase's args buffer; the kept record at [`Self::offset`] draws
    /// the list.
    pub(crate) args: wgpu::Buffer,
    /// Byte offset of the list's args record (its level's, #126).
    pub(crate) offset: u64,
}

/// Buffer ranges of `N` consecutive bindings.
type Bindings<'b, const N: usize> = [wgpu::BufferBinding<'b>; N];

/// The test groups of both phases (one per drawn level) and their sizing
/// groups.
pub(super) type PhaseGroups = ([Vec<wgpu::BindGroup>; 2], [wgpu::BindGroup; 2]);

/// What the phase groups bind of a frame: the culler's records, visible
/// slots and args, the pyramid, and the drawn levels.
type GroupKey = ([wgpu::Buffer; 4], u32);

/// Region layout of a culler's candidates: LOD regions and slots per
/// region (see [`Culler::regions`] and [`Culler::region`]).
pub(crate) type RegionLayout = (u32, u32);

/// The region layout of `culler`.
pub(crate) fn region_layout(culler: &Culler) -> RegionLayout {
    (culler.regions(), culler.region())
}

/// The lists and args of one culler region layout.
pub(super) struct Lists {
    pub(super) layout: RegionLayout,
    pub(super) deferred: wgpu::Buffer,
    pub(super) late: wgpu::Buffer,
    pub(super) early: wgpu::Buffer,
    pub(super) hidden: wgpu::Buffer,
    pub(super) first_args: wgpu::Buffer,
    pub(super) second_args: wgpu::Buffer,
    /// Both phases' test dispatches, one record per level.
    pub(super) dispatch: [wgpu::Buffer; 2],
    pub(super) first_params: wgpu::Buffer,
    pub(super) second_params: wgpu::Buffer,
    pub(super) early_lists: Vec<OcclusionList>,
    pub(super) late_lists: Vec<OcclusionList>,
    /// The last frame's phase groups and what they bind.
    groups: Option<(GroupKey, PhaseGroups)>,
}

impl Lists {
    /// Lists for candidates in the region `layout`; the drawn lists bind
    /// one region each through the g-buffer's `indices` layout.
    pub(super) fn new(
        device: &wgpu::Device,
        layout: RegionLayout,
        indices: &wgpu::BindGroupLayout,
    ) -> Self {
        let (regions, region) = layout;
        let slots = u64::from(regions) * u64::from(region);
        let list_bytes = slots * std::mem::size_of::<u32>() as u64;
        // COPY_SRC: the test-util snapshot reads the lists back.
        let list_usage = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC;
        let list = |label| buffer(device, label, list_bytes, list_usage);
        let args_usage = wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::INDIRECT
            | wgpu::BufferUsages::COPY_DST
            | wgpu::BufferUsages::COPY_SRC;
        let args_bytes = level_args_offset(regions.saturating_sub(1)) + PHASE_ARGS_BYTES;
        let args = |label| buffer(device, label, args_bytes, args_usage);
        let dispatch_usage = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::INDIRECT;
        let dispatch_bytes = u64::from(regions) * DISPATCH_RECORD_BYTES;
        let dispatch = ["occlusion first dispatch", "occlusion second dispatch"]
            .map(|label| buffer(device, label, dispatch_bytes, dispatch_usage));
        let params_usage = wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST;
        let params_bytes = std::mem::size_of::<OcclusionParams>() as u64;
        let params = |label| buffer(device, label, params_bytes, params_usage);
        let (early, late) = (list("occlusion early list"), list("occlusion late list"));
        let (first_args, second_args) =
            (args("occlusion first args"), args("occlusion second args"));
        let lists = |list: &wgpu::Buffer, args: &wgpu::Buffer| -> Vec<OcclusionList> {
            (0..regions)
                .map(|level| OcclusionList {
                    indices: binding_group(
                        device,
                        indices,
                        vec![region_binding(list, layout, level)],
                    ),
                    args: args.clone(),
                    offset: level_args_offset(level),
                })
                .collect()
        };
        Self {
            layout,
            deferred: list("occlusion deferred list"),
            hidden: list("occlusion hidden list"),
            early_lists: lists(&early, &first_args),
            late_lists: lists(&late, &second_args),
            early,
            late,
            first_args,
            second_args,
            dispatch,
            first_params: params("occlusion first params"),
            second_params: params("occlusion second params"),
            groups: None,
        }
    }

    /// The test and sizing groups of both phases over `culler` and
    /// `pyramid` (the per-level test groups and the sizing groups),
    /// the last frame's when they bind the same buffers and levels.
    pub(super) fn groups(
        &mut self,
        device: &wgpu::Device,
        (test_layout, sizing_layout): (&wgpu::BindGroupLayout, &wgpu::BindGroupLayout),
        culler: &Culler,
        pyramid: &wgpu::Buffer,
    ) -> PhaseGroups {
        let buffers = [
            &culler.src_buffer,
            &culler.visible_indices,
            &culler.args_buffer,
            pyramid,
        ];
        let key = (buffers.map(Clone::clone), culler.drawn_levels());
        if let Some((_, groups)) = self.groups.as_ref().filter(|(cached, _)| *cached == key) {
            return groups.clone();
        }
        let groups = (
            self.test_groups(device, test_layout, culler, pyramid),
            self.sizing_groups(device, sizing_layout, culler),
        );
        self.groups = Some((key, groups.clone()));
        groups
    }

    /// The sizing groups of both phases: the phase uniform (its count
    /// word), the whole candidate args buffer (the culler's in the first
    /// phase, the first phase's in the second) and the phase's dispatch
    /// records.
    fn sizing_groups(
        &self,
        device: &wgpu::Device,
        sizing_layout: &wgpu::BindGroupLayout,
        culler: &Culler,
    ) -> [wgpu::BindGroup; 2] {
        let group = |params: &wgpu::Buffer, counts: &wgpu::Buffer, dispatch: &wgpu::Buffer| {
            let bindings = [params, counts, dispatch].map(wgpu::Buffer::as_entire_buffer_binding);
            binding_group(device, sizing_layout, bindings.to_vec())
        };
        let [first, second] = &self.dispatch;
        [
            group(&self.first_params, &culler.args_buffer, first),
            group(&self.second_params, &self.first_args, second),
        ]
    }

    /// The test groups of both phases, one per level `culler` drew: the
    /// phase uniform, the records, the level's candidates and their count
    /// (the culler's region and record in the first phase, the deferred
    /// list's in the second), the `pyramid`, then the kept list, the
    /// deferred (hidden) list and the phase's args of the level.
    fn test_groups(
        &self,
        device: &wgpu::Device,
        test_layout: &wgpu::BindGroupLayout,
        culler: &Culler,
        pyramid: &wgpu::Buffer,
    ) -> [Vec<wgpu::BindGroup>; 2] {
        let region = |list, level| region_binding(list, self.layout, level);
        let phase = |args, level| level_record(args, level, PHASE_ARGS_BYTES);
        let group = |params: &wgpu::Buffer, input: Bindings<'_, 2>, output: Bindings<'_, 3>| {
            let [list, count] = input;
            let [kept, hidden, args] = output;
            let bindings = vec![
                params.as_entire_buffer_binding(),
                culler.src_buffer.as_entire_buffer_binding(),
                list,
                count,
                pyramid.as_entire_buffer_binding(),
                kept,
                hidden,
                args,
            ];
            binding_group(device, test_layout, bindings)
        };
        let drawn = culler.drawn_levels().min(self.layout.0);
        let first = (0..drawn).map(|level| {
            let input = [culler.level_indices(level), culler.level_args(level)];
            let output = [
                region(&self.early, level),
                region(&self.deferred, level),
                phase(&self.first_args, level),
            ];
            group(&self.first_params, input, output)
        });
        let second = (0..drawn).map(|level| {
            let input = [
                region(&self.deferred, level),
                phase(&self.first_args, level),
            ];
            let output = [
                region(&self.late, level),
                region(&self.hidden, level),
                phase(&self.second_args, level),
            ];
            group(&self.second_params, input, output)
        });
        [first.collect(), second.collect()]
    }
}

/// The phase args of `levels` levels (at least one): per level, at
/// [`LEVEL_ARGS_BYTES`](crate::gpu_culling::LEVEL_ARGS_BYTES) steps, the
/// kept and the hidden record, both the culler's record of the level (its
/// index range of `ranges` with a zero instance count).
pub(super) fn phase_args(levels: u32, ranges: &LevelRanges) -> Vec<u8> {
    let levels = levels.max(1);
    let mut bytes = level_args(ranges, levels);
    bytes.resize(
        (level_args_offset(levels - 1) + PHASE_ARGS_BYTES) as usize,
        0,
    );
    let record = ARGS_WORDS * std::mem::size_of::<u32>();
    for level in 0..levels {
        let at = level_args_offset(level) as usize;
        bytes.copy_within(at..at + record, at + record);
    }
    bytes
}
