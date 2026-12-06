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
    use ornis_physics::gpu::{GpuAvbdPose, WgpuAvbdMultiSolver};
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
    /// Steps to settle a fresh scene before staging it: a falling stack has no
    /// contacts yet, so staging it immediately would measure an empty scene.
    const SETTLE_STEPS: usize = 90;
    /// Independent timed repetitions per measurement (median + spread).
    const RUNS: usize = 5;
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
            required_limits: {
                // The multi-row kernel binds five storage buffers (systems, rows,
                // delta, flags, poses); `downlevel_defaults` allows four.
                let mut limits = wgpu::Limits::downlevel_defaults();
                limits.max_storage_buffers_per_shader_stage = 8;
                limits
            },
            // `..Default` keeps this building when wgpu grows a descriptor
            // field (31 added `default_queue`), instead of breaking the bench.
            ..Default::default()
        }))
        .ok()?;
        Some((Arc::new(device), Arc::new(queue)))
    }

    /// Time `f` over [`STEPS`] calls after [`WARMUP_STEPS`] untimed ones.
    /// Time `f` over [`STEPS`] calls, repeated [`RUNS`] times, and report the
    /// **median** with the min/max spread.
    ///
    /// A single run was not trustworthy: the same code measured 0.77, 1.38 and
    /// 5.3 ms per sweep back to back on an idle machine. The spread is as much
    /// a result as the median, so it is printed instead of hidden.
    fn timed(mut f: impl FnMut()) -> Sample {
        for _ in 0..WARMUP_STEPS {
            f();
        }
        let mut runs = Vec::with_capacity(RUNS);
        for _ in 0..RUNS {
            let t = Instant::now();
            for _ in 0..STEPS {
                f();
            }
            runs.push(t.elapsed().as_secs_f64() * MS_PER_SEC / STEPS as f64);
        }
        runs.sort_by(|a, b| a.partial_cmp(b).expect("finite timings"));
        let median = runs[runs.len() / 2];
        let (min, max) = (runs[0], runs[runs.len() - 1]);
        (median, min, max)
    }

    /// One measurement: `(median, min, max)` over the timed repetitions.
    type Sample = (f64, f64, f64);

    /// `median [min..max]` for printing.
    fn fmt_ms(sample: Sample) -> String {
        let (median, min, max) = sample;
        format!("{median:.3} [{min:.3}..{max:.3}]")
    }

    /// CPU reference: the whole step, on the **same settled scene** the device
    /// side stages. Measuring a falling scene against a settled one compares a
    /// transient with a steady state.
    fn measure_cpu(stacks: usize, per_stack: usize, settle: usize) -> Sample {
        let mut cpu = build(stacks, per_stack);
        for _ in 0..settle {
            cpu.step(DT);
        }
        timed(|| cpu.step(DT))
    }

    /// One staged primal sweep per iteration: the unit the device repeats.
    fn measure_sweep(
        cpu: &AvbdEngine,
        solver: &WgpuAvbdMultiSolver,
        n_bodies: usize,
    ) -> (Sample, Sample, Sample) {
        let (systems, all_rows) = cpu.gpu_avbd_multi_systems(DT);
        assert_eq!(systems.len(), n_bodies, "one system per body");
        let count = systems.len() as u32;
        // Staging is part of what a real iteration pays, so it is inside the
        // timed region (the solver's own `sweep_body_deltas` does the same).
        // A/B in one run: two-submission shape vs the single-submission
        // `sweep_round_trip`. Both see the same machine noise, so the
        // comparison does not depend on how loaded the host happens to be.
        let two_submit = timed(|| {
            solver.upload(&systems, &all_rows);
            solver.solve(count, DT);
            let _ = solver.try_download().expect("download must map");
        });
        // Live poses for the sweep; the kernel integrates into them.
        let poses: Vec<GpuAvbdPose> = (0..n_bodies)
            .map(|h| {
                cpu.get_body(ornis_physics::BodyHandle::from_raw(h as u32))
                    .map(|b| GpuAvbdPose::new(b.position.to_array(), b.orientation.to_array()))
                    .unwrap_or_else(|| GpuAvbdPose::new([0.0; 3], [0.0, 0.0, 0.0, 1.0]))
            })
            .collect();
        let sweep_ms = timed(|| {
            let _ = solver
                .sweep_round_trip(&systems, &all_rows, &poses, DT)
                .expect("round trip");
        });
        // Batch: the same staged state, `ITERS` dispatches in one submission.
        // This bounds submission cost only — it does not re-stage rows or write
        // poses, so it is NOT the cost of an iteration loop.
        let batch_ms = timed(|| {
            solver.upload(&systems, &all_rows);
            solver.solve_iterations(count, DT, ITERS);
            let _ = solver.try_download().expect("download must map");
        });
        (sweep_ms, two_submit, batch_ms)
    }

    /// End-to-end: the engine with the rung-3 solver attached, so the number
    /// includes staging, dispatch, readback and the host dual update.
    fn measure_engine(
        stacks: usize,
        per_stack: usize,
        device: Arc<wgpu::Device>,
        queue: Arc<wgpu::Queue>,
        max_rows: usize,
    ) -> (Sample, u64) {
        let mut engine = build(stacks, per_stack);
        let n = engine.body_count();
        let solver =
            WgpuAvbdMultiSolver::new(device, queue, n.next_power_of_two().max(MIN_CAP), max_rows);
        engine.set_gpu_multi_solver(Some(Arc::new(solver)));
        let ms = timed(|| engine.step(DT));
        (ms, engine.gpu_fallback_steps())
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
        let cpu_ms = measure_cpu(stacks, per_stack, SETTLE_STEPS);

        // Stage from a *settled* engine: a fresh one has no contacts yet, so
        // it would stage zero rows and the sweep would measure nothing.
        let mut layout = build(stacks, per_stack);
        for _ in 0..SETTLE_STEPS {
            layout.step(DT);
        }
        let (systems, rows) = layout.gpu_avbd_multi_systems(DT);
        // Row staging is per-iteration state and grows as the stack settles
        // (more points touch), so leave real headroom above the first count.
        let max_rows = (rows.len() * 4).max(MIN_CAP);
        let solver = WgpuAvbdMultiSolver::new(
            device.clone(),
            queue.clone(),
            n_bodies.next_power_of_two().max(MIN_CAP),
            max_rows,
        );
        assert!(solver.runs_on_device(), "multi solver must dispatch");
        assert_eq!(systems.len(), n_bodies, "one system per body");
        let (sweep_ms, two_submit_ms, batch_ms) = measure_sweep(&layout, &solver, n_bodies);
        let (engine_ms, fallbacks) = measure_engine(stacks, per_stack, device, queue, max_rows);

        report(
            stacks,
            per_stack,
            n_bodies,
            rows.len(),
            cpu_ms,
            sweep_ms,
            two_submit_ms,
            batch_ms,
            engine_ms,
            fallbacks,
        );
    }

    /// Print the measured shapes, each labelled with what it actually measures.
    #[allow(clippy::too_many_arguments)]
    fn report(
        stacks: usize,
        per_stack: usize,
        n_bodies: usize,
        rows: usize,
        cpu_ms: Sample,
        sweep_ms: Sample,
        two_submit_ms: Sample,
        batch_ms: Sample,
        engine_ms: Sample,
        fallbacks: u64,
    ) {
        println!("scene: {stacks}x{per_stack} boxes, {n_bodies} bodies, {STEPS} steps");
        println!("rows staged: {rows}");
        println!(
            "workgroups: {} of {MIN_CAP} threads — below ~{} bodies this measures \
             fixed submit latency, not scaling",
            n_bodies.div_ceil(MIN_CAP),
            MIN_CAP * 32
        );
        let ratio = engine_ms.0 / cpu_ms.0.max(1e-9);
        println!(
            "CPU AVBD step (settled scene):   {} ms/step",
            fmt_ms(cpu_ms)
        );
        println!(
            "device sweep, TWO submissions    {} ms",
            fmt_ms(two_submit_ms)
        );
        println!(
            "device sweep, ONE submission     {} ms  <- upload+dispatch+readback, 1 poll",
            fmt_ms(sweep_ms)
        );
        println!(
            "device {ITERS}-iteration batch         {} ms  ({:.3} ms/sweep, \
             submission cost only)",
            fmt_ms(batch_ms),
            batch_ms.0 / f64::from(ITERS)
        );
        println!(
            "device engine step (attached):   {} ms/step",
            fmt_ms(engine_ms)
        );
        println!("comparable ratio (device / CPU): {ratio:.2}x");
        println!("fallbacks: {fallbacks} of {STEPS}");
        println!("(each line: median [min..max] over {RUNS} runs of {STEPS} steps)");
    }
}
