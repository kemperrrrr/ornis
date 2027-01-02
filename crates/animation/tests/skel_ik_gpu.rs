//! GPU-IK contract at the sample stage (design §8.9): a root in
//! [`IkMode::Gpu`] publishes its pre-IK local pose into [`IkLocalPose`],
//! while [`JointPose`] keeps the CPU reference exactly as before. The
//! compute pass itself is gated in `ornis-render`; this file pins the
//! host-side half: what is published, when, and what is not.

// qual:allow(srp, file_length=540) reason: "one host-side sample/IK contract file: admission, published locals, cache invalidation and the many-clip stamp test share one fixture"

use glam::{Mat4, Vec3};
use ornis_animation::{
    BasePull, Effector, IkLocalPose, IkMode, IkStack, JointId, JointPose, JointTrack, JointTrs,
    Key, KeyTrack, RagdollBlend, SkelClip, SkelPlayer, SkelSampleSystem, Skeleton, TwoBoneIk,
};
use ornis_assets::scene::TransformDesc;
use ornis_core::units::{Clamped01, Seconds};
use ornis_core::{Engine, Entity, Stage};

/// Three-joint chain: joint `i` sits one unit along +X of its parent.
fn chain(joints: usize) -> Skeleton {
    let rest = (0..joints)
        .map(|index| JointTrs {
            translation: if index == 0 { Vec3::ZERO } else { Vec3::X },
            rotation: glam::Quat::IDENTITY,
            scale: Vec3::ONE,
        })
        .collect();
    Skeleton::new(
        (0..joints)
            .map(|index| {
                if index == 0 {
                    None
                } else {
                    Some(JointId::from_raw((index - 1) as u32))
                }
            })
            .collect(),
        vec![Mat4::IDENTITY; joints],
        (0..joints).map(|index| format!("joint{index}")).collect(),
    )
    .with_rest(rest)
}

/// Constant translation track on one joint, optionally bound to a node.
fn translate(joint: u32, value: Vec3, node: Option<Entity>) -> JointTrack {
    JointTrack {
        joint: JointId::from_raw(joint),
        node,
        translation: KeyTrack::linear(vec![Key { time: 0.0, value }]),
        rotation: KeyTrack::linear(Vec::new()),
        scale: KeyTrack::linear(Vec::new()),
    }
}

/// Two-bone stack on the first three joints, base pull on the root.
fn stack() -> IkStack {
    IkStack {
        effectors: vec![Effector::TwoBone(TwoBoneIk {
            root: JointId::from_raw(0),
            mid: JointId::from_raw(1),
            end: JointId::from_raw(2),
            target: Vec3::new(1.0, 2.0, 0.0),
            weight: Clamped01::ONE,
        })],
        base: Some(BasePull {
            joint: JointId::from_raw(0),
            weight: Clamped01::ONE,
        }),
    }
}

/// Engine with the sample system on `PostFrame` and every IK lane.
// qual:allow(dry, duplicate) reason: "each test binary builds its own minimal engine; sharing the fixture across binaries would pull the whole common module in"
fn test_engine() -> Engine {
    {
        let mut engine = Engine::new();
        let store = engine.world_mut().store_mut().expect("store");
        store.register::<SkelPlayer>();
        store.register::<Skeleton>();
        store.register::<JointPose>();
        store.register::<IkStack>();
        store.register::<IkMode>();
        store.register::<IkLocalPose>();
        store.register::<TransformDesc>();
        store.register_cold::<SkelClip>();
        engine.add_stage_system(Stage::PostFrame, SkelSampleSystem::new());
        engine
    }
}

/// Root with `joints` chain joints, an identity pose, a playing clip and
/// the optional IK stack/mode/lane. Returns the root.
fn spawn_root(
    engine: &mut Engine,
    joints: usize,
    tracks: Vec<JointTrack>,
    ik: bool,
    mode: IkMode,
) -> Entity {
    let store = engine.world_mut().store_mut().expect("store");
    let playlist = store.create_entity();
    store.insert_cold(
        playlist,
        SkelClip {
            name: "ik".to_string(),
            duration: 10.0,
            tracks,
        },
    );
    let root = store.create_entity();
    store.insert(root, TransformDesc::IDENTITY);
    store.insert(root, chain(joints));
    store.insert(root, JointPose::identity(joints));
    store.insert(
        root,
        SkelPlayer {
            clip: ornis_animation::ClipId(playlist),
            time: Seconds::ZERO,
            speed: Seconds::new(1.0),
            weight: Clamped01::ONE,
            playing: true,
            looping: true,
        },
    );
    if ik {
        store.insert(root, stack());
        store.insert(root, mode);
        store.insert(root, IkLocalPose::default());
    }
    root
}

fn matrices(engine: &Engine, root: Entity) -> Vec<Mat4> {
    engine
        .world()
        .store()
        .expect("store")
        .read_lane::<JointPose>()
        .and_then(|lane| lane.get(root).map(|pose| pose.matrices.clone()))
        .expect("pose")
}

fn published(engine: &Engine, root: Entity) -> Option<IkLocalPose> {
    engine
        .world()
        .store()
        .expect("store")
        .read_lane::<IkLocalPose>()
        .and_then(|lane| lane.get(root).cloned())
}

#[test]
fn gpu_mode_publishes_the_pre_ik_pose_and_keeps_the_cpu_reference() {
    let tracks = vec![translate(0, Vec3::new(2.0, 0.0, 0.0), None)];
    // Reference: the same scene without IK.
    let mut reference = test_engine();
    let plain = spawn_root(&mut reference, 3, tracks.clone(), false, IkMode::Cpu);
    reference.run_frame(0.0);
    // GPU mode: the stack is live, the pre-IK pose is published.
    let mut gpu = test_engine();
    let solved = spawn_root(&mut gpu, 3, tracks, true, IkMode::Gpu);
    gpu.run_frame(0.0);
    let entry = published(&gpu, solved).expect("lane entry filled");
    assert_eq!(entry.locals.len(), 3);
    assert!(!entry.node_tracks);
    // The published locals are exactly the reference pose: composed through
    // the skeleton they reproduce the reference model matrices.
    let local_matrices: Vec<Mat4> = entry
        .locals
        .iter()
        .map(|trs| Mat4::from_scale_rotation_translation(trs.scale, trs.rotation, trs.translation))
        .collect();
    let skeleton = gpu
        .world()
        .store()
        .expect("store")
        .read_lane::<Skeleton>()
        .and_then(|lane| lane.get(solved).cloned())
        .expect("skeleton");
    let mut composed = Vec::new();
    ornis_animation::compose_model_matrices(
        &skeleton,
        &local_matrices,
        &Mat4::IDENTITY,
        &mut composed,
    )
    .expect("chain composes");
    for (joint, model) in composed.iter().enumerate() {
        let expected = matrices(&reference, plain)[joint];
        assert!(
            model.abs_diff_eq(expected, 1e-5),
            "joint {joint} pre-IK pose drifted: {model:?} vs {expected:?}"
        );
    }
    // The CPU reference still solved the stack into `JointPose`.
    let solved_matrices = matrices(&gpu, solved);
    let reference_matrices = matrices(&reference, plain);
    assert!(
        solved_matrices
            .iter()
            .zip(&reference_matrices)
            .any(|(a, b)| !a.abs_diff_eq(*b, 1e-5)),
        "the CPU solver must still run for the reference pose: {solved_matrices:?} vs {reference_matrices:?}"
    );
}

#[test]
fn cpu_mode_and_missing_stack_publish_nothing() {
    let tracks = vec![translate(0, Vec3::new(2.0, 0.0, 0.0), None)];
    let mut cpu = test_engine();
    let root_cpu = spawn_root(&mut cpu, 3, tracks.clone(), true, IkMode::Cpu);
    cpu.run_frame(0.0);
    let entry = published(&cpu, root_cpu).expect("entry kept");
    assert!(entry.locals.is_empty(), "cpu mode stages no locals");
    // A lane entry without a stack stays empty too.
    let mut bare = test_engine();
    let root_bare = spawn_root(&mut bare, 3, tracks, false, IkMode::Cpu);
    bare.world_mut()
        .store_mut()
        .expect("store")
        .insert(root_bare, IkLocalPose::default());
    bare.run_frame(0.0);
    let entry = published(&bare, root_bare).expect("entry kept");
    assert!(entry.locals.is_empty());
}

#[test]
fn the_lane_is_opt_in_and_never_created() {
    // GPU mode and a stack, but no `IkLocalPose` entry: the sampler must not
    // create the lane (same opt-in rule as `RootMotionDelta`).
    let mut engine = test_engine();
    let store = engine.world_mut().store_mut().expect("store");
    let playlist = store.create_entity();
    store.insert_cold(
        playlist,
        SkelClip {
            name: "ik".to_string(),
            duration: 10.0,
            tracks: vec![translate(0, Vec3::X, None)],
        },
    );
    let root = store.create_entity();
    store.insert(root, TransformDesc::IDENTITY);
    store.insert(root, chain(3));
    store.insert(root, JointPose::identity(3));
    store.insert(
        root,
        SkelPlayer {
            clip: ornis_animation::ClipId(playlist),
            time: Seconds::ZERO,
            speed: Seconds::new(1.0),
            weight: Clamped01::ONE,
            playing: true,
            looping: true,
        },
    );
    store.insert(root, stack());
    store.insert(root, IkMode::Gpu);
    engine.run_frame(0.0);
    assert!(
        engine
            .world()
            .store()
            .expect("store")
            .read_lane::<IkLocalPose>()
            .and_then(|lane| lane.get(root).cloned())
            .is_none(),
        "the sample stage never creates the lane"
    );
}

#[test]
fn node_bound_contributors_are_recorded() {
    let mut engine = test_engine();
    let store = engine.world_mut().store_mut().expect("store");
    let node = store.create_entity();
    store.insert(node, TransformDesc::IDENTITY);
    // The track drives joint 1 and also writes the node's local transform.
    let tracks = vec![translate(1, Vec3::new(0.5, 0.0, 0.0), Some(node))];
    let root = spawn_root(&mut engine, 3, tracks, true, IkMode::Gpu);
    engine.run_frame(0.0);
    let entry = published(&engine, root).expect("lane entry filled");
    assert!(
        entry.node_tracks,
        "a node-bound contributor must be recorded"
    );
    assert_eq!(entry.nodes.len(), 1, "one node-bound joint");
    let bound = entry.nodes[0];
    assert_eq!(bound.joint, JointId::from_raw(1));
    assert_eq!(bound.node, node);
    assert!(
        bound.translation && !bound.rotation && !bound.scale,
        "only the authored channel is marked present"
    );
    // An unbound clip records the opposite fact.
    let mut plain = test_engine();
    let plain_root = spawn_root(
        &mut plain,
        3,
        vec![translate(0, Vec3::X, None)],
        true,
        IkMode::Gpu,
    );
    plain.run_frame(0.0);
    let plain = published(&plain, plain_root).expect("filled");
    assert!(!plain.node_tracks);
    assert!(plain.nodes.is_empty());
}

#[test]
fn published_locals_are_the_input_of_the_cpu_solver() {
    // The published pose equals the pose the CPU reference starts from even
    // when the solver then moves it: a half-weight two-bone solve changes
    // the chain, so the pre-IK snapshot must differ from the final pose.
    let mut engine = test_engine();
    let root = spawn_root(
        &mut engine,
        3,
        vec![translate(0, Vec3::new(0.1, 0.0, 0.0), None)],
        true,
        IkMode::Gpu,
    );
    engine.run_frame(0.0);
    let entry = published(&engine, root).expect("filled");
    let final_pose = matrices(&engine, root);
    let local_matrix = |trs: &JointTrs| {
        Mat4::from_scale_rotation_translation(trs.scale, trs.rotation, trs.translation)
    };
    assert!(
        entry
            .locals
            .iter()
            .enumerate()
            .any(|(joint, trs)| !local_matrix(trs).abs_diff_eq(final_pose[joint], 1e-5)),
        "IK must have moved the final pose away from the published input"
    );
    // Every published record round-trips through the storage layout.
    for trs in &entry.locals {
        let record = ornis_animation::IkJointLocal::from_trs(trs);
        assert_eq!(record.to_trs(), *trs);
    }
    let _ = JointTrs::IDENTITY;
}

/// `skel_sample` holds the ragdoll write lock for the pose walk. The
/// default CPU path must finish when that lane exists.
#[test]
fn sample_finishes_when_a_ragdoll_blend_lane_exists() {
    let mut engine = test_engine();
    let root = spawn_root(&mut engine, 2, Vec::new(), false, IkMode::Cpu);
    {
        let store = engine.world_mut().store_mut().expect("store");
        store.register::<RagdollBlend>();
        store.insert(root, RagdollBlend::default());
    }
    engine.run_frame(0.0);
    assert_eq!(matrices(&engine, root).len(), 2);
}

/// A crowd root has no `IkStack`. GPU sample still packs it, and the CPU
/// pose stays at the spawn identity because `finish_pose` is skipped.
#[test]
fn gpu_sample_packs_a_root_without_an_ik_stack() {
    let mut engine = test_engine();
    let root = spawn_root(
        &mut engine,
        2,
        vec![translate(0, Vec3::new(0.4, 0.0, 0.0), None)],
        false,
        IkMode::Gpu,
    );
    {
        let store = engine.world_mut().store_mut().expect("store");
        store.register::<IkMode>();
        store.register::<ornis_animation::SampleMode>();
        store.insert(root, IkMode::Gpu);
        store.insert(root, IkLocalPose::default());
        store.insert(root, ornis_animation::SampleMode::Gpu);
    }
    engine.run_frame(0.0);
    let store = engine.world().store().expect("store");
    let scene = ornis_animation::pack_sample_scene(store);
    assert_eq!(scene.slices.len(), 1, "the root without a stack packs");
    assert_eq!(scene.slices[0].root, root);
    assert!(
        matrices(&engine, root)
            .iter()
            .all(|matrix| matrix.abs_diff_eq(Mat4::IDENTITY, 1e-6)),
        "the skipped CPU pose stays at the spawn identity"
    );
}

/// Changing key values without changing key counts must invalidate the
/// cached sample library.
#[test]
fn clip_value_change_invalidates_sample_scene_cache() {
    let mut engine = test_engine();
    let root = spawn_root(
        &mut engine,
        2,
        vec![translate(0, Vec3::new(0.4, 0.0, 0.0), None)],
        true,
        IkMode::Gpu,
    );
    let playlist = {
        let store = engine.world_mut().store_mut().expect("store");
        store.register::<ornis_animation::SampleMode>();
        store.insert(root, ornis_animation::SampleMode::Gpu);
        store
            .read_lane::<SkelPlayer>()
            .and_then(|lane| lane.get(root).map(|player| player.clip.0))
            .expect("player")
    };
    engine.run_frame(0.0);
    let first = {
        let store = engine.world().store().expect("store");
        ornis_animation::pack_sample_scene(store)
    };
    assert_eq!(first.slices.len(), 1, "root is packed");
    {
        let store = engine.world_mut().store_mut().expect("store");
        let mut clip = store
            .read_cold_lane::<SkelClip>()
            .and_then(|lane| lane.get(playlist).cloned())
            .expect("clip");
        clip.tracks[0].translation.keys[0].value = Vec3::new(0.9, 0.0, 0.0);
        store.insert_cold(playlist, clip);
    }
    let store = engine.world().store().expect("store");
    let second = ornis_animation::pack_sample_scene(store);
    assert_eq!(second.slices.len(), 1, "root stays packed");
    assert_ne!(
        second.library, first.library,
        "new key values must rewrite the cached clip table"
    );
}

/// A crowd with many distinct clips stamps each clip once per walk and
/// notices when any one clip's keys change.
#[test]
fn many_distinct_clips_stamp_and_invalidate_the_cached_library() {
    const CLIPS: usize = 256;
    let mut store = ornis_core::SmartStore::new();
    let mut clip_ids = Vec::new();
    for index in 0..CLIPS {
        let clip = store.create_entity();
        store.insert_cold(
            clip,
            SkelClip {
                name: format!("clip{index}"),
                duration: 10.0,
                tracks: vec![translate(0, Vec3::new(index as f32 * 0.01, 0.0, 0.0), None)],
            },
        );
        let root = store.create_entity();
        store.insert(root, chain(2));
        store.insert(
            root,
            SkelPlayer {
                clip: ornis_animation::ClipId(clip),
                time: Seconds::ZERO,
                speed: Seconds::new(1.0),
                weight: Clamped01::ONE,
                playing: true,
                looping: true,
            },
        );
        store.insert(root, ornis_animation::SampleMode::Gpu);
        store.insert(root, IkMode::Gpu);
        clip_ids.push(clip);
    }
    let first = ornis_animation::pack_sample_scene(&store);
    assert_eq!(first.slices.len(), CLIPS);
    let second = ornis_animation::pack_sample_scene(&store);
    assert_eq!(
        second.library, first.library,
        "cursor-only frame reuses the library"
    );
    let mut clip = store
        .read_cold_lane::<SkelClip>()
        .and_then(|lane| lane.get(clip_ids[CLIPS - 1]).cloned())
        .expect("clip");
    clip.tracks[0].translation.keys[0].value = Vec3::new(3.0, 0.0, 0.0);
    store.insert_cold(clip_ids[CLIPS - 1], clip);
    let third = ornis_animation::pack_sample_scene(&store);
    assert_eq!(third.slices.len(), CLIPS);
    assert_ne!(
        third.library, first.library,
        "changing one of many clips must rewrite the library"
    );
}

/// The inertia capture frame stays on the CPU and out of the sample scene.
#[test]
fn inertia_capture_frame_stays_on_the_cpu() {
    let mut engine = test_engine();
    let root = spawn_root(
        &mut engine,
        2,
        vec![translate(0, Vec3::new(0.4, 0.0, 0.0), None)],
        true,
        IkMode::Gpu,
    );
    {
        let store = engine.world_mut().store_mut().expect("store");
        store.register::<ornis_animation::SampleMode>();
        store.register::<ornis_animation::SkelInertia>();
        store.insert(root, ornis_animation::SampleMode::Gpu);
        let player = store
            .read_lane::<SkelPlayer>()
            .and_then(|lane| lane.get(root).cloned())
            .expect("player");
        store.insert(
            root,
            ornis_animation::SkelInertia::new(player, Seconds::new(1.0)),
        );
    }
    {
        let store = engine.world().store().expect("store");
        assert!(
            !ornis_animation::sample_gpu_skips_cpu(store, root),
            "the capture frame still samples on the CPU"
        );
        assert!(
            ornis_animation::pack_sample_scene(store).slices.is_empty(),
            "pending inertia is not packed"
        );
    }
    engine.run_frame(0.0);
    assert!(
        matrices(&engine, root)
            .iter()
            .any(|matrix| !matrix.abs_diff_eq(Mat4::IDENTITY, 1e-5)),
        "the CPU sample wrote the capture pose"
    );
    let store = engine.world().store().expect("store");
    let captured = store
        .read_lane::<ornis_animation::SkelInertia>()
        .and_then(|lane| lane.get(root).map(|inertia| !inertia.pending()))
        .unwrap_or(false);
    assert!(captured, "the capture frame filled the inertia offsets");
}

/// A tree `pack_tree` rejects stays on the CPU and out of the scene.
#[test]
fn unpackable_tree_stays_on_the_cpu() {
    let mut engine = test_engine();
    let root = spawn_root(
        &mut engine,
        2,
        vec![translate(0, Vec3::new(0.4, 0.0, 0.0), None)],
        true,
        IkMode::Gpu,
    );
    {
        let store = engine.world_mut().store_mut().expect("store");
        store.register::<ornis_animation::SampleMode>();
        store.register::<ornis_animation::SkelTreePlayer>();
        store.register_cold::<ornis_animation::SkelTree>();
        store.insert(root, ornis_animation::SampleMode::Gpu);
        let clip = store
            .read_lane::<SkelPlayer>()
            .and_then(|lane| lane.get(root).map(|player| player.clip))
            .expect("clip");
        let leaf = store
            .read_lane::<SkelPlayer>()
            .and_then(|lane| lane.get(root).cloned())
            .expect("player");
        store.insert_cold(
            root,
            ornis_animation::SkelTree {
                nodes: vec![
                    ornis_animation::TreeNodeDef::Clip { clip },
                    ornis_animation::TreeNodeDef::Blend1d {
                        axis: 4,
                        children: vec![ornis_animation::TreeChild {
                            node: 0,
                            position: 0.0,
                        }],
                    },
                ],
                params: Vec::new(),
            },
        );
        let mut tree_player = ornis_animation::SkelTreePlayer::default();
        tree_player.leaves = vec![leaf];
        store.insert(root, tree_player);
    }
    engine.run_frame(1.0 / 60.0);
    let store = engine.world().store().expect("store");
    assert!(
        ornis_animation::pack_sample_scene(store).slices.is_empty(),
        "an unpackable tree is not packed"
    );
    assert!(!ornis_animation::sample_gpu_skips_cpu(store, root));
}
