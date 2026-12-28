//! Shared-mesh particle GPU parity tests (`create_sphere`, `create_quad`).

use glam::Quat;
use glam::Vec3;
use glam::Vec4;
use ornis_core::Entity;
use ornis_gpu_abi::particles as abi;

use crate::particles::EmitterInstance;
use crate::particles::ParticleBlend;
use crate::particles::ParticleEmitter;
use crate::particles::ParticleLayer;
use crate::particles::ParticleSettings;
use crate::particles::ParticleState;
use crate::particles::ParticleStyle;
use crate::particles::SUB_EMITTER_OWNER_BASE;
use crate::particles::SubEmitter;
use crate::particles::SubEmitterEvent;

use super::{
    TRAIL_FRAMES, TestTargets, camera_uniform, centroid_x, clear_depth, clear_target,
    depth_texture, dying_parent, half_to_f32, instance, leftmost_lit, lit_pixels, particle_camera,
    read_list, read_target, record_owner, submit_mesh_frame, target_lane, target_texture,
    trail_emitter, trail_settings,
};

#[test]
fn gpu_parity_mesh_style_draws_the_shared_mesh() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let camera = particle_camera(&camera_uniform());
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
        blend: ParticleBlend::Alpha,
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
        Some(mesh.as_slice()),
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
#[test]
fn gpu_parity_mesh_trail_covers_more_pixels_along_the_path() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let camera = particle_camera(&camera_uniform());
    let (_depth, depth_view) = depth_texture(&device);
    clear_depth(&device, &queue, &depth_view, abi::DEPTH_CLEAR);
    let mesh = crate::mesh::create_sphere(&device, 0.5, 16, 12);
    // Same staging as the billboard trail test: the history builds over the
    // earlier frames and only the final frame is drawn into a cleared target,
    // so the head mesh cannot stack along the path and hide the ribbon.
    let (target, target_view) = target_texture(&device);
    let targets = TestTargets {
        camera: &camera,
        depth: &depth_view,
        target: &target_view,
    };
    let render = |trail: u32| -> Vec<u16> {
        let mut emitter = trail_emitter(trail);
        emitter.style = ParticleStyle::Mesh;
        let placed = instance(emitter);
        let mut state = ParticleState::default();
        for _ in 0..TRAIL_FRAMES - 1 {
            state.update(std::slice::from_ref(&placed), trail_settings());
            submit_mesh_frame(&device, &queue, &mut state, targets, Some(mesh.as_slice()));
        }
        clear_target(&device, &queue, &target_view);
        state.update(std::slice::from_ref(&placed), trail_settings());
        submit_mesh_frame(&device, &queue, &mut state, targets, Some(mesh.as_slice()));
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
fn gpu_parity_args_windows_partition_the_list() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let camera = particle_camera(&camera_uniform());
    let (_target, target_view) = target_texture(&device);
    let (_depth, depth_view) = depth_texture(&device);
    clear_depth(&device, &queue, &depth_view, abi::DEPTH_CLEAR);
    let mesh = crate::mesh::create_quad(&device, [1.0, 1.0]);
    // An alpha trail emitter of each draw style: billboard and ribbon records
    // interleave, and a mesh-only emitter must publish the same rank windows
    // for its ribbon and mesh head.
    for (style, shared_mesh) in [
        (ParticleStyle::Billboard, None),
        (ParticleStyle::Mesh, Some(mesh.as_slice())),
    ] {
        let placed = instance(ParticleEmitter {
            spawn_rate: 400.0,
            lifetime: [10.0, 10.0],
            speed: [0.2, 0.2],
            blend: ParticleBlend::Alpha,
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
            submit_mesh_frame(
                &device,
                &queue,
                &mut state,
                TestTargets {
                    camera: &camera,
                    depth: &depth_view,
                    target: &target_view,
                },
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
            blend: ParticleBlend::Alpha,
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
    let camera = particle_camera(&camera_uniform());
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
        Some(mesh.as_slice()),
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
#[test]
fn gpu_parity_mesh_sub_emitter_children_draw() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let camera = particle_camera(&camera_uniform());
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
            blend: ParticleBlend::Alpha,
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
            Some(mesh.as_slice()),
        );
        queue.submit([encoder.finish()]);
        let (list, count) = read_list(&device, &queue, &state);
        let has_child =
            (0..count as usize).any(|index| record_owner(&list, index) >= SUB_EMITTER_OWNER_BASE);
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
