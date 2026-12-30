//! Device broadphase/narrowphase parity tests against the CPU reference.

use std::sync::Arc;
use std::time::Instant;

use glam::{Quat, Vec3};
use ornis_physics_core::body::RigidBody;
use ornis_physics_core::engine::PhysicsEngine;
use ornis_physics_gpu_avbd::GpuPairDiscovery;
use ornis_physics_gpu_avbd::MULTI_REQUIRED_STORAGE_BUFFERS;

use crate::AvbdEngine;
use crate::GpuPairFallbackReason;

pub(super) fn device() -> Option<(Arc<wgpu::Device>, Arc<wgpu::Queue>)> {
    let mut limits = wgpu::Limits::downlevel_defaults();
    limits.max_storage_buffers_per_shader_stage = MULTI_REQUIRED_STORAGE_BUFFERS;
    let context = ornis_wgpu_backend::WgpuContext::for_tests_or_skip(limits)?;
    Some((Arc::new(context.device), Arc::new(context.queue)))
}

/// Compare raw device discoveries with the raw CPU `generate_pairs()`
/// discovery stage on the same step-top scene. Requires exact canonical pair
/// set, normal, friction, gap and manifold levers (within a small f32
/// tolerance).
pub(super) fn assert_pair_parity(engine: &mut AvbdEngine, solver: &GpuPairDiscovery, label: &str) {
    // `step_inner` sizes scratch before pair discovery; mirror that when
    // invoking the CPU discovery reference directly.
    engine.ensure_scratch();
    let input = engine.gpu_pair_stage_input().expect("supported scene");
    let device = solver.discover(&input).expect("device discovery");
    let cpu_pairs = engine.raw_discovered_pairs();
    assert_eq!(
        device.pairs.len(),
        cpu_pairs.len(),
        "{label}: discovered pair count device {} vs CPU {}",
        device.pairs.len(),
        cpu_pairs.len()
    );
    for (device_pair, cpu_pair) in device.pairs.iter().zip(&cpu_pairs) {
        let (a, b) = (cpu_pair.ia, cpu_pair.ib);
        assert_eq!(
            (device_pair.ia as usize, device_pair.ib as usize),
            (a, b),
            "{label}: canonical endpoint order"
        );
        assert_eq!(
            device_pair.trigger, cpu_pair.trigger,
            "{label}: trigger flag ({a}, {b})"
        );
        assert_eq!(
            device_pair.exists, cpu_pair.exists,
            "{label}: exists flag ({a}, {b})"
        );
        assert_eq!(
            device_pair.wake_vote, cpu_pair.wake_vote,
            "{label}: wake vote ({a}, {b})"
        );
        // GPU WGSL allows FMA contraction (1–2 ULP in quaternion rotations and
        // witness subtraction); on shallow gaps (~1e-3) a 1-ULP witness delta
        // (~3e-8) divides by gap to at most ~3e-5 normal tilt.
        let normal_tol = 1e-4;
        assert!(
            (device_pair.normal - cpu_pair.normal).length() < normal_tol,
            "{label}: normal ({a}, {b}) device {} vs CPU {}",
            device_pair.normal,
            cpu_pair.normal
        );
        assert!(
            (device_pair.mu1 - cpu_pair.mu[0]).abs() < 1e-6
                && (device_pair.mu2 - cpu_pair.mu[1]).abs() < 1e-6,
            "{label}: friction ({a}, {b}) device [{}, {}] vs CPU {:?}",
            device_pair.mu1,
            device_pair.mu2,
            cpu_pair.mu
        );
        // SAT axis projection and sphere/OBB distance agree to a few ULPs
        // across CPU SSE2 and GPU FMA paths.
        assert!(
            (device_pair.signed - cpu_pair.signed).abs() < 1e-5,
            "{label}: gap ({a}, {b}) device {} vs CPU {}",
            device_pair.signed,
            cpu_pair.signed
        );
        // `signed > GEN_MARGIN + approach * DT_STEP` decides whether a
        // manifold is expanded at all. A sub-ULP gap difference right on that
        // boundary flips one pair between 0 and 1 lever without changing the
        // contact itself; tolerate a boundary straddle only within 1e-5 of
        // the threshold.
        let rel_vel = engine.bodies[b].velocity - engine.bodies[a].velocity;
        let reach = 0.05 + rel_vel.dot(cpu_pair.normal).max(0.0) / 60.0;
        let at_separation_boundary = (cpu_pair.signed - reach).abs() < 1e-5;
        if at_separation_boundary {
            assert!(
                device_pair.points.len().abs_diff(cpu_pair.fresh.len()) <= 1,
                "{label}: manifold count near separation boundary ({a}, {b})"
            );
        } else {
            assert_eq!(
                device_pair.points.len(),
                cpu_pair.fresh.len(),
                "{label}: manifold count ({a}, {b}) device {} vs CPU {}",
                device_pair.points.len(),
                cpu_pair.fresh.len()
            );
        }
        if at_separation_boundary {
            continue;
        }
        for (idx, ((ra_d, rb_d), (ra_c, rb_c))) in
            device_pair.points.iter().zip(&cpu_pair.fresh).enumerate()
        {
            // Projected opposite-side levers inherit the ~3e-5 normal tilt
            // times half-extent (~0.5 m) plus 1–2 ULP from FMA in `q_apply`.
            let lever_tol = 1e-4;
            assert!(
                (ra_d - ra_c).length() < lever_tol && (rb_d - rb_c).length() < lever_tol,
                "{label}: lever ({a}, {b}) [{idx}] device ({ra_d}, {rb_d}) vs CPU ({ra_c}, {rb_c})"
            );
        }
    }
}

/// Mixed spheres and rotated boxes, including triggers, layered masks and
/// anisotropic friction.
#[test]
fn device_discovery_matches_cpu_reference_on_mixed_scene() {
    let Some((device, queue)) = device() else {
        return;
    };
    let solver = GpuPairDiscovery::new(device, queue, 64, 256).expect("solver");
    let mut engine = AvbdEngine::new(Vec3::ZERO);
    let floor = engine.add_body(RigidBody::new_box(
        Vec3::new(0.0, -0.5, 0.0),
        Vec3::new(4.0, 0.5, 4.0),
        0.0,
    ));
    let mut sphere = RigidBody::new_sphere(Vec3::new(0.0, 0.45, 0.0), 0.5, 1.0);
    sphere.friction_transverse = 0.9;
    sphere.set_friction_axis(Vec3::X).expect("valid axis");
    engine.add_body(sphere);
    let mut box_body = RigidBody::new_box(Vec3::new(1.2, 0.1, 0.3), Vec3::splat(0.5), 1.0);
    box_body.orientation = Quat::from_rotation_y(0.4) * Quat::from_rotation_x(0.2);
    engine.add_body(box_body);
    engine.add_body(RigidBody::new_sphere(Vec3::new(0.9, 0.6, -0.4), 0.5, 1.0));
    let mut trigger = RigidBody::new_sphere(Vec3::new(0.0, 0.6, 0.0), 0.6, 0.0);
    trigger.is_trigger = true;
    engine.add_body(trigger);
    engine.add_body(RigidBody::new_box(
        Vec3::new(3.0, 2.0, 0.0),
        Vec3::splat(0.5),
        1.0,
    ));
    let _ = floor;

    assert_pair_parity(&mut engine, &solver, "mixed static");
    // Advance a few steps so existing pairs and warmstart normals participate.
    for step in 0..5 {
        engine.step(1.0 / 60.0);
        assert_pair_parity(&mut engine, &solver, &format!("mixed step {step}"));
    }
}

#[test]
fn non_finite_positions_fall_back_to_cpu_with_observable_counter() {
    let Some((device, queue)) = device() else {
        return;
    };
    let solver = Arc::new(GpuPairDiscovery::new(device, queue, 32, 64).expect("solver"));
    let mut engine = AvbdEngine::new(Vec3::ZERO);
    engine.add_body(RigidBody::new_sphere(Vec3::ZERO, 0.5, 0.0));
    let mut bad = RigidBody::new_sphere(Vec3::new(0.5, 0.0, 0.0), 0.5, 1.0);
    bad.position.x = f32::NAN;
    engine.add_body(bad);
    engine.set_gpu_pair_discovery(Some(solver));
    assert_eq!(
        engine.gpu_pair_scene_supported(),
        Err(GpuPairFallbackReason::NonFinitePosition)
    );
    engine.step(1.0 / 60.0);
    assert_eq!(engine.gpu_pair_stats().fallback_steps, 1);
    assert_eq!(engine.gpu_pair_stats().device_steps, 0);
    assert_eq!(
        engine.gpu_pair_stats().last_fallback_reason,
        Some(GpuPairFallbackReason::NonFinitePosition)
    );
    assert_eq!(engine.cpu_exhaustive_broadphase_steps(), 1);
}

/// Compare two full AVBD trajectories step-by-step: one with device pair
/// discovery attached, the other on the CPU reference path.
pub(super) fn assert_trajectory_parity(cpu: &AvbdEngine, gpu: &AvbdEngine, step: usize, tol: f32) {
    assert_eq!(
        cpu.bodies.len(),
        gpu.bodies.len(),
        "step {step}: body count"
    );
    for (index, (a, b)) in cpu.bodies.iter().zip(&gpu.bodies).enumerate() {
        assert!(
            (a.position - b.position).length() < tol,
            "step {step}: body {index} position CPU {} vs GPU {}",
            a.position,
            b.position
        );
        assert!(
            (a.velocity - b.velocity).length() < tol,
            "step {step}: body {index} velocity CPU {} vs GPU {}",
            a.velocity,
            b.velocity
        );
        assert!(
            (a.orientation.dot(b.orientation)).abs() > 1.0 - tol,
            "step {step}: body {index} orientation CPU {a:?} vs GPU {b:?}"
        );
    }
    assert_eq!(
        cpu.pairs.len(),
        gpu.pairs.len(),
        "step {step}: contact pair count"
    );
    assert_eq!(
        cpu.prev_trigger, gpu.prev_trigger,
        "step {step}: trigger overlaps"
    );
}

/// A stack of rotated boxes resting on a wide floor, plus a static sphere
/// wedged against the side of the stack.
fn build_stack() -> AvbdEngine {
    let mut engine = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    engine.add_body(RigidBody::new_box(
        Vec3::new(0.0, -0.5, 0.0),
        Vec3::new(3.0, 0.5, 3.0),
        0.0,
    ));
    for level in 0..8 {
        let mut body = RigidBody::new_box(
            Vec3::new((level % 2) as f32 * 0.015, 0.25 + level as f32 * 0.501, 0.0),
            Vec3::new(0.5, 0.25, 0.5),
            1.0,
        );
        body.orientation = Quat::from_rotation_y((level as f32 - 3.5) * 0.025);
        engine.add_body(body);
    }
    engine
}

/// Mixed spheres and rotated boxes with triggers and friction layers.
fn build_mixed_scene() -> AvbdEngine {
    let mut engine = AvbdEngine::new(Vec3::new(0.0, -1.5, 0.0));
    engine.add_body(RigidBody::new_box(
        Vec3::new(0.0, -0.5, 0.0),
        Vec3::new(4.0, 0.5, 4.0),
        0.0,
    ));
    for i in 0..9 {
        let x = -1.0 + (i % 3) as f32 * 1.0;
        let z = -1.0 + (i / 3) as f32 * 1.0;
        let mut body = if i % 2 == 0 {
            RigidBody::new_sphere(Vec3::new(x, 0.51, z), 0.5, 1.0)
        } else {
            let mut b = RigidBody::new_box(Vec3::new(x, 0.51, z), Vec3::splat(0.5), 1.0);
            b.orientation = Quat::from_rotation_y(0.23 * i as f32) * Quat::from_rotation_x(0.11);
            b
        };
        body.restitution = 0.0;
        engine.add_body(body);
    }
    let mut trigger = RigidBody::new_sphere(Vec3::new(-1.0, 0.51, -1.0), 0.65, 0.0);
    trigger.is_trigger = true;
    trigger.restitution = 0.0;
    engine.add_body(trigger);
    engine
}

/// Stacked boxes: exact pair/normal/gap/manifold parity at the step-top state
/// and a 180-step CPU-vs-GPU trajectory comparison with zero fallbacks.
#[test]
fn stacked_boxes_match_cpu_reference_over_180_steps() {
    let Some((device, queue)) = device() else {
        return;
    };
    let solver = Arc::new(GpuPairDiscovery::new(device, queue, 64, 256).expect("solver"));
    let probe = build_stack();
    let mut probe_engine = probe;
    assert_pair_parity(&mut probe_engine, &solver, "stack initial");

    let mut cpu = build_stack();
    let mut gpu = build_stack();
    gpu.set_gpu_pair_discovery(Some(solver.clone()));
    const STEPS: usize = 180;
    for step in 0..STEPS {
        cpu.step(1.0 / 60.0);
        gpu.step(1.0 / 60.0);
        assert_pair_parity(&mut gpu, &solver, &format!("stack step {step}"));
        assert_trajectory_parity(&cpu, &gpu, step, 3e-4);
    }
    assert_eq!(gpu.gpu_pair_stats().device_steps, STEPS as u64);
    assert_eq!(gpu.gpu_pair_stats().fallback_steps, 0);
    assert_eq!(gpu.gpu_pair_stats().last_fallback_reason, None);
    let crate::GpuPairDiscoveryStats {
        last_candidates: candidates,
        last_discovered: discovered,
        ..
    } = gpu.gpu_pair_stats();
    assert!(discovered > 0 && candidates >= discovered);
}

/// Mixed spheres/boxes/triggers: 180-step CPU-vs-GPU trajectory parity.
#[test]
fn mixed_scene_matches_cpu_reference_over_180_steps() {
    let Some((device, queue)) = device() else {
        return;
    };
    let solver = Arc::new(GpuPairDiscovery::new(device, queue, 64, 512).expect("solver"));
    let mut probe = build_mixed_scene();
    assert_pair_parity(&mut probe, &solver, "mixed initial");

    let mut cpu = build_mixed_scene();
    let mut gpu = build_mixed_scene();
    gpu.set_gpu_pair_discovery(Some(solver.clone()));
    const STEPS: usize = 180;
    for step in 0..STEPS {
        cpu.step(1.0 / 60.0);
        gpu.step(1.0 / 60.0);
        assert_trajectory_parity(&cpu, &gpu, step, 3e-4);
        assert_pair_parity(&mut gpu, &solver, &format!("mixed 180 step {step}"));
    }
    assert_eq!(gpu.gpu_pair_stats().device_steps, STEPS as u64);
    assert_eq!(gpu.gpu_pair_stats().fallback_steps, 0);
}

/// Dense 3D lattice (`side` cells per axis at spacing 0.95): many bodies share
/// each 1D x-slice, so a 3D spatial grid keeps the candidate box small.
pub(super) fn build_dense_lattice(side: usize, mixed: bool) -> AvbdEngine {
    let mut engine = AvbdEngine::new(Vec3::ZERO);
    for z in 0..side {
        for y in 0..side {
            for x in 0..side {
                let pos = Vec3::new(x as f32 * 0.95, y as f32 * 0.95 + 0.5, z as f32 * 0.95);
                let mut body = if mixed && (x + y + z) % 2 == 1 {
                    RigidBody::new_box(pos, Vec3::splat(0.5), 1.0)
                } else {
                    RigidBody::new_sphere(pos, 0.5, 1.0)
                };
                if mixed && (x + y + z) % 2 == 1 {
                    body.orientation = Quat::from_rotation_y(0.37 * x as f32 + 0.13 * z as f32)
                        * Quat::from_rotation_x(0.23 * y as f32 + 0.11);
                }
                engine.add_body(body);
            }
        }
    }
    engine
}

/// Sparse 1D chain along X (spacing 0.95): every body shares one x-slice, so
/// the CPU sweep-and-prune walks a single short list while the device still
/// pays its fixed submission latency.
fn build_sparse_chain(n: usize) -> AvbdEngine {
    let mut engine = AvbdEngine::new(Vec3::ZERO);
    for i in 0..n {
        let mut body = RigidBody::new_sphere(Vec3::new(i as f32 * 0.95, 0.5, 0.0), 0.5, 1.0);
        body.restitution = 0.0;
        engine.add_body(body);
    }
    engine
}

/// Dense 3D lattice parity: the 3D grid must reproduce the CPU reference
/// exactly. This test does not target the readback tail path: the solver is
/// fresh, so its first-call window is `max(2 * 216, 64) = 432` records; the
/// 6x6x6 mixed lattice discovers 782 pairs on lavapipe, so the tail path does
/// run here, but this test does not assert that. The tail path is
/// covered explicitly by `readback_tail_path_matches_cpu_reference` in
/// `pair_discovery_edge_tests`. Dense 3D scenes are what the 3D cell grid
/// (rather than a 1D bin along one axis) is for.
#[test]
fn dense_3d_lattice_matches_cpu_reference() {
    let Some((device, queue)) = device() else {
        return;
    };
    let solver = GpuPairDiscovery::new(device, queue, 256, 4096).expect("solver");
    let mut probe = build_dense_lattice(6, true);
    assert_pair_parity(&mut probe, &solver, "dense initial");
    let mut cpu = build_dense_lattice(6, true);
    cpu.ensure_scratch();
    let input = cpu.gpu_pair_stage_input().expect("supported scene");
    let device_out = solver.discover(&input).expect("device discovery");
    assert!(
        device_out.candidates as usize > device_out.pairs.len(),
        "dense scene must reject candidates: candidates {} discovered {}",
        device_out.candidates,
        device_out.pairs.len()
    );
}

/// A/B measurement harness for 1k / 4k / 10k bodies on M1 or lavapipe.
///
/// Ignored by default; meaningful timings need a release build:
/// `ORNIS_REQUIRE_GPU=1 cargo test --release -p ornis-physics-avbd --features gpu --lib \
///   gpu_pair_discovery_ab -- --ignored --nocapture --test-threads=1`.
/// Each size is measured on a dense 3D lattice (all spheres and mixed
/// sphere/box, `side` = 10 / 16 / 22 at spacing 0.95) and on a sparse 1D
/// chain; compares CPU `generate_pairs()` (sweep-and-prune + narrowphase +
/// merge) with `generate_pairs_gpu_or_cpu()` (staging + device discovery +
/// merge) and with the device submission alone (`GpuPairDiscovery::discover`),
/// and verifies exact canonical contact/trigger parity on every scene.
#[test]
#[ignore = "benchmark"]
fn gpu_pair_discovery_ab_1k_4k_10k() {
    eprintln!(
        "A/B environment: os {} arch {}, rayon threads {}, debug_assertions {}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        rayon::current_num_threads(),
        cfg!(debug_assertions)
    );
    let Some((device, queue)) = device() else {
        return;
    };
    for (n, side) in [(1000usize, 10usize), (4096, 16), (10648, 22)] {
        let scenes = [
            ("dense spheres", build_dense_lattice(side, false)),
            ("dense mixed", build_dense_lattice(side, true)),
            ("sparse chain", build_sparse_chain(n)),
        ];
        for (label, mut cpu) in scenes {
            cpu.ensure_scratch();
            let solver = Arc::new(
                GpuPairDiscovery::new(device.clone(), queue.clone(), n + 1, n * 10)
                    .expect("solver"),
            );
            let input = cpu.gpu_pair_stage_input().expect("supported scene");
            let device_out = solver
                .discover(&input)
                .unwrap_or_else(|error| panic!("A/B {n} {label}: {error}"));
            let triggers_cpu = cpu.generate_pairs();
            let contacts_device = device_out
                .pairs
                .iter()
                .filter(|p| !p.trigger)
                .map(|p| (p.ia, p.ib))
                .collect::<Vec<_>>();
            let contacts_cpu = cpu
                .pairs
                .iter()
                .map(|p| (p.a as u32, p.b as u32))
                .collect::<Vec<_>>();
            assert_eq!(
                contacts_device, contacts_cpu,
                "A/B {n} {label}: canonical contact pair order"
            );
            assert_eq!(
                device_out
                    .pairs
                    .iter()
                    .filter(|p| p.trigger)
                    .map(|p| (p.ia as usize, p.ib as usize))
                    .collect::<Vec<_>>(),
                triggers_cpu.into_iter().collect::<Vec<_>>(),
                "A/B {n} {label}: trigger overlaps"
            );

            let iterations = if n >= 10_000 { 5 } else { 9 };
            let mid = iterations / 2;
            let mut cpu_times = Vec::new();
            for _ in 0..iterations {
                let start = Instant::now();
                let _ = cpu.generate_pairs();
                cpu_times.push(start.elapsed().as_secs_f64() * 1000.0);
            }
            cpu.set_gpu_pair_discovery(Some(solver.clone()));
            let mut gpu_full_times = Vec::new();
            for _ in 0..iterations {
                let start = Instant::now();
                let _ = cpu.generate_pairs_gpu_or_cpu();
                gpu_full_times.push(start.elapsed().as_secs_f64() * 1000.0);
            }
            assert_eq!(
                cpu.gpu_pair_stats().fallback_steps,
                0,
                "A/B {n} {label}: unexpected fallback ({:?})",
                cpu.gpu_pair_stats().last_fallback_reason
            );
            cpu.set_gpu_pair_discovery(None);
            super::pair_discovery_adaptive_tests::measure_auto_pairs(
                &mut cpu,
                &solver,
                (n, label, &contacts_cpu),
                iterations,
            );
            super::pair_discovery_breakdown::measure_cpu_breakdown(
                &mut cpu,
                (n, label),
                iterations,
            );
            let mut gpu_discover_times = Vec::new();
            for _ in 0..iterations {
                let start = Instant::now();
                let _ = solver.discover(&input);
                gpu_discover_times.push(start.elapsed().as_secs_f64() * 1000.0);
            }
            cpu_times.sort_by(f64::total_cmp);
            gpu_full_times.sort_by(f64::total_cmp);
            gpu_discover_times.sort_by(f64::total_cmp);
            eprintln!(
                "A/B {n} bodies {label}: CPU(discover+merge) median {:.3} ms (min {:.3}), \
                 GPU(stage+discover+merge) median {:.3} ms (min {:.3}), \
                 GPU(discover-only) median {:.3} ms (min {:.3}), \
                 speedup {:.2}x, candidates {}, discovered {}",
                cpu_times[mid],
                cpu_times[0],
                gpu_full_times[mid],
                gpu_full_times[0],
                gpu_discover_times[mid],
                gpu_discover_times[0],
                cpu_times[mid] / gpu_full_times[mid],
                device_out.candidates,
                device_out.pairs.len()
            );
        }
    }
}

#[test]
fn unsupported_shape_falls_back_to_cpu_with_observable_counter() {
    let Some((device, queue)) = device() else {
        return;
    };
    let solver = Arc::new(GpuPairDiscovery::new(device, queue, 32, 64).expect("solver"));
    let mut engine = AvbdEngine::new(Vec3::ZERO);
    engine.add_body(RigidBody::new_sphere(Vec3::ZERO, 0.5, 0.0));
    engine.add_body(RigidBody::new_capsule(
        Vec3::new(0.5, 0.0, 0.0),
        0.3,
        0.5,
        1.0,
    ));
    engine.set_gpu_pair_discovery(Some(solver));
    assert_eq!(
        engine.gpu_pair_scene_supported(),
        Err(GpuPairFallbackReason::UnsupportedShape)
    );
    engine.step(1.0 / 60.0);
    assert_eq!(engine.gpu_pair_stats().fallback_steps, 1);
    assert_eq!(
        engine.gpu_pair_stats().last_fallback_reason,
        Some(GpuPairFallbackReason::UnsupportedShape)
    );
    assert_eq!(engine.cpu_exhaustive_broadphase_steps(), 0);
}
