//! Deformable particles on the unified AVBD device roster (#350 M0/M1).
//!
//! Gates: particle contact scenes and distance-edge chains step on the device
//! with zero fallbacks and track the CPU trajectory (the chain over 180 steps);
//! a scene with unported element kinds (cloth membrane/bending) declines as one
//! counted `UnsupportedScene` per step and the authoritative CPU sweep stays
//! bit-identical to a CPU-only twin; a rigid-only engine colours exactly the
//! rigid graph it always did.

#![cfg(feature = "gpu")]

use glam::Vec3;
use ornis_physics::RigidBody;
use ornis_physics::avbd::{
    AvbdEngine, ClothDesc, DeformHandle, DeformableBody, GpuFallbackReason, StrandDesc,
};
use ornis_physics::engine::PhysicsEngine;
use ornis_physics::gpu::{GpuAvbdColoring, MULTI_REQUIRED_STORAGE_BUFFERS, WgpuAvbdMultiSolver};
use ornis_physics::soft::ClothPin;

type Device = std::sync::Arc<wgpu::Device>;
type Queue = std::sync::Arc<wgpu::Queue>;

/// Create a wgpu device/queue through the shared test policy. Initialization
/// failure skips with a reason locally and fails under `ORNIS_REQUIRE_GPU`.
fn create_test_device() -> Option<(Device, Queue)> {
    let mut limits = wgpu::Limits::downlevel_defaults();
    limits.max_storage_buffers_per_shader_stage = MULTI_REQUIRED_STORAGE_BUFFERS;
    let context = ornis_wgpu_backend::WgpuContext::for_tests_or_skip(limits)?;
    Some((
        std::sync::Arc::new(context.device),
        std::sync::Arc::new(context.queue),
    ))
}

/// Device pair or a printed skip reason; the caller only has to `return`.
fn device_or_skip(test: &str) -> Option<(Device, Queue)> {
    let device = create_test_device();
    if device.is_none() {
        eprintln!("{test}: no wgpu adapter — skipped");
    }
    device
}

fn solver(device: Device, queue: Queue) -> WgpuAvbdMultiSolver {
    WgpuAvbdMultiSolver::new_with_scene_capacity(device, queue, 64, 1024, 8192)
        .expect("multi solver")
}

/// Attach a device solver to the GPU twin and run both engines in lockstep.
fn step_both(
    cpu: &mut AvbdEngine,
    gpu: &mut AvbdEngine,
    device: Device,
    queue: Queue,
    steps: usize,
) {
    gpu.set_gpu_multi_solver(Some(std::sync::Arc::new(solver(device, queue))));
    for _ in 0..steps {
        cpu.step(1.0 / 60.0);
        gpu.step(1.0 / 60.0);
    }
}

/// Every particle of `handle` tracks its CPU twin within `tolerance`.
fn assert_particles_track(
    cpu: &AvbdEngine,
    gpu: &AvbdEngine,
    handle: DeformHandle,
    tolerance: f32,
) {
    let cpu_positions = cpu.deformable(handle).expect("cpu body").positions();
    let gpu_positions = gpu.deformable(handle).expect("gpu body").positions();
    for (index, (c, g)) in cpu_positions.iter().zip(&gpu_positions).enumerate() {
        assert!(
            c.distance(*g) < tolerance,
            "particle {index} diverged: cpu {c:?} vs gpu {g:?}"
        );
    }
}

/// A vertical strand of particles without elastic elements (a one-column
/// cloth grid has no cells), close enough that neighbours overlap.
fn particle_chain(rows: usize) -> DeformableBody {
    let mut desc = ClothDesc::new(Vec3::new(0.0, 2.0, 0.0), 1, rows);
    desc.spacing = 0.6;
    let mut body = DeformableBody::cloth_grid(desc);
    body.contact_radius = 0.4;
    body.friction = 0.5;
    body
}

/// Engine with a static anchor and a dynamic bob joined by a Fixed joint.
// qual:allow(dry, fragment) reason: "fixture constructor shape repeats the per-body setup of other AVBD test fixtures; extracting it would hide the values under test"
fn joint_engine() -> AvbdEngine {
    use ornis_physics::JointKind;
    let mut engine = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let bob = engine.add_body(RigidBody::new_box(
        Vec3::new(0.0, 2.5, 0.0),
        Vec3::splat(0.2),
        1.0,
    ));
    let anchor = engine.add_body(RigidBody::new_box(
        Vec3::new(0.0, 3.0, 0.0),
        Vec3::splat(0.2),
        0.0,
    ));
    engine
        .add_joint(
            anchor,
            bob,
            JointKind::Fixed {
                local_anchor_a: Vec3::ZERO,
                local_anchor_b: Vec3::ZERO,
            },
        )
        .expect("fixed joint");
    engine
}

#[test]
fn particle_contacts_step_on_device_without_fallback() {
    let Some((device, queue)) = device_or_skip("particle_contacts_step_on_device_without_fallback")
    else {
        return;
    };
    let mut cpu = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    cpu.add_body(RigidBody::new_box(
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(2.0, 0.1, 2.0),
        0.0,
    ));
    let handle = cpu.add_deformable(particle_chain(3));
    let mut gpu = cpu.clone();
    step_both(&mut cpu, &mut gpu, device, queue, 20);
    assert_eq!(
        gpu.gpu_fallback_steps(),
        0,
        "particle sphere contacts must stay on device, fell back with {:?}",
        gpu.gpu_last_fallback_reason()
    );
    assert_particles_track(&cpu, &gpu, handle, 0.02);
}

/// A pinned distance chain, pre-bent sideways so its edges start stretched
/// (the M1 element roster under load).
fn pinned_strand(count: usize) -> DeformableBody {
    let mut desc = StrandDesc::new(Vec3::new(0.0, 2.0, 0.0), count);
    desc.stiffness = 2000.0;
    desc.pin = ClothPin::TopRow;
    let mut body = DeformableBody::strand(desc);
    for i in 0..count {
        let position = body.position(i).expect("chain particle") + Vec3::X * (0.04 * i as f32);
        assert!(body.set_position(i, position));
    }
    body
}

/// Edge elements step on the device with zero fallbacks and track the CPU
/// chain over 180 steps; the pin never moves.
#[test]
fn edge_chain_steps_on_device_without_fallback() {
    let Some((device, queue)) = device_or_skip("edge_chain_steps_on_device_without_fallback")
    else {
        return;
    };
    let mut cpu = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let handle = cpu.add_deformable(pinned_strand(5));
    let mut gpu = cpu.clone();
    step_both(&mut cpu, &mut gpu, device, queue, 180);
    assert_eq!(
        gpu.gpu_fallback_steps(),
        0,
        "edge elements must stay on device, fell back with {:?}",
        gpu.gpu_last_fallback_reason()
    );
    let cpu_positions = cpu.deformable(handle).expect("cpu body").positions();
    let gpu_positions = gpu.deformable(handle).expect("gpu body").positions();
    assert_eq!(
        gpu_positions[0], cpu_positions[0],
        "the pinned particle is the same on both paths"
    );
    assert_eq!(gpu_positions[0], Vec3::new(0.0, 2.0, 0.0), "the pin holds");
    for (label, positions) in [("cpu", &cpu_positions), ("gpu", &gpu_positions)] {
        assert!(
            positions.iter().all(|p| p.is_finite()),
            "{label} chain went non-finite: {positions:?}"
        );
    }
    let drift = cpu_positions
        .iter()
        .zip(&gpu_positions)
        .map(|(c, g)| c.distance(*g))
        .fold(0.0f32, f32::max);
    // Measured baseline on Metal: 0.004 m after 180 steps. The device and CPU
    // run different Gauss-Seidel orders (colour order vs reverse index), so the
    // gate is trajectory parity in tolerance, not an identical trace; 0.02 is
    // 5x the measured drift and 1/5 of the 0.1 m rest length.
    assert!(
        drift < 0.02,
        "device chain drifted {drift} from the CPU chain"
    );
    // Quality metric next to the trajectory drift (the design's rule for
    // chaotic chains): both runs must satisfy the distance rows to the same
    // band, so a lucky trajectory cannot hide a bad solve.
    let max_stretch = |positions: &[Vec3]| {
        positions
            .windows(2)
            .map(|pair| ((pair[1] - pair[0]).length() / 0.1 - 1.0).abs())
            .fold(0.0f32, f32::max)
    };
    let (stretch_cpu, stretch_gpu) = (max_stretch(&cpu_positions), max_stretch(&gpu_positions));
    // The hanging chain's static equilibrium is up to ~20 % stretch on the
    // loaded top edge (4 particles at 2 kN/m); the band catches blowups only.
    assert!(
        stretch_cpu < 0.25 && stretch_gpu < 0.25,
        "chain stretch cpu {stretch_cpu} gpu {stretch_gpu} exceeds the rest-length band"
    );
}

/// Rigid bodies, joints, particles and elements share one device roster.
#[test]
fn rigid_joint_particles_and_elements_share_the_device_roster() {
    let Some((device, queue)) =
        device_or_skip("rigid_joint_particles_and_elements_share_the_device_roster")
    else {
        return;
    };
    let mut cpu = joint_engine();
    let handle = cpu.add_deformable(pinned_strand(4));
    let mut gpu = cpu.clone();
    step_both(&mut cpu, &mut gpu, device, queue, 20);
    assert_eq!(
        gpu.gpu_fallback_steps(),
        0,
        "joints + particles + elements must share the device roster, fell back with {:?}",
        gpu.gpu_last_fallback_reason()
    );
    // The element region is live in the packed scene and the particle system
    // records carry its CSR range.
    let (scene, _, _) = gpu.gpu_contact_scene().expect("device scene");
    assert_eq!(scene.elements, 3, "three edges of a four-particle chain");
    assert_eq!(
        scene.element_incidence, 6,
        "each edge is incident to both endpoints"
    );
    let systems = gpu.gpu_avbd_inertial_systems(1.0 / 60.0);
    let first_particle = &systems[gpu.body_count()];
    assert!(first_particle.is_particle());
    assert!(
        first_particle.row_count > 0.0,
        "the pinned first particle still stages its edge range"
    );
    assert_particles_track(&cpu, &gpu, handle, 0.02);
}

#[test]
fn element_rows_fall_back_to_cpu_and_restore_exactly() {
    let Some((device, queue)) = device_or_skip("element_rows_fall_back_to_cpu_and_restore_exactly")
    else {
        return;
    };
    let mut cpu = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let handle = cpu.add_deformable(DeformableBody::cloth_grid(ClothDesc::new(
        Vec3::new(0.0, 2.0, 0.0),
        4,
        4,
    )));
    let mut gpu = cpu.clone();
    step_both(&mut cpu, &mut gpu, device, queue, 10);
    assert_eq!(
        gpu.gpu_fallback_steps(),
        10,
        "one counted fallback per step while element rows are unported"
    );
    assert_eq!(
        gpu.gpu_last_fallback_reason(),
        Some(GpuFallbackReason::UnsupportedScene)
    );
    // The authoritative CPU sweep must be exactly the CPU-only trajectory:
    // the declined device attempt left no pose behind.
    assert_eq!(
        cpu.deformable(handle).expect("cpu body").positions(),
        gpu.deformable(handle).expect("gpu body").positions(),
        "fallback must be bit-identical to the CPU path"
    );
}

#[test]
fn rigid_joint_and_particles_share_the_device_roster() {
    let Some((device, queue)) = device_or_skip("rigid_joint_and_particles_share_the_device_roster")
    else {
        return;
    };
    let mut cpu = joint_engine();
    let handle = cpu.add_deformable(particle_chain(3));
    let mut gpu = cpu.clone();
    step_both(&mut cpu, &mut gpu, device, queue, 20);
    // The joint incidence list covers the rigid prefix while the contact pairs
    // cover the whole roster: one uniform, one CSR shape, no fallback.
    assert_eq!(
        gpu.gpu_fallback_steps(),
        0,
        "joints + particles must share the device roster, fell back with {:?}",
        gpu.gpu_last_fallback_reason()
    );
    assert_particles_track(&cpu, &gpu, handle, 0.02);
}

#[test]
fn rigid_only_colouring_is_unchanged_by_the_vertex_roster() {
    let mut engine = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    for index in 0..4 {
        engine.add_body(RigidBody::new_box(
            Vec3::new(0.0, 2.0 + index as f32, 0.0),
            Vec3::splat(0.2),
            1.0,
        ));
    }
    for _ in 0..5 {
        engine.step(1.0 / 60.0);
    }
    let bodies = engine.bodies_for_test().len();
    let edges = engine.gpu_avbd_edges();
    assert_eq!(
        engine.gpu_avbd_coloring(),
        GpuAvbdColoring::color(bodies, &edges),
        "without particles the unified graph is exactly the rigid graph"
    );
}
