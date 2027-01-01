//! GPU gate for 3D storage textures (the froxel injection contract).
//!
//! Runs the checked-in `texture_3d_store_generated.wgsl` probe: one invocation
//! per texel writes a `texture_storage_3d<rgba16float, write>` and reports the
//! written channels in a storage buffer. The volume is copied back and every
//! texel is compared with the CPU reference — the channels encode the texel
//! coordinate, so a swapped axis, a dropped slice or a mis-indexed store
//! changes a value.
//!
//! The volume carries both `STORAGE_BINDING` and `TEXTURE_BINDING`: the
//! froxel grid is written by the injection pass and sampled by the later
//! integration pass.
//!
//! Skips without an adapter; `ORNIS_REQUIRE_GPU=1` makes it mandatory (CI runs
//! it on lavapipe, `WGPU_BACKEND=vulkan`).

#[allow(dead_code)]
use super::common;

use ornis_gpu_volume_probe::{STEP, STORE_WORDS};
use ornis_render::shaders::bind_group_entries;
use ornis_render::shaders::texture_3d_store_generated::{
    CS_ENTRY, TEXTURE_3D_STORE, TEXTURE_3D_STORE_RESOURCES,
};

use super::common::probe::{Probe, read_buffer};

/// Invocations per workgroup the probe declares (`threads(8)`).
const THREADS: u32 = 8;

/// Width of the volume in texels.
///
/// The copy back to a buffer needs a 256-byte row pitch, and a row of
/// `rgba16float` texels is eight bytes: thirty-two texels make exactly 256
/// bytes.
const WIDTH: u32 = 32;

/// Height of the volume in texels.
const HEIGHT: u32 = 2;

/// Depth of the volume in texels.
const DEPTH: u32 = 2;

/// Texels of the volume.
const TEXELS: u32 = WIDTH * HEIGHT * DEPTH;

/// Bytes per `rgba16float` texel.
const TEXEL_BYTES: u32 = 8;

/// Bytes of one row of the volume.
const ROW_BYTES: u32 = WIDTH * TEXEL_BYTES;

/// Bytes of the copied volume: two slices of two rows.
const COPY_BYTES: u64 = ROW_BYTES as u64 * HEIGHT as u64 * DEPTH as u64;

/// `f32` of an `f16` half.
///
/// The probe writes values that are exact in `rgba16float` (a multiple of one
/// sixteenth), so the round trip through the half is lossless and the decoded
/// value is the written one.
fn half_to_f32(bits: u16) -> f32 {
    let sign = if bits & 0x8000 != 0 { -1.0 } else { 1.0 };
    let exponent = i32::from((bits >> 10) & 0x1f);
    let mantissa = f32::from(bits & 0x03ff);
    if exponent == 0 {
        // Subnormal: no implicit leading one.
        sign * mantissa * 2f32.powi(-24)
    } else if exponent == 31 {
        if mantissa == 0.0 {
            sign * f32::INFINITY
        } else {
            f32::NAN
        }
    } else {
        sign * (1.0 + mantissa / 1024.0) * 2f32.powi(exponent - 15)
    }
}

/// The value the probe writes into texel `(x, y, z)`.
fn expected(x: u32, y: u32, z: u32) -> [f32; 4] {
    [x as f32 * STEP, y as f32 * STEP, z as f32 * STEP, 1.0]
}

/// The volume the probe writes into, plus the buffers it reads and writes.
struct Fixture {
    /// The `rgba16float` volume with a `D3` view.
    volume: wgpu::Texture,
    /// View of the volume, bound as the storage texture.
    view: wgpu::TextureView,
    /// The three axes of the volume, read-only.
    dims: wgpu::Buffer,
    /// The written values, read-write.
    written: wgpu::Buffer,
}

impl Fixture {
    /// Creates the volume and the two buffers.
    fn new(scene: &common::HeadlessScene) -> Self {
        let volume = scene.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("storage volume"),
            size: wgpu::Extent3d {
                width: WIDTH,
                height: HEIGHT,
                depth_or_array_layers: DEPTH,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D3,
            format: wgpu::TextureFormat::Rgba16Float,
            // The froxel grid is written by the injection pass and sampled by
            // the later integration pass, so it carries both usages.
            usage: wgpu::TextureUsages::STORAGE_BINDING
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = volume.create_view(&wgpu::TextureViewDescriptor {
            label: Some("storage volume view"),
            dimension: Some(wgpu::TextureViewDimension::D3),
            ..Default::default()
        });
        let dims = scene.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("storage volume dims"),
            size: 16,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        scene.queue.write_buffer(
            &dims,
            0,
            bytemuck::cast_slice(&[WIDTH as f32, HEIGHT as f32, DEPTH as f32, 0.0]),
        );
        let written = scene.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("storage volume written"),
            size: u64::from(TEXELS) * u64::from(STORE_WORDS) * 4,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        Self {
            volume,
            view,
            dims,
            written,
        }
    }
}

#[test]
fn a_compute_pass_writes_a_3d_storage_texture() {
    let Some(scene) = common::HeadlessScene::new() else {
        return;
    };
    let probe = Probe::new(
        &scene,
        "storage volume probe",
        TEXTURE_3D_STORE,
        CS_ENTRY,
        &TEXTURE_3D_STORE_RESOURCES,
    );
    let fixture = Fixture::new(&scene);
    let bind_group = scene.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("storage volume probe bind group"),
        layout: &probe.layout,
        entries: &bind_group_entries(&TEXTURE_3D_STORE_RESOURCES, |resource| {
            match resource.name {
                "volume" => Some(wgpu::BindingResource::TextureView(&fixture.view)),
                "dims" => Some(fixture.dims.as_entire_binding()),
                "written" => Some(fixture.written.as_entire_binding()),
                _ => None,
            }
        })
        .expect("the resource table is complete"),
    });
    let readback = scene.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("storage volume copy"),
        size: COPY_BYTES,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = scene
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("storage volume probe encoder"),
        });
    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("storage volume probe pass"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&probe.pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups(TEXELS.div_ceil(THREADS), 1, 1);
    }
    encoder.copy_texture_to_buffer(
        fixture.volume.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(ROW_BYTES),
                rows_per_image: Some(HEIGHT),
            },
        },
        wgpu::Extent3d {
            width: WIDTH,
            height: HEIGHT,
            depth_or_array_layers: DEPTH,
        },
    );
    scene.queue.submit([encoder.finish()]);
    let words = read_buffer(
        &scene,
        &fixture.written,
        u64::from(TEXELS) * u64::from(STORE_WORDS) * 4,
    )
    .chunks_exact(4)
    .map(|word| f32::from_le_bytes(word.try_into().expect("four bytes")))
    .collect::<Vec<f32>>();
    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    scene
        .device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("the readback maps");
    let texels = slice.get_mapped_range().expect("the readback is mapped");

    // The buffer of written values first: it is what the kernel meant to store.
    for id in 0..TEXELS {
        let x = id % WIDTH;
        let y = (id / WIDTH) % HEIGHT;
        let z = id / (WIDTH * HEIGHT);
        let want = expected(x, y, z);
        let base = (id * STORE_WORDS) as usize;
        for (lane, value) in want.iter().enumerate() {
            assert!(
                (words[base + lane] - value).abs() < 1.0e-6,
                "texel ({x}, {y}, {z}) lane {lane}: wrote {}, expected {value}",
                words[base + lane]
            );
        }
    }

    // Then the volume itself: every texel of every slice, in copy order.
    for z in 0..DEPTH {
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let want = expected(x, y, z);
                let row = (z * HEIGHT + y) as usize;
                for (lane, value) in want.iter().enumerate() {
                    let offset =
                        (row * WIDTH as usize + x as usize) * TEXEL_BYTES as usize + lane * 2;
                    let bits = u16::from_le_bytes(
                        texels[offset..offset + 2].try_into().expect("two bytes"),
                    );
                    let got = half_to_f32(bits);
                    assert!(
                        (got - value).abs() < 1.0e-3,
                        "texel ({x}, {y}, {z}) lane {lane}: volume holds {got}, expected {value}"
                    );
                }
            }
        }
    }
}
