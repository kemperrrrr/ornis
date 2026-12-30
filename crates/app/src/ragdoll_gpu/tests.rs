//! Device-gated tests of the GPU ragdoll chain owner: the chain steps on the
//! render device and its pose reaches the IK draw without a CPU pose sample.

use super::*;
use glam::Quat;
use ornis_animation::{
    JointId, JointTrs, RagdollBase, RagdollBone, RagdollMode, RagdollMotor, RagdollShape,
};
use ornis_core::SmartStore;
use ornis_core::units::Clamped01;
use ornis_physics::gpu::{POSE_R, POSE_W};
use ornis_render::ik::{IkBufferCache, IkEntry};

/// Three-joint chain `0 <- 1 <- 2`, one metre apart at rest.
fn skeleton() -> Skeleton {
    Skeleton::new(
        vec![None, Some(JointId::from_raw(0)), Some(JointId::from_raw(1))],
        vec![glam::Mat4::IDENTITY; 3],
        vec!["hips".to_string(), "spine".to_string(), "head".to_string()],
    )
    .with_rest(vec![
        JointTrs::IDENTITY,
        JointTrs {
            translation: Vec3::Y,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        },
        JointTrs {
            translation: Vec3::Y,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        },
    ])
}

/// A sound bone on `joint` under `parent`.
fn bone(joint: usize, parent: Option<usize>) -> RagdollBone {
    RagdollBone {
        joint: JointId::from_raw(joint as u32),
        shape: RagdollShape::Box {
            half_extents: Vec3::ONE,
        },
        axis: Vec3::X,
        limit: None,
        motor: RagdollMotor {
            max_torque: 20.0,
            damping: 2.0,
            friction: 0.0,
        },
        density: 1.0,
        parent: parent.map(|index| JointId::from_raw(index as u32)),
    }
}

/// The three-bone description of [`skeleton`], floating base.
fn desc() -> RagdollDesc {
    RagdollDesc {
        bones: vec![bone(0, None), bone(1, Some(0)), bone(2, Some(1))],
        base: RagdollBase::Floating,
    }
}

/// Installs a GPU-placed physical ragdoll on a fresh root and returns
/// the root. Weights are set directly: this test drives the chain owner,
/// not the CPU fill.
fn gpu_root(store: &mut SmartStore) -> Entity {
    store.register::<Skeleton>();
    let root = store.create_entity();
    store.insert(root, skeleton());
    crate::ragdoll_wiring::set_ragdoll(store, root, desc(), Vec3::new(0.0, -9.8, 0.0))
        .expect("the sound chain installs");
    crate::ragdoll_wiring::set_ragdoll_mode(store, root, RagdollMode::Physical)
        .expect("physical mode");
    assert!(crate::ragdoll_wiring::set_ragdoll_compute(
        store,
        root,
        RagdollCompute::Gpu
    ));
    let mut blends = store.write_lane::<RagdollBlend>().expect("blend lane");
    let blend = blends.get_mut(root).expect("blend entry");
    for weight in &mut blend.weights {
        *weight = ornis_core::units::Clamped01::ONE;
    }
    root
}

/// Runs one fixed tick of the installed GPU ragdoll system on `engine`.
fn fixed_tick(engine: &mut Engine) {
    install_gpu_ragdoll(engine);
    engine.run_fixed_step();
}

#[test]
fn gpu_chain_steps_and_publishes_a_pose_source() {
    let Some((device, queue)) = ornis_render::try_headless_device() else {
        eprintln!("SKIPPED (gpu_chain_steps_and_publishes_a_pose_source): no wgpu adapter");
        return;
    };
    let mut engine = Engine::new();
    let root = gpu_root(engine.world_mut().store_mut().expect("store"));
    engine.world_mut().insert(GpuDevice(device));
    engine.world_mut().insert(GpuQueue(queue));
    fixed_tick(&mut engine);

    let store = engine.world().store().expect("store");
    let source = store
        .read_lane::<RagdollPoseSource>()
        .and_then(|lane| lane.get(root).cloned())
        .expect("the chain owner publishes its pose");
    assert_eq!(source.joints, 3, "one record per skeleton joint");
    assert_eq!(source.source_offset, 0);
    // Test-only readback: every bone joint carries a full physical weight
    // and a finite rotation, so the kernel really solved the chain.
    {
        let chains = engine
            .world()
            .resources()
            .get::<Mutex<GpuRagdollChains>>()
            .expect("chain resource");
        let chains = chains.lock().expect("chain lock");
        let chain = chains.chains.get(&root).expect("chain of the root");
        let words = chain
            .solver
            .try_download_pose(source.joints as usize)
            .expect("pose readback");
        for joint in 0..source.joints as usize {
            let at = joint * ornis_animation::IK_RAGDOLL_JOINT_WORDS as usize;
            let weight = f32::from_bits(words[at + POSE_W as usize]);
            assert!((weight - 1.0).abs() < 1e-6, "joint {joint} weight {weight}");
            for lane in POSE_R as usize..POSE_W as usize {
                assert!(f32::from_bits(words[at + lane]).is_finite());
            }
        }
    }
    // Leaving the GPU placement prunes the chain and its published pose.
    assert!(crate::ragdoll_wiring::set_ragdoll_compute(
        engine.world_mut().store_mut().expect("store"),
        root,
        RagdollCompute::Cpu
    ));
    engine.run_fixed_step();
    let store = engine.world().store().expect("store");
    assert!(
        store
            .read_lane::<RagdollPoseSource>()
            .is_none_or(|lane| lane.get(root).is_none()),
        "the pose source dies with the chain"
    );
    let chains = engine
        .world()
        .resources()
        .get::<Mutex<GpuRagdollChains>>()
        .expect("chain resource");
    assert!(chains.lock().expect("chain lock").chains.is_empty());
}

#[test]
fn pose_source_follows_the_fading_weight_and_drops_at_zero() {
    let Some((device, queue)) = ornis_render::try_headless_device() else {
        eprintln!(
            "SKIPPED (pose_source_follows_the_fading_weight_and_drops_at_zero): no wgpu adapter"
        );
        return;
    };
    let mut engine = Engine::new();
    let root = gpu_root(engine.world_mut().store_mut().expect("store"));
    engine.world_mut().insert(GpuDevice(device));
    engine.world_mut().insert(GpuQueue(queue));
    fixed_tick(&mut engine);

    // A fade to Animated keeps decaying weights live: the chain steps with
    // them, so the hand-off carries the faded weight instead of the frozen
    // full-physics pose of the last dispatch.
    crate::ragdoll_wiring::set_ragdoll_mode(
        engine.world_mut().store_mut().expect("store"),
        root,
        RagdollMode::Animated,
    )
    .expect("animated mode");
    {
        let mut blends = engine
            .world_mut()
            .store_mut()
            .expect("store")
            .write_lane::<RagdollBlend>()
            .expect("blend lane");
        for weight in &mut blends.get_mut(root).expect("blend entry").weights {
            *weight = Clamped01::new(0.5);
        }
    }
    engine.run_fixed_step();
    let store = engine.world().store().expect("store");
    let source = store
        .read_lane::<RagdollPoseSource>()
        .and_then(|lane| lane.get(root).cloned())
        .expect("a fading weight keeps the hand-off");
    {
        let chains = engine
            .world()
            .resources()
            .get::<Mutex<GpuRagdollChains>>()
            .expect("chain resource");
        let chains = chains.lock().expect("chain lock");
        let chain = chains.chains.get(&root).expect("chain of the root");
        let words = chain
            .solver
            .try_download_pose(source.joints as usize)
            .expect("pose readback");
        for joint in 0..source.joints as usize {
            let at = joint * ornis_animation::IK_RAGDOLL_JOINT_WORDS as usize;
            let weight = f32::from_bits(words[at + POSE_W as usize]);
            assert!(
                (weight - 0.5).abs() < 1e-6,
                "joint {joint} follows the fade: {weight}"
            );
        }
    }
    // Weights reach zero: no dispatch, and the stale pose is dropped so the
    // IK pass cannot blend the frozen chain.
    {
        let mut blends = engine
            .world_mut()
            .store_mut()
            .expect("store")
            .write_lane::<RagdollBlend>()
            .expect("blend lane");
        for weight in &mut blends.get_mut(root).expect("blend entry").weights {
            *weight = Clamped01::ZERO;
        }
    }
    engine.run_fixed_step();
    let store = engine.world().store().expect("store");
    assert!(
        store
            .read_lane::<RagdollPoseSource>()
            .is_none_or(|lane| lane.get(root).is_none()),
        "no hand-off without a live weight"
    );
}

#[test]
fn a_reinstall_rebuilds_the_device_chain() {
    let Some((device, queue)) = ornis_render::try_headless_device() else {
        eprintln!("SKIPPED (a_reinstall_rebuilds_the_device_chain): no wgpu adapter");
        return;
    };
    let mut engine = Engine::new();
    let root = gpu_root(engine.world_mut().store_mut().expect("store"));
    engine.world_mut().insert(GpuDevice(device));
    engine.world_mut().insert(GpuQueue(queue));
    fixed_tick(&mut engine);
    let before = {
        let chains = engine
            .world()
            .resources()
            .get::<Mutex<GpuRagdollChains>>()
            .expect("chain resource");
        chains
            .lock()
            .expect("chain lock")
            .chains
            .get(&root)
            .expect("chain of the root")
            .identity
    };
    // Reinstalling swaps the CPU chain (a new `Arc`) behind the same root: the
    // staged device records are stale and must not be stepped.
    {
        let store = engine.world_mut().store_mut().expect("store");
        crate::ragdoll_wiring::set_ragdoll(store, root, desc(), Vec3::new(0.0, -9.8, 0.0))
            .expect("reinstall");
        assert!(crate::ragdoll_wiring::set_ragdoll_compute(
            store,
            root,
            RagdollCompute::Gpu
        ));
        let mut blends = store.write_lane::<RagdollBlend>().expect("blend lane");
        for weight in &mut blends.get_mut(root).expect("blend entry").weights {
            *weight = Clamped01::ONE;
        }
    }
    engine.run_fixed_step();
    let chains = engine
        .world()
        .resources()
        .get::<Mutex<GpuRagdollChains>>()
        .expect("chain resource");
    let chains = chains.lock().expect("chain lock");
    let after = chains
        .chains
        .get(&root)
        .expect("the chain is rebuilt, not dropped")
        .identity;
    assert_ne!(before, after, "a reinstall rebuilds the device chain");
}

#[test]
fn pose_source_reaches_the_ik_draw_without_a_cpu_pose() {
    let Some((device, queue)) = ornis_render::try_headless_device() else {
        eprintln!("SKIPPED (pose_source_reaches_the_ik_draw_without_a_cpu_pose): no wgpu adapter");
        return;
    };
    let mut engine = Engine::new();
    let root = gpu_root(engine.world_mut().store_mut().expect("store"));
    engine.world_mut().insert(GpuDevice(device));
    engine.world_mut().insert(GpuQueue(queue));
    fixed_tick(&mut engine);

    let store = engine.world().store().expect("store");
    let source = store
        .read_lane::<RagdollPoseSource>()
        .and_then(|lane| lane.get(root).cloned())
        .expect("the chain owner publishes its pose");
    // The extraction attaches the source to the root's entry (same lane
    // read); here the entry is built directly, as the extraction would.
    let joints = source.joints as usize;
    let entry = IkEntry {
        roots: vec![0u32; ornis_animation::IK_ROOT_META_WORDS as usize],
        ragdoll: vec![0u32; joints * ornis_animation::IK_RAGDOLL_JOINT_WORDS as usize],
        ragdoll_pose: Some(source),
        ..Default::default()
    };
    let device = engine
        .world()
        .resources()
        .get::<GpuDevice>()
        .expect("device resource");
    let queue = engine
        .world()
        .resources()
        .get::<GpuQueue>()
        .expect("queue resource");
    let mut cache = IkBufferCache::default();
    let draw = cache.stage(&device.0, &queue.0, &entry, &[0], Vec::new());
    assert_eq!(
        draw.ragdoll_pose.as_ref(),
        entry.ragdoll_pose.as_ref(),
        "the draw carries the chain's device pose"
    );
    let mut encoder = device.0.create_command_encoder(&Default::default());
    assert!(
        draw.record_ragdoll_source(&mut encoder),
        "the staged device pose records a GPU copy into the IK region"
    );
    queue.0.submit([encoder.finish()]);
}

/// Sample `anim_rotations` land in the chain's `S_ANIM` lanes through one
/// batched copy, without a host upload of those quaternions.
#[test]
fn sample_anim_copy_reaches_aba_drive_lanes() {
    let Some((device, queue)) = ornis_render::try_headless_device() else {
        eprintln!("SKIPPED (sample_anim_copy_reaches_aba_drive_lanes): no wgpu adapter");
        return;
    };
    let mut engine = Engine::new();
    let root = gpu_root(engine.world_mut().store_mut().expect("store"));
    engine.world_mut().insert(GpuDevice(device));
    engine.world_mut().insert(GpuQueue(queue));
    fixed_tick(&mut engine);
    let chains = engine
        .world()
        .resources()
        .get::<Mutex<GpuRagdollChains>>()
        .expect("chains");
    let chains = chains.lock().expect("lock");
    let chain = chains.chains.get(&root).expect("chain");
    let joints = chain.joints as usize;
    let mut words = vec![0u32; joints * 4];
    for joint in 0..joints {
        let rotation = Quat::from_rotation_z(0.25 * (joint as f32 + 1.0));
        let at = joint * 4;
        words[at] = rotation.x.to_bits();
        words[at + 1] = rotation.y.to_bits();
        words[at + 2] = rotation.z.to_bits();
        words[at + 3] = rotation.w.to_bits();
    }
    chain.solver.copy_anim_words(&words, &chain.joint_of);
    let copied = chain
        .solver
        .download_anim_rotations(chain.joint_of.len())
        .expect("anim lanes");
    for (link, joint) in chain.joint_of.iter().enumerate() {
        let rotation = Quat::from_rotation_z(0.25 * (*joint as f32 + 1.0));
        let got = copied[link];
        assert!(
            got.abs_diff_eq(rotation, 1e-6),
            "link {link} anim {got:?} vs {rotation:?}"
        );
    }
}
