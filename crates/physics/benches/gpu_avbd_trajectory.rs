//! GPU AVBD device-sweep bench: per-step cost of the CSR sweep on device
//! against the CPU AVBD reference for the same scene.
//!
//! ```text
//! cargo bench -p ornis-physics --features gpu --bench gpu_avbd_trajectory
//! ORNIS_AVBD_STACKS=4 ORNIS_AVBD_PER_STACK=8 cargo bench ...
//! ```
//!
//! Scaling knobs (all optional, defaults are the small 4x8 scene above):
//! `ORNIS_AVBD_STACKS` x `ORNIS_AVBD_PER_STACK` sets the grid layout (one
//! vertical stack of boxes per column), `ORNIS_AVBD_STEPS` the timed steps per
//! run, `ORNIS_AVBD_SETTLE_STEPS` the settle steps before timing,
//! `ORNIS_AVBD_WARMUP_STEPS` the untimed steps per run, `ORNIS_AVBD_RUNS` the
//! timed repetitions and `ORNIS_AVBD_PARITY_STEPS` the horizon of the parity
//! run (per-step local gate + long drift report). Large scenes (4k-10k bodies)
//! need small values, e.g.
//! `ORNIS_AVBD_STACKS=1000 ORNIS_AVBD_PER_STACK=4 ORNIS_AVBD_STEPS=20
//! ORNIS_AVBD_SETTLE_STEPS=20 ORNIS_AVBD_RUNS=3 ORNIS_AVBD_PARITY_STEPS=20`.
//!
//! Without an adapter prints a note and exits zero; `ORNIS_REQUIRE_GPU=1`
//! makes a missing adapter a failure.
//!
//! The main measurement is the **full engine step**, CPU versus the attached
//! unified device solver on the same settled initial scene. The device solver
//! runs the whole solver iteration loop in one submission. The report includes
//! median/min/max timing, exact fallback counts and final trajectory drift.
//! Micro-sweep and batched-dispatch numbers are secondary submission-cost
//! diagnostics.
//!
//! Correctness has two horizons. Every parity step also runs once from the
//! *same* state on both paths and aggregates that one-step difference into a
//! per-channel RMS norm over all bodies ([`ornis_physics::avbd::ParityError`]).
//! That local norm is hard-gated on every scene size, because it measures the
//! solver disagreement before chaos amplifies it. The long-horizon drift keeps
//! its unchanged limits on small scenes and is only reported on large ones,
//! where it is dominated by exponential divergence rather than solver error
//! (issue #524).

// qual:allow(srp, file_length=521) reason: "one benchmark binary keeps scene construction, timing and the human-readable parity report together; no production API is added"
fn main() {
    work::entry();
}

mod work {
    use glam::Vec3;
    use ornis_physics::avbd::{AvbdEngine, ParityError, ParityLimits};
    use ornis_physics::gpu::{GpuAvbdPose, GpuStepProfile, WgpuAvbdMultiSolver};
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
    /// Minimum ground half-extent along x/z. The ground grows with the stack
    /// row so large scenes still stand on it instead of free-falling.
    const GROUND_HALF_EXTENT: f32 = 8.0;
    const GRAVITY_Y: f32 = -9.81;
    const DT: f32 = 1.0 / 60.0;
    const DEFAULT_STEPS: usize = 120;
    /// Steps to run before timing: the first ones touch cold caches.
    const DEFAULT_WARMUP_STEPS: usize = 5;
    /// AVBD iterations per step, same count as the CPU `ITERS`.
    const ITERS: u32 = 10;
    /// Steps to settle a fresh scene before staging it: a falling stack has no
    /// contacts yet, so staging it immediately would measure an empty scene.
    const DEFAULT_SETTLE_STEPS: usize = 90;
    /// Independent timed repetitions per measurement (median + spread).
    const DEFAULT_RUNS: usize = 5;
    const MS_PER_SEC: f64 = 1e3;
    /// Percentage scale for the profile share.
    const PERCENT: f64 = 100.0;
    const DEFAULT_STACKS: usize = 4;
    const DEFAULT_PER_STACK: usize = 8;
    // Independent parity gate, matching the existing full-engine test horizon.
    // Longer benchmark runs only report drift; they never weaken this bound.
    //
    // These limits are a stability tripwire, not a physical tolerance. They
    // were chosen from the observed 180-step drift of the settled stack on M1
    // and lavapipe with at least ~35% headroom over the worst run, then rounded
    // (position 0.0303 -> 0.05, quaternion 0.0102 -> 0.02, linear velocity
    // 0.0369 -> 0.05, angular velocity 0.0302 -> 0.1). A box stack is chaotic,
    // so this gate can flicker on a Mesa or reduction-order change without a
    // code change; the one-step local norm is the gate that separates solver
    // disagreement from accumulated chaos (#524), and these drift limits gate
    // only the small scenes where they were calibrated.
    const DEFAULT_PARITY_STEPS: usize = 180;
    const POSITION_LIMIT: f32 = 0.05;
    const ORIENTATION_LIMIT: f32 = 0.02;
    const LINEAR_VELOCITY_LIMIT: f32 = 0.05;
    const ANGULAR_VELOCITY_LIMIT: f32 = 0.1;
    /// Above this body count the long-horizon drift is chaos-dominated and is
    /// reported, not gated (issue #524 measured 0.206 m of 180-step drift at
    /// 1k bodies against a 2.4e-4 m one-step local error). The limits above
    /// are unchanged wherever they still gate; the one-step local norm is the
    /// correctness gate for every scene size.
    const DRIFT_GATE_MAX_BODIES: usize = 64;

    /// One benchmark configuration: scene shape plus the run lengths.
    ///
    /// Every field has an environment override so large scenes can trade
    /// horizon for wall clock without editing the file; defaults reproduce the
    /// committed 4x8 scene and its 120-step measurement exactly.
    #[derive(Clone, Copy)]
    struct Config {
        stacks: usize,
        per_stack: usize,
        steps: usize,
        warmup_steps: usize,
        runs: usize,
        settle_steps: usize,
        parity_steps: usize,
    }

    impl Config {
        fn from_env() -> Self {
            let steps = env_usize("ORNIS_AVBD_STEPS", DEFAULT_STEPS).max(1);
            let runs = env_usize("ORNIS_AVBD_RUNS", DEFAULT_RUNS).max(1);
            Self {
                stacks: env_usize("ORNIS_AVBD_STACKS", DEFAULT_STACKS),
                per_stack: env_usize("ORNIS_AVBD_PER_STACK", DEFAULT_PER_STACK),
                steps,
                warmup_steps: env_usize("ORNIS_AVBD_WARMUP_STEPS", DEFAULT_WARMUP_STEPS),
                runs,
                settle_steps: env_usize("ORNIS_AVBD_SETTLE_STEPS", DEFAULT_SETTLE_STEPS),
                parity_steps: env_usize("ORNIS_AVBD_PARITY_STEPS", DEFAULT_PARITY_STEPS).max(1),
            }
        }

        fn bodies(self) -> usize {
            1 + self.stacks * self.per_stack
        }

        /// Whether the unchanged long-horizon drift limits still gate.
        ///
        /// They were calibrated on the committed small stack; on a larger
        /// scene the drift is dominated by chaos and is reported instead
        /// (issue #524 reserves the informational drift for large scenes, so
        /// the horizon length does not switch the gate off). The local
        /// one-step norm is the gate in every configuration.
        fn drift_gated(self) -> bool {
            self.bodies() <= DRIFT_GATE_MAX_BODIES
        }

        /// Steps the engine measurement runs in total (untimed + timed).
        fn total_steps(self) -> usize {
            self.warmup_steps + self.runs * self.steps
        }
    }

    #[derive(Clone, Copy, Debug, Default)]
    struct TrajectoryDrift {
        position: f32,
        orientation: f32,
        linear_velocity: f32,
        angular_velocity: f32,
    }

    fn env_usize(key: &str, default: usize) -> usize {
        std::env::var(key)
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(default)
    }

    fn build(stacks: usize, per_stack: usize) -> AvbdEngine {
        let mut e = AvbdEngine::new(Vec3::new(0.0, GRAVITY_Y, 0.0));
        // The default 4-stack row stays inside the 8 m floor, so its scene is
        // unchanged; a wide row gets a floor that reaches its outermost column.
        let ground_half = GROUND_HALF_EXTENT.max(stacks as f32 * (STACK_PITCH / 2.0) + STACK_PITCH);
        e.add_body(RigidBody::new_box(
            Vec3::new(0.0, -GROUND_HALF, 0.0),
            Vec3::new(ground_half, GROUND_HALF, ground_half),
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

    fn create_device() -> Option<(Arc<wgpu::Device>, Arc<wgpu::Queue>, String)> {
        let mut limits = wgpu::Limits::downlevel_defaults();
        limits.max_storage_buffers_per_shader_stage =
            ornis_physics::gpu::MULTI_REQUIRED_STORAGE_BUFFERS;
        let context = ornis_wgpu_backend::WgpuContext::for_tests_or_skip(limits)?;
        let info = context.adapter.get_info();
        let adapter = format!("{} ({:?})", info.name, info.backend);
        Some((Arc::new(context.device), Arc::new(context.queue), adapter))
    }

    /// Time `f` over [`Config::steps`] calls, repeated [`Config::runs`] times,
    /// and report the **median** with the min/max spread.
    ///
    /// A single run was not trustworthy: the same code measured 0.77, 1.38 and
    /// 5.3 ms per sweep back to back on an idle machine. The spread is as much
    /// a result as the median, so it is printed instead of hidden.
    fn timed(config: Config, mut f: impl FnMut()) -> Sample {
        for _ in 0..config.warmup_steps {
            f();
        }
        let mut runs = Vec::with_capacity(config.runs);
        for _ in 0..config.runs {
            let t = Instant::now();
            for _ in 0..config.steps {
                f();
            }
            runs.push(t.elapsed().as_secs_f64() * MS_PER_SEC / config.steps as f64);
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

    /// CPU reference on a clone of the exact initial scene used by the device.
    fn measure_cpu(config: Config, mut engine: AvbdEngine) -> (Sample, AvbdEngine) {
        let sample = timed(config, || engine.step(DT));
        (sample, engine)
    }

    // qual:allow(complexity,error_handling) reason: "benchmark-only parity check: missing bodies or excessive drift invalidate the measurement and must stop the run"
    fn trajectory_drift(cpu: &AvbdEngine, gpu: &AvbdEngine) -> TrajectoryDrift {
        assert_eq!(cpu.body_count(), gpu.body_count());
        let mut drift = TrajectoryDrift::default();
        for h in 0..cpu.body_count() {
            let handle = ornis_physics::BodyHandle::from_raw(h as u32);
            let cpu = cpu.get_body(handle).expect("CPU body");
            let gpu = gpu.get_body(handle).expect("GPU body");
            drift.position = drift.position.max(cpu.position.distance(gpu.position));
            drift.linear_velocity = drift
                .linear_velocity
                .max(cpu.velocity.distance(gpu.velocity));
            drift.angular_velocity = drift
                .angular_velocity
                .max(cpu.angular_velocity.distance(gpu.angular_velocity));
            // q and -q are the same rotation: align the sign before comparing
            // lanes, or a flipped sign would report drift ~2 with zero angular
            // error.
            let q_cpu = cpu.orientation.to_array();
            let q_gpu = gpu.orientation.to_array();
            let dot: f32 = q_cpu.iter().zip(q_gpu).map(|(a, b)| a * b).sum();
            let sign = if dot < 0.0 { -1.0 } else { 1.0 };
            for (cpu, gpu) in q_cpu.into_iter().zip(q_gpu) {
                drift.orientation = drift.orientation.max((cpu - sign * gpu).abs());
            }
        }
        drift
    }

    /// One staged primal sweep per iteration: the unit the device repeats.
    // qual:allow(complexity,error_handling) reason: "benchmark-only dispatch: a device failure invalidates the measurement and must stop the run"
    fn measure_sweep(
        config: Config,
        cpu: &AvbdEngine,
        solver: &WgpuAvbdMultiSolver,
        n_bodies: usize,
    ) -> (Sample, Sample, Sample) {
        let (systems, all_rows, scene) =
            cpu.gpu_avbd_multi_scene_systems(DT).expect("device scene");
        assert_eq!(systems.len(), n_bodies, "one system per body");
        let count = systems.len() as u32;
        // Staging is part of what a real iteration pays, so it is inside the
        // timed region (the solver's own `sweep_body_deltas` does the same).
        // A/B in one run: two-submission shape vs the single-submission
        // `sweep_round_trip`. Both see the same machine noise, so the
        // comparison does not depend on how loaded the host happens to be.
        let two_submit = timed(config, || {
            solver.upload(&systems, &all_rows).expect("systems upload");
            solver.solve_scene(count, &scene, DT).expect("scene solve");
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
        let sweep_ms = timed(config, || {
            let _ = solver
                .sweep_round_trip(&systems, &all_rows, &poses, &scene, DT)
                .expect("round trip");
        });
        // Batch: the same staged state, `ITERS` dispatches in one submission.
        // This bounds submission cost only — it does not re-stage rows or write
        // poses, so it is NOT the cost of an iteration loop.
        let batch_ms = timed(config, || {
            solver.upload(&systems, &all_rows).expect("systems upload");
            solver
                .solve_iterations_scene(count, DT, ITERS, &scene)
                .expect("scene batch");
            let _ = solver.try_download().expect("download must map");
        });
        (sweep_ms, two_submit, batch_ms)
    }

    /// One parity horizon: the long-horizon drift plus the per-step local
    /// norm, which is measured on every step from the same input state.
    struct ParityRun {
        /// Accumulated trajectory drift after the whole horizon.
        drift: TrajectoryDrift,
        /// Worst per-channel local norm over the horizon.
        local: ParityError,
        /// 1-based step of the worst position RMS (report context).
        worst_step: usize,
    }

    /// Short-horizon correctness gate, independent of the longer timing runs.
    ///
    /// Each step runs twice from the *same* state: once on the CPU and once on
    /// the device. That difference is the local solver error, which chaos has
    /// not amplified yet. The two long trajectories then continue from their
    /// own states, so their final drift measures accumulation separately.
    fn measure_parity_run(
        initial: &AvbdEngine,
        solver: Arc<WgpuAvbdMultiSolver>,
        steps: usize,
    ) -> ParityRun {
        let mut cpu = initial.clone();
        let mut gpu = initial.clone();
        gpu.set_gpu_multi_solver(Some(solver.clone()));
        let mut local = ParityError::default();
        let mut worst_step = 0;
        for step in 1..=steps {
            let mut cpu_once = cpu.clone();
            let mut gpu_once = cpu.clone();
            gpu_once.set_gpu_multi_solver(Some(solver.clone()));
            cpu_once.step(DT);
            gpu_once.step(DT);
            assert_eq!(
                gpu_once.gpu_fallback_steps(),
                0,
                "local parity step {step} must use device: {:?} {:?}",
                gpu_once.gpu_last_fallback_reason(),
                gpu_once.gpu_last_fallback_error()
            );
            let error = ParityError::between_engines(&cpu_once, &gpu_once);
            if error.position_rms > local.position_rms {
                worst_step = step;
            }
            local = local.worst(error);
            // The long trajectories keep their own accumulated states.
            cpu.step(DT);
            gpu.step(DT);
        }
        assert_eq!(
            gpu.gpu_fallback_steps(),
            0,
            "parity run must use device: {:?} {:?}",
            gpu.gpu_last_fallback_reason(),
            gpu.gpu_last_fallback_error()
        );
        ParityRun {
            drift: trajectory_drift(&cpu, &gpu),
            local,
            worst_step,
        }
    }

    /// End-to-end: unified colour assembly, both dual domains, one pose
    /// readback per step and all remaining host work in `AvbdEngine::step`.
    // qual:allow(complexity,error_handling) reason: "benchmark-only GPU setup: failure to construct the measured solver must stop the run"
    fn measure_engine(
        config: Config,
        mut engine: AvbdEngine,
        device: Arc<wgpu::Device>,
        queue: Arc<wgpu::Queue>,
        capacities: (usize, usize),
    ) -> (Sample, u64, AvbdEngine, Option<GpuStepProfile>) {
        let (max_rows, scene_words) = capacities;
        let n = engine.body_count();
        let solver = WgpuAvbdMultiSolver::new_with_scene_capacity(
            device,
            queue,
            n.next_power_of_two().max(MIN_CAP),
            max_rows,
            scene_words,
        )
        .expect("engine multi solver");
        engine.set_gpu_multi_solver(Some(Arc::new(solver)));
        // Profiling adds a few `Instant::now` calls per iteration, negligible
        // against the millisecond-scale sweep it measures.
        engine.set_gpu_profile(true);
        let ms = timed(config, || engine.step(DT));
        let profile = engine.gpu_profile();
        (ms, engine.gpu_fallback_steps(), engine, profile)
    }

    /// One settled scene plus the staged capacities derived from it.
    ///
    /// Both full-step measurements and the micro-sweep diagnostics start from
    /// this same snapshot, never from different scene phases.
    struct Prepared {
        initial: AvbdEngine,
        n_bodies: usize,
        rows: usize,
        max_rows: usize,
        scene_words: usize,
    }

    fn prepare(config: Config) -> Result<Prepared, ornis_physics::gpu::GpuContactSceneError> {
        let mut initial = build(config.stacks, config.per_stack);
        for _ in 0..config.settle_steps {
            initial.step(DT);
        }
        let (systems, rows, packed) = initial.gpu_avbd_multi_scene_systems(DT)?;
        assert_eq!(systems.len(), config.bodies(), "one system per body");
        Ok(Prepared {
            initial,
            n_bodies: config.bodies(),
            rows: rows.len(),
            // Joint rows and packed pair/point words are independent budgets.
            max_rows: (rows.len() * 4).max(MIN_CAP),
            scene_words: (packed.words.len() * 2).max(MIN_CAP),
        })
    }

    // qual:allow(complexity,error_handling) reason: "benchmark entry: GPU setup and scene generation are prerequisites, not recoverable measurement inputs"
    // qual:allow(iosp) reason: "benchmark entry: setup, one measurement sequence and the report; the calls are the stages"
    pub fn entry() {
        let config = Config::from_env();
        let Some((device, queue, adapter)) = create_device() else {
            return;
        };
        let prepared = prepare(config).expect("device scene");
        let n_bodies = prepared.n_bodies;
        let solver = Arc::new(
            WgpuAvbdMultiSolver::new_with_scene_capacity(
                device.clone(),
                queue.clone(),
                n_bodies.next_power_of_two().max(MIN_CAP),
                prepared.max_rows,
                prepared.scene_words,
            )
            .expect("benchmark multi solver"),
        );
        assert!(solver.runs_on_device(), "multi solver must dispatch");
        let (sweep_ms, two_submit_ms, batch_ms) =
            measure_sweep(config, &prepared.initial, &solver, n_bodies);
        let parity = measure_parity_run(&prepared.initial, solver, config.parity_steps);
        let (cpu_ms, cpu_engine) = measure_cpu(config, prepared.initial.clone());
        let (engine_ms, fallbacks, gpu_engine, profile) = measure_engine(
            config,
            prepared.initial,
            device,
            queue,
            (prepared.max_rows, prepared.scene_words),
        );
        let drift = trajectory_drift(&cpu_engine, &gpu_engine);
        report(
            &adapter,
            config,
            n_bodies,
            prepared.rows,
            cpu_ms,
            sweep_ms,
            two_submit_ms,
            batch_ms,
            engine_ms,
            fallbacks,
            drift,
            &parity,
            profile,
        );
        assert_eq!(fallbacks, 0, "the full-step measurement must run on device");
        gate_parity(config, &parity);
    }

    /// Enforce the hard local limits on every scene and the unchanged drift
    /// limits on the small scenes they were calibrated on.
    fn gate_parity(config: Config, parity: &ParityRun) {
        let local = ParityLimits::LOCAL_STEP.check(parity.local);
        assert_eq!(local, Ok(()), "local one-step parity gate");
        if !config.drift_gated() {
            return;
        }
        assert!(
            parity.drift.position <= POSITION_LIMIT,
            "parity {:?}",
            parity.drift
        );
        assert!(
            parity.drift.orientation <= ORIENTATION_LIMIT,
            "orientation parity {:?}",
            parity.drift
        );
        assert!(
            parity.drift.linear_velocity <= LINEAR_VELOCITY_LIMIT,
            "linear velocity parity {:?}",
            parity.drift
        );
        assert!(
            parity.drift.angular_velocity <= ANGULAR_VELOCITY_LIMIT,
            "angular velocity parity {:?}",
            parity.drift
        );
    }

    /// Print the measured shapes, each labelled with what it actually measures.
    // qual:allow(srp, max_parameters=13) reason: "one report prints the adapter, four timing distributions, fallback count, every parity field and the step profile without hiding measurement context"
    #[allow(clippy::too_many_arguments)]
    fn report(
        adapter: &str,
        config: Config,
        n_bodies: usize,
        rows: usize,
        cpu_ms: Sample,
        sweep_ms: Sample,
        two_submit_ms: Sample,
        batch_ms: Sample,
        engine_ms: Sample,
        fallbacks: u64,
        drift: TrajectoryDrift,
        parity: &ParityRun,
        profile: Option<GpuStepProfile>,
    ) {
        println!("adapter: {adapter}");
        println!(
            "scene: {}x{} boxes, {n_bodies} bodies, {} steps x {} runs",
            config.stacks, config.per_stack, config.steps, config.runs
        );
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
        println!(
            "fallbacks: {fallbacks} of {} complete steps",
            config.total_steps()
        );
        println!(
            "final drift: position {:.6} m, max quaternion lane {:.6}",
            drift.position, drift.orientation
        );
        println!(
            "final velocity drift: linear {:.6} m/s, angular {:.6} rad/s",
            drift.linear_velocity, drift.angular_velocity
        );
        print_parity(config, parity);
        print_profile(profile, config);
        println!(
            "drift limits (small scenes only, unchanged): position {POSITION_LIMIT}, quaternion {ORIENTATION_LIMIT}, linear {LINEAR_VELOCITY_LIMIT}, angular {ANGULAR_VELOCITY_LIMIT}"
        );
        println!(
            "(each line: median [min..max] over {} runs of {} steps)",
            config.runs, config.steps
        );
    }

    /// Print the long-horizon drift and the gated one-step local norm.
    fn print_parity(config: Config, parity: &ParityRun) {
        let drift = parity.drift;
        let informational = !config.drift_gated();
        println!(
            "{}-step parity drift{}: position {:.6} m, max quaternion lane {:.6}",
            config.parity_steps,
            if informational {
                " (informational at this size)"
            } else {
                ""
            },
            drift.position,
            drift.orientation
        );
        println!(
            "{}-step parity velocity drift: linear {:.6} m/s, angular {:.6} rad/s",
            config.parity_steps, drift.linear_velocity, drift.angular_velocity
        );
        let local = parity.local;
        println!(
            "local one-step parity norm (worst of {} steps, worst position at step {}):",
            config.parity_steps, parity.worst_step
        );
        println!(
            "  position rms {:.6} m (max {:.6}), rotation rms {:.6} rad (max {:.6})",
            local.position_rms, local.position_max, local.rotation_rms, local.rotation_max
        );
        println!(
            "  linear rms {:.6} m/s (max {:.6}), angular rms {:.6} rad/s (max {:.6})",
            local.linear_velocity_rms,
            local.linear_velocity_max,
            local.angular_velocity_rms,
            local.angular_velocity_max
        );
        let limits = ParityLimits::LOCAL_STEP;
        println!(
            "  gate: worst/limit {:.3} (hard limit 1.0) — limits position {} m, rotation {} rad, linear {} m/s, angular {} rad/s",
            limits.worst_ratio(local),
            limits.position_rms,
            limits.rotation_rms,
            limits.linear_velocity_rms,
            limits.angular_velocity_rms
        );
        println!(
            "  drift / local amplification: position {:.0}x (drift m / local rms m), rotation not compared (drift is a max quaternion lane, local norm is rad) (horizon accumulation)",
            drift.position / local.position_rms.max(1e-12),
        );
    }

    /// Print the engine step wall-clock split accumulated over the timed run.
    fn print_profile(profile: Option<GpuStepProfile>, config: Config) {
        let Some(profile) = profile else {
            return;
        };
        let per_step = |value: std::time::Duration| {
            value.as_secs_f64() * MS_PER_SEC / config.total_steps() as f64
        };
        let (staging, submit, readback) = (
            per_step(profile.host_staging),
            per_step(profile.submit_wait),
            per_step(profile.readback_apply),
        );
        let total = staging + submit + readback;
        let share = |value: f64| {
            if total > 0.0 {
                PERCENT * value / total
            } else {
                0.0
            }
        };
        println!("engine step breakdown (ms/step, share of profiled total):");
        println!(
            "  host discovery+colouring+staging: {staging:.3} ms ({:.0}%)",
            share(staging)
        );
        println!(
            "  submit+wait:                      {submit:.3} ms ({:.0}%)",
            share(submit)
        );
        println!(
            "  readback+apply:                   {readback:.3} ms ({:.0}%)",
            share(readback)
        );
    }
}
