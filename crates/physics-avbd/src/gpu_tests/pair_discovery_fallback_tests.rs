//! Engine-level test for adaptive hysteresis after a device fallback.

use std::sync::Arc;

use glam::Vec3;
use ornis_physics_core::Shape;
use ornis_physics_core::body::{BodyHandle, RigidBody};
use ornis_physics_core::engine::PhysicsEngine;
use ornis_physics_gpu_avbd::GpuPairDiscovery;

use super::pair_discovery_tests::{build_dense_lattice, device};
use crate::{AvbdEngine, GpuPairFallbackReason, PairDiscoveryChoice as C};

struct Scene {
    cpu: AvbdEngine,
    auto: AvbdEngine,
    positions: Vec<Vec3>,
}

impl Scene {
    fn new(side: usize) -> Option<Self> {
        let (device, queue) = device()?;
        let mut cpu = build_dense_lattice(side, false);
        cpu.ensure_scratch();
        let positions = cpu.bodies.iter().map(|b| b.position).collect();
        let n = cpu.bodies.len();
        let solver = Arc::new(GpuPairDiscovery::new(device, queue, n + 1, n * 10).expect("solver"));
        let mut auto = cpu.clone();
        auto.set_adaptive_gpu_pair_discovery(solver);
        auto.gpu_pair_state.inject_test_calibration(true);
        Some(Self {
            cpu,
            auto,
            positions,
        })
    }

    /// Keep only a prefix of the dense lattice.
    fn prefix(&mut self, count: usize) {
        for engine in [&mut self.cpu, &mut self.auto] {
            Self::resize(engine, &self.positions, count);
        }
    }

    fn resize(engine: &mut AvbdEngine, positions: &[Vec3], count: usize) {
        while engine.bodies.len() > count {
            let last = engine.bodies.len() - 1;
            engine.remove_body(BodyHandle::from(last));
        }
        while engine.bodies.len() < count {
            let pos = positions[engine.bodies.len()];
            engine.add_body(RigidBody::new_sphere(pos, 0.5, 1.0));
        }
        engine.ensure_scratch();
    }

    /// Arrange the scene so that it discovers at least the target pair count.
    fn target(&mut self, pairs: usize) {
        let mut low = 0;
        let mut high = self.positions.len();
        let mut probe = self.cpu.clone();
        while low < high {
            let mid = low + (high - low) / 2;
            Self::resize(&mut probe, &self.positions, mid);
            if probe.raw_discovered_pairs().len() < pairs {
                low = mid + 1;
            } else {
                high = mid;
            }
        }
        self.prefix(low);
    }

    fn pass(&mut self, expected: C, label: &str) {
        let cpu = self.cpu.generate_pairs();
        let auto = self.auto.generate_pairs_gpu_or_cpu();
        assert_eq!(cpu, auto, "{label}: triggers");
        assert_eq!(
            self.auto.gpu_pair_stats().last_choice,
            expected,
            "{label}: previous/current recorded pairs {}",
            self.auto.gpu_pair_stats().last_adaptive_pairs
        );
        let a: Vec<_> = self.cpu.pairs.iter().map(|p| (p.a, p.b)).collect();
        let b: Vec<_> = self.auto.pairs.iter().map(|p| (p.a, p.b)).collect();
        assert!(
            a == b,
            "{label}: contacts differ ({} vs {} pairs)",
            a.len(),
            b.len()
        );
    }
}

#[test]
fn adaptive_engine_fallback_resets_hysteresis() {
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .build()
        .unwrap();
    pool.install(check_fallback_resets_hysteresis);
}

fn check_fallback_resets_hysteresis() {
    let Some(mut scene) = Scene::new(10) else {
        return;
    };
    scene.pass(C::InitialCpu, "initial");
    scene.pass(C::DenseDevice, "dense");

    scene.target(1_650);
    // An unsupported capsule triggers a device fallback on the current pass.
    let original = scene.auto.bodies[0].shape.clone();
    scene.auto.bodies[0].shape = Shape::Capsule {
        radius: 0.5,
        half_height: 0.0,
    };
    scene.cpu.bodies[0].shape = scene.auto.bodies[0].shape.clone();
    scene.cpu.generate_pairs();
    scene.auto.generate_pairs_gpu_or_cpu();
    let stats = scene.auto.gpu_pair_stats();
    // The device was not tried: this is an unavailable path, not a fallback.
    assert_eq!(stats.last_choice, C::UnavailableCpu);
    assert_eq!(
        stats.last_fallback_reason,
        Some(GpuPairFallbackReason::UnsupportedShape)
    );
    assert_eq!((stats.fallback_steps, stats.unavailable_steps), (0, 1));
    let pairs = stats.last_adaptive_pairs;
    assert!((1_392..1_938).contains(&pairs), "{pairs}");
    assert!(
        pairs * 100 >= scene.auto.bodies.len() as u64 * 139,
        "{pairs}"
    );

    scene.auto.bodies[0].shape = original.clone();
    scene.cpu.bodies[0].shape = original;
    scene.pass(C::DeferredCpu, "hysteresis after fallback");
    scene.pass(C::HysteresisCpu, "still hysteresis");
    assert_eq!(scene.auto.gpu_pair_stats().fallback_steps, 0);
    scene
        .auto
        .fallback_gpu_pairs_to_cpu(GpuPairFallbackReason::Dispatch);
    assert_eq!(scene.auto.gpu_pair_stats().last_choice, C::FallbackCpu);
    scene.pass(C::DeferredCpu, "actual device failure");
    assert_eq!(scene.auto.gpu_pair_stats().fallback_steps, 1);

    scene.prefix(scene.positions.len());
    scene.pass(C::HysteresisCpu, "record restored dense lattice");
    scene.pass(C::DenseDevice, "upper threshold restores device");
    assert_eq!(scene.auto.gpu_pair_stats().fallback_steps, 1);
}
