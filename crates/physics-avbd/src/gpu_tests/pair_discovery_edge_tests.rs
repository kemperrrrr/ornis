//! Edge-case parity tests for device broadphase/narrowphase pair discovery:
//! near-capacity canonical ordering, collision layers/masks, pin joints
//! exceeding `max_bodies`, `remove_body` remapping, and dense-cell overflow
//! fallback, the readback tail path, and the canonical-order contract of the
//! device output consumed by the GPU merge.

use std::sync::Arc;

use glam::Vec3;
use ornis_physics_core::body::BodyHandle;
use ornis_physics_core::body::RigidBody;
use ornis_physics_core::engine::PhysicsEngine;
use ornis_physics_gpu_avbd::GpuPairDiscovery;

use super::pair_discovery_tests::{
    assert_pair_parity, assert_trajectory_parity, build_dense_lattice, device,
};
use crate::AvbdEngine;
use crate::GpuPairFallbackReason;

fn paired_engines(
    gravity: Vec3,
    max_bodies: usize,
    max_pairs: usize,
) -> Option<(Arc<GpuPairDiscovery>, AvbdEngine, AvbdEngine)> {
    let (device, queue) = device()?;
    let solver =
        Arc::new(GpuPairDiscovery::new(device, queue, max_bodies, max_pairs).expect("solver"));
    Some((solver, AvbdEngine::new(gravity), AvbdEngine::new(gravity)))
}

fn add_paired_body(
    cpu: &mut AvbdEngine,
    gpu: &mut AvbdEngine,
    body: RigidBody,
) -> (BodyHandle, BodyHandle) {
    (cpu.add_body(body.clone()), gpu.add_body(body))
}

/// Near-capacity scenes must return canonically ordered pairs with no
/// duplicate or dropped record for both power-of-two and non-power-of-two
/// `max_pairs` (exercising the host-side key sort over the compacted
/// discovered records).
#[test]
fn canonical_order_near_capacity_power_of_two_and_non_power_of_two() {
    let Some((device, queue)) = device() else {
        return;
    };
    let mut coords = Vec::with_capacity(64);
    for gx in 0..8 {
        for gz in 0..8 {
            coords.push(Vec3::new(gx as f32 * 0.72, 0.5, gz as f32 * 0.72));
        }
    }
    let mut engine = AvbdEngine::new(Vec3::ZERO);
    for step in 0..64 {
        let pos = coords[(step * 29 + 7) % 64];
        engine.add_body(RigidBody::new_sphere(pos, 0.5, 1.0));
    }
    engine.ensure_scratch();
    let cpu_pairs = engine.raw_discovered_pairs();
    assert!(
        cpu_pairs.len() > 128 && cpu_pairs.len() <= 256,
        "expected >128 and <=256 pairs to stress the canonical readback sort, got {}",
        cpu_pairs.len()
    );
    let input = engine.gpu_pair_stage_input().expect("supported scene");

    for max_pairs in [256usize, 215, 220] {
        let solver =
            GpuPairDiscovery::new(device.clone(), queue.clone(), 64, max_pairs).expect("solver");
        let out = solver
            .discover(&input)
            .unwrap_or_else(|e| panic!("max_pairs={max_pairs} failed: {e}"));
        assert_eq!(
            out.pairs.len(),
            cpu_pairs.len(),
            "max_pairs={max_pairs}: pair count"
        );
        for w in out.pairs.windows(2) {
            assert!(
                (w[0].ia, w[0].ib) < (w[1].ia, w[1].ib),
                "max_pairs={max_pairs}: non-canonical order ({},{}) before ({},{})",
                w[0].ia,
                w[0].ib,
                w[1].ia,
                w[1].ib
            );
        }
        assert_pair_parity(
            &mut engine,
            &solver,
            &format!("near-capacity max_pairs={max_pairs}"),
        );
    }
}

/// Collision layers and masks (including asymmetric masks where A accepts B
/// but B rejects A) must filter pairs identically on device and CPU.
#[test]
fn collision_layers_and_masks_match_cpu_reference() {
    let Some((device, queue)) = device() else {
        return;
    };
    let solver = Arc::new(GpuPairDiscovery::new(device, queue, 32, 128).expect("solver"));
    let mut engine = AvbdEngine::new(Vec3::ZERO);

    let mut b0 = RigidBody::new_sphere(Vec3::new(0.0, 0.5, 0.0), 0.5, 1.0);
    b0.collision_layer = 0b0001;
    b0.collision_mask = 0b0011;
    engine.add_body(b0);

    let mut b1 = RigidBody::new_sphere(Vec3::new(0.6, 0.5, 0.0), 0.5, 1.0);
    b1.collision_layer = 0b0010;
    b1.collision_mask = 0b0001;
    engine.add_body(b1);

    let mut b2 = RigidBody::new_sphere(Vec3::new(0.0, 0.5, 0.6), 0.5, 1.0);
    b2.collision_layer = 0b0010;
    b2.collision_mask = 0b0100;
    engine.add_body(b2);

    let mut b3 = RigidBody::new_box(Vec3::new(0.0, 0.5, 1.1), Vec3::splat(0.4), 1.0);
    b3.collision_layer = 0b0100;
    b3.collision_mask = 0b0010;
    engine.add_body(b3);

    let mut b4 = RigidBody::new_sphere(Vec3::new(0.6, 0.5, 0.0), 0.6, 0.0);
    b4.is_trigger = true;
    b4.collision_layer = 0b0001;
    b4.collision_mask = 0b0010;
    engine.add_body(b4);

    assert_pair_parity(&mut engine, &solver, "layers and masks");
    let raw = engine.raw_discovered_pairs();
    let keys: Vec<(usize, usize)> = raw.iter().map(|p| (p.ia, p.ib)).collect();
    assert!(keys.contains(&(0, 1)), "mutually compatible (0,1) expected");
    assert!(
        !keys.contains(&(0, 2)),
        "asymmetric mask (0,2) must be filtered"
    );
    assert!(keys.contains(&(2, 3)), "mutually compatible (2,3) expected");
    assert!(keys.contains(&(1, 4)), "compatible trigger (1,4) expected");
}

/// Pin joints suppress rigid contacts (while leaving triggers active) and
/// scenes with more pin edges than `max_bodies` run on the device without
/// hitting an artificial `CapacityExceeded` fallback.
#[test]
fn pin_joints_suppress_contacts_and_exceed_max_bodies_without_fallback() {
    use ornis_physics_core::joint::JointKind;

    let Some((solver, mut cpu, mut gpu)) = paired_engines(Vec3::new(0.0, -9.81, 0.0), 8, 64) else {
        return;
    };

    let positions = [
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.4, 1.0, 0.0),
        Vec3::new(0.0, 1.0, 0.4),
        Vec3::new(0.4, 1.0, 0.4),
        Vec3::new(0.2, 1.35, 0.2),
        Vec3::new(0.2, 0.65, 0.2),
    ];
    let mut h_cpu = Vec::new();
    let mut h_gpu = Vec::new();
    for (i, &pos) in positions.iter().enumerate() {
        let inv_m = if i == 0 { 0.0 } else { 1.0 };
        let (hc, hg) = add_paired_body(&mut cpu, &mut gpu, RigidBody::new_sphere(pos, 0.35, inv_m));
        h_cpu.push(hc);
        h_gpu.push(hg);
    }
    let mut pinned_pairs = Vec::new();
    for a in 0..6 {
        for b in (a + 1)..6 {
            if (a, b) == (4, 5) {
                continue;
            }
            if pinned_pairs.len() < 12 {
                pinned_pairs.push((a, b));
            }
        }
    }
    assert_eq!(pinned_pairs.len(), 12);
    for (idx, &(a, b)) in pinned_pairs.iter().enumerate() {
        let kind = if idx % 2 == 0 {
            JointKind::Ball {
                local_anchor_a: Vec3::ZERO,
                local_anchor_b: Vec3::ZERO,
            }
        } else {
            JointKind::Distance {
                local_anchor_a: Vec3::ZERO,
                local_anchor_b: Vec3::ZERO,
            }
        };
        cpu.add_joint(h_cpu[a], h_cpu[b], kind).expect("cpu joint");
        gpu.add_joint(h_gpu[a], h_gpu[b], kind).expect("gpu joint");
    }
    let mut trig = RigidBody::new_sphere(Vec3::new(0.2, 1.0, 0.0), 0.5, 0.0);
    trig.is_trigger = true;
    add_paired_body(&mut cpu, &mut gpu, trig);

    gpu.set_gpu_pair_discovery(Some(solver.clone()));
    assert_pair_parity(&mut gpu, &solver, "pin joints > max_bodies");
    for step in 0..10 {
        cpu.step(1.0 / 60.0);
        gpu.step(1.0 / 60.0);
        assert_trajectory_parity(&cpu, &gpu, step, 3e-4);
    }
    assert_eq!(gpu.gpu_pair_stats().device_steps, 10);
    assert_eq!(gpu.gpu_pair_stats().fallback_steps, 0);
}

/// Removing a body mid-simulation (swap-remove reordering stored pair endpoints)
/// keeps device pair discovery in exact parity with the CPU reference.
#[test]
fn remove_body_preserves_device_discovery_parity() {
    let Some((solver, mut cpu, mut gpu)) = paired_engines(Vec3::new(0.0, -9.81, 0.0), 32, 128)
    else {
        return;
    };
    gpu.set_gpu_pair_discovery(Some(solver.clone()));

    add_paired_body(
        &mut cpu,
        &mut gpu,
        RigidBody::new_box(Vec3::new(0.0, -0.5, 0.0), Vec3::new(4.0, 0.5, 4.0), 0.0),
    );

    let mut handles_cpu = Vec::new();
    let mut handles_gpu = Vec::new();
    for i in 0..6 {
        let pos = Vec3::new(
            -1.0 + (i % 3) as f32 * 0.95,
            0.5 + (i / 3) as f32 * 1.01,
            0.0,
        );
        let body = if i % 2 == 0 {
            RigidBody::new_sphere(pos, 0.5, 1.0)
        } else {
            RigidBody::new_box(pos, Vec3::splat(0.5), 1.0)
        };
        let (hc, hg) = add_paired_body(&mut cpu, &mut gpu, body);
        handles_cpu.push(hc);
        handles_gpu.push(hg);
    }

    for step in 0..10 {
        cpu.step(1.0 / 60.0);
        gpu.step(1.0 / 60.0);
        assert_trajectory_parity(&cpu, &gpu, step, 3e-4);
    }

    cpu.remove_body(handles_cpu[2]);
    gpu.remove_body(handles_gpu[2]);
    assert_pair_parity(&mut gpu, &solver, "after remove_body");

    for step in 10..30 {
        cpu.step(1.0 / 60.0);
        gpu.step(1.0 / 60.0);
        assert_pair_parity(&mut gpu, &solver, &format!("post-remove step {step}"));
        assert_trajectory_parity(&cpu, &gpu, step, 3e-4);
    }
    assert_eq!(gpu.gpu_pair_stats().device_steps, 30);
    assert_eq!(gpu.gpu_pair_stats().fallback_steps, 0);
}

/// Packing more than `DEFAULT_SLOT_CAP` (16) bodies into a single spatial grid
/// cell triggers an observable `Overflow` fallback to CPU with exact results.
#[test]
fn dense_cell_overflow_falls_back_with_observable_counter() {
    let Some((solver, mut cpu, mut gpu)) = paired_engines(Vec3::ZERO, 64, 512) else {
        return;
    };
    gpu.set_gpu_pair_discovery(Some(solver.clone()));

    for x in [-100.0f32, 100.0] {
        add_paired_body(
            &mut cpu,
            &mut gpu,
            RigidBody::new_sphere(Vec3::new(x, 0.0, 0.0), 0.5, 0.0),
        );
    }
    for i in 0..20 {
        let pos = Vec3::new(0.01 * (i % 5) as f32, 0.01 * (i / 5) as f32, 0.0);
        add_paired_body(&mut cpu, &mut gpu, RigidBody::new_sphere(pos, 0.008, 1.0));
    }

    gpu.ensure_scratch();
    let input = gpu.gpu_pair_stage_input().expect("supported scene");
    let err = solver
        .discover(&input)
        .expect_err("20 bodies in one cell must overflow slot_cap = 16");
    assert!(
        matches!(
            err,
            ornis_physics_gpu_avbd::GpuPairDiscoveryError::Overflow { .. }
        ),
        "expected Overflow, got {err:?}"
    );

    cpu.step(1.0 / 60.0);
    gpu.step(1.0 / 60.0);
    assert_eq!(gpu.gpu_pair_stats().device_steps, 0);
    assert_eq!(gpu.gpu_pair_stats().fallback_steps, 1);
    assert_eq!(
        gpu.gpu_pair_stats().last_fallback_reason,
        Some(GpuPairFallbackReason::Overflow)
    );
    assert_trajectory_parity(&cpu, &gpu, 0, 1e-7);
}

/// Initial readback window of a fresh `GpuPairDiscovery`: twice the body
/// count, at least 64 records (`pair_discovery_dispatch.rs`).
fn initial_readback_window(bodies: usize) -> usize {
    (bodies * 2).max(64)
}

/// The readback tail path: a fresh solver reads only the initial window, and
/// when the scene discovers more pairs than that window it fetches the
/// remaining records in a second submission and sorts window and tail
/// together on the host. Each case asserts that the discovery count really
/// exceeds the initial window, so the tail path is taken, and checks exact
/// parity with the CPU reference, including canonical order.
#[test]
fn readback_tail_path_matches_cpu_reference() {
    let Some((device, queue)) = device() else {
        return;
    };
    // (label, scene, bodies, max_bodies, max_pairs)
    let dense = build_dense_lattice(6, true);
    let dense_bodies = dense.bodies.len();
    let mut chain = AvbdEngine::new(Vec3::ZERO);
    let mut coords = Vec::with_capacity(64);
    for gx in 0..8 {
        for gz in 0..8 {
            coords.push(Vec3::new(gx as f32 * 0.72, 0.5, gz as f32 * 0.72));
        }
    }
    for step in 0..64 {
        let pos = coords[(step * 29 + 7) % 64];
        chain.add_body(RigidBody::new_sphere(pos, 0.5, 1.0));
    }
    let cases = [
        (
            "dense 6x6x6 mixed lattice",
            dense,
            dense_bodies,
            256usize,
            4096usize,
        ),
        ("near-capacity 8x8 clumps", chain, 64, 64, 256),
    ];
    for (label, mut engine, bodies, max_bodies, max_pairs) in cases {
        // Fresh solver: no previous count, so the window is the initial one.
        let solver = GpuPairDiscovery::new(device.clone(), queue.clone(), max_bodies, max_pairs)
            .expect("solver");
        engine.ensure_scratch();
        let input = engine.gpu_pair_stage_input().expect("supported scene");
        let out = solver
            .discover(&input)
            .unwrap_or_else(|e| panic!("{label}: device discovery failed: {e}"));
        let window = initial_readback_window(bodies).min(max_pairs);
        assert!(
            out.pairs.len() > window,
            "{label}: {} discoveries do not exceed the initial window {window}, tail path not taken",
            out.pairs.len()
        );
        let cpu_pairs = engine.raw_discovered_pairs();
        assert_eq!(out.pairs.len(), cpu_pairs.len(), "{label}: pair count");
        // The tail call itself must reproduce the CPU endpoints in order.
        let tail_endpoints: Vec<(usize, usize)> = out
            .pairs
            .iter()
            .map(|p| (p.ia as usize, p.ib as usize))
            .collect();
        let cpu_endpoints: Vec<(usize, usize)> = cpu_pairs.iter().map(|p| (p.ia, p.ib)).collect();
        assert_eq!(
            tail_endpoints, cpu_endpoints,
            "{label}: tail-path endpoints differ from CPU"
        );
        for w in out.pairs.windows(2) {
            assert!(
                (w[0].ia, w[0].ib) < (w[1].ia, w[1].ib),
                "{label}: tail path broke canonical order"
            );
        }
        // The solver now knows the count, so the second call uses the adapted
        // window; full parity (normals, gaps, levers) against the CPU.
        assert_pair_parity(&mut engine, &solver, label);

        // Fresh solver again, this time through the engine step, so the tail
        // result also goes through the GPU merge.
        let solver = Arc::new(
            GpuPairDiscovery::new(device.clone(), queue.clone(), max_bodies, max_pairs)
                .expect("solver"),
        );
        let mut gpu = engine.clone();
        gpu.set_gpu_pair_discovery(Some(solver));
        let mut cpu = engine.clone();
        cpu.step(1.0 / 60.0);
        gpu.step(1.0 / 60.0);
        assert_eq!(gpu.gpu_pair_stats().device_steps, 1, "{label}: device step");
        assert_eq!(
            gpu.gpu_pair_stats().fallback_steps,
            0,
            "{label}: no fallback"
        );
        assert_trajectory_parity(&cpu, &gpu, 0, 3e-4);
    }
}

/// Canonical-order contract: `GpuPairDiscovery::discover` returns pairs
/// strictly ascending by `(ia, ib)`, and the GPU merge consumes them without
/// re-sorting, so the stored pair order after a device step must equal the
/// CPU reference order. Covers a fresh solver (initial window, tail path on
/// the dense lattice) and a repeat call (adapted window).
#[test]
fn device_discoveries_keep_canonical_order_through_merge() {
    let Some((device, queue)) = device() else {
        return;
    };
    let solver = Arc::new(GpuPairDiscovery::new(device, queue, 256, 4096).expect("solver"));
    let mut cpu = build_dense_lattice(6, true);
    let mut gpu = build_dense_lattice(6, true);
    gpu.set_gpu_pair_discovery(Some(solver.clone()));
    for step in 0..3 {
        cpu.ensure_scratch();
        let input = cpu.gpu_pair_stage_input().expect("supported scene");
        let out = solver.discover(&input).expect("device discovery");
        assert!(
            out.pairs.len() > 1,
            "step {step}: scene must discover pairs"
        );
        for w in out.pairs.windows(2) {
            assert!(
                (w[0].ia, w[0].ib) < (w[1].ia, w[1].ib),
                "step {step}: discover output not strictly canonical: ({},{}) before ({},{})",
                w[0].ia,
                w[0].ib,
                w[1].ia,
                w[1].ib
            );
        }
        cpu.step(1.0 / 60.0);
        gpu.step(1.0 / 60.0);
        assert_eq!(gpu.gpu_pair_stats().device_steps, step as u64 + 1);
        assert_eq!(gpu.gpu_pair_stats().fallback_steps, 0);
        let order_cpu: Vec<(usize, usize)> = cpu.pairs.iter().map(|p| (p.a, p.b)).collect();
        let order_gpu: Vec<(usize, usize)> = gpu.pairs.iter().map(|p| (p.a, p.b)).collect();
        assert!(!order_cpu.is_empty(), "step {step}: stored pairs expected");
        assert_eq!(
            order_gpu, order_cpu,
            "step {step}: stored pair order after GPU merge differs from CPU"
        );
    }
}
