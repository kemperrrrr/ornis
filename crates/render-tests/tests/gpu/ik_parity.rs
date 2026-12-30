// qual:allow(srp, file_length=1100) reason: "one gate binary: the scene, the reference and the readback are one test file, now covering the Ragdoll, node-attach and attach motion-history paths too; splitting it would duplicate the harness"
//! GPU-IK palette parity (issue #381): the compute pass `IK → FK →`
//! palette` must write the same `SkinJoint` records as the CPU reference
//! `apply_ik_stack` → `compose_model_matrices` → `skinning_matrices` →
//! `joint_normal_matrix`, within [`CPU_GPU_TOLERANCE`].
//!
//! The scene runs the real sample stage in [`IkMode::Gpu`] (so the pre-IK
//! pose lane is published *and* the CPU reference pose is solved), extracts
//! through the production extraction, stages the entry with the production
//! upload, and dispatches the generated kernel on a headless device. Only
//! the test reads the palette back.
//!
//! Skip contract: returns early with a note when no wgpu adapter exists
//! (same as the other headless gates; CI provides lavapipe).

// The harness is shared across the gate binaries; this gate uses only the
// adapter acquisition.
#[allow(dead_code)]
use super::common;

use glam::{Mat4, Quat, Vec3};
use ornis_animation::{
    BasePull, CPU_GPU_TOLERANCE, CcdIk, ClipId, ConeLimit, Effector, HingeLimit, IkLocalPose,
    IkMode, IkStack, JointId, JointLimits, JointPose, JointTrack, JointTrs, Key, KeyTrack, LookAt,
    RagdollBlend, RagdollCompute, SkelClip, SkelPlayer, SkelSampleSystem, Skeleton, SkinnedMesh,
    SpineCurve, SpineCurves, SpineLut, SwingTwistLimit, ThreeBoneIk, TwoBoneIk, TwoBonePole,
    joint_normal_matrix, skinning_matrices,
};
use ornis_assets::scene::{MaterialDesc, MeshDesc, TransformDesc};
use ornis_core::units::{Clamped01, Seconds};
use ornis_core::{Entity, SmartStore};
use ornis_render::extraction::extract_render_data;
use ornis_render::ik::{IkBufferCache, IkCompute};
use ornis_render::skinning::{PALETTE_BYTE_SIZE, SkinJoint};

/// Joints of the test skeleton: a five-link chain.
const JOINTS: usize = 5;
/// Palette slot the entry is staged at (the pass must honour the meta slot).
const SLOT: u32 = 1;

/// Rest pose: joint `i > 0` offset one unit along +X, non-uniform scale on
/// joint 1 (the palette must use the inverse transpose).
fn rest() -> Vec<ornis_animation::JointTrs> {
    (0..JOINTS)
        .map(|index| ornis_animation::JointTrs {
            translation: if index == 0 { Vec3::ZERO } else { Vec3::X },
            rotation: Quat::IDENTITY,
            scale: if index == 1 {
                Vec3::new(2.0, 0.5, 1.5)
            } else {
                Vec3::ONE
            },
        })
        .collect()
}

/// Chain skeleton with non-identity bind inverses (palette ≠ model).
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
        (0..JOINTS)
            .map(|index| Mat4::from_translation(Vec3::X * index as f32))
            .collect(),
        (0..JOINTS).map(|index| format!("joint{index}")).collect(),
    )
    .with_rest(rest())
}

/// Constant translation track.
fn translation(value: Vec3) -> KeyTrack<Vec3> {
    KeyTrack::linear(vec![Key { time: 0.0, value }])
}

/// Constant rotation track.
fn rotation(value: Quat) -> KeyTrack<Quat> {
    KeyTrack::linear(vec![Key { time: 0.0, value }])
}

/// The IK stack under test: base pull, two two-bone chains (the pull's
/// weighted mean and effector sequencing) and a look-at, all on the same
/// weight.
fn stack(weight: f32, target: Vec3, with_ccd: bool) -> IkStack {
    let mut effectors = vec![
        Effector::TwoBone(TwoBoneIk {
            root: JointId::from_raw(0),
            mid: JointId::from_raw(1),
            end: JointId::from_raw(2),
            target,
            weight: Clamped01::new(weight),
        }),
        Effector::TwoBone(TwoBoneIk {
            root: JointId::from_raw(1),
            mid: JointId::from_raw(2),
            end: JointId::from_raw(3),
            target: target + Vec3::new(0.5, -0.5, 0.25),
            weight: Clamped01::new(weight),
        }),
        Effector::LookAt(LookAt {
            joint: JointId::from_raw(3),
            target: Vec3::new(2.0, 1.0, -1.0),
            aim: Vec3::X,
            weight: Clamped01::new(weight),
        }),
        // Explicit bend plane: the pole picks the hinge side.
        Effector::PoleTwoBone(TwoBonePole {
            chain: TwoBoneIk {
                root: JointId::from_raw(0),
                mid: JointId::from_raw(1),
                end: JointId::from_raw(2),
                target: target + Vec3::new(-0.5, 0.25, 0.0),
                weight: Clamped01::new(weight),
            },
            pole: Vec3::new(0.0, 0.0, 1.0),
        }),
    ];
    if with_ccd {
        // Tail CCD: the iterative solver runs on the GPU too, with the CPU's
        // iteration cap and early exit. The target is far past reach so both
        // sides run every sweep.
        effectors.push(Effector::Ccd(CcdIk {
            root: JointId::from_raw(2),
            end: JointId::from_raw(4),
            target: Vec3::new(10.0, 10.0, 10.0),
            weight: Clamped01::new(weight),
        }));
    }
    IkStack {
        effectors,
        base: Some(BasePull {
            joint: JointId::from_raw(0),
            weight: Clamped01::new(weight),
        }),
    }
}

/// A physical ragdoll pose deviating from the animated one, blended at one
/// uniform weight per joint (the scale is unused by the blend).
fn ragdoll(weight: f32) -> RagdollBlend {
    RagdollBlend {
        physical: (0..JOINTS)
            .map(|index| {
                let joint = index as f32 + 1.0;
                JointTrs {
                    translation: Vec3::new(0.08, -0.04, 0.02) * joint,
                    rotation: Quat::from_rotation_x(0.2 * joint)
                        * Quat::from_rotation_z(-0.1 * joint),
                    scale: Vec3::ONE,
                }
            })
            .collect(),
        weights: vec![Clamped01::new(weight); JOINTS],
        ..Default::default()
    }
}

/// Registers every lane the IK scene touches.
fn register(store: &mut SmartStore) {
    store.register::<SkelPlayer>();
    store.register::<Skeleton>();
    store.register::<JointPose>();
    store.register::<IkStack>();
    store.register::<IkMode>();
    store.register::<IkLocalPose>();
    store.register::<SkinnedMesh>();
    store.register::<TransformDesc>();
    store.register::<JointLimits>();
    store.register::<SpineCurves>();
    store.register::<SpineLut>();
    store.register::<RagdollBlend>();
    store.register::<RagdollCompute>();
    store.register_cold::<SkelClip>();
}

/// One skinned triangle driven by the IK skeleton at `weight`, with an
/// optional ragdoll blend on the root: a blend installs the GPU compute
/// placement too, so the root stays on the GPU path exactly when the mode
/// allows it.
fn world(stack: IkStack, ragdoll: Option<RagdollBlend>) -> (ornis_core::Engine, Entity, Entity) {
    let mut engine = ornis_core::Engine::new();
    let store = engine.world_mut().store_mut().expect("store");
    register(store);
    let playlist = store.create_entity();
    store.insert_cold(
        playlist,
        SkelClip {
            name: "ik".to_string(),
            duration: 10.0,
            tracks: vec![
                JointTrack {
                    joint: JointId::from_raw(0),
                    node: None,
                    translation: translation(Vec3::new(0.25, 0.0, 0.0)),
                    rotation: KeyTrack::linear(Vec::new()),
                    scale: KeyTrack::linear(Vec::new()),
                },
                JointTrack {
                    joint: JointId::from_raw(1),
                    node: None,
                    translation: KeyTrack::linear(Vec::new()),
                    rotation: rotation(Quat::from_rotation_z(0.4)),
                    scale: KeyTrack::linear(Vec::new()),
                },
            ],
        },
    );
    let root = store.create_entity();
    store.insert(root, TransformDesc::IDENTITY);
    store.insert(root, skeleton());
    store.insert(root, JointPose::identity(JOINTS));
    store.insert(
        root,
        SkelPlayer {
            clip: ClipId(playlist),
            time: Seconds::ZERO,
            speed: Seconds::new(1.0),
            weight: Clamped01::ONE,
            playing: true,
            looping: true,
        },
    );
    store.insert(root, stack);
    // §8.10 limits on three joints: the sample stage clamps after the stack,
    // the extraction appends the same records to the GPU stream.
    store.insert(
        root,
        JointLimits {
            hinges: vec![HingeLimit {
                joint: JointId::from_raw(3),
                axis: Vec3::X,
                min: -0.5,
                max: 0.5,
            }],
            cones: vec![ConeLimit {
                joint: JointId::from_raw(4),
                axis: Vec3::Y,
                half_angle: 0.4,
            }],
            swings: vec![SwingTwistLimit {
                joint: JointId::from_raw(1),
                twist_axis: Vec3::X,
                swing: 0.6,
                twist: 0.4,
            }],
        },
    );
    // §8.11: one spine curve over the whole chain, shaped by a staged 3D
    // LUT (a ramp along x, different from the analytic `t²` profile).
    store.insert(
        root,
        SpineCurves {
            curves: vec![SpineCurve {
                root: JointId::from_raw(0),
                end: JointId::from_raw(4),
                axis: Vec3::Z,
                angle: 0.8,
                weight: Clamped01::ONE,
            }],
        },
    );
    store.insert(
        root,
        SpineLut::new(
            (0..64)
                .map(|index| ((index % 4) as f32 + 1.0) / 4.0)
                .collect(),
        ),
    );
    store.insert(root, IkMode::Gpu);
    let mesh = store.create_entity();
    store.insert(mesh, TransformDesc::IDENTITY);
    store.insert(root, IkLocalPose::default());
    store.insert(
        mesh,
        MeshDesc::Custom {
            positions: vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            indices: vec![0, 1, 2],
        },
    );
    store.insert(
        mesh,
        MaterialDesc::Dielectric {
            base_color: [0.5, 0.5, 0.5],
            roughness: Clamped01::new(0.5),
            emission: [0.0, 0.0, 0.0],
            metallic: ornis_core::Metallic::new(0.0),
        },
    );
    store.insert(
        mesh,
        SkinnedMesh::new(
            root,
            vec![[0, 1, 0, 0], [1, 2, 0, 0], [2, 3, 0, 0]],
            vec![[1.0, 0.0, 0.0, 0.0]; 3],
            vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            vec![[0.0, 0.0, 1.0]; 3],
            vec![[0.0, 0.0]; 3],
            vec![0, 1, 2],
        ),
    );
    if let Some(blend) = ragdoll {
        store.insert(root, blend);
        store.insert(root, RagdollCompute::Gpu);
    }
    (engine, root, mesh)
}

/// The CPU reference palette of `root`: post-IK pose times bind inverse.
pub(crate) fn reference_palette(store: &SmartStore, root: Entity) -> Vec<Mat4> {
    let skeleton = store
        .read_lane::<Skeleton>()
        .and_then(|lane| lane.get(root).cloned())
        .expect("skeleton");
    let pose = store
        .read_lane::<JointPose>()
        .and_then(|lane| lane.get(root).cloned())
        .expect("pose");
    skinning_matrices(&pose.matrices, &skeleton.inverse_bind)
}

/// Runs the compute pass for one extracted entry and reads its palette slot.
// qual:allow(dry, boilerplate) reason: "the wgpu buffer/encoder boilerplate is the direct form of a one-shot dispatch"
fn run_gpu(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    entry: &ornis_render::extraction::CustomMeshEntry,
) -> Vec<SkinJoint> {
    let ik = entry.ik.as_ref().expect("the root is admitted");
    assert_eq!(ik.root_count, 1, "one root record");
    assert_eq!(ik.roots.len(), 32, "one meta record");
    let palette = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("ik palette"),
        size: u64::from(SLOT + 1) * PALETTE_BYTE_SIZE as u64,
        usage: wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::COPY_SRC
            | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut cache = IkBufferCache::default();
    let draw = cache.stage(device, queue, ik, &[SLOT], Vec::new());
    let compute = IkCompute::new(device);
    let mut encoder = device.create_command_encoder(&Default::default());
    // The node stage patches attached objects' records in place; this scene
    // has no attachments, so the buffer only has to exist (one record).
    let per_object = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("ik per-object"),
        size: 52 * 4,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    compute.record(device, &mut encoder, &draw, &palette, &per_object);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("ik readback"),
        size: PALETTE_BYTE_SIZE as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let offset = u64::from(SLOT) * PALETTE_BYTE_SIZE as u64;
    encoder.copy_buffer_to_buffer(&palette, offset, &readback, 0, PALETTE_BYTE_SIZE as u64);
    queue.submit(Some(encoder.finish()));
    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll readback");
    let data = slice.get_mapped_range().expect("mapped range");
    bytemuck::cast_slice::<u8, SkinJoint>(&data[..JOINTS * std::mem::size_of::<SkinJoint>()])
        .to_vec()
}

/// One stack's full path: sample, extract, dispatch, compare.
// qual:allow(srp, max_parameters=6) reason: "the device, the queue and the staged stack plus its tolerance"
fn expect_parity(device: &wgpu::Device, queue: &wgpu::Queue, stack: IkStack, tolerance: f32) {
    expect_parity_with_blend(device, queue, stack, None, tolerance);
}

/// [`expect_parity`] with an optional ragdoll blend staged on the root: the
/// CPU sample blends it after IK (the reference) and the kernel must blend
/// the uploaded records at the same point.
fn expect_parity_with_blend(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    stack: IkStack,
    ragdoll: Option<RagdollBlend>,
    tolerance: f32,
) {
    let (mut engine, root, _mesh) = world(stack, ragdoll);
    engine.add_stage_system(ornis_core::Stage::PostFrame, SkelSampleSystem::new());
    engine.run_frame(1.0 / 60.0);
    let upload = {
        let store = engine.world().store().expect("store");
        let pose = store
            .read_lane::<JointPose>()
            .and_then(|lane| lane.get(root).cloned())
            .expect("pose");
        let local = store
            .read_lane::<IkLocalPose>()
            .and_then(|lane| lane.get(root).cloned())
            .expect("pre-ik lane");
        assert_eq!(local.locals.len(), JOINTS, "pre-ik pose published");
        // The CPU reference really solved the stack: the post-IK pose differs
        // from the published pre-IK input.
        assert!(
            pose.matrices
                .iter()
                .zip(local.locals.iter())
                .any(|(model, trs)| !model.abs_diff_eq(
                    Mat4::from_scale_rotation_translation(trs.scale, trs.rotation, trs.translation),
                    1e-5
                )),
            "the stack must move the pose"
        );
        extract_render_data(store)
    };
    let entry = &upload.custom_meshes[0];
    assert_eq!(
        entry.skinning,
        ornis_animation::SkinningMode::Gpu,
        "the entry draws through the GPU skin path"
    );
    assert!(
        entry.joint_palette.is_none(),
        "no host palette for a GPU-IK root"
    );
    assert_eq!(entry.motion_valid, ornis_render::MotionValidity::Invalid);
    let gpu = run_gpu(device, queue, entry);
    let reference = {
        let store = engine.world().store().expect("store");
        reference_palette(store, root)
    };
    for (index, (joint, expected)) in gpu.iter().zip(reference.iter()).enumerate() {
        let got = Mat4::from_cols_array_2d(&joint.matrix);
        let drift = (got - *expected)
            .to_cols_array()
            .iter()
            .map(|v| v * v)
            .sum::<f32>()
            .sqrt();
        assert!(
            drift < tolerance,
            "joint {index}: skin matrix drifts {drift}\n\
             gpu {got:?}\n cpu {expected:?}"
        );
        let expected_normal = joint_normal_matrix(expected);
        let got_normal = Mat4::from_cols_array_2d(&joint.normal_matrix);
        let normal_drift = (got_normal - expected_normal)
            .to_cols_array()
            .iter()
            .map(|v| v * v)
            .sum::<f32>()
            .sqrt();
        assert!(
            normal_drift < tolerance,
            "joint {index}: normal matrix drifts {normal_drift}"
        );
    }
}

#[test]
fn gpu_ik_palette_matches_the_cpu_reference() {
    let Some((_adapter, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    // Weight 0 is the strict no-op, 0.5 the half blend, 1 the full solve.
    for weight in [0.0, 0.5, 1.0] {
        expect_parity(
            &device,
            &queue,
            stack(weight, Vec3::new(1.0, 1.0, 0.5), false),
            CPU_GPU_TOLERANCE,
        );
    }
}

#[test]
fn near_full_extension_keeps_the_ordinary_tolerance() {
    // A target past the chain reach clamps `d` to `l1 + l2`, where the angle
    // is ill-conditioned if it is recovered through `acos`. Both sides use
    // the stable area-derived sine instead, so the ordinary tolerance holds.
    let Some((_adapter, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    expect_parity(
        &device,
        &queue,
        stack(1.0, Vec3::new(2.0, 0.3, 0.0), false),
        CPU_GPU_TOLERANCE,
    );
}

/// Tolerance of the iterative CCD chain: eight sweeps of arc/normalize
/// amplify the independent rounding of CPU and GPU far more than one
/// closed-form fold, and the early exit is a threshold (a one-sweep
/// difference is a discrete jump). The math is the same on both sides; the
/// comparison is honest about the iteration, not hiding a different solver.
const CCD_TOLERANCE: f32 = 2e-3;

#[test]
fn ccd_chain_matches_the_cpu_reference_within_the_iterative_tolerance() {
    // The CCD target is far past reach, so both sides run the full eight
    // sweeps instead of racing the early-exit threshold.
    let Some((_adapter, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    for weight in [0.0, 0.5, 1.0] {
        expect_parity(
            &device,
            &queue,
            stack(weight, Vec3::new(1.0, 1.0, 0.5), true),
            CCD_TOLERANCE,
        );
    }
}

#[test]
fn meshes_of_one_root_share_one_ik_record() {
    // The extraction packs one record per skeleton root: two meshes of the
    // same root reference the same `Arc`, so the renderer dispatches one
    // solve and writes both palette slots.
    let (mut engine, root, mesh) = world(stack(1.0, Vec3::new(1.0, 1.0, 0.5), false), None);
    {
        let store = engine.world_mut().store_mut().expect("store");
        let skin = store
            .read_lane::<SkinnedMesh>()
            .and_then(|lane| lane.get(mesh).cloned())
            .expect("skin");
        let second = store.create_entity();
        store.insert(second, TransformDesc::IDENTITY);
        store.insert(
            second,
            MeshDesc::Custom {
                positions: vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                indices: vec![0, 1, 2],
            },
        );
        store.insert(
            second,
            MaterialDesc::Dielectric {
                base_color: [0.5, 0.5, 0.5],
                roughness: Clamped01::new(0.5),
                emission: [0.0, 0.0, 0.0],
                metallic: ornis_core::Metallic::new(0.0),
            },
        );
        store.insert(second, skin);
    }
    engine.add_stage_system(ornis_core::Stage::PostFrame, SkelSampleSystem::new());
    engine.run_frame(1.0 / 60.0);
    let upload = {
        let store = engine.world().store().expect("store");
        extract_render_data(store)
    };
    assert_eq!(upload.custom_meshes.len(), 2);
    let first = upload.custom_meshes[0].ik.as_ref().expect("admitted");
    let second = upload.custom_meshes[1].ik.as_ref().expect("admitted");
    assert!(
        std::ptr::eq(first.as_ref(), second.as_ref()),
        "one packed record per root, shared by its meshes"
    );
    assert_eq!(first.root, root);
    assert!(
        upload
            .custom_meshes
            .iter()
            .all(|entry| entry.joint_palette.is_none())
    );
}

/// Pole-only stack: isolates the explicit bend plane from the other effectors.
#[test]
fn a_pole_only_stack_matches_the_cpu_reference() {
    let Some((_adapter, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let pole = IkStack {
        effectors: vec![Effector::PoleTwoBone(TwoBonePole {
            chain: TwoBoneIk {
                root: JointId::from_raw(0),
                mid: JointId::from_raw(1),
                end: JointId::from_raw(2),
                target: Vec3::new(0.5, 1.2, 0.0),
                weight: Clamped01::ONE,
            },
            pole: Vec3::Z,
        })],
        base: None,
    };
    expect_parity(&device, &queue, pole, CPU_GPU_TOLERANCE);
}

/// Three-bone stack: two analytic chains (the second with a non-unit bend
/// ratio, so the ratio lane is exercised) and a base pull that must not
/// move (a three-bone chain never pulls).
fn three_bone_stack(weight: f32) -> IkStack {
    let mut second = ThreeBoneIk::new(
        JointId::from_raw(1),
        JointId::from_raw(2),
        JointId::from_raw(3),
        JointId::from_raw(4),
        Vec3::new(0.5, -1.0, 0.75),
        Clamped01::new(weight),
    );
    second.ratio = 0.5;
    IkStack {
        effectors: vec![
            Effector::ThreeBone(ThreeBoneIk::new(
                JointId::from_raw(0),
                JointId::from_raw(1),
                JointId::from_raw(2),
                JointId::from_raw(3),
                Vec3::new(1.2, 1.0, 0.4),
                Clamped01::new(weight),
            )),
            Effector::ThreeBone(second),
        ],
        base: Some(BasePull {
            joint: JointId::from_raw(0),
            weight: Clamped01::ONE,
        }),
    }
}

#[test]
fn a_three_bone_stack_matches_the_cpu_reference() {
    let Some((_adapter, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    for weight in [0.0, 0.5, 1.0] {
        expect_parity(&device, &queue, three_bone_stack(weight), CPU_GPU_TOLERANCE);
    }
}

#[test]
fn the_parity_stack_stages_every_solver_family() {
    // No device: this pins what the GPU parity covers, so a family dropped
    // from the scene (limits, curve, pole, ...) fails here instead of
    // silently losing its parity check.
    let (mut engine, root, _mesh) = world(stack(1.0, Vec3::new(1.0, 1.0, 0.5), false), None);
    engine.add_stage_system(ornis_core::Stage::PostFrame, SkelSampleSystem::new());
    engine.run_frame(1.0 / 60.0);
    let upload = {
        let store = engine.world().store().expect("store");
        extract_render_data(store)
    };
    let ik = upload.custom_meshes[0].ik.as_ref().expect("admitted");
    let kinds: Vec<u32> = ik
        .effectors
        .chunks_exact(16)
        .map(|record| record[0])
        .collect();
    for kind in [
        ornis_animation::IkEffectorGpu::KIND_TWO_BONE,
        ornis_animation::IkEffectorGpu::KIND_LOOK_AT,
        ornis_animation::IkEffectorGpu::KIND_POLE_TWO_BONE,
        ornis_animation::IkEffectorGpu::KIND_HINGE,
        ornis_animation::IkEffectorGpu::KIND_CONE,
        ornis_animation::IkEffectorGpu::KIND_SWING_TWIST,
        ornis_animation::IkEffectorGpu::KIND_CURVE,
    ] {
        assert!(kinds.contains(&kind), "missing staged kind {kind}");
    }
    let _ = root;
}

/// Scene with node-bound joint tracks and objects attached under the nodes:
/// a three-joint chain whose nodes mirror the skeleton rest, one sphere child
/// of joint 1 and one static custom child of joint 2.
///
/// Joint 2's track authors rotation only, so its node translation must keep
/// the staged fallback (the CPU node write does the same).
// qual:allow(complexity, max_function_lines=129) reason: "one fixture: hierarchy nodes, two attached objects, the driving clip and the skinned root; splitting it would spread a single scene's setup"
fn node_world() -> (ornis_core::Engine, Entity, Vec<Entity>, Vec<Entity>) {
    use ornis_animation::{ClipId, JointTrack, KeyTrack, SkelPlayer};
    use ornis_core::units::Seconds;
    use ornis_core::{ChildOf, GlobalTransform, Transform};
    let mut engine = ornis_core::Engine::new();
    let store = engine.world_mut().store_mut().expect("store");
    register(store);
    store.register::<Transform>();
    store.register::<GlobalTransform>();
    store.register::<ChildOf>();
    store.register::<ornis_core::Children>();
    let rest = rest();
    // Nodes mirror the skeleton rest under one root.
    let mut nodes: Vec<Entity> = Vec::with_capacity(JOINTS);
    for index in 0..JOINTS {
        let node = store.create_entity();
        let local = Transform {
            translation: rest[index].translation,
            rotation: ornis_core::units::UnitQuat::IDENTITY,
            scale: rest[index].scale,
        };
        store.insert(node, local);
        store.insert(node, GlobalTransform::from_local(local));
        if index > 0 {
            store.insert(node, ChildOf(nodes[index - 1]));
        }
        nodes.push(node);
    }
    // Objects attached to the nodes: a sphere under joint 1, a static custom
    // under joint 2 (the custom slot is only known at staging).
    let sphere = store.create_entity();
    store.insert(
        sphere,
        Transform::from_translation(Vec3::new(0.0, 1.0, 0.0)),
    );
    store.insert(sphere, GlobalTransform::from_local(Transform::IDENTITY));
    store.insert(sphere, ChildOf(nodes[1]));
    store.insert(sphere, TransformDesc::IDENTITY);
    store.insert(
        sphere,
        MeshDesc::Sphere {
            radius: ornis_core::units::PositiveF32::expect_valid(0.5),
            segments: 16,
            rings: 12,
        },
    );
    store.insert(sphere, dielectric());
    let custom = store.create_entity();
    store.insert(
        custom,
        Transform::from_translation(Vec3::new(0.0, 0.0, 1.0)),
    );
    store.insert(custom, GlobalTransform::from_local(Transform::IDENTITY));
    store.insert(custom, ChildOf(nodes[2]));
    store.insert(custom, TransformDesc::IDENTITY);
    store.insert(
        custom,
        MeshDesc::Custom {
            positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            indices: vec![0, 1, 2],
        },
    );
    store.insert(custom, dielectric());
    let playlist = store.create_entity();
    store.insert_cold(
        playlist,
        SkelClip {
            name: "nodes".to_string(),
            duration: 10.0,
            tracks: vec![
                JointTrack {
                    joint: JointId::from_raw(1),
                    node: Some(nodes[1]),
                    translation: translation(Vec3::new(0.25, 0.5, 0.0)),
                    rotation: rotation(Quat::from_rotation_z(0.4)),
                    scale: KeyTrack::linear(Vec::new()),
                },
                JointTrack {
                    joint: JointId::from_raw(2),
                    node: Some(nodes[2]),
                    translation: KeyTrack::linear(Vec::new()),
                    rotation: rotation(Quat::from_rotation_y(-0.3)),
                    scale: KeyTrack::linear(Vec::new()),
                },
            ],
        },
    );
    let root = store.create_entity();
    store.insert(root, TransformDesc::IDENTITY);
    store.insert(root, skeleton());
    store.insert(root, JointPose::identity(JOINTS));
    store.insert(
        root,
        SkelPlayer {
            clip: ClipId(playlist),
            time: Seconds::ZERO,
            speed: Seconds::new(1.0),
            weight: Clamped01::ONE,
            playing: true,
            looping: true,
        },
    );
    store.insert(root, stack(1.0, Vec3::new(1.0, 1.0, 0.5), false));
    store.insert(root, IkMode::Gpu);
    store.insert(root, IkLocalPose::default());
    let mesh = store.create_entity();
    store.insert(mesh, TransformDesc::IDENTITY);
    store.insert(
        mesh,
        MeshDesc::Custom {
            positions: vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            indices: vec![0, 1, 2],
        },
    );
    store.insert(mesh, dielectric());
    store.insert(
        mesh,
        SkinnedMesh::new(
            root,
            vec![[0, 1, 0, 0], [1, 2, 0, 0], [2, 3, 0, 0]],
            vec![[1.0, 0.0, 0.0, 0.0]; 3],
            vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            vec![[0.0, 0.0, 1.0]; 3],
            vec![[0.0, 0.0]; 3],
            vec![0, 1, 2],
        ),
    );
    (engine, root, nodes, vec![sphere, custom])
}

/// Neutral dielectric material.
fn dielectric() -> MaterialDesc {
    MaterialDesc::Dielectric {
        base_color: [0.5, 0.5, 0.5],
        roughness: Clamped01::new(0.5),
        emission: [0.0, 0.0, 0.0],
        metallic: ornis_core::Metallic::new(0.0),
    }
}

/// One dispatched frame's readable outputs: the solver scratch (node models
/// live there), the per-object records the node stage patches, and the
/// attached objects its history rotates.
struct GpuNodeFrame {
    scratch: Vec<u32>,
    per_object: Vec<u32>,
    attach_targets: Vec<Entity>,
}

/// Model matrix at word `at` of a `u32` buffer of `f32` bits.
fn matrix_at(words: &[u32], at: usize) -> Mat4 {
    let mut columns = [[0.0f32; 4]; 4];
    for (column, lane) in columns.iter_mut().enumerate() {
        for (row, value) in lane.iter_mut().enumerate() {
            *value = f32::from_bits(words[at + column * 4 + row]);
        }
    }
    Mat4::from_cols_array_2d(&columns)
}

/// Runs the compute pass of `entry` with its attachment slots resolved and
/// reads the scratch and per-object buffers back (test-only readback; the
/// frame path never does this).
// qual:allow(dry, boilerplate) reason: "the wgpu buffer/encoder boilerplate is the direct form of a one-shot dispatch"
fn run_gpu_nodes(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    entry: &ornis_render::extraction::CustomMeshEntry,
    per_object_slots: u32,
    resolved: &std::collections::HashMap<Entity, u32>,
) -> GpuNodeFrame {
    let ik = entry.ik.as_ref().expect("the root is admitted");
    let palette = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("ik palette"),
        size: u64::from(SLOT + 1) * PALETTE_BYTE_SIZE as u64,
        usage: wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::COPY_SRC
            | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let per_object = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("ik per-object"),
        size: u64::from(per_object_slots) * 52 * 4,
        usage: wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::COPY_SRC
            | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut cache = IkBufferCache::default();
    let nodes = ik.nodes_with_slots(resolved);
    // The slot-aware stage carries the attached objects whose records the
    // solve patches: the motion history rotates them by entity. The palette
    // target is only set for entries that draw skinned on the GPU; this
    // fixture's attached objects are a sphere and a static custom.
    let attach_targets: Vec<ornis_render::ik::AttachStage> = ik
        .attach_targets
        .iter()
        .filter_map(|entity| resolved.get(entity).map(|slot| (*entity, *slot)))
        .map(|(entity, instance_slot)| ornis_render::ik::AttachStage {
            entity,
            instance_slot,
            palette: None,
        })
        .collect();
    let draw = cache.stage_group(
        device,
        queue,
        ornis_render::ik::IkStage {
            entry: ik,
            nodes: &nodes,
            slots: &[SLOT],
            history: Vec::new(),
            attach_targets,
        },
    );
    let compute = IkCompute::new(device);
    let mut encoder = device.create_command_encoder(&Default::default());
    compute.record(device, &mut encoder, &draw, &palette, &per_object);
    let scratch_bytes = u64::from(ik.scratch_words) * 4;
    let scratch_read = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("ik scratch readback"),
        size: scratch_bytes,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let object_read = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("ik objects readback"),
        size: u64::from(per_object_slots) * 52 * 4,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_buffer_to_buffer(draw.buffers.scratch(), 0, &scratch_read, 0, scratch_bytes);
    encoder.copy_buffer_to_buffer(
        &per_object,
        0,
        &object_read,
        0,
        u64::from(per_object_slots) * 52 * 4,
    );
    queue.submit(Some(encoder.finish()));
    let scratch = bytemuck::cast_slice::<u8, u32>(&read_buffer(device, &scratch_read)).to_vec();
    let per_object = bytemuck::cast_slice::<u8, u32>(&read_buffer(device, &object_read)).to_vec();
    GpuNodeFrame {
        scratch,
        per_object,
        attach_targets: draw.attach_targets.clone(),
    }
}

/// Maps `buffer` and returns its bytes (test-only readback; the frame path
/// never does this).
fn read_buffer(device: &wgpu::Device, buffer: &wgpu::Buffer) -> Vec<u8> {
    let slice = buffer.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll readback");
    slice.get_mapped_range().expect("mapped range").to_vec()
}

#[test]
fn node_poses_and_attached_objects_are_written_on_the_gpu() {
    use ornis_animation::{
        IK_NODE_GLOBAL_ROTATION, IK_NODE_GLOBAL_SCALE, IK_NODE_GLOBAL_TRANSLATION, IK_NODE_WORDS,
    };
    use ornis_core::GlobalTransform;
    let Some((_adapter, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let (mut engine, _root, nodes, attached) = node_world();
    engine.add_stage_system(ornis_core::Stage::PostFrame, SkelSampleSystem::new());
    engine.run_frame(1.0 / 60.0);
    let upload = {
        let store = engine.world().store().expect("store");
        extract_render_data(store)
    };
    let entry = upload
        .custom_meshes
        .iter()
        .find(|entry| entry.ik.is_some())
        .expect("skinned entry");
    let ik = entry.ik.as_ref().expect("admitted with node tracks");
    // Final per-object slots: the sphere instances, then the staged customs
    // in extraction order.
    let mut resolved = std::collections::HashMap::new();
    for (index, entity) in upload.instance_entities.iter().enumerate() {
        resolved.insert(*entity, index as u32);
    }
    let custom_base = upload.instances.len() as u32;
    for (index, entry) in upload.custom_meshes.iter().enumerate() {
        resolved.insert(entry.entity, custom_base + index as u32);
    }
    let slots = custom_base + upload.custom_meshes.len() as u32;
    assert_eq!(
        ik.attach_targets.len(),
        2,
        "both attached objects are discovered"
    );
    let frame = run_gpu_nodes(&device, &queue, entry, slots, &resolved);
    assert_eq!(
        frame.attach_targets, ik.attach_targets,
        "the staged draw carries every attached object to the motion history"
    );
    let store = engine.world().store().expect("store");
    let globals = store.read_lane::<GlobalTransform>().expect("globals");
    let node_offset = ik.roots[ornis_render::ik::META_NODE_OFFSET as usize] as usize;
    let node_count = ik.roots[ornis_render::ik::META_NODE_COUNT as usize] as usize;
    assert_eq!(
        node_count, 3,
        "the two bound nodes plus their shared root ancestor pack, parent first"
    );
    for (record, entity) in nodes[..node_count].iter().enumerate() {
        let expected = globals.get(*entity).expect("propagated node");
        let at = node_offset + record * IK_NODE_WORDS as usize;
        let word = |offset: u32| f32::from_bits(frame.scratch[at + offset as usize]);
        let translation = Vec3::new(
            word(IK_NODE_GLOBAL_TRANSLATION),
            word(IK_NODE_GLOBAL_TRANSLATION + 1),
            word(IK_NODE_GLOBAL_TRANSLATION + 2),
        );
        let rotation = Quat::from_xyzw(
            word(IK_NODE_GLOBAL_ROTATION),
            word(IK_NODE_GLOBAL_ROTATION + 1),
            word(IK_NODE_GLOBAL_ROTATION + 2),
            word(IK_NODE_GLOBAL_ROTATION + 3),
        );
        let scale = Vec3::new(
            word(IK_NODE_GLOBAL_SCALE),
            word(IK_NODE_GLOBAL_SCALE + 1),
            word(IK_NODE_GLOBAL_SCALE + 2),
        );
        assert!(
            translation.abs_diff_eq(expected.translation, CPU_GPU_TOLERANCE)
                && rotation.abs_diff_eq(expected.rotation.get(), CPU_GPU_TOLERANCE)
                && scale.abs_diff_eq(expected.scale, CPU_GPU_TOLERANCE),
            "node record {record} global drifts\n gpu {:?}/{:?}/{:?}\n cpu {:?}/{:?}/{:?}",
            translation,
            rotation,
            scale,
            expected.translation,
            expected.rotation,
            expected.scale
        );
    }
    // Attached objects: the sphere's per-object record and the static
    // custom's, both against the CPU extraction's model (the frame the CPU
    // path would draw).
    let sphere_slot = resolved[&attached[0]];
    let custom_index = upload
        .custom_meshes
        .iter()
        .position(|entry| entry.entity == attached[1])
        .expect("custom instance");
    let custom_slot = resolved[&attached[1]];
    let expectations = [
        (
            sphere_slot,
            upload.instances[sphere_slot as usize].model_matrix,
        ),
        (
            custom_slot,
            upload.custom_meshes[custom_index].instance.model_matrix,
        ),
    ];
    for (slot, expected) in expectations {
        let got = matrix_at(&frame.per_object, slot as usize * 52);
        assert!(
            got.abs_diff_eq(expected, CPU_GPU_TOLERANCE),
            "attached slot {slot} drifts\n gpu {got:?}\n cpu {expected:?}"
        );
    }
    assert_eq!(
        ik.roots[ornis_render::ik::META_ATTACH_COUNT as usize],
        2,
        "both attached objects are packed"
    );
}

#[test]
fn a_gpu_ragdoll_blend_matches_the_cpu_reference() {
    let Some((_adapter, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    // The full weight range: 0 is the no-op, 0.5 the half blend, 1 physics.
    for weight in [0.0, 0.5, 1.0] {
        expect_parity_with_blend(
            &device,
            &queue,
            stack(0.5, Vec3::new(1.0, 1.0, 0.5), false),
            Some(ragdoll(weight)),
            CPU_GPU_TOLERANCE,
        );
    }
}

#[test]
fn a_per_joint_ragdoll_weight_matches_the_cpu_reference() {
    let Some((_adapter, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    // Distinct weights per joint catch an indexing bug the uniform case hides.
    let mut blend = ragdoll(0.0);
    for (index, weight) in blend.weights.iter_mut().enumerate() {
        *weight = Clamped01::new(index as f32 / (JOINTS - 1) as f32);
    }
    expect_parity_with_blend(
        &device,
        &queue,
        stack(0.5, Vec3::new(1.0, 1.0, 0.5), false),
        Some(blend),
        CPU_GPU_TOLERANCE,
    );
}

#[test]
fn the_ragdoll_gpu_mode_is_what_admits_the_root() {
    // With the mode the live blend rides the GPU pass; without it (the
    // default) the root stays on the CPU path, palette and all.
    let (mut engine, _root, _mesh) = world(
        stack(0.5, Vec3::new(1.0, 1.0, 0.5), false),
        Some(ragdoll(0.5)),
    );
    engine.add_stage_system(ornis_core::Stage::PostFrame, SkelSampleSystem::new());
    engine.run_frame(1.0 / 60.0);
    let upload = {
        let store = engine.world().store().expect("store");
        extract_render_data(store)
    };
    assert!(upload.custom_meshes[0].ik.is_some(), "GPU blend admitted");
    assert!(upload.custom_meshes[0].joint_palette.is_none());

    let (mut engine, root, _mesh) = world(
        stack(0.5, Vec3::new(1.0, 1.0, 0.5), false),
        Some(ragdoll(0.5)),
    );
    {
        let store = engine.world_mut().store_mut().expect("store");
        store.insert(root, RagdollCompute::Cpu);
    }
    engine.add_stage_system(ornis_core::Stage::PostFrame, SkelSampleSystem::new());
    engine.run_frame(1.0 / 60.0);
    let upload = {
        let store = engine.world().store().expect("store");
        extract_render_data(store)
    };
    assert!(
        upload.custom_meshes[0].ik.is_none(),
        "the default mode keeps the CPU fallback"
    );
    assert!(upload.custom_meshes[0].joint_palette.is_some());
}

#[test]
fn unpackable_ragdoll_data_falls_back_to_the_cpu_path() {
    // A non-finite physical lane makes the CPU blend skip the frame; the GPU
    // path must not stage it either (never a partial GPU result).
    let mut broken = ragdoll(0.5);
    broken.physical[2].translation = Vec3::splat(f32::NAN);
    let (mut engine, _root, _mesh) =
        world(stack(0.5, Vec3::new(1.0, 1.0, 0.5), false), Some(broken));
    engine.add_stage_system(ornis_core::Stage::PostFrame, SkelSampleSystem::new());
    engine.run_frame(1.0 / 60.0);
    let upload = {
        let store = engine.world().store().expect("store");
        extract_render_data(store)
    };
    assert!(upload.custom_meshes[0].ik.is_none());
    assert!(upload.custom_meshes[0].joint_palette.is_some());
}

#[test]
fn the_gpu_ragdoll_blend_keeps_the_drive_targets_pre_blend() {
    // `anim_rotations` is the sample's post-IK, pre-blend rotation: the drive
    // servos of the chain read it on the next fixed tick, so at full weight
    // it must still differ from the physical rotation the pose took.
    let (mut engine, root, _mesh) = world(
        stack(0.5, Vec3::new(1.0, 1.0, 0.5), false),
        Some(ragdoll(1.0)),
    );
    engine.add_stage_system(ornis_core::Stage::PostFrame, SkelSampleSystem::new());
    engine.run_frame(1.0 / 60.0);
    let store = engine.world().store().expect("store");
    let blend = store
        .read_lane::<RagdollBlend>()
        .and_then(|lane| lane.get(root).cloned())
        .expect("blend");
    assert!(
        blend
            .anim_rotations
            .iter()
            .zip(&blend.physical)
            .any(|(animated, physical)| *animated != physical.rotation),
        "drives see the animated rotation, not the blended pose"
    );
}

#[test]
fn every_inadmissible_root_stays_on_the_cpu_path() {
    // A live `RagdollBlend` without the GPU blend mode consumes the post-IK
    // rotations (drive targets) and blends after IK, so the root cannot leave
    // the CPU path. (CCD is admitted now; the over-limit case lives in the
    // extraction tests.)
    let (mut engine, root, _mesh) = world(stack(1.0, Vec3::new(1.0, 1.0, 0.5), false), None);
    {
        let store = engine.world_mut().store_mut().expect("store");
        store.register::<ornis_animation::RagdollBlend>();
        store.insert(
            root,
            ornis_animation::RagdollBlend {
                physical: vec![ornis_animation::JointTrs::IDENTITY; JOINTS],
                weights: vec![Clamped01::ONE; JOINTS],
                ..Default::default()
            },
        );
    }
    engine.add_stage_system(ornis_core::Stage::PostFrame, SkelSampleSystem::new());
    engine.run_frame(1.0 / 60.0);
    let upload = {
        let store = engine.world().store().expect("store");
        extract_render_data(store)
    };
    let entry = &upload.custom_meshes[0];
    assert!(entry.ik.is_none(), "ragdoll root stays on the CPU");
    assert!(
        entry.joint_palette.is_some(),
        "the CPU palette still stages as the fallback"
    );
}
