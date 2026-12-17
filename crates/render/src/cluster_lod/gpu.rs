//! The selection's pipeline: one compute pass over the pairs of a
//! cluster and an instance (see the parent module).

use std::num::NonZeroU64;

use wgpu::util::DeviceExt as _;

use super::{
    ClusterLodError, ClusterLodParams, cluster_lod_check_buffers, cluster_lod_output_bytes,
    cluster_lod_workgroups,
};

/// Generated from `crates/gpu-cluster-lod` (`cs_main_cluster_lod`) by
/// `cargo xtask build-shaders`; CI checks it for drift.
const SELECT_WGSL: &str = include_str!("select_generated.wgsl");

/// The kernel's entry point.
const ENTRY: &str = "cs_main_cluster_lod";

/// Binding of the dispatch record.
const PARAMS_BINDING: u32 = 0;
/// Binding of the `PerObject` records.
const OBJECTS_BINDING: u32 = 1;
/// Binding of the LOD records.
const LODS_BINDING: u32 = 2;
/// Binding of the output.
const OUT_BINDING: u32 = 3;

/// A compute buffer binding at `binding`, read-only unless `written`.
pub(super) fn storage_entry(binding: u32, written: bool) -> wgpu::BindGroupLayoutEntry {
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

/// A compute uniform binding at `binding` of a record of `bytes`.
pub(super) fn uniform_entry(binding: u32, bytes: u64) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: NonZeroU64::new(bytes),
        },
        count: None,
    }
}

/// The bind group layout of the kernel (see its bindings).
fn layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    let params_bytes = std::mem::size_of::<ClusterLodParams>() as u64;
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("cluster lod layout"),
        entries: &[
            uniform_entry(PARAMS_BINDING, params_bytes),
            storage_entry(OBJECTS_BINDING, false),
            storage_entry(LODS_BINDING, false),
            storage_entry(OUT_BINDING, true),
        ],
    })
}

/// The selection's pipeline and bind group layout.
#[derive(Debug)]
pub struct ClusterLodSelect {
    /// The `cs_main_cluster_lod` pipeline.
    pipeline: wgpu::ComputePipeline,
    /// Its bind group layout (see the kernel's bindings).
    layout: wgpu::BindGroupLayout,
    /// The device's workgroups per dimension.
    limit: u32,
}

impl ClusterLodSelect {
    /// Builds the pipeline on `device`.
    // qual:api — the GPU selection of #385; the meshlet culling binds it in the next step, the device gate runs it now.
    #[must_use]
    pub fn new(device: &wgpu::Device) -> Self {
        let layout = layout(device);
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("cluster lod"),
            source: wgpu::ShaderSource::Wgsl(SELECT_WGSL.into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("cluster lod pipeline layout"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some(ENTRY),
            layout: Some(&pipeline_layout),
            module: &module,
            entry_point: Some(ENTRY),
            compilation_options: Default::default(),
            cache: None,
        });
        let limit = device.limits().max_compute_workgroups_per_dimension;
        Self {
            pipeline,
            layout,
            limit,
        }
    }

    /// Records the selection `params` over the `PerObject` records
    /// `objects` and the LOD records `lods` into `encoder`, and returns
    /// the output buffer ([`cluster_lod_output_bytes`], `STORAGE |
    /// COPY_SRC`): word `instance · clusters + cluster` is `1` when the
    /// pair is drawn, `0` when not.
    ///
    /// # Errors
    ///
    /// [`ClusterLodError`] when the dispatch exceeds the device or a
    /// buffer is short; nothing is recorded then.
    // qual:api — the GPU selection of #385; the meshlet culling records it in the next step, the device gate runs it now.
    pub fn record(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        (objects, lods): (&wgpu::Buffer, &wgpu::Buffer),
        params: &ClusterLodParams,
    ) -> Result<wgpu::Buffer, ClusterLodError> {
        let (groups, rows) = cluster_lod_workgroups(params, self.limit)?;
        cluster_lod_check_buffers(params, (objects.size(), lods.size()))?;
        let out = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("cluster lod output"),
            size: cluster_lod_output_bytes(params),
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        if groups == 0 || rows == 0 {
            // Nothing to select: the zeroed output skips every pair, and an
            // empty binding would not validate.
            return Ok(out);
        }
        let uniform = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("cluster lod params"),
            contents: bytemuck::bytes_of(params),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("cluster lod group"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: PARAMS_BINDING,
                    resource: uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: OBJECTS_BINDING,
                    resource: objects.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: LODS_BINDING,
                    resource: lods.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: OUT_BINDING,
                    resource: out.as_entire_binding(),
                },
            ],
        });
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("cluster lod select"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(groups, rows, 1);
        drop(pass);
        Ok(out)
    }
}
