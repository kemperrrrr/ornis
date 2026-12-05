//! Production **skinned** morph compute pre-pass (issue #153): morph before
//! skinning, `SkinnedVertex` in/out, joints + influences preserved; feeds
//! `vs_main_skinned` + skinned shadow unchanged. See [`crate::morph`].

/// `SkinnedVertex` scalar lanes per vertex (pos3 + norm3 + uv2 + tan3 + joints4 + weights4).
/// `SkinnedVertex` words: the 13-word classic prefix plus joints4 and weights4.
pub const SKINNED_VERTEX_WORDS: u32 = 21;

/// Skinned morph compute pre-pass (one `morph` storage binding; `MORPH_OFFSET_NONE` = passthrough).
pub struct MorphComputeSkinned {
    pipeline: wgpu::ComputePipeline,
    bind_group_layout: wgpu::BindGroupLayout,
}

const MORPH_COMPUTE_SKINNED_WGSL: &str = include_str!("shaders/morph_generated_skinned.wgsl");

impl MorphComputeSkinned {
    /// Builds the skinned compute pipeline + layout.
    pub fn new(device: &wgpu::Device) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("morph_apply_skinned"),
            source: wgpu::ShaderSource::Wgsl(MORPH_COMPUTE_SKINNED_WGSL.into()),
        });
        let ro = wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage { read_only: true },
            has_dynamic_offset: false,
            min_binding_size: None,
        };
        let rw = wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage { read_only: false },
            has_dynamic_offset: false,
            min_binding_size: None,
        };
        let vis = wgpu::ShaderStages::COMPUTE;
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: vis,
            ty,
            count: None,
        };
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("morph skinned compute layout"),
            entries: &[
                entry(0, ro),
                entry(1, ro),
                entry(2, rw),
                entry(
                    3,
                    wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                ),
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("morph skinned pipeline layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("morph skinned compute"),
            layout: Some(&layout),
            module: &shader,
            entry_point: Some("morph_apply_skinned"),
            compilation_options: Default::default(),
            cache: None,
        });
        Self {
            pipeline,
            bind_group_layout,
        }
    }

    /// Allocates a morphed `SkinnedVertex` output buffer.
    pub fn output_buffer(device: &wgpu::Device, vertex_count: u32) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("morph skinned output"),
            size: (vertex_count as u64) * SKINNED_VERTEX_WORDS as u64 * 4,
            usage: wgpu::BufferUsages::VERTEX
                | wgpu::BufferUsages::STORAGE
                | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        })
    }

    /// Records the skinned compute pre-pass (`base` + `morph` → `out`, `params`).
    #[allow(clippy::too_many_arguments)]
    pub fn record(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        base: &wgpu::Buffer,
        morph: &wgpu::Buffer,
        params: &wgpu::Buffer,
        out: &wgpu::Buffer,
        vertex_count: u32,
    ) {
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("morph skinned compute bind"),
            layout: &self.bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: base.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: morph.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: out.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: params.as_entire_binding(),
                },
            ],
        });
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor::default());
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &bind, &[]);
        pass.dispatch_workgroups(vertex_count.div_ceil(64), 1, 1);
    }
}
