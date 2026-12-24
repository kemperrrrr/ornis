//! Device gate for the scalable local parity norm (issue #524).
//!
//! The unit tests in `avbd::parity` pin the arithmetic. This test proves the
//! metric against the real device solver on the committed box stack: a short
//! horizon of one-step comparisons from the same state stays inside the hard
//! limit. The 1k-body scene runs in the release AVBD trajectory bench, where
//! the long drift is also reported; here the horizon stays small so the gate
//! is affordable in a debug test build on a software adapter.
//!
//! Skip contract: no adapter means a note and a pass
//! (`ORNIS_REQUIRE_GPU=1` fails instead), like the other GPU gates.

#![cfg(feature = "gpu")]

use glam::Vec3;
use ornis_physics::avbd::{AvbdEngine, ParityError, ParityLimits};
use ornis_physics::gpu::WgpuAvbdMultiSolver;
use ornis_physics::{PhysicsEngine, RigidBody};
use std::sync::Arc;

/// Fixed AVBD step (s).
const DT: f32 = 1.0 / 60.0;
/// Box half-extent (m).
const HALF: f32 = 0.4;
/// Column pitch (m): wider than a box so neighbouring stacks do not touch.
const STACK_PITCH: f32 = 1.2;
/// Ground half-thickness (m): the floor top sits at y = -0.5.
const GROUND_HALF: f32 = 0.5;
/// Steps to settle a freshly built stack before comparing.
const SETTLE_STEPS: usize = 30;
/// Compared steps: enough states to catch a state-dependent disagreement
/// without turning the gate into a multi-minute debug run.
const PARITY_STEPS: usize = 5;

/// Create a wgpu device/queue through the shared test policy. Initialization
/// failure skips with a reason locally and fails under `ORNIS_REQUIRE_GPU`.
fn create_test_device() -> Option<(Arc<wgpu::Device>, Arc<wgpu::Queue>)> {
    let mut limits = wgpu::Limits::downlevel_defaults();
    limits.max_storage_buffers_per_shader_stage =
        ornis_physics::gpu::MULTI_REQUIRED_STORAGE_BUFFERS;
    let context = ornis_wgpu_backend::WgpuContext::for_tests_or_skip(limits)?;
    Some((Arc::new(context.device), Arc::new(context.queue)))
}

/// Ground plus one vertical stack of boxes per column.
fn scene(stacks: usize, per_stack: usize) -> AvbdEngine {
    let mut engine = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let ground_half = 8.0f32.max(stacks as f32 * STACK_PITCH * 0.5 + STACK_PITCH);
    engine.add_body(RigidBody::new_box(
        Vec3::new(0.0, -GROUND_HALF, 0.0),
        Vec3::new(ground_half, GROUND_HALF, ground_half),
        0.0,
    ));
    for stack in 0..stacks {
        let x = stack as f32 * STACK_PITCH - stacks as f32 * (STACK_PITCH / 2.0);
        for level in 0..per_stack {
            engine.add_body(RigidBody::new_box(
                Vec3::new(x, HALF + level as f32 * (2.0 * HALF), 0.0),
                Vec3::splat(HALF),
                1.0,
            ));
        }
    }
    engine
}

/// Worst one-step local norm over `steps` steps along the CPU trajectory.
///
/// Each step runs once from the same state on both paths; the CPU trajectory
/// then advances, so the norm samples state-dependent disagreement instead of
/// one initial state.
fn worst_local_norm(
    initial: &AvbdEngine,
    solver: Arc<WgpuAvbdMultiSolver>,
    steps: usize,
) -> ParityError {
    let mut cpu = initial.clone();
    let mut worst = ParityError::default();
    for _ in 0..steps {
        let mut cpu_once = cpu.clone();
        let mut gpu_once = cpu.clone();
        gpu_once.set_gpu_multi_solver(Some(solver.clone()));
        cpu_once.step(DT);
        gpu_once.step(DT);
        assert_eq!(
            gpu_once.gpu_fallback_steps(),
            0,
            "local parity step must use device: {:?} {:?}",
            gpu_once.gpu_last_fallback_reason(),
            gpu_once.gpu_last_fallback_error()
        );
        worst = worst.worst(ParityError::between_engines(&cpu_once, &gpu_once));
        cpu.step(DT);
    }
    worst
}

#[test]
fn local_parity_norm_stays_inside_the_hard_limit() {
    let Some((device, queue)) = create_test_device() else {
        return;
    };
    // The committed small stack: 4 columns of 8 boxes on a ground body.
    let mut initial = scene(4, 8);
    for _ in 0..SETTLE_STEPS {
        initial.step(DT);
    }
    let (_, rows, packed) = initial
        .gpu_avbd_multi_scene_systems(DT)
        .expect("device scene");
    let solver = WgpuAvbdMultiSolver::new_with_scene_capacity(
        device,
        queue,
        initial.body_count().next_power_of_two().max(64),
        (rows.len() * 4).max(64),
        (packed.words.len() * 2).max(64),
    )
    .expect("parity solver");
    let worst = worst_local_norm(&initial, Arc::new(solver), PARITY_STEPS);
    if let Err(violation) = ParityLimits::LOCAL_STEP.check(worst) {
        panic!("{violation} ({worst:?})");
    }
}
