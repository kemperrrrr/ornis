// qual:allow(srp, file_length=2036) reason: "one device test module: the shared bootstrap plus one test per parity aspect (list, field, sort, 4x depth, soft fade, collision, empty no-op, sprite texture, mesh style and its style gate)"
//! Device tests of the particle simulation and draw.
//!
//! Each test takes the shared headless bootstrap: without an adapter it
//! skips (logged), and with `ORNIS_REQUIRE_GPU` a missing adapter panics, so
//! the gate can never pass silently.

use glam::Mat4;
use glam::Quat;
use glam::Vec3;
use glam::Vec4;
use ornis_core::Entity;
use ornis_gpu_abi::particles as abi;

use super::EmitterInstance;
use super::FlipbookMode;
use super::ParticleCollider;
use super::ParticleColliders;
use super::ParticleCollision;
use super::ParticleEmitter;
use super::ParticleField;
use super::ParticleFlipbook;
use super::ParticleSettings;
use super::ParticleState;
use super::ParticleStyle;
use crate::particles::ParticleLayer;
use crate::particles::gpu::ParticleCamera;
use crate::particles::reference;
use crate::particles::reference::simulate;
use crate::particles::reference::simulate_with_colliders;
use crate::renderer::CameraUniform;

/// A 60° DirectX perspective camera at `(0, 0, 2)` looking at the origin.
fn camera_uniform() -> CameraUniform {
    let projection =
        glam::camera::rh::proj::directx::perspective(60f32.to_radians(), 1.0, 0.1, 100.0);
    let view = glam::camera::rh::view::look_at_mat4(Vec3::new(0.0, 0.0, 2.0), Vec3::ZERO, Vec3::Y);
    let view_proj: Mat4 = projection * view;
    CameraUniform {
        view_proj: view_proj.to_cols_array_2d(),
        inv_view_proj: view_proj.inverse().to_cols_array_2d(),
        camera_pos: [0.0, 0.0, 2.0, 1.0],
        previous_view_proj: view_proj.to_cols_array_2d(),
    }
}

/// A 64×64 texture and its default view.
fn texture(
    device: &wgpu::Device,
    label: &str,
    format: wgpu::TextureFormat,
    usage: wgpu::TextureUsages,
) -> (wgpu::Texture, wgpu::TextureView) {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: 64,
            height: 64,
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
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    (texture, view)
}

/// The forward HDR stand-in: the particle pass loads and blends into it.
fn target_texture(device: &wgpu::Device) -> (wgpu::Texture, wgpu::TextureView) {
    texture(
        device,
        "particle target",
        crate::renderer::DEFERRED_HDR_FORMAT,
        wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_SRC
            | wgpu::TextureUsages::COPY_DST,
    )
}

/// Single-sample hardware depth the fragment reads.
fn depth_texture(device: &wgpu::Device) -> (wgpu::Texture, wgpu::TextureView) {
    texture(
        device,
        "particle depth",
        wgpu::TextureFormat::Depth32Float,
        wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_DST,
    )
}

/// Records one frame of `state` and submits it.
// qual:allow(srp, max_parameters=6) reason: "one argument per frame input: device, queue, state and the three views"
fn submit_frame(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    state: &mut ParticleState,
    camera: &ParticleCamera,
    depth: &wgpu::TextureView,
    target: &wgpu::TextureView,
) {
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("particle test frame"),
    });
    state.record(
        device,
        queue,
        &mut encoder,
        camera,
        depth,
        target,
        1,
        ParticleLayer::Deferred,
        None,
    );
    queue.submit([encoder.finish()]);
}

/// Runs `frames` frames of `placed` with `settings` and returns the live list
/// readback and its clamped count.
// qual:allow(srp, max_parameters=9) reason: "one argument per frame input, the same set run_frames takes"
#[allow(clippy::too_many_arguments)]
fn run_and_read(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    state: &mut ParticleState,
    camera: &ParticleCamera,
    depth: &wgpu::TextureView,
    target: &wgpu::TextureView,
    placed: &EmitterInstance,
    settings: ParticleSettings,
    frames: u32,
) -> (Vec<f32>, u32) {
    run_frames(
        device, queue, state, camera, depth, target, placed, settings, frames,
    );
    read_list(device, queue, state)
}

/// One emitter placed at the origin without rotation.
fn instance(emitter: ParticleEmitter) -> EmitterInstance {
    EmitterInstance::placed(Entity::new(1), emitter, Vec3::ZERO, Quat::IDENTITY)
}

/// Raw depth the collision tests clear the buffer to.
const COLLISION_DEPTH: f32 = 0.9;

/// Distance of the camera of [`camera_uniform`] from the origin.
const CAMERA_DISTANCE: f32 = 2.0;

/// Half the vertical field of view of [`camera_uniform`], in degrees.
const HALF_FOV_DEGREES: f32 = 30.0;

/// Edge of the test sprite in texels.
const SPRITE_SIZE: u32 = 2;

/// Frames the collision parity runs before comparing.
const COLLISION_FRAMES: u32 = 20;

/// Bytes per RGBA8 texel.
const TEXEL_BYTES: u32 = 4;

/// A sprite texel that lets the particle through.
const SPRITE_WHITE: [u8; TEXEL_BYTES as usize] = [u8::MAX; TEXEL_BYTES as usize];

/// A sprite texel that hides the particle.
const SPRITE_CLEAR: [u8; TEXEL_BYTES as usize] = [0; TEXEL_BYTES as usize];

/// Billboard half extent that covers the 64×64 target exactly: the camera
/// sits [`CAMERA_DISTANCE`] from the quad.
fn screen_cover() -> f32 {
    HALF_FOV_DEGREES.to_radians().tan() * CAMERA_DISTANCE
}

/// Clears `depth` to `value` (a render pass is the only clear path of a
/// borrowed texture view).
fn clear_depth(device: &wgpu::Device, queue: &wgpu::Queue, depth: &wgpu::TextureView, value: f32) {
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("particle depth clear"),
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
    });
    queue.submit([encoder.finish()]);
}

/// Clears `target` to transparent black.
fn clear_target(device: &wgpu::Device, queue: &wgpu::Queue, target: &wgpu::TextureView) {
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("particle target clear"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: target,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    queue.submit([encoder.finish()]);
}

/// Grid side of the flipbook test atlas (2×2 cells).
const ATLAS_GRID: u32 = 2;
/// Side of one atlas cell in texels.
const ATLAS_CELL: u32 = 2;
/// Edge of the flipbook test atlas in texels.
const ATLAS_SIZE: u32 = ATLAS_GRID * ATLAS_CELL;
/// Target pixel probed by the flipbook test: inside cell 0 and the radial disc.
const ATLAS_PROBE: usize = 12;

/// A 2×2 flipbook atlas of 2×2-texel cells, row-major: cell 0 transparent,
/// cell 1 white, cell 2 red, cell 3 green.
fn flipbook_atlas(device: &wgpu::Device, queue: &wgpu::Queue) -> wgpu::TextureView {
    let extent = wgpu::Extent3d {
        width: ATLAS_SIZE,
        height: ATLAS_SIZE,
        depth_or_array_layers: 1,
    };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("particle flipbook atlas"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let mut texels = vec![0u8; (ATLAS_SIZE * ATLAS_SIZE * TEXEL_BYTES) as usize];
    for y in 0..ATLAS_SIZE {
        for x in 0..ATLAS_SIZE {
            let cell = (y / ATLAS_CELL) * ATLAS_GRID + x / ATLAS_CELL;
            let color = match cell {
                1 => SPRITE_WHITE,
                2 => [u8::MAX, 0, 0, u8::MAX],
                3 => [0, u8::MAX, 0, u8::MAX],
                _ => SPRITE_CLEAR,
            };
            let base = ((y * ATLAS_SIZE + x) * TEXEL_BYTES) as usize;
            texels[base..base + TEXEL_BYTES as usize].copy_from_slice(&color);
        }
    }
    queue.write_texture(
        texture.as_image_copy(),
        &texels,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(ATLAS_SIZE * TEXEL_BYTES),
            rows_per_image: Some(ATLAS_SIZE),
        },
        extent,
    );
    texture.create_view(&wgpu::TextureViewDescriptor::default())
}

/// A 2×2 RGBA8 sprite: the left texels are transparent black, the right ones
/// opaque white.
fn sprite_texture(device: &wgpu::Device, queue: &wgpu::Queue) -> wgpu::TextureView {
    let extent = wgpu::Extent3d {
        width: SPRITE_SIZE,
        height: SPRITE_SIZE,
        depth_or_array_layers: 1,
    };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("particle sprite"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let texels = [SPRITE_CLEAR, SPRITE_WHITE, SPRITE_CLEAR, SPRITE_WHITE].concat();
    queue.write_texture(
        texture.as_image_copy(),
        &texels,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(SPRITE_SIZE * TEXEL_BYTES),
            rows_per_image: Some(SPRITE_SIZE),
        },
        extent,
    );
    texture.create_view(&wgpu::TextureViewDescriptor::default())
}

/// Side of the read target in texels (see [`read_target`]).
const TARGET_SIDE: usize = 64;

/// Lane `lane` of pixel `(x, y)` in a target readback.
fn target_lane(words: &[u16], x: usize, y: usize, lane: usize) -> f32 {
    half_to_f32(words[(y * TARGET_SIDE + x) * 4 + lane])
}

/// Alpha word of pixel `(x, y)` in a target readback.
fn target_alpha(words: &[u16], x: usize, y: usize) -> f32 {
    target_lane(words, x, y, 3)
}

/// One frame of a static emitter whose billboard exactly covers the target,
/// drawn in `style`, with `sprite` bound when given; returns the target
/// readback.
fn draw_covering_frame(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    style: ParticleStyle,
    sprite: Option<(wgpu::TextureView, wgpu::Sampler)>,
) -> Vec<u16> {
    let (target, target_view) = target_texture(device);
    let (_depth, depth_view) = depth_texture(device);
    let camera = ParticleCamera::from_uniform(&camera_uniform());
    clear_target(device, queue, &target_view);
    clear_depth(device, queue, &depth_view, abi::DEPTH_CLEAR);
    let emitter = ParticleEmitter {
        spawn_rate: 1000.0,
        lifetime: [10.0, 10.0],
        speed: [0.0, 0.0],
        size: [screen_cover(), screen_cover()],
        color_start: Vec4::ONE,
        color_end: Vec4::ONE,
        blend: super::ParticleBlend::Alpha,
        style,
        max_particles: 16,
        seed: 5,
        ..Default::default()
    };
    let placed = instance(emitter);
    let settings = ParticleSettings {
        dt: 1.0 / 60.0,
        gravity: Vec3::ZERO,
        ..Default::default()
    };
    let mut state = ParticleState::default();
    state.update(std::slice::from_ref(&placed), settings);
    if let Some((texture, sampler)) = sprite {
        state.set_texture(Some(texture), Some(sampler));
    }
    submit_frame(
        device,
        queue,
        &mut state,
        &camera,
        &depth_view,
        &target_view,
    );
    read_target(device, queue, &target)
}

/// View depth of the surface a raw depth of `raw` stands for, at the centre
/// pixel.
fn surface_depth(uniform: &CameraUniform, raw: f32) -> f32 {
    let camera = ParticleCamera::from_uniform(uniform);
    let inverse = Mat4::from_cols_array_2d(&uniform.inv_view_proj);
    let world = inverse.project_point3(Vec3::new(0.0, 0.0, raw));
    (world - camera.position).dot(camera.forward)
}

/// Raw hardware depth of the plane at `view_depth` along the forward axis.
fn raw_for_depth(uniform: &CameraUniform, view_depth: f32) -> f32 {
    let camera = ParticleCamera::from_uniform(uniform);
    let point = camera.position + camera.forward * view_depth;
    let clip = Mat4::from_cols_array_2d(&uniform.view_proj) * point.extend(1.0);
    clip.z / clip.w
}

/// The live records of a list readback as `(birth, position, velocity)`.
fn live_records(words: &[f32], count: u32) -> Vec<(u32, Vec3, Vec3)> {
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

/// The live records of the last recording: the raw list words and the
/// clamped live count.
fn read_list(device: &wgpu::Device, queue: &wgpu::Queue, state: &ParticleState) -> (Vec<f32>, u32) {
    let gpu = state.gpu().expect("particle gpu resources");
    let written = state.written_list();
    let capacity = gpu.capacity();
    let counter_bytes =
        crate::read_bytes_back(device, queue, gpu.counters(), 8).expect("counter readback");
    let count_word = &counter_bytes[written * 4..written * 4 + 4];
    let count = u32::from_le_bytes(count_word.try_into().expect("one word")).min(capacity);
    let list_bytes = crate::read_bytes_back(
        device,
        queue,
        gpu.list(written),
        capacity as u64 * abi::RECORD_WORDS as u64 * 4,
    )
    .expect("list readback");
    let words: &[f32] = bytemuck::cast_slice(&list_bytes);
    (words.to_vec(), count)
}

/// Runs `frames` frames of `placed` with `settings` and submits each one.
// qual:allow(srp, max_parameters=9) reason: "one argument per frame input: device, queue, state, camera, depth, target, emitter, settings and the frame count"
#[allow(clippy::too_many_arguments)]
fn run_frames(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    state: &mut ParticleState,
    camera: &ParticleCamera,
    depth: &wgpu::TextureView,
    target: &wgpu::TextureView,
    placed: &EmitterInstance,
    settings: ParticleSettings,
    frames: u32,
) {
    for _ in 0..frames {
        state.update(std::slice::from_ref(placed), settings);
        submit_frame(device, queue, state, camera, depth, target);
    }
}

#[test]
fn unrecorded_generations_keep_the_list_parity() {
    // The ping-pong advances once per *recorded* generation: two updates with
    // no recording in between must leave the read half where it was, or the
    // next recorded frame would overwrite the live list.
    let placed = instance(ParticleEmitter::default());
    let mut state = ParticleState::default();
    let initial = state.written_list();
    state.update(std::slice::from_ref(&placed), ParticleSettings::default());
    state.update(std::slice::from_ref(&placed), ParticleSettings::default());
    assert_eq!(state.written_list(), initial);
}

#[test]
fn gpu_capacity_change_migrates_the_live_list() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let camera = ParticleCamera::from_uniform(&camera_uniform());
    let (_target, target_view) = target_texture(&device);
    let (_depth, depth_view) = depth_texture(&device);
    let emitter = ParticleEmitter {
        spawn_rate: 0.0,
        burst: 10,
        lifetime: [10.0, 10.0],
        speed: [0.0, 0.0],
        max_particles: 64,
        seed: 3,
        ..Default::default()
    };
    let settings = ParticleSettings {
        dt: 1.0 / 60.0,
        gravity: Vec3::ZERO,
        ..Default::default()
    };
    let mut state = ParticleState::default();
    state.update(std::slice::from_ref(&instance(emitter.clone())), settings);
    submit_frame(
        &device,
        &queue,
        &mut state,
        &camera,
        &depth_view,
        &target_view,
    );
    let (_, before) = read_list(&device, &queue, &state);
    assert_eq!(before, 10, "the burst filled part of the list");
    // Growing the limit rebuilds the GPU resources; the live records must
    // migrate into the new buffers instead of restarting empty.
    let grown = ParticleEmitter {
        max_particles: 128,
        ..emitter
    };
    state.update(std::slice::from_ref(&instance(grown)), settings);
    submit_frame(
        &device,
        &queue,
        &mut state,
        &camera,
        &depth_view,
        &target_view,
    );
    assert_eq!(
        state.gpu().expect("particle gpu resources").capacity(),
        128,
        "the new limit rebuilt the list"
    );
    let (words, count) = read_list(&device, &queue, &state);
    assert_eq!(count, 10, "all migrated particles are still alive");
    let mut births: Vec<u32> = (0..count as usize)
        .map(|index| words[index * abi::RECORD_WORDS as usize + abi::BIRTH as usize].to_bits())
        .collect();
    births.sort_unstable();
    assert_eq!(births, (0..10).collect::<Vec<u32>>(), "birth ids preserved");
}

#[test]
// qual:allow(complexity, max_function_lines=130) reason: "one parity test: the frame loop, the record decode and the per-lane comparison"
fn gpu_parity_particles_match_the_cpu_reference() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let emitter = ParticleEmitter {
        spawn_rate: 60.0,
        lifetime: [5.0, 5.0],
        speed: [0.5, 0.5],
        size: [0.1, 0.1],
        max_particles: 256,
        seed: 11,
        ..Default::default()
    };
    let placed = instance(emitter);
    let settings = ParticleSettings {
        dt: 1.0 / 60.0,
        gravity: Vec3::new(0.0, -1.0, 0.0),
        ..Default::default()
    };
    let camera = ParticleCamera::from_uniform(&camera_uniform());
    let (_target, target_view) = target_texture(&device);
    let (_depth, depth_view) = depth_texture(&device);
    // qual:allow(dry, fragment) reason: "the frame loop and the readback form one linear sequence of GPU calls"
    let frames = 8;
    let mut state = ParticleState::default();
    for _ in 0..frames {
        state.update(std::slice::from_ref(&placed), settings);
        submit_frame(
            &device,
            &queue,
            &mut state,
            &camera,
            &depth_view,
            &target_view,
        );
    }
    let gpu = state.gpu().expect("particle gpu resources");
    let written = state.written_list();
    // qual:allow(dry, fragment) reason: "the frame loop and the readback form one linear sequence of GPU calls"
    let capacity = gpu.capacity();
    let counter_bytes =
        crate::read_bytes_back(&device, &queue, gpu.counters(), 8).expect("counter readback");
    let count_word = &counter_bytes[written * 4..written * 4 + 4];
    let count = u32::from_le_bytes(count_word.try_into().expect("one word"));
    let count = count.min(capacity);
    let list_bytes = crate::read_bytes_back(
        &device,
        &queue,
        gpu.list(written),
        capacity as u64 * abi::RECORD_WORDS as u64 * 4,
    )
    .expect("list readback");
    let words: &[f32] = bytemuck::cast_slice(&list_bytes);
    // (birth, position, size at the age fraction, colour at the age fraction):
    // the size/colour curves are evaluated from the record's own endpoints,
    // exactly as the draw stage does.
    let mut records: Vec<(u32, Vec3, f32, Vec4)> = (0..count as usize)
        .map(|index| {
            let base = index * abi::RECORD_WORDS as usize;
            let record = &words[base..base + abi::RECORD_WORDS as usize];
            let age = record[abi::AGE as usize];
            let lifetime = record[abi::LIFETIME as usize];
            let fraction = if lifetime > 0.0 {
                (age / lifetime).clamp(0.0, 1.0)
            } else {
                1.0
            };
            let lerp = |start: f32, end: f32| start + (end - start) * fraction;
            let size_start = record[abi::SIZE_START as usize];
            let size_end = record[abi::SIZE_END as usize];
            let color = |lane: usize| {
                lerp(
                    record[abi::COLOR_START as usize + lane],
                    record[abi::COLOR_END as usize + lane],
                )
            };
            (
                record[abi::BIRTH as usize].to_bits(),
                Vec3::new(record[0], record[1], record[2]),
                lerp(size_start, size_end),
                Vec4::new(color(0), color(1), color(2), color(3)),
            )
        })
        .collect();
    records.sort_by_key(|record| record.0);
    let mut expected = simulate(
        &placed.emitter,
        placed.origin,
        placed.direction,
        settings,
        camera.position,
        camera.forward,
        capacity,
        frames,
    );
    expected.sort_by_key(|particle| particle.birth);
    assert_eq!(records.len(), expected.len(), "live count matches");
    assert!(!expected.is_empty(), "the emitter spawned");
    for (record, particle) in records.iter().zip(expected.iter()) {
        assert_eq!(record.0, particle.birth, "same birth ids after sorting");
        for lane in 0..3 {
            let drift = (record.1[lane] - particle.position[lane]).abs();
            assert!(
                drift < 2.0e-3,
                "lane {lane} of birth {} drifted by {drift}",
                record.0
            );
        }
        assert!(
            (record.2 - particle.size()).abs() < 2.0e-3,
            "size of birth {} drifted: {} vs {}",
            record.0,
            record.2,
            particle.size()
        );
        let color = particle.color();
        for lane in 0..4 {
            let drift = (record.3[lane] - color[lane]).abs();
            assert!(
                drift < 2.0e-3,
                "colour lane {lane} of birth {} drifted by {drift}",
                record.0
            );
        }
    }
}

#[test]
fn gpu_parity_particles_follow_an_attractor() {
    // qual:allow(dry, fragment) reason: "the parity harness repeats the neighbouring test's frame loop; extracting it would hide the linear GPU sequence"
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let emitter = ParticleEmitter {
        spawn_rate: 60.0,
        lifetime: [5.0, 5.0],
        speed: [0.5, 0.5],
        size: [0.1, 0.1],
        max_particles: 256,
        seed: 11,
        ..Default::default()
    };
    let placed = instance(emitter);
    let settings = ParticleSettings {
        dt: 1.0 / 60.0,
        gravity: Vec3::ZERO,
        field: ParticleField::Attractor {
            center: Vec3::new(0.5, 1.0, -0.5),
            strength: 3.0,
            radius: 2.0,
        },
        ..Default::default()
    };
    let camera = ParticleCamera::from_uniform(&camera_uniform());
    let (_target, target_view) = target_texture(&device);
    let (_depth, depth_view) = depth_texture(&device);
    let frames = 8;
    let mut state = ParticleState::default();
    run_frames(
        &device,
        &queue,
        &mut state,
        &camera,
        &depth_view,
        &target_view,
        &placed,
        settings,
        frames,
    );
    let capacity = state.gpu().expect("particle gpu resources").capacity();
    let (words, count) = read_list(&device, &queue, &state);
    let mut records: Vec<(u32, Vec3)> = (0..count as usize)
        .map(|index| {
            let base = index * abi::RECORD_WORDS as usize;
            (
                words[base + abi::BIRTH as usize].to_bits(),
                Vec3::new(words[base], words[base + 1], words[base + 2]),
            )
        })
        .collect();
    // qual:allow(dry, fragment) reason: "the readback decode repeats the neighbouring parity test's list handling"
    records.sort_by_key(|record| record.0);
    let mut expected = simulate(
        &placed.emitter,
        placed.origin,
        placed.direction,
        settings,
        camera.position,
        camera.forward,
        capacity,
        frames,
    );
    expected.sort_by_key(|particle| particle.birth);
    assert_eq!(records.len(), expected.len(), "live count matches");
    assert!(!expected.is_empty(), "the emitter spawned");
    for (record, particle) in records.iter().zip(expected.iter()) {
        assert_eq!(record.0, particle.birth, "same birth ids after sorting");
        let drift = (record.1 - particle.position).length();
        assert!(
            drift < 2.0e-3,
            "birth {} drifted by {drift}: {:?} vs {:?}",
            record.0,
            record.1,
            particle.position
        );
    }
}

#[test]
fn gpu_parity_particles_rotate_with_angular_speed() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let emitter = ParticleEmitter {
        spawn_rate: 60.0,
        lifetime: [5.0, 5.0],
        speed: [0.5, 0.5],
        size: [0.1, 0.1],
        angular_speed: [2.0, 2.0],
        max_particles: 256,
        seed: 11,
        ..Default::default()
    };
    let placed = instance(emitter);
    let settings = ParticleSettings {
        dt: 1.0 / 60.0,
        gravity: Vec3::ZERO,
        ..Default::default()
    };
    let camera = ParticleCamera::from_uniform(&camera_uniform());
    let (_target, target_view) = target_texture(&device);
    let (_depth, depth_view) = depth_texture(&device);
    // qual:allow(dry, fragment) reason: "the parity harness repeats the neighbouring test's frame setup; extracting it would hide the linear GPU sequence"
    let frames = 8;
    let mut state = ParticleState::default();
    run_frames(
        &device,
        &queue,
        &mut state,
        &camera,
        &depth_view,
        &target_view,
        &placed,
        settings,
        frames,
    );
    let capacity = state.gpu().expect("particle gpu resources").capacity();
    let (words, count) = read_list(&device, &queue, &state);
    // (birth, position, angle): the rotation lives in the angle word only.
    let mut records: Vec<(u32, Vec3, f32)> = (0..count as usize)
        .map(|index| {
            let base = index * abi::RECORD_WORDS as usize;
            (
                words[base + abi::BIRTH as usize].to_bits(),
                Vec3::new(words[base], words[base + 1], words[base + 2]),
                words[base + abi::ANGLE as usize],
            )
        })
        .collect();
    // qual:allow(dry, fragment) reason: "the readback decode repeats the neighbouring parity test's list handling"
    records.sort_by_key(|record| record.0);
    let mut expected = simulate(
        &placed.emitter,
        placed.origin,
        placed.direction,
        settings,
        camera.position,
        camera.forward,
        capacity,
        frames,
    );
    expected.sort_by_key(|particle| particle.birth);
    assert_eq!(records.len(), expected.len(), "live count matches");
    assert!(!expected.is_empty(), "the emitter spawned");
    let spawn_input = reference::SpawnInput::new(
        &placed.emitter,
        placed.origin,
        placed.direction,
        camera.position,
        camera.forward,
    );
    let mut advanced = 0;
    for (record, particle) in records.iter().zip(expected.iter()) {
        assert_eq!(record.0, particle.birth, "same birth ids after sorting");
        let position_drift = (record.1 - particle.position).length();
        assert!(
            position_drift < 2.0e-3,
            "position of birth {} moved with the rotation: drifted by {position_drift}",
            record.0
        );
        let angle_drift = angle_distance(record.2, particle.angle);
        assert!(
            angle_drift < 1.0e-3,
            "angle of birth {} drifted by {angle_drift}: {} vs {}",
            record.0,
            record.2,
            particle.angle
        );
        let spawned = reference::spawn(&spawn_input, record.0).angle;
        if (particle.angle - spawned).abs() > 1.0e-4 {
            advanced += 1;
        }
    }
    assert!(advanced > 0, "the angle advanced past its spawn value");
}

/// Distance of two angles on the circle, in radians.
fn angle_distance(first: f32, second: f32) -> f32 {
    let tau = abi::TAU;
    let delta = (first - second).abs() % tau;
    if delta > tau / 2.0 {
        tau - delta
    } else {
        delta
    }
}

#[test]
fn gpu_parity_particle_sort_orders_the_list() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let emitter = ParticleEmitter {
        spawn_rate: 400.0,
        lifetime: [5.0, 5.0],
        speed: [1.0, 1.0],
        max_particles: 128,
        blend: super::ParticleBlend::Alpha,
        seed: 7,
        ..Default::default()
    };
    let placed = instance(emitter);
    let settings = ParticleSettings {
        dt: 1.0 / 60.0,
        ..Default::default()
    };
    let camera = ParticleCamera::from_uniform(&camera_uniform());
    let (_target, target_view) = target_texture(&device);
    let (_depth, depth_view) = depth_texture(&device);
    // qual:allow(dry, fragment) reason: "the frame loop and the readback form one linear sequence of GPU calls"
    let frames = 6;
    let mut state = ParticleState::default();
    for _ in 0..frames {
        state.update(std::slice::from_ref(&placed), settings);
        submit_frame(
            &device,
            &queue,
            &mut state,
            &camera,
            &depth_view,
            &target_view,
        );
    }
    let gpu = state.gpu().expect("particle gpu resources");
    let written = state.written_list();
    // qual:allow(dry, fragment) reason: "the frame loop and the readback form one linear sequence of GPU calls"
    let capacity = gpu.capacity();
    let counter_bytes =
        crate::read_bytes_back(&device, &queue, gpu.counters(), 8).expect("counter readback");
    let count_word = &counter_bytes[written * 4..written * 4 + 4];
    let count = u32::from_le_bytes(count_word.try_into().expect("one word")).min(capacity);
    assert!(count > 8, "enough particles to make a sort meaningful");
    let list_bytes = crate::read_bytes_back(
        &device,
        &queue,
        gpu.list(written),
        capacity as u64 * abi::RECORD_WORDS as u64 * 4,
    )
    .expect("list readback");
    let words: &[f32] = bytemuck::cast_slice(&list_bytes);
    let mut previous = f32::NEG_INFINITY;
    for index in 0..count as usize {
        let base = index * abi::RECORD_WORDS as usize;
        let key = words[base + abi::KEY as usize];
        assert!(key >= previous, "keys ascend (far to near) at {index}");
        previous = key;
    }
    let mut births: Vec<u32> = (0..count as usize)
        .map(|index| words[index * abi::RECORD_WORDS as usize + abi::BIRTH as usize].to_bits())
        .collect();
    births.sort_unstable();
    let expected = simulate(
        &placed.emitter,
        placed.origin,
        placed.direction,
        settings,
        camera.position,
        camera.forward,
        capacity,
        frames,
    );
    let mut expected_births: Vec<u32> = expected.iter().map(|particle| particle.birth).collect();
    expected_births.sort_unstable();
    assert_eq!(
        births, expected_births,
        "the sort only permutes the live records"
    );
    let args_bytes =
        crate::read_bytes_back(&device, &queue, gpu.args(), abi::ARGS_WORDS as u64 * 4)
            .expect("args");
    let args: &[u32] = bytemuck::cast_slice(&args_bytes);
    assert_eq!(args[abi::ARGS_VERTEX_COUNT as usize], 4);
    assert_eq!(args[abi::ARGS_INSTANCE_COUNT as usize], count);
    assert_eq!(
        args[abi::ARGS_INDEX_COUNT as usize],
        0,
        "no shared mesh, no indexed draw"
    );
    assert_eq!(args[abi::ARGS_INDEX_INSTANCE_COUNT as usize], count);
    assert_eq!(args[abi::ARGS_FIRST_INDEX as usize], 0);
    assert_eq!(args[abi::ARGS_BASE_VERTEX as usize], 0);
    assert_eq!(args[abi::ARGS_FIRST_INDEX_INSTANCE as usize], 0);
}

/// Reads the `Rgba16Float` target back as raw half-float words.
fn read_target(device: &wgpu::Device, queue: &wgpu::Queue, texture: &wgpu::Texture) -> Vec<u16> {
    let bytes_per_row: u32 = 64 * 8;
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("particle target readback"),
        size: bytes_per_row as u64 * 64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bytes_per_row),
                rows_per_image: Some(64),
            },
        },
        wgpu::Extent3d {
            width: 64,
            height: 64,
            depth_or_array_layers: 1,
        },
    );
    queue.submit([encoder.finish()]);
    let slice = readback.slice(..);
    let (sender, receiver) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = sender.send(result);
    });
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll");
    receiver.recv().expect("map").expect("mapped");
    let view = slice.get_mapped_range().expect("mapped range");
    let words: Vec<u16> = bytemuck::cast_slice(&view).to_vec();
    drop(view);
    readback.unmap();
    words
}

/// Decodes an IEEE half to `f32` (the alpha channel of the target).
fn half_to_f32(bits: u16) -> f32 {
    let exponent = (bits >> 10) & 0x1f;
    let mantissa = bits & 0x3ff;
    let sign = if bits & 0x8000 != 0 { -1.0 } else { 1.0 };
    let value = if exponent == 0 {
        mantissa as f32 * 2.0f32.powi(-24)
    } else if exponent == 31 {
        if mantissa == 0 {
            f32::INFINITY
        } else {
            f32::NAN
        }
    } else {
        (1.0 + mantissa as f32 / 1024.0) * 2.0f32.powi(exponent as i32 - 15)
    };
    sign * value
}

#[test]
fn gpu_parity_empty_emitters_record_nothing() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let camera = ParticleCamera::from_uniform(&camera_uniform());
    let (target, target_view) = target_texture(&device);
    let (_depth, depth_view) = depth_texture(&device);
    let mut state = ParticleState::default();
    state.update(&[], ParticleSettings::default());
    assert!(state.is_empty(), "no emitter, no work");
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("particle target clear"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: &target_view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    state.record(
        &device,
        &queue,
        &mut encoder,
        &camera,
        &depth_view,
        &target_view,
        1,
        ParticleLayer::Deferred,
        None,
    );
    queue.submit([encoder.finish()]);
    assert!(state.gpu().is_none(), "the empty pass allocates nothing");
    let words = read_target(&device, &queue, &target);
    assert!(
        words.iter().all(|word| *word == 0),
        "the empty pass leaves the target cleared"
    );
}

#[test]
// qual:allow(dry, boilerplate) reason: "the test builds one wgpu descriptor per resource"
fn gpu_parity_particles_bind_multisampled_depth_at_4x() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    // The color target stays single-sample at 4x; only the depth binding is
    // multisampled, and the fragment reads its own sample.
    let camera = ParticleCamera::from_uniform(&camera_uniform());
    let (target, target_view) = target_texture(&device);
    let depth = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("particle depth 4x"),
        size: wgpu::Extent3d {
            width: 64,
            height: 64,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: crate::renderer::MSAA_SAMPLE_COUNT,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let depth_view = depth.create_view(&wgpu::TextureViewDescriptor::default());
    let emitter = ParticleEmitter {
        spawn_rate: 60.0,
        lifetime: [10.0, 10.0],
        speed: [0.0, 0.0],
        size: [0.2, 0.2],
        color_start: glam::Vec4::ONE,
        color_end: glam::Vec4::ONE,
        blend: super::ParticleBlend::Alpha,
        max_particles: 64,
        seed: 5,
        ..Default::default()
    };
    let placed = EmitterInstance::placed(
        Entity::new(1),
        emitter,
        Vec3::new(0.0, 0.0, 1.5),
        Quat::IDENTITY,
    );
    let settings = ParticleSettings {
        dt: 1.0 / 60.0,
        gravity: Vec3::ZERO,
        ..Default::default()
    };
    let mut state = ParticleState::default();
    state.update(std::slice::from_ref(&placed), settings);
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("particle target clear"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: &target_view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("particle depth clear"),
        color_attachments: &[],
        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
            view: &depth_view,
            depth_ops: Some(wgpu::Operations {
                load: wgpu::LoadOp::Clear(0.9),
                store: wgpu::StoreOp::Store,
            }),
            stencil_ops: None,
        }),
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    state.record(
        &device,
        &queue,
        &mut encoder,
        &camera,
        &depth_view,
        &target_view,
        crate::renderer::MSAA_SAMPLE_COUNT,
        ParticleLayer::Deferred,
        None,
    );
    queue.submit([encoder.finish()]);
    let words = read_target(&device, &queue, &target);
    let center_alpha = half_to_f32(words[(32 * 64 + 32) * 4 + 3]);
    assert!(
        center_alpha > 0.5,
        "the sprite draws against a multisampled depth: {center_alpha}"
    );
}

#[test]
// qual:allow(dry, boilerplate) reason: "the probe loop builds one wgpu descriptor per frame"
fn gpu_parity_soft_particles_ramp_without_a_seam() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let uniform = camera_uniform();
    let camera = ParticleCamera::from_uniform(&uniform);
    let (target, target_view) = target_texture(&device);
    let (_depth, depth_view) = depth_texture(&device);
    let camera_pos = Vec3::new(0.0, 0.0, 2.0);
    let forward = camera.forward;
    let inv = glam::Mat4::from_cols_array_2d(&uniform.inv_view_proj);
    // View depth of the surface the depth buffer is cleared to (0.9 keeps
    // every probe well in front of the 0.1 near plane).
    let surface = (inv.project_point3(Vec3::new(0.0, 0.0, 0.9)) - camera_pos).dot(forward);
    let soft = 0.1;
    let mut measured = Vec::new();
    for offset in [-soft, -0.75 * soft, -0.5 * soft, -0.25 * soft, 0.0] {
        let particle_depth = surface + offset;
        let emitter = ParticleEmitter {
            spawn_rate: 60.0,
            lifetime: [10.0, 10.0],
            speed: [0.0, 0.0],
            size: [0.2, 0.2],
            color_start: glam::Vec4::ONE,
            color_end: glam::Vec4::ONE,
            blend: super::ParticleBlend::Alpha,
            max_particles: 64,
            seed: 5,
            ..Default::default()
        };
        let placed = EmitterInstance::placed(
            Entity::new(1),
            emitter,
            camera_pos + forward * particle_depth,
            Quat::IDENTITY,
        );
        let settings = ParticleSettings {
            dt: 1.0 / 60.0,
            gravity: Vec3::ZERO,
            soft_distance: soft,
            ..Default::default()
        };
        let mut state = ParticleState::default();
        state.update(std::slice::from_ref(&placed), settings);
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("particle target clear"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &target_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("particle depth clear"),
            color_attachments: &[],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &depth_view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(0.9),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        state.record(
            &device,
            &queue,
            &mut encoder,
            &camera,
            &depth_view,
            &target_view,
            1,
            ParticleLayer::Deferred,
            None,
        );
        queue.submit([encoder.finish()]);
        let words = read_target(&device, &queue, &target);
        measured.push(half_to_f32(words[(32 * 64 + 32) * 4 + 3]));
    }
    let expected = [1.0, 0.75, 0.5, 0.25, 0.0];
    for (index, want) in expected.into_iter().enumerate() {
        let got = measured[index];
        assert!(
            (got - want).abs() < 0.08,
            "probe {index}: expected a fade of {want}, measured {got} ({measured:?})"
        );
    }
}

#[test]
fn gpu_parity_particles_kill_behind_the_depth_surface() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let uniform = camera_uniform();
    let camera = ParticleCamera::from_uniform(&uniform);
    let (_target, target_view) = target_texture(&device);
    let (_depth, depth_view) = depth_texture(&device);
    clear_depth(&device, &queue, &depth_view, COLLISION_DEPTH);
    // The emitter sits at the origin, behind the cleared surface; the
    // particles do not move, so every survivor of a simulate is killed.
    let placed = instance(ParticleEmitter {
        spawn_rate: 120.0,
        lifetime: [10.0, 10.0],
        speed: [0.0, 0.0],
        max_particles: 64,
        seed: 3,
        ..Default::default()
    });
    let settings = ParticleSettings {
        dt: 1.0 / 60.0,
        gravity: Vec3::ZERO,
        collision: ParticleCollision::Kill,
        ..Default::default()
    };
    let mut state = ParticleState::default();
    let frames = 4;
    run_frames(
        &device,
        &queue,
        &mut state,
        &camera,
        &depth_view,
        &target_view,
        &placed,
        settings,
        frames,
    );
    let (words, count) = read_list(&device, &queue, &state);
    assert!(count > 0, "the emitter spawned");
    assert!(
        count <= 2,
        "only the last frame's spawns survive, got {count} of {frames} frames"
    );
    for index in 0..count as usize {
        let base = index * abi::RECORD_WORDS as usize;
        assert_eq!(
            words[base + abi::AGE as usize],
            0.0,
            "a survivor was spawned in the last frame"
        );
    }
}

#[test]
fn gpu_parity_particles_bounce_off_the_depth_surface() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let uniform = camera_uniform();
    let camera = ParticleCamera::from_uniform(&uniform);
    let (_target, target_view) = target_texture(&device);
    let (_depth, depth_view) = depth_texture(&device);
    clear_depth(&device, &queue, &depth_view, COLLISION_DEPTH);
    let surface = surface_depth(&uniform, COLLISION_DEPTH);
    let emitter = ParticleEmitter {
        spawn_rate: 30.0,
        lifetime: [10.0, 10.0],
        speed: [8.0, 8.0],
        direction: Vec3::NEG_Z,
        spread_degrees: 0.0,
        max_particles: 64,
        seed: 9,
        ..Default::default()
    };
    let placed = instance(emitter.clone());
    let settings = ParticleSettings {
        dt: 1.0 / 60.0,
        gravity: Vec3::ZERO,
        collision: ParticleCollision::Bounce {
            restitution: 0.0,
            friction: 1.0,
        },
        ..Default::default()
    };
    let mut state = ParticleState::default();
    // Fly every particle into the surface, then stop spawning and let them
    // settle: restitution 0 and friction 1 leave them resting on it.
    run_frames(
        &device,
        &queue,
        &mut state,
        &camera,
        &depth_view,
        &target_view,
        &placed,
        settings,
        30,
    );
    let settled = instance(ParticleEmitter {
        spawn_rate: 0.0,
        ..emitter
    });
    run_frames(
        &device,
        &queue,
        &mut state,
        &camera,
        &depth_view,
        &target_view,
        &settled,
        settings,
        20,
    );
    let (words, count) = read_list(&device, &queue, &state);
    assert!(count > 0, "the emitter spawned");
    for index in 0..count as usize {
        let base = index * abi::RECORD_WORDS as usize;
        let position = Vec3::new(words[base], words[base + 1], words[base + 2]);
        let depth = (position - camera.position).dot(camera.forward);
        assert!(
            (depth - surface).abs() < 1.0e-2,
            "particle {index} rests at {depth}, surface at {surface}"
        );
    }
}

/// CPU mirror of one particle over `frames` frames against the flat plane at
/// `raw`: integrate, then apply the collision response of `settings`.
///
/// The plane's normal is the view axis facing the camera.
fn reference_flat_collision(
    placed: &EmitterInstance,
    settings: ParticleSettings,
    uniform: &CameraUniform,
    raw: f32,
    frames: u32,
) -> reference::SimParticle {
    let camera = ParticleCamera::from_uniform(uniform);
    let surface = surface_depth(uniform, raw);
    let normal = -camera.forward;
    let spawn_input = reference::SpawnInput::new(
        &placed.emitter,
        placed.origin,
        placed.direction,
        camera.position,
        camera.forward,
    );
    let env = reference::StepEnv::new(settings, camera.position, camera.forward);
    let mut particle = reference::spawn(&spawn_input, 0);
    for _ in 0..frames {
        reference::integrate(&mut particle, &env);
        reference::collide(&mut particle, surface, normal, settings.collision);
    }
    particle
}

#[test]
fn gpu_parity_particles_bounce_matches_the_reference() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let uniform = camera_uniform();
    let camera = ParticleCamera::from_uniform(&uniform);
    let (_target, target_view) = target_texture(&device);
    let (_depth, depth_view) = depth_texture(&device);
    let surface = 3.0;
    let raw = raw_for_depth(&uniform, surface);
    clear_depth(&device, &queue, &depth_view, raw);
    let emitter = ParticleEmitter {
        spawn_rate: 60.0,
        lifetime: [10.0, 10.0],
        speed: [6.0, 6.0],
        direction: Vec3::NEG_Z,
        spread_degrees: 0.0,
        max_particles: 16,
        seed: 9,
        ..Default::default()
    };
    let placed = instance(emitter.clone());
    let bounce = ParticleCollision::Bounce {
        restitution: 0.5,
        friction: 0.2,
    };
    let settings = ParticleSettings {
        dt: 1.0 / 60.0,
        gravity: Vec3::ZERO,
        collision: bounce,
        ..Default::default()
    };
    let mut state = ParticleState::default();
    // One frame spawns exactly one particle (rate 60 at 1/60 s); the following
    // frames only integrate it, so the list holds one record to compare.
    state.update(std::slice::from_ref(&placed), settings);
    submit_frame(
        &device,
        &queue,
        &mut state,
        &camera,
        &depth_view,
        &target_view,
    );
    let quiet = instance(ParticleEmitter {
        spawn_rate: 0.0,
        ..emitter
    });
    run_frames(
        &device,
        &queue,
        &mut state,
        &camera,
        &depth_view,
        &target_view,
        &quiet,
        settings,
        COLLISION_FRAMES,
    );
    let (words, count) = read_list(&device, &queue, &state);
    assert_eq!(count, 1, "one particle is alive");
    let position = Vec3::new(words[0], words[1], words[2]);
    let velocity = Vec3::new(
        words[abi::VELOCITY as usize],
        words[abi::VELOCITY as usize + 1],
        words[abi::VELOCITY as usize + 2],
    );
    let expected = reference_flat_collision(&placed, settings, &uniform, raw, COLLISION_FRAMES);
    assert!(
        (position - expected.position).length() < 2.0e-3,
        "position {position:?} vs reference {:?}",
        expected.position
    );
    assert!(
        (velocity - expected.velocity).length() < 2.0e-2,
        "velocity {velocity:?} vs reference {:?}",
        expected.velocity
    );
    // Kill removes the same particle once it is behind the plane.
    let mut killed = ParticleState::default();
    let kill = ParticleSettings {
        collision: ParticleCollision::Kill,
        ..settings
    };
    killed.update(std::slice::from_ref(&placed), kill);
    submit_frame(
        &device,
        &queue,
        &mut killed,
        &camera,
        &depth_view,
        &target_view,
    );
    run_frames(
        &device,
        &queue,
        &mut killed,
        &camera,
        &depth_view,
        &target_view,
        &quiet,
        kill,
        COLLISION_FRAMES,
    );
    let (_, survivors) = read_list(&device, &queue, &killed);
    assert_eq!(survivors, 0, "kill drops the particle behind the surface");
}

#[test]
fn gpu_parity_particle_texture_modulates_the_sprite() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let texture = sprite_texture(&device, &queue);
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
    });
    let words = draw_covering_frame(
        &device,
        &queue,
        ParticleStyle::Billboard,
        Some((texture, sampler)),
    );
    let left = target_alpha(&words, 8, 32);
    let right = target_alpha(&words, 56, 32);
    assert_eq!(left, 0.0, "the transparent texel zeroes the sprite: {left}");
    assert!(right > 0.1, "the white texel keeps the sprite: {right}");
}

#[test]
fn gpu_parity_flipbook_advances_the_atlas_cell() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let (target, target_view) = target_texture(&device);
    let (_depth, depth_view) = depth_texture(&device);
    let camera = ParticleCamera::from_uniform(&camera_uniform());
    clear_depth(&device, &queue, &depth_view, abi::DEPTH_CLEAR);
    // One particle, spawned once, covering the target: its age selects the
    // frame, so consecutive frames must sample consecutive atlas cells.
    let emitter = ParticleEmitter {
        spawn_rate: 0.0,
        burst: 1,
        lifetime: [10.0, 10.0],
        speed: [0.0, 0.0],
        size: [screen_cover(), screen_cover()],
        color_start: Vec4::ONE,
        color_end: Vec4::ONE,
        blend: super::ParticleBlend::Alpha,
        style: ParticleStyle::Billboard,
        max_particles: 16,
        seed: 5,
        flipbook: ParticleFlipbook {
            columns: ATLAS_GRID,
            rows: ATLAS_GRID,
            frame_count: ATLAS_GRID * ATLAS_GRID,
            mode: FlipbookMode::Loop,
            frames_per_second: 60.0,
        },
        ..Default::default()
    };
    let placed = instance(emitter);
    let settings = ParticleSettings {
        dt: 1.0 / 60.0,
        gravity: Vec3::ZERO,
        ..Default::default()
    };
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
    });
    let mut state = ParticleState::default();
    state.set_texture(Some(flipbook_atlas(&device, &queue)), Some(sampler));
    let mut probe = Vec::new();
    for _ in 0..2 {
        clear_target(&device, &queue, &target_view);
        state.update(std::slice::from_ref(&placed), settings);
        submit_frame(
            &device,
            &queue,
            &mut state,
            &camera,
            &depth_view,
            &target_view,
        );
        let words = read_target(&device, &queue, &target);
        probe.push(target_alpha(&words, ATLAS_PROBE, ATLAS_PROBE));
    }
    assert_eq!(
        probe[0], 0.0,
        "frame 0 samples the transparent atlas cell: {probe:?}"
    );
    assert!(
        probe[1] > 0.1,
        "frame 1 samples the opaque atlas cell: {probe:?}"
    );
}

#[test]
fn gpu_parity_particle_without_texture_draws_the_disc() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let words = draw_covering_frame(&device, &queue, ParticleStyle::Billboard, None);
    let center = target_alpha(&words, 32, 32);
    assert!(center > 0.9, "the untextured sprite stays opaque: {center}");
}

#[test]
fn gpu_parity_billboard_pipeline_skips_mesh_particles() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let words = draw_covering_frame(&device, &queue, ParticleStyle::Mesh, None);
    assert!(
        words.iter().all(|word| *word == 0),
        "the billboard pipeline collapses a mesh particle"
    );
}

#[test]
fn gpu_parity_mesh_style_draws_the_shared_mesh() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let camera = ParticleCamera::from_uniform(&camera_uniform());
    let (target, target_view) = target_texture(&device);
    let (_depth, depth_view) = depth_texture(&device);
    let mesh = crate::mesh::create_sphere(&device, 0.5, 16, 12);
    clear_target(&device, &queue, &target_view);
    clear_depth(&device, &queue, &depth_view, abi::DEPTH_CLEAR);
    let emitter = ParticleEmitter {
        spawn_rate: 1000.0,
        lifetime: [10.0, 10.0],
        speed: [0.0, 0.0],
        size: [1.0, 1.0],
        color_start: Vec4::ONE,
        color_end: Vec4::ONE,
        blend: super::ParticleBlend::Alpha,
        style: ParticleStyle::Mesh,
        max_particles: 16,
        seed: 5,
        ..Default::default()
    };
    let placed = instance(emitter);
    let settings = ParticleSettings {
        dt: 1.0 / 60.0,
        gravity: Vec3::ZERO,
        ..Default::default()
    };
    let mut state = ParticleState::default();
    state.update(std::slice::from_ref(&placed), settings);
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    state.record(
        &device,
        &queue,
        &mut encoder,
        &camera,
        &depth_view,
        &target_view,
        1,
        ParticleLayer::Deferred,
        Some(&mesh),
    );
    queue.submit([encoder.finish()]);
    let words = read_target(&device, &queue, &target);
    let brightest = words
        .chunks_exact(4)
        .map(|texel| half_to_f32(texel[3]))
        .fold(0.0f32, f32::max);
    assert!(
        brightest > 0.1,
        "the mesh instances draw, brightest alpha {brightest}"
    );
    let args_bytes = crate::read_bytes_back(
        &device,
        &queue,
        state.gpu().expect("particle gpu resources").args(),
        abi::ARGS_WORDS as u64 * 4,
    )
    .expect("args readback");
    let args: &[u32] = bytemuck::cast_slice(&args_bytes);
    assert_eq!(
        args[abi::ARGS_INDEX_COUNT as usize],
        mesh.num_indices,
        "the mesh index count round-trips through the bitcast"
    );
}

/// Near and far half-alpha colours of the cross-style order tests: the near
/// red must composite over the far green.
const NEAR_COLOR: Vec4 = Vec4::new(1.0, 0.0, 0.0, 0.5);
const FAR_COLOR: Vec4 = Vec4::new(0.0, 1.0, 0.0, 0.5);

/// World positions of the near and far particles: both on the camera axis, at
/// view depths 1.5 and 3 of the test camera.
const NEAR_ORIGIN: Vec3 = Vec3::new(0.0, 0.0, 0.5);
const FAR_ORIGIN: Vec3 = Vec3::new(0.0, 0.0, -1.0);

/// Expected target at the centre pixel: near over far,
/// `near + far · (1 - near.alpha)`.
const EXPECTED_CENTER: [f32; 4] = [0.5, 0.25, 0.0, 0.75];

/// One emitter of the order tests: `per_emitter` particles at `origin` with
/// `color`, drawn in `style`.
fn one_particle(
    entity: u32,
    style: ParticleStyle,
    color: Vec4,
    origin: Vec3,
    per_emitter: u32,
) -> EmitterInstance {
    EmitterInstance::placed(
        Entity::new(entity),
        ParticleEmitter {
            // One frame reserves the whole per-emitter cap, so the list holds
            // exactly `per_emitter` particles per style.
            spawn_rate: 60_000.0,
            lifetime: [10.0, 10.0],
            speed: [0.0, 0.0],
            size: [1.0, 1.0],
            color_start: color,
            color_end: color,
            blend: super::ParticleBlend::Alpha,
            style,
            max_particles: per_emitter,
            seed: 5,
            ..Default::default()
        },
        origin,
        Quat::IDENTITY,
    )
}

/// One deferred frame of a near and a far alpha emitter of the given styles
/// over the shared quad; returns the target readback and the indirect args.
fn draw_style_pair(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    near_style: ParticleStyle,
    far_style: ParticleStyle,
    per_emitter: u32,
) -> (Vec<u16>, Vec<u32>) {
    let (target, target_view) = target_texture(device);
    let (_depth, depth_view) = depth_texture(device);
    let camera = ParticleCamera::from_uniform(&camera_uniform());
    clear_target(device, queue, &target_view);
    clear_depth(device, queue, &depth_view, abi::DEPTH_CLEAR);
    let mesh = crate::mesh::create_quad(device, [1.0, 1.0]);
    let emitters = [
        one_particle(1, near_style, NEAR_COLOR, NEAR_ORIGIN, per_emitter),
        one_particle(2, far_style, FAR_COLOR, FAR_ORIGIN, per_emitter),
    ];
    let settings = ParticleSettings {
        dt: 1.0 / 60.0,
        gravity: Vec3::ZERO,
        ..Default::default()
    };
    let mut state = ParticleState::default();
    state.update(&emitters, settings);
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    state.record(
        device,
        queue,
        &mut encoder,
        &camera,
        &depth_view,
        &target_view,
        1,
        ParticleLayer::Deferred,
        Some(&mesh),
    );
    queue.submit([encoder.finish()]);
    let args_bytes = crate::read_bytes_back(
        device,
        queue,
        state.gpu().expect("particle gpu resources").args(),
        abi::ARGS_WORDS as u64 * 4,
    )
    .expect("args readback");
    let args: Vec<u32> = bytemuck::cast_slice(&args_bytes).to_vec();
    (read_target(device, queue, &target), args)
}

#[test]
fn gpu_parity_alpha_styles_composite_in_depth_order() {
    // The two pipelines draw style-major, so without the depth interleave the
    // fixed order only matches the depth order of one of the two pairings.
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    for (near, far) in [
        (ParticleStyle::Billboard, ParticleStyle::Mesh),
        (ParticleStyle::Mesh, ParticleStyle::Billboard),
    ] {
        let (words, _) = draw_style_pair(&device, &queue, near, far, 1);
        for (lane, want) in EXPECTED_CENTER.iter().enumerate() {
            let got = target_lane(&words, 32, 32, lane);
            assert!(
                (got - want).abs() < 0.03,
                "near {near:?} over far {far:?}, lane {lane}: {got} vs {want}"
            );
        }
    }
}

#[test]
fn gpu_parity_mixed_styles_publish_depth_windows() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    // One window per particle while the list is short, equal rank buckets
    // once it is longer than the window count.
    for per_emitter in [1, abi::DRAW_WINDOWS] {
        let (_, args) = draw_style_pair(
            &device,
            &queue,
            ParticleStyle::Billboard,
            ParticleStyle::Mesh,
            per_emitter,
        );
        let live = 2 * per_emitter;
        let bucket = live.div_ceil(abi::DRAW_WINDOWS);
        let mut covered = 0;
        for window in 0..abi::DRAW_WINDOWS {
            let base = window as usize * abi::ARGS_WINDOW_WORDS as usize;
            let expected = live.saturating_sub(window * bucket).min(bucket);
            let count = args[base + abi::ARGS_INSTANCE_COUNT as usize];
            assert_eq!(
                count, expected,
                "window {window} of {live} holds {bucket} ranks"
            );
            assert_eq!(
                args[base + abi::ARGS_FIRST_INSTANCE as usize],
                window * bucket
            );
            assert_eq!(args[base + abi::ARGS_INDEX_INSTANCE_COUNT as usize], count);
            assert_eq!(
                args[base + abi::ARGS_FIRST_INDEX_INSTANCE as usize],
                window * bucket
            );
            assert_eq!(args[base + abi::ARGS_VERTEX_COUNT as usize], 4);
            assert!(
                args[base + abi::ARGS_INDEX_COUNT as usize] > 0,
                "the shared mesh has indices"
            );
            covered += count;
        }
        assert_eq!(covered, live, "the windows cover the live list");
    }
}

/// The whole counter buffer: ping-pong list counts and the collider query word.
fn read_counters(device: &wgpu::Device, queue: &wgpu::Queue, state: &ParticleState) -> Vec<u32> {
    let gpu = state.gpu().expect("particle gpu resources");
    let bytes =
        crate::read_bytes_back(device, queue, gpu.counters(), abi::COUNTER_WORDS as u64 * 4)
            .expect("counter readback");
    bytes
        .chunks_exact(4)
        .map(|word| u32::from_le_bytes(word.try_into().expect("one word")))
        .collect()
}

#[test]
fn gpu_parity_particles_bounce_off_a_body_collider() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let camera = ParticleCamera::from_uniform(&camera_uniform());
    let (_target, target_view) = target_texture(&device);
    let (_depth, depth_view) = depth_texture(&device);
    // The depth buffer is empty: anything that happens comes from the body
    // collider, not the screen path.
    clear_depth(&device, &queue, &depth_view, abi::DEPTH_CLEAR);
    let mut colliders = ParticleColliders::new();
    colliders.push(ParticleCollider::plane(Vec3::ZERO, Vec3::Y));
    let emitter = ParticleEmitter {
        spawn_rate: 60.0,
        lifetime: [10.0, 10.0],
        speed: [4.0, 4.0],
        direction: Vec3::NEG_Y,
        spread_degrees: 0.0,
        size: [0.1, 0.1],
        max_particles: 16,
        seed: 9,
        ..Default::default()
    };
    let placed = EmitterInstance::placed(
        Entity::new(1),
        emitter.clone(),
        Vec3::new(0.0, 2.0, 0.0),
        Quat::IDENTITY,
    );
    let settings = ParticleSettings {
        dt: 1.0 / 60.0,
        gravity: Vec3::ZERO,
        collision: ParticleCollision::Bounce {
            restitution: 0.5,
            friction: 0.2,
        },
        ..Default::default()
    };
    let mut state = ParticleState::default();
    state.set_colliders(colliders.clone());
    state.update(std::slice::from_ref(&placed), settings);
    submit_frame(
        &device,
        &queue,
        &mut state,
        &camera,
        &depth_view,
        &target_view,
    );
    // One second of the same emitter: every frame adds one particle and the
    // older ones fall, bounce and fall again.
    let frames = 60;
    // qual:allow(dry, fragment) reason: "the device tests share the run_frames/read_list shape; the collider set is the variable under test"
    run_frames(
        &device,
        &queue,
        &mut state,
        &camera,
        &depth_view,
        &target_view,
        &placed,
        settings,
        frames,
    );
    let capacity = state.gpu().expect("particle gpu resources").capacity();
    let (words, count) = read_list(&device, &queue, &state);
    assert!(count > 0, "the emitter spawned");
    let mut records = live_records(&words, count);
    records.sort_by_key(|record| record.0);
    let mut expected = simulate_with_colliders(
        &placed.emitter,
        placed.origin,
        placed.direction,
        settings,
        camera.position,
        camera.forward,
        capacity,
        frames + 1,
        &colliders,
    );
    expected.sort_by_key(|particle| particle.birth);
    assert_eq!(records.len(), expected.len(), "live count matches");
    for (record, particle) in records.iter().zip(expected.iter()) {
        assert_eq!(record.0, particle.birth, "same birth ids after sorting");
        let drift = (record.1 - particle.position).length();
        assert!(
            drift < 2.0e-3,
            "position of birth {} drifted by {drift}: {:?} vs {:?}",
            record.0,
            record.1,
            particle.position
        );
        let velocity_drift = (record.2 - particle.velocity).length();
        assert!(
            velocity_drift < 2.0e-2,
            "velocity of birth {} drifted by {velocity_drift}: {:?} vs {:?}",
            record.0,
            record.2,
            particle.velocity
        );
    }
    assert!(
        records.iter().all(|record| record.1.y > -0.01),
        "the analytic floor held every particle (free fall would be far below): {records:?}"
    );
}

#[test]
fn gpu_parity_a_body_in_the_depth_buffer_keeps_the_depth_bounce() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let (_target, target_view) = target_texture(&device);
    let (_depth, depth_view) = depth_texture(&device);
    let uniform = camera_uniform();
    let camera = ParticleCamera::from_uniform(&uniform);
    // The same plane is the depth surface and an analytic collider: the depth
    // path reflects the particle, the analytic pass must not cancel it.
    let surface = 3.0;
    let raw = raw_for_depth(&uniform, surface);
    let mut colliders = ParticleColliders::new();
    colliders.push(ParticleCollider::plane(
        camera.position + camera.forward * surface,
        -camera.forward,
    ));
    clear_depth(&device, &queue, &depth_view, raw);
    let placed = instance(ParticleEmitter {
        spawn_rate: 60.0,
        lifetime: [10.0, 10.0],
        speed: [6.0, 6.0],
        direction: Vec3::NEG_Z,
        spread_degrees: 0.0,
        size: [0.1, 0.1],
        max_particles: 16,
        seed: 9,
        ..Default::default()
    });
    let settings = ParticleSettings {
        dt: 1.0 / 60.0,
        gravity: Vec3::ZERO,
        collision: ParticleCollision::Bounce {
            restitution: 1.0,
            friction: 0.0,
        },
        ..Default::default()
    };
    let mut state = ParticleState::default();
    state.set_colliders(colliders);
    let (words, count) = run_and_read(
        &device,
        &queue,
        &mut state,
        &camera,
        &depth_view,
        &target_view,
        &placed,
        settings,
        40,
    );
    assert!(count > 0, "the emitter spawned");
    assert!(
        (0..count as usize)
            .map(|index| {
                let base = index * abi::RECORD_WORDS as usize;
                Vec3::new(
                    words[base + abi::VELOCITY as usize],
                    words[base + abi::VELOCITY as usize + 1],
                    words[base + abi::VELOCITY as usize + 2],
                )
                .dot(-camera.forward)
            })
            .any(|speed| speed > 1.0),
        "a bounced particle keeps its outward speed"
    );
}

#[test]
fn gpu_parity_particles_bounce_off_sphere_and_box_colliders() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let camera = ParticleCamera::from_uniform(&camera_uniform());
    let (_target, target_view) = target_texture(&device);
    let (_depth, depth_view) = depth_texture(&device);
    clear_depth(&device, &queue, &depth_view, abi::DEPTH_CLEAR);
    let placed = instance(ParticleEmitter {
        spawn_rate: 60.0,
        lifetime: [10.0, 10.0],
        speed: [4.0, 4.0],
        direction: Vec3::NEG_Z,
        spread_degrees: 0.0,
        size: [0.1, 0.1],
        max_particles: 16,
        seed: 9,
        ..Default::default()
    });
    let settings = ParticleSettings {
        dt: 1.0 / 60.0,
        gravity: Vec3::ZERO,
        collision: ParticleCollision::Bounce {
            restitution: 0.5,
            friction: 0.1,
        },
        ..Default::default()
    };
    let shapes = [
        ParticleCollider::sphere(Vec3::new(0.0, 0.0, -2.0), 0.5),
        ParticleCollider::boxed(Vec3::new(0.0, 0.0, -2.0), Vec3::splat(0.5), Quat::IDENTITY),
    ];
    for collider in shapes {
        let mut colliders = ParticleColliders::new();
        colliders.push(collider);
        let mut state = ParticleState::default();
        state.set_colliders(colliders.clone());
        let frames = 30;
        run_frames(
            &device,
            &queue,
            &mut state,
            &camera,
            &depth_view,
            &target_view,
            &placed,
            settings,
            frames,
        );
        let capacity = state.gpu().expect("particle gpu resources").capacity();
        let (words, count) = read_list(&device, &queue, &state);
        assert!(count > 0, "{collider:?}: the emitter spawned");
        let mut records = live_records(&words, count);
        records.sort_by_key(|record| record.0);
        let mut expected = simulate_with_colliders(
            &placed.emitter,
            placed.origin,
            placed.direction,
            settings,
            camera.position,
            camera.forward,
            capacity,
            frames,
            &colliders,
        );
        expected.sort_by_key(|particle| particle.birth);
        assert_eq!(records.len(), expected.len(), "{collider:?}: live count");
        for (record, particle) in records.iter().zip(expected.iter()) {
            assert_eq!(record.0, particle.birth, "{collider:?}: birth order");
            let drift = (record.1 - particle.position).length();
            assert!(
                drift < 2.0e-3,
                "{collider:?}: position of birth {} drifted by {drift}",
                record.0
            );
            let velocity_drift = (record.2 - particle.velocity).length();
            assert!(
                velocity_drift < 2.0e-2,
                "{collider:?}: velocity of birth {} drifted by {velocity_drift}",
                record.0
            );
        }
        assert!(
            records
                .iter()
                .any(|record| record.2.dot(-camera.forward) > 0.5),
            "{collider:?}: the contact reflected a particle"
        );
    }
}

#[test]
fn gpu_parity_collider_queries_stay_in_the_budget() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let camera = ParticleCamera::from_uniform(&camera_uniform());
    let (_target, target_view) = target_texture(&device);
    let (_depth, depth_view) = depth_texture(&device);
    clear_depth(&device, &queue, &depth_view, abi::DEPTH_CLEAR);
    let mut colliders = ParticleColliders::new();
    colliders.push(ParticleCollider::plane(Vec3::ZERO, Vec3::Y));
    colliders.push(ParticleCollider::sphere(Vec3::new(0.0, 0.5, 0.0), 0.25));
    let placed = instance(ParticleEmitter {
        spawn_rate: 600.0,
        lifetime: [10.0, 10.0],
        speed: [1.0, 1.0],
        max_particles: 64,
        seed: 3,
        ..Default::default()
    });
    let settings = ParticleSettings {
        dt: 1.0 / 60.0,
        gravity: Vec3::ZERO,
        collision: ParticleCollision::Bounce {
            restitution: 0.5,
            friction: 0.0,
        },
        ..Default::default()
    };
    let mut state = ParticleState::default();
    state.set_colliders(colliders.clone());
    // Two frames: the first fills the list, the second tests every particle.
    for _ in 0..2 {
        state.update(std::slice::from_ref(&placed), settings);
        submit_frame(
            &device,
            &queue,
            &mut state,
            &camera,
            &depth_view,
            &target_view,
        );
    }
    let capacity = state.gpu().expect("particle gpu resources").capacity();
    let counters = read_counters(&device, &queue, &state);
    let queries = u64::from(counters[abi::QUERY_COUNTER as usize]);
    assert!(queries > 0, "the collider loop ran and counted");
    assert!(
        queries <= colliders.query_budget(capacity),
        "queries {queries} within {} for {capacity} particles and {} colliders",
        colliders.query_budget(capacity),
        colliders.len()
    );
    let stats = state.collider_stats();
    assert_eq!(stats.colliders, 2);
    assert_eq!(stats.dropped, 0);
    assert_eq!(stats.upload_bytes, 2 * u64::from(abi::COLLIDER_WORDS) * 4);
    assert_eq!(stats.query_budget, colliders.query_budget(capacity));
}
