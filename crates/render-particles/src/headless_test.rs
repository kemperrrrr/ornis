//! Headless GPU step-and-readback helper for cross-crate particle collider
//! tests (`#[cfg(feature = "test-util")]`).

use glam::Mat4;
use glam::Vec3;
use ornis_gpu_abi::particles as abi;
use ornis_render_core::DEFERRED_HDR_FORMAT;

use crate::EmitterInstance;
use crate::ParticleLayer;
use crate::ParticleSettings;
use crate::ParticleState;
use crate::gpu::ParticleCamera;

const TARGET_SIDE: u32 = 64;
const CAMERA_POS: Vec3 = Vec3::new(0.0, 0.0, 2.0);
const FOV_DEGREES: f32 = 60.0;
const NEAR_PLANE: f32 = 0.1;
const FAR_PLANE: f32 = 100.0;
const WORD_BYTES: usize = std::mem::size_of::<u32>();
const PING_PONG_COUNTERS: usize = 2;
const COUNTER_READBACK_BYTES: u64 = (PING_PONG_COUNTERS * WORD_BYTES) as u64;

fn headless_camera() -> ParticleCamera {
    let projection = glam::camera::rh::proj::directx::perspective(
        FOV_DEGREES.to_radians(),
        1.0,
        NEAR_PLANE,
        FAR_PLANE,
    );
    let view = glam::camera::rh::view::look_at_mat4(CAMERA_POS, Vec3::ZERO, Vec3::Y);
    let view_proj: Mat4 = projection * view;
    ParticleCamera::from_matrices(
        view_proj.to_cols_array_2d(),
        view_proj.inverse().to_cols_array_2d(),
        [CAMERA_POS.x, CAMERA_POS.y, CAMERA_POS.z, 1.0],
    )
}

fn create_headless_views(device: &wgpu::Device) -> (wgpu::TextureView, wgpu::TextureView) {
    let extent = wgpu::Extent3d {
        width: TARGET_SIDE,
        height: TARGET_SIDE,
        depth_or_array_layers: 1,
    };
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("particle headless target"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: DEFERRED_HDR_FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let depth = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("particle headless depth"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    (
        target.create_view(&wgpu::TextureViewDescriptor::default()),
        depth.create_view(&wgpu::TextureViewDescriptor::default()),
    )
}

fn clear_depth_view(device: &wgpu::Device, queue: &wgpu::Queue, depth_view: &wgpu::TextureView) {
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("particle headless depth clear"),
    });
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("particle headless depth clear"),
        color_attachments: &[],
        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
            view: depth_view,
            depth_ops: Some(wgpu::Operations {
                load: wgpu::LoadOp::Clear(abi::DEPTH_CLEAR),
                store: wgpu::StoreOp::Store,
            }),
            stencil_ops: None,
        }),
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    queue.submit([encoder.finish()]);
}

fn decode_live_records(words: &[f32], count: u32) -> Vec<(u32, Vec3, Vec3)> {
    (0..count as usize)
        .map(|index| {
            let base = index * abi::RECORD_WORDS as usize;
            (
                words[base + abi::BIRTH as usize].to_bits(),
                Vec3::new(words[base], words[base + 1], words[base + 2]),
                Vec3::new(
                    words[base + abi::VELOCITY as usize],
                    words[base + abi::VELOCITY as usize + 1],
                    words[base + abi::VELOCITY as usize + 2],
                ),
            )
        })
        .collect()
}

impl ParticleState {
    /// Advances `frames` headless frames with an empty depth buffer and returns
    /// live particle `(birth, position, velocity)` records from the GPU list.
    ///
    /// Exposed under `test-util` so cross-crate GPU gates can verify the full
    /// physics-to-particle collider pipeline without duplicating `wgpu` surface
    /// and buffer-readback boilerplate.
    // qual:api — test-util helper consumed by `ornis-app`'s GPU collider gate.
    pub fn run_headless_frames_for_test(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        placed: &[EmitterInstance],
        settings: ParticleSettings,
        frames: u32,
    ) -> Option<Vec<(u32, Vec3, Vec3)>> {
        let camera = headless_camera();
        let (target_view, depth_view) = create_headless_views(device);
        clear_depth_view(device, queue, &depth_view);

        for _ in 0..frames {
            self.update(placed, settings);
            let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("particle headless frame"),
            });
            self.record(
                device,
                queue,
                &mut encoder,
                &camera,
                &depth_view,
                &target_view,
                1,
                ParticleLayer::Deferred,
                None,
            );
            queue.submit([encoder.finish()]);
        }

        let gpu = self.gpu()?;
        let written = self.written_list();
        let capacity = gpu.capacity();
        let counter_bytes = ornis_render_core::gpu_test::read_bytes_back(
            device,
            queue,
            gpu.counters(),
            COUNTER_READBACK_BYTES,
        )?;
        let offset = written * WORD_BYTES;
        let word: [u8; WORD_BYTES] = counter_bytes
            .get(offset..offset + WORD_BYTES)?
            .try_into()
            .ok()?;
        let count = u32::from_le_bytes(word).min(capacity);
        let list_bytes = ornis_render_core::gpu_test::read_bytes_back(
            device,
            queue,
            gpu.list(written),
            u64::from(capacity) * u64::from(abi::RECORD_WORDS) * WORD_BYTES as u64,
        )?;
        let words: &[f32] = bytemuck::cast_slice(&list_bytes);
        Some(decode_live_records(words, count))
    }
}
