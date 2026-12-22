//! Shared GPU-test helpers for the renderer split: NDC math, WGSL validation, adapter acquisition, and light probes.
use super::*;

pub(super) fn clip_of(vp: [[f32; 4]; 4], p: [f32; 3]) -> glam::Vec4 {
    glam::Mat4::from_cols_array_2d(&vp) * glam::Vec4::new(p[0], p[1], p[2], 1.0)
}

pub(super) fn ndc_of(vp: [[f32; 4]; 4], p: [f32; 3]) -> [f32; 3] {
    let c = clip_of(vp, p);
    [c.x / c.w, c.y / c.w, c.z / c.w]
}

pub(super) fn assert_valid_wgsl(name: &str, source: &str) {
    let module =
        naga::front::wgsl::parse_str(source).unwrap_or_else(|e| panic!("{name} must parse: {e}"));
    let mut validator = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    );
    validator
        .validate(&module)
        .unwrap_or_else(|e| panic!("{name} must validate: {e}"));
}

pub(super) fn dir_probe(direction: [f32; 3], shadow: ornis_assets::scene::ShadowCast) -> LightDesc {
    LightDesc::Directional {
        direction: ornis_core::units::UnitVec3::normalize(glam::Vec3::from_array(direction))
            .expect("non-zero direction"),
        intensity: 1.0,
        color: [1.0, 1.0, 1.0],
        shadow,
    }
}

/// Adapter handle, or `None` on headless CI without a GPU.
///
/// Thin wrapper over [`crate::try_headless_device`], which holds the one
/// bootstrap every GPU-gated test and bench shares (and the
/// [`crate::gpu_required`] panic-instead-of-skip contract). The shared
/// bootstrap logs the skip itself, so no caller can skip silently.
pub(super) fn try_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    crate::try_headless_device()
}

/// Dispatches a staged [`Culler`](crate::gpu_culling::Culler) into a
/// submitted encoder (the production frame records the dispatch into
/// its own encoder instead).
pub(super) fn dispatch_culler(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    culler: &crate::gpu_culling::Culler,
) {
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("test culler dispatch"),
    });
    culler.record_compact(&mut encoder);
    queue.submit([encoder.finish()]);
}

/// Offscreen `Rgba8UnormSrgb` render target shared by the headless
/// frame gates (single-sample, readable back).
pub(super) fn offscreen_target(
    device: &wgpu::Device,
    width: u32,
    height: u32,
) -> (wgpu::Texture, wgpu::TextureView) {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("test offscreen target"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    (texture, view)
}

/// Reads an `Rgba8UnormSrgb` target back to tightly-packed rows.
pub(super) fn readback_rgba8(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    target: &wgpu::Texture,
    width: u32,
    height: u32,
) -> Vec<u8> {
    readback_texture(device, queue, target, (width, height), 4)
}

/// Reads a `COPY_SRC` target back to tightly-packed rows of
/// `bytes_per_texel`-byte texels (4 for `Rgba8Unorm*`, 8 for `Rgba16Float`).
///
/// Shared by every GPU gate that needs CPU pixels, so the copy/map/poll
/// boilerplate exists once in the crate.
pub(crate) fn readback_texture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    target: &wgpu::Texture,
    (width, height): (u32, u32),
    bytes_per_texel: u32,
) -> Vec<u8> {
    const PAD_ROW: u32 = 256;
    let unpadded = width * bytes_per_texel;
    let padded = unpadded.div_ceil(PAD_ROW) * PAD_ROW;
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("test readback"),
        size: u64::from(padded * height),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("test readback copy"),
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: target,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: None,
            },
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    queue.submit([encoder.finish()]);
    let slice = buffer.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = tx.send(result);
    });
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    rx.recv()
        .expect("readback callback")
        .expect("readback maps");
    let view = slice.get_mapped_range().expect("mapped range");
    let mut pixels = Vec::with_capacity((unpadded * height) as usize);
    for row in 0..height {
        let start = (row * padded) as usize;
        pixels.extend_from_slice(&view[start..start + unpadded as usize]);
    }
    drop(view);
    buffer.unmap();
    pixels
}
