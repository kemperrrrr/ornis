//! Shared harness for the compute-probe GPU gates (the 3D texture probes).
//!
//! One copy of the probe pipeline and of the buffer read-back: the gates
//! differ in the artifact they run and in the values they compare, not in how
//! a compute pipeline is built or how a buffer comes back from the GPU.

use super::HeadlessScene;
use ornis_render::shaders::{Resource, bgl_entry};

/// The compute pipeline of one translated probe and the layout it binds.
pub struct Probe {
    /// Layout of the probe's resources.
    pub layout: wgpu::BindGroupLayout,
    /// Compute pipeline of the probe's entry point.
    pub pipeline: wgpu::ComputePipeline,
}

impl Probe {
    /// Builds the module, the resource layout and the pipeline of `source`.
    ///
    /// `resources` is the probe's own table: the layout is built from it, so
    /// the numbers the gate binds are the ones the artifact declares.
    pub fn new(
        scene: &HeadlessScene,
        label: &str,
        source: &'static str,
        entry: &str,
        resources: &[Resource],
    ) -> Self {
        let module = scene
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(label),
                source: wgpu::ShaderSource::Wgsl(source.into()),
            });
        let entries: Vec<wgpu::BindGroupLayoutEntry> = resources
            .iter()
            .map(|resource| bgl_entry(resource, false))
            .collect();
        let layout = scene
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some(label),
                entries: &entries,
            });
        let pipeline_layout =
            scene
                .device
                .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: Some(label),
                    bind_group_layouts: &[Some(&layout)],
                    immediate_size: 0,
                });
        let pipeline = scene
            .device
            .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some(label),
                layout: Some(&pipeline_layout),
                module: &module,
                entry_point: Some(entry),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                cache: None,
            });
        Self { layout, pipeline }
    }
}

/// Copies `bytes` of `src` into a mapping buffer and reads them back.
pub fn read_buffer(scene: &HeadlessScene, src: &wgpu::Buffer, bytes: u64) -> Vec<u8> {
    let readback = scene.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("probe readback"),
        size: bytes,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = scene
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("probe readback encoder"),
        });
    encoder.copy_buffer_to_buffer(src, 0, &readback, 0, bytes);
    scene.queue.submit([encoder.finish()]);
    super::parity::map_readback(&scene.device, &readback)
}
