//! GPU gate for 3D textures (#354) on the textured deferred path's shader.
//!
//! Runs the checked-in `texture_3d_generated.wgsl` probe over a `2 × 2 × 2`
//! volume whose red channel is `10x + 20y + 40z`: the centre sample averages
//! the eight texels trilinearly (`35`), the texel load is exact, and the three
//! size axes are `2`.
//!
//! Skips without an adapter; `ORNIS_REQUIRE_GPU=1` makes it mandatory (CI runs
//! it on lavapipe, `WGPU_BACKEND=vulkan`).

#[allow(dead_code)]
mod common;

use ornis_render::shaders::bgl_entry;
use ornis_render::shaders::bind_group_entries;
use ornis_render::shaders::texture_3d_generated::{CS_ENTRY, TEXTURE_3D, TEXTURE_3D_RESOURCES};
use ornis_render::textures::upload_texture_3d;

/// Bytes of the four-word output buffer.
const OUTPUT_BYTES: u64 = 16;

/// Copies `bytes` of `src` into a mapping buffer and reads them back.
fn read_buffer(scene: &common::HeadlessScene, src: &wgpu::Buffer, bytes: u64) -> Vec<u8> {
    let readback = scene.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("volume readback"),
        size: bytes,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = scene
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("volume readback encoder"),
        });
    encoder.copy_buffer_to_buffer(src, 0, &readback, 0, bytes);
    scene.queue.submit([encoder.finish()]);
    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    scene
        .device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("the readback maps");
    slice
        .get_mapped_range()
        .expect("the readback is mapped")
        .to_vec()
}

#[test]
fn a_3d_texture_samples_trilinearly() {
    let Some(scene) = common::HeadlessScene::new() else {
        return;
    };
    // 2x2x2 volume: red = 10x + 20y + 40z, so the centre average is 35.
    let mut data = Vec::new();
    for z in 0..2u32 {
        for y in 0..2u32 {
            for x in 0..2u32 {
                data.extend_from_slice(&[(10 * x + 20 * y + 40 * z) as u8, 0, 0, u8::MAX]);
            }
        }
    }
    let volume = upload_texture_3d(&scene.device, &scene.queue, 2, 2, 2, &data);
    assert_eq!(volume.payload_bytes, data.len() as u64);
    let output = scene.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("volume probe output"),
        size: OUTPUT_BYTES,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let module = scene
        .device
        .create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("volume probe"),
            source: wgpu::ShaderSource::Wgsl(TEXTURE_3D.into()),
        });
    let entries: Vec<wgpu::BindGroupLayoutEntry> = TEXTURE_3D_RESOURCES
        .iter()
        .map(|resource| bgl_entry(resource, false))
        .collect();
    let layout = scene
        .device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("volume probe layout"),
            entries: &entries,
        });
    let pipeline_layout = scene
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("volume probe pipeline layout"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
    let pipeline = scene
        .device
        .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("volume probe pipeline"),
            layout: Some(&pipeline_layout),
            module: &module,
            entry_point: Some(CS_ENTRY),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            cache: None,
        });
    let bind_group = scene.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("volume probe bind group"),
        layout: &layout,
        entries: &bind_group_entries(&TEXTURE_3D_RESOURCES, |resource| match resource.name {
            "volume" => Some(wgpu::BindingResource::TextureView(&volume.view)),
            "volume_sampler" => Some(wgpu::BindingResource::Sampler(&volume.sampler)),
            "output" => Some(output.as_entire_binding()),
            _ => None,
        })
        .expect("the resource table is complete"),
    });
    let mut encoder = scene
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("volume probe encoder"),
        });
    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("volume probe pass"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups(1, 1, 1);
    }
    scene.queue.submit([encoder.finish()]);

    let bytes = read_buffer(&scene, &output, OUTPUT_BYTES);
    let words: Vec<f32> = bytes
        .chunks_exact(4)
        .map(|word| f32::from_le_bytes(word.try_into().expect("four bytes")))
        .collect();
    // The kernel writes sample + texel(id, 0, 0) + width + height + depth.
    let centre = 35.0 / 255.0;
    let size = 6.0;
    assert!(
        (words[0] - (centre + size)).abs() < 1e-4,
        "thread 0: {words:?}"
    );
    assert!(
        (words[1] - (centre + 10.0 / 255.0 + size)).abs() < 1e-4,
        "thread 1: {words:?}"
    );
}
