//! GPU ABA chain parity (issue #546): the translated `cs_main_chain` against
//! the CPU [`FeatherstoneEngine`], including the ragdoll hinge drive whose
//! target the device projects from the animated local rotation.
//!
//! The reference is the real CPU engine stepped one fixed tick at a time; the
//! device side captures the same chain, dispatches the kernel and downloads
//! the state every tick for comparison. Skip contract: no adapter means a note
//! and a pass (`ORNIS_REQUIRE_GPU=1` fails instead), like the other GPU gates.

// qual:allow(srp, file_length=860) reason: "one gate binary: the chain, the drive, the tether, the partial uploads and the pose readback share one device harness; splitting it would duplicate the staging helpers"
#![cfg(feature = "gpu")]

use glam::{Quat, Vec3};
use ornis_physics::articulated::{BaseJoint, FeatherstoneEngine};
use ornis_physics::body::RigidBody;
use ornis_physics::engine::PhysicsEngine;
use ornis_physics::gpu::{
    GpuAbaChain, GpuDriveBone, GpuDriveTick, GpuPoseBinding, GpuPoseInput, WgpuAbaSolver,
    aba_chain_wgsl,
};
use ornis_physics::joint::{JointHandle, JointKind, JointMotor, MotorKind, MotorModel};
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
/// `base` with `weights`, asserting parity after every tick. `configure` is
/// the CPU-side setup before the device capture (e.g. a tether motor). Skips
/// (with `name` in the note) when the host has no adapter.
fn run_chain(
    base: BaseJoint,
    weights: &[f32],
    ticks: usize,
    name: &str,
    configure: impl FnOnce(&mut FeatherstoneEngine),
) {
    let Some((device, queue)) = create_test_device() else {
        eprintln!("{name}: no wgpu adapter — skipped");
        return;
    };
    let (mut cpu, joints) = chain(base);
    configure(&mut cpu);
    let mut device_engine = cpu.clone();
    let bones = bones();
    let first = anim(0);
    let mut chain = GpuAbaChain::capture(&device_engine, &drive(&first, weights, &bones));
    let solver = WgpuAbaSolver::new(device, queue, chain.link_count);
    for tick in 0..ticks {
        let animated = anim(tick);
        tick_pair(
            &mut cpu,
            &mut device_engine,
            &joints,
            &mut chain,
            &solver,
            &bones,
            &animated,
            weights,
        );
        expect_chain_parity(&cpu, &device_engine, tick);
    }
}

/// Runs `ticks` driven steps of the default drive on `base`, asserting
/// parity after every tick. Skips (with `name` in the note) when the host
/// has no adapter.
fn run_driven(base: BaseJoint, ticks: usize, name: &str) {
    run_chain(base, &weights(), ticks, name, |_| {});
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

/// Floating chain whose root carries the stiff position tether shared by the
/// tether parity gates.
fn tethered_chain() -> (FeatherstoneEngine, Vec<Option<JointHandle>>) {
    let (mut cpu, joints) = chain(BaseJoint::Floating);
    let tether = JointMotor::position(0.0, 400.0, 20.0, 1.0e4).expect("tether motor");
    cpu.set_joint_motor(JointHandle::from(0usize), Some(tether))
        .expect("floating root takes the tether");
    (cpu, joints)
}

/// The floating-root servo tether (CPU `base_tether`) runs in the kernel:
/// a stiff position tether on the root pulls both bases identically.
#[test]
fn gpu_chain_tether_matches_the_cpu_engine() {
    let Some((device, queue)) = create_test_device() else {
        eprintln!("gpu_chain_tether_matches_the_cpu_engine: no wgpu adapter — skipped");
        return;
    };
    let (mut cpu, joints) = tethered_chain();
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

/// Runs the tether parity of one motor over `ticks` driven steps, creating
/// the device or skipping with `name`.
fn run_tether(motor: JointMotor, ticks: usize, name: &str) {
    run_chain(BaseJoint::Floating, &[1.0; 3], ticks, name, |engine| {
        engine
            .set_joint_motor(JointHandle::from(0usize), Some(motor))
            .expect("floating root takes the tether");
    });
}

/// Force-based tethers apply absolute gains (no articulated-inertia scaling)
/// on both sides: same PD pull, same attitude error.
#[test]
fn gpu_chain_force_based_tether_matches_the_cpu_engine() {
    let motor = JointMotor::try_new(
        MotorKind::Position,
        0.0,
        0.0,
        400.0,
        20.0,
        1.0e4,
        MotorModel::ForceBased,
    )
    .expect("force-based tether");
    run_tether(
        motor,
        4,
        "gpu_chain_force_based_tether_matches_the_cpu_engine",
    );
}

/// A small budget saturates the tether clamp on both torque and force: the
/// kernel must clamp exactly like `clamp_vec`, not just when the budget is
/// generous.
#[test]
fn gpu_chain_tether_budget_clamp_matches_the_cpu_engine() {
    let motor = JointMotor::position(0.0, 400.0, 20.0, 0.05).expect("clamped tether");
    run_tether(
        motor,
        4,
        "gpu_chain_tether_budget_clamp_matches_the_cpu_engine",
    );
}

/// A zero budget zeroes the tether wrench (CPU `clamp_vec` returns zero):
/// the chain falls freely on both sides, no NaN from the division.
#[test]
fn gpu_chain_zero_tether_budget_matches_the_cpu_engine() {
    let motor = JointMotor::position(0.0, 400.0, 20.0, 0.0).expect("zero-budget tether");
    run_tether(
        motor,
        3,
        "gpu_chain_zero_tether_budget_matches_the_cpu_engine",
    );
}

/// Re-targets the CPU floating-root tether to `pose` without moving the body:
/// `set_joint_motor` captures the current body pose, so the body is placed
/// there for the call and restored after.
fn set_cpu_tether(engine: &mut FeatherstoneEngine, pose: (Vec3, Quat)) {
    let handle = ornis_physics::BodyHandle::from(0usize);
    let body = engine.get_body_mut(handle).expect("root body");
    let saved = (body.position, body.orientation);
    body.position = pose.0;
    body.orientation = pose.1;
    let motor = JointMotor::position(0.0, 400.0, 20.0, 1.0e4).expect("tether motor");
    engine
        .set_joint_motor(JointHandle::from(0usize), Some(motor))
        .expect("floating root takes the tether");
    let body = engine.get_body_mut(handle).expect("root body");
    body.position = saved.0;
    body.orientation = saved.1;
}

/// The partial uploads move the device chain without a recapture or a full
/// state upload: after `set_tether_pose` + `upload_tether` the tick pulls
/// toward the new pose exactly like the CPU engine whose tether was set there,
/// the drive rides `upload_drive`, and one-shot impulses ride
/// `upload_impulses` (which clears them from the host record).
#[test]
fn gpu_chain_partial_uploads_match_the_cpu_engine() {
    let Some((device, queue)) = create_test_device() else {
        eprintln!("gpu_chain_partial_uploads_match_the_cpu_engine: no wgpu adapter — skipped");
        return;
    };
    let (mut cpu, joints) = tethered_chain();
    let mut device_engine = cpu.clone();
    let bones = bones();
    let weights = vec![1.0; 3];
    let first = anim(0);
    let mut chain = GpuAbaChain::capture(&device_engine, &drive(&first, &weights, &bones));
    let solver = WgpuAbaSolver::new(device, queue, chain.link_count);
    solver.upload(&chain);
    // A target distinct from the captured one: the CPU captures it by
    // temporarily placing the root there, the GPU setter stages it directly.
    let target = (Vec3::new(1.0, 0.5, -0.25), Quat::from_rotation_z(0.4));
    set_cpu_tether(&mut cpu, target);
    assert!(chain.set_tether_pose(0, target.0, target.1));
    solver.upload_tether(&chain);
    for tick in 0..4 {
        let animated = anim(tick);
        let center = cpu
            .get_body(ornis_physics::BodyHandle::from(1usize))
            .expect("child body")
            .position;
        let point = center + Vec3::new(0.25, 0.0, 0.0);
        let impulse = Vec3::new(0.5, -0.25, 0.75) * (tick as f32 + 1.0);
        cpu.apply_impulse(ornis_physics::BodyHandle::from(1usize), point, impulse);
        chain.apply_impulse(1, point, impulse);
        cpu_tick(&mut cpu, &joints, &bones, &animated, &weights);
        chain.set_drive(&drive(&animated, &weights, &bones));
        solver.upload_drive(&chain);
        solver.upload_impulses(&mut chain);
        solver.step(DT);
        let words = solver.try_download(chain.link_count).expect("device state");
        chain.set_state(&words);
        chain.write_back(&mut device_engine);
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

/// The resync unwraps against the previous coordinate across the ±π cut and
/// keeps counting over several turns: each tick teleports the child by more
/// than half a turn, so a raw twist would sawtooth while `q` grows past
/// `2π` on both sides.
#[test]
fn gpu_chain_resync_unwraps_multi_turn() {
    let Some((device, queue)) = create_test_device() else {
        eprintln!("gpu_chain_resync_unwraps_multi_turn: no wgpu adapter — skipped");
        return;
    };
    let (mut cpu, joints) = chain(BaseJoint::Floating);
    let mut device_engine = cpu.clone();
    let bones = bones();
    let weights = weights();
    let first = anim(0);
    let mut chain = GpuAbaChain::capture(&device_engine, &drive(&first, &weights, &bones));
    let solver = WgpuAbaSolver::new(device, queue, chain.link_count);
    let child = ornis_physics::BodyHandle::from(1usize);
    for tick in 0..6 {
        // 2.5 rad per tick crosses the half turn on every step: after three
        // ticks the coordinate is beyond one full turn.
        let step = Quat::from_rotation_z(2.5);
        let body = cpu.get_body_mut(child).expect("child body");
        body.orientation = step * body.orientation;
        let (position, orientation) = (body.position, body.orientation);
        assert!(chain.set_body_pose(child.index(), position, orientation));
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
    let angle = cpu.joint_angle(JointHandle::from(1usize)).expect("hinge");
    assert!(
        angle.abs() > core::f32::consts::TAU,
        "coordinate must multi-turn: {angle}"
    );
}

/// Words per pose record: the kernel's `POSE_WORDS` (translation `vec4`,
/// rotation `vec4`, weight `vec4`), re-exported by the physics GPU module.
const POSE_WORDS: usize = ornis_physics::gpu::POSE_WORDS as usize;

const _: () = {
    // The pose route has one layout on both sides of the seam: the kernel's
    // record (re-exported by physics) is the IK pass's `IkRagdollJoint`.
    assert!(ornis_physics::gpu::POSE_WORDS == ornis_animation::IK_RAGDOLL_JOINT_WORDS);
    assert!(
        ornis_physics::gpu::POSE_T as usize * 4
            == std::mem::offset_of!(ornis_animation::IkRagdollJoint, translation)
    );
    assert!(
        ornis_physics::gpu::POSE_R as usize * 4
            == std::mem::offset_of!(ornis_animation::IkRagdollJoint, rotation)
    );
    assert!(
        ornis_physics::gpu::POSE_W as usize * 4
            == std::mem::offset_of!(ornis_animation::IkRagdollJoint, weight)
    );
    assert!(
        ornis_physics::gpu::POSE_WORDS as usize * 4
            == std::mem::size_of::<ornis_animation::IkRagdollJoint>()
    );
};

/// CPU reference of the pose output: the §4.1 local sample
/// (`sample_local_into`) packed in the record layout, every non-bone joint
/// an identity record at weight zero.
// qual:allow(srp, max_parameters=6) reason: "the chain, its bind frames, the output slots, the weights and the record count: one sample"
fn cpu_pose_records(
    engine: &FeatherstoneEngine,
    bind_scale: &[Vec3],
    parents: &[Option<usize>],
    slots: &[u32],
    weights: &[f32],
    joints: usize,
) -> Vec<u32> {
    let mut out = vec![0u32; joints * POSE_WORDS];
    for record in 0..joints {
        out[record * POSE_WORDS + 7] = 1.0f32.to_bits();
    }
    for bone in 0..parents.len() {
        let handle = ornis_physics::BodyHandle::from(bone);
        let body = engine.get_body(handle).expect("chain body");
        let (position, orientation) = (body.position, body.orientation);
        let (translation, rotation) = match parents[bone] {
            Some(parent) => {
                let parent_handle = ornis_physics::BodyHandle::from(parent);
                let parent_body = engine.get_body(parent_handle).expect("parent body");
                let inverse = parent_body.orientation.inverse();
                (
                    inverse * (position - parent_body.position) / bind_scale[parent],
                    inverse * orientation,
                )
            }
            None => (position, orientation),
        };
        let at = slots[bone] as usize * POSE_WORDS;
        for (lane, value) in [translation.x, translation.y, translation.z]
            .into_iter()
            .enumerate()
        {
            out[at + lane] = value.to_bits();
        }
        for (lane, value) in rotation.to_array().into_iter().enumerate() {
            out[at + 4 + lane] = value.to_bits();
        }
        // The live weights are `Clamped01`; the raw drive slice is clamped
        // here like the packing does (finite inputs).
        out[at + 8] = weights[bone].clamp(0.0, 1.0).to_bits();
    }
    out
}

/// The pose output is the §4.1 local sample on the device: parent-relative
/// pose divided by the parent bind scale, written at the skeleton slots,
/// non-bone slots inert, weight lanes live.
#[test]
fn gpu_chain_pose_records_match_the_cpu_seam() {
    let Some((device, queue)) = create_test_device() else {
        eprintln!("gpu_chain_pose_records_match_the_cpu_seam: no wgpu adapter — skipped");
        return;
    };
    let (mut cpu, joints) = chain(BaseJoint::Floating);
    let mut device_engine = cpu.clone();
    let bones = bones();
    // The last weight is out of range: the record clamps it to `Clamped01`.
    let weights = vec![1.0, 0.5, 1.5];
    let slots = [0u32, 2, 4];
    let bind_scale = [Vec3::ONE, Vec3::splat(0.5), Vec3::splat(2.0)];
    let parents = [None, Some(0), Some(1)];
    let bindings: Vec<GpuPoseBinding> = (0..parents.len())
        .map(|bone| GpuPoseBinding {
            joint: slots[bone],
            parent: parents[bone],
            // A non-unit scale on the root: it has no parent frame, so the
            // seam must not divide it (the CPU `local_against_parent` only
            // runs for children).
            parent_scale: parents[bone].map_or(Vec3::splat(3.0), |parent| bind_scale[parent]),
        })
        .collect();
    let first = anim(0);
    let mut chain = GpuAbaChain::capture(&device_engine, &drive(&first, &weights, &bones));
    chain.set_pose(&GpuPoseInput {
        bindings: &bindings,
        joints: 6,
    });
    let solver = WgpuAbaSolver::new_with_pose(device, queue, chain.link_count, 6);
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
        let words = solver.try_download_pose(6).expect("device pose");
        let want = cpu_pose_records(&cpu, &bind_scale, &parents, &slots, &weights, 6);
        for (lane, (got, want)) in words.iter().zip(&want).enumerate() {
            expect_close(
                &format!("tick {tick} pose lane {lane}"),
                f32::from_bits(*got),
                f32::from_bits(*want),
            );
        }
    }
    // A degenerate parent scale makes that bone's record inert (weight
    // zero, identity) instead of a non-finite pose; other bones still blend.
    let mut broken = bindings.clone();
    broken[2].parent_scale = Vec3::ZERO;
    chain.set_pose(&GpuPoseInput {
        bindings: &broken,
        joints: 6,
    });
    solver.upload(&chain);
    solver.step(DT);
    let words = solver.try_download_pose(6).expect("device pose");
    let at = slots[2] as usize * POSE_WORDS;
    assert_eq!(f32::from_bits(words[at]), 0.0);
    assert_eq!(f32::from_bits(words[at + 7]), 1.0);
    assert_eq!(f32::from_bits(words[at + 8]), 0.0);
    assert_eq!(f32::from_bits(words[8]), 1.0, "root record still blends");
}

/// A staged pose larger than the solver's pose buffer is refused at upload:
/// the kernel would clear and write past it, leaving stale live weights in
/// the buffer tail.
#[test]
fn gpu_chain_rejects_a_pose_larger_than_the_pose_buffer() {
    let Some((device, queue)) = create_test_device() else {
        eprintln!(
            "gpu_chain_rejects_a_pose_larger_than_the_pose_buffer: no wgpu adapter — skipped"
        );
        return;
    };
    let (engine, _) = chain(BaseJoint::Floating);
    let bones = bones();
    let weights = weights();
    let first = anim(0);
    let mut chain = GpuAbaChain::capture(&engine, &drive(&first, &weights, &bones));
    let bindings = [GpuPoseBinding {
        joint: 0,
        parent: None,
        parent_scale: Vec3::ONE,
    }];
    chain.set_pose(&GpuPoseInput {
        bindings: &bindings,
        joints: 2,
    });
    let solver = WgpuAbaSolver::new_with_pose(device, queue, chain.link_count, 1);
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| solver.upload(&chain)));
    assert!(
        outcome.is_err(),
        "a pose past the pose buffer must be refused"
    );
}

/// The pose output is copied on the device into a destination buffer (the
/// IK pass's side-data region shape): a prefix stays untouched and the
/// copied records are the pose words, no readback in the copy itself.
#[test]
fn gpu_chain_pose_copy_lands_in_the_destination() {
    let Some((device, queue)) = create_test_device() else {
        eprintln!("gpu_chain_pose_copy_lands_in_the_destination: no wgpu adapter — skipped");
        return;
    };
    let (engine, _) = chain(BaseJoint::Floating);
    let bones = bones();
    let weights = weights();
    let first = anim(0);
    let mut chain = GpuAbaChain::capture(&engine, &drive(&first, &weights, &bones));
    let bindings: Vec<GpuPoseBinding> = (0..3)
        .map(|bone| GpuPoseBinding {
            joint: bone as u32,
            parent: if bone == 0 { None } else { Some(bone - 1) },
            parent_scale: Vec3::ONE,
        })
        .collect();
    chain.set_pose(&GpuPoseInput {
        bindings: &bindings,
        joints: 3,
    });
    let solver = WgpuAbaSolver::new_with_pose(device.clone(), queue.clone(), chain.link_count, 3);
    solver.upload(&chain);
    solver.step(DT);
    // Destination shaped like the IK side data: a 7-word prefix (palette
    // slots) then the ragdoll records.
    let prefix = 7u32;
    let bytes = (prefix as usize + 3 * POSE_WORDS) * 4;
    let buffer = |label: &str, usage: wgpu::BufferUsages, mapped: bool| {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: bytes as u64,
            usage,
            mapped_at_creation: mapped,
        })
    };
    let destination = buffer(
        "ik_side_data",
        wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST,
        true,
    );
    let mut prefix_bytes = vec![0u8; prefix as usize * 4];
    for (lane, word) in prefix_bytes.chunks_exact_mut(4).enumerate() {
        word.copy_from_slice(&(0xA000_0000 + lane as u32).to_le_bytes());
    }
    {
        let mut view = destination
            .slice(..)
            .get_mapped_range_mut()
            .expect("mapped destination");
        view.slice(..prefix_bytes.len())
            .copy_from_slice(&prefix_bytes);
    }
    destination.unmap();
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("pose_copy"),
    });
    solver.record_pose_copy(&mut encoder, &destination, u64::from(prefix) * 4, 3);
    queue.submit([encoder.finish()]);
    let pose = solver.try_download_pose(3).expect("device pose");
    let readback = buffer(
        "ik_side_data_readback",
        wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        false,
    );
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("pose_copy_readback"),
    });
    encoder.copy_buffer_to_buffer(&destination, 0, &readback, 0, bytes as u64);
    queue.submit([encoder.finish()]);
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .ok();
    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .ok();
    let mapped = slice.get_mapped_range().expect("mapped range");
    let words: &[u32] = bytemuck::cast_slice(&mapped);
    for (lane, word) in words.iter().take(prefix as usize).enumerate() {
        assert_eq!(*word, 0xA000_0000 + lane as u32, "prefix lane {lane}");
    }
    assert_eq!(&words[prefix as usize..], pose.as_slice());
    drop(mapped);
    readback.unmap();
}
