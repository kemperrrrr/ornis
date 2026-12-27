// qual:allow(srp, file_length=3819) reason: "one device test module: the shared bootstrap plus one test per parity aspect (list, field, sort, 4x depth, soft fade, collision, empty no-op, sprite texture, real atlas packing, mesh style and its style gate, curves, trail coverage/history, depth windows, sub-emitter events and analytic physics colliders)"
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
use super::SubEmitter;
use super::SubEmitterEvent;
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

/// Records one frame of `state` without a shared mesh and submits it.
// qual:allow(srp, max_parameters=6) reason: "one argument per frame input: device, queue, state and the three views"
fn submit_frame(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    state: &mut ParticleState,
    camera: &ParticleCamera,
    depth: &wgpu::TextureView,
    target: &wgpu::TextureView,
) {
    submit_frame_with_mesh(device, queue, state, camera, depth, target, None);
}

/// Records one frame of `state` with the optional shared mesh and submits it.
// qual:allow(srp, max_parameters=7) reason: "one argument per frame input: device, queue, state, the three views and the shared mesh"
fn submit_frame_with_mesh(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    state: &mut ParticleState,
    camera: &ParticleCamera,
    depth: &wgpu::TextureView,
    target: &wgpu::TextureView,
    mesh: Option<&crate::mesh::Mesh>,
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
        mesh,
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

/// Square 2D texture extent shared by the sprite and atlas test helpers.
fn square_extent(side: u32) -> wgpu::Extent3d {
    wgpu::Extent3d {
        width: side,
        height: side,
        depth_or_array_layers: 1,
    }
}

/// Allocates and uploads a square RGBA8 test texture.
fn upload_square_texture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    label: &'static str,
    side: u32,
    texels: &[u8],
) -> wgpu::Texture {
    let extent = square_extent(side);
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    queue.write_texture(
        texture.as_image_copy(),
        texels,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(side * TEXEL_BYTES),
            rows_per_image: Some(side),
        },
        extent,
    );
    texture
}

/// A 2×2 flipbook atlas of 2×2-texel cells, row-major: cell 0 transparent,
/// cell 1 white, cell 2 red, cell 3 green.
fn flipbook_atlas(device: &wgpu::Device, queue: &wgpu::Queue) -> wgpu::TextureView {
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
    upload_square_texture(
        device,
        queue,
        "particle flipbook atlas",
        ATLAS_SIZE,
        &texels,
    )
    .create_view(&wgpu::TextureViewDescriptor::default())
}

/// A 2×2 RGBA8 sprite: the left texels are transparent black, the right ones
/// opaque white.
fn sprite_texture(device: &wgpu::Device, queue: &wgpu::Queue) -> wgpu::TextureView {
    let texels = [SPRITE_CLEAR, SPRITE_WHITE, SPRITE_CLEAR, SPRITE_WHITE].concat();
    upload_square_texture(device, queue, "particle sprite", SPRITE_SIZE, &texels)
        .create_view(&wgpu::TextureViewDescriptor::default())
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

/// One frame of a covering billboard emitter with `texture` and a packed
/// sprite atlas bound; returns the target readback.
fn draw_atlas_frame(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    atlas: crate::particles::ParticleSpriteAtlas,
    texture: Option<crate::renderer::MaterialIdx>,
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
        style: ParticleStyle::Billboard,
        texture,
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
    state.atlas = Some(atlas);
    state.update(std::slice::from_ref(&placed), settings);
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

/// A 4-tile-wide atlas whose tile 0 is transparent-left/white-right and tile 1
/// is white-left/transparent-right, with the rest white.
fn two_sprite_atlas(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
) -> crate::particles::ParticleSpriteAtlas {
    use crate::particles::sprite_tile;
    use crate::renderer::MaterialIdx;
    use std::collections::HashMap;

    const TILE: u32 = 4;
    let grid = super::SPRITE_ATLAS_GRID;
    let side = TILE * grid;
    let mut texels = vec![u8::MAX; (side * side * TEXEL_BYTES) as usize];
    // Tile 0 is the fallback/frame texture; tile 1 is its mirror; tile 2
    // repeats tile 0. Each tile has two clean columns per half so the linear
    // sampler never sees a boundary near the readback probe points.
    let halves = [
        (SPRITE_CLEAR, SPRITE_WHITE),
        (SPRITE_WHITE, SPRITE_CLEAR),
        (SPRITE_CLEAR, SPRITE_WHITE),
    ];
    for (column, (left, right)) in halves.into_iter().enumerate() {
        for y in 0..TILE {
            for x in 0..TILE {
                let color = if x < TILE / 2 { left } else { right };
                let px = column as u32 * TILE + x;
                let base = ((y * side + px) * TEXEL_BYTES) as usize;
                texels[base..base + TEXEL_BYTES as usize].copy_from_slice(&color);
            }
        }
    }
    let texture = upload_square_texture(device, queue, "two particle sprites", side, &texels);
    const LOD_MAX_CLAMP: f32 = 32.0;
    crate::particles::ParticleSpriteAtlas {
        view: texture.create_view(&wgpu::TextureViewDescriptor::default()),
        sampler: device.create_sampler(&wgpu::SamplerDescriptor {
            label: None,
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            lod_min_clamp: 0.0,
            lod_max_clamp: LOD_MAX_CLAMP,
            compare: None,
            anisotropy_clamp: 1,
            border_color: None,
        }),
        slots: vec![
            sprite_tile(0, 0, TILE, TILE, TILE),
            sprite_tile(1, 0, TILE, TILE, TILE),
            sprite_tile(2, 0, TILE, TILE, TILE),
        ],
        slot_map: HashMap::from([(MaterialIdx::from_raw(1), 1), (MaterialIdx::from_raw(2), 2)]),
    }
}

/// Two frames of `emitter` at `dt`: the first spawns one particle, the second
/// steps it to age `dt`; the target is cleared between them, so the readback
/// holds only the stepped particle.
fn draw_stepped_frame(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    emitter: ParticleEmitter,
    dt: f32,
) -> Vec<u16> {
    let (target, target_view) = target_texture(device);
    let (_depth, depth_view) = depth_texture(device);
    let camera = ParticleCamera::from_uniform(&camera_uniform());
    clear_depth(device, queue, &depth_view, abi::DEPTH_CLEAR);
    let placed = instance(emitter);
    let settings = ParticleSettings {
        dt,
        gravity: Vec3::ZERO,
        ..Default::default()
    };
    let mut state = ParticleState::default();
    state.update(std::slice::from_ref(&placed), settings);
    submit_frame(
        device,
        queue,
        &mut state,
        &camera,
        &depth_view,
        &target_view,
    );
    clear_target(device, queue, &target_view);
    state.update(std::slice::from_ref(&placed), settings);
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

/// One live record decoded as `(birth, position, size, colour)` at its age
/// fraction: the size/colour curve is read from the record's own words and
/// evaluated with the reference mirror, exactly as the draw stage does.
fn record_look(record: &[f32]) -> (u32, Vec3, f32, Vec4) {
    let age = record[abi::AGE as usize];
    let lifetime = record[abi::LIFETIME as usize];
    let fraction = if lifetime > 0.0 {
        (age / lifetime).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let key_count = record[abi::CURVE_COUNT as usize] as u32;
    let keys: Vec<super::ParticleCurveKey> = (0..key_count as usize)
        .map(|key| {
            let base = abi::CURVE_KEYS as usize + key * abi::CURVE_KEY_WORDS as usize;
            let color = abi::CURVE_KEY_COLOR as usize;
            super::ParticleCurveKey {
                time: record[base + abi::CURVE_KEY_TIME as usize],
                size: record[base + abi::CURVE_KEY_SIZE as usize],
                color: Vec4::new(
                    record[base + color],
                    record[base + color + 1],
                    record[base + color + 2],
                    record[base + color + 3],
                ),
            }
        })
        .collect();
    let word = |base: u32, lane: usize| record[base as usize + lane];
    let (size, color) = reference::evaluate_look(
        fraction,
        (
            record[abi::SIZE_START as usize],
            record[abi::SIZE_END as usize],
        ),
        (
            Vec4::new(
                word(abi::COLOR_START, 0),
                word(abi::COLOR_START, 1),
                word(abi::COLOR_START, 2),
                word(abi::COLOR_START, 3),
            ),
            Vec4::new(
                word(abi::COLOR_END, 0),
                word(abi::COLOR_END, 1),
                word(abi::COLOR_END, 2),
                word(abi::COLOR_END, 3),
            ),
        ),
        &keys,
    );
    (
        record[abi::BIRTH as usize].to_bits(),
        Vec3::new(record[0], record[1], record[2]),
        size,
        color,
    )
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
fn trail_draw_stays_on_after_the_emitter_stops_asking() {
    // The live list keeps its history in the record: a disabled emitter or a
    // reset trail_length must not cut ribbons of particles still drawing.
    let trail = instance(ParticleEmitter {
        trail_length: 4,
        ..Default::default()
    });
    let mut state = ParticleState::default();
    state.update(std::slice::from_ref(&trail), ParticleSettings::default());
    assert!(state.draws_trail());
    let off = instance(ParticleEmitter {
        trail_length: 0,
        ..Default::default()
    });
    state.update(std::slice::from_ref(&off), ParticleSettings::default());
    assert!(state.draws_trail(), "the ribbon draw is sticky");
    // A state that never saw a trail records none.
    let mut fresh = ParticleState::default();
    fresh.update(std::slice::from_ref(&off), ParticleSettings::default());
    assert!(!fresh.draws_trail());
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
fn gpu_parity_particles_match_the_cpu_reference() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let emitter = ParticleEmitter {
        spawn_rate: 60.0,
        lifetime: [5.0, 5.0],
        speed: [0.5, 0.5],
        size: [0.1, 0.1],
        // Unsorted on purpose: the emitter sanitizes the keys before packing.
        curve: vec![
            super::ParticleCurveKey {
                time: 0.7,
                size: 0.2,
                color: Vec4::new(0.0, 0.0, 1.0, 0.25),
            },
            super::ParticleCurveKey {
                time: 0.25,
                size: 0.4,
                color: Vec4::new(1.0, 0.0, 0.0, 0.75),
            },
        ],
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
    // (birth, position, size at the age fraction, colour at the age fraction)
    let mut records: Vec<(u32, Vec3, f32, Vec4)> = (0..count as usize)
        .map(|index| {
            let base = index * abi::RECORD_WORDS as usize;
            record_look(&words[base..base + abi::RECORD_WORDS as usize])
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
        args[abi::ARGS_TRAIL_VERTEX_COUNT as usize],
        abi::TRAIL_VERTEX_COUNT,
        "the ribbon strip has two vertices per history point"
    );
    assert_eq!(args[abi::ARGS_TRAIL_INSTANCE_COUNT as usize], count);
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
        reference::push_trail(&mut particle);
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
fn gpu_parity_distinct_emitter_textures_sample_their_own_tiles() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    use crate::renderer::MaterialIdx;

    let first = draw_atlas_frame(
        &device,
        &queue,
        two_sprite_atlas(&device, &queue),
        Some(MaterialIdx::from_raw(1)),
    );
    assert!(
        target_alpha(&first, 8, 32) > 0.1,
        "tile 1 left is white: the emitter samples its own texture"
    );
    assert_eq!(target_alpha(&first, 56, 32), 0.0, "tile 1 right is clear");

    let second = draw_atlas_frame(
        &device,
        &queue,
        two_sprite_atlas(&device, &queue),
        Some(MaterialIdx::from_raw(2)),
    );
    assert_eq!(target_alpha(&second, 8, 32), 0.0, "tile 2 left is clear");
    assert!(target_alpha(&second, 56, 32) > 0.1, "tile 2 right is white");

    let fallback = draw_atlas_frame(&device, &queue, two_sprite_atlas(&device, &queue), None);
    assert_eq!(
        target_alpha(&fallback, 8, 32),
        0.0,
        "an emitter without a texture uses the frame-level tile 0 (clear left)"
    );
    assert!(
        target_alpha(&fallback, 56, 32) > 0.1,
        "the frame-level tile 0 is white right"
    );
}

/// 4×4 base-colour image with two clean columns per half, so the linear
/// sampler never blends across the middle at the readback probe points.
fn half_sprite_image(
    left: [u8; 4],
    right: [u8; 4],
) -> ornis_assets::material_images::MaterialImages {
    use ornis_texture::{CpuImage, TextureImage};
    let mut pixels = Vec::new();
    for _ in 0..4 {
        pixels.extend_from_slice(&left);
        pixels.extend_from_slice(&left);
        pixels.extend_from_slice(&right);
        pixels.extend_from_slice(&right);
    }
    ornis_assets::material_images::MaterialImages {
        base_color: Some(TextureImage::Rgba8(
            CpuImage::from_rgba8(4, 4, pixels).expect("4x4 image"),
        )),
        ..Default::default()
    }
}

/// One static particle from a covering billboard placed at `origin`.
fn sprite_emitter(
    entity: u32,
    texture: Option<crate::renderer::MaterialIdx>,
    sub_emitter: Option<SubEmitter>,
    origin: Vec3,
    extent: f32,
) -> EmitterInstance {
    EmitterInstance::placed(
        Entity::new(entity),
        ParticleEmitter {
            spawn_rate: 0.0,
            burst: 1,
            lifetime: [10.0, 10.0],
            speed: [0.0, 0.0],
            size: [extent, extent],
            color_start: Vec4::ONE,
            color_end: Vec4::ONE,
            blend: super::ParticleBlend::Alpha,
            style: ParticleStyle::Billboard,
            texture,
            sub_emitter,
            max_particles: 16,
            seed: 5,
            ..Default::default()
        },
        origin,
        Quat::IDENTITY,
    )
}

/// Target, depth and camera shared by the real-atlas frame sequence.
struct AtlasFrameHarness {
    target: wgpu::Texture,
    target_view: wgpu::TextureView,
    depth_view: wgpu::TextureView,
    camera: ParticleCamera,
    settings: ParticleSettings,
}

impl AtlasFrameHarness {
    fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let (target, target_view) = target_texture(device);
        let (_depth, depth_view) = depth_texture(device);
        clear_depth(device, queue, &depth_view, abi::DEPTH_CLEAR);
        Self {
            target,
            target_view,
            depth_view,
            camera: ParticleCamera::from_uniform(&camera_uniform()),
            settings: ParticleSettings {
                dt: 1.0 / 60.0,
                gravity: Vec3::ZERO,
                ..Default::default()
            },
        }
    }

    /// Clears the target, steps `state` and draws `emitters`, then reads back.
    fn draw(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        state: &mut ParticleState,
        emitters: &[EmitterInstance],
    ) -> Vec<u16> {
        clear_target(device, queue, &self.target_view);
        state.update(emitters, self.settings);
        submit_frame(
            device,
            queue,
            state,
            &self.camera,
            &self.depth_view,
            &self.target_view,
        );
        read_target(device, queue, &self.target)
    }
}

/// Frame texture (clear/white), two mirrored sprites, a sub-emitter sprite
/// and a later newcomer sprite.
fn real_atlas_images() -> [ornis_assets::material_images::MaterialImages; 5] {
    [
        half_sprite_image(SPRITE_CLEAR, SPRITE_WHITE),
        half_sprite_image(SPRITE_WHITE, SPRITE_CLEAR),
        half_sprite_image(SPRITE_WHITE, SPRITE_CLEAR),
        half_sprite_image(SPRITE_CLEAR, SPRITE_WHITE),
        half_sprite_image(SPRITE_CLEAR, SPRITE_WHITE),
    ]
}

/// Left and right half-screen emitters with their own sprites; the right one
/// also carries a sub-emitter texture.
fn real_atlas_emitter_pair() -> (EmitterInstance, EmitterInstance) {
    use crate::renderer::MaterialIdx;
    let half = screen_cover() * 0.5;
    let left = sprite_emitter(
        1,
        Some(MaterialIdx::from_raw(1)),
        None,
        Vec3::new(-half, 0.0, 0.0),
        half,
    );
    let sub = SubEmitter {
        on: SubEmitterEvent::Death,
        count: 1,
        emitter: Box::new(ParticleEmitter {
            spawn_rate: 0.0,
            lifetime: [10.0, 10.0],
            speed: [0.0, 0.0],
            size: [half, half],
            blend: super::ParticleBlend::Alpha,
            texture: Some(MaterialIdx::from_raw(3)),
            seed: 9,
            ..Default::default()
        }),
    };
    let mut right = sprite_emitter(
        2,
        Some(MaterialIdx::from_raw(2)),
        Some(sub),
        Vec3::new(half, 0.0, 0.0),
        half,
    );
    // The parent dies on the first simulation step so its child actually
    // spawns on the `Death` event and renders with the sub-emitter's tile.
    right.emitter.lifetime = [0.02, 0.02];
    (left, right)
}

#[test]
fn gpu_parity_real_atlas_two_emitters_and_emitter_set_change() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    use crate::particles::sprite_atlas::ParticleSpriteBindings;
    use crate::renderer::MaterialIdx;

    let images = real_atlas_images();
    let (left, right) = real_atlas_emitter_pair();
    let frame_one = [left, right.clone()];
    let mut first_bindings = ParticleSpriteBindings::default();
    let first = crate::particles::sprite_atlas::build_particle_sprite_atlas_from_images(
        &device,
        &queue,
        &images,
        &frame_one,
        Some(MaterialIdx::from_raw(0)),
        &mut first_bindings,
    )
    .expect("real packing of two emitters and a sub-emitter");
    let slot_left = first.slot_map[&MaterialIdx::from_raw(1)];
    let slot_right = first.slot_map[&MaterialIdx::from_raw(2)];
    let slot_sub = first.slot_map[&MaterialIdx::from_raw(3)];
    assert_ne!(slot_left, slot_right);
    assert_ne!(slot_right, slot_sub);
    let right_tile = first.slots[slot_right as usize];

    let harness = AtlasFrameHarness::new(&device, &queue);
    let mut state = ParticleState::default();
    state.atlas = Some(first);
    let words = harness.draw(&device, &queue, &mut state, &frame_one);
    assert!(
        target_alpha(&words, 8, 32) > 0.1,
        "left emitter samples its own white-left packed tile"
    );
    assert_eq!(
        target_alpha(&words, 24, 32),
        0.0,
        "left tile is clear right"
    );
    assert!(
        target_alpha(&words, 40, 32) > 0.1,
        "right emitter samples its own white-left packed tile in the same frame"
    );
    assert_eq!(
        target_alpha(&words, 56, 32),
        0.0,
        "right tile is clear right"
    );
    // Step two more frames: the short-lived parent's particles die, its
    // `Death` event spawns the child, and the child draws with the
    // sub-emitter's own mirrored sprite (clear left, white right), distinct
    // from the parent's white-left / clear-right tile.
    let _ = harness.draw(&device, &queue, &mut state, &frame_one);
    let words = harness.draw(&device, &queue, &mut state, &frame_one);
    assert_eq!(
        target_alpha(&words, 40, 32),
        0.0,
        "the sub-emitter child's left half is clear"
    );
    assert!(
        target_alpha(&words, 56, 32) > 0.1,
        "the sub-emitter child actually spawned and painted its own white-right tile"
    );

    // Frame two: the left emitter disappears and a newcomer with the opposite
    // sprite takes its place. The live right-emitter particles must keep
    // sampling their pinned tile instead of the newcomer's or frame tile 0.
    let mut newcomer = sprite_emitter(
        3,
        Some(MaterialIdx::from_raw(4)),
        None,
        Vec3::new(-screen_cover() * 0.5, 0.0, 0.0),
        screen_cover() * 0.5,
    );
    // Only its atlas slot matters: no new particle is spawned so the left half
    // keeps showing the previous emitter's still-live particle.
    newcomer.emitter.burst = 0;
    let frame_two = [newcomer, right];
    let second = crate::particles::sprite_atlas::build_particle_sprite_atlas_from_images(
        &device,
        &queue,
        &images,
        &frame_two,
        Some(MaterialIdx::from_raw(0)),
        &mut first_bindings,
    )
    .expect("packs pinned slots plus the newcomer");
    assert_eq!(second.slot_map[&MaterialIdx::from_raw(2)], slot_right);
    assert_eq!(second.slot_map[&MaterialIdx::from_raw(3)], slot_sub);
    assert_eq!(second.slots[slot_right as usize], right_tile);
    assert_eq!(
        second.slot_map[&MaterialIdx::from_raw(4)],
        4,
        "the newcomer gets a fresh slot instead of reusing a pinned one"
    );
    state.atlas = Some(second);
    let words = harness.draw(&device, &queue, &mut state, &frame_two);
    assert!(
        target_alpha(&words, 8, 32) > 0.1,
        "the removed emitter's live particle still samples its pinned tile"
    );
    assert_eq!(
        target_alpha(&words, 24, 32),
        0.0,
        "pinned left tile is clear right"
    );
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
fn gpu_parity_colour_curve_follows_an_interior_key() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    // Two frames of dt 0.25 on a lifetime of 0.5 put the particle at age
    // fraction 0.5, exactly the interior key: the profile is green there
    // while the linear white endpoint pair would still be white.
    let emitter = ParticleEmitter {
        spawn_rate: 0.0,
        burst: 1,
        lifetime: [0.5, 0.5],
        speed: [0.0, 0.0],
        size: [screen_cover(), screen_cover()],
        color_start: Vec4::ONE,
        color_end: Vec4::ONE,
        curve: vec![super::ParticleCurveKey {
            time: 0.5,
            size: screen_cover(),
            color: Vec4::new(0.0, 1.0, 0.0, 1.0),
        }],
        blend: super::ParticleBlend::Alpha,
        max_particles: 16,
        seed: 5,
        ..Default::default()
    };
    let words = draw_stepped_frame(&device, &queue, emitter, 0.25);
    let red = target_lane(&words, 32, 32, 0);
    let green = target_lane(&words, 32, 32, 1);
    assert!(green > 0.9, "the interior key colours the sprite: {green}");
    assert!(red < 0.1, "the linear endpoint pair is overridden: {red}");
}

#[test]
fn gpu_parity_colour_curve_interpolates_between_keys() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    // Age fraction 0.5 lies strictly between the keys at 0.25 and 0.75: the
    // draw must run the interpolation branch, not land on a key. The CPU
    // reference evaluates the same piecewise-linear profile; the endpoint
    // pair alone would give white.
    let start = Vec4::ONE;
    let end = Vec4::ONE;
    let red = super::ParticleCurveKey {
        time: 0.25,
        size: screen_cover(),
        color: Vec4::new(1.0, 0.0, 0.0, 1.0),
    };
    let blue = super::ParticleCurveKey {
        time: 0.75,
        color: Vec4::new(0.0, 0.0, 1.0, 1.0),
        ..red
    };
    let keys = [red, blue];
    let emitter = ParticleEmitter {
        spawn_rate: 0.0,
        burst: 1,
        lifetime: [0.5, 0.5],
        speed: [0.0, 0.0],
        size: [screen_cover(), screen_cover()],
        color_start: start,
        color_end: end,
        curve: keys.to_vec(),
        blend: super::ParticleBlend::Alpha,
        max_particles: 16,
        seed: 5,
        ..Default::default()
    };
    let words = draw_stepped_frame(&device, &queue, emitter, 0.25);
    let (_, expected) =
        reference::evaluate_look(0.5, (screen_cover(), screen_cover()), (start, end), &keys);
    // The centre pixel has full coverage (radial mask ~ 1, no depth fade), so
    // each lane is the curve value up to half-float rounding.
    for lane in 0..3 {
        let got = target_lane(&words, 32, 32, lane);
        assert!(
            (got - expected[lane]).abs() < 1.0e-2,
            "lane {lane} between keys: {got} vs {}",
            expected[lane]
        );
    }
}

#[test]
fn gpu_parity_size_curve_follows_an_interior_key() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    // Same timing: the interior key collapses the quad at age fraction 0.5,
    // where the covering endpoint pair would fill the target.
    let covering = ParticleEmitter {
        spawn_rate: 0.0,
        burst: 1,
        lifetime: [0.5, 0.5],
        speed: [0.0, 0.0],
        size: [screen_cover(), screen_cover()],
        color_start: Vec4::ONE,
        color_end: Vec4::ONE,
        blend: super::ParticleBlend::Alpha,
        max_particles: 16,
        seed: 5,
        ..Default::default()
    };
    let linear = draw_stepped_frame(&device, &queue, covering.clone(), 0.25);
    assert!(
        target_alpha(&linear, 32, 32) > 0.9,
        "the covering endpoints fill the target"
    );
    let curved = draw_stepped_frame(
        &device,
        &queue,
        ParticleEmitter {
            curve: vec![super::ParticleCurveKey {
                time: 0.5,
                size: 0.0,
                color: Vec4::ONE,
            }],
            ..covering
        },
        0.25,
    );
    let curved_alpha = target_alpha(&curved, 32, 32);
    assert!(
        curved_alpha < 1.0e-3,
        "the interior key collapses the sprite: {curved_alpha}"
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

/// Frames the trail tests run: one spawn plus eight pushes, so the ninth
/// frame wraps the ring head from the last slot back to `0`.
const TRAIL_FRAMES: u32 = 9;
/// Frame step of the trail tests.
const TRAIL_DT: f32 = 0.05;

/// One particle moving along +X, spawned on the first frame; `trail` is the
/// emitter's history length in points.
fn trail_emitter(trail: u32) -> ParticleEmitter {
    ParticleEmitter {
        spawn_rate: 0.0,
        burst: 1,
        lifetime: [10.0, 10.0],
        speed: [2.0, 2.0],
        direction: Vec3::X,
        spread_degrees: 0.0,
        size: [0.05, 0.05],
        color_start: Vec4::ONE,
        color_end: Vec4::ONE,
        blend: super::ParticleBlend::Alpha,
        max_particles: 16,
        seed: 5,
        trail_length: trail,
        ..Default::default()
    }
}

/// Frame settings of the trail tests: no gravity, a fixed step.
fn trail_settings() -> ParticleSettings {
    ParticleSettings {
        dt: TRAIL_DT,
        gravity: Vec3::ZERO,
        ..Default::default()
    }
}

/// Number of target texels with a non-zero alpha.
fn lit_pixels(words: &[u16]) -> usize {
    words
        .chunks_exact(4)
        .filter(|texel| half_to_f32(texel[3]) > 0.0)
        .count()
}

/// Leftmost lit column of the target (`TARGET_SIDE` when nothing drew).
fn leftmost_lit(words: &[u16]) -> usize {
    let mut left = TARGET_SIDE;
    for y in 0..TARGET_SIDE {
        for x in 0..TARGET_SIDE {
            if half_to_f32(words[(y * TARGET_SIDE + x) * 4 + 3]) > 0.0 && x < left {
                left = x;
            }
        }
    }
    left
}

/// Alpha-weighted mean column of the target.
fn centroid_x(words: &[u16]) -> f32 {
    let mut weight = 0.0;
    let mut sum = 0.0;
    for y in 0..TARGET_SIDE {
        for x in 0..TARGET_SIDE {
            let alpha = half_to_f32(words[(y * TARGET_SIDE + x) * 4 + 3]);
            weight += alpha;
            sum += alpha * x as f32;
        }
    }
    if weight > 0.0 { sum / weight } else { 0.0 }
}

#[test]
fn gpu_parity_trail_covers_more_pixels_along_the_path() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let camera = ParticleCamera::from_uniform(&camera_uniform());
    let (_depth, depth_view) = depth_texture(&device);
    clear_depth(&device, &queue, &depth_view, abi::DEPTH_CLEAR);
    // The history needs several frames, but only the last frame is drawn into
    // a cleared target: earlier frames would stack the same head sprite along
    // the path and hide what the ribbon adds.
    let render = |trail: u32| -> Vec<u16> {
        let (target, target_view) = target_texture(&device);
        let placed = instance(trail_emitter(trail));
        let mut state = ParticleState::default();
        for _ in 0..TRAIL_FRAMES - 1 {
            state.update(std::slice::from_ref(&placed), trail_settings());
            submit_frame(
                &device,
                &queue,
                &mut state,
                &camera,
                &depth_view,
                &target_view,
            );
        }
        clear_target(&device, &queue, &target_view);
        state.update(std::slice::from_ref(&placed), trail_settings());
        submit_frame(
            &device,
            &queue,
            &mut state,
            &camera,
            &depth_view,
            &target_view,
        );
        read_target(&device, &queue, &target)
    };
    let plain = render(0);
    let trailed = render(abi::MAX_TRAIL_POINTS);
    assert!(lit_pixels(&plain) > 0, "the head sprite draws");
    assert!(
        lit_pixels(&trailed) > lit_pixels(&plain),
        "the ribbon covers more than the head: {} vs {}",
        lit_pixels(&trailed),
        lit_pixels(&plain)
    );
    // The particle moves +X (screen right) from the origin, so the history
    // extends left of the head sprite and pulls the centroid back.
    assert!(
        leftmost_lit(&trailed) + 6 < leftmost_lit(&plain),
        "the trail reaches back to the spawn: {} vs {}",
        leftmost_lit(&trailed),
        leftmost_lit(&plain)
    );
    assert!(
        centroid_x(&trailed) < centroid_x(&plain),
        "the lit pixels follow the trajectory: {} vs {}",
        centroid_x(&trailed),
        centroid_x(&plain)
    );
}

#[test]
fn gpu_parity_mesh_trail_covers_more_pixels_along_the_path() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let camera = ParticleCamera::from_uniform(&camera_uniform());
    let (_depth, depth_view) = depth_texture(&device);
    clear_depth(&device, &queue, &depth_view, abi::DEPTH_CLEAR);
    let mesh = crate::mesh::create_sphere(&device, 0.5, 16, 12);
    // Same staging as the billboard trail test: the history builds over the
    // earlier frames and only the final frame is drawn into a cleared target,
    // so the head mesh cannot stack along the path and hide the ribbon.
    let render = |trail: u32| -> Vec<u16> {
        let (target, target_view) = target_texture(&device);
        let placed = instance(ParticleEmitter {
            style: ParticleStyle::Mesh,
            ..trail_emitter(trail)
        });
        let mut state = ParticleState::default();
        for _ in 0..TRAIL_FRAMES - 1 {
            state.update(std::slice::from_ref(&placed), trail_settings());
            submit_frame_with_mesh(
                &device,
                &queue,
                &mut state,
                &camera,
                &depth_view,
                &target_view,
                Some(&mesh),
            );
        }
        clear_target(&device, &queue, &target_view);
        state.update(std::slice::from_ref(&placed), trail_settings());
        submit_frame_with_mesh(
            &device,
            &queue,
            &mut state,
            &camera,
            &depth_view,
            &target_view,
            Some(&mesh),
        );
        read_target(&device, &queue, &target)
    };
    let plain = render(0);
    let trailed = render(abi::MAX_TRAIL_POINTS);
    assert!(lit_pixels(&plain) > 0, "the mesh head draws");
    assert!(
        lit_pixels(&trailed) > lit_pixels(&plain),
        "the mesh ribbon covers more than the head: {} vs {}",
        lit_pixels(&trailed),
        lit_pixels(&plain)
    );
    assert!(
        leftmost_lit(&trailed) + 6 < leftmost_lit(&plain),
        "the mesh trail reaches back to the spawn: {} vs {}",
        leftmost_lit(&trailed),
        leftmost_lit(&plain)
    );
    assert!(
        centroid_x(&trailed) < centroid_x(&plain),
        "the mesh trail follows the trajectory: {} vs {}",
        centroid_x(&trailed),
        centroid_x(&plain)
    );
}

#[test]
fn gpu_parity_trail_history_matches_the_cpu_reference() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let camera = ParticleCamera::from_uniform(&camera_uniform());
    let (_target, target_view) = target_texture(&device);
    let (_depth, depth_view) = depth_texture(&device);
    clear_depth(&device, &queue, &depth_view, abi::DEPTH_CLEAR);
    let placed = instance(trail_emitter(abi::MAX_TRAIL_POINTS));
    let settings = trail_settings();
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
        TRAIL_FRAMES,
    );
    let capacity = state.gpu().expect("particle gpu resources").capacity();
    let (words, count) = read_list(&device, &queue, &state);
    assert_eq!(count, 1, "one burst particle");
    let mut expected = simulate(
        &placed.emitter,
        placed.origin,
        placed.direction,
        settings,
        camera.position,
        camera.forward,
        capacity,
        TRAIL_FRAMES,
    );
    assert_eq!(expected.len(), 1, "the reference spawned one particle");
    let particle = expected.swap_remove(0);
    let record = &words[..abi::RECORD_WORDS as usize];
    assert_eq!(
        record[abi::TRAIL_LENGTH as usize] as u32,
        particle.trail_length
    );
    assert_eq!(
        record[abi::TRAIL_COUNT as usize] as u32,
        particle.trail_count,
        "both sides recorded the same history length"
    );
    assert_eq!(
        record[abi::TRAIL_HEAD as usize] as u32,
        particle.trail_head,
        "both sides wrapped the ring at the same entry"
    );
    assert_eq!(
        particle.trail_head, 0,
        "nine frames wrap the head from the last slot to 0"
    );
    assert_eq!(particle.trail_count, abi::MAX_TRAIL_POINTS);
    for word in 0..abi::TRAIL_WORDS as usize {
        let gpu = record[abi::TRAIL_BASE as usize + word];
        let cpu = particle.trail[word];
        assert!(
            (gpu - cpu).abs() < 2.0e-3,
            "trail word {word}: {gpu} vs {cpu}"
        );
    }
}

/// Probe column of the depth-order tests: on the ribbon, away from the head.
const ORDER_PROBE: usize = 38;

/// The four half-float lanes of target pixel `(x, y)`.
fn target_texel(words: &[u16], x: usize, y: usize) -> (f32, f32, f32, f32) {
    let base = (y * TARGET_SIDE + x) * 4;
    (
        half_to_f32(words[base]),
        half_to_f32(words[base + 1]),
        half_to_f32(words[base + 2]),
        half_to_f32(words[base + 3]),
    )
}

#[test]
fn gpu_parity_trail_and_sprite_composite_in_depth_order() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let camera = ParticleCamera::from_uniform(&camera_uniform());
    let (_depth, depth_view) = depth_texture(&device);
    clear_depth(&device, &queue, &depth_view, abi::DEPTH_CLEAR);
    let red = Vec4::new(1.0, 0.0, 0.0, 1.0);
    let green = Vec4::new(0.0, 1.0, 0.0, 1.0);
    let trail = ParticleEmitter {
        spawn_rate: 0.0,
        burst: 1,
        lifetime: [10.0, 10.0],
        speed: [2.0, 2.0],
        direction: Vec3::X,
        spread_degrees: 0.0,
        size: [0.05, 0.05],
        color_start: red,
        color_end: red,
        blend: super::ParticleBlend::Alpha,
        max_particles: 16,
        seed: 5,
        trail_length: abi::MAX_TRAIL_POINTS,
        ..Default::default()
    };
    let sprite = ParticleEmitter {
        spawn_rate: 0.0,
        burst: 1,
        lifetime: [10.0, 10.0],
        speed: [0.0, 0.0],
        size: [0.8, 0.8],
        color_start: green,
        color_end: green,
        blend: super::ParticleBlend::Alpha,
        max_particles: 16,
        seed: 6,
        ..Default::default()
    };
    let settings = trail_settings();
    // Runs the history frames, then clears and draws one frame so the target
    // holds exactly the final draw (the head sprites of earlier frames would
    // otherwise cover the probe along the path).
    let render = |trail_at: Vec3, sprite_at: Vec3| -> Vec<u16> {
        let (target, target_view) = target_texture(&device);
        let emitters = [
            EmitterInstance::placed(Entity::new(1), trail.clone(), trail_at, Quat::IDENTITY),
            EmitterInstance::placed(Entity::new(2), sprite.clone(), sprite_at, Quat::IDENTITY),
        ];
        let mut state = ParticleState::default();
        for _ in 0..TRAIL_FRAMES - 1 {
            state.update(&emitters, settings);
            submit_frame(
                &device,
                &queue,
                &mut state,
                &camera,
                &depth_view,
                &target_view,
            );
        }
        clear_target(&device, &queue, &target_view);
        state.update(&emitters, settings);
        submit_frame(
            &device,
            &queue,
            &mut state,
            &camera,
            &depth_view,
            &target_view,
        );
        read_target(&device, &queue, &target)
    };
    // Near trail over a far sprite: the ribbon must win the probe.
    let words = render(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0));
    let (red_lane, green_lane, _, alpha) = target_texel(&words, ORDER_PROBE, 32);
    assert!(alpha > 0.5, "the probe is covered: {alpha}");
    assert!(
        red_lane > green_lane,
        "the near ribbon composites over the far sprite: red {red_lane} vs green {green_lane}"
    );
    // Far trail under a near sprite: the sprite must win the probe.
    let words = render(Vec3::new(0.0, 0.0, -1.0), Vec3::ZERO);
    let (red_lane, green_lane, _, alpha) = target_texel(&words, ORDER_PROBE, 32);
    assert!(alpha > 0.5, "the probe is covered: {alpha}");
    assert!(
        green_lane > red_lane,
        "the near sprite composites over the far ribbon: green {green_lane} vs red {red_lane}"
    );
}

#[test]
fn gpu_parity_args_windows_partition_the_list() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let camera = ParticleCamera::from_uniform(&camera_uniform());
    let (_target, target_view) = target_texture(&device);
    let (_depth, depth_view) = depth_texture(&device);
    clear_depth(&device, &queue, &depth_view, abi::DEPTH_CLEAR);
    let mesh = crate::mesh::create_quad(&device, [1.0, 1.0]);
    // An alpha trail emitter of each draw style: billboard and ribbon records
    // interleave, and a mesh-only emitter must publish the same rank windows
    // for its ribbon and mesh head.
    for (style, shared_mesh) in [
        (ParticleStyle::Billboard, None),
        (ParticleStyle::Mesh, Some(&mesh)),
    ] {
        let placed = instance(ParticleEmitter {
            spawn_rate: 400.0,
            lifetime: [10.0, 10.0],
            speed: [0.2, 0.2],
            blend: super::ParticleBlend::Alpha,
            style,
            max_particles: 128,
            seed: 7,
            trail_length: abi::MAX_TRAIL_POINTS,
            ..Default::default()
        });
        let settings = trail_settings();
        let mut state = ParticleState::default();
        for _ in 0..4 {
            state.update(std::slice::from_ref(&placed), settings);
            submit_frame_with_mesh(
                &device,
                &queue,
                &mut state,
                &camera,
                &depth_view,
                &target_view,
                shared_mesh,
            );
        }
        let args_bytes = crate::read_bytes_back(
            &device,
            &queue,
            state.gpu().expect("particle gpu resources").args(),
            abi::ARGS_WORDS as u64 * 4,
        )
        .expect("args readback");
        let args: &[u32] = bytemuck::cast_slice(&args_bytes);
        let live: u32 = (0..abi::DRAW_WINDOWS)
            .map(|window| {
                let base = (window * abi::ARGS_WINDOW_WORDS) as usize;
                args[base + abi::ARGS_INSTANCE_COUNT as usize]
            })
            .sum();
        assert!(live > 0, "the {style:?} trail emitter spawned");
        let bucket = live.div_ceil(abi::DRAW_WINDOWS);
        let mut total = 0;
        for window in 0..abi::DRAW_WINDOWS {
            let base = (window * abi::ARGS_WINDOW_WORDS) as usize;
            let start = args[base + abi::ARGS_FIRST_INSTANCE as usize];
            let count = args[base + abi::ARGS_INSTANCE_COUNT as usize];
            assert_eq!(
                args[base + abi::ARGS_TRAIL_INSTANCE_COUNT as usize],
                count,
                "window {window}: the ribbon covers the {style:?} ranks"
            );
            assert_eq!(
                args[base + abi::ARGS_INDEX_INSTANCE_COUNT as usize],
                count,
                "window {window}: the mesh covers the {style:?} ranks"
            );
            assert_eq!(start, window * bucket, "window {window} starts at its rank");
            let expected = live.saturating_sub(start).min(bucket);
            assert_eq!(count, expected, "window {window} holds its ranks");
            total += count;
        }
        assert_eq!(total, live, "the windows partition the live list");
    }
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

/// The counter words of the last recording: both list counts and the event
/// ring cursor/drops.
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

/// The event entry at `slot` of the last recording: `(kind, birth, owner,
/// position, age)`.
fn read_event(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    state: &ParticleState,
    slot: u32,
) -> (u32, u32, u32, Vec3, f32) {
    let gpu = state.gpu().expect("particle gpu resources");
    let bytes = crate::read_bytes_back(
        device,
        queue,
        gpu.events(),
        abi::EVENT_CAPACITY as u64 * abi::EVENT_WORDS as u64 * 4,
    )
    .expect("event readback");
    let words: &[f32] = bytemuck::cast_slice(&bytes);
    let base = (slot * abi::EVENT_WORDS) as usize;
    (
        words[base + abi::EVENT_KIND as usize] as u32,
        words[base + abi::EVENT_BIRTH as usize].to_bits(),
        words[base + abi::EVENT_OWNER as usize] as u32,
        Vec3::new(
            words[base + abi::EVENT_POSITION as usize],
            words[base + abi::EVENT_POSITION as usize + 1],
            words[base + abi::EVENT_POSITION as usize + 2],
        ),
        words[base + abi::EVENT_AGE as usize],
    )
}

/// The parent emitter of the sub-emitter tests: one particle, killed by age.
fn dying_parent(sub: SubEmitter) -> ParticleEmitter {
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

#[test]
fn gpu_parity_without_sub_emitter_records_no_events() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let camera = ParticleCamera::from_uniform(&camera_uniform());
    let (_target, target_view) = target_texture(&device);
    let (_depth, depth_view) = depth_texture(&device);
    let placed = instance(ParticleEmitter {
        spawn_rate: 120.0,
        lifetime: [0.02, 0.02],
        max_particles: 32,
        ..Default::default()
    });
    let settings = ParticleSettings {
        dt: 1.0 / 60.0,
        gravity: Vec3::ZERO,
        ..Default::default()
    };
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
        4,
    );
    let counters = read_counters(&device, &queue, &state);
    assert_eq!(
        counters[abi::EVENT_HEAD as usize],
        0,
        "a frame without sub-emitters writes no event"
    );
    assert_eq!(counters[abi::EVENT_DROPS as usize], 0);
}

#[test]
fn gpu_parity_sub_emitter_spawns_children_on_death() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let camera = ParticleCamera::from_uniform(&camera_uniform());
    let (_target, target_view) = target_texture(&device);
    let (_depth, depth_view) = depth_texture(&device);
    clear_depth(&device, &queue, &depth_view, abi::DEPTH_CLEAR);
    let child = ParticleEmitter {
        spawn_rate: 0.0,
        lifetime: [10.0, 10.0],
        speed: [1.0, 1.0],
        spread_degrees: 180.0,
        size: [0.1, 0.1],
        max_particles: 16,
        seed: 9,
        ..Default::default()
    };
    // Off the world origin: the child must spawn at the event position, not
    // at a zero origin the parent's placement could hide.
    let origin = Vec3::new(1.5, -2.0, 0.5);
    let placed = EmitterInstance::placed(
        Entity::new(1),
        dying_parent(SubEmitter {
            on: SubEmitterEvent::Death,
            count: 3,
            emitter: Box::new(child.clone()),
        }),
        origin,
        Quat::IDENTITY,
    );
    let settings = ParticleSettings {
        dt: 1.0 / 60.0,
        gravity: Vec3::ZERO,
        ..Default::default()
    };
    let mut state = ParticleState::default();
    let mut measured: Option<(Vec<f32>, u32)> = None;
    for _ in 0..8 {
        state.update(std::slice::from_ref(&placed), settings);
        submit_frame(
            &device,
            &queue,
            &mut state,
            &camera,
            &depth_view,
            &target_view,
        );
        let (words, live) = read_list(&device, &queue, &state);
        if live >= 3 {
            measured = Some((words, live));
            break;
        }
    }
    let (words, count) = measured.expect("the dying parent spawned children");
    assert_eq!(count, 3, "three children of one death");
    let (kind, event_birth, event_owner, event_position, event_age) =
        read_event(&device, &queue, &state, 0);
    assert_eq!(kind, abi::EVENT_DEATH);
    assert_eq!(event_birth, 0);
    assert_eq!(event_owner, 0, "the event belongs to the parent emitter");
    assert!(
        (event_position - origin).length() < 1.0e-5,
        "the event sits at the parent ({event_position:?}), not the world origin"
    );
    // One parent emitter: its child owner id starts at the child base.
    let child_owner = super::SUB_EMITTER_OWNER_BASE;
    let first_birth = reference::sub_emitter_birth(event_birth, child_owner, kind, event_age, 0);
    let child_seed =
        reference::sub_emitter_seed(child.seed, event_birth, child_owner, kind, event_age);
    assert_ne!(
        child_seed, child.seed,
        "the event tag mixes into the child seed even from birth 0"
    );
    let child_input = reference::SpawnInput {
        seed: child_seed,
        ..reference::SpawnInput::new(
            &child,
            event_position,
            Vec3::Y,
            camera.position,
            camera.forward,
        )
    };
    assert_death_children(&words, count, &child_input, first_birth, child_owner);
    // The same child fields and birth under the parent's seed hash differently:
    // the child seed is not the parent's.
    let parent_seeded = reference::SpawnInput {
        seed: placed.emitter.seed,
        ..child_input
    };
    let as_parent = reference::spawn(&parent_seeded, first_birth);
    let as_child = reference::spawn(&child_input, first_birth);
    assert_ne!(
        as_parent.velocity, as_child.velocity,
        "a child does not reuse its parent's seed"
    );
}

/// Checks the children of one death event against the reference: sorted by
/// birth, the birth sequence starts at the event tag, each record is the
/// spawn of its birth under the event-mixed seed, and every owner is the
/// child id.
fn assert_death_children(
    words: &[f32],
    count: u32,
    child_input: &reference::SpawnInput,
    first_birth: u32,
    child_owner: u32,
) {
    // The ring order is not deterministic, so the list slots are not in birth
    // order: compare the records sorted by birth id.
    let mut records: Vec<(u32, Vec3, Vec3, u32)> = (0..count as usize)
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
                words[base + abi::OWNER as usize] as u32,
            )
        })
        .collect();
    records.sort_by_key(|record| record.0);
    let mut births = Vec::new();
    for (index, (birth, position, velocity, owner)) in records.iter().enumerate() {
        births.push(*birth);
        let expected_birth = first_birth.wrapping_add(index as u32);
        assert_eq!(
            *birth, expected_birth,
            "the child birth is hashed from the event"
        );
        let expected = reference::spawn(child_input, *birth);
        assert!(
            (*position - expected.position).length() < 1.0e-5,
            "child {index} spawns at the event position: {position:?} vs {:?}",
            expected.position
        );
        assert!(
            (*velocity - expected.velocity).length() < 1.0e-5,
            "child {index} has the child seed: {velocity:?} vs {:?}",
            expected.velocity
        );
        assert_eq!(
            *owner, child_owner,
            "the child owner id is outside the parent range"
        );
    }
    births.sort_unstable();
    births.dedup();
    assert_eq!(births.len(), count as usize, "the children are distinct");
}

#[test]
fn gpu_parity_sub_emitter_spawns_on_collision() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let camera = ParticleCamera::from_uniform(&camera_uniform());
    let (_target, target_view) = target_texture(&device);
    let (_depth, depth_view) = depth_texture(&device);
    clear_depth(&device, &queue, &depth_view, COLLISION_DEPTH);
    let placed = instance(dying_parent(SubEmitter {
        on: SubEmitterEvent::Collision,
        count: 2,
        emitter: Box::new(ParticleEmitter {
            spawn_rate: 0.0,
            lifetime: [10.0, 10.0],
            max_particles: 16,
            seed: 9,
            ..Default::default()
        }),
    }));
    let settings = ParticleSettings {
        dt: 1.0 / 60.0,
        gravity: Vec3::ZERO,
        collision: ParticleCollision::Kill,
        ..Default::default()
    };
    let mut state = ParticleState::default();
    let mut measured: Option<u32> = None;
    for _ in 0..4 {
        state.update(std::slice::from_ref(&placed), settings);
        submit_frame(
            &device,
            &queue,
            &mut state,
            &camera,
            &depth_view,
            &target_view,
        );
        let (_, live) = read_list(&device, &queue, &state);
        if live >= 2 {
            measured = Some(live);
            break;
        }
    }
    assert_eq!(
        measured,
        Some(2),
        "the particle killed by the depth surface spawned two children"
    );
    let (kind, _, owner, _, _) = read_event(&device, &queue, &state, 0);
    assert_eq!(
        kind,
        abi::EVENT_COLLISION,
        "a depth kill records a collision event"
    );
    assert_eq!(owner, 0, "the event belongs to the parent emitter");
}

#[test]
fn gpu_parity_event_ring_counts_drops() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let camera = ParticleCamera::from_uniform(&camera_uniform());
    let (_target, target_view) = target_texture(&device);
    let (_depth, depth_view) = depth_texture(&device);
    clear_depth(&device, &queue, &depth_view, abi::DEPTH_CLEAR);
    // 400 spawns per frame, all dead the next frame: more events than the ring.
    let placed = instance(ParticleEmitter {
        spawn_rate: 24_000.0,
        lifetime: [0.001, 0.001],
        speed: [0.0, 0.0],
        max_particles: 400,
        seed: 1,
        sub_emitter: Some(SubEmitter {
            on: SubEmitterEvent::Death,
            count: 1,
            emitter: Box::new(ParticleEmitter {
                spawn_rate: 0.0,
                lifetime: [10.0, 10.0],
                max_particles: 16,
                ..Default::default()
            }),
        }),
        ..Default::default()
    });
    let settings = ParticleSettings {
        dt: 1.0 / 60.0,
        gravity: Vec3::ZERO,
        ..Default::default()
    };
    let mut state = ParticleState::default();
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
    let counters = read_counters(&device, &queue, &state);
    let head = counters[abi::EVENT_HEAD as usize];
    let drops = counters[abi::EVENT_DROPS as usize];
    assert!(
        head > abi::EVENT_CAPACITY,
        "the frame produced more events than the ring holds: {head}"
    );
    assert_eq!(
        drops,
        head - abi::EVENT_CAPACITY,
        "every event past the capacity is counted exactly once"
    );
    let (kind, birth, owner, position, age) = read_event(&device, &queue, &state, 0);
    assert_eq!(kind, abi::EVENT_DEATH);
    assert!(birth < 400, "a spawned parent's birth: {birth}");
    assert_eq!(owner, 0);
    assert_eq!(position, Vec3::ZERO, "the parents die where they spawned");
    assert!(age > 0.0, "the event carries the parent age: {age}");
}

/// The owner word of record `index` in a list readback.
fn record_owner(words: &[f32], index: usize) -> u32 {
    words[index * abi::RECORD_WORDS as usize + abi::OWNER as usize] as u32
}

#[test]
fn gpu_parity_mesh_sub_emitter_children_draw() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let camera = ParticleCamera::from_uniform(&camera_uniform());
    let (target, target_view) = target_texture(&device);
    let (_depth, depth_view) = depth_texture(&device);
    clear_depth(&device, &queue, &depth_view, abi::DEPTH_CLEAR);
    let mesh = crate::mesh::create_sphere(&device, 0.5, 16, 12);
    // The parent is a billboard that dies; the child is a mesh. The mesh
    // pipeline is only recorded when a drawn style is a mesh, and a gate that
    // looks at top-level emitters alone misses the child.
    let placed = instance(dying_parent(SubEmitter {
        on: SubEmitterEvent::Death,
        count: 1,
        emitter: Box::new(ParticleEmitter {
            spawn_rate: 0.0,
            lifetime: [10.0, 10.0],
            speed: [0.0, 0.0],
            size: [1.0, 1.0],
            color_start: Vec4::ONE,
            color_end: Vec4::ONE,
            blend: super::ParticleBlend::Alpha,
            style: ParticleStyle::Mesh,
            max_particles: 16,
            seed: 9,
            ..Default::default()
        }),
    }));
    let settings = ParticleSettings {
        dt: 1.0 / 60.0,
        gravity: Vec3::ZERO,
        ..Default::default()
    };
    let mut state = ParticleState::default();
    let mut words = Vec::new();
    for _ in 0..8 {
        clear_target(&device, &queue, &target_view);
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
        let (list, count) = read_list(&device, &queue, &state);
        let has_child = (0..count as usize)
            .any(|index| record_owner(&list, index) >= super::SUB_EMITTER_OWNER_BASE);
        if has_child {
            words = read_target(&device, &queue, &target);
            break;
        }
    }
    assert!(!words.is_empty(), "the dying parent spawned a mesh child");
    let brightest = words
        .chunks_exact(4)
        .map(|texel| half_to_f32(texel[3]))
        .fold(0.0f32, f32::max);
    assert!(
        brightest > 0.1,
        "the mesh child draws, brightest alpha {brightest}"
    );
}

#[test]
fn gpu_parity_owner_ids_stay_with_the_emitter_across_reordering() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let camera = ParticleCamera::from_uniform(&camera_uniform());
    let (_target, target_view) = target_texture(&device);
    let (_depth, depth_view) = depth_texture(&device);
    clear_depth(&device, &queue, &depth_view, abi::DEPTH_CLEAR);
    let settings = ParticleSettings {
        dt: 1.0 / 60.0,
        gravity: Vec3::ZERO,
        ..Default::default()
    };
    let emitter = |burst| ParticleEmitter {
        spawn_rate: 0.0,
        burst,
        lifetime: [10.0, 10.0],
        speed: [0.0, 0.0],
        max_particles: 16,
        seed: 1,
        ..Default::default()
    };
    let left =
        |burst| EmitterInstance::placed(Entity::new(1), emitter(burst), Vec3::ZERO, Quat::IDENTITY);
    let right = |burst| {
        EmitterInstance::placed(
            Entity::new(2),
            emitter(burst),
            Vec3::new(5.0, 0.0, 0.0),
            Quat::IDENTITY,
        )
    };
    let mut state = ParticleState::default();
    state.update(&[left(1), right(1)], settings);
    submit_frame(
        &device,
        &queue,
        &mut state,
        &camera,
        &depth_view,
        &target_view,
    );
    // The list order flips and both bursts re-arm: the new records must keep
    // the owner id assigned in the first frame, not the current index.
    state.update(&[right(2), left(2)], settings);
    submit_frame(
        &device,
        &queue,
        &mut state,
        &camera,
        &depth_view,
        &target_view,
    );
    let (words, count) = read_list(&device, &queue, &state);
    assert_eq!(count, 4, "two per emitter");
    for index in 0..count as usize {
        let x = words[index * abi::RECORD_WORDS as usize];
        let owner = record_owner(&words, index);
        if x < 2.5 {
            assert_eq!(owner, 0, "the left emitter keeps its id");
        } else {
            assert_eq!(owner, 1, "the right emitter keeps its id");
        }
    }
}

#[test]
fn gpu_parity_repeated_events_get_distinct_child_births() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let camera = ParticleCamera::from_uniform(&camera_uniform());
    let (_target, target_view) = target_texture(&device);
    let (_depth, depth_view) = depth_texture(&device);
    clear_depth(&device, &queue, &depth_view, COLLISION_DEPTH);
    let placed = instance(ParticleEmitter {
        spawn_rate: 0.0,
        burst: 1,
        lifetime: [10.0, 10.0],
        speed: [0.0, 0.0],
        max_particles: 16,
        seed: 5,
        sub_emitter: Some(SubEmitter {
            on: SubEmitterEvent::Collision,
            count: 1,
            emitter: Box::new(ParticleEmitter {
                spawn_rate: 0.0,
                lifetime: [10.0, 10.0],
                speed: [0.0, 0.0],
                max_particles: 16,
                seed: 9,
                ..Default::default()
            }),
        }),
        ..Default::default()
    });
    // The wind keeps pushing the bouncing parent back into the surface, so
    // the same parent records a collision on frame after frame.
    let settings = ParticleSettings {
        dt: 1.0 / 60.0,
        gravity: Vec3::ZERO,
        wind: Vec3::new(0.0, 0.0, -10.0),
        collision: ParticleCollision::Bounce {
            restitution: 0.0,
            friction: 0.5,
        },
        ..Default::default()
    };
    let mut state = ParticleState::default();
    let mut all = Vec::new();
    for _ in 0..20 {
        state.update(std::slice::from_ref(&placed), settings);
        submit_frame(
            &device,
            &queue,
            &mut state,
            &camera,
            &depth_view,
            &target_view,
        );
        let (words, count) = read_list(&device, &queue, &state);
        // The list holds every child spawned so far: a repeated event reusing
        // a live child's birth shows up as a duplicate within one frame.
        let mut births: Vec<u32> = (0..count as usize)
            .filter(|index| record_owner(&words, *index) >= super::SUB_EMITTER_OWNER_BASE)
            .map(|index| words[index * abi::RECORD_WORDS as usize + abi::BIRTH as usize].to_bits())
            .collect();
        let mut unique = births.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(
            unique.len(),
            births.len(),
            "one frame's live children have distinct births: {births:?}"
        );
        births.sort_unstable();
        all.extend(births);
    }
    all.sort_unstable();
    all.dedup();
    assert!(
        all.len() >= 2,
        "the parent collided on several frames: {all:?}"
    );
}

#[test]
fn gpu_parity_age_expiry_after_a_bounce_records_a_death() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let uniform = camera_uniform();
    let camera = ParticleCamera::from_uniform(&uniform);
    let (_target, target_view) = target_texture(&device);
    let (_depth, depth_view) = depth_texture(&device);
    // A surface in front of the emitter: the particle is behind it from birth.
    clear_depth(&device, &queue, &depth_view, raw_for_depth(&uniform, 0.5));
    let dt = 1.0 / 60.0;
    let placed = instance(ParticleEmitter {
        spawn_rate: 0.0,
        burst: 1,
        lifetime: [dt * 1.5, dt * 1.5],
        speed: [0.0, 0.0],
        max_particles: 16,
        seed: 5,
        sub_emitter: Some(SubEmitter {
            on: SubEmitterEvent::Death,
            count: 1,
            emitter: Box::new(ParticleEmitter {
                spawn_rate: 0.0,
                lifetime: [10.0, 10.0],
                max_particles: 16,
                seed: 9,
                ..Default::default()
            }),
        }),
        ..Default::default()
    });
    let settings = ParticleSettings {
        dt,
        gravity: Vec3::ZERO,
        wind: Vec3::new(0.0, 0.0, -10.0),
        collision: ParticleCollision::Bounce {
            restitution: 0.0,
            friction: 1.0,
        },
        ..Default::default()
    };
    let mut state = ParticleState::default();
    // Frame 1: the parent spawns behind the surface; frame 2 integrates it
    // once (bounce, still alive); frame 3 hits again and its lifetime runs out
    // in the same step. The event must be a death (lifetime first), not a
    // collision.
    for _ in 0..3 {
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
    let (kind, _, _, _, _) = read_event(&device, &queue, &state, 0);
    assert_eq!(kind, abi::EVENT_DEATH, "expiry wins over the bounce");
    let (_, count) = read_list(&device, &queue, &state);
    assert_eq!(count, 1, "the death spawned one child");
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

/// Two emitters with distinct real formats in one frame: a BC1-compressed
/// sprite and a plain RGBA8 sprite, with an `Rgba16Float` frame texture in
/// slot 0. Exercises the blit path desktop hosts need when base colours are
/// compressed.
#[test]
fn gpu_parity_real_atlas_compressed_and_float_textures() {
    let Ok((device, queue)) =
        crate::gpu_test::device(wgpu::Features::TEXTURE_COMPRESSION_BC, false)
    else {
        assert!(
            !crate::gpu_required(),
            "ORNIS_REQUIRE_GPU is set but no wgpu device"
        );
        eprintln!("SKIPPED (gpu_parity_real_atlas_compressed_and_float_textures)");
        return;
    };
    use crate::gpu_resources::GpuTexturedMaterials;
    use crate::gpu_resources::textured_tests::{insert_raw_material, upload_sprite_materials};
    use crate::particles::sprite_atlas::{ParticleSpriteBindings, build_particle_sprite_atlas};
    use crate::renderer::MaterialIdx;

    let textured = GpuTexturedMaterials::default();
    upload_sprite_materials(
        &device,
        &queue,
        &textured,
        &[[255, 255, 255, 255], [0, 255, 0, 255]],
    );
    // f16 white render target for slot 0.
    insert_raw_material(
        &device,
        &queue,
        &textured,
        0,
        0xBC00_0001,
        wgpu::TextureFormat::Rgba16Float,
        (1, 1),
        &[0x00, 0x3C, 0x00, 0x3C, 0x00, 0x3C, 0x00, 0x3C],
    );
    // BC1 solid-red 4x4 block for the left emitter.
    insert_raw_material(
        &device,
        &queue,
        &textured,
        2,
        0xBC00_0002,
        wgpu::TextureFormat::Bc1RgbaUnormSrgb,
        (4, 4),
        &[0x00, 0xF8, 0x00, 0xF8, 0x00, 0x00, 0x00, 0x00],
    );
    let half = screen_cover() * 0.5;
    let emitters = [
        sprite_emitter(
            1,
            Some(MaterialIdx::from_raw(2)),
            None,
            Vec3::new(-half, 0.0, 0.0),
            half,
        ),
        sprite_emitter(
            2,
            Some(MaterialIdx::from_raw(1)),
            None,
            Vec3::new(half, 0.0, 0.0),
            half,
        ),
    ];
    let mut bindings = ParticleSpriteBindings::default();
    let atlas = build_particle_sprite_atlas(
        &device,
        &queue,
        &emitters,
        Some(MaterialIdx::from_raw(0)),
        Some(&textured),
        &mut bindings,
        None,
    )
    .expect("blits the compressed and RGBA8 emitters");
    assert_eq!(bindings.slots().len(), 2);
    assert_eq!(bindings.slots().get(&MaterialIdx::from_raw(2)), Some(&1));

    let harness = AtlasFrameHarness::new(&device, &queue);
    let mut state = ParticleState::default();
    state.atlas = Some(atlas);
    let words = harness.draw(&device, &queue, &mut state, &emitters);
    assert!(target_alpha(&words, 8, 32) > 0.1, "left half is drawn");
    assert!(
        target_lane(&words, 8, 32, 0) > 0.5 && target_lane(&words, 8, 32, 1) < 0.1,
        "left emitter samples its BC1-compressed red sprite"
    );
    assert!(target_alpha(&words, 40, 32) > 0.1, "right half is drawn");
    assert!(
        target_lane(&words, 40, 32, 1) > 0.5 && target_lane(&words, 40, 32, 0) < 0.1,
        "right emitter samples its RGBA8 green sprite: red={} green={} blue={} alpha={}",
        target_lane(&words, 40, 32, 0),
        target_lane(&words, 40, 32, 1),
        target_lane(&words, 40, 32, 2),
        target_alpha(&words, 40, 32),
    );
}

/// A sub-emitter's own texture is packed and actually painted by its child
/// particles, distinct from both the parent's tile and slot 0 (the frame
/// texture). Uses a dying parent so the `Death` event fires during the frames.
#[test]
fn gpu_parity_sub_emitter_renders_its_own_atlas_tile() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    use crate::gpu_resources::GpuTexturedMaterials;
    use crate::gpu_resources::textured_tests::upload_sprite_materials;
    use crate::particles::sprite_atlas::{ParticleSpriteBindings, build_particle_sprite_atlas};
    use crate::renderer::MaterialIdx;

    // Slot 0 is fully clear, material 1 is white (parent) and material 2 is
    // red (sub-emitter child), so each tile is distinguishable in readback.
    let textured = GpuTexturedMaterials::default();
    upload_sprite_materials(
        &device,
        &queue,
        &textured,
        &[[0, 0, 0, 0], [255, 255, 255, 255], [255, 0, 0, 255]],
    );
    let cover = screen_cover();
    let sub = SubEmitter {
        on: SubEmitterEvent::Death,
        count: 1,
        emitter: Box::new(ParticleEmitter {
            spawn_rate: 0.0,
            lifetime: [10.0, 10.0],
            speed: [0.0, 0.0],
            size: [cover, cover],
            color_start: Vec4::ONE,
            color_end: Vec4::ONE,
            texture: Some(MaterialIdx::from_raw(2)),
            seed: 9,
            ..Default::default()
        }),
    };
    let mut parent = sprite_emitter(
        1,
        Some(MaterialIdx::from_raw(1)),
        Some(sub),
        Vec3::ZERO,
        cover,
    );
    parent.emitter.lifetime = [0.02, 0.02];
    let emitters = [parent];
    let mut bindings = ParticleSpriteBindings::default();
    let atlas = build_particle_sprite_atlas(
        &device,
        &queue,
        &emitters,
        Some(MaterialIdx::from_raw(0)),
        Some(&textured),
        &mut bindings,
        None,
    )
    .expect("packs parent and sub-emitter tiles");
    assert_eq!(bindings.slots().len(), 2);
    assert_eq!(bindings.slots().get(&MaterialIdx::from_raw(1)), Some(&1));
    let harness = AtlasFrameHarness::new(&device, &queue);
    let mut state = ParticleState::default();
    state.atlas = Some(atlas);
    // Frame 1 spawns the short-lived parent; frame 2 kills it and spawns the
    // child; frame 3 draws only the child with its own colour and tile.
    for _ in 0..3 {
        let _ = harness.draw(&device, &queue, &mut state, &emitters);
    }
    let words = harness.draw(&device, &queue, &mut state, &emitters);
    assert!(
        target_lane(&words, 32, 32, 0) > 0.5
            && target_lane(&words, 32, 32, 1) < 0.1
            && target_lane(&words, 32, 32, 2) < 0.1,
        "the sub-emitter child paints its own red atlas tile, not the parent's white or slot 0"
    );
}
