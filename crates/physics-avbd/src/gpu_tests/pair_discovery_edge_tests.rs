//! Edge-case parity tests for device broadphase/narrowphase pair discovery:
//! near-capacity bitonic sort, collision layers/masks, pin joints exceeding
//! `max_bodies`, `remove_body` remapping, and dense-cell overflow fallback.

use std::sync::Arc;

use glam::Vec3;
use ornis_physics_core::body::BodyHandle;
use ornis_physics_core::body::RigidBody;
use ornis_physics_core::engine::PhysicsEngine;
use ornis_physics_gpu_avbd::GpuPairDiscovery;

use super::pair_discovery_tests::{assert_pair_parity, assert_trajectory_parity, device};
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

/// B2: bitonic sort must include the final `k_shift = log2` stage so dense
/// scenes whose pair count exceeds half of `sort_capacity` return canonically
/// ordered pairs with no sentinel leaking into the live prefix, for both
/// power-of-two and non-power-of-two `max_pairs`.
#[test]
fn bitonic_sort_near_capacity_power_of_two_and_non_power_of_two() {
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
        "expected >128 and <=256 pairs to stress the final bitonic stage, got {}",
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
            &format!("bitonic max_pairs={max_pairs}"),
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
    assert_eq!(gpu.gpu_pair_device_steps(), 10);
    assert_eq!(gpu.gpu_pair_fallback_steps(), 0);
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
    assert_eq!(gpu.gpu_pair_device_steps(), 30);
    assert_eq!(gpu.gpu_pair_fallback_steps(), 0);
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
    assert_eq!(gpu.gpu_pair_device_steps(), 0);
    assert_eq!(gpu.gpu_pair_fallback_steps(), 1);
    assert_eq!(
        gpu.gpu_pair_last_fallback_reason(),
        Some(GpuPairFallbackReason::Overflow)
    );
    assert_trajectory_parity(&cpu, &gpu, 0, 1e-7);
}
