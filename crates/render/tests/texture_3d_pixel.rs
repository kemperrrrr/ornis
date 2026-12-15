//! GPU gate for 3D textures (#354).
//!
//! Runs the checked-in `texture_3d_generated.wgsl` probe over a non-cubic
//! `3 × 2 × 4` volume whose red channel is `1 + x + 3y + 9z`: a swapped
//! `y`/`z`, a wrong `rows_per_image` or a swapped width/depth changes the
//! values. Each invocation writes its own record - sampled centre, exact
//! texel at in-range `(x, y, z)`, then width, height and depth in separate
//! words - so a failure names which axis is wrong.
//!
//! Skips without an adapter; `ORNIS_REQUIRE_GPU=1` makes it mandatory (CI runs
//! it on lavapipe, `WGPU_BACKEND=vulkan`).

#[allow(dead_code)]
mod common;

use ornis_render::shaders::bgl_entry;
use ornis_render::shaders::bind_group_entries;
use ornis_render::shaders::texture_3d_generated::{CS_ENTRY, TEXTURE_3D, TEXTURE_3D_RESOURCES};
use ornis_render::textures::TextureUploadError;
use ornis_render::textures::VolumeSize;
use ornis_render::textures::upload_texture_3d;

/// Volume dimensions: non-cubic on purpose.
const SIZE: VolumeSize = VolumeSize {
    width: 3,
    height: 2,
    depth: 4,
};
/// Invocations of the probe (one workgroup).
const INVOCATIONS: u32 = 8;
/// Words one invocation writes (kernel `OUT_WORDS`).
const OUT_WORDS: u32 = 5;
/// Bytes of the output buffer.
const OUTPUT_BYTES: u64 = (INVOCATIONS * OUT_WORDS * 4) as u64;

/// Red channel of texel `(x, y, z)`: unique per texel, so axes cannot swap.
fn red(x: u32, y: u32, z: u32) -> u32 {
    1 + x + 3 * y + 9 * z
}

/// The volume payload, red = [`red`], green/blue zero, opaque.
fn payload() -> Vec<u8> {
    let mut data = Vec::new();
    for z in 0..SIZE.depth {
        for y in 0..SIZE.height {
            for x in 0..SIZE.width {
                data.extend_from_slice(&[red(x, y, z) as u8, 0, 0, u8::MAX]);
            }
        }
    }
    data
}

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
fn the_volume_upload_validates_its_input() {
    let Some(scene) = common::HeadlessScene::new() else {
        return;
    };
    // The invalid sizes are refused, not panicked on.
    assert!(matches!(
        upload_texture_3d(
            &scene.device,
            &scene.queue,
            VolumeSize { width: 0, ..SIZE },
            &[],
        ),
        Err(TextureUploadError::EmptyDimensions { .. })
    ));
    let limit = scene.device.limits().max_texture_dimension_3d;
    assert!(matches!(
        upload_texture_3d(
            &scene.device,
            &scene.queue,
            VolumeSize {
                depth: limit + 1,
                ..SIZE
            },
            &[],
        ),
        Err(TextureUploadError::ImageTooLarge { .. })
    ));
    assert!(matches!(
        upload_texture_3d(&scene.device, &scene.queue, SIZE, &[0; 4]),
        Err(TextureUploadError::PixelLengthMismatch { .. })
    ));
}

#[test]
fn a_3d_texture_samples_trilinearly_and_reports_its_axes() {
    let Some(scene) = common::HeadlessScene::new() else {
        return;
    };
    let data = payload();
    let volume =
        upload_texture_3d(&scene.device, &scene.queue, SIZE, &data).expect("the volume uploads");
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
    // Normalized centre sample: u=0.5 lands on texel 1 of 3, halfway between
    // rows 0/1 and between slices 1/2, so the mean of 1 + x + 3y + 9z over
    // those positions is 17.
    let centre = 17.0 / 255.0;
    for id in 0..INVOCATIONS {
        let base = (id * OUT_WORDS) as usize;
        let x = id % SIZE.width;
        let y = (id / SIZE.width) % SIZE.height;
        let z = (id / (SIZE.width * SIZE.height)) % SIZE.depth;
        assert!(
            (words[base] - centre).abs() < 1.0e-4,
            "id {id}: sampled {:?}, expected {centre}",
            words[base]
        );
        assert!(
            (words[base + 1] - red(x, y, z) as f32 / 255.0).abs() < 1.0e-6,
            "id {id}: texel {:?} at ({x}, {y}, {z})",
            words[base + 1]
        );
        assert_eq!(words[base + 2], SIZE.width as f32, "id {id}: width");
        assert_eq!(words[base + 3], SIZE.height as f32, "id {id}: height");
        assert_eq!(words[base + 4], SIZE.depth as f32, "id {id}: depth");
    }
}
