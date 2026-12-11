//! GPU side of the triangle culling (#235): the pipeline of the
//! `ornis-gpu-triangle-cull` kernel, the grow-only output and record
//! buffers, and the bind groups — group 0 per frame (camera, records,
//! output, one dispatch record per draw at a dynamic offset), group 1 per
//! mesh (its vertex rows and indices), kept while the draws use it.

use std::collections::HashMap;
use std::num::NonZeroU64;

use super::{CullJob, CullParams, INDEX_BYTES, WORKGROUP};

/// Generated from `crates/gpu-triangle-cull` (`cs_main`) by
/// `cargo xtask build-shaders`; CI checks it for drift.
const CULL_WGSL: &str = include_str!("cull_generated.wgsl");
/// Entry point of the kernel.
const ENTRY: &str = "cs_main";
/// Bytes of one dispatch record.
const PARAMS_BYTES: u64 = std::mem::size_of::<CullParams>() as u64;
/// Group of the per-frame bindings.
const FRAME_GROUP: u32 = 0;
/// Group of the per-mesh bindings.
const MESH_GROUP: u32 = 1;
/// Group-0 binding of the camera uniform.
const CAMERA_BINDING: u32 = 0;
/// Group-0 binding of the `PerObject` records.
const OBJECTS_BINDING: u32 = 1;
/// Group-0 binding of the output indices.
const OUTPUT_BINDING: u32 = 2;
/// Group-0 binding of the dispatch records (dynamic offset).
const PARAMS_BINDING: u32 = 3;
/// Buffers group 0 binds.
const FRAME_BINDINGS: usize = 4;
/// Group-1 binding of the vertex rows.
const VERTICES_BINDING: u32 = 0;
/// Group-1 binding of the source indices.
const INDICES_BINDING: u32 = 1;
/// Usage of the output: the kernel writes it, the colour passes draw it,
/// the test snapshot copies it out.
const OUTPUT_USAGE: wgpu::BufferUsages = wgpu::BufferUsages::STORAGE
    .union(wgpu::BufferUsages::INDEX)
    .union(wgpu::BufferUsages::COPY_SRC);
/// Usage of the dispatch records, written through the queue.
const PARAMS_USAGE: wgpu::BufferUsages =
    wgpu::BufferUsages::UNIFORM.union(wgpu::BufferUsages::COPY_DST);

/// A grow-only buffer and its capacity in bytes.
struct Grown {
    /// The buffer.
    buffer: wgpu::Buffer,
    /// Its size in bytes.
    bytes: u64,
}

/// One mesh's group 1, with whether a draw of this frame used it.
struct MeshGroup {
    /// The group.
    group: wgpu::BindGroup,
    /// Whether a draw of this frame bound it.
    used: bool,
}

/// The cached group 0 and the buffers it binds.
struct FrameGroup {
    /// The bound buffers, in binding order.
    buffers: [wgpu::Buffer; FRAME_BINDINGS],
    /// The group.
    group: wgpu::BindGroup,
}

/// Pipeline, buffers and bind groups of the kernel, built on first use.
pub(crate) struct TriangleCullGpu {
    /// The kernel's pipeline.
    pipeline: wgpu::ComputePipeline,
    /// Layout of group 0.
    frame_layout: wgpu::BindGroupLayout,
    /// Layout of group 1.
    mesh_layout: wgpu::BindGroupLayout,
    /// Bytes between two dispatch records: [`PARAMS_BYTES`] rounded up to
    /// the uniform offset alignment.
    stride: u64,
    /// The copies of every culled draw, back to back.
    output: Option<Grown>,
    /// The dispatch records, one every [`Self::stride`] bytes.
    params: Option<Grown>,
    /// The cached group 0.
    frame_group: Option<FrameGroup>,
    /// Group 1 per mesh, keyed by its vertex and index buffers.
    mesh_groups: HashMap<(wgpu::Buffer, wgpu::Buffer), MeshGroup>,
}

/// A compute buffer binding of `ty` at `binding`; one with a minimum
/// binding size takes a dynamic offset (the dispatch records).
fn entry(
    binding: u32,
    ty: wgpu::BufferBindingType,
    min_binding_size: Option<NonZeroU64>,
) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::Buffer {
            ty,
            has_dynamic_offset: min_binding_size.is_some(),
            min_binding_size,
        },
        count: None,
    }
}

/// `slot`'s buffer when it holds `count · unit` bytes, else a new one of
/// the next power of two (at least one word) labelled `label` with `usage`.
fn grow(
    slot: &mut Option<Grown>,
    device: &wgpu::Device,
    (label, usage): (&str, wgpu::BufferUsages),
    (count, unit): (u64, u64),
) -> wgpu::Buffer {
    let bytes = (count * unit).max(INDEX_BYTES);
    if let Some(grown) = slot.as_ref().filter(|grown| grown.bytes >= bytes) {
        return grown.buffer.clone();
    }
    let bytes = bytes.next_power_of_two();
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: bytes,
        usage,
        mapped_at_creation: false,
    });
    *slot = Some(Grown {
        buffer: buffer.clone(),
        bytes,
    });
    buffer
}

/// The dispatch records of `jobs`, one every `stride` bytes.
fn records(jobs: &[CullJob<'_>], stride: u64) -> Vec<u8> {
    let stride = stride as usize;
    let mut bytes = vec![0; stride * jobs.len()];
    for (chunk, job) in bytes.chunks_exact_mut(stride).zip(jobs) {
        chunk[..PARAMS_BYTES as usize].copy_from_slice(bytemuck::bytes_of(&job.params));
    }
    bytes
}

impl TriangleCullGpu {
    /// Builds the pipeline and both layouts.
    pub(crate) fn new(device: &wgpu::Device) -> Self {
        let uniform = wgpu::BufferBindingType::Uniform;
        let read = wgpu::BufferBindingType::Storage { read_only: true };
        let write = wgpu::BufferBindingType::Storage { read_only: false };
        let frame_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("triangle cull frame layout"),
            entries: &[
                entry(CAMERA_BINDING, uniform, None),
                entry(OBJECTS_BINDING, read, None),
                entry(OUTPUT_BINDING, write, None),
                entry(PARAMS_BINDING, uniform, NonZeroU64::new(PARAMS_BYTES)),
            ],
        });
        let mesh_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("triangle cull mesh layout"),
            entries: &[
                entry(VERTICES_BINDING, read, None),
                entry(INDICES_BINDING, read, None),
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("triangle cull pipeline layout"),
            bind_group_layouts: &[Some(&frame_layout), Some(&mesh_layout)],
            immediate_size: 0,
        });
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("triangle cull"),
            source: wgpu::ShaderSource::Wgsl(CULL_WGSL.into()),
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("triangle cull"),
            layout: Some(&layout),
            module: &module,
            entry_point: Some(ENTRY),
            compilation_options: Default::default(),
            cache: None,
        });
        let alignment = u64::from(device.limits().min_uniform_buffer_offset_alignment);
        Self {
            pipeline,
            frame_layout,
            mesh_layout,
            stride: PARAMS_BYTES.next_multiple_of(alignment),
            output: None,
            params: None,
            frame_group: None,
            mesh_groups: HashMap::new(),
        }
    }

    /// Writes the records of `jobs`, records one dispatch per job into
    /// `encoder`, and returns the output buffer holding `words` indices.
    /// `camera` and `objects` are the frame's camera uniform and
    /// `PerObject` records.
    pub(crate) fn record(
        &mut self,
        (device, queue, encoder): (&wgpu::Device, &wgpu::Queue, &mut wgpu::CommandEncoder),
        (camera, objects): (&wgpu::Buffer, &wgpu::Buffer),
        jobs: &[CullJob<'_>],
        words: u32,
    ) -> wgpu::Buffer {
        let output = grow(
            &mut self.output,
            device,
            ("triangle cull output", OUTPUT_USAGE),
            (u64::from(words), INDEX_BYTES),
        );
        let params = grow(
            &mut self.params,
            device,
            ("triangle cull records", PARAMS_USAGE),
            (jobs.len() as u64, self.stride),
        );
        queue.write_buffer(&params, 0, &records(jobs, self.stride));
        let frame = self.frame_group(device, [camera, objects, &output, &params]);
        let meshes: Vec<wgpu::BindGroup> = jobs
            .iter()
            .map(|job| self.mesh_group(device, job))
            .collect();
        self.sweep();
        self.dispatch(encoder, &frame, (jobs, &meshes));
        output
    }

    /// Group 0 over `buffers` (camera, records, output, dispatch records),
    /// rebuilt when one of them changed.
    fn frame_group(
        &mut self,
        device: &wgpu::Device,
        buffers: [&wgpu::Buffer; FRAME_BINDINGS],
    ) -> wgpu::BindGroup {
        let owned = buffers.map(Clone::clone);
        if let Some(cached) = self
            .frame_group
            .as_ref()
            .filter(|cached| cached.buffers == owned)
        {
            return cached.group.clone();
        }
        let [camera, objects, output, params] = buffers;
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("triangle cull frame group"),
            layout: &self.frame_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: CAMERA_BINDING,
                    resource: camera.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: OBJECTS_BINDING,
                    resource: objects.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: OUTPUT_BINDING,
                    resource: output.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: PARAMS_BINDING,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: params,
                        offset: 0,
                        size: NonZeroU64::new(PARAMS_BYTES),
                    }),
                },
            ],
        });
        self.frame_group = Some(FrameGroup {
            buffers: owned,
            group: group.clone(),
        });
        group
    }

    /// Group 1 of `job`'s mesh, cached by its two buffers and marked used.
    fn mesh_group(&mut self, device: &wgpu::Device, job: &CullJob<'_>) -> wgpu::BindGroup {
        let layout = &self.mesh_layout;
        let key = (job.vertices.clone(), job.indices.clone());
        let cached = self.mesh_groups.entry(key).or_insert_with(|| MeshGroup {
            group: device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("triangle cull mesh group"),
                layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: VERTICES_BINDING,
                        resource: job.vertices.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: INDICES_BINDING,
                        resource: job.indices.as_entire_binding(),
                    },
                ],
            }),
            used: false,
        });
        cached.used = true;
        cached.group.clone()
    }

    /// Drops the mesh groups no draw of this frame used (their meshes are
    /// gone or no longer culled) and clears the marks.
    fn sweep(&mut self) {
        self.mesh_groups.retain(|_, cached| cached.used);
        for cached in self.mesh_groups.values_mut() {
            cached.used = false;
        }
    }

    /// One compute pass: per job, its record's offset in group 0, its
    /// mesh's group 1, and one invocation per triangle.
    fn dispatch(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        frame: &wgpu::BindGroup,
        (jobs, meshes): (&[CullJob<'_>], &[wgpu::BindGroup]),
    ) {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("triangle cull"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&self.pipeline);
        for (index, (job, mesh)) in jobs.iter().zip(meshes).enumerate() {
            let offset = index as u64 * self.stride;
            pass.set_bind_group(FRAME_GROUP, frame, &[offset as u32]);
            pass.set_bind_group(MESH_GROUP, mesh, &[]);
            pass.dispatch_workgroups(job.params.triangles.div_ceil(WORKGROUP), 1, 1);
        }
    }
}
