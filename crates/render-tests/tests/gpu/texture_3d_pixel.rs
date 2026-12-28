//! GPU gate for 3D textures (#354).
//!
//! Runs the checked-in `texture_3d_generated.wgsl` probe over three volumes and
//! compares every word with a CPU reference:
//!
//! - `2 × 2 × 2` - the centre falls halfway between two texels on every axis,
//!   so the filtered sample is the mean of the eight corners;
//! - `3 × 3 × 3` - an odd axis puts the centre exactly on a texel;
//! - `3 × 2 × 4` - non-cubic: a swapped `y`/`z` or width/depth changes a value.
//!
//! One invocation per texel loads every depth slice exactly, so a write that
//! drops a slice or swaps `rows_per_image` fails. The probe also samples past
//! the edge, which clamp addressing maps to the edge texel.
//!
//! Skips without an adapter; `ORNIS_REQUIRE_GPU=1` makes it mandatory (CI runs
//! it on lavapipe, `WGPU_BACKEND=vulkan`).

#[allow(dead_code)]
use super::common;

use ornis_gpu_volume_probe::{
    LANE_CLAMPED, LANE_DEPTH, LANE_HEIGHT, LANE_SAMPLED, LANE_TEXEL, LANE_WIDTH, OUT_WORDS,
};
use ornis_render::shaders::bgl_entry;
use ornis_render::shaders::bind_group_entries;
use ornis_render::shaders::texture_3d_generated::{CS_ENTRY, TEXTURE_3D, TEXTURE_3D_RESOURCES};
use ornis_render::textures::TextureUploadError;
use ornis_render::textures::VolumeSize;
use ornis_render::textures::upload_texture_3d;

/// Invocations per workgroup the probe declares (`threads(8)`).
const THREADS: u32 = 8;

/// Even cube: every axis is halfway between two texels at the centre.
const CUBE: VolumeSize = VolumeSize {
    width: 2,
    height: 2,
    depth: 2,
};

/// Odd cube: the centre is exactly a texel centre.
const ODD: VolumeSize = VolumeSize {
    width: 3,
    height: 3,
    depth: 3,
};

/// Non-cubic volume: a swapped axis changes the values.
const NON_CUBIC: VolumeSize = VolumeSize {
    width: 3,
    height: 2,
    depth: 4,
};

/// The volumes the probe runs over.
const VOLUMES: [VolumeSize; 3] = [CUBE, ODD, NON_CUBIC];

/// Tolerance of a filtered sample on an 8-bit normalized format.
///
/// Adapters differ in the precision they keep while blending (Metal is exact
/// for these weights, lavapipe rounds to 8 bits), so a filtered word may sit
/// half a texel step from the CPU reference. A texel load and a dimension are
/// exact and use no tolerance.
const FILTER_TOLERANCE: f32 = 1.0 / 255.0;

/// Red channel of texel `(x, y, z)`.
///
/// Unique per axis step, so swapping any two axes changes a value; the largest
/// volume stays below `255`.
fn red(x: u32, y: u32, z: u32) -> u32 {
    1 + x + 3 * y + 9 * z
}

/// The RGBA8 payload: red = [`red`], green/blue zero, opaque.
fn payload(size: VolumeSize) -> Vec<u8> {
    let mut data = Vec::with_capacity(size.payload_bytes() as usize);
    for z in 0..size.depth {
        for y in 0..size.height {
            for x in 0..size.width {
                data.extend_from_slice(&[red(x, y, z) as u8, 0, 0, u8::MAX]);
            }
        }
    }
    data
}

/// `a` at `t = 0`, `b` at `t = 1`.
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// One axis of the CPU reference: the two texel indices around `coord` and the
/// weight of the second, clamp-to-edge.
fn axis(coord: f32, n: u32) -> (u32, u32, f32) {
    let address = coord.clamp(0.0, 1.0) * n as f32 - 0.5;
    let base = address.floor();
    let last = n as i32 - 1;
    let low = (base as i32).clamp(0, last) as u32;
    let high = (base as i32 + 1).clamp(0, last) as u32;
    (low, high, address - base)
}

/// CPU reference: trilinear filtered sample with clamp-to-edge, in `[0, 1]`.
fn sample_cpu(size: VolumeSize, u: f32, v: f32, w: f32) -> f32 {
    let (x0, x1, fx) = axis(u, size.width);
    let (y0, y1, fy) = axis(v, size.height);
    let (z0, z1, fz) = axis(w, size.depth);
    let texel = |x: u32, y: u32, z: u32| red(x, y, z) as f32 / 255.0;
    let row = |y: u32, z: u32| lerp(texel(x0, y, z), texel(x1, y, z), fx);
    let plane = |z: u32| lerp(row(y0, z), row(y1, z), fy);
    lerp(plane(z0), plane(z1), fz)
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

/// The probe's pipeline, built once and reused for every volume.
struct Probe {
    /// Layout of the probe's three resources.
    layout: wgpu::BindGroupLayout,
    /// Compute pipeline of [`CS_ENTRY`].
    pipeline: wgpu::ComputePipeline,
}

impl Probe {
    /// Builds the module, the resource layout and the pipeline.
    fn new(scene: &common::HeadlessScene) -> Self {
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
        let pipeline_layout =
            scene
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
        Self { layout, pipeline }
    }

    /// Uploads `data`, dispatches one invocation per texel and reads the
    /// written words back.
    fn run(&self, scene: &common::HeadlessScene, size: VolumeSize, data: &[u8]) -> Vec<f32> {
        let volume =
            upload_texture_3d(&scene.device, &scene.queue, size, data).expect("the volume uploads");
        let invocations = size.width * size.height * size.depth;
        let output_bytes = u64::from(invocations * OUT_WORDS * 4);
        let output = scene.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("volume probe output"),
            size: output_bytes,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let bind_group = scene.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("volume probe bind group"),
            layout: &self.layout,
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
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &bind_group, &[]);
            pass.dispatch_workgroups(invocations.div_ceil(THREADS), 1, 1);
        }
        scene.queue.submit([encoder.finish()]);
        read_buffer(scene, &output, output_bytes)
            .chunks_exact(4)
            .map(|word| f32::from_le_bytes(word.try_into().expect("four bytes")))
            .collect()
    }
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
            VolumeSize {
                width: 0,
                ..NON_CUBIC
            },
            &[],
        ),
        Err(TextureUploadError::EmptyVolume { .. })
    ));
    let limit = scene.device.limits().max_texture_dimension_3d;
    assert!(matches!(
        upload_texture_3d(
            &scene.device,
            &scene.queue,
            VolumeSize {
                depth: limit + 1,
                ..NON_CUBIC
            },
            &[],
        ),
        Err(TextureUploadError::VolumeTooLarge { .. })
    ));
    assert!(matches!(
        upload_texture_3d(&scene.device, &scene.queue, NON_CUBIC, &[0; 4]),
        Err(TextureUploadError::PixelLengthMismatch { .. })
    ));
}

#[test]
fn a_3d_texture_samples_trilinearly_and_reports_its_axes() {
    let Some(scene) = common::HeadlessScene::new() else {
        return;
    };
    let probe = Probe::new(&scene);
    for size in VOLUMES {
        let words = probe.run(&scene, size, &payload(size));
        let invocations = size.width * size.height * size.depth;
        let centre = sample_cpu(size, 0.5, 0.5, 0.5);
        let clamped = sample_cpu(size, 1.5, 1.5, 1.5);
        for id in 0..invocations {
            let base = (id * OUT_WORDS) as usize;
            let x = id % size.width;
            let y = (id / size.width) % size.height;
            let z = (id / (size.width * size.height)) % size.depth;
            let texel = red(x, y, z) as f32 / 255.0;
            assert!(
                (words[base + LANE_TEXEL as usize] - texel).abs() < 1.0e-6,
                "{size:?} id {id}: texel ({x}, {y}, {z})"
            );
            assert!(
                (words[base + LANE_SAMPLED as usize] - centre).abs() < FILTER_TOLERANCE,
                "{size:?} id {id}: centre sample {:?}, expected {centre}",
                words[base + LANE_SAMPLED as usize]
            );
            assert!(
                (words[base + LANE_CLAMPED as usize] - clamped).abs() < FILTER_TOLERANCE,
                "{size:?} id {id}: clamped sample {:?}, expected {clamped}",
                words[base + LANE_CLAMPED as usize]
            );
            assert_eq!(
                words[base + LANE_WIDTH as usize],
                size.width as f32,
                "{size:?} id {id}: width"
            );
            assert_eq!(
                words[base + LANE_HEIGHT as usize],
                size.height as f32,
                "{size:?} id {id}: height"
            );
            assert_eq!(
                words[base + LANE_DEPTH as usize],
                size.depth as f32,
                "{size:?} id {id}: depth"
            );
        }
        // Case (c): the even cube's centre is the mean of its eight corners.
        if size == CUBE {
            let mean: f32 = (0..8u32)
                .map(|i| red(i & 1, (i >> 1) & 1, (i >> 2) & 1) as f32)
                .sum::<f32>()
                / 8.0
                / 255.0;
            assert!(
                (words[LANE_SAMPLED as usize] - mean).abs() < FILTER_TOLERANCE,
                "the cube centre is the mean of the eight corners"
            );
        }
        // Case (a): an odd cube's centre lands on texel (1, 1, 1).
        if size == ODD {
            let texel = red(1, 1, 1) as f32 / 255.0;
            assert!(
                (words[LANE_SAMPLED as usize] - texel).abs() < 1.0e-4,
                "an odd axis centre is a texel centre"
            );
        }
    }
}
