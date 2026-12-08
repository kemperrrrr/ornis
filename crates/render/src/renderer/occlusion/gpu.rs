//! GPU resources of the Hi-Z occlusion pass (#233): the pyramid and test
//! pipelines of the `ornis-gpu-hiz` kernels, the per-capacity lists and
//! args, the per-size pyramid, and the per-frame bind groups.

use glam::Mat4;
use wgpu::util::DeviceExt;

use super::bind::{
    buffer, buffer_group, buffer_type, compute_entry, compute_pipeline, reduce_group, storage,
};
use super::layout::{
    ARGS_WORDS, HIDDEN_COUNT_WORD, KEPT_COUNT_WORD, OcclusionParams, PHASE_ARGS_BYTES,
    PyramidLevel, pyramid_levels, pyramid_params,
};
use crate::gpu_culling::Culler;

/// Generated from `crates/gpu-hiz` (`cs_main_pyramid`) by
/// `cargo xtask build-shaders`; CI checks it for drift.
const PYRAMID_WGSL: &str = include_str!("pyramid_generated.wgsl");
/// Generated from `crates/gpu-hiz` (`cs_main`); CI checks it for drift.
const TEST_WGSL: &str = include_str!("test_generated.wgsl");

/// Invocations per workgroup of the test kernel.
const TEST_WORKGROUP: u32 = 64;
/// Invocations per workgroup axis of the pyramid kernel.
const PYRAMID_WORKGROUP: u32 = 8;
/// One list a phase draws: its vertex-stage indices group and its args.
#[derive(Debug, Clone)]
pub(crate) struct OcclusionList {
    /// Group 1 of the indirect vertex entry over the list's indices.
    pub(crate) indices: wgpu::BindGroup,
    /// The phase's args buffer; the kept record at offset 0 draws the list.
    pub(crate) args: wgpu::Buffer,
}

/// The lists and args of one culler capacity.
struct Lists {
    capacity: u32,
    deferred: wgpu::Buffer,
    late: wgpu::Buffer,
    early: wgpu::Buffer,
    hidden: wgpu::Buffer,
    first_args: wgpu::Buffer,
    second_args: wgpu::Buffer,
    first_params: wgpu::Buffer,
    second_params: wgpu::Buffer,
    early_list: OcclusionList,
    late_list: OcclusionList,
}

impl Lists {
    /// Lists for `capacity` candidates; the drawn lists bind through the
    /// g-buffer's `indices` layout.
    fn new(device: &wgpu::Device, capacity: u32, indices: &wgpu::BindGroupLayout) -> Self {
        let list_bytes = u64::from(capacity) * std::mem::size_of::<u32>() as u64;
        let list = |label| buffer(device, label, list_bytes, wgpu::BufferUsages::STORAGE);
        let args_usage = wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::INDIRECT
            | wgpu::BufferUsages::COPY_DST
            | wgpu::BufferUsages::COPY_SRC;
        let args = |label| buffer(device, label, PHASE_ARGS_BYTES, args_usage);
        let params_usage = wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST;
        let params_bytes = std::mem::size_of::<OcclusionParams>() as u64;
        let params = |label| buffer(device, label, params_bytes, params_usage);
        let (early, late) = (list("occlusion early list"), list("occlusion late list"));
        let (first_args, second_args) =
            (args("occlusion first args"), args("occlusion second args"));
        let group = |list: &wgpu::Buffer, args: &wgpu::Buffer| OcclusionList {
            indices: buffer_group(device, indices, &[list]),
            args: args.clone(),
        };
        Self {
            capacity,
            deferred: list("occlusion deferred list"),
            hidden: list("occlusion hidden list"),
            early_list: group(&early, &first_args),
            late_list: group(&late, &second_args),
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
                wgpu::BufferUsages::STORAGE,
            ),
            params,
        }
    }
}

/// Everything one frame's two-phase recording needs, cloned out of the
/// renderer's lock.
pub(crate) struct OcclusionPass {
    test: wgpu::ComputePipeline,
    reduce: wgpu::ComputePipeline,
    first: wgpu::BindGroup,
    second: wgpu::BindGroup,
    levels: Vec<(wgpu::BindGroup, PyramidLevel)>,
    workgroups: u32,
    /// The list the first g-buffer pass draws.
    pub(crate) early: OcclusionList,
    /// The list the second g-buffer pass draws.
    pub(crate) late: OcclusionList,
}

impl OcclusionPass {
    /// Records one test phase: the first against the previous frame's
    /// pyramid, the second against this frame's.
    pub(crate) fn record_test(&self, encoder: &mut wgpu::CommandEncoder, second: bool) {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("occlusion test"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&self.test);
        pass.set_bind_group(0, if second { &self.second } else { &self.first }, &[]);
        pass.dispatch_workgroups(self.workgroups, 1, 1);
    }

    /// Records the pyramid reduction over the depth the first g-buffer pass
    /// wrote, one dispatch per level.
    pub(crate) fn record_pyramid(&self, encoder: &mut wgpu::CommandEncoder) {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("occlusion pyramid"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&self.reduce);
        for (group, level) in &self.levels {
            pass.set_bind_group(0, group, &[]);
            pass.dispatch_workgroups(
                level.width.div_ceil(PYRAMID_WORKGROUP),
                level.height.div_ceil(PYRAMID_WORKGROUP),
                1,
            );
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

    /// Writes one frame's args (zero counts, `index_count` indices) and
    /// both phases' uniforms, with lists for `capacity` candidates. The
    /// first phase reads the pyramid in the buffer only when it was built
    /// over a `size` depth; otherwise it keeps every candidate.
    pub(crate) fn write_frame(
        &mut self,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        (capacity, indices): (u32, &wgpu::BindGroupLayout),
        (view_proj, index_count): (&Mat4, u32),
        size: (u32, u32),
    ) {
        if self
            .lists
            .as_ref()
            .is_none_or(|lists| lists.capacity != capacity)
        {
            self.lists = Some(Lists::new(device, capacity, indices));
        }
        let previous = self
            .pyramid
            .as_ref()
            .filter(|pyramid| pyramid.size == size)
            .map_or(0, |pyramid| pyramid.levels.len() as u32);
        let Some(lists) = self.lists.as_ref() else {
            return;
        };
        let mut args = [0_u32; 2 * ARGS_WORDS];
        args[0] = index_count;
        args[ARGS_WORDS] = index_count;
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
        let lists = self
            .lists
            .as_ref()
            .filter(|lists| lists.capacity == culler.capacity)?;
        let pyramid = self.pyramid.as_ref()?;
        let (test, test_layout) = &self.test;
        let (reduce, reduce_layout) = &self.reduce;
        let first = buffer_group(
            device,
            test_layout,
            &[
                &lists.first_params,
                &culler.src_buffer,
                &culler.visible_indices,
                &culler.args_buffer,
                &pyramid.buffer,
                &lists.early,
                &lists.deferred,
                &lists.first_args,
            ],
        );
        let second = buffer_group(
            device,
            test_layout,
            &[
                &lists.second_params,
                &culler.src_buffer,
                &lists.deferred,
                &lists.first_args,
                &pyramid.buffer,
                &lists.late,
                &lists.hidden,
                &lists.second_args,
            ],
        );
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
            workgroups: culler.capacity.div_ceil(TEST_WORKGROUP),
            early: lists.early_list.clone(),
            late: lists.late_list.clone(),
        })
    }

    /// The second phase's culled list and its args with the byte offset of
    /// the culled count (for the debug overlay); `None` before the first
    /// frame.
    pub(crate) fn hidden(&self) -> Option<(wgpu::Buffer, (wgpu::Buffer, u64))> {
        let count_offset = u64::from(HIDDEN_COUNT_WORD) * std::mem::size_of::<u32>() as u64;
        self.lists.as_ref().map(|lists| {
            (
                lists.hidden.clone(),
                (lists.second_args.clone(), count_offset),
            )
        })
    }

    /// Both phases' args buffers (for the test readback hook).
    #[cfg(feature = "test-util")]
    pub(crate) fn args(&self) -> Option<(&wgpu::Buffer, &wgpu::Buffer)> {
        self.lists
            .as_ref()
            .map(|lists| (&lists.first_args, &lists.second_args))
    }
}
