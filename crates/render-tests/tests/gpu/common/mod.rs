//! Shared headless-GPU harness for the render pixel-parity gates
//! (`parallel_render.rs` — S5b, `schedule_render.rs` — E1): adapter and
//! device acquisition, offscreen targets, texel readback and the
//! lit-sphere scene. One copy of the setup — the gate binaries keep
//! zero duplicated harness code (the rustqual ratchet would flag an
//! exact `DUPLICATE` pair otherwise).
//!
//! Skip contract: [`HeadlessScene::new`] returns `None` when no wgpu
//! adapter is available. [`adapter_or_skip`] prints the SKIP note, so
//! the gate stays green on machines without GPU drivers (CI provides
//! lavapipe). `ORNIS_REQUIRE_GPU` (non-empty, not `0`) panics instead of
//! skipping.

/// Scene pieces of the 320×180 culling pixel gates.
/// Shared byte-delta comparison helpers for large-world gates.
pub mod byte_deltas;
pub mod cull_scene;
/// CPU GTAO march used to check the ledge gate against `gtao_sample`.
pub mod gtao_cpu;
/// Setup shared by the translated-shader pixel-parity gates.
pub mod parity;
/// Pipeline and read-back shared by the compute-probe gates.
pub mod probe;
/// Sized (non-square) render/readback helpers for the 320×180 gates.
pub mod sized;
/// Shared world-space reconstruction for AO CPU and parity tests.
pub mod world;

use glam::{Mat4, Quat, Vec3};
use ornis_assets::scene::ShadowCast;
use ornis_render::render_backend::RenderContext;
use ornis_render::{
    InstanceData, MaterialIdx, OpenPBRMaterial, RenderFrame3D, Renderer3D, Technique,
};

/// Offscreen target edge in pixels (square).
pub const SIZE: u32 = 128;
/// Bytes per pixel of the read-back format.
pub const BPP: u32 = 4;

/// The lit-sphere scene shared by the parity gates: device pair plus a
/// renderer with one uploaded material/instance, lights and camera set.
pub struct HeadlessScene {
    /// Logical device (software adapter on CI — lavapipe).
    pub device: wgpu::Device,
    /// Upload/submit queue.
    pub queue: wgpu::Queue,
    /// Deferred renderer with pipelines and buffers.
    pub renderer: Renderer3D,
    /// Unit sphere mesh (16×12 tessellation).
    pub mesh: ornis_render::Mesh,
}

/// Adapter triple for gates that build their own targets (MSAA/ortho):
/// the process-wide shared adapter and a cached device, or `None` when the
/// host has no wgpu adapter.
pub fn request_device() -> Option<(wgpu::Adapter, wgpu::Device, wgpu::Queue)> {
    request_device_with(wgpu::Features::empty())
}

/// Like [`request_device`], requesting `features` intersected with what the
/// adapter actually offers. A host without those features still returns a
/// device; the caller checks `device.features()`.
///
/// Every binary gets one cached instance/adapter and a serialized device
/// creation from `ornis_render::gpu_test`, so parallel GPU gates in one
/// binary never race the Vulkan loader (#527); `WGPU_BACKEND` is honoured
/// there.
#[allow(dead_code)]
pub fn request_device_with(
    features: wgpu::Features,
) -> Option<(wgpu::Adapter, wgpu::Device, wgpu::Queue)> {
    let adapter = ornis_render::gpu_test::adapter().ok()?.clone();
    let (device, queue) = ornis_render::gpu_test::device(features, false).ok()?;
    Some((adapter, device, queue))
}

/// Adapter triple, or `None` when the gate should skip.
///
/// `ORNIS_REQUIRE_GPU` (non-empty, not `0`; the CI `test` shard sets
/// `1`) panics instead of skipping: a missing adapter must not turn a GPU
/// gate into a pass. An explicit `ORNIS_REQUIRE_GPU=0` keeps the skip.
pub fn adapter_or_skip() -> Option<(wgpu::Adapter, wgpu::Device, wgpu::Queue)> {
    finish_adapter(request_device())
}

/// [`adapter_or_skip`] for a device that asks for `features` (intersected
/// with the adapter). The skip contract is unchanged. Not every gate asks
/// for extra features, so this entry point is intentionally unused in most
/// binaries that share the harness.
#[allow(dead_code)]
pub fn adapter_or_skip_with(
    features: wgpu::Features,
) -> Option<(wgpu::Adapter, wgpu::Device, wgpu::Queue)> {
    finish_adapter(request_device_with(features))
}

fn finish_adapter(
    found: Option<(wgpu::Adapter, wgpu::Device, wgpu::Queue)>,
) -> Option<(wgpu::Adapter, wgpu::Device, wgpu::Queue)> {
    let require_gpu = ornis_render::gpu_required();
    match found {
        Some(device) => Some(device),
        None if require_gpu => {
            panic!("ORNIS_REQUIRE_GPU is set but no wgpu adapter is available");
        }
        None => {
            eprintln!("SKIP: no wgpu adapter (CI runs this on lavapipe)");
            None
        }
    }
}

fn surface_config() -> wgpu::SurfaceConfiguration {
    wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format: wgpu::TextureFormat::Rgba8Unorm,
        width: SIZE,
        height: SIZE,
        present_mode: wgpu::PresentMode::AutoNoVsync,
        alpha_mode: wgpu::CompositeAlphaMode::Auto,
        view_formats: vec![],
        desired_maximum_frame_latency: 2,
        color_space: wgpu::SurfaceColorSpace::Auto,
    }
}

impl HeadlessScene {
    /// Creates the scene, or `None` when no adapter exists (skip).
    pub fn new() -> Option<Self> {
        let (_, device, queue) = adapter_or_skip()?;
        Some(Self::from_parts(device, queue))
    }

    /// Like [`new`](Self::new), asking the device for `features` (intersected
    /// with the adapter). Callers that need timestamps check
    /// `device.features()` afterwards — a miss is still a usable scene.
    /// Unused in gates that stay on the default device.
    #[allow(dead_code)]
    pub fn with_features(features: wgpu::Features) -> Option<Self> {
        let (_, device, queue) = adapter_or_skip_with(features)?;
        Some(Self::from_parts(device, queue))
    }

    /// Like [`new`](Self::new), asking the device for `sample_count` MSAA.
    ///
    /// Returns `None` when the adapter cannot provide it, so gates skip
    /// instead of failing on a driver without 4x support.
    #[allow(dead_code)]
    pub fn with_samples(sample_count: u32) -> Option<Self> {
        let (adapter, device, queue) = adapter_or_skip()?;
        if ornis_render::negotiate_sample_count(&adapter, sample_count) != sample_count {
            eprintln!("SKIP: adapter does not support {sample_count}x MSAA");
            return None;
        }
        Some(Self::from_parts_with_samples(device, queue, sample_count))
    }

    fn from_parts(device: wgpu::Device, queue: wgpu::Queue) -> Self {
        Self::from_parts_with_samples(device, queue, 1)
    }

    fn from_parts_with_samples(
        device: wgpu::Device,
        queue: wgpu::Queue,
        sample_count: u32,
    ) -> Self {
        let renderer = Renderer3D::new(&device, &surface_config(), sample_count);
        let mesh = ornis_render::create_sphere(&device, 1.0, 16, 12);

        let material = {
            let mut mat = OpenPBRMaterial::dielectric();
            mat.base.color_rgb([0.8, 0.4, 0.2]);
            mat.specular.roughness(0.5);
            mat
        };
        renderer.upload_materials(&device, &queue, &[material]);
        let model = Mat4::from_scale_rotation_translation(Vec3::ONE, Quat::IDENTITY, Vec3::ZERO);
        let instance = InstanceData {
            model_matrix: model,
            normal_matrix: model.inverse().transpose(),
            material_index: MaterialIdx::from_raw(0),
        };
        renderer.upload_instances(&device, &queue, &[instance]);
        renderer.set_lights(
            &queue,
            [0.1, 0.1, 0.1],
            &[ornis_assets::scene::LightDesc::Directional {
                direction: ornis_core::units::UnitVec3::normalize(glam::Vec3::new(0.3, -1.0, 0.5))
                    .expect("non-zero direction"),
                intensity: 1.0,
                color: [1.0, 1.0, 1.0],
                shadow: ShadowCast::Disabled,
            }],
        );

        let view =
            glam::camera::rh::view::look_at_mat4(Vec3::new(0.0, 0.0, 3.0), Vec3::ZERO, Vec3::Y);
        let proj = glam::camera::rh::proj::directx::perspective(60f32.to_radians(), 1.0, 0.1, 10.0);
        let view_proj = proj * view;
        renderer.set_camera(&queue, &view_proj.to_cols_array_2d(), [0.0, 0.0, 3.0]);

        Self {
            device,
            queue,
            renderer,
            mesh,
        }
    }
}

/// Runs `gate` with a headless scene, or returns when no adapter exists.
/// The skip note is printed by [`adapter_or_skip`].
pub fn with_headless_scene<F>(gate: F)
where
    F: FnOnce(&HeadlessScene),
{
    if let Some(scene) = HeadlessScene::new() {
        gate(&scene);
    }
}

/// The sequential graph path over the shared scene — the reference
/// rendering every gate compares its variant against.
pub fn sequential_reference_pixels(scene: &HeadlessScene) -> Vec<u8> {
    render_frame_pixels(scene, |plan, context| {
        plan.render(context, &scene.renderer, &scene.mesh, 1);
    })
}

/// Fresh offscreen render target (`COPY_SRC` for readback).
pub fn target(device: &wgpu::Device, label: &str) -> (wgpu::Texture, wgpu::TextureView) {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    (texture, view)
}

/// Renders one Hybrid+bloom frame into a fresh target: builds the plan,
/// hands it to `drive` (the gate-specific recording call), submits and
/// reads the pixels back. The gates differ only in the closure.
pub fn render_frame_pixels<F>(scene: &HeadlessScene, drive: F) -> Vec<u8>
where
    F: FnOnce(&mut RenderFrame3D, RenderContext<'_>),
{
    let device = &scene.device;
    let queue = &scene.queue;
    let (texture, view) = target(device, "pixel-parity target");
    let mut plan = RenderFrame3D::new_with(
        wgpu::TextureFormat::Rgba8Unorm,
        (SIZE, SIZE),
        Technique::Hybrid,
        ornis_render::Bloom::On,
    );
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("pixel-parity encoder"),
    });
    drive(
        &mut plan,
        RenderContext {
            device,
            queue,
            encoder: &mut encoder,
            target: &view,
        },
    );
    queue.submit(std::iter::once(encoder.finish()));
    read_back(device, queue, &texture)
}

/// Reads a `COPY_SRC` texture back to CPU bytes (blocking).
pub fn read_back(device: &wgpu::Device, queue: &wgpu::Queue, texture: &wgpu::Texture) -> Vec<u8> {
    read_back_with_bpp(device, queue, texture, BPP)
}

/// Reads a `COPY_SRC` texture of `bytes_per_pixel` bytes per pixel back to
/// CPU bytes (blocking).
pub fn read_back_with_bpp(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
    bytes_per_pixel: u32,
) -> Vec<u8> {
    let padded = SIZE * bytes_per_pixel;
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("pixel-parity readback buffer"),
        size: (padded * SIZE) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("pixel-parity readback encoder"),
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: Some(SIZE),
            },
        },
        wgpu::Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(std::iter::once(encoder.finish()));
    parity::map_readback(device, &buffer)
}
