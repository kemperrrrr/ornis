//! GPU ABA chain parity (issue #546): the translated `cs_main_chain` against
//! the CPU [`FeatherstoneEngine`], including the ragdoll hinge drive whose
//! target the device projects from the animated local rotation.
//!
//! The reference is the real CPU engine stepped one fixed tick at a time; the
//! device side captures the same chain, dispatches the kernel and downloads
//! the state every tick for comparison. Skip contract: no adapter means a note
//! and a pass (`ORNIS_REQUIRE_GPU=1` fails instead), like the other GPU gates.

#![cfg(feature = "gpu")]

use glam::{Quat, Vec3};
use ornis_physics::articulated::{BaseJoint, FeatherstoneEngine};
use ornis_physics::body::RigidBody;
use ornis_physics::engine::PhysicsEngine;
use ornis_physics::gpu::{GpuAbaChain, GpuDriveBone, GpuDriveTick, WgpuAbaSolver, aba_chain_wgsl};
use ornis_physics::joint::{JointHandle, JointKind, JointMotor};
use std::sync::Arc;

/// Fixed step of the parity ticks (s): the stiff follow servo is stable at
/// 240 Hz (the ABA module docs recommend it for stiff position servos).
const DT: f32 = 1.0 / 240.0;
/// Servo stiffness of the drive (the app's `DRIVE_STIFFNESS`).
const STIFFNESS: f32 = 100.0;
/// Servo torque budget (N·m).
const MAX_TORQUE: f32 = 20.0;
/// Servo damping.
const DAMPING: f32 = 2.0;

/// Create a wgpu device/queue through the shared test policy. Initialization
/// failure skips with a reason locally and fails under `ORNIS_REQUIRE_GPU`.
fn create_test_device() -> Option<(Arc<wgpu::Device>, Arc<wgpu::Queue>)> {
    let mut limits = wgpu::Limits::downlevel_defaults();
    limits.max_storage_buffers_per_shader_stage = 8;
    let context = ornis_wgpu_backend::WgpuContext::for_tests_or_skip(limits)?;
    Some((Arc::new(context.device), Arc::new(context.queue)))
}

/// Hinge about `axis` joining the parent COM frame to the child COM frame,
/// the child frame sitting on the joint.
fn hinge(axis: Vec3, parent_to_joint: Vec3) -> JointKind {
    JointKind::Revolute {
        local_anchor_a: parent_to_joint,
        local_anchor_b: Vec3::ZERO,
        local_axis_a: axis,
        local_axis_b: axis,
        limit: None,
        motor: None,
    }
}

/// Three-link hanging chain (root at the origin, two hinges about Z),
/// returning the engine and the hinge handle per link.
fn chain(base: BaseJoint) -> (FeatherstoneEngine, Vec<Option<JointHandle>>) {
    let mut engine = FeatherstoneEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let root = engine.add_root(RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.2), 2.0), base);
    let mut joints = vec![None];
    let mut parent = root;
    let mut y = 0.0;
    for _ in 0..2 {
        y -= 1.0;
        let body = engine.add_body(RigidBody::new_box(
            Vec3::new(0.0, y, 0.0),
            Vec3::new(0.1, 0.3, 0.1),
            1.0,
        ));
        let hinge = engine
            .add_joint(parent, body, hinge(Vec3::Z, Vec3::new(0.0, -1.0, 0.0)))
            .expect("revolute hinge admits");
        engine.set_joint_damping(hinge, 0.5);
        engine.set_joint_friction(hinge, 0.2);
        joints.push(Some(hinge));
        parent = body;
    }
    (engine, joints)
}

/// Drive binding per link: a non-identity rest on the hinged links exercises
/// the inverse rotation of the projection.
fn bones() -> Vec<GpuDriveBone> {
    (0..3)
        .map(|index| GpuDriveBone {
            rest_rotation: if index == 0 {
                Quat::IDENTITY
            } else {
                Quat::from_rotation_x(0.2 * index as f32)
            },
            axis: Vec3::Z,
            stiffness: STIFFNESS,
            damping: DAMPING,
            max_torque: MAX_TORQUE,
        })
        .collect()
}

/// Animated local rotation per link at tick `tick`.
fn anim(tick: usize) -> Vec<Quat> {
    (0..3)
        .map(|index| Quat::from_rotation_z(0.3 + 0.05 * tick as f32 + 0.1 * index as f32))
        .collect()
}

/// Live blend weight per link: the root is always physical, the hinges blend.
fn weights() -> Vec<f32> {
    vec![1.0, 0.5, 0.5]
}

/// One CPU tick exactly like `ragdoll_sync::step_chain`: project the animated
/// rotation on the hinge axis, set the servo, step.
fn cpu_tick(
    engine: &mut FeatherstoneEngine,
    joints: &[Option<JointHandle>],
    bones: &[GpuDriveBone],
    anim: &[Quat],
    weights: &[f32],
) {
    for (link, hinge) in joints.iter().enumerate() {
        let Some(hinge) = hinge else {
            continue;
        };
        let weight = weights[link];
        if weight >= 1.0 {
            engine.set_joint_motor(*hinge, None).expect("live hinge");
            continue;
        }
        let axis = bones[link].axis.normalize_or_zero();
        if axis == Vec3::ZERO {
            continue;
        }
        let delta = bones[link].rest_rotation.inverse() * anim[link];
        let target = 2.0 * delta.xyz().dot(axis).atan2(delta.w);
        if !target.is_finite() {
            continue;
        }
        if let Some(motor) = JointMotor::position(
            target,
            bones[link].stiffness,
            bones[link].damping,
            bones[link].max_torque,
        ) {
            engine
                .set_joint_motor(*hinge, Some(motor))
                .expect("live hinge");
        }
    }
    engine.step(DT);
}

/// CPU/GPU tolerance of the chain-step gate: the device and host are not
/// bit-identical (fma contraction, different vector lowering), and a driven
/// chain amplifies the per-tick ulp differences through the stiff servo. The
/// palette gate's `CPU_GPU_TOLERANCE = 1e-4` bounds ONE pass; this one bounds
/// several integrated ticks, so it is explicitly wider and still catches any
/// real math error by orders of magnitude.
const CHAIN_TOLERANCE: f32 = 5e-3;

/// Asserts one lane within [`CHAIN_TOLERANCE`] (absolute plus relative).
fn expect_close(context: &str, got: f32, want: f32) {
    let tol = CHAIN_TOLERANCE + CHAIN_TOLERANCE * want.abs().max(got.abs());
    assert!(
        (got - want).abs() <= tol,
        "{context}: device {got} vs CPU {want} (tol {tol})"
    );
}

/// Compares every link's generalized coordinates and body state.
fn expect_chain_parity(cpu: &FeatherstoneEngine, device: &FeatherstoneEngine, tick: usize) {
    for link in 0..cpu.body_count() {
        let at = ornis_physics::BodyHandle::from(link);
        let a = cpu.get_body(at).expect("CPU link");
        let b = device.get_body(at).expect("device link");
        expect_close(
            &format!("tick {tick} link {link} pos.x"),
            b.position.x,
            a.position.x,
        );
        expect_close(
            &format!("tick {tick} link {link} pos.y"),
            b.position.y,
            a.position.y,
        );
        expect_close(
            &format!("tick {tick} link {link} pos.z"),
            b.position.z,
            a.position.z,
        );
        expect_close(
            &format!("tick {tick} link {link} quat.x"),
            b.orientation.x,
            a.orientation.x,
        );
        expect_close(
            &format!("tick {tick} link {link} quat.y"),
            b.orientation.y,
            a.orientation.y,
        );
        expect_close(
            &format!("tick {tick} link {link} quat.z"),
            b.orientation.z,
            a.orientation.z,
        );
        expect_close(
            &format!("tick {tick} link {link} quat.w"),
            b.orientation.w,
            a.orientation.w,
        );
        expect_close(
            &format!("tick {tick} link {link} vel.x"),
            b.velocity.x,
            a.velocity.x,
        );
        expect_close(
            &format!("tick {tick} link {link} vel.y"),
            b.velocity.y,
            a.velocity.y,
        );
        expect_close(
            &format!("tick {tick} link {link} vel.z"),
            b.velocity.z,
            a.velocity.z,
        );
        expect_close(
            &format!("tick {tick} link {link} ang.x"),
            b.angular_velocity.x,
            a.angular_velocity.x,
        );
        expect_close(
            &format!("tick {tick} link {link} ang.y"),
            b.angular_velocity.y,
            a.angular_velocity.y,
        );
        expect_close(
            &format!("tick {tick} link {link} ang.z"),
            b.angular_velocity.z,
            a.angular_velocity.z,
        );
    }
    for (link, handle) in cpu_joint_handles(cpu).iter().enumerate() {
        let Some(handle) = handle else {
            continue;
        };
        expect_close(
            &format!("tick {tick} joint {link} angle"),
            device.joint_angle(*handle).expect("device hinge"),
            cpu.joint_angle(*handle).expect("CPU hinge"),
        );
        expect_close(
            &format!("tick {tick} joint {link} rate"),
            device.joint_velocity(*handle).expect("device hinge"),
            cpu.joint_velocity(*handle).expect("CPU hinge"),
        );
    }
}

/// Hinge handles of an engine, by link (rebuilding the table after a clone).
fn cpu_joint_handles(engine: &FeatherstoneEngine) -> Vec<Option<JointHandle>> {
    (0..engine.body_count())
        .map(|link| {
            if link == 0 {
                None
            } else {
                Some(JointHandle::from(link))
            }
        })
        .collect()
}

/// The chain kernel's WGSL must parse and validate (no device required).
#[test]
fn chain_wgsl_validates() {
    let source = aba_chain_wgsl();
    let module = naga::front::wgsl::parse_str(&source)
        .unwrap_or_else(|error| panic!("chain WGSL must parse: {error}"));
    let mut validator = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    );
    validator
        .validate(&module)
        .unwrap_or_else(|error| panic!("chain WGSL must validate: {error}"));
}

/// One drive tick record over the slices (one construction point keeps the
/// repeated-literal detector quiet).
fn drive<'a>(anim: &'a [Quat], weights: &'a [f32], bones: &'a [GpuDriveBone]) -> GpuDriveTick<'a> {
    GpuDriveTick {
        anim_rotations: anim,
        weights,
        bones,
    }
}

/// Runs `ticks` driven steps on the CPU engine and on the device chain of
/// `base`, asserting parity after every tick. Skips (with `name` in the note)
/// when the host has no adapter.
fn run_driven(base: BaseJoint, ticks: usize, name: &str) {
    let Some((device, queue)) = create_test_device() else {
        eprintln!("{name}: no wgpu adapter — skipped");
        return;
    };
    let (mut cpu, joints) = chain(base);
    let mut device_engine = cpu.clone();
    let bones = bones();
    let weights = weights();
    let first = anim(0);
    let mut chain = GpuAbaChain::capture(&device_engine, &drive(&first, &weights, &bones));
    let solver = WgpuAbaSolver::new(device, queue, chain.link_count);
    for tick in 0..ticks {
        let animated = anim(tick);
        cpu_tick(&mut cpu, &joints, &bones, &animated, &weights);
        chain.set_drive(&drive(&animated, &weights, &bones));
        solver.upload(&chain);
        solver.step(DT);
        let words = solver.try_download(chain.link_count).expect("device state");
        chain.set_state(&words);
        chain.write_back(&mut device_engine);
        expect_chain_parity(&cpu, &device_engine, tick);
    }
}

/// Parity over driven ticks with a floating root: the 6×6 base solve, the
/// hinges, the gravity bias and the drive all in one dispatch.
#[test]
fn gpu_chain_step_matches_the_cpu_engine() {
    run_driven(
        BaseJoint::Floating,
        4,
        "gpu_chain_step_matches_the_cpu_engine",
    );
}

/// The same parity on a welded root: no floating block, the hinges and the
/// drive alone.
#[test]
fn gpu_chain_fixed_base_matches_the_cpu_engine() {
    run_driven(
        BaseJoint::Fixed,
        3,
        "gpu_chain_fixed_base_matches_the_cpu_engine",
    );
}

/// Weight `1` clears the servo on both sides: the chain swings freely and the
/// device still tracks the CPU.
#[test]
fn gpu_chain_free_swing_matches_the_cpu_engine() {
    let Some((device, queue)) = create_test_device() else {
        eprintln!("gpu_chain_free_swing_matches_the_cpu_engine: no wgpu adapter — skipped");
        return;
    };
    let (mut cpu, joints) = chain(BaseJoint::Floating);
    let mut device_engine = cpu.clone();
    let bones = bones();
    let weights = vec![1.0; 3];
    let mut chain = GpuAbaChain::capture(
        &device_engine,
        &GpuDriveTick {
            anim_rotations: &anim(0),
            weights: &weights,
            bones: &bones,
        },
    );
    let solver = WgpuAbaSolver::new(device, queue, chain.link_count);
    for tick in 0..3 {
        cpu_tick(&mut cpu, &joints, &bones, &anim(tick), &weights);
        solver.upload(&chain);
        solver.step(DT);
        let words = solver.try_download(chain.link_count).expect("device state");
        chain.set_state(&words);
        chain.write_back(&mut device_engine);
        expect_chain_parity(&cpu, &device_engine, tick);
    }
}

/// The device path is deterministic: the same staged chain and step count
/// yield bit-identical state words.
#[test]
fn gpu_chain_steps_are_deterministic() {
    let Some((device, queue)) = create_test_device() else {
        eprintln!("gpu_chain_steps_are_deterministic: no wgpu adapter — skipped");
        return;
    };
    let (engine, _) = chain(BaseJoint::Floating);
    let bones = bones();
    let weights = weights();
    let chain = GpuAbaChain::capture(
        &engine,
        &GpuDriveTick {
            anim_rotations: &anim(0),
            weights: &weights,
            bones: &bones,
        },
    );
    let solver = WgpuAbaSolver::new(device, queue, chain.link_count);
    let run = || {
        solver.upload(&chain);
        for _ in 0..3 {
            solver.step(DT);
        }
        solver.try_download(chain.link_count).expect("device state")
    };
    assert_eq!(run(), run());
}

/// One tick on both sides: CPU drive + step, device drive + step + the
/// test-only readback.
// qual:allow(srp, max_parameters=8) reason: "the two engines, the joint table, the device chain and its drive inputs: one paired tick"
#[allow(clippy::too_many_arguments)]
fn tick_pair(
    cpu: &mut FeatherstoneEngine,
    device_engine: &mut FeatherstoneEngine,
    joints: &[Option<JointHandle>],
    chain: &mut GpuAbaChain,
    solver: &WgpuAbaSolver,
    bones: &[GpuDriveBone],
    animated: &[Quat],
    weights: &[f32],
) {
    cpu_tick(cpu, joints, bones, animated, weights);
    chain.set_drive(&drive(animated, weights, bones));
    solver.upload(chain);
    solver.step(DT);
    let words = solver.try_download(chain.link_count).expect("device state");
    chain.set_state(&words);
    chain.write_back(device_engine);
}

/// The floating-root servo tether (CPU `base_tether`) runs in the kernel:
/// a stiff position tether on the root pulls both bases identically.
#[test]
fn gpu_chain_tether_matches_the_cpu_engine() {
    let Some((device, queue)) = create_test_device() else {
        eprintln!("gpu_chain_tether_matches_the_cpu_engine: no wgpu adapter — skipped");
        return;
    };
    let (mut cpu, joints) = chain(BaseJoint::Floating);
    let tether = JointMotor::position(0.0, 400.0, 20.0, 1.0e4).expect("tether motor");
    cpu.set_joint_motor(JointHandle::from(0usize), Some(tether))
        .expect("floating root takes the tether");
    let mut device_engine = cpu.clone();
    let bones = bones();
    let weights = vec![1.0; 3];
    let first = anim(0);
    let mut chain = GpuAbaChain::capture(&device_engine, &drive(&first, &weights, &bones));
    let solver = WgpuAbaSolver::new(device, queue, chain.link_count);
    for tick in 0..4 {
        let animated = anim(tick);
        tick_pair(
            &mut cpu,
            &mut device_engine,
            &joints,
            &mut chain,
            &solver,
            &bones,
            &animated,
            &weights,
        );
        expect_chain_parity(&cpu, &device_engine, tick);
    }
}

/// Contact impulses reach the chain on both sides: `apply_impulse` stages the
/// world impulse into the next step's bias force, exactly the CPU channel.
#[test]
fn gpu_chain_contact_impulse_matches_the_cpu_engine() {
    let Some((device, queue)) = create_test_device() else {
        eprintln!("gpu_chain_contact_impulse_matches_the_cpu_engine: no wgpu adapter — skipped");
        return;
    };
    let (mut cpu, joints) = chain(BaseJoint::Floating);
    let mut device_engine = cpu.clone();
    let bones = bones();
    let weights = weights();
    let first = anim(0);
    let mut chain = GpuAbaChain::capture(&device_engine, &drive(&first, &weights, &bones));
    let solver = WgpuAbaSolver::new(device, queue, chain.link_count);
    for tick in 0..3 {
        let center = cpu
            .get_body(ornis_physics::BodyHandle::from(1usize))
            .expect("child body")
            .position;
        let point = center + Vec3::new(0.25, 0.0, 0.0);
        let impulse = Vec3::new(0.5, -0.25, 0.75) * (tick as f32 + 1.0);
        cpu.apply_impulse(ornis_physics::BodyHandle::from(1usize), point, impulse);
        chain.apply_impulse(1, point, impulse);
        let animated = anim(tick);
        tick_pair(
            &mut cpu,
            &mut device_engine,
            &joints,
            &mut chain,
            &solver,
            &bones,
            &animated,
            &weights,
        );
        expect_chain_parity(&cpu, &device_engine, tick);
    }
}

/// `resync_coordinates` runs on the device too: a host teleport of a body
/// pose re-derives the hinge coordinate exactly like the CPU step.
#[test]
fn gpu_chain_resyncs_host_teleports_like_the_cpu() {
    let Some((device, queue)) = create_test_device() else {
        eprintln!("gpu_chain_resyncs_host_teleports_like_the_cpu: no wgpu adapter — skipped");
        return;
    };
    let (mut cpu, joints) = chain(BaseJoint::Floating);
    {
        let body = cpu
            .get_body_mut(ornis_physics::BodyHandle::from(1usize))
            .expect("child body");
        body.orientation = Quat::from_rotation_z(0.7) * body.orientation;
    }
    let mut device_engine = cpu.clone();
    let bones = bones();
    let weights = weights();
    let first = anim(0);
    let mut chain = GpuAbaChain::capture(&cpu, &drive(&first, &weights, &bones));
    let solver = WgpuAbaSolver::new(device, queue, chain.link_count);
    for tick in 0..3 {
        let animated = anim(tick);
        tick_pair(
            &mut cpu,
            &mut device_engine,
            &joints,
            &mut chain,
            &solver,
            &bones,
            &animated,
            &weights,
        );
        expect_chain_parity(&cpu, &device_engine, tick);
    }
}
