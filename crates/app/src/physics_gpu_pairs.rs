//! Lazy attachment of calibrated adaptive GPU broadphase pair discovery.
//!
//! The render context owns the game's
//! [`ornis_render::gpu_resources::GpuDevice`]/[`ornis_render::gpu_resources::GpuQueue`]
//! ECS resources and is built after the
//! [`crate::physics_runtime::PhysicsRuntime`], so the pair generator cannot be
//! attached at world construction. This fixed-plan system mirrors
//! [`crate::ragdoll_gpu`]: once the device resources exist it builds the
//! `GpuPairDiscovery` on the AVBD solver in calibrated `Auto` mode. The
//! attachment registers the real `physics.pair_discovery` benchmark with the
//! global calibration manager, so a cached result is used by the next physics
//! step and a missing one is measured on a later loading screen.
//!
//! Without a renderer (headless tests, editor-only mode) or on the SI rollback
//! ([`crate::physics_runtime::GAME_SOLVER_KIND`]) the system no-ops and physics
//! stays on CPU.

use std::sync::Mutex;

use ornis_core::{Engine, Resources, System, SystemAccess};
use ornis_render::gpu_resources::{GpuDevice, GpuQueue};

use crate::physics_runtime::PhysicsRuntime;

/// Registers the one-shot attachment system ahead of `physics_step`.
pub(crate) fn install(engine: &mut Engine) {
    engine
        .fixed_schedule_mut()
        .add_system(GpuPairDiscoveryAttach);
    // The first fixed tick that has a device attaches before stepping, so the
    // very next pair-discovery pass already runs in `Auto`.
    let _ = engine
        .fixed_schedule_mut()
        .try_order_before("gpu_pair_discovery_attach", "physics_step");
}

/// Fixed-plan system: attach adaptive GPU pair discovery once a device exists.
pub struct GpuPairDiscoveryAttach;

impl System for GpuPairDiscoveryAttach {
    fn name(&self) -> &'static str {
        "gpu_pair_discovery_attach"
    }

    fn access(&self) -> SystemAccess {
        SystemAccess::new()
            .reads::<GpuDevice>()
            .reads::<GpuQueue>()
            .writes::<Mutex<PhysicsRuntime>>()
    }

    fn run(&self, resources: &Resources) {
        let (Some(device), Some(queue), Some(runtime_resource)) = (
            resources.get::<GpuDevice>(),
            resources.get::<GpuQueue>(),
            resources.get::<Mutex<PhysicsRuntime>>(),
        ) else {
            return;
        };
        let mut runtime = runtime_resource
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        match runtime.ensure_gpu_pair_discovery(&device.0, &queue.0) {
            Ok(true) => eprintln!("ornis: adaptive GPU pair discovery attached (Auto)"),
            Ok(false) => {}
            Err(error) => {
                eprintln!("ornis: GPU pair discovery unavailable, broadphase stays on CPU: {error}")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;
    use ornis_assets::scene::TransformDesc;
    use ornis_physics::RigidBody;
    use ornis_render::gpu_resources::{GpuDevice, GpuQueue};

    const FLOOR_HALF: Vec3 = Vec3::new(20.0, 0.5, 20.0);

    fn insert_body(engine: &mut Engine, body: RigidBody, translation: Vec3) {
        let entity = engine
            .world_mut()
            .store_mut()
            .expect("world store")
            .create_entity();
        let store = engine.world_mut().store_mut().expect("world store");
        store.insert(entity, body);
        store.insert(entity, TransformDesc::from_translation(translation));
    }

    /// The app now really connects calibrated `Auto` pair discovery to the
    /// game physics: once the render device exists, the fixed-plan attachment
    /// system builds the generator on the AVBD runtime and the game's physics
    /// step runs the adaptive path (not the detached default). A tiny supported
    /// scene never overflows, so there are no fallback steps.
    #[test]
    fn game_physics_gets_adaptive_pair_discovery_from_the_render_device() {
        let Some((device, queue)) = ornis_render::try_headless_device() else {
            eprintln!("SKIPPED: no headless wgpu adapter");
            return;
        };
        if device.limits().max_storage_buffers_per_shader_stage < 8 {
            eprintln!("SKIPPED: device lacks the pair-discovery storage buffers");
            return;
        }

        let mut engine = Engine::new();
        // Static floor plus a few dynamic spheres, all with transform lanes so
        // `physics_sync_in` binds them into the AVBD runtime.
        insert_body(
            &mut engine,
            RigidBody::new_box(Vec3::new(0.0, -0.5, 0.0), FLOOR_HALF, 0.0),
            Vec3::new(0.0, -0.5, 0.0),
        );
        for index in 0..6 {
            let x = (index as f32 - 2.5) * 1.5;
            insert_body(
                &mut engine,
                RigidBody::new_sphere(Vec3::new(x, 3.0, 0.0), 0.5, 1.0),
                Vec3::new(x, 3.0, 0.0),
            );
        }
        crate::physics_runtime::install_physics(&mut engine, Vec3::new(0.0, -9.81, 0.0));
        engine.world_mut().insert(GpuDevice(device));
        engine.world_mut().insert(GpuQueue(queue));

        for _ in 0..5 {
            engine.run_fixed_step();
        }

        let runtime_resource = engine
            .world()
            .resources()
            .get::<Mutex<PhysicsRuntime>>()
            .expect("physics runtime");
        let runtime = runtime_resource.lock().expect("runtime lock");
        assert!(
            runtime.gpu_pairs_attached(),
            "attachment system must connect the adaptive generator"
        );
        let stats = runtime
            .gpu_pair_discovery_stats()
            .expect("pair stats after attach");
        assert_eq!(
            stats.fallback_steps, 0,
            "small supported scene must not fall back: {stats:?}"
        );
        assert_ne!(
            stats.last_choice,
            ornis_physics::avbd::PairDiscoveryChoice::DetachedCpu,
            "a game physics step must run the adaptive path: {stats:?}"
        );
    }
}
