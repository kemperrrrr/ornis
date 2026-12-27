//! Shared helpers for `ornis-render`'s mesh and sprite-atlas particle GPU tests. for particles that exercise `ornis-render`'s
//! `Mesh` primitives (`create_sphere`, `create_quad`) and `GpuTexturedMaterials`
//! packed sprite atlas.

use glam::Mat4;
use glam::Quat;
use glam::Vec3;
use ornis_core::Entity;
use ornis_gpu_abi::particles as abi;
use ornis_render_core::DEFERRED_HDR_FORMAT;
use ornis_render_core::MeshSlice;
use ornis_render_particles::gpu::ParticleCamera;

use crate::particles::EmitterInstance;
use crate::particles::ParticleEmitter;
use crate::particles::ParticleLayer;
use crate::particles::ParticleSettings;
use crate::particles::ParticleState;
use crate::particles::SubEmitter;
use crate::renderer::CameraUniform;

pub(super) const TARGET_SIDE: u32 = 64;
pub(super) const SPRITE_WHITE: [u8; 4] = [255, 255, 255, 255];
pub(super) const SPRITE_CLEAR: [u8; 4] = [0, 0, 0, 0];
pub(super) const TRAIL_FRAMES: u32 = 9;
pub(super) const TRAIL_DT: f32 = 0.05;

pub(super) fn camera_uniform() -> CameraUniform {
    let proj = glam::camera::rh::proj::directx::perspective(60f32.to_radians(), 1.0, 0.1, 100.0);
    let view = glam::camera::rh::view::look_at_mat4(Vec3::new(0.0, 0.0, 2.0), Vec3::ZERO, Vec3::Y);
    let vp: Mat4 = proj * view;
    CameraUniform {
        view_proj: vp.to_cols_array_2d(),
        inv_view_proj: vp.inverse().to_cols_array_2d(),
        camera_pos: [0.0, 0.0, 2.0, 1.0],
        previous_view_proj: vp.to_cols_array_2d(),
    }
}

pub(super) fn particle_camera(u: &CameraUniform) -> ParticleCamera {
    ParticleCamera::from_matrices(u.view_proj, u.inv_view_proj, u.camera_pos)
}

pub(super) fn make_2d_view(
    device: &wgpu::Device,
    label: &str,
    format: wgpu::TextureFormat,
    usage: wgpu::TextureUsages,
) -> (wgpu::Texture, wgpu::TextureView) {
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: TARGET_SIDE,
            height: TARGET_SIDE,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
    (tex, view)
}

pub(super) fn target_texture(device: &wgpu::Device) -> (wgpu::Texture, wgpu::TextureView) {
    make_2d_view(
        device,
        "particle integration target",
        DEFERRED_HDR_FORMAT,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
    )
}

pub(super) fn depth_texture(device: &wgpu::Device) -> (wgpu::Texture, wgpu::TextureView) {
    make_2d_view(
        device,
        "particle integration depth",
        wgpu::TextureFormat::Depth32Float,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
    )
}

pub(super) struct TestGpu<'a> {
    pub(super) device: &'a wgpu::Device,
    pub(super) queue: &'a wgpu::Queue,
}

#[derive(Clone, Copy)]
pub(super) struct TestTargets<'a> {
    pub(super) camera: &'a ParticleCamera,
    pub(super) depth: &'a wgpu::TextureView,
    pub(super) target: &'a wgpu::TextureView,
}

pub(super) fn submit_frame_with_mesh(
    gpu: TestGpu<'_>,
    state: &mut ParticleState,
    targets: TestTargets<'_>,
    mesh: Option<MeshSlice<'_>>,
) {
    let mut enc = gpu
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    state.record(
        gpu.device,
        gpu.queue,
        &mut enc,
        targets.camera,
        targets.depth,
        targets.target,
        1,
        ParticleLayer::Forward,
        mesh,
    );
    gpu.queue.submit(Some(enc.finish()));
}

pub(super) fn submit_frame(gpu: TestGpu<'_>, state: &mut ParticleState, targets: TestTargets<'_>) {
    submit_frame_with_mesh(gpu, state, targets, None);
}

pub(super) fn instance(emitter: ParticleEmitter) -> EmitterInstance {
    EmitterInstance::placed(Entity::new(1), emitter, Vec3::ZERO, Quat::IDENTITY)
}

pub(super) fn screen_cover() -> f32 {
    30.0f32.to_radians().tan() * 2.0
}

pub(super) fn clear_depth(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    depth: &wgpu::TextureView,
    value: f32,
) {
    let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    drop(enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("integration depth clear"),
        color_attachments: &[],
        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
            view: depth,
            depth_ops: Some(wgpu::Operations {
                load: wgpu::LoadOp::Clear(value),
                store: wgpu::StoreOp::Store,
            }),
            stencil_ops: None,
        }),
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    }));
    queue.submit(Some(enc.finish()));
}

pub(super) fn clear_target(device: &wgpu::Device, queue: &wgpu::Queue, target: &wgpu::TextureView) {
    let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    drop(enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("integration target clear"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: target,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                store: wgpu::StoreOp::Store,
            },
            depth_slice: None,
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    }));
    queue.submit(Some(enc.finish()));
}

pub(super) fn read_target(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    tex: &wgpu::Texture,
) -> Vec<u16> {
    let row_bytes = TARGET_SIDE * 8;
    let total = u64::from(row_bytes * TARGET_SIDE);
    let staging = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("integration target staging"),
        size: total,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    enc.copy_texture_to_buffer(
        tex.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &staging,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row_bytes),
                rows_per_image: Some(TARGET_SIDE),
            },
        },
        wgpu::Extent3d {
            width: TARGET_SIDE,
            height: TARGET_SIDE,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(Some(enc.finish()));
    let raw = crate::read_bytes_back(device, queue, &staging, total).expect("target readback");
    bytemuck::cast_slice::<u8, u16>(&raw).to_vec()
}

pub(super) fn half_to_f32(bits: u16) -> f32 {
    let sign = u32::from(bits >> 15) << 31;
    let exp = u32::from((bits >> 10) & 0x1f);
    let frac = u32::from(bits & 0x3ff);
    let out = match exp {
        0 if frac == 0 => sign,
        0 => {
            let mut f = frac;
            let mut e = 113u32;
            while (f & 0x400) == 0 {
                f <<= 1;
                e -= 1;
            }
            sign | (e << 23) | ((f & 0x3ff) << 13)
        }
        0x1f => sign | (0xff << 23) | (frac << 13),
        _ => sign | ((exp + 112) << 23) | (frac << 13),
    };
    f32::from_bits(out)
}

pub(super) fn target_lane(words: &[u16], x: usize, y: usize, lane: usize) -> f32 {
    half_to_f32(words[(y * TARGET_SIDE as usize + x) * 4 + lane])
}

pub(super) fn target_alpha(words: &[u16], x: usize, y: usize) -> f32 {
    target_lane(words, x, y, 3)
}

pub(super) fn lit_pixels(words: &[u16]) -> usize {
    words
        .chunks_exact(4)
        .filter(|px| half_to_f32(px[3]) > 0.0)
        .count()
}

pub(super) fn leftmost_lit(words: &[u16]) -> usize {
    let side = TARGET_SIDE as usize;
    (0..side)
        .find(|&x| (0..side).any(|y| target_alpha(words, x, y) > 0.0))
        .unwrap_or(side)
}

pub(super) fn centroid_x(words: &[u16]) -> f32 {
    let side = TARGET_SIDE as usize;
    let (sum, weight) = (0..side * side).fold((0.0f32, 0.0f32), |(s, w), idx| {
        let a = half_to_f32(words[idx * 4 + 3]);
        (s + (idx % side) as f32 * a, w + a)
    });
    if weight > 0.0 { sum / weight } else { 0.0 }
}

pub(super) fn trail_settings() -> ParticleSettings {
    ParticleSettings {
        dt: TRAIL_DT,
        gravity: Vec3::ZERO,
        ..Default::default()
    }
}

pub(super) fn dying_parent(sub: SubEmitter) -> ParticleEmitter {
    ParticleEmitter {
        spawn_rate: 0.0,
        burst: 1,
        lifetime: [0.05, 0.05],
        speed: [0.0, 0.0],
        max_particles: 16,
        seed: 5,
        sub_emitter: Some(sub),
        ..Default::default()
    }
}

pub(super) fn record_owner(words: &[f32], index: usize) -> u32 {
    words[index * abi::RECORD_WORDS as usize + abi::OWNER as usize] as u32
}

pub(super) fn read_list(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    state: &ParticleState,
) -> (Vec<f32>, u32) {
    let gpu = state.gpu().expect("gpu built");
    let capacity = gpu.capacity();
    let cb = crate::read_bytes_back(device, queue, gpu.counters(), 8).expect("counter readback");
    let counts = bytemuck::cast_slice::<u8, u32>(&cb);
    let mut words = Vec::new();
    let mut count = 0u32;
    for (parity, _) in counts.iter().enumerate().take(2) {
        let bytes = u64::from(capacity) * (abi::RECORD_WORDS as u64) * 4;
        let lb =
            crate::read_bytes_back(device, queue, gpu.list(parity), bytes).expect("list readback");
        let half = bytemuck::cast_slice::<u8, f32>(&lb);
        let n = counts[parity].min(capacity);
        let has_child = (0..n as usize)
            .any(|index| record_owner(half, index) >= crate::particles::SUB_EMITTER_OWNER_BASE);
        if has_child {
            return (half.to_vec(), n);
        }
        if parity == 0 {
            words = half.to_vec();
            count = n;
        }
    }
    (words, count)
}

mod atlas;
mod mesh;

/// One particle moving along +X, spawned on the first frame; `trail` is the
/// emitter's history length in points.
pub(super) fn trail_emitter(trail: u32) -> ParticleEmitter {
    let mut emitter = ParticleEmitter {
        spawn_rate: 0.0,
        burst: 1,
        lifetime: [10.0, 10.0],
        speed: [2.0, 2.0],
        direction: Vec3::X,
        spread_degrees: 0.0,
        size: [0.05, 0.05],
        color_start: glam::Vec4::ONE,
        color_end: glam::Vec4::ONE,
        blend: crate::particles::ParticleBlend::Alpha,
        max_particles: 16,
        seed: 5,
        ..Default::default()
    };
    emitter.trail_length = trail;
    emitter
}

/// Records one particle frame, bundling the device and the three views so
/// call sites stay short.
pub(super) fn submit_mesh_frame(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    state: &mut ParticleState,
    targets: TestTargets<'_>,
    mesh: Option<MeshSlice<'_>>,
) {
    submit_frame_with_mesh(TestGpu { device, queue }, state, targets, mesh);
}
