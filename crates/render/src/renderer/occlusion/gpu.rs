//! GPU resources of the Hi-Z occlusion pass (#233): the pyramid, test and
//! dispatch sizing pipelines of the `ornis-gpu-hiz` kernels, the
//! per-capacity lists and args, the per-size pyramid, and the per-frame
//! bind groups.
//!
//! With mesh LOD (#126) the culler hands over one candidate region and one
//! args record per level (see [`crate::gpu_culling::lod`]); the lists and
//! the phase args repeat that layout, and each phase runs the test once
//! per level over that level's regions, so every list keeps the level its
//! candidates were sorted into and draws that level's index range. Each
//! test dispatch is sized on the GPU from its level's candidate count
//! (`cs_main_hiz_args`), not from the region: a region has a slot for every
//! instance of the culler, of which a frame lists only the visible ones.

use glam::Mat4;
use wgpu::util::DeviceExt;

use super::bind::{buffer, buffer_type, compute_entry, compute_pipeline, reduce_group, storage};
use super::layout::{
    HIDDEN_COUNT_WORD, KEPT_COUNT_WORD, OcclusionParams, PyramidLevel, pyramid_levels,
    pyramid_params_ex,
};
use super::lists::{Lists, RegionLayout, phase_args, region_layout};
use super::pass::{OcclusionPass, PyramidPass};
use crate::gpu_culling::{Culler, LevelRanges};

/// Generated from `crates/gpu-hiz` (`cs_main_pyramid`) by
/// `cargo xtask build-shaders`; CI checks it for drift.
const PYRAMID_WGSL: &str = include_str!("pyramid_generated.wgsl");
/// Generated from `crates/gpu-hiz` (`cs_main_hiz`); CI checks it for drift.
const TEST_WGSL: &str = include_str!("test_generated.wgsl");
/// Generated from `crates/gpu-hiz` (`cs_main_hiz_args`); CI checks it for
/// drift.
const SIZING_WGSL: &str = include_str!("args_generated.wgsl");

/// The pyramid of one depth size: the level buffer, its reduction
/// uniforms, and the reduction groups over the last depth they read.
struct Pyramid {
    size: (u32, u32),
    levels: Vec<PyramidLevel>,
    buffer: wgpu::Buffer,
    params: Vec<wgpu::Buffer>,
    groups: Option<(wgpu::TextureView, Vec<wgpu::BindGroup>)>,
}

impl Pyramid {
    /// A zeroed pyramid over a `size` depth.
    fn new(device: &wgpu::Device, size: (u32, u32), reverse_z: bool) -> Self {
        let levels = pyramid_levels(size.0, size.1);
        let texels = levels
            .last()
            .map_or(0, |top| top.offset + top.width * top.height);
        let bytes = u64::from(texels) * std::mem::size_of::<f32>() as u64;
        let params = (0..levels.len())
            .map(|index| {
                device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("occlusion pyramid params"),
                    contents: bytemuck::bytes_of(&pyramid_params_ex(
                        &levels, index, size, reverse_z,
                    )),
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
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
            groups: None,
        }
    }
}

/// Pipelines plus the lists and the pyramid, created on first use.
pub(crate) struct OcclusionGpu {
    test: (wgpu::ComputePipeline, wgpu::BindGroupLayout),
    sizing: (wgpu::ComputePipeline, wgpu::BindGroupLayout),
    reduce: (wgpu::ComputePipeline, wgpu::BindGroupLayout),
    lists: Option<Lists>,
    pyramid: Option<Pyramid>,
    reverse_z: bool,
}

impl OcclusionGpu {
    /// Builds the three pipelines.
    pub(crate) fn new(device: &wgpu::Device) -> Self {
        let uniform = buffer_type(wgpu::BufferBindingType::Uniform);
        let read = storage(true);
        let write = storage(false);
        let test_entries: Vec<_> = [uniform, read, read, read, read, write, write, write]
            .into_iter()
            .zip(0..)
            .map(|(ty, binding)| compute_entry(binding, ty))
            .collect();
        let sizing_entries: Vec<_> = [uniform, read, write]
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
                ("occlusion test", TEST_WGSL, "cs_main_hiz"),
                &test_entries,
            ),
            sizing: compute_pipeline(
                device,
                ("occlusion sizing", SIZING_WGSL, "cs_main_hiz_args"),
                &sizing_entries,
            ),
            reduce: compute_pipeline(
                device,
                ("occlusion pyramid", PYRAMID_WGSL, "cs_main_pyramid"),
                &reduce_entries,
            ),
            lists: None,
            pyramid: None,
            reverse_z: false,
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
        reverse_z: bool,
    ) {
        self.reverse_z = reverse_z;
        if let Some(pyramid) = self.pyramid.as_ref() {
            for (index, buffer) in pyramid.params.iter().enumerate() {
                queue.write_buffer(
                    buffer,
                    0,
                    bytemuck::bytes_of(&pyramid_params_ex(
                        &pyramid.levels,
                        index,
                        pyramid.size,
                        reverse_z,
                    )),
                );
            }
        }
        if self
            .lists
            .as_ref()
            .is_none_or(|lists| lists.layout != layout)
        {
            self.lists = Some(Lists::new(device, layout, indices));
        }
        let previous = crate::large_world::pack_hiz_levels(self.previous_levels(size), reverse_z);
        let Some(lists) = self.lists.as_ref() else {
            return;
        };
        let args = phase_args(levels.min(layout.0), &ranges);
        queue.write_buffer(&lists.first_args, 0, &args);
        queue.write_buffer(&lists.second_args, 0, &args);
        let params = |levels, count_word| OcclusionParams {
            view_proj: view_proj.to_cols_array_2d(),
            width: size.0,
            height: size.1,
            levels,
            count_word,
        };
        let first = params(previous, KEPT_COUNT_WORD);
        let second = params(
            crate::large_world::pack_hiz_levels(current_levels(size), reverse_z),
            HIDDEN_COUNT_WORD,
        );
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
        let pyramid = self.pyramid_pass(device, depth);
        let layout = region_layout(culler);
        let lists = self.lists.as_mut().filter(|lists| lists.layout == layout)?;
        let ((test, test_layout), (sizer, sizing_layout)) = (&self.test, &self.sizing);
        let drawn = culler.drawn_levels().min(layout.0);
        let layouts = (test_layout, sizing_layout);
        let ([first, second], sizing) = lists.groups(device, layouts, culler, &pyramid.buffer);
        Some(OcclusionPass {
            test: test.clone(),
            first,
            second,
            pyramid,
            sizer: sizer.clone(),
            sizing,
            dispatch: lists.dispatch.clone(),
            early: lists.early_lists[..drawn as usize].to_vec(),
            late: lists.late_lists[..drawn as usize].to_vec(),
        })
    }

    /// The pyramid reduction over `depth`, the pyramid rebuilt (zeroed)
    /// when the depth size changed, its groups when the depth did.
    fn pyramid_pass(&mut self, device: &wgpu::Device, depth: &wgpu::TextureView) -> PyramidPass {
        let size = (depth.texture().width(), depth.texture().height());
        let mut pyramid = match self.pyramid.take() {
            Some(pyramid) if pyramid.size == size => pyramid,
            _ => Pyramid::new(device, size, self.reverse_z),
        };
        let (reduce, layout) = &self.reduce;
        let groups = match pyramid.groups.take() {
            Some((view, groups)) if view == *depth => groups,
            _ => pyramid
                .params
                .iter()
                .map(|params| reduce_group(device, layout, (params, depth, &pyramid.buffer)))
                .collect(),
        };
        let levels = groups
            .iter()
            .cloned()
            .zip(pyramid.levels.iter().copied())
            .collect();
        pyramid.groups = Some((depth.clone(), groups));
        let pass = PyramidPass {
            reduce: reduce.clone(),
            levels,
            buffer: pyramid.buffer.clone(),
        };
        self.pyramid = Some(pyramid);
        pass
    }

    /// Levels of the last pyramid when it was built over a `size` depth
    /// (what a first phase tests against), else `0` (keep everything).
    pub(crate) fn previous_levels(&self, size: (u32, u32)) -> u32 {
        self.pyramid
            .as_ref()
            .filter(|pyramid| pyramid.size == size)
            .map_or(0, |pyramid| pyramid.levels.len() as u32)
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

/// Levels of the pyramid of a `size` depth (what a second phase tests
/// against).
pub(crate) fn current_levels(size: (u32, u32)) -> u32 {
    pyramid_levels(size.0, size.1).len() as u32
}
