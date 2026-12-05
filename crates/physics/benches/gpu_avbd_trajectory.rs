//! GPU AVBD device-sweep bench: per-step cost of the CSR sweep on device
//! against the CPU AVBD reference for the same scene.
//!
//! ```text
//! cargo bench -p ornis-physics --features gpu --bench gpu_avbd_trajectory
//! ORNIS_AVBD_STACKS=4 ORNIS_AVBD_PER_STACK=8 cargo bench ...
//! ```
//!
//! Without an adapter prints a note and exits zero; `ORNIS_REQUIRE_GPU=1`
//! makes a missing adapter a failure.
//!
//! The measured quantity is deliberately narrow: **one primal sweep** of the
//! staged scene, CPU versus one `cs_main_multi` dispatch. That is the unit the
//! rung-3 iteration runs `ITERS` times, so it is where the CSR row index has to
//! pay off — a body touching only its own rows, not scanning the scene.

fn main() {
    work::entry();
}

mod work {
    use glam::Vec3;
    use ornis_physics::avbd::AvbdEngine;
    use ornis_physics::gpu::WgpuAvbdMultiSolver;
    use ornis_physics::{PhysicsEngine, RigidBody};
    use std::sync::Arc;
    use std::time::Instant;

    /// Box half-extent.
    /// Smallest power-of-two buffer capacity the solver allocates.
    const MIN_CAP: usize = 64;
    const HALF: f32 = 0.4;
    /// Half of a unit floor thickness: the ground box top sits at y = -0.5.
    const GROUND_HALF: f32 = 0.5;
    /// Stack pitch along x: wider than a box so neighbours do not touch.
    const STACK_PITCH: f32 = 1.2;
    /// Ground box extent.
    const GROUND: Vec3 = Vec3::new(8.0, GROUND_HALF, 8.0);
    const GRAVITY_Y: f32 = -9.81;
    const DT: f32 = 1.0 / 60.0;
    const STEPS: usize = 120;
    /// Steps to run before timing: the first ones touch cold caches.
    const WARMUP_STEPS: usize = 5;
    /// AVBD iterations per step, same count as the CPU `ITERS`.
    const ITERS: u32 = 10;
    const MS_PER_SEC: f64 = 1e3;
    const DEFAULT_STACKS: usize = 4;
    const DEFAULT_PER_STACK: usize = 8;

    fn env_usize(key: &str, default: usize) -> usize {
        std::env::var(key)
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(default)
    }

    fn build(stacks: usize, per_stack: usize) -> AvbdEngine {
        let mut e = AvbdEngine::new(Vec3::new(0.0, GRAVITY_Y, 0.0));
        e.add_body(RigidBody::new_box(
            Vec3::new(0.0, -GROUND_HALF, 0.0),
            GROUND,
            0.0,
        ));
        for s in 0..stacks {
            let x = (s as f32) * STACK_PITCH - (stacks as f32 * (STACK_PITCH / 2.0));
            for i in 0..per_stack {
                e.add_body(RigidBody::new_box(
                    Vec3::new(x, HALF + i as f32 * (2.0 * HALF), 0.0),
                    Vec3::splat(HALF),
                    1.0,
                ));
            }
        }
        e
    }

    fn create_device() -> Option<(Arc<wgpu::Device>, Arc<wgpu::Queue>)> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            flags: wgpu::InstanceFlags::empty(),
            memory_budget_thresholds: Default::default(),
            backend_options: Default::default(),
            display: None,
        });
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            force_fallback_adapter: false,
            compatible_surface: None,
            apply_limit_buckets: false,
        }))
        .ok()?;
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("ornis-physics gpu avbd bench"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::downlevel_defaults(),
            experimental_features: wgpu::ExperimentalFeatures::disabled(),
            memory_hints: wgpu::MemoryHints::Performance,
            trace: wgpu::Trace::Off,
        }))
        .ok()?;
        Some((Arc::new(device), Arc::new(queue)))
    }

    pub fn entry() {
        let stacks = env_usize("ORNIS_AVBD_STACKS", DEFAULT_STACKS);
        let per_stack = env_usize("ORNIS_AVBD_PER_STACK", DEFAULT_PER_STACK);
        let require_gpu = std::env::var("ORNIS_REQUIRE_GPU").is_ok();

        let Some((device, queue)) = create_device() else {
            eprintln!("gpu_avbd_trajectory: no wgpu adapter");
            if require_gpu {
                std::process::exit(1);
            }
            return;
        };

        let n_bodies = 1 + stacks * per_stack;

        // CPU reference: the whole step, which is what the engine runs.
        let mut cpu = build(stacks, per_stack);
        // Warm up (first steps hit cold caches).
        for _ in 0..WARMUP_STEPS {
            cpu.step(DT);
        }
        let t = Instant::now();
        for _ in 0..STEPS {
            cpu.step(DT);
        }
        let cpu_ms = t.elapsed().as_secs_f64() * MS_PER_SEC / STEPS as f64;

        // GPU: one staged primal sweep per "iteration" of the same scene, which
        // is the unit the device solver repeats. Staged once from the current
        // CPU state, so both sides solve the same system.
        let (systems, rows) = cpu.gpu_avbd_multi_systems(DT);
        assert_eq!(systems.len(), n_bodies, "one system per body");
        let max_bodies = n_bodies.next_power_of_two().max(MIN_CAP);
        let max_rows = rows.len().next_power_of_two().max(MIN_CAP);
        let device2 = device.clone();
        let queue2 = queue.clone();
        let solver = WgpuAvbdMultiSolver::new(device, queue, max_bodies, max_rows);
        assert!(solver.runs_on_device(), "multi solver must dispatch");
        solver.upload(&systems, &rows);
        solver.solve(systems.len() as u32, DT);
        let _ = solver.try_download().expect("warmup download");

        let t = Instant::now();
        for _ in 0..STEPS {
            solver.solve(systems.len() as u32, DT);
            let _ = solver.try_download().expect("download must map");
        }
        let gpu_ms = t.elapsed().as_secs_f64() * MS_PER_SEC / STEPS as f64;

        // Batched: the same number of sweeps in ONE submission per step, which
        // is the shape a device-resident loop has (no per-iteration round trip).
        let iters = ITERS;
        solver.solve_iterations(systems.len() as u32, DT, iters);
        let t = Instant::now();
        for _ in 0..STEPS {
            solver.solve_iterations(systems.len() as u32, DT, iters);
            let _ = solver.try_download().expect("download must map");
        }
        let gpu_batch_ms = t.elapsed().as_secs_f64() * MS_PER_SEC / STEPS as f64;

        println!("scene: {stacks}x{per_stack} boxes, {n_bodies} bodies, {STEPS} steps");
        println!("rows staged: {}", rows.len());
        println!("CPU AVBD step: {cpu_ms:.3} ms/step");
        println!("GPU CSR sweep (dispatch+readback): {gpu_ms:.3} ms/sweep");
        println!(
            "GPU {iters}-iteration batch (1 submit/iter-set): {gpu_batch_ms:.3} ms, \
             {:.3} ms/sweep",
            gpu_batch_ms / f64::from(iters)
        );
        println!("ratio (gpu/cpu): {:.2}x", gpu_ms / cpu_ms.max(1e-9));

        // End-to-end: the same scene stepped through the engine with the rung-3
        // solver attached, so the number includes staging, dispatch, readback
        // and the host dual update — what a user actually pays per step.
        let mut engine_gpu = build(stacks, per_stack);
        let n = engine_gpu.body_count();
        engine_gpu.set_gpu_multi_solver(Some(std::sync::Arc::new(WgpuAvbdMultiSolver::new(
            device2,
            queue2,
            n.next_power_of_two().max(MIN_CAP),
            (rows.len().max(64)).next_power_of_two(),
        ))));
        for _ in 0..WARMUP_STEPS {
            engine_gpu.step(DT);
        }
        let t = Instant::now();
        for _ in 0..STEPS {
            engine_gpu.step(DT);
        }
        let engine_gpu_ms = t.elapsed().as_secs_f64() * MS_PER_SEC / STEPS as f64;
        println!("GPU engine step (attached solver): {engine_gpu_ms:.3} ms/step");
        println!("fallbacks: {} of {STEPS}", engine_gpu.gpu_fallback_steps());
    }
}
