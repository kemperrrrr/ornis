//! GPU resources of the Hi-Z occlusion pass (#233): the pyramid and test
//! pipelines of the `ornis-gpu-hiz` kernels, the per-capacity lists and
//! args, the per-size pyramid, and the per-frame bind groups.
//!
//! With mesh LOD (#126) the culler hands over one candidate region and one
//! args record per level (see [`crate::gpu_culling::lod`]); the lists and
//! the phase args repeat that layout, and each phase runs the test once
//! per level over that level's regions, so every list keeps the level its
//! candidates were sorted into and draws that level's index range.

use glam::Mat4;
use wgpu::util::DeviceExt;

use super::bind::{
    binding_group, buffer, buffer_type, compute_entry, compute_pipeline, reduce_group, storage,
};
use super::layout::{
    ARGS_WORDS, HIDDEN_COUNT_WORD, KEPT_COUNT_WORD, OcclusionParams, PHASE_ARGS_BYTES,
    PyramidLevel, pyramid_levels, pyramid_params,
};
use super::pass::OcclusionPass;
use crate::gpu_culling::lod::{LEVEL_ARGS_BYTES, level_args_offset};
use crate::gpu_culling::{Culler, LevelRanges, region_binding};

/// Generated from `crates/gpu-hiz` (`cs_main_pyramid`) by
/// `cargo xtask build-shaders`; CI checks it for drift.
const PYRAMID_WGSL: &str = include_str!("pyramid_generated.wgsl");
/// Generated from `crates/gpu-hiz` (`cs_main`); CI checks it for drift.
const TEST_WGSL: &str = include_str!("test_generated.wgsl");

/// Invocations per workgroup of the test kernel.
const TEST_WORKGROUP: u32 = 64;
/// `u32` words of one level's phase args: the kept and the hidden record.
const PHASE_ARGS_WORDS: usize = (PHASE_ARGS_BYTES / std::mem::size_of::<u32>() as u64) as usize;
/// `u32` words between the phase args of consecutive levels.
const LEVEL_ARGS_WORDS: usize = (LEVEL_ARGS_BYTES / std::mem::size_of::<u32>() as u64) as usize;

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

/// Region layout of a culler's candidates: LOD regions and slots per
/// region (see [`Culler::regions`] and [`Culler::region`]).
pub(crate) type RegionLayout = (u32, u32);

/// The region layout of `culler`.
pub(crate) fn region_layout(culler: &Culler) -> RegionLayout {
    (culler.regions(), culler.region())
}

/// The lists and args of one culler region layout.
struct Lists {
    layout: RegionLayout,
    deferred: wgpu::Buffer,
    late: wgpu::Buffer,
    early: wgpu::Buffer,
    hidden: wgpu::Buffer,
    first_args: wgpu::Buffer,
    second_args: wgpu::Buffer,
    first_params: wgpu::Buffer,
    second_params: wgpu::Buffer,
    early_lists: Vec<OcclusionList>,
    late_lists: Vec<OcclusionList>,
}

impl Lists {
    /// Lists for candidates in the region `layout`; the drawn lists bind
    /// one region each through the g-buffer's `indices` layout.
    fn new(device: &wgpu::Device, layout: RegionLayout, indices: &wgpu::BindGroupLayout) -> Self {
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
            first_params: params("occlusion first params"),
            second_params: params("occlusion second params"),
        }
    }
}

/// The pyramid of one depth size: the level buffer and its reduction
/// uniforms.
struct Pyramid {
    size: (u32, u32),
    levels: Vec<PyramidLevel>,
    buffer: wgpu::Buffer,
    params: Vec<wgpu::Buffer>,
}

impl Pyramid {
    /// A zeroed pyramid over a `size` depth.
    fn new(device: &wgpu::Device, size: (u32, u32)) -> Self {
        let levels = pyramid_levels(size.0, size.1);
        let texels = levels
            .last()
            .map_or(0, |top| top.offset + top.width * top.height);
        let bytes = u64::from(texels) * std::mem::size_of::<f32>() as u64;
        let params = (0..levels.len())
            .map(|index| {
                device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("occlusion pyramid params"),
                    contents: bytemuck::bytes_of(&pyramid_params(&levels, index, size)),
                    usage: wgpu::BufferUsages::UNIFORM,
                })
            })
            .collect();
        Self {
            size,
            levels,
            buffer: buffer(
                device,
                "occlusion pyramid",
                bytes,
                wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            ),
            params,
        }
    }
}

/// Pipelines plus the lists and the pyramid, created on first use.
pub(crate) struct OcclusionGpu {
    test: (wgpu::ComputePipeline, wgpu::BindGroupLayout),
    reduce: (wgpu::ComputePipeline, wgpu::BindGroupLayout),
    lists: Option<Lists>,
    pyramid: Option<Pyramid>,
}

impl OcclusionGpu {
    /// Builds both pipelines.
    pub(crate) fn new(device: &wgpu::Device) -> Self {
        let uniform = buffer_type(wgpu::BufferBindingType::Uniform);
        let read = storage(true);
        let write = storage(false);
        let test_entries: Vec<_> = [uniform, read, read, read, read, write, write, write]
            .into_iter()
            .zip(0..)
            .map(|(ty, binding)| compute_entry(binding, ty))
            .collect();
        let depth = wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Depth,
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        };
        let reduce_entries: Vec<_> = [uniform, depth, write]
            .into_iter()
            .zip(0..)
            .map(|(ty, binding)| compute_entry(binding, ty))
            .collect();
        Self {
            test: compute_pipeline(
                device,
                ("occlusion test", TEST_WGSL, "cs_main"),
                &test_entries,
            ),
            reduce: compute_pipeline(
                device,
                ("occlusion pyramid", PYRAMID_WGSL, "cs_main_pyramid"),
                &reduce_entries,
            ),
            lists: None,
            pyramid: None,
        }
    }

    /// Writes one frame's args (zero counts and each of the `levels`
    /// levels' index range of `ranges`, #126) and both phases' uniforms,
    /// with lists for candidates in the region `layout`. The first phase
    /// reads the pyramid in the buffer only when it was built over a
    /// `size` depth; otherwise it keeps every candidate.
    pub(crate) fn write_frame(
        &mut self,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        (layout, indices): (RegionLayout, &wgpu::BindGroupLayout),
        (view_proj, (levels, ranges)): (&Mat4, (u32, LevelRanges)),
        size: (u32, u32),
    ) {
        if self
            .lists
            .as_ref()
            .is_none_or(|lists| lists.layout != layout)
        {
            self.lists = Some(Lists::new(device, layout, indices));
        }
        let previous = self
            .pyramid
            .as_ref()
            .filter(|pyramid| pyramid.size == size)
            .map_or(0, |pyramid| pyramid.levels.len() as u32);
        let Some(lists) = self.lists.as_ref() else {
            return;
        };
        let args = phase_args(levels.min(layout.0), &ranges);
        queue.write_buffer(&lists.first_args, 0, bytemuck::cast_slice(&args));
        queue.write_buffer(&lists.second_args, 0, bytemuck::cast_slice(&args));
        let params = |levels, count_word| OcclusionParams {
            view_proj: view_proj.to_cols_array_2d(),
            width: size.0,
            height: size.1,
            levels,
            count_word,
        };
        let first = params(previous, KEPT_COUNT_WORD);
        let current = pyramid_levels(size.0, size.1).len() as u32;
        let second = params(current, HIDDEN_COUNT_WORD);
        queue.write_buffer(&lists.first_params, 0, bytemuck::bytes_of(&first));
        queue.write_buffer(&lists.second_params, 0, bytemuck::bytes_of(&second));
    }

    /// The frame's recording state over `depth` (single-sample, the size the
    /// frame was written for) and `culler`'s compaction; rebuilds the
    /// pyramid when the depth size changed. `None` before
    /// [`Self::write_frame`] or for a culler larger than the lists.
    pub(crate) fn pass(
        &mut self,
        device: &wgpu::Device,
        depth: &wgpu::TextureView,
        culler: &Culler,
    ) -> Option<OcclusionPass> {
        let size = (depth.texture().width(), depth.texture().height());
        if self
            .pyramid
            .as_ref()
            .is_none_or(|pyramid| pyramid.size != size)
        {
            self.pyramid = Some(Pyramid::new(device, size));
        }
        let layout = region_layout(culler);
        let lists = self.lists.as_ref().filter(|lists| lists.layout == layout)?;
        let pyramid = self.pyramid.as_ref()?;
        let (test, test_layout) = &self.test;
        let (reduce, reduce_layout) = &self.reduce;
        let drawn = culler.drawn_levels().min(layout.0);
        let first = (0..drawn)
            .map(|level| {
                let bindings = vec![
                    lists.first_params.as_entire_buffer_binding(),
                    culler.src_buffer.as_entire_buffer_binding(),
                    culler.level_indices(level),
                    culler.level_args(level),
                    pyramid.buffer.as_entire_buffer_binding(),
                    region_binding(&lists.early, layout, level),
                    region_binding(&lists.deferred, layout, level),
                    phase_args_binding(&lists.first_args, level),
                ];
                binding_group(device, test_layout, bindings)
            })
            .collect();
        let second = (0..drawn)
            .map(|level| {
                let bindings = vec![
                    lists.second_params.as_entire_buffer_binding(),
                    culler.src_buffer.as_entire_buffer_binding(),
                    region_binding(&lists.deferred, layout, level),
                    phase_args_binding(&lists.first_args, level),
                    pyramid.buffer.as_entire_buffer_binding(),
                    region_binding(&lists.late, layout, level),
                    region_binding(&lists.hidden, layout, level),
                    phase_args_binding(&lists.second_args, level),
                ];
                binding_group(device, test_layout, bindings)
            })
            .collect();
        let levels = pyramid
            .params
            .iter()
            .zip(&pyramid.levels)
            .map(|(params, level)| {
                (
                    reduce_group(device, reduce_layout, (params, depth, &pyramid.buffer)),
                    *level,
                )
            })
            .collect();
        Some(OcclusionPass {
            test: test.clone(),
            reduce: reduce.clone(),
            first,
            second,
            levels,
            workgroups: layout.1.div_ceil(TEST_WORKGROUP),
            early: lists.early_lists[..drawn as usize].to_vec(),
            late: lists.late_lists[..drawn as usize].to_vec(),
        })
    }

    /// The second phase's culled list and its args with the byte offset of
    /// the culled count (for the debug overlay); `None` before the first
    /// frame. With LOD (#126) these are level 0's: its region starts the
    /// list and its record the args.
    pub(crate) fn hidden(&self) -> Option<(wgpu::Buffer, (wgpu::Buffer, u64))> {
        let count_offset = u64::from(HIDDEN_COUNT_WORD) * std::mem::size_of::<u32>() as u64;
        self.lists.as_ref().map(|lists| {
            (
                lists.hidden.clone(),
                (lists.second_args.clone(), count_offset),
            )
        })
    }

    /// The early, deferred, late, and hidden lists, then the first and the
    /// second phase's args (for the test readbacks).
    #[cfg(feature = "test-util")]
    pub(crate) fn readback_lists(&self) -> Option<[&wgpu::Buffer; 6]> {
        self.lists.as_ref().map(|lists| {
            [
                &lists.early,
                &lists.deferred,
                &lists.late,
                &lists.hidden,
                &lists.first_args,
                &lists.second_args,
            ]
        })
    }

    /// The pyramid buffer and the depth size it was built for (for the
    /// test snapshot).
    #[cfg(feature = "test-util")]
    pub(crate) fn readback_pyramid(&self) -> Option<(&wgpu::Buffer, (u32, u32))> {
        self.pyramid
            .as_ref()
            .map(|pyramid| (&pyramid.buffer, pyramid.size))
    }
}

/// The phase args words of `levels` levels (at least one): per level, at
/// [`LEVEL_ARGS_BYTES`] steps, the kept and the hidden record, each with
/// the level's index range of `ranges` and a zero instance count.
fn phase_args(levels: u32, ranges: &LevelRanges) -> Vec<u32> {
    let levels = levels.max(1) as usize;
    let mut words = vec![0_u32; (levels - 1) * LEVEL_ARGS_WORDS + PHASE_ARGS_WORDS];
    for level in 0..levels {
        let range = ranges.level(level);
        let record = [
            range.index_count,
            0,
            range.first_index,
            range.base_vertex.cast_unsigned(),
            0,
        ];
        let at = level * LEVEL_ARGS_WORDS;
        words[at..at + ARGS_WORDS].copy_from_slice(&record);
        words[at + ARGS_WORDS..at + PHASE_ARGS_WORDS].copy_from_slice(&record);
    }
    words
}

/// Level `level`'s two records of a phase args buffer, as a storage binding.
fn phase_args_binding(args: &wgpu::Buffer, level: u32) -> wgpu::BufferBinding<'_> {
    wgpu::BufferBinding {
        buffer: args,
        offset: level_args_offset(level),
        size: std::num::NonZeroU64::new(PHASE_ARGS_BYTES),
    }
}
