//! GPU clip / layer / tree sample parity (issue #636): the compute pass
//! writes the same pre-IK locals as the CPU `skel_sample` reference,
//! within [`CPU_GPU_TOLERANCE`] for clips and blends. Layer and inertia
//! chains use [`LAYER_TOLERANCE`].
//!
//! Skip contract: returns early with a note when no wgpu adapter exists
//! (same as the other headless gates; CI provides lavapipe).

#[allow(dead_code)]
use super::common;

use glam::{Mat4, Quat, Vec3};
use ornis_animation::{
    CPU_GPU_TOLERANCE, ClipId, IkLocalPose, IkMode, IkStack, JointId, JointMask, JointPose,
    JointTrack, JointTrs, Key, KeyTrack, MaskId, SampleMode, SkelClip, SkelFade, SkelInertia,
    SkelLayer, SkelLayerStack, SkelPlayer, SkelSampleSystem, SkelTree, SkelTreePlayer, Skeleton,
    pack_sample_scene,
};
use ornis_assets::scene::TransformDesc;
use ornis_core::units::{Clamped01, Seconds};
use ornis_core::{Engine, Entity, SmartStore};
use ornis_render::sample::SampleCompute;

/// Documented tolerance for masked layers and inertialization chains.
const LAYER_TOLERANCE: f32 = 5e-4;

pub(crate) const JOINTS: usize = 3;

fn rest() -> Vec<JointTrs> {
    (0..JOINTS)
        .map(|index| JointTrs {
            translation: if index == 0 { Vec3::ZERO } else { Vec3::X },
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        })
        .collect()
}

fn skeleton() -> Skeleton {
    Skeleton::new(
        (0..JOINTS)
            .map(|index| {
                if index == 0 {
                    None
                } else {
                    Some(JointId::from_raw((index - 1) as u32))
                }
            })
            .collect(),
        vec![Mat4::IDENTITY; JOINTS],
        (0..JOINTS).map(|index| format!("j{index}")).collect(),
    )
    .with_rest(rest())
}

pub(crate) fn clip(name: &str, translation: Vec3, rotation: Quat) -> SkelClip {
    SkelClip {
        name: name.to_string(),
        duration: 1.0,
        tracks: vec![
            JointTrack {
                joint: JointId::from_raw(0),
                node: None,
                translation: KeyTrack::linear(vec![
                    Key {
                        time: 0.0,
                        value: Vec3::ZERO,
                    },
                    Key {
                        time: 1.0,
                        value: translation,
                    },
                ]),
                rotation: KeyTrack::linear(vec![
                    Key {
                        time: 0.0,
                        value: Quat::IDENTITY,
                    },
                    Key {
                        time: 1.0,
                        value: rotation,
                    },
                ]),
                scale: KeyTrack::linear(Vec::new()),
            },
            JointTrack {
                joint: JointId::from_raw(1),
                node: None,
                translation: KeyTrack::linear(vec![Key {
                    time: 0.0,
                    value: translation,
                }]),
                rotation: KeyTrack::linear(Vec::new()),
                scale: KeyTrack::linear(Vec::new()),
            },
        ],
    }
}

pub(crate) fn player(clip: Entity, time: f32) -> SkelPlayer {
    SkelPlayer {
        clip: ClipId(clip),
        time: Seconds::new(time),
        speed: Seconds::new(1.0),
        weight: Clamped01::ONE,
        playing: true,
        looping: true,
    }
}

fn register(store: &mut SmartStore) {
    store.register::<SkelPlayer>();
    store.register::<Skeleton>();
    store.register::<JointPose>();
    store.register::<IkStack>();
    store.register::<IkMode>();
    store.register::<IkLocalPose>();
    store.register::<SampleMode>();
    store.register::<SkelFade>();
    store.register::<SkelLayerStack>();
    store.register::<SkelInertia>();
    store.register::<SkelTreePlayer>();
    store.register::<TransformDesc>();
    store.register_cold::<SkelClip>();
    store.register_cold::<JointMask>();
    store.register_cold::<SkelTree>();
}

pub(crate) fn spawn_root(store: &mut SmartStore, clip: Entity) -> Entity {
    let root = store.create_entity();
    store.insert(root, TransformDesc::IDENTITY);
    store.insert(root, skeleton());
    store.insert(root, JointPose::identity(JOINTS));
    store.insert(root, player(clip, 0.5));
    store.insert(
        root,
        IkStack {
            effectors: Vec::new(),
            base: None,
        },
    );
    store.insert(root, IkMode::Gpu);
    store.insert(root, IkLocalPose::default());
    store.insert(root, SampleMode::Cpu);
    root
}

pub(crate) fn sample_cpu(engine: &mut Engine) {
    engine.add_stage_system(ornis_core::Stage::PostFrame, SkelSampleSystem::new());
    engine.run_frame(1.0 / 60.0);
}

fn cpu_locals(store: &SmartStore, root: Entity) -> Vec<JointTrs> {
    store
        .read_lane::<IkLocalPose>()
        .and_then(|lane| lane.get(root).map(|pose| pose.locals.clone()))
        .expect("cpu locals")
}

fn gpu_locals(device: &wgpu::Device, queue: &wgpu::Queue, store: &SmartStore) -> Vec<JointTrs> {
    let scene = pack_sample_scene(store);
    assert!(!scene.slices.is_empty(), "the root is admitted");
    let compute = SampleCompute::new(device);
    let buffers = compute
        .upload(device, queue, &scene)
        .expect("sample buffers");
    let mut encoder = device.create_command_encoder(&Default::default());
    compute.record(device, &mut encoder, &buffers);
    queue.submit(Some(encoder.finish()));
    let size = u64::from(scene.locals_words) * 4;
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("sample readback"),
        size,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    encoder.copy_buffer_to_buffer(&buffers.locals, 0, &readback, 0, size);
    queue.submit(Some(encoder.finish()));
    let slice = readback.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = tx.send(result);
    });
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .expect("poll");
    rx.recv().expect("map").expect("mapped");
    let data = slice.get_mapped_range().expect("mapped range");
    let words: Vec<u32> = bytemuck::cast_slice(&data).to_vec();
    let joints = scene.slices[0].joints as usize;
    (0..joints)
        .map(|joint| {
            let at = joint * 12;
            JointTrs {
                translation: Vec3::new(
                    f32::from_bits(words[at]),
                    f32::from_bits(words[at + 1]),
                    f32::from_bits(words[at + 2]),
                ),
                rotation: Quat::from_xyzw(
                    f32::from_bits(words[at + 4]),
                    f32::from_bits(words[at + 5]),
                    f32::from_bits(words[at + 6]),
                    f32::from_bits(words[at + 7]),
                ),
                scale: Vec3::new(
                    f32::from_bits(words[at + 8]),
                    f32::from_bits(words[at + 9]),
                    f32::from_bits(words[at + 10]),
                ),
            }
        })
        .collect()
}

fn gpu_anim(device: &wgpu::Device, queue: &wgpu::Queue, store: &SmartStore) -> Vec<Quat> {
    let scene = pack_sample_scene(store);
    let compute = SampleCompute::new(device);
    let buffers = compute
        .upload(device, queue, &scene)
        .expect("sample buffers");
    let mut encoder = device.create_command_encoder(&Default::default());
    compute.record(device, &mut encoder, &buffers);
    queue.submit(Some(encoder.finish()));
    let size = u64::from(scene.anim_words) * 4;
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("sample anim readback"),
        size,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    encoder.copy_buffer_to_buffer(&buffers.anim, 0, &readback, 0, size);
    queue.submit(Some(encoder.finish()));
    let slice = readback.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = tx.send(result);
    });
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .expect("poll");
    rx.recv().expect("map").expect("mapped");
    let data = slice.get_mapped_range().expect("mapped range");
    let words: Vec<u32> = bytemuck::cast_slice(&data).to_vec();
    let joints = scene.slices[0].joints as usize;
    (0..joints)
        .map(|joint| {
            let at = joint * 4;
            Quat::from_xyzw(
                f32::from_bits(words[at]),
                f32::from_bits(words[at + 1]),
                f32::from_bits(words[at + 2]),
                f32::from_bits(words[at + 3]),
            )
        })
        .collect()
}

fn assert_pose(cpu: &[JointTrs], gpu: &[JointTrs], tolerance: f32) {
    assert_eq!(cpu.len(), gpu.len());
    for (index, (left, right)) in cpu.iter().zip(gpu).enumerate() {
        assert!(
            (left.translation - right.translation).length() < tolerance,
            "joint {index} translation {left:?} vs {right:?}"
        );
        assert!(
            left.rotation.dot(right.rotation).abs() > 1.0 - tolerance,
            "joint {index} rotation {left:?} vs {right:?}"
        );
        assert!(
            (left.scale - right.scale).length() < tolerance,
            "joint {index} scale {left:?} vs {right:?}"
        );
    }
}

pub(crate) fn world() -> (Engine, Entity, Entity) {
    let mut engine = Engine::new();
    let store = engine.world_mut().store_mut().expect("store");
    register(store);
    let playlist = store.create_entity();
    store.insert_cold(
        playlist,
        clip("walk", Vec3::new(0.4, 0.0, 0.0), Quat::from_rotation_z(0.6)),
    );
    let root = spawn_root(store, playlist);
    (engine, root, playlist)
}

pub(crate) fn admit_gpu(engine: &mut Engine, root: Entity) {
    engine
        .world_mut()
        .store_mut()
        .expect("store")
        .insert(root, SampleMode::Gpu);
}

/// CPU sample, then the same world on the GPU path, compared at `tolerance`.
pub(crate) fn assert_gpu_matches_cpu(
    engine: &mut Engine,
    root: Entity,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    tolerance: f32,
) -> Vec<JointTrs> {
    sample_cpu(engine);
    let cpu = cpu_locals(engine.world().store().expect("store"), root);
    admit_gpu(engine, root);
    let gpu = gpu_locals(device, queue, engine.world().store().expect("store"));
    assert_pose(&cpu, &gpu, tolerance);
    cpu
}

/// Runs `body` on lavapipe with a fresh one-clip world.
pub(crate) fn with_gpu(
    body: impl FnOnce(&mut Engine, Entity, Entity, &wgpu::Device, &wgpu::Queue),
) {
    let Some((_adapter, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let (mut engine, root, playlist) = world();
    body(&mut engine, root, playlist, &device, &queue);
}

#[test]
fn clip_sample_matches_cpu() {
    with_gpu(|engine, root, _, device, queue| {
        let cpu = assert_gpu_matches_cpu(engine, root, device, queue, CPU_GPU_TOLERANCE);
        let anim = gpu_anim(device, queue, engine.world().store().expect("store"));
        for (index, (pose, rotation)) in cpu.iter().zip(&anim).enumerate() {
            assert!(
                pose.rotation.dot(*rotation).abs() > 1.0 - CPU_GPU_TOLERANCE,
                "joint {index} anim {rotation:?} vs {:?}",
                pose.rotation
            );
        }
    });
}

#[test]
fn fade_sample_matches_cpu() {
    with_gpu(|engine, root, _, device, queue| {
        {
            let store = engine.world_mut().store_mut().expect("store");
            let outgoing = store.create_entity();
            store.insert_cold(
                outgoing,
                clip("idle", Vec3::new(0.0, 0.3, 0.0), Quat::from_rotation_x(0.4)),
            );
            store.insert(
                root,
                SkelFade {
                    from: player(outgoing, 0.2),
                    duration: Seconds::new(1.0),
                    elapsed: Seconds::new(0.4),
                },
            );
        }
        assert_gpu_matches_cpu(engine, root, device, queue, CPU_GPU_TOLERANCE);
    });
}

#[test]
fn masked_layer_matches_cpu() {
    with_gpu(|engine, root, _, device, queue| {
        {
            let store = engine.world_mut().store_mut().expect("store");
            let layer_clip = store.create_entity();
            store.insert_cold(
                layer_clip,
                clip("wave", Vec3::new(0.0, 0.5, 0.0), Quat::from_rotation_y(0.5)),
            );
            let mask = store.create_entity();
            store.insert_cold(
                mask,
                JointMask {
                    name: "upper".into(),
                    weights: vec![Clamped01::ONE, Clamped01::new(0.5), Clamped01::ZERO],
                },
            );
            store.insert(
                root,
                SkelLayerStack {
                    layers: vec![SkelLayer {
                        player: player(layer_clip, 0.25),
                        mask: MaskId(mask),
                    }],
                },
            );
        }
        assert_gpu_matches_cpu(engine, root, device, queue, LAYER_TOLERANCE);
    });
}

#[test]
fn inertia_matches_cpu() {
    with_gpu(|engine, root, playlist, device, queue| {
        engine.world_mut().store_mut().expect("store").insert(
            root,
            SkelInertia::new(player(playlist, 0.1), Seconds::new(1.0)),
        );
        assert_gpu_matches_cpu(engine, root, device, queue, LAYER_TOLERANCE);
    });
}

#[test]
fn default_sample_mode_stays_cpu() {
    assert_eq!(SampleMode::default(), SampleMode::Cpu);
}
