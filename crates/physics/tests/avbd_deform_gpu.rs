//! Deformable particles on the unified AVBD device roster (#350 M0-M3).
//!
//! Gates: particle contact scenes, distance-edge chains, cloth (membrane +
//! bending) and tet cubes step on the device with zero fallbacks and track the
//! CPU trajectory; a pinned tet cube survives ten thousand device steps
//! finite; a rigid-only engine colours exactly the rigid graph it always did.

#![cfg(feature = "gpu")]

use glam::Vec3;
use ornis_physics::RigidBody;
use ornis_physics::avbd::{
    AvbdEngine, ClothDesc, DeformHandle, DeformableBody, StrandDesc, TetDesc,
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

/// Attach a device solver sized for the 32x32 cloth scene of the cloth gate.
fn attach_cloth_solver(engine: &mut AvbdEngine, device: Device, queue: Queue) {
    let solver = WgpuAvbdMultiSolver::new_with_scene_capacity(device, queue, 2048, 8, 300_000)
        .expect("multi solver");
    engine.set_gpu_multi_solver(Some(std::sync::Arc::new(solver)));
}

/// A pinned 32x32 cloth (membrane + bending): steps on the device with zero
/// fallbacks, exact pins and finite poses, and tracks the CPU trajectory in
/// tolerance.
#[test]
fn cloth_steps_on_device_without_fallback() {
    let Some((device, queue)) = device_or_skip("cloth_steps_on_device_without_fallback") else {
        return;
    };
    let mut cpu = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let mut desc = ClothDesc::new(Vec3::new(0.0, 2.0, 0.0), 32, 32);
    desc.spacing = 0.1;
    desc.bending = 0.05;
    desc.pin = ClothPin::TopRow;
    let handle = cpu.add_deformable(DeformableBody::cloth_grid(desc));
    let pins: Vec<Vec3> = (0..32)
        .map(|i| {
            cpu.deformable(handle)
                .expect("cloth")
                .position(i)
                .expect("pin particle")
        })
        .collect();
    let mut gpu = cpu.clone();
    attach_cloth_solver(&mut gpu, device, queue);
    for _ in 0..5 {
        cpu.step(1.0 / 60.0);
        gpu.step(1.0 / 60.0);
    }
    assert_eq!(
        gpu.gpu_fallback_steps(),
        0,
        "cloth must stay on device, fell back with {:?}",
        gpu.gpu_last_fallback_reason()
    );
    let gpu_positions = gpu.deformable(handle).expect("gpu body").positions();
    for (index, pin) in pins.iter().enumerate() {
        assert_eq!(gpu_positions[index], *pin, "pin {index} moved on device");
    }
    assert!(
        gpu_positions.iter().all(|p| p.is_finite()),
        "device cloth went non-finite: {gpu_positions:?}"
    );
    let colours = gpu.gpu_avbd_coloring().color_count();
    eprintln!("32x32 cloth: {colours} colours");
    assert!(
        colours >= 3,
        "triangle cloth needs at least three colours, got {colours}"
    );
    // Trajectory parity in tolerance: the device sweeps by colour, the CPU by
    // reverse particle index, so the contract is a bounded drift, not an
    // identical trace (the strict seam parity is the reference gate in
    // `gpu::avbd_deform`).
    let cpu_positions = cpu.deformable(handle).expect("cpu body").positions();
    let drift = cpu_positions
        .iter()
        .zip(&gpu_positions)
        .map(|(c, g)| c.distance(*g))
        .fold(0.0f32, f32::max);
    // Current area over rest area of the most stretched surface triangle: the
    // solved shape's quality, the design's A/B metric for chaotic cloth.
    let stretch = |positions: &[Vec3]| {
        cpu.deformable(handle)
            .expect("cloth")
            .surface()
            .iter()
            .map(|tri| {
                let p = tri.map(|i| positions[i as usize]);
                (p[1] - p[0]).cross(p[2] - p[0]).length() / (0.5 * 0.1 * 0.1)
            })
            .fold(0.0f32, f32::max)
    };
    let (stretch_cpu, stretch_gpu) = (stretch(&cpu_positions), stretch(&gpu_positions));
    eprintln!("cloth drift {drift} m, stretch cpu {stretch_cpu} gpu {stretch_gpu}");
    // Blow-up guard on the trajectory: measured 0.08 m on Metal for this 3.1 m
    // cloth after ten steps. The Gauss-Seidel orders legitimately diverge, so
    // the band (about one and a half grid cells) catches a diverging solve,
    // not the ordering difference.
    assert!(
        drift < 0.15,
        "device cloth diverged {drift} m from the CPU cloth after 10 steps"
    );
    // Both solves must agree on how far the cloth is stretched: same physics,
    // different sweep order.
    let ratio = stretch_cpu.max(stretch_gpu) / stretch_cpu.min(stretch_gpu);
    assert!(
        ratio < 1.1,
        "cloth stretch disagrees: cpu {stretch_cpu} gpu {stretch_gpu}"
    );
}

/// A pinned tet cube runs ten thousand device steps with zero fallbacks and
/// finite poses: the M3 long-horizon gate (no NaN, no capacity fallback).
#[test]
fn tet_cube_runs_ten_thousand_device_steps_without_fallback() {
    let Some((device, queue)) =
        device_or_skip("tet_cube_runs_ten_thousand_device_steps_without_fallback")
    else {
        return;
    };
    let mut gpu = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let mut desc = TetDesc::new(Vec3::new(0.0, 1.0, 0.0), 0.4, 1);
    desc.mu = 2.0e3;
    desc.lambda = 1.0e3;
    let handle = gpu.add_deformable(DeformableBody::tet_cube(desc));
    let side = 2usize;
    let mut pins = Vec::new();
    {
        let body = gpu.deformable_mut(handle).expect("tet cube");
        for k in 0..side {
            for j in 0..side {
                for i in 0..side {
                    let index = (k * side + j) * side + i;
                    if i == 0 {
                        assert!(body.pin(index));
                        pins.push((index, body.position(index).expect("pin particle")));
                    }
                }
            }
        }
    }
    assert!(!pins.is_empty());
    gpu.set_gpu_multi_solver(Some(std::sync::Arc::new(solver(device, queue))));
    for _ in 0..10_000 {
        gpu.step(1.0 / 60.0);
    }
    assert_eq!(
        gpu.gpu_fallback_steps(),
        0,
        "tets must stay on device, fell back with {:?}",
        gpu.gpu_last_fallback_reason()
    );
    let body = gpu.deformable(handle).expect("tet body");
    let positions = body.positions();
    let velocities = body.velocities();
    assert!(
        positions.iter().all(|p| p.is_finite()),
        "device tet cube went non-finite: {positions:?}"
    );
    assert!(
        velocities.iter().all(|v| v.is_finite()),
        "device tet cube velocities went non-finite: {velocities:?}"
    );
    for (index, pin) in pins {
        assert_eq!(positions[index], pin, "pin {index} moved on device");
    }
}

/// Damped cloth and a damped tet cube (#628): step on the device with zero
/// fallbacks, track the CPU on the first step and over 180 steps, keep pins
/// exact, and actually damp relative motion (negative control against an
/// undamped CPU run, so a silently dropped damping term cannot pass).
#[test]
fn damped_cloth_and_tet_run_on_device_with_long_trajectory() {
    let Some((device, queue)) =
        device_or_skip("damped_cloth_and_tet_run_on_device_with_long_trajectory")
    else {
        return;
    };
    let mut cpu = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    // Free hanging cloth + free tet cube (no floor contacts), so the tet's
    // undamped horizontal velocity is pure ballistic motion (`vx = 2 m/s`).
    let mut cloth_desc = ClothDesc::new(Vec3::new(-0.4, 2.0, 0.0), 10, 10);
    cloth_desc.spacing = 0.1;
    cloth_desc.bending = 0.05;
    cloth_desc.pin = ClothPin::TopRow;
    let mut cloth = DeformableBody::cloth_grid(cloth_desc);
    cloth.damping = 2.5;
    for particle in 0..cloth.particle_count() {
        cloth.set_velocity(particle, Vec3::new(0.8, 0.0, 0.2));
    }
    let cloth_handle = cpu.add_deformable(cloth);

    let tet_desc = TetDesc::new(Vec3::new(1.2, 0.4, 0.0), 0.4, 2);
    let mut tet = DeformableBody::tet_cube(tet_desc);
    tet.damping = 3.0;
    for particle in 0..tet.particle_count() {
        tet.set_velocity(particle, Vec3::new(2.0, 0.0, 0.0));
    }
    let tet_handle = cpu.add_deformable(tet);

    // Undamped control twin: proves damping terms execute on the device path.
    let mut undamped_cpu = cpu.clone();
    undamped_cpu
        .deformable_mut(tet_handle)
        .expect("tet body")
        .damping = 0.0;

    let mut gpu = cpu.clone();
    gpu.set_gpu_multi_solver(Some(std::sync::Arc::new(
        WgpuAvbdMultiSolver::new_with_scene_capacity(device, queue, 1024, 64, 400_000)
            .expect("multi solver"),
    )));
    for step in 0..180 {
        cpu.step(1.0 / 60.0);
        gpu.step(1.0 / 60.0);
        if step < 60 {
            undamped_cpu.step(1.0 / 60.0);
        }
        if step == 0 {
            assert_particles_track(&cpu, &gpu, cloth_handle, 0.01);
            assert_particles_track(&cpu, &gpu, tet_handle, 0.01);
        }
    }
    assert_eq!(
        gpu.gpu_fallback_steps(),
        0,
        "damped cloth and tet must stay on device, fell back with {:?}",
        gpu.gpu_last_fallback_reason()
    );
    for handle in [cloth_handle, tet_handle] {
        let c = cpu.deformable(handle).expect("cpu body");
        let g = gpu.deformable(handle).expect("gpu body");
        assert!(
            g.positions().iter().all(|p| p.is_finite())
                && g.velocities().iter().all(|v| v.is_finite()),
            "device damped body went non-finite"
        );
        let (c_pos, g_pos) = (c.positions(), g.positions());
        let drift = c_pos
            .iter()
            .zip(&g_pos)
            .map(|(a, b)| a.distance(*b))
            .fold(0.0f32, f32::max);
        eprintln!("damped body {handle:?}: max drift over 180 steps = {drift} m");
        // Cloth Gauss-Seidel order differs between colour and CPU sweeps, so
        // 0.25 m is a blow-up guard (measured 0.082 m on Metal). The free tet
        // matches tightly and gets a 0.005 m bound (measured ~1e-5 m).
        let limit = if handle == cloth_handle { 0.25 } else { 0.005 };
        assert!(drift < limit, "damped body drifted {drift} m from CPU");
    }
    // Negative control on the free-falling (unpinned) tet: after 3 s its
    // horizontal motion must be strongly damped relative to the undamped CPU
    // control on BOTH paths.
    let mean_vx = |engine: &AvbdEngine| {
        engine
            .deformable(tet_handle)
            .expect("tet body")
            .velocities()
            .iter()
            .map(|v| v.x)
            .sum::<f32>()
            / engine
                .deformable(tet_handle)
                .expect("tet body")
                .velocities()
                .len() as f32
    };
    let (vx_cpu, vx_gpu, vx_undamped) = (mean_vx(&cpu), mean_vx(&gpu), mean_vx(&undamped_cpu));
    eprintln!("tet mean vx after 180 steps: cpu {vx_cpu}, gpu {vx_gpu}, undamped {vx_undamped}");
    assert!(
        vx_undamped > 1.8,
        "undamped ballistic control keeps vx near 2 m/s, got {vx_undamped}"
    );
    assert!(
        vx_cpu.abs() < 0.05 * vx_undamped && vx_gpu.abs() < 0.05 * vx_undamped,
        "mass-proportional damping must bleed horizontal velocity well below the undamped control: cpu {vx_cpu} gpu {vx_gpu} vs undamped {vx_undamped}"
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
