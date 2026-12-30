//! Engine-level tests for adaptive CPU/device pair discovery.

use std::sync::Arc;
use std::time::Instant;

use glam::Vec3;
use ornis_physics_core::body::RigidBody;
use ornis_physics_core::engine::PhysicsEngine;
use ornis_physics_gpu_avbd::GpuPairDiscovery;

use super::pair_discovery_tests::{assert_trajectory_parity, device};
use crate::{AvbdEngine, PairDiscoveryChoice};

const SIDE: usize = 16;

/// Sphere lattice: spacing 0.95 gives a dense 3D scene; spacing 5.0 separates
/// every body, spacing 1.7 leaves only sparse near pairs.
fn lattice(spacing: f32) -> AvbdEngine {
    let mut engine = AvbdEngine::new(Vec3::ZERO);
    for z in 0..SIDE {
        for y in 0..SIDE {
            for x in 0..SIDE {
                engine.add_body(RigidBody::new_sphere(
                    Vec3::new(x as f32, y as f32, z as f32) * spacing,
                    0.5,
                    1.0,
                ));
            }
        }
    }
    engine
}

/// Place a prefix of the lattice densely and isolate the remaining bodies.
fn rearrange(cpu: &mut AvbdEngine, auto: &mut AvbdEngine, dense: usize, spacing: f32) {
    for (i, (a, b)) in cpu
        .bodies
        .iter_mut()
        .zip(auto.bodies.iter_mut())
        .enumerate()
    {
        let pos = if i < dense {
            Vec3::new(
                (i % SIDE) as f32,
                ((i / SIDE) % SIDE) as f32,
                (i / (SIDE * SIDE)) as f32,
            ) * spacing
        } else {
            Vec3::new(1_000.0 + i as f32 * 5.0, 0.0, 0.0)
        };
        a.position = pos;
        b.position = pos;
        a.velocity = Vec3::ZERO;
        b.velocity = Vec3::ZERO;
    }
}

fn assert_same_contacts(cpu: &AvbdEngine, auto: &AvbdEngine, label: &str) {
    let a: Vec<(usize, usize)> = cpu.pairs.iter().map(|p| (p.a, p.b)).collect();
    let b: Vec<(usize, usize)> = auto.pairs.iter().map(|p| (p.a, p.b)).collect();
    assert_eq!(a, b, "{label}: contact pairs");
    assert_eq!(cpu.prev_trigger, auto.prev_trigger, "{label}: triggers");
    for (p, q) in cpu.pairs.iter().zip(&auto.pairs) {
        assert!(
            (p.n - q.n).length() < 1e-4,
            "{label}: normal ({}, {})",
            p.a,
            p.b
        );
    }
}

fn both_pass(
    cpu: &mut AvbdEngine,
    auto: &mut AvbdEngine,
    expected: PairDiscoveryChoice,
    label: &str,
) {
    let cpu_triggers = cpu.generate_pairs();
    let auto_triggers = auto.generate_pairs_gpu_or_cpu();
    assert_eq!(cpu_triggers, auto_triggers, "{label}: trigger result");
    assert_eq!(auto.gpu_pair_stats().last_choice, expected, "{label}");
    assert_same_contacts(cpu, auto, label);
}

/// Keep exactly the requested number of bodies, all placed in a dense lattice.
fn resize_dense(engine: &mut AvbdEngine, count: usize) {
    use ornis_physics_core::body::BodyHandle;
    while engine.bodies.len() > count {
        let last = engine.bodies.len() - 1;
        engine.remove_body(BodyHandle::from(last));
    }
    while engine.bodies.len() < count {
        let i = engine.bodies.len();
        let pos = Vec3::new(
            (i % SIDE) as f32,
            ((i / SIDE) % SIDE) as f32,
            (i / (SIDE * SIDE)) as f32,
        ) * 0.95;
        engine.add_body(RigidBody::new_sphere(pos, 0.5, 1.0));
    }
    engine.ensure_scratch();
}

/// Count discovered pairs without changing the engine's pair state.
fn discovered(engine: &mut AvbdEngine, dense: usize) -> usize {
    let mut probe = engine.clone();
    resize_dense(&mut probe, dense);
    probe.raw_discovered_pairs().len()
}

/// Run a switching test in a rayon pool where the attached adapter actually
/// switches to the device. A software adapter with many rayon threads keeps
/// every measured scene up to 4 096 bodies on the CPU.
fn in_switching_pool(test: impl FnOnce() + Send) {
    let Some((device, _)) = device() else {
        return;
    };
    let software = device.adapter_info().device_type == wgpu::DeviceType::Cpu;
    drop(device);
    if software {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(1)
            .build()
            .unwrap();
        pool.install(test);
    } else {
        test();
    }
}

#[test]
fn adaptive_discovery_switches_both_ways_and_matches_cpu() {
    in_switching_pool(check_switches_both_ways);
}

fn check_switches_both_ways() {
    let Some((device, queue)) = device() else {
        return;
    };
    let solver =
        Arc::new(GpuPairDiscovery::new(device, queue, SIDE * SIDE * SIDE, 50_000).expect("solver"));
    let mut cpu = lattice(5.0);
    let mut auto = lattice(5.0);
    cpu.ensure_scratch();
    auto.ensure_scratch();
    auto.set_adaptive_gpu_pair_discovery(solver);

    let full = SIDE * SIDE * SIDE;
    both_pass(
        &mut cpu,
        &mut auto,
        PairDiscoveryChoice::InitialCpu,
        "initial",
    );
    rearrange(&mut cpu, &mut auto, full, 5.0);
    both_pass(
        &mut cpu,
        &mut auto,
        PairDiscoveryChoice::SparseCpu,
        "separated",
    );

    rearrange(&mut cpu, &mut auto, full, 0.95);
    // One pass of delay: the previous pass was still separated.
    both_pass(
        &mut cpu,
        &mut auto,
        PairDiscoveryChoice::SparseCpu,
        "compressed, previous sparse",
    );
    both_pass(
        &mut cpu,
        &mut auto,
        PairDiscoveryChoice::DenseDevice,
        "dense",
    );
    assert_eq!(auto.gpu_pair_stats().device_steps, 1);

    rearrange(&mut cpu, &mut auto, full, 5.0);
    both_pass(
        &mut cpu,
        &mut auto,
        PairDiscoveryChoice::DenseDevice,
        "expanded, previous dense",
    );
    both_pass(
        &mut cpu,
        &mut auto,
        PairDiscoveryChoice::SparseCpu,
        "sparse again",
    );

    let stats = auto.gpu_pair_stats();
    assert_eq!(stats.adaptive_switches, 2);
    assert_eq!(stats.fallback_steps, 0);
    assert_eq!(stats.device_steps, 2);
    assert_eq!(stats.adaptive_cpu_steps, 4);

    // Full simulation steps across a switch keep trajectory parity.
    rearrange(&mut cpu, &mut auto, full, 0.95);
    for step in 0..3 {
        cpu.step(1.0 / 60.0);
        auto.step(1.0 / 60.0);
        assert_trajectory_parity(&cpu, &auto, step, 3e-4);
        assert_same_contacts(&cpu, &auto, "simulation step");
    }
    assert!(auto.gpu_pair_stats().last_choice.is_device());
}

/// Find the first dense prefix whose discovered pair count reaches target.
fn search(engine: &mut AvbdEngine, target: usize) -> usize {
    let mut low = 1usize;
    let mut high = SIDE * SIDE * SIDE;
    while low < high {
        let mid = low + (high - low) / 2;
        if discovered(engine, mid) < target {
            low = mid + 1;
        } else {
            high = mid;
        }
    }
    low
}

struct BoundaryState {
    expected_device: bool,
}

fn check_boundary_pass(
    state: &mut BoundaryState,
    engines: (&mut AvbdEngine, &mut AvbdEngine),
    thresholds: (usize, usize),
    label: &str,
) {
    let (cpu, auto) = engines;
    let (to_cpu, to_gpu) = thresholds;
    let previous = auto.gpu_pair_stats().last_adaptive_pairs as usize;
    let cpu_triggers = cpu.generate_pairs();
    let auto_triggers = auto.generate_pairs_gpu_or_cpu();
    assert_eq!(cpu_triggers, auto_triggers, "{label}");
    assert_same_contacts(cpu, auto, label);
    if previous >= to_gpu {
        state.expected_device = true;
    } else if previous < to_cpu {
        state.expected_device = false;
    }
    let choice = auto.gpu_pair_stats().last_choice;
    assert_eq!(
        choice.is_device(),
        state.expected_device,
        "{label}: {choice:?}"
    );
}

#[test]
fn adaptive_discovery_stays_on_cpu_with_parallel_software_adapter() {
    let Some((device, queue)) = device() else {
        return;
    };
    let solver =
        Arc::new(GpuPairDiscovery::new(device, queue, SIDE * SIDE * SIDE, 50_000).expect("solver"));
    let software = solver.software_adapter();
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(8)
        .build()
        .unwrap();
    pool.install(|| {
        let mut cpu = lattice(0.95);
        let mut auto = lattice(0.95);
        cpu.ensure_scratch();
        auto.ensure_scratch();
        auto.set_adaptive_gpu_pair_discovery(solver);
        both_pass(
            &mut cpu,
            &mut auto,
            PairDiscoveryChoice::InitialCpu,
            "parallel initial",
        );
        let expected = if software {
            PairDiscoveryChoice::SoftwareCpu
        } else {
            PairDiscoveryChoice::DenseDevice
        };
        both_pass(&mut cpu, &mut auto, expected, "parallel dense");

        // 1 000 spheres: after removing the per-candidate allocations, both
        // adapters are faster on the CPU.
        resize_dense(&mut cpu, 1_000);
        resize_dense(&mut auto, 1_000);
        let _ = cpu.generate_pairs();
        let _ = auto.generate_pairs_gpu_or_cpu();
        let expected = if software {
            PairDiscoveryChoice::SoftwareCpu
        } else {
            PairDiscoveryChoice::SmallCpu
        };
        both_pass(&mut cpu, &mut auto, expected, "parallel 1000 spheres");
    });
}

#[test]
fn adaptive_discovery_matches_cpu_around_hysteresis_thresholds() {
    in_switching_pool(check_hysteresis_thresholds);
}

fn check_hysteresis_thresholds() {
    let Some((device, queue)) = device() else {
        return;
    };
    let solver =
        Arc::new(GpuPairDiscovery::new(device, queue, SIDE * SIDE * SIDE, 50_000).expect("solver"));
    let (to_cpu, to_gpu) = crate::gpu_pairs::test_thresholds(solver.software_adapter())
        .expect("switching pool uses the device");
    let mut cpu = lattice(0.95);
    let mut auto = lattice(0.95);
    cpu.ensure_scratch();
    auto.ensure_scratch();
    auto.set_adaptive_gpu_pair_discovery(solver);

    let lower = search(&mut cpu, to_cpu);
    let upper = search(&mut cpu, to_gpu);

    both_pass(
        &mut cpu,
        &mut auto,
        PairDiscoveryChoice::InitialCpu,
        "boundary initial dense",
    );
    let mut state = BoundaryState {
        expected_device: false,
    };
    let sequence = [
        lower - 1,
        lower,
        upper - 1,
        upper,
        upper - 1,
        lower,
        lower - 1,
        upper,
    ];
    for (index, dense) in sequence.into_iter().enumerate() {
        resize_dense(&mut cpu, dense);
        resize_dense(&mut auto, dense);
        // The first pass records this arrangement; following ones decide
        // using that record.
        for pass in 0..3 {
            let label = format!("boundary pass {index}.{pass}, dense {dense}");
            check_boundary_pass(&mut state, (&mut cpu, &mut auto), (to_cpu, to_gpu), &label);
        }
    }
    let stats = auto.gpu_pair_stats();
    assert!(stats.device_steps > 0 && stats.adaptive_cpu_steps > 0);
    assert!(stats.adaptive_switches >= 3);
    assert_eq!(stats.fallback_steps, 0);
}

pub(super) fn measure_auto_pairs(
    cpu: &mut AvbdEngine,
    solver: &Arc<GpuPairDiscovery>,
    scene: (usize, &str, &[(u32, u32)]),
    iterations: usize,
) {
    let (n, label, contacts_cpu) = scene;
    cpu.set_adaptive_gpu_pair_discovery(solver.clone());
    // The first adaptive pass bootstraps on CPU; measure steady state.
    let _ = cpu.generate_pairs_gpu_or_cpu();
    let auto_choice = {
        let _ = cpu.generate_pairs_gpu_or_cpu();
        cpu.gpu_pair_stats().last_choice
    };
    let auto_contacts: Vec<(u32, u32)> =
        cpu.pairs.iter().map(|p| (p.a as u32, p.b as u32)).collect();
    assert_eq!(
        auto_contacts, contacts_cpu,
        "A/B {n} {label}: auto contact pair order"
    );
    let mut auto_times = Vec::new();
    for _ in 0..iterations {
        let start = Instant::now();
        let _ = cpu.generate_pairs_gpu_or_cpu();
        auto_times.push(start.elapsed().as_secs_f64() * 1000.0);
    }
    assert_eq!(
        cpu.gpu_pair_stats().fallback_steps,
        0,
        "A/B {n} {label}: unexpected auto fallback"
    );
    assert_eq!(
        cpu.gpu_pair_stats().last_choice,
        auto_choice,
        "A/B {n} {label}: auto path must be stable"
    );
    cpu.set_gpu_pair_discovery(None);
    auto_times.sort_by(f64::total_cmp);
    eprintln!(
        "A/B-auto {n} bodies {label}: auto median {:.3} ms (min {:.3}), path {:?}",
        auto_times[iterations / 2],
        auto_times[0],
        auto_choice
    );
}
