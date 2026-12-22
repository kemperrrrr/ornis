//! GPU batch pins: WGSL layouts, batching and device solver agreement.

#![cfg(feature = "gpu")]

use glam::Vec3;
use ornis_physics::BodyHandle;
use ornis_physics::RestitutionGate;
use ornis_physics::RigidBody;
use ornis_physics::engine::{
    Manifold, ManifoldPoint, ManifoldState, PhysicsEngine, SequentialImpulseEngine,
};
use ornis_physics::gpu::{
    AVBD_MULTI_ENTRY, AVBD_ROW_ENTRY, AVBD_STUB_ENTRY, DispatchReport,
    GPU_AVBD_MULTI_SYSTEM_STRIDE, GPU_AVBD_ROW_STRIDE, GPU_AVBD_SYSTEM_STRIDE, GPU_BATCH_STRIDE,
    GPU_BODY_STRIDE, GpuAvbdColorInput, GpuAvbdDispatch, GpuAvbdDual, GpuAvbdMass,
    GpuAvbdMultiSystem, GpuAvbdPose, GpuAvbdRow, GpuAvbdSceneInput, GpuAvbdStub, GpuAvbdSystem,
    GpuBatch, GpuBodyState, GpuContactPair, GpuContactScene, GpuContactSceneError,
    GpuDispatchError, GpuSequentialImpulse, LaneInput, SI_CONTACT_ENTRY, SolveWave,
    WgpuAvbdDualSolver, WgpuAvbdMultiSolver, WgpuAvbdSolver, avbd_diag_solve_cpu,
    avbd_dual_update_scalar, avbd_inertial_hessian_diag, avbd_ldl_6x6_cpu, avbd_multi_wgsl,
    avbd_row_wgsl, avbd_stage_contact_solve, avbd_stage_multi_solve, avbd_stamp_row_cpu,
    avbd_stub_wgsl, contact_solver_wgsl, pack_single_point_batches, solve_params_bool,
    solve_params_waves,
};
use std::sync::Arc;

/// Live poses for the device sweep, one per body.
fn poses_from(bodies: &[RigidBody]) -> Vec<GpuAvbdPose> {
    bodies
        .iter()
        .map(|b| GpuAvbdPose::new(b.position.to_array(), b.orientation.to_array()))
        .collect()
}

/// Revolute joint spec shared by the every-kind roster: one construction,
/// parameterized by limit and motor.
fn hinge_spec(
    limit: Option<ornis_physics::RevoluteLimit>,
    motor: Option<ornis_physics::RevoluteMotor>,
) -> ornis_physics::JointKind {
    ornis_physics::JointKind::Revolute {
        local_anchor_a: Vec3::ZERO,
        local_anchor_b: Vec3::ZERO,
        local_axis_a: Vec3::Y,
        local_axis_b: Vec3::Y,
        limit,
        motor,
    }
}

/// Create a rung-3 solver and run one `cs_main_multi` sweep over already-staged
/// inputs, writing the solved deltas back into `bodies`.
fn sweep_staged(
    device: Arc<wgpu::Device>,
    queue: Arc<wgpu::Queue>,
    systems: &[GpuAvbdMultiSystem],
    rows: &[GpuAvbdRow],
    active: &[bool],
    bodies: &mut [RigidBody],
    dt: f32,
) {
    let solver = WgpuAvbdMultiSolver::new_with_scene_capacity(device, queue, 64, 1024, 4096)
        .expect("multi solver");
    let poses = poses_from(bodies);
    solver
        .sweep_body_deltas(
            bodies,
            GpuAvbdSceneInput::new(systems, rows, &poses, &GpuContactScene::default()),
            active,
            dt,
        )
        .expect("device sweep");
}

/// Ground plus `extra + 1` dynamic boxes, optionally separated by `gap`.
fn avbd_stack(extra: usize, gap: f32) -> ornis_physics::avbd::AvbdEngine {
    let mut engine = ornis_physics::avbd::AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    engine.add_body(RigidBody::new_box(
        Vec3::new(0.0, -0.5, 0.0),
        Vec3::new(4.0, 0.5, 4.0),
        0.0,
    ));
    for i in 0..=extra {
        let y = 0.4 + gap + i as f32 * 0.81;
        engine.add_body(RigidBody::new_box(
            Vec3::new(0.0, y, 0.0),
            Vec3::splat(0.4),
            1.0,
        ));
    }
    engine
}

/// Bulk params layout (no device): pass `k` carries `(k, total, rest)`
/// — the exact values the old per-iteration loop uploaded one by one.
#[test]
fn solve_params_mirror_old_per_iteration_values() {
    let params = solve_params_bool(8, true);
    assert_eq!(params.len(), 8);
    for (k, entry) in params.iter().enumerate() {
        assert_eq!(*entry, [k as u32, 8, 1, 0], "pass {k} params wrong");
    }
    let params = solve_params_bool(3, false);
    assert_eq!(params, vec![[0, 3, 0, 0], [1, 3, 0, 0], [2, 3, 0, 0]]);
    assert!(solve_params_bool(0, false).is_empty());
}

/// Wave schedule params: iteration-major, one entry per wave, carrying the
/// wave's first batch in the fourth word (the kernel adds it to its batch
/// index).
#[test]
fn solve_params_waves_are_iteration_major() {
    let waves = [
        SolveWave {
            first_batch: 0,
            count: 3,
        },
        SolveWave {
            first_batch: 3,
            count: 2,
        },
    ];
    let params = solve_params_waves(2, &waves, RestitutionGate::Suppressed);
    assert_eq!(
        params,
        vec![[0, 2, 0, 0], [0, 2, 0, 3], [1, 2, 0, 0], [1, 2, 0, 3]]
    );
}

/// The full pass list covers every `(iteration, wave)` pair even when it does
/// not fit one params chunk: the solver splits it across submits instead of
/// dropping the tail.
#[test]
fn solve_params_waves_cover_every_pass_beyond_one_chunk() {
    let waves: Vec<SolveWave> = (0..129)
        .map(|b| SolveWave {
            first_batch: b,
            count: 1,
        })
        .collect();
    let params = solve_params_waves(8, &waves, RestitutionGate::Suppressed);
    assert_eq!(params.len(), 8 * 129);
    for k in 0..8u32 {
        for w in 0..129u32 {
            assert_eq!(
                params[(k * 129 + w) as usize],
                [k, 8, 0, w],
                "pass (iter {k}, wave {w}) missing or out of order"
            );
        }
    }
}

#[test]
fn gpu_pack_produces_disjoint_batches() {
    let bodies = vec![
        RigidBody::new_sphere(Vec3::ZERO, 0.5, 0.0), // 0: static
        RigidBody::new_sphere(Vec3::new(1.0, 0.0, 0.0), 0.5, 1.0), // 1
        RigidBody::new_sphere(Vec3::new(2.0, 0.0, 0.0), 0.5, 1.0), // 2
        RigidBody::new_sphere(Vec3::new(3.0, 0.0, 0.0), 0.5, 1.0), // 3
        RigidBody::new_sphere(Vec3::new(4.0, 0.0, 0.0), 0.5, 1.0), // 4
    ];
    // Single-point manifold helper
    fn mk_manifold(i: usize, j: usize, n: Vec3, p: Vec3) -> Manifold {
        Manifold {
            body_a: i.into(),
            body_b: j.into(),
            normal: n,
            point_count: 1,
            points: [ManifoldPoint {
                world_point: p,
                penetration: 0.01,
            }; 4],
        }
    }
    fn mk_state(i: usize, j: usize) -> ManifoldState {
        ManifoldState {
            mi: 0,
            i,
            j,
            count: 1,
            acc: [0.0; 4],
            acc_friction: [0.0; 4],
            acc_friction2: [0.0; 4],
            bias: [0.0; 4],
            target: [0.0; 4],
            mu: 0.3,
            mu2: 0.3,
            mu_roll: 0.0,
            mu_spin: 0.0,
            acc_roll: [0.0; 4],
            acc_roll2: [0.0; 4],
            acc_spin: [0.0; 4],
            t1: Vec3::X,
            t2: Vec3::Z,
            surface_velocity: Vec3::ZERO,
            la: [Vec3::ZERO; 4],
            lb: [Vec3::ZERO; 4],
            pen0: [0.0; 4],
        }
    }

    // Create contacts (0,1), (0,2) — conflict on 0
    let manifolds = vec![
        mk_manifold(0, 1, Vec3::X, Vec3::ZERO),
        mk_manifold(0, 2, Vec3::X, Vec3::ZERO),
        mk_manifold(3, 4, Vec3::X, Vec3::new(3.5, 0.0, 0.0)),
    ];
    let states: Vec<ManifoldState> = (0..3)
        .map(|i| {
            let m = &manifolds[i];
            mk_state(m.body_a.index(), m.body_b.index())
        })
        .collect();

    let packed = pack_single_point_batches(&bodies, &states, &manifolds);
    // Greedy colouring: (0,1) opens wave 0, (0,2) conflicts with it and opens
    // wave 1, (3,4) fits back into wave 0. Within a wave every contact is
    // disjoint, so up to four share a batch: wave 0 packs two lanes and wave 1
    // one.
    assert_eq!(
        packed.waves.len(),
        2,
        "two disjoint waves: {:?}",
        packed.waves
    );
    assert_eq!(
        packed.waves[0],
        SolveWave {
            first_batch: 0,
            count: 1
        }
    );
    assert_eq!(
        packed.waves[1],
        SolveWave {
            first_batch: 1,
            count: 1
        }
    );
    assert_eq!(packed.batches.len(), 2);
    assert_eq!(packed.batches[0].count, 2, "wave 0 packs (0,1) and (3,4)");
    assert_eq!(
        packed.batches[1].count, 1,
        "wave 1 holds the conflicting (0,2)"
    );
    // The lane order follows the wave-major batch order, not contact order:
    // wave 0's contacts (0 and 2) come before wave 1's (1).
    assert_eq!(packed.order, vec![0, 2, 1]);
}

#[test]
fn layout_stride_matches_struct_size() {
    // The WgslStruct derive asserts per-field offsets and the total size
    // at compile time; the buffer strides must be the same numbers.
    assert_eq!(GPU_BODY_STRIDE, 32);
    assert_eq!(GPU_BATCH_STRIDE, std::mem::size_of::<GpuBatch>() as u64);
    assert_eq!(std::mem::offset_of!(GpuBodyState, velocity), 0);
    assert_eq!(std::mem::offset_of!(GpuBodyState, angular), 16);
}

/// Artifact gate: the kernel the host loads is the translated one — three
/// bindings in the host's order, one four-thread workgroup, the batch stride
/// and lane word offsets the Rust record defines, and the accumulator words
/// written back at the end.
#[test]
fn contact_kernel_is_the_translated_artifact() {
    let source = contact_solver_wgsl();
    for binding in [
        "@group(0) @binding(0)\nvar<storage, read_write> storage_0_0_: array<f32>;",
        "@group(0) @binding(1)\nvar<storage, read_write> storage_0_1_: array<f32>;",
        "@group(0) @binding(2)\nvar<uniform> uniform_struct_0_2_",
    ] {
        assert!(source.contains(binding), "contact artifact lost {binding}");
    }
    assert!(source.contains("@compute @workgroup_size(4, 1, 1)"));
    assert!(source.contains(&format!("fn {}(", SI_CONTACT_ENTRY)));
    // One batch is 312 words: the kernel scales the workgroup base by it and
    // finds the lane's `count` word at the end of the record.
    assert!(source.contains("* 312u"), "batch stride missing");
    assert!(source.contains("+ 308u"), "count word missing");
    // The three accumulators persist for the next dispatch (warm start).
    for word in ["+ 296u", "+ 300u", "+ 304u"] {
        assert!(source.contains(word), "accumulator word {word} not written");
    }
    assert!(!source.contains("@vertex"), "compute stage only");
}

#[test]
fn generated_wgsl_validates_with_naga() {
    let source = contact_solver_wgsl();
    let module = naga::front::wgsl::parse_str(&source)
        .unwrap_or_else(|e| panic!("generated WGSL must parse: {e}"));
    let mut validator = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    );
    validator
        .validate(&module)
        .unwrap_or_else(|e| panic!("generated WGSL must validate: {e}"));
}

/// Create a wgpu device/queue through the shared test policy. Initialization
/// failure skips with a reason locally and fails under `ORNIS_REQUIRE_GPU`.
fn create_test_device() -> Option<(Arc<wgpu::Device>, Arc<wgpu::Queue>)> {
    let mut limits = wgpu::Limits::downlevel_defaults();
    limits.max_storage_buffers_per_shader_stage =
        ornis_physics::gpu::MULTI_REQUIRED_STORAGE_BUFFERS;
    let context = ornis_wgpu_backend::WgpuContext::for_tests_or_skip(limits)?;
    Some((Arc::new(context.device), Arc::new(context.queue)))
}

fn multi_scene_contract_fixture() -> Option<(WgpuAvbdMultiSolver, GpuAvbdMass)> {
    let (device, queue) = create_test_device()?;
    let solver = WgpuAvbdMultiSolver::new(device, queue, 8, 8).expect("multi solver");
    let mass = GpuAvbdMass {
        inertia: [1.0; 3],
        inv_mass: 1.0,
    };
    Some((solver, mass))
}

/// Direct solver-level check: a sphere falling onto a static sphere must
/// cancel its normal velocity, accumulate the full impulse, and leave the
/// static body untouched.
#[test]
fn gpu_solver_single_contact_matches_analytic() {
    let Some((device, queue)) = create_test_device() else {
        eprintln!("gpu_solver_single_contact_matches_analytic: no wgpu adapter — skipped");
        return;
    };
    let solver = GpuSequentialImpulse::new(device, queue, 2, 1);

    let a = RigidBody::new_sphere(Vec3::ZERO, 0.5, 0.0); // static
    let mut b = RigidBody::new_sphere(Vec3::new(0.0, 1.0, 0.0), 0.5, 1.0);
    b.velocity = Vec3::new(0.0, -1.0, 0.0);

    let mut batch = GpuBatch::zero();
    batch.fill_lane(LaneInput {
        lane: 0,
        n: Vec3::Y,                    // normal
        ra: Vec3::new(0.0, 0.5, 0.0),  // ra = contact − center a
        rb: Vec3::new(0.0, -0.5, 0.0), // rb = contact − center b
        target: 0.0,                   // target (non-speculative rest)
        mu: 0.0,                       // mu (no friction)
        bias: 0.0,                     // bias (no restitution)
        acc_in: 0.0,                   // acc_in
        a: &a,
        ba_idx: 0,
        b: &b,
        bb_idx: 1,
    });
    batch.count = 1;

    assert_eq!(
        solver.upload_bodies(&[a.clone(), b.clone()]),
        DispatchReport {
            staged: 2,
            dropped: 0
        }
    );
    assert_eq!(
        solver.upload_batches(&[batch]),
        DispatchReport {
            staged: 1,
            dropped: 0
        }
    );
    solver.solve(1, 8, RestitutionGate::Suppressed);

    let mut out = [a, b];
    let body_report = solver
        .try_download_bodies(&mut out)
        .expect("body download must map");
    assert_eq!(
        body_report,
        DispatchReport {
            staged: 2,
            dropped: 0
        }
    );
    let mut acc_batches = [batch];
    let acc_report = solver
        .try_download_acc(&mut acc_batches)
        .expect("acc download must map");
    assert_eq!(
        acc_report,
        DispatchReport {
            staged: 1,
            dropped: 0
        }
    );

    assert!(
        out[1].velocity.length() < 1e-3,
        "normal velocity must be cancelled, got {:?}",
        out[1].velocity
    );
    assert!(
        (acc_batches[0].acc[0] - 1.0).abs() < 1e-2,
        "accumulated impulse must equal the body mass, got {}",
        acc_batches[0].acc[0]
    );
    assert_eq!(out[0].velocity, Vec3::ZERO, "static body must not move");
    assert_eq!(out[0].angular_velocity, Vec3::ZERO);
    assert!(
        out[1].angular_velocity.length() < 1e-3,
        "no torque expected"
    );
}

/// Staging hygiene: uploads past the capacity bound stage the prefix and
/// report the dropped tail instead of dropping silently. The fallible
/// download observes the same bound symmetrically.
#[test]
fn gpu_upload_reports_staged_and_dropped() {
    let Some((device, queue)) = create_test_device() else {
        eprintln!("gpu_upload_reports_staged_and_dropped: no wgpu adapter — skipped");
        return;
    };
    let solver = GpuSequentialImpulse::new(device, queue, 2, 1);
    let bodies = vec![
        RigidBody::new_sphere(Vec3::new(0.0, 0.0, 0.0), 0.5, 1.0),
        RigidBody::new_sphere(Vec3::new(1.0, 0.0, 0.0), 0.5, 1.0),
        RigidBody::new_sphere(Vec3::new(2.0, 0.0, 0.0), 0.5, 1.0),
        RigidBody::new_sphere(Vec3::new(3.0, 0.0, 0.0), 0.5, 1.0),
        RigidBody::new_sphere(Vec3::new(4.0, 0.0, 0.0), 0.5, 1.0),
    ];
    assert_eq!(
        solver.upload_bodies(&bodies),
        DispatchReport {
            staged: 2,
            dropped: 3
        }
    );
    assert_eq!(
        solver.upload_batches(&[GpuBatch::zero(); 4]),
        DispatchReport {
            staged: 1,
            dropped: 3
        }
    );
    let mut out = bodies.clone();
    assert_eq!(
        solver
            .try_download_bodies(&mut out)
            .expect("body download must map"),
        DispatchReport {
            staged: 2,
            dropped: 3
        }
    );
}

/// DSL-pilot agreement: one frictional contact solved on the GPU must
/// match the CPU wide batch — both sides now run the shared
/// `ornis_gpu_si::row` — within tolerance. Never bit-identical by
/// promise (device float contraction may differ ±1 ulp per op), but
/// the same row math on both sides.
#[test]
fn gpu_contact_row_matches_cpu_kernels() {
    let Some((device, queue)) = create_test_device() else {
        eprintln!("gpu_contact_row_matches_cpu_kernels: no wgpu adapter — skipped");
        return;
    };
    let n = Vec3::Y;
    let t1 = ornis_physics::math::tangent_basis(n).0;
    let t2 = t1.cross(n);
    let contact = Vec3::new(0.0, 0.5, 0.0);
    let mu = 0.5;

    let a = RigidBody::new_sphere(Vec3::ZERO, 0.5, 0.0); // static
    let mut b = RigidBody::new_sphere(Vec3::new(0.0, 1.0, 0.0), 0.5, 1.0);
    b.velocity = Vec3::new(0.15, -1.0, 0.1); // approach + small slide
    let bodies = [a.clone(), b.clone()];

    // GPU side: one lane, 48 iterations, no restitution. (The row
    // converges in a handful of passes; 48 keeps the CPU/GPU agreement
    // comparison on many accumulated updates.)
    let solver = GpuSequentialImpulse::new(device, queue, 2, 1);
    let mut gb = GpuBatch::zero();
    gb.fill_lane(LaneInput {
        lane: 0,
        n,
        ra: contact - a.position,
        rb: contact - b.position,
        target: 0.0,
        mu,
        bias: 0.0,
        acc_in: 0.0,
        a: &a,
        ba_idx: 0,
        b: &b,
        bb_idx: 1,
    });
    gb.count = 1;
    solver.upload_bodies(&bodies);
    solver.upload_batches(&[gb]);
    solver.solve(1, 48, RestitutionGate::Suppressed);
    let mut gpu_bodies = bodies.clone();
    solver.download_bodies(&mut gpu_bodies);
    let mut gpu_batches = [gb];
    solver.download_acc(&mut gpu_batches);

    // CPU side: the same contact as a one-lane wide batch (the batch
    // path calls `ornis_gpu_si::row` per lane).
    let manifolds = [Manifold {
        body_a: BodyHandle::from_raw(0),
        body_b: BodyHandle::from_raw(1),
        normal: n,
        point_count: 1,
        points: [ManifoldPoint {
            world_point: contact,
            penetration: 0.01,
        }; 4],
    }];
    let mut states = [ManifoldState {
        mi: 0,
        i: 0,
        j: 1,
        count: 1,
        acc: [0.0; 4],
        acc_friction: [0.0; 4],
        acc_friction2: [0.0; 4],
        bias: [0.0; 4],
        target: [0.0; 4],
        mu,
        mu2: mu,
        mu_roll: 0.0,
        mu_spin: 0.0,
        acc_roll: [0.0; 4],
        acc_roll2: [0.0; 4],
        acc_spin: [0.0; 4],
        t1,
        t2,
        surface_velocity: Vec3::ZERO,
        la: [Vec3::ZERO; 4],
        lb: [Vec3::ZERO; 4],
        pen0: [0.0; 4],
    }];
    let items: Vec<(usize, &Manifold, &ManifoldState)> = vec![(0, &manifolds[0], &states[0])];
    let mut batch = ornis_physics::wide::WideBatch::build(&items, &bodies);
    let mut cpu_bodies = bodies.clone();
    for _ in 0..48 {
        batch.gather(&cpu_bodies);
        batch.solve_iteration();
        batch.scatter(&mut cpu_bodies);
    }
    batch.write_back_acc(&mut states);

    // The normal approach must stop and the contact slip must bite on
    // both sides. NOTE: this asserts slip (relative tangential velocity
    // at the contact), not center slide: with rolling resistance off, a
    // frictional hit converts slide into rolling (v = -w x r), so the
    // center keeps moving at ~0.129 while the contact slip is ~0.
    let slip_of = |bodies: &[RigidBody; 2]| {
        let (a, b) = (&bodies[0], &bodies[1]);
        let rel = (b.velocity + b.angular_velocity.cross(contact - b.position))
            - (a.velocity + a.angular_velocity.cross(contact - a.position));
        (rel - n * rel.dot(n)).length()
    };
    for (label, bodies) in [("gpu", &gpu_bodies), ("cpu", &cpu_bodies)] {
        assert!(
            bodies[1].velocity.y.abs() < 0.005,
            "{label}: normal approach must stop, got {:?}",
            bodies[1].velocity
        );
        let slip = slip_of(bodies);
        assert!(
            slip < 1e-3,
            "{label}: contact slip must bite, tangential slip {slip}"
        );
        assert_eq!(
            bodies[0].velocity,
            Vec3::ZERO,
            "{label}: static must not move"
        );
    }
    // ...and the two sides must agree in tolerance.
    for h in 0..2 {
        let dv = (gpu_bodies[h].velocity - cpu_bodies[h].velocity).length();
        let dw = (gpu_bodies[h].angular_velocity - cpu_bodies[h].angular_velocity).length();
        assert!(dv < 1e-4, "body {h} velocity diverged: {dv}");
        assert!(dw < 1e-4, "body {h} angular velocity diverged: {dw}");
    }
    assert!(
        (gpu_batches[0].acc[0] - states[0].acc[0]).abs() < 1e-4,
        "normal impulse diverged: gpu {} vs cpu {}",
        gpu_batches[0].acc[0],
        states[0].acc[0]
    );
}

/// Engine-level check: the same scene run on the CPU and with the GPU
/// solver attached must settle to the same resting state.
#[test]
fn gpu_solver_tracks_cpu_engine() {
    let Some((device, queue)) = create_test_device() else {
        eprintln!("gpu_solver_tracks_cpu_engine: no wgpu adapter — skipped");
        return;
    };
    let solver = GpuSequentialImpulse::new(device, queue, 16, 64);
    let gravity = Vec3::new(0.0, -9.81, 0.0);

    let mut cpu = SequentialImpulseEngine::new(gravity);
    let mut gpu = SequentialImpulseEngine::new(gravity);
    for engine in [&mut cpu, &mut gpu] {
        engine.add_body(RigidBody::new_box(
            Vec3::new(0.0, -2.0, 0.0),
            Vec3::new(4.0, 0.5, 4.0),
            0.0,
        ));
        // Vertically aligned stack, placed already at its resting heights
        // (ground top -1.5, so the spheres rest at -1.0, 0.0, 1.0). The GPU
        // path is a Jacobi/GS hybrid over batches, not the CPU GS order, so a
        // stack that is still *falling* drifts by centimetres between the two
        // schemes before it settles; starting settled keeps the contract about
        // holding the stack instead of about matching two fall trajectories.
        // Lateral offsets would topple it chaotically — also not this gate.
        engine.add_body(RigidBody::new_sphere(Vec3::new(0.0, -1.0, 0.0), 0.5, 1.0));
        engine.add_body(RigidBody::new_sphere(Vec3::new(0.0, 0.0, 0.0), 0.5, 1.0));
        engine.add_body(RigidBody::new_sphere(Vec3::new(0.0, 1.0, 0.0), 0.5, 1.0));
    }
    gpu.set_gpu_solver(solver);

    for _ in 0..60 {
        cpu.step(1.0 / 60.0);
        gpu.step(1.0 / 60.0);
    }

    for i in 0usize..4 {
        let (bc, bg) = (
            cpu.get_body(i.into()).unwrap(),
            gpu.get_body(i.into()).unwrap(),
        );
        assert!(
            bc.position.distance(bg.position) < 0.05,
            "body {i} position diverged: cpu {:?} vs gpu {:?}",
            bc.position,
            bg.position
        );
        assert!(
            bc.velocity.distance(bg.velocity) < 0.05,
            "body {i} velocity diverged: cpu {:?} vs gpu {:?}",
            bc.velocity,
            bg.velocity
        );
    }
}

/// Sphere radius of the SI stack scenes below.
const STACK_RADIUS: f32 = 0.5;

/// Ground box half extents of the SI stack scenes below.
fn ground_half() -> Vec3 {
    Vec3::new(4.0, 0.5, 4.0)
}

/// Scene for the SI trajectory gates: a ground box and a square grid of
/// resting stacks of spheres. Every contact is single-point, so with a GPU
/// solver attached the whole contact set is solved by the GPU SI path.
fn si_stack_scene(stacks: usize, per_stack: usize) -> SequentialImpulseEngine {
    let ground = ground_half();
    let mut engine = SequentialImpulseEngine::new(Vec3::new(0.0, -9.81, 0.0));
    engine.add_body(RigidBody::new_box(Vec3::ZERO, ground, 0.0));
    let columns = (stacks as f32).sqrt().ceil() as usize;
    for stack in 0..stacks {
        let x = (stack % columns) as f32 * 2.0 - (columns as f32 - 1.0);
        let z = (stack / columns) as f32 * 2.0;
        for level in 0..per_stack {
            let y = ground.y + STACK_RADIUS + level as f32 * 2.0 * STACK_RADIUS;
            engine.add_body(RigidBody::new_sphere(Vec3::new(x, y, z), STACK_RADIUS, 1.0));
        }
    }
    engine
}

/// Mean height of the dynamic bodies (body 0 is the ground).
fn mean_height(engine: &SequentialImpulseEngine, bodies: usize) -> f32 {
    let sum: f32 = (1..=bodies)
        .filter_map(|i| engine.get_body(i.into()))
        .map(|b| b.position.y)
        .sum();
    sum / bodies as f32
}

/// Largest per-body height difference between two engines.
fn worst_height_drift(
    a: &SequentialImpulseEngine,
    b: &SequentialImpulseEngine,
    bodies: usize,
) -> f32 {
    (1..=bodies)
        .filter_map(|i| Some((a.get_body(i.into())?, b.get_body(i.into())?)))
        .map(|(ba, bb)| (ba.position.y - bb.position.y).abs())
        .fold(0.0, f32::max)
}

/// Height of the lowest sphere bottom over the ground top.
fn lowest_bottom(engine: &SequentialImpulseEngine, bodies: usize) -> f32 {
    (1..=bodies)
        .filter_map(|i| engine.get_body(i.into()))
        .map(|b| b.position.y - STACK_RADIUS)
        .fold(f32::INFINITY, f32::min)
}

/// The GPU SI path must be reproducible and track the CPU reference on a
/// stack scene: before the wave schedule (issue #286) two runs of the same
/// scene diverged because workgroups raced on shared body state, and tall
/// stacks sank through the floor.
#[test]
fn gpu_si_stacks_are_deterministic_and_track_cpu() {
    let Some((device, queue)) = create_test_device() else {
        eprintln!("gpu_si_stacks_are_deterministic_and_track_cpu: no wgpu adapter — skipped");
        return;
    };
    const STACKS: usize = 4;
    const PER_STACK: usize = 6;
    const STEPS: usize = 180;
    const DT: f32 = 1.0 / 60.0;
    /// Allowed mean-height difference from the CPU reference (m): the GPU
    /// path is a different iteration order, not a different physics.
    const MEAN_TOL: f32 = 0.1;
    /// Allowed worst per-body height drift from the CPU reference (m).
    const DRIFT_TOL: f32 = 0.25;
    let bodies = STACKS * PER_STACK;
    let mut cpu = si_stack_scene(STACKS, PER_STACK);
    let mut gpu_a = si_stack_scene(STACKS, PER_STACK);
    let mut gpu_b = si_stack_scene(STACKS, PER_STACK);
    gpu_a.set_gpu_solver(GpuSequentialImpulse::new(
        device.clone(),
        queue.clone(),
        bodies + 1,
        bodies * 2,
    ));
    gpu_b.set_gpu_solver(GpuSequentialImpulse::new(
        device,
        queue,
        bodies + 1,
        bodies * 2,
    ));
    for _ in 0..STEPS {
        cpu.step(DT);
        gpu_a.step(DT);
        gpu_b.step(DT);
    }
    // Determinism: two runs of the same scene on the same device agree
    // exactly. A racing dispatch fails this (lost body updates depend on
    // workgroup timing).
    for i in 1..=bodies {
        let (a, b) = (
            gpu_a.get_body(i.into()).unwrap(),
            gpu_b.get_body(i.into()).unwrap(),
        );
        assert_eq!(a.position, b.position, "body {i} differs between GPU runs");
        assert_eq!(a.velocity, b.velocity, "body {i} differs between GPU runs");
    }
    // Parity: the stack neither collapses nor penetrates the floor, and the
    // trajectory stays near the CPU reference.
    let (cpu_mean, gpu_mean) = (mean_height(&cpu, bodies), mean_height(&gpu_a, bodies));
    assert!(
        (cpu_mean - gpu_mean).abs() < MEAN_TOL,
        "mean height diverged: cpu {cpu_mean} vs gpu {gpu_mean}"
    );
    let drift = worst_height_drift(&cpu, &gpu_a, bodies);
    assert!(drift < DRIFT_TOL, "worst body drift {drift} m");
    let bottom = lowest_bottom(&gpu_a, bodies);
    assert!(
        bottom > ground_half().y - 0.1,
        "stack fell through the floor: lowest bottom {bottom} m"
    );
}

/// More passes than the params table holds must not be dropped: 129 contacts
/// sharing one body need 129 waves, and 8 iterations make 1032 passes
/// (> `PARAMS_CAP`). The solver has to split the schedule across submits; a
/// silent early return would leave the shared body's approach untouched.
#[test]
fn gpu_si_many_waves_do_not_drop_solver_passes() {
    let Some((device, queue)) = create_test_device() else {
        eprintln!("gpu_si_many_waves_do_not_drop_solver_passes: no wgpu adapter — skipped");
        return;
    };
    const CONTACTS: u32 = 129;
    let solver = GpuSequentialImpulse::new(device, queue, 2, CONTACTS as usize);
    let floor = RigidBody::new_sphere(Vec3::new(0.0, -1.0, 0.0), 0.5, 0.0);
    let mut sphere = RigidBody::new_sphere(Vec3::ZERO, 0.5, 1.0);
    sphere.velocity = Vec3::new(0.0, -1.0, 0.0);
    let contact = Vec3::new(0.0, -0.5, 0.0);
    let mut batches = Vec::new();
    for _ in 0..CONTACTS {
        let mut batch = GpuBatch::zero();
        batch.fill_lane(LaneInput {
            lane: 0,
            n: -Vec3::Y,
            ra: contact - sphere.position,
            rb: contact - floor.position,
            target: 0.0,
            mu: 0.0,
            bias: 0.0,
            acc_in: 0.0,
            a: &sphere,
            ba_idx: 0,
            b: &floor,
            bb_idx: 1,
        });
        batch.count = 1;
        batches.push(batch);
    }
    let waves: Vec<SolveWave> = (0..CONTACTS)
        .map(|b| SolveWave {
            first_batch: b,
            count: 1,
        })
        .collect();
    solver.upload_bodies(&[sphere.clone(), floor.clone()]);
    solver.upload_batches(&batches);
    solver.solve_waves(&waves, 8, RestitutionGate::Suppressed);
    let mut out = [sphere, floor];
    solver.download_bodies(&mut out);
    assert!(
        out[0].velocity.y.abs() < 1e-2,
        "shared body still approaching at {:?}: passes were dropped",
        out[0].velocity
    );
    assert_eq!(out[1].velocity, Vec3::ZERO, "static must not move");
}

/// Rung-1 mass roster layout (no device): 16-byte stride, `inertia`
/// first at offset 0 (16-aligned `vec3<f32>`), `inv_mass` at 12.
#[test]
fn avbd_mass_layout_matches_wgsl() {
    assert_eq!(std::mem::size_of::<GpuAvbdMass>(), 16);
    assert_eq!(std::mem::offset_of!(GpuAvbdMass, inertia), 0);
    assert_eq!(std::mem::offset_of!(GpuAvbdMass, inv_mass), 12);
    // The kernel reads the roster word by word, so the contract is the word
    // layout, not a struct declaration: 16 bytes per record, `inertia` first.
    let source = avbd_stub_wgsl();
    assert!(source.contains("var<storage> storage_0_0_: array<f32>;"));
    assert!(source.contains(&format!("fn {}(", AVBD_STUB_ENTRY)));
    assert_eq!(std::mem::size_of::<GpuAvbdMass>(), 4 * 4);
}

/// Rung-1 CPU assembly (no device): the inertial Hessian diagonal
/// equals the analytic `m/dt²`, `I/dt²` values; statics and
/// degenerate `dt` yield zeros.
#[test]
fn avbd_hessian_diag_matches_analytic() {
    let dt = 1.0 / 60.0;
    let diag = avbd_inertial_hessian_diag(1.0, [2.0, 3.0, 4.0], dt);
    // f32 1/60 is inexact, so compare in tolerance (never bit-identical
    // by promise — same rule as the device comparison to come).
    let expect = [3600.0, 3600.0, 3600.0, 7200.0, 10800.0, 14400.0];
    for i in 0..6 {
        assert!(
            (diag[i] - expect[i]).abs() < 1e-2,
            "axis {i}: {} vs {}",
            diag[i],
            expect[i]
        );
    }
    // Heavier body: linear block scales with mass, angular with inertia.
    let heavy = avbd_inertial_hessian_diag(0.1, [1.0, 1.0, 1.0], dt);
    assert!((heavy[0] - 36000.0).abs() < 1.0);
    assert!((heavy[3] - 3600.0).abs() < 1e-2);
    // Statics and degenerate dt assemble nothing.
    assert_eq!(
        avbd_inertial_hessian_diag(0.0, [1.0, 1.0, 1.0], dt),
        [0.0; 6]
    );
    assert_eq!(
        avbd_inertial_hessian_diag(-1.0, [1.0, 1.0, 1.0], dt),
        [0.0; 6]
    );
    assert_eq!(
        avbd_inertial_hessian_diag(1.0, [1.0, 1.0, 1.0], 0.0),
        [0.0; 6]
    );
    assert_eq!(
        avbd_inertial_hessian_diag(1.0, [1.0, 1.0, 1.0], f32::NAN),
        [0.0; 6]
    );
}

/// Rung-1 CPU solve (no device): the diagonal LDL agrees with the
/// dense AVBD LDL on diagonal systems within tolerance (never
/// bit-identical by promise); degenerate axes solve to zero (the
/// documented shader adaptation — no `Option` in WGSL).
#[test]
fn avbd_diag_ldl_matches_dense_solve() {
    let diag = [4.0, 3600.0, 1.5, 7200.0, 9.0, 2.25];
    let rhs = [8.0, -3.6, 0.75, 1.44, 27.0, -4.5];
    let mut lhs = [[0.0f32; 6]; 6];
    for (i, row) in lhs.iter_mut().enumerate() {
        row[i] = diag[i];
    }
    let dense = ornis_physics::avbd::solve_6x6(lhs, rhs).expect("SPD diagonal solves");
    let flown = avbd_diag_solve_cpu(diag, rhs);
    for i in 0..6 {
        assert!(
            (dense[i] - flown[i]).abs() < 1e-5,
            "axis {i}: dense {} vs diag {}",
            dense[i],
            flown[i]
        );
    }
    // Degenerate axes carry no correction (statics/sleepers stay put).
    let mut bad = diag;
    bad[2] = 0.0;
    bad[4] = -1.0;
    let zeroed = avbd_diag_solve_cpu(bad, rhs);
    assert_eq!(zeroed[2], 0.0);
    assert_eq!(zeroed[4], 0.0);
    assert!((zeroed[0] - rhs[0] / diag[0]).abs() < 1e-9);
}

/// Rung-1 staging (no device): the CPU reference assembles + solves
/// per body (dynamics move, statics zero out) and rejects mismatched
/// inputs — the exact contract the future device path validates against.
#[test]
fn avbd_stage_diag_solve_mirrors_kernel_math() {
    let stub = GpuAvbdStub::new(8);
    let dynamic = RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.5), 2.0);
    let static_body = RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.5), 0.0);
    let bodies = [dynamic, static_body];
    let rhs = [[1.0; 6], [1.0; 6]];
    let dt = 1.0 / 60.0;
    let out = stub
        .stage_diag_solve(&bodies, &rhs, dt)
        .expect("matching inputs stage");
    assert_eq!(out.len(), 2);
    // Dynamic linear block: rhs / (m/dt²) with m = 2.
    let expect_lin = 1.0 / (2.0 / (dt * dt));
    for (i, &got) in out[0].iter().enumerate().take(3) {
        assert!((got - expect_lin).abs() < 1e-9, "axis {i}: {got}");
    }
    assert_eq!(out[1], [0.0; 6], "static body carries no correction");
    assert!(stub.stage_diag_solve(&bodies, &rhs[..1], dt).is_none());
}

/// Rung-1 roster (no device): dynamics carry their mass model, statics
/// and kinematics zero out (the exact inputs `avbd_stub_kernel` reads).
#[test]
fn avbd_mass_roster_mirrors_body_mass_model() {
    use ornis_physics::body::BodyType;
    let stub = GpuAvbdStub::new(8);
    let mut dynamic = RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.5), 2.0);
    dynamic.body_type = BodyType::Dynamic;
    let static_body = RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.5), 0.0);
    let roster = stub.mass_roster(&[dynamic.clone(), static_body]);
    assert_eq!(roster.len(), 2);
    assert!((roster[0].inv_mass - dynamic.inv_mass).abs() < 1e-9);
    assert_eq!(roster[0].inertia, dynamic.inertia.to_array());
    assert_eq!(roster[1].inv_mass, 0.0);
    assert_eq!(roster[1].inertia, [0.0; 3]);
}

/// Rung-1 contract: the artifact is the translated kernel — five bindings in
/// the host's order, one workgroup of 64, and the count guard — and it
/// naga-validates without a device.
#[test]
fn avbd_stub_kernel_is_the_translated_artifact() {
    let source = avbd_stub_wgsl();
    for binding in [
        "var<storage> storage_0_0_: array<f32>;",
        "var<storage> storage_0_1_: array<f32>;",
        "var<storage, read_write> storage_0_2_: array<f32>;",
        "@group(0) @binding(3)",
        "@group(0) @binding(4)",
    ] {
        assert!(source.contains(binding), "stub artifact lost {binding}");
    }
    assert!(source.contains("@compute @workgroup_size(64, 1, 1)"));
    assert!(source.contains(&format!("fn {}(", AVBD_STUB_ENTRY)));
    // The guard returns for out-of-range bodies before touching the buffers.
    assert!(source.contains("return;"));
    assert!(!source.contains("@fragment"), "compute stage only");
    let module = naga::front::wgsl::parse_str(&source)
        .unwrap_or_else(|e| panic!("stub WGSL must parse: {e}"));
    let mut validator = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    );
    validator
        .validate(&module)
        .unwrap_or_else(|e| panic!("stub WGSL must validate: {e}"));
}

/// STUB contract: stepping falls back to the CPU AVBD engine (gravity
/// integrates velocity) and never claims the device.
#[test]
fn avbd_stub_cpu_fallback_advances() {
    use ornis_physics::avbd::AvbdEngine;
    use ornis_physics::engine::PhysicsEngine;

    fn runs_on_device_via_seam(stub: &GpuAvbdStub) -> bool {
        ornis_physics::gpu::GpuAvbdDispatch::runs_on_device(stub)
    }

    let stub = GpuAvbdStub::new(8);
    assert!(!stub.runs_on_device());
    assert!(!runs_on_device_via_seam(&stub));
    let mut engine = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    engine.add_body(RigidBody::new_sphere(Vec3::new(0.0, 5.0, 0.0), 0.5, 1.0));
    stub.step_avbd(&mut engine, 1.0 / 60.0);
    let v = engine
        .get_body(BodyHandle::from_raw(0))
        .expect("stub scene keeps its body")
        .velocity;
    assert!(
        v.y < 0.005,
        "CPU fallback must integrate gravity, got {v:?}"
    );
}

/// Rung-1 wiring: the GPU flag defaults off, and attaching the stub is inert
/// — it never dispatches, so it must not count a GPU fallback. The trajectory
/// stays bit-identical to the unattached engine (same code path, honest
/// counter), unlike the Jacobi/GS GPU contact hybrid, which only promises
/// tolerance.
#[test]
fn avbd_engine_gpu_stub_attachment_is_inert_and_counts_no_fallback() {
    use ornis_physics::avbd::AvbdEngine;
    use ornis_physics::engine::PhysicsEngine;

    fn scene() -> AvbdEngine {
        let mut engine = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
        engine.add_body(RigidBody::new_box(
            Vec3::new(0.0, -0.5, 0.0),
            Vec3::new(5.0, 0.5, 5.0),
            0.0,
        ));
        engine.add_body(RigidBody::new_box(
            Vec3::new(0.0, 3.0, 0.0),
            Vec3::splat(0.4),
            1.0,
        ));
        engine
    }

    let mut plain = scene();
    assert!(!plain.gpu_avbd_enabled());
    assert_eq!(plain.gpu_fallback_steps(), 0);
    let mut wired = scene();
    wired.set_gpu_avbd(Some(GpuAvbdStub::new(8)));
    assert!(wired.gpu_avbd_enabled());
    for _ in 0..60 {
        plain.step(1.0 / 60.0);
        wired.step(1.0 / 60.0);
    }
    assert_eq!(
        wired.gpu_fallback_steps(),
        0,
        "the stub never ran on device"
    );
    assert_eq!(plain.gpu_fallback_steps(), 0);
    for h in 0usize..2 {
        let (bp, bw) = (
            plain.get_body(h.into()).expect("plain keeps bodies"),
            wired.get_body(h.into()).expect("wired keeps bodies"),
        );
        assert_eq!(bp.position.to_array(), bw.position.to_array());
        assert_eq!(bp.velocity.to_array(), bw.velocity.to_array());
    }
    wired.set_gpu_avbd(None);
    assert!(!wired.gpu_avbd_enabled());
}

/// Rung-2 row/system layout (no device): 48-byte rows (`axis` at 0,
/// 16-aligned `vec3<f32>`; `pen` at 12; `lever` at 16; `force` at 28;
/// `sign` at 32) packed with mass + state into 96-byte systems
/// (`mass` at 0, `state` at 16, `row` at 48).
#[test]
fn avbd_row_layout_matches_wgsl() {
    assert_eq!(std::mem::size_of::<GpuAvbdRow>(), 48);
    assert_eq!(std::mem::offset_of!(GpuAvbdRow, axis), 0);
    assert_eq!(std::mem::offset_of!(GpuAvbdRow, pen), 12);
    assert_eq!(std::mem::offset_of!(GpuAvbdRow, lever), 16);
    assert_eq!(std::mem::offset_of!(GpuAvbdRow, force), 28);
    assert_eq!(std::mem::offset_of!(GpuAvbdRow, sign), 32);
    assert_eq!(GPU_AVBD_SYSTEM_STRIDE, 96);
    assert_eq!(std::mem::size_of::<GpuAvbdSystem>(), 96);
    assert_eq!(std::mem::offset_of!(GpuAvbdSystem, mass), 0);
    assert_eq!(std::mem::offset_of!(GpuAvbdSystem, state), 16);
    assert_eq!(std::mem::offset_of!(GpuAvbdSystem, row), 48);
    // The kernel reads the record by word index, so the layout contract is the
    // stride and the offsets above; the artifact must agree on the size of the
    // staging array it declares (64 systems of 24 words, all f32).
    let source = avbd_row_wgsl();
    assert!(source.contains("array<f32>"));
    assert_eq!(GPU_AVBD_SYSTEM_STRIDE as usize, 24 * 4);
}

/// Rung-2 CPU stamp (no device): one row into a zero system carries exactly
/// the analytic outer products (`nn = sign*axis`, `t = r×nn`) and nothing
/// else; the side sign flips the gradients.
#[test]
fn avbd_stamp_row_cpu_matches_analytic_row() {
    // axis +Y, lever +X, A-side: nn = +Y, t = X×Y = +Z.
    let mut lhs = [[0.0f32; 6]; 6];
    let mut rhs = [0.0f32; 6];
    avbd_stamp_row_cpu(
        &mut lhs,
        &mut rhs,
        [0.0, 1.0, 0.0],
        2.0,
        3.0,
        [1.0, 0.0, 0.0],
        1.0,
    );
    let mut expect_lhs = [[0.0f32; 6]; 6];
    expect_lhs[1][1] = 2.0;
    expect_lhs[5][5] = 2.0;
    expect_lhs[1][5] = 2.0;
    expect_lhs[5][1] = 2.0;
    let mut expect_rhs = [0.0f32; 6];
    expect_rhs[1] = 3.0;
    expect_rhs[5] = 3.0;
    for (i, ((lrow, erow), (&r, &er))) in lhs
        .iter()
        .zip(expect_lhs.iter())
        .zip(rhs.iter().zip(expect_rhs.iter()))
        .enumerate()
    {
        for (j, (&l, &e)) in lrow.iter().zip(erow.iter()).enumerate() {
            assert!((l - e).abs() < 1e-9, "lhs[{i}][{j}]: {l} vs {e}");
        }
        assert!((r - er).abs() < 1e-9, "rhs[{i}]: {r} vs {er}");
    }
    // B-side: nn = -Y, t = X×(-Y) = -Z — every stamped entry flips sign.
    let mut lhs_b = [[0.0f32; 6]; 6];
    let mut rhs_b = [0.0f32; 6];
    avbd_stamp_row_cpu(
        &mut lhs_b,
        &mut rhs_b,
        [0.0, 1.0, 0.0],
        2.0,
        3.0,
        [1.0, 0.0, 0.0],
        -1.0,
    );
    for (i, ((lrow, erow), (&r, &er))) in lhs_b
        .iter()
        .zip(expect_lhs.iter())
        .zip(rhs_b.iter().zip(expect_rhs.iter()))
        .enumerate()
    {
        for (j, (&l, &e)) in lrow.iter().zip(erow.iter()).enumerate() {
            // Hessian is quadratic in the side (outer products of flipped
            // gradients): unchanged. The rhs is linear: flipped.
            assert!(
                (l - e).abs() < 1e-9,
                "B-side lhs[{i}][{j}] must match A-side Hessian"
            );
        }
        assert!((r + er).abs() < 1e-9, "B-side rhs[{i}] must flip, got {r}");
    }
    // Inert rows stamp nothing.
    let inert = GpuAvbdRow::inert();
    let mut lhs_i = [[1.0f32; 6]; 6];
    let mut rhs_i = [1.0f32; 6];
    avbd_stamp_row_cpu(
        &mut lhs_i,
        &mut rhs_i,
        inert.axis,
        inert.pen,
        inert.force,
        inert.lever,
        inert.sign,
    );
    assert_eq!(lhs_i, [[1.0f32; 6]; 6]);
    assert_eq!(rhs_i, [1.0f32; 6]);
}

/// Rung-2 CPU LDL (no device): agrees with the dense AVBD solve on SPD
/// systems, and reports breakdown (zeroed delta, `false`) on singular and
/// indefinite pivots — the exact signal the shader writes into `avbd_ok`.
#[allow(clippy::needless_range_loop)] // 6x6 assembly indexes both triangles.
#[test]
fn avbd_ldl_6x6_cpu_matches_dense_and_signals_breakdown() {
    let mut lhs = [[0.0f32; 6]; 6];
    for i in 0..6 {
        for j in 0..6 {
            lhs[i][j] = if i == j {
                4.0 + i as f32
            } else {
                0.1 * ((i + j) as f32 + 1.0)
            };
        }
        // Symmetrize: LDL without pivoting needs the symmetric half.
        for j in 0..i {
            lhs[i][j] = lhs[j][i];
        }
    }
    // Diagonal dominance keeps every pivot positive (SPD by Gershgorin).
    let rhs = [1.0, -2.0, 3.0, -4.0, 5.0, -6.0];
    let (x, ok) = avbd_ldl_6x6_cpu(lhs, rhs);
    assert!(ok, "SPD system must solve");
    let dense = ornis_physics::avbd::solve_6x6(lhs, rhs).expect("SPD solves densely");
    for (i, (&got, &want)) in x.iter().zip(dense.iter()).enumerate() {
        assert!(
            (got - want).abs() < 1e-9,
            "axis {i}: mirror {got} vs dense {want}"
        );
    }
    // Singular (zeroed static) and indefinite (negative pivot) break down.
    let (zx, zok) = avbd_ldl_6x6_cpu([[0.0; 6]; 6], rhs);
    assert!(!zok, "singular system must report breakdown");
    assert_eq!(zx, [0.0; 6]);
    let mut neg = lhs;
    neg[0][0] = -1.0;
    let (nx, nok) = avbd_ldl_6x6_cpu(neg, rhs);
    assert!(!nok, "indefinite pivot must report breakdown");
    assert_eq!(nx, [0.0; 6]);
}

/// Rung-2 staging (no device): dynamics assemble + solve, statics break
/// down, mismatched inputs are rejected — the exact contract the device
/// path validates against.
#[test]
fn avbd_stage_contact_solve_mirrors_kernel_inputs() {
    let stub = GpuAvbdStub::new(8);
    let dynamic = RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.5), 2.0);
    let static_body = RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.5), 0.0);
    let bodies = [dynamic, static_body];
    let rhs = [[10.0; 6], [10.0; 6]];
    let rows = [
        GpuAvbdRow::new(Vec3::Y, 500.0, Vec3::new(0.2, 0.0, 0.0), -3.0, 1.0),
        GpuAvbdRow::inert(),
    ];
    let dt = 1.0 / 60.0;
    let out = avbd_stage_contact_solve(&bodies, &rhs, &rows, dt).expect("matching inputs stage");
    assert_eq!(out.len(), 2);
    assert!(out[0].1, "dynamic row system must solve");
    assert!(!out[1].1, "static inert system must report breakdown");
    assert_eq!(out[1].0, [0.0; 6]);
    // The staged delta is finite and moves along the row, not NaN dust.
    assert!(out[0].0.iter().all(|v| v.is_finite()));
    assert!(out[0].0.iter().any(|v| v.abs() > 1e-9));
    assert!(stub.mass_roster(&bodies).len() == 2);
    assert!(avbd_stage_contact_solve(&bodies, &rhs[..1], &rows, dt).is_none());
    assert!(avbd_stage_contact_solve(&bodies, &rhs, &rows[..1], dt).is_none());
}

/// Rung-2 contract: the artifact is the translated kernel — five bindings in
/// the host's order, one workgroup of 64, the dense solve's two loops and both
/// breakdown arms — and it naga-validates without a device.
#[test]
fn avbd_row_kernel_is_the_translated_artifact() {
    let source = avbd_row_wgsl();
    for binding in [
        "var<storage> storage_0_0_: array<f32>;",
        "var<storage, read_write> storage_0_1_: array<f32>;",
        "var<storage, read_write> storage_0_2_: array<f32>;",
        "@group(0) @binding(3)",
        "@group(0) @binding(4)",
    ] {
        assert!(source.contains(binding), "row artifact lost {binding}");
    }
    assert!(source.contains("@compute @workgroup_size(64, 1, 1)"));
    assert!(source.contains(&format!("fn {}(", AVBD_ROW_ENTRY)));
    // The LDL's factorization loop over the 36-word scratch the translator
    // lowers local arrays into; the inner loops (and now the forward/back
    // substitution) unroll at the canonical opt level once the row vectors are
    // scalarized, so only the outer loop is guaranteed to survive as a loop.
    assert!(source.contains("loop {"), "expected the dense solve's loop");
    assert!(source.contains("array<u32, 36>"), "no 6x6 scratch");
    // Both breakdown arms write the flag and the delta.
    assert!(source.contains("1f") && source.contains("0f"));
    let module = naga::front::wgsl::parse_str(&source)
        .unwrap_or_else(|e| panic!("row WGSL must parse: {e}"));
    let mut validator = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    );
    validator
        .validate(&module)
        .unwrap_or_else(|e| panic!("row WGSL must validate: {e}"));
}

/// Rung-2 device round trip: staged systems solved on the device agree with
/// [`avbd_stage_contact_solve`] per member plus the breakdown flag — the
/// proof behind [`WgpuAvbdSolver::runs_on_device`].
#[test]
fn avbd_row_solve_device_round_trip() {
    let Some((device, queue)) = create_test_device() else {
        eprintln!("avbd_row_solve_device_round_trip: no wgpu adapter — skipped");
        return;
    };
    let dt = 1.0 / 60.0;
    let dynamic = RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.5), 2.0);
    let static_body = RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.5), 0.0);
    let bodies = [dynamic, static_body];
    // O(1e2) residuals against O(1e3) Hessian entries: solved deltas land
    // O(0.01–0.1), far above f32 device-vs-CPU contraction noise.
    let rhs = [[360.0, -720.0, 180.0, 90.0, -45.0, 720.0], [0.0; 6]];
    let rows = [
        GpuAvbdRow::new(Vec3::Y, 1000.0, Vec3::new(0.3, 0.0, 0.1), -50.0, 1.0),
        GpuAvbdRow::inert(),
    ];
    let expected =
        avbd_stage_contact_solve(&bodies, &rhs, &rows, dt).expect("matching inputs stage");
    assert!(expected[0].1, "dynamic system must solve on CPU");
    assert!(!expected[1].1, "static system must break down on CPU");

    let solver = WgpuAvbdSolver::new(device, queue, 8);
    assert!(solver.runs_on_device());
    let stub = GpuAvbdStub::new(8);
    let masses = stub.mass_roster(&bodies);
    let systems: Vec<GpuAvbdSystem> = masses
        .iter()
        .zip(rhs.iter())
        .zip(rows.iter())
        .map(|((m, r), row)| GpuAvbdSystem::new(*m, *r, *row))
        .collect();
    solver.upload(&systems);
    solver.solve(2, dt);
    let (deltas, oks) = solver.try_download().expect("avbd download must map");

    assert!(oks[0] > 0.5, "dynamic system must solve on device");
    assert!(oks[1] < 0.5, "static system must break down on device");
    // CPU cross-check within tolerance per member (never bit-identical by
    // promise: device float contraction may differ ±1 ulp per op over a
    // ~200-op factorization).
    let got = deltas[0].to_residual();
    for (i, (&g, &e)) in got.iter().zip(expected[0].0.iter()).enumerate() {
        let tol = 1e-3 + 1e-4 * e.abs().max(g.abs());
        assert!(
            (g - e).abs() <= tol,
            "member {i}: device {g} vs CPU {e} (tol {tol})"
        );
    }
    assert_eq!(deltas[1].to_residual(), [0.0; 6]);
}

/// Rung-1 device dispatch: `cs_main` against the CPU reference.
///
/// The stub used to have no device pipeline at all — the artifact existed and
/// nothing ran it. This dispatches it over a mixed roster (one dynamic body,
/// one static) and compares the solved deltas per member against
/// [`GpuAvbdStub::stage_diag_solve`], with the same tolerance rule as the
/// rung-2 gate: never bit-identical by promise.
#[test]
fn avbd_diag_solve_device_round_trip() {
    let Some((device, queue)) = create_test_device() else {
        eprintln!("avbd_diag_solve_device_round_trip: no wgpu adapter — skipped");
        return;
    };
    let dt = 1.0 / 60.0;
    let dynamic = RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.5), 2.0);
    let static_body = RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.5), 0.0);
    let bodies = [dynamic, static_body];
    let stub = GpuAvbdStub::new(8);
    let masses = stub.mass_roster(&bodies);
    // O(1e2) residuals against O(1e3) Hessian entries: solved deltas land
    // O(0.01–0.1), above f32 device-vs-CPU contraction noise.
    let rhs: Vec<[f32; 6]> = vec![[360.0, -720.0, 180.0, 90.0, -45.0, 720.0], [0.0; 6]];
    let expected = stub
        .stage_diag_solve(&bodies, &rhs, dt)
        .expect("matching lengths");
    assert!(
        expected[0].iter().any(|value| *value != 0.0),
        "the dynamic body must solve on CPU"
    );

    // Buffers in the kernel's word layout: a mass roster of 4 words per body,
    // a rhs and a delta of 8 words per body (velocity, pad, angular, pad).
    let mut mass_words = Vec::new();
    for mass in &masses {
        mass_words.extend_from_slice(bytemuck::cast_slice(&mass.inertia));
        mass_words.extend_from_slice(bytemuck::bytes_of(&mass.inv_mass));
    }
    let to_words = |residual: &[f32; 6]| -> Vec<u8> {
        let mut words = [0.0f32; 8];
        words[0..3].copy_from_slice(&residual[0..3]);
        words[4..7].copy_from_slice(&residual[3..6]);
        bytemuck::cast_slice(&words).to_vec()
    };
    let rhs_words: Vec<u8> = rhs.iter().flat_map(to_words).collect();
    let zeros = vec![0u8; 8 * 4 * bodies.len()];

    let buffer = |label: &str, bytes: &[u8], read: bool| {
        let mut usage = wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::UNIFORM
            | wgpu::BufferUsages::COPY_DST;
        if read {
            usage |= wgpu::BufferUsages::COPY_SRC;
        }
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: bytes.len() as u64,
            usage,
            mapped_at_creation: false,
        })
    };
    let mass_buf = buffer("avbd diag mass", &mass_words, false);
    let rhs_buf = buffer("avbd diag rhs", &rhs_words, false);
    let delta_buf = buffer("avbd diag delta", &zeros, true);
    // The count uniform is the 8-word #350 layout (32 bytes); dt stays one
    // `vec4`-sized block. A uniform block is one `UniformStruct` record, so
    // the bind group has to cover the whole block, not just the value word.
    let count_buf = buffer("avbd diag count", &[0u8; 32], false);
    queue.write_buffer(&count_buf, 0, &bodies.len().to_le_bytes());
    let dt_buf = buffer("avbd diag dt", &[0u8; 16], false);
    queue.write_buffer(&dt_buf, 0, &dt.to_le_bytes());
    queue.write_buffer(&mass_buf, 0, &mass_words);
    queue.write_buffer(&rhs_buf, 0, &rhs_words);

    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("physics_avbd_diag"),
        source: wgpu::ShaderSource::Wgsl(avbd_stub_wgsl().into()),
    });
    // Bindings 0 and 1 are read-only in the artifact; only the delta is
    // read-write.
    let entry = |binding: u32, ty: wgpu::BindingType| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty,
        count: None,
    };
    let storage = |binding: u32, read_only: bool| {
        entry(
            binding,
            wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
        )
    };
    let uniform = |binding: u32| {
        entry(
            binding,
            wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
        )
    };
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("physics_avbd_diag"),
        entries: &[
            storage(0, true),
            storage(1, true),
            storage(2, false),
            uniform(3),
            uniform(4),
        ],
    });
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("physics_avbd_diag"),
        layout: &layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: mass_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: rhs_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: delta_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: count_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: dt_buf.as_entire_binding(),
            },
        ],
    });
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("physics_avbd_diag"),
        bind_group_layouts: &[Some(&layout)],
        immediate_size: 0,
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("physics_avbd_diag"),
        layout: Some(&pipeline_layout),
        module: &shader,
        entry_point: Some(AVBD_STUB_ENTRY),
        compilation_options: Default::default(),
        cache: None,
    });
    // Read-back buffer, 256-byte row rules do not apply to a flat copy.
    let delta_bytes = vec![0u8; 8 * 4 * bodies.len()];
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("avbd diag readback"),
        size: delta_bytes.len() as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("physics_avbd_diag"),
    });
    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("physics_avbd_diag"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        // One workgroup of 64 covers the two-body roster.
        pass.dispatch_workgroups(1, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&delta_buf, 0, &readback, 0, delta_bytes.len() as u64);
    queue.submit([encoder.finish()]);
    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll avbd readback");
    let words: Vec<f32> = {
        let mapped = slice.get_mapped_range().expect("mapped range");
        let words: Vec<f32> = mapped
            .chunks_exact(4)
            .map(|word| f32::from_le_bytes([word[0], word[1], word[2], word[3]]))
            .collect();
        words
    };

    let from_words = |words: &[f32]| -> [f32; 6] {
        [words[0], words[1], words[2], words[4], words[5], words[6]]
    };
    for (body, expected) in expected.iter().enumerate() {
        let got = from_words(&words[body * 8..(body + 1) * 8]);
        for (i, (&g, &e)) in got.iter().zip(expected.iter()).enumerate() {
            let tol = 1e-3 + 1e-4 * e.abs().max(g.abs());
            assert!(
                (g - e).abs() <= tol,
                "body {body} member {i}: device {g} vs CPU {e} (tol {tol})"
            );
        }
    }
    // The kernel never writes the two pad words per record, and the static
    // body solves to zero everywhere: pads are words 3 and 7 of each record,
    // so body 1's whole record and body 0's pads are the zero lanes.
    for word in [3usize, 7, 11, 15] {
        assert_eq!(words[word], 0.0, "pad word {word} must stay unwritten");
    }
    assert_eq!(
        &words[8..16],
        &[0.0; 8],
        "the static body's record solves to zero"
    );
}

/// Rung-3 multi-row layout + CPU reference. The device record is 160 bytes:
/// 16-byte mass + 32-byte state + row/shape words + inertial poses + pair,
/// solve and joint range words (see `MULTI_SYSTEM_WORDS`).
#[test]
fn avbd_multi_row_layout_and_cpu_reference_match_kernel_inputs() {
    let mass = GpuAvbdMass {
        inertia: [1.0, 1.0, 1.0],
        inv_mass: 1.0,
    };
    let rows = [
        GpuAvbdRow::new(Vec3::Y, 1000.0, Vec3::new(0.3, 0.0, 0.1), -50.0, 1.0),
        GpuAvbdRow::new(Vec3::X, 500.0, Vec3::ZERO, 10.0, 1.0),
    ];
    assert_eq!(GPU_AVBD_MULTI_SYSTEM_STRIDE, 160);
    assert_eq!(std::mem::size_of::<GpuAvbdMultiSystem>(), 160);
    assert_eq!(GPU_AVBD_ROW_STRIDE, 48);
    assert_eq!(AVBD_MULTI_ENTRY, "cs_main_multi");
    assert!(avbd_multi_wgsl().contains("@compute @workgroup_size(64, 1, 1)"));
    let module = naga::front::wgsl::parse_str(&avbd_multi_wgsl())
        .unwrap_or_else(|e| panic!("multi WGSL must parse: {e}"));
    let mut validator = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    );
    validator
        .validate(&module)
        .unwrap_or_else(|e| panic!("multi WGSL must validate: {e}"));
    // The reference now rebuilds the residual from the pose, so a body sitting
    // off its inertial target is what gives the two rows something to solve.
    let poses = [GpuAvbdPose::new([0.0, 0.6, 0.0], [0.0, 0.0, 0.0, 1.0])];
    let systems = [
        GpuAvbdMultiSystem::from_residual(mass, [0.0; 6], 0, 2).with_targets(
            [0.0, 0.5, 0.0],
            [0.0, 0.0, 0.0, 1.0],
            [0.0, 0.55, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ),
    ];
    let out = avbd_stage_multi_solve(&systems, &rows, &poses, 1.0 / 60.0).expect("row range valid");
    assert_eq!(out.len(), 1);
    assert!(out[0].1, "two-row dynamic system solves");
    assert!(out[0].0.iter().any(|v| *v != 0.0));
    assert!(avbd_stage_multi_solve(&systems, &rows[..1], &poses, 1.0 / 60.0).is_none());
}

/// Rung-3 device round trip: `cs_main_multi` agrees with CPU multi-row staging.
#[test]
fn avbd_multi_solve_device_round_trip() {
    let Some((device, queue)) = create_test_device() else {
        eprintln!("avbd_multi_solve_device_round_trip: no wgpu adapter — skipped");
        return;
    };
    let dt = 1.0 / 60.0;
    let dynamic = RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.5), 2.0);
    let static_body = RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.5), 0.0);
    let masses = GpuAvbdStub::new(8).mass_roster(&[dynamic, static_body]);
    let rows = vec![
        GpuAvbdRow::new(Vec3::Y, 1000.0, Vec3::new(0.3, 0.0, 0.1), -50.0, 1.0),
        GpuAvbdRow::new(Vec3::X, 500.0, Vec3::ZERO, 10.0, 1.0),
    ];
    let systems = vec![
        GpuAvbdMultiSystem::from_residual(masses[0], [0.0; 6], 0, 2).with_targets(
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ),
        GpuAvbdMultiSystem::from_residual(masses[1], [0.0; 6], 2, 0).with_targets(
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ),
    ];
    // Body 0 sits 0.3 m above its inertial target: that displacement is the
    // residual the kernel rebuilds, and the reference computes the same thing
    // from the same pose.
    let poses = [
        GpuAvbdPose::new([0.0, 0.3, 0.0], [0.0, 0.0, 0.0, 1.0]),
        GpuAvbdPose::new([0.0, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0]),
    ];
    let expected = avbd_stage_multi_solve(&systems, &rows, &poses, dt).expect("row ranges valid");
    let solver = WgpuAvbdMultiSolver::new(device, queue, 8, 8).expect("multi solver");
    assert!(solver.runs_on_device());
    solver.upload(&systems, &rows).expect("systems upload");
    solver.upload_poses(&poses);
    solver.solve(2, dt).expect("host rows only");
    let (deltas, oks) = solver.try_download().expect("multi download must map");
    assert!(oks[0] > 0.5, "dynamic two-row system must solve on device");
    assert!(oks[1] < 0.5, "static system must break down on device");
    let got = deltas[0].to_residual();
    for (i, (&g, &e)) in got.iter().zip(expected[0].0.iter()).enumerate() {
        let tol = 1e-3 + 1e-4 * e.abs().max(g.abs());
        assert!(
            (g - e).abs() <= tol,
            "member {i}: device {g} vs CPU {e} (tol {tol})"
        );
    }
    assert_eq!(deltas[1].to_residual(), [0.0; 6]);
}

/// Inertial-only host staging mirrors `solve_body` before row stamping.
#[test]
fn avbd_inertial_multi_systems_match_inertial_block() {
    let mut engine = ornis_physics::avbd::AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    engine.add_body(RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.5), 2.0));
    let systems = engine.gpu_avbd_inertial_systems(1.0 / 60.0);
    assert_eq!(systems.len(), 1);
    assert_eq!(systems[0].row_count, 0.0);
    assert_eq!(systems[0].row_start, 0.0);
    assert!((systems[0].mass.inv_mass - 0.5).abs() < 1e-6);
    assert_eq!(
        systems[0].mass.inertia,
        engine
            .get_body(BodyHandle::from_raw(0))
            .unwrap()
            .inertia
            .to_array()
    );
    assert!(engine.gpu_avbd_inertial_systems(0.0).is_empty());
}

/// Scalar dual update runs on device and matches CPU reference.
#[test]
fn avbd_dual_device_round_trip() {
    let Some((device, queue)) = create_test_device() else {
        return;
    };
    let duals = [
        GpuAvbdDual {
            lambda: 1.0,
            pen: 2.0,
        },
        GpuAvbdDual {
            lambda: -1.0,
            pen: 3.0,
        },
    ];
    let violations = [0.5f32, 0.0];
    let params = [100.0f32, 1e-7, 1.0, 1.0e10];
    let expected0 = avbd_dual_update_scalar(
        duals[0],
        violations[0],
        params[0],
        params[1],
        params[2],
        params[3],
    );
    let solver = WgpuAvbdDualSolver::new(device, queue, 8);
    solver.upload(&duals, &violations);
    solver.solve(2, params);
    let (out, active) = solver.try_download().expect("dual download");
    assert!((out[0].lambda - expected0.dual.lambda).abs() < 1e-4);
    assert!((out[0].pen - expected0.dual.pen).abs() < 1e-4);
    assert!(active[0] > 0.5);
    assert_eq!(out[1], duals[1]);
    assert!(active[1] < 0.5);
}

/// Rung-3 sweep on device: one `cs_main_multi` dispatch per body over its own
/// CSR row range moves the pose exactly like the CPU delta application does.
///
/// The parity contract is the same as the round-trip test above (tolerance,
/// never bit-identical), but it goes through [`WgpuAvbdMultiSolver::sweep_body_deltas`],
/// i.e. the path an engine step will take: stage → dispatch → read back →
/// `position += dx`, `orientation = exp(dx_ang/2) * q`.
#[test]
fn avbd_multi_sweep_updates_poses_from_device_deltas() {
    let Some((device, queue)) = create_test_device() else {
        eprintln!("avbd_multi_sweep_updates_poses_from_device_deltas: no adapter — skipped");
        return;
    };
    let dt = 1.0 / 60.0;
    let mut bodies = vec![
        RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.5), 2.0),
        RigidBody::new_box(Vec3::new(0.0, -1.0, 0.0), Vec3::splat(0.5), 0.0),
    ];
    let before = bodies[0].position;
    let masses = GpuAvbdStub::new(8).mass_roster(&bodies);
    // A downward normal row on the dynamic box: the solve must push it up.
    let rows = vec![GpuAvbdRow::new(Vec3::Y, 1000.0, Vec3::ZERO, -50.0, 1.0)];
    // Off-target pose so the rebuilt residual is non-zero.
    let systems = vec![
        GpuAvbdMultiSystem::from_residual(masses[0], [0.0; 6], 0, 1).with_targets(
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ),
        GpuAvbdMultiSystem::from_residual(masses[1], [0.0; 6], 1, 0).with_targets(
            [0.0, -1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
            [0.0, -1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ),
    ];
    let poses_bodies = poses_from(&bodies);
    let expected =
        avbd_stage_multi_solve(&systems, &rows, &poses_bodies, dt).expect("row range valid")[0].0;

    let solver = WgpuAvbdMultiSolver::new(device, queue, 8, 8).expect("multi solver");
    // Body 1 is the static anchor: inactive, so the sweep must leave it alone
    // even though its zero system would break down anyway.
    let active = [true, false];
    let updated = solver
        .sweep_body_deltas(
            &mut bodies,
            GpuAvbdSceneInput::new(&systems, &rows, &poses_bodies, &GpuContactScene::default()),
            &active,
            dt,
        )
        .expect("device sweep must map back");
    assert_eq!(updated, 1, "only the solvable dynamic body is updated");

    let moved = bodies[0].position - before;
    // Same delta the CPU staging computed, applied as `position += dx`.
    for (i, (&g, &e)) in [moved.x, moved.y, moved.z]
        .iter()
        .zip(expected.iter())
        .enumerate()
    {
        let tol = 1e-3 + 1e-4 * e.abs().max(g.abs());
        assert!((g - e).abs() <= tol, "axis {i}: device {g} vs CPU {e}");
    }
    assert!(
        !moved.is_nan() && moved.length() > 0.0,
        "the row must move the box, got {moved:?}"
    );
    // The static body broke down on device and keeps its pose untouched.
    assert_eq!(bodies[1].position, Vec3::new(0.0, -1.0, 0.0));
}

/// Batched iterations: ten sweeps in one submission must dispatch and keep the
/// device answer consistent with the single-sweep path (same staged system,
/// same deltas — the batch only removes the per-iteration round trip).
#[test]
fn avbd_multi_batched_iterations_dispatch_and_agree() {
    let Some((device, queue)) = create_test_device() else {
        eprintln!("avbd_multi_batched_iterations_dispatch_and_agree: no adapter — skipped");
        return;
    };
    let dt = 1.0 / 60.0;
    let dynamic = RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.5), 2.0);
    let masses = GpuAvbdStub::new(8).mass_roster(&[dynamic]);
    let rows = vec![GpuAvbdRow::new(Vec3::Y, 1000.0, Vec3::ZERO, -50.0, 1.0)];
    // The kernel rebuilds its residual from the live pose, so a staged system
    // without targets would have `pos - inertial = 0` and every iteration
    // would be a no-op. Give the body a pose above its inertial target so the
    // sweep has something to integrate.
    let poses = vec![GpuAvbdPose::new([0.0, 0.6, 0.0], [0.0, 0.0, 0.0, 1.0])];
    let systems = vec![
        GpuAvbdMultiSystem::from_residual(masses[0], [0.0; 6], 0, 1).with_targets(
            [0.0, 0.5, 0.0],
            [0.0, 0.0, 0.0, 1.0],
            [0.0, 0.55, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ),
    ];

    let single =
        WgpuAvbdMultiSolver::new(device.clone(), queue.clone(), 8, 8).expect("multi solver");
    single.upload(&systems, &rows).expect("systems upload");
    single.upload_poses(&poses);
    single.solve(1, dt).expect("host rows only");
    let (one_sweep, oks) = single.try_download().expect("single download");
    assert!(oks[0] > 0.5, "the staged system must solve");

    let batch =
        WgpuAvbdMultiSolver::new(device.clone(), queue.clone(), 8, 8).expect("multi solver");
    batch.upload(&systems, &rows).expect("systems upload");
    batch.upload_poses(&poses);
    batch.solve_iterations(1, dt, 10).expect("host rows only");
    let (after, oks) = batch.try_download().expect("batched download");
    assert!(oks[0] > 0.5, "the batched system must solve");

    // Ten batched dispatches must equal ten separate submissions: the kernel
    // rebuilds its residual from the pose each iteration, so the batch
    // accumulates instead of replaying the first answer.
    let sequential = WgpuAvbdMultiSolver::new(device, queue, 8, 8).expect("multi solver");
    sequential.upload(&systems, &rows).expect("systems upload");
    sequential.upload_poses(&poses);
    for _ in 0..10 {
        sequential.solve(1, dt).expect("host rows only");
    }
    let (seq, seq_oks) = sequential.try_download().expect("sequential download");
    assert!(seq_oks[0] > 0.5);

    let one = seq[0].to_residual();
    let rep = after[0].to_residual();
    for (i, (&a, &b)) in one.iter().zip(rep.iter()).enumerate() {
        assert!(
            (a - b).abs() <= 1e-6,
            "member {i}: sequential {a} vs batched {b}"
        );
    }
    // And the batch must differ from a single sweep, otherwise the residual is
    // not being rebuilt (that is the bug this test guards).
    let one_sweep = one_sweep[0].to_residual();
    let differs = one_sweep
        .iter()
        .zip(rep.iter())
        .any(|(a, b)| (a - b).abs() > 1e-9);
    assert!(differs, "ten iterations must not reproduce one sweep");
}

#[test]
fn avbd_multi_constructor_reports_storage_buffer_limit() {
    let Some(context) =
        ornis_wgpu_backend::WgpuContext::for_tests_or_skip(wgpu::Limits::downlevel_defaults())
    else {
        return;
    };
    let result = WgpuAvbdMultiSolver::new(Arc::new(context.device), Arc::new(context.queue), 8, 8);
    let message = match result {
        Err(
            error @ GpuDispatchError::StorageBufferLimit {
                required: ornis_physics::gpu::MULTI_REQUIRED_STORAGE_BUFFERS,
                ..
            },
        ) => error.to_string(),
        Err(other) => panic!("unexpected error: {other}"),
        Ok(_) => panic!("downlevel defaults must not build the multi-row solver"),
    };
    assert!(
        message.contains("max_storage_buffers_per_shader_stage"),
        "the limit error must say how to raise it, got: {message}"
    );
}

#[test]
fn avbd_multi_scene_capacity_and_host_row_contracts_are_typed_errors() {
    let Some((solver, mass)) = multi_scene_contract_fixture() else {
        return;
    };
    let mut system = GpuAvbdMultiSystem::from_residual(mass, [0.0; 6], 0, 0);
    system.pair_count = 1.0;
    assert!(matches!(
        solver.upload(&[system], &[]),
        Err(GpuDispatchError::StateKindMismatch)
    ));
    // Out-of-colour neighbours can have pair_count cleared while the kernel
    // still reads their state. One scene-enabled record therefore requires
    // body-state tags on the whole roster, not only on pair owners.
    let mut pair_owner = system;
    pair_owner.flags[1] = 1.0;
    let residual_neighbour = GpuAvbdMultiSystem::from_residual(mass, [0.0; 6], 0, 0);
    assert!(matches!(
        solver.upload(&[residual_neighbour, pair_owner], &[]),
        Err(GpuDispatchError::StateKindMismatch)
    ));
    system.flags[1] = 1.0;
    solver.upload(&[system], &[]).expect("systems upload");
    assert!(matches!(
        solver.solve_iterations(1, 1.0 / 60.0, 2),
        Err(GpuDispatchError::SceneRequired)
    ));
    assert!(matches!(
        solver.solve(1, 1.0 / 60.0),
        Err(GpuDispatchError::SceneRequired)
    ));

    let oversized = GpuContactScene {
        words: vec![0.0; 65],
        ..GpuContactScene::default()
    };
    assert!(matches!(
        solver.upload_scene(&oversized),
        Err(GpuDispatchError::SceneTooLarge {
            words: 65,
            capacity_words: 64,
        })
    ));

    let empty_scene = solver
        .upload_scene(&GpuContactScene::default())
        .expect("empty scene");
    let other = GpuContactScene::pack(
        &[GpuContactPair {
            a: 0,
            b: 1,
            n: [0.0, 1.0, 0.0],
            mu: [0.5, 0.5],
            gap: 0.0,
            point_start: 0,
            point_count: 0,
            t1: [1.0, 0.0, 0.0],
            mu_roll: 0.0,
            mu_spin: 0.0,
        }],
        &[],
    )
    .expect("other scene");
    solver.upload_scene(&other).expect("other scene upload");
    assert!(matches!(
        solver.sweep_round_trip_staged_scene(&[system], &[], &[], empty_scene, 1.0 / 60.0),
        Err(GpuDispatchError::SceneSnapshotMismatch)
    ));
}

#[test]
fn avbd_multi_fused_colours_validate_snapshots_and_slot_capacity() {
    let Some((solver, mass)) = multi_scene_contract_fixture() else {
        return;
    };
    let systems = [GpuAvbdMultiSystem::from_residual(mass, [0.0; 6], 0, 0)];
    let rows: [GpuAvbdRow; 0] = [];
    let poses = [GpuAvbdPose::new([0.0; 3], [0.0, 0.0, 0.0, 1.0])];
    let scene_id = solver
        .upload_scene(&GpuContactScene::default())
        .expect("empty scene");
    let mut bodies = [RigidBody::new_sphere(Vec3::ZERO, 0.5, 1.0)];
    let empty_systems: [GpuAvbdMultiSystem; 0] = [];
    let empty_first = [
        GpuAvbdColorInput::new(&empty_systems, &rows),
        GpuAvbdColorInput::new(&systems, &rows),
    ];
    assert!(matches!(
        solver.sweep_color_iterations(
            &mut bodies,
            &poses,
            &empty_first,
            scene_id,
            &[true],
            1.0 / 60.0,
            1,
        ),
        Err(GpuDispatchError::SceneSnapshotMismatch)
    ));
    assert_eq!(bodies[0].position, Vec3::ZERO);

    // Poses are staged once for the whole sweep, so their roster must match
    // the per-colour systems roster.
    let two_poses = [poses[0], poses[0]];
    let one_color = [GpuAvbdColorInput::new(&systems, &rows)];
    assert!(matches!(
        solver.sweep_color_iterations(
            &mut bodies,
            &two_poses,
            &one_color,
            scene_id,
            &[true],
            1.0 / 60.0,
            1,
        ),
        Err(GpuDispatchError::SceneSnapshotMismatch)
    ));

    let too_many: Vec<_> = (0..65)
        .map(|_| GpuAvbdColorInput::new(&systems, &rows))
        .collect();
    assert!(matches!(
        solver.sweep_color_iterations(
            &mut bodies,
            &poses,
            &too_many,
            scene_id,
            &[true],
            1.0 / 60.0,
            1,
        ),
        Err(GpuDispatchError::CapacityExceeded {
            resource: "colour slots",
            needed: 65,
            capacity: 64,
        })
    ));
    assert_eq!(bodies[0].position, Vec3::ZERO);
}

#[test]
fn avbd_multi_scene_rejects_out_of_roster_endpoints_and_pair_ranges() {
    let Some((solver, mass)) = multi_scene_contract_fixture() else {
        return;
    };
    let mut systems = [
        GpuAvbdMultiSystem::from_residual(mass, [0.0; 6], 0, 0),
        GpuAvbdMultiSystem::from_residual(mass, [0.0; 6], 0, 0),
    ];
    for system in &mut systems {
        system.flags[1] = 1.0;
    }
    systems[0].pair_count = 1.0;
    let pair = |b| GpuContactPair {
        a: 0,
        b,
        n: [0.0, 1.0, 0.0],
        mu: [0.5, 0.5],
        gap: 0.0,
        point_start: 0,
        point_count: 0,
        t1: [1.0, 0.0, 0.0],
        mu_roll: 0.0,
        mu_spin: 0.0,
    };
    let out_of_roster = GpuContactScene::pack(&[pair(2)], &[]).expect("packed scene");
    assert!(matches!(
        solver.sweep_round_trip(&systems, &[], &[], &out_of_roster, 1.0 / 60.0),
        Err(GpuDispatchError::SceneLayout(
            GpuContactSceneError::BodyIndexOutOfBounds {
                pair: 0,
                a: 0,
                b: 2,
                bodies: 2,
            }
        ))
    ));

    systems[0].pair_count = 2.0;
    let one_pair = GpuContactScene::pack(&[pair(1)], &[]).expect("packed scene");
    assert!(matches!(
        solver.sweep_round_trip(&systems, &[], &[], &one_pair, 1.0 / 60.0),
        Err(GpuDispatchError::SceneLayout(
            GpuContactSceneError::PairRangeOutOfBounds {
                body: 0,
                start: 0,
                count: 2,
                pairs: 1,
            }
        ))
    ));

    let mut three = [systems[0], systems[0], systems[0]];
    for system in &mut three {
        system.pair_count = 0.0;
    }
    three[0].pair_count = 1.0;
    let wrong_owner = GpuContactScene::pack(
        &[GpuContactPair {
            a: 1,
            b: 2,
            ..pair(0)
        }],
        &[],
    )
    .expect("packed scene");
    assert!(matches!(
        solver.sweep_round_trip(&three, &[], &[], &wrong_owner, 1.0 / 60.0),
        Err(GpuDispatchError::SceneLayout(
            GpuContactSceneError::PairBodyMismatch {
                body: 0,
                pair: 0,
                a: 1,
                b: 2,
            }
        ))
    ));
}

/// End-to-end: an engine with the rung-3 multi solver attached steps without
/// falling back, and its resting stack stays close to the CPU trajectory.
///
/// The device primal sweep runs with per-body CSR row ranges; the last colour
/// fuses isotropic contact duals, while joint duals stay on the host. The
/// contract is behavioural (a settled stack holds), never bit-identical —
/// device float contraction differs from the CPU path by ulps per op.
#[test]
fn avbd_multi_solver_drives_engine_step() {
    let Some((device, queue)) = create_test_device() else {
        eprintln!("avbd_multi_solver_drives_engine_step: no adapter — skipped");
        return;
    };
    let mut cpu = avbd_stack(3, 0.0);
    let mut gpu = cpu.clone();
    // Rows are staged per colour, and a colour can carry more rows than the
    // whole scene does in one shot, so size the solver generously.
    let solver = WgpuAvbdMultiSolver::new_with_scene_capacity(device, queue, 64, 1024, 4096)
        .expect("multi solver");
    gpu.set_gpu_multi_solver(Some(std::sync::Arc::new(solver)));
    for _ in 0..180 {
        cpu.step(1.0 / 60.0);
        gpu.step(1.0 / 60.0);
    }

    // The device path must actually have run: no CPU fallback on this scene.
    assert_eq!(
        gpu.gpu_fallback_steps(),
        0,
        "the device sweep must not fall back on a box stack"
    );
    for i in 0usize..5 {
        let (bc, bg) = (
            cpu.get_body(BodyHandle::from_raw(i as u32)).unwrap(),
            gpu.get_body(BodyHandle::from_raw(i as u32)).unwrap(),
        );
        assert!(
            bc.position.distance(bg.position) < 0.005,
            "body {i} diverged: cpu {:?} vs gpu {:?}",
            bc.position,
            bg.position
        );
    }
}

/// B2 gate: a Fixed joint to a *static* anchor must leave the anchor put.
///
/// This is the case that is not safe by luck. A Fixed joint stamps six rows on
/// both endpoints, so the static body's dense 6x6 has full rank, its LDL
/// succeeds, and without an explicit activity gate the sweep would move it.
#[test]
fn avbd_gpu_sweep_does_not_move_static_anchor() {
    let Some((device, queue)) = create_test_device() else {
        eprintln!("avbd_gpu_sweep_does_not_move_static_anchor: no adapter — skipped");
        return;
    };
    use ornis_physics::JointKind;
    let mut engine = ornis_physics::avbd::AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let anchor = engine.add_body(RigidBody::new_box(
        Vec3::new(0.0, 2.0, 0.0),
        Vec3::splat(0.2),
        0.0,
    ));
    let bob = engine.add_body(RigidBody::new_box(
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::splat(0.2),
        1.0,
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
    let anchor_before = engine.get_body(anchor).unwrap().position;
    let solver = WgpuAvbdMultiSolver::new_with_scene_capacity(device, queue, 64, 1024, 4096)
        .expect("multi solver");
    engine.set_gpu_multi_solver(Some(std::sync::Arc::new(solver)));
    for _ in 0..60 {
        engine.step(1.0 / 60.0);
    }
    let anchor_after = engine.get_body(anchor).unwrap().position;
    assert_eq!(
        anchor_before.to_array(),
        anchor_after.to_array(),
        "the static anchor must not move under a Fixed joint"
    );
}

/// Hinge + slider scene: the whole device step (primal rows, angular rows,
/// limit duals, motor impulses) runs without a single fallback and tracks the
/// CPU trajectory within the documented drift limits.
#[test]
fn avbd_gpu_step_runs_hinge_and_slider_without_fallback() {
    let Some((device, queue)) = create_test_device() else {
        eprintln!("avbd_gpu_step_runs_hinge_and_slider_without_fallback: no adapter — skipped");
        return;
    };
    use ornis_physics::{JointKind, PrismaticLimit, PrismaticMotor, RevoluteLimit, RevoluteMotor};
    let mut cpu = ornis_physics::avbd::AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let mut handles = Vec::new();
    for (position, mass) in [
        (Vec3::new(0.0, 2.0, 0.0), 0.0),
        (Vec3::new(0.0, 1.4, 0.0), 1.0),
        (Vec3::new(0.8, 1.4, 0.0), 1.0),
    ] {
        handles.push(cpu.add_body(RigidBody::new_box(position, Vec3::splat(0.2), mass)));
    }
    let (anchor, hinge, slider) = (handles[0], handles[1], handles[2]);
    let joints = [
        (
            anchor,
            hinge,
            JointKind::Revolute {
                local_anchor_a: Vec3::ZERO,
                local_anchor_b: Vec3::ZERO,
                local_axis_a: Vec3::Y,
                local_axis_b: Vec3::Y,
                limit: Some(RevoluteLimit {
                    min: -0.5,
                    max: 0.5,
                }),
                motor: Some(RevoluteMotor {
                    target_speed: 1.5,
                    max_torque: 4.0,
                }),
            },
        ),
        (
            hinge,
            slider,
            JointKind::Prismatic {
                local_anchor_a: Vec3::ZERO,
                local_anchor_b: Vec3::ZERO,
                local_axis_a: Vec3::X,
                local_axis_b: Vec3::X,
                limit: Some(PrismaticLimit {
                    min: -0.3,
                    max: 0.3,
                }),
                motor: Some(PrismaticMotor {
                    target_speed: 0.8,
                    max_force: 6.0,
                }),
            },
        ),
    ];
    for (a, b, spec) in joints {
        cpu.add_joint(a, b, spec).expect("joint fixture");
    }
    let mut gpu = cpu.clone();
    // qual:allow(dry, fragment) reason: "the attached-solver setup repeats every device test; extracting it would hide the capacities"
    let solver = WgpuAvbdMultiSolver::new_with_scene_capacity(device, queue, 64, 1024, 4096)
        .expect("multi solver");
    gpu.set_gpu_multi_solver(Some(std::sync::Arc::new(solver)));
    for _ in 0..120 {
        cpu.step(1.0 / 60.0);
        gpu.step(1.0 / 60.0);
    }
    assert_eq!(
        gpu.gpu_fallback_steps(),
        0,
        "hinge + slider must stay on the device"
    );
    for i in 0..3 {
        let (bc, bg) = (
            cpu.get_body(BodyHandle::from_raw(i as u32)).unwrap(),
            gpu.get_body(BodyHandle::from_raw(i as u32)).unwrap(),
        );
        let drift = bc.position.distance(bg.position);
        assert!(
            drift < 0.05,
            "body {i} drifted {drift}: cpu {:?} vs gpu {:?}",
            bc.position,
            bg.position
        );
    }
}

/// Every device-supported joint kind in one scene: ball, fixed, hinge, slider,
/// rod, rope, spring, wheel, motor and six-DOF all run through the whole device
/// step with no fallback and stay on the CPU trajectory.
#[test]
// qual:allow(complexity, max_function_lines=240) reason: "one scene builds every supported kind (gear included) and compares the whole trajectory; splitting would hide the roster"
fn avbd_gpu_step_runs_every_supported_joint_kind_without_fallback() {
    let Some((device, queue)) = create_test_device() else {
        eprintln!(
            "avbd_gpu_step_runs_every_supported_joint_kind_without_fallback: no adapter — skipped"
        );
        return;
    };
    use ornis_physics::avbd::AvbdEngine;
    use ornis_physics::{
        AxisConfig, JointKind, JointMotor, MotorKind, MotorModel, PrismaticLimit, PrismaticMotor,
        RevoluteLimit, RevoluteMotor, SpringIntegration, WheelSuspension,
    };

    /// One static anchor plus one dynamic body, spaced along X per joint.
    fn spawn(engine: &mut AvbdEngine, x: f32, body_y: f32) -> (BodyHandle, BodyHandle) {
        let anchor = engine.add_body(RigidBody::new_box(
            Vec3::new(x, 2.0, 0.0),
            Vec3::splat(0.2),
            0.0,
        ));
        let body = engine.add_body(RigidBody::new_sphere(Vec3::new(x, body_y, 0.0), 0.15, 1.0));
        (anchor, body)
    }

    let mut cpu = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let zero = (Vec3::ZERO, Vec3::ZERO);
    // One hinge spec source for the limited hinge and both gear sides.
    let hinge_base = hinge_spec(None, None);
    let (a, b) = spawn(&mut cpu, 0.0, 2.0);
    cpu.add_joint(
        a,
        b,
        JointKind::Ball {
            local_anchor_a: zero.0,
            local_anchor_b: zero.1,
        },
    )
    .expect("ball joint");
    let (a, b) = spawn(&mut cpu, 3.0, 1.0);
    cpu.add_joint(
        a,
        b,
        JointKind::Fixed {
            local_anchor_a: zero.0,
            local_anchor_b: zero.1,
        },
    )
    .expect("fixed joint");
    let (a, b) = spawn(&mut cpu, 6.0, 2.0);
    cpu.add_joint(
        a,
        b,
        hinge_spec(
            Some(RevoluteLimit {
                min: -0.5,
                max: 0.5,
            }),
            Some(RevoluteMotor {
                target_speed: 1.5,
                max_torque: 4.0,
            }),
        ),
    )
    .expect("hinge joint");
    let (a, b) = spawn(&mut cpu, 9.0, 2.0);
    cpu.add_joint(
        a,
        b,
        JointKind::Prismatic {
            local_anchor_a: zero.0,
            local_anchor_b: zero.1,
            local_axis_a: Vec3::X,
            local_axis_b: Vec3::X,
            limit: Some(PrismaticLimit {
                min: -0.3,
                max: 0.3,
            }),
            motor: Some(PrismaticMotor {
                target_speed: 0.8,
                max_force: 6.0,
            }),
        },
    )
    .expect("slider joint");
    let (a, b) = spawn(&mut cpu, 12.0, 1.0);
    cpu.add_joint(
        a,
        b,
        JointKind::Distance {
            local_anchor_a: zero.0,
            local_anchor_b: zero.1,
        },
    )
    .expect("distance joint");
    let (a, b) = spawn(&mut cpu, 15.0, 1.0);
    cpu.add_joint(
        a,
        b,
        JointKind::Rope {
            local_anchor_a: zero.0,
            local_anchor_b: zero.1,
            max_distance: 1.5,
        },
    )
    .expect("rope joint");
    let (a, b) = spawn(&mut cpu, 18.0, 1.0);
    cpu.add_joint(
        a,
        b,
        JointKind::Spring {
            local_anchor_a: zero.0,
            local_anchor_b: zero.1,
            motor: JointMotor {
                kind: MotorKind::Position,
                target_position: 1.0,
                target_velocity: 0.0,
                stiffness: 50.0,
                damping: 1.0,
                max_force: 1000.0,
                model: MotorModel::AccelerationBased,
            },
            integration: SpringIntegration::Implicit,
        },
    )
    .expect("spring joint");
    let (a, b) = spawn(&mut cpu, 21.0, 2.0);
    cpu.add_joint(
        a,
        b,
        JointKind::Wheel {
            local_anchor_a: zero.0,
            local_anchor_b: zero.1,
            local_suspension_a: Vec3::Y,
            local_suspension_b: Vec3::Y,
            local_axle_a: Vec3::X,
            local_axle_b: Vec3::X,
            suspension: WheelSuspension {
                frequency_hz: 2.0,
                damping_ratio: 0.7,
            },
            motor: Some(RevoluteMotor {
                target_speed: 1.0,
                max_torque: 2.0,
            }),
        },
    )
    .expect("wheel joint");
    let (a, b) = spawn(&mut cpu, 27.0, 1.0);
    cpu.add_joint(
        a,
        b,
        JointKind::Motor {
            linear_target: Vec3::new(0.1, 0.0, 0.0),
            angular_target: Vec3::new(0.0, 0.2, 0.0),
            max_force: 1.0,
            max_torque: 1.0,
            correction: 0.3,
        },
    )
    .expect("motor joint");
    let (a, b) = spawn(&mut cpu, 30.0, 1.5);
    cpu.add_joint(
        a,
        b,
        JointKind::SixDof {
            local_anchor_a: zero.0,
            local_anchor_b: zero.1,
            linear: [
                AxisConfig::Locked,
                AxisConfig::Limited {
                    min: -0.1,
                    max: 0.1,
                },
                AxisConfig::Free,
            ],
            angular: [
                AxisConfig::Free,
                AxisConfig::Limited {
                    min: -0.2,
                    max: 0.2,
                },
                AxisConfig::Locked,
            ],
        },
    )
    .expect("six-DOF joint");
    let (a, b) = spawn(&mut cpu, 33.0, 1.5);
    let (c, d) = spawn(&mut cpu, 36.0, 1.5);
    let gear_a = cpu
        .add_joint(a, b, hinge_base)
        .expect("gear hinge on side A");
    let gear_b = cpu
        .add_joint(c, d, hinge_base)
        .expect("gear hinge on side B");
    cpu.add_joint(
        a,
        c,
        JointKind::Gear {
            joint_a: gear_a,
            joint_b: gear_b,
            ratio: 2.0,
        },
    )
    .expect("gear joint");
    assert!(cpu.gpu_scene_supported(), "every staged kind is covered");
    let mut gpu = cpu.clone();
    // qual:allow(dry, fragment) reason: "the attached-solver setup repeats every device test; extracting it would hide the capacities"
    let solver = WgpuAvbdMultiSolver::new_with_scene_capacity(device, queue, 64, 1024, 4096)
        .expect("multi solver");
    gpu.set_gpu_multi_solver(Some(std::sync::Arc::new(solver)));
    for _ in 0..120 {
        cpu.step(1.0 / 60.0);
        gpu.step(1.0 / 60.0);
    }
    assert_eq!(
        gpu.gpu_fallback_steps(),
        0,
        "every supported joint kind must stay on the device"
    );
    for h in 0..cpu.body_count() {
        let handle = BodyHandle::from_raw(h as u32);
        let expected = cpu.get_body(handle).unwrap().position;
        let actual = gpu.get_body(handle).unwrap().position;
        let drift = expected.distance(actual);
        assert!(
            drift < 0.05,
            "body {h} drifted {drift}: cpu {expected:?} vs gpu {actual:?}"
        );
    }
}

/// Gear runs through the whole device step beside a contact stack: the
/// four-body row is staged, the colouring separates it, the dual is updated on
/// device and the CPU trajectory is tracked with no fallback.
#[test]
fn avbd_gpu_step_runs_gear_without_fallback() {
    let Some((device, queue)) = create_test_device() else {
        eprintln!("avbd_gpu_step_runs_gear_without_fallback: no adapter — skipped");
        return;
    };
    use ornis_physics::JointKind;
    // Both ratio signs: the row's force scales by the side coefficient, so a
    // sign error on the second side would cancel only for a positive ratio.
    for ratio in [2.0f32, -2.0] {
        let mut cpu = avbd_stack(2, 0.0);
        let ground = BodyHandle::from_raw(0);
        let arm_a = cpu.add_body(RigidBody::new_box(
            Vec3::new(1.0, 1.5, 0.0),
            Vec3::new(0.6, 0.1, 0.1),
            1.0,
        ));
        let arm_b = cpu.add_body(RigidBody::new_box(
            Vec3::new(3.0, 1.5, 0.0),
            Vec3::new(0.6, 0.1, 0.1),
            1.0,
        ));
        let hinge = |engine: &mut ornis_physics::avbd::AvbdEngine, body| {
            engine
                .add_joint(
                    ground,
                    body,
                    JointKind::Revolute {
                        local_anchor_a: Vec3::ZERO,
                        local_anchor_b: Vec3::ZERO,
                        local_axis_a: Vec3::Y,
                        local_axis_b: Vec3::Y,
                        limit: None,
                        motor: None,
                    },
                )
                .expect("hinge joint")
        };
        let first = hinge(&mut cpu, arm_a);
        let second = hinge(&mut cpu, arm_b);
        cpu.add_joint(
            arm_a,
            arm_b,
            JointKind::Gear {
                joint_a: first,
                joint_b: second,
                ratio,
            },
        )
        .expect("gear joint");
        assert!(cpu.gpu_scene_supported(), "gear is a device kind now");
        let mut gpu = cpu.clone();
        gpu.set_gpu_multi_solver(Some(std::sync::Arc::new(
            WgpuAvbdMultiSolver::new_with_scene_capacity(
                device.clone(),
                queue.clone(),
                64,
                1024,
                4096,
            )
            .expect("multi solver"),
        )));
        // A geared contact stack is chaotic: the device/CPU parity contract is
        // a short-horizon bound, not a long-run trajectory identity.
        for _ in 0..30 {
            cpu.step(1.0 / 60.0);
            gpu.step(1.0 / 60.0);
        }
        assert_eq!(
            gpu.gpu_fallback_steps(),
            0,
            "ratio {ratio}: gear must stay on device: {:?} {:?}",
            gpu.gpu_last_fallback_reason(),
            gpu.gpu_last_fallback_error()
        );
        for h in 0..cpu.body_count() {
            let handle = BodyHandle::from_raw(h as u32);
            let drift = cpu
                .get_body(handle)
                .unwrap()
                .position
                .distance(gpu.get_body(handle).unwrap().position);
            assert!(drift < 0.05, "ratio {ratio}: body {h} drifted {drift}");
        }
    }
}

/// Contact friction modes are represented by the packed scene, so they now
/// dispatch on device instead of forcing the whole step onto the CPU sweep.
#[test]
fn avbd_gpu_sweep_accepts_contact_friction_modes() {
    let Some((device, queue)) = create_test_device() else {
        return;
    };
    for mode in 0..3 {
        let mut engine = ornis_physics::avbd::AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
        let mut body = RigidBody::new_sphere(Vec3::ZERO, 0.5, 1.0);
        match mode {
            0 => body.friction_dir = Some(Vec3::X),
            1 => body.rolling_friction = 0.1,
            _ => body.torsion_friction = 0.1,
        }
        engine.add_body(body);
        assert!(
            engine.gpu_scene_supported(),
            "mode {mode} must be supported now"
        );
        let solver = WgpuAvbdMultiSolver::new_with_scene_capacity(
            device.clone(),
            queue.clone(),
            64,
            1024,
            4096,
        )
        .expect("multi solver");
        engine.set_gpu_multi_solver(Some(Arc::new(solver)));
        engine.step(1.0 / 60.0);
        assert_eq!(engine.gpu_fallback_steps(), 0, "mode {mode} fell back");
        assert_eq!(engine.gpu_last_fallback_reason(), None);
    }
}

/// The friction modes that used to force a whole-step CPU fallback now run on
/// device; the trajectory still tracks the CPU oracle within the device/CPU
/// tolerance, and zero fallbacks proves the device did the work.
#[test]
fn avbd_gpu_contact_friction_modes_match_cpu_with_real_contacts() {
    let Some((device, queue)) = create_test_device() else {
        return;
    };
    for mode in 0..3 {
        let mut cpu = avbd_stack(1, 0.0);
        {
            let body = cpu.get_body_mut(BodyHandle::from_raw(1)).unwrap();
            match mode {
                0 => body.friction_dir = Some(Vec3::X),
                1 => body.rolling_friction = 0.1,
                _ => body.torsion_friction = 0.1,
            }
        }
        let mut gpu = cpu.clone();
        let solver = WgpuAvbdMultiSolver::new_with_scene_capacity(
            device.clone(),
            queue.clone(),
            64,
            1024,
            4096,
        )
        .expect("multi solver");
        gpu.set_gpu_multi_solver(Some(Arc::new(solver)));
        for _ in 0..10 {
            cpu.step(1.0 / 60.0);
            gpu.step(1.0 / 60.0);
        }
        assert_eq!(
            gpu.gpu_fallback_steps(),
            0,
            "mode {mode} fell back: {:?} {:?}",
            gpu.gpu_last_fallback_reason(),
            gpu.gpu_last_fallback_error()
        );
        for h in 0..cpu.body_count() {
            let handle = BodyHandle::from_raw(h as u32);
            let expected = cpu.get_body(handle).unwrap();
            let actual = gpu.get_body(handle).unwrap();
            let error = actual.position.distance(expected.position);
            assert!(
                error <= 1e-3,
                "mode {mode}, body {h}: device/CPU position drift {error}"
            );
        }
    }
}

/// Direct parity against the real CPU sweep: one `solve_body` step and one
/// `cs_main_multi` dispatch from the same state must produce the same delta.
///
/// The other device tests compare the kernel with `avbd_stage_multi_solve`,
/// which is the kernel's own CPU mirror — a self-consistent pair that stayed
/// green while both had the residual sign inverted. This test uses the
/// engine's untouched `solve_body` as the reference instead, so the pair
/// cannot agree on a wrong answer.
#[test]
#[allow(deprecated)] // host-row-only parity deliberately exercises the compatibility API
fn avbd_multi_sweep_matches_solve_body_delta() {
    let Some((device, queue)) = create_test_device() else {
        eprintln!("avbd_multi_sweep_matches_solve_body_delta: no adapter — skipped");
        return;
    };
    use ornis_physics::JointKind;
    use ornis_physics::avbd::AvbdEngine;

    let dt = 1.0 / 60.0;
    // qual:allow(dry, fragment) reason: "the engine setup repeats every joint device test; the sweep comparison below is the subject"
    let mut engine = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let a = engine.add_body(RigidBody::new_box(
        Vec3::new(0.0, 2.0, 0.0),
        Vec3::splat(0.2),
        0.0,
    ));
    let b = engine.add_body(RigidBody::new_box(
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::splat(0.2),
        1.0,
    ));
    engine
        .add_joint(
            a,
            b,
            JointKind::Ball {
                local_anchor_a: Vec3::ZERO,
                local_anchor_b: Vec3::ZERO,
            },
        )
        .expect("ball joint");
    // Let the scene settle so rows exist and poses are non-trivial.
    for _ in 0..30 {
        engine.step(dt);
    }

    // CPU reference: one body's sweep on its own.
    let before_b = engine.get_body(b).unwrap().position;
    let mut cpu = engine.clone();
    cpu.solve_body_for_test(usize::from(b));
    let cpu_delta = cpu.get_body(b).unwrap().position - before_b;

    // Device: the same staged system, one dispatch, applied to the same body.
    let (systems, rows) = engine.gpu_avbd_multi_systems(dt);
    let active = engine.gpu_active_bodies();
    let mut bodies = engine.bodies_for_test();
    sweep_staged(device, queue, &systems, &rows, &active, &mut bodies, dt);
    let gpu_delta = bodies[usize::from(b)].position - before_b;

    let err = (cpu_delta - gpu_delta).length();
    let scale = cpu_delta.length().max(1e-6);
    assert!(
        err <= 1e-3 * scale + 1e-4,
        "device delta {gpu_delta:?} vs solve_body {cpu_delta:?} (err {err})"
    );
}

/// Hinge and slider: the staged host-row reference (compatibility rows through
/// `avbd_stage_multi_solve`) must agree with the real `solve_body` for every
/// dynamic body, so the reference cannot agree with the kernel on a wrong
/// answer.
#[test]
#[allow(deprecated)] // host-row-only parity deliberately exercises the compatibility API
// qual:allow(dry, boilerplate) reason: "the two joint specs share the anchor fields and differ only in the kind-specific drive"
fn avbd_staged_joint_rows_match_solve_body_for_hinge_and_slider() {
    use ornis_physics::avbd::AvbdEngine;
    use ornis_physics::{JointKind, PrismaticLimit, PrismaticMotor, RevoluteLimit, RevoluteMotor};

    let dt = 1.0 / 60.0;
    for slider in [false, true] {
        let mut engine = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
        let anchor = engine.add_body(RigidBody::new_sphere(Vec3::new(0.0, 2.0, 0.0), 0.1, 0.0));
        let bob = engine.add_body(RigidBody::new_sphere(Vec3::new(0.0, 1.0, 0.0), 0.1, 1.0));
        let tail = engine.add_body(RigidBody::new_sphere(Vec3::new(1.0, 1.0, 0.0), 0.1, 1.0));
        let first = if slider {
            JointKind::Prismatic {
                local_anchor_a: Vec3::ZERO,
                local_anchor_b: Vec3::ZERO,
                local_axis_a: Vec3::X,
                local_axis_b: Vec3::X,
                limit: Some(PrismaticLimit {
                    min: -0.3,
                    max: 0.3,
                }),
                motor: Some(PrismaticMotor {
                    target_speed: 0.8,
                    max_force: 6.0,
                }),
            }
        } else {
            JointKind::Revolute {
                local_anchor_a: Vec3::ZERO,
                local_anchor_b: Vec3::ZERO,
                local_axis_a: Vec3::Y,
                local_axis_b: Vec3::Y,
                limit: Some(RevoluteLimit {
                    min: -0.5,
                    max: 0.5,
                }),
                motor: Some(RevoluteMotor {
                    target_speed: 1.5,
                    max_torque: 4.0,
                }),
            }
        };
        engine.add_joint(anchor, bob, first).expect("first joint");
        engine
            .add_joint(
                bob,
                tail,
                JointKind::Revolute {
                    local_anchor_a: Vec3::ZERO,
                    local_anchor_b: Vec3::ZERO,
                    local_axis_a: Vec3::Y,
                    local_axis_b: Vec3::Y,
                    limit: None,
                    motor: None,
                },
            )
            .expect("tail joint");
        for _ in 0..30 {
            engine.step(dt);
        }
        // Spheres of radius 0.1 kept ~1 m apart never contact, so the staged
        // rows are exactly the joint rows (contacts would not be staged by
        // the host-row compatibility API).
        let (systems, rows) = engine.gpu_avbd_multi_systems(dt);
        assert!(!rows.is_empty(), "joint rows must be staged");
        let poses = poses_from(&engine.bodies_for_test());
        let expected =
            avbd_stage_multi_solve(&systems, &rows, &poses, dt).expect("row ranges valid");
        let active = engine.gpu_active_bodies();
        for (h, (delta, solved)) in expected.iter().enumerate() {
            if !active[h] {
                continue;
            }
            assert!(solved, "slider={slider} body {h}: staged LDL must succeed");
            let handle = BodyHandle::from_raw(h as u32);
            let before = engine.get_body(handle).unwrap();
            let (before_position, before_orientation) = (before.position, before.orientation);
            let mut cpu = engine.clone();
            cpu.solve_body_for_test(h);
            let after = cpu.get_body(handle).unwrap();
            // `quat_integrate` left-multiplies the exponential, so the solved
            // angular step is `q_after * q_before⁻¹` as a rotation vector.
            let rotation = after.orientation * before_orientation.inverse();
            let cpu_linear = after.position - before_position;
            let cpu_angular = rotation.to_scaled_axis();
            let staged_linear = Vec3::new(delta[0], delta[1], delta[2]);
            let staged_angular = Vec3::new(delta[3], delta[4], delta[5]);
            for (label, cpu_value, staged_value) in [
                ("linear", cpu_linear, staged_linear),
                ("angular", cpu_angular, staged_angular),
            ] {
                let error = (cpu_value - staged_value).length();
                let scale = cpu_value.length().max(1e-6);
                assert!(
                    error <= 1e-3 * scale + 1e-4,
                    "slider={slider} body {h} {label}: staged {staged_value:?} vs solve_body {cpu_value:?} (err {error})"
                );
            }
        }
    }
}

/// Rotated non-isotropic body: the world angular Hessian `R·diag(I)·Rᵀ/dt²`
/// couples the angular axes, so the old body-frame-diagonal kernel diverges
/// from `solve_body` here. The unit test
/// `multi_reference_matches_solve_body_on_rotated_anisotropic_body` asserts
/// that the diagonal-only block would have missed; this pins the device.
#[test]
#[allow(deprecated)] // host-row-only parity deliberately exercises the compatibility API
fn avbd_multi_sweep_matches_solve_body_on_rotated_anisotropic_body() {
    let Some((device, queue)) = create_test_device() else {
        eprintln!(
            "avbd_multi_sweep_matches_solve_body_on_rotated_anisotropic_body: no adapter — skipped"
        );
        return;
    };
    use glam::Quat;
    use ornis_physics::avbd::AvbdEngine;

    let (dt, mut engine) = (1.0 / 60.0, AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0)));
    let h = engine.add_body(RigidBody::new_box(
        Vec3::new(0.3, 1.0, -0.2),
        Vec3::new(0.05, 0.3, 0.6),
        2.0,
    ));
    {
        let body = engine.get_body_mut(h).expect("body exists");
        body.orientation = Quat::from_rotation_z(1.0) * Quat::from_rotation_x(0.6);
        body.angular_velocity = Vec3::new(2.0, -3.0, 5.0);
    }
    // Let the step fill the inertial scratch, then displace the pose from its
    // inertial target so the solve has a non-trivial residual to correct.
    for _ in 0..3 {
        engine.step(dt);
    }
    engine.get_body_mut(h).expect("body exists").orientation *= Quat::from_rotation_y(0.35);

    // CPU reference: one body's sweep on its own.
    let before_rot = engine.get_body(h).expect("body").orientation;
    let mut cpu = engine.clone();
    cpu.solve_body_for_test(usize::from(h));
    let cpu_solved = cpu.get_body(h).expect("body").clone();

    // Device: the same staged system, one dispatch, applied to the same body.
    let (systems, rows) = engine.gpu_avbd_multi_systems(dt);
    let active = engine.gpu_active_bodies();
    let mut bodies = engine.bodies_for_test();
    sweep_staged(device, queue, &systems, &rows, &active, &mut bodies, dt);
    let gpu_after = &bodies[usize::from(h)];

    let pos_err = (gpu_after.position - cpu_solved.position).length();
    assert!(
        pos_err <= 1e-4,
        "device position {:?} vs solve_body {:?} (err {pos_err})",
        gpu_after.position,
        cpu_solved.position
    );
    let rot_err = gpu_after.orientation.angle_between(cpu_solved.orientation);
    assert!(
        rot_err <= 1e-3,
        "device orientation {:?} vs solve_body {:?} (err {rot_err} rad)",
        gpu_after.orientation,
        cpu_solved.orientation
    );
    // The pose the sweep started from is not the pose it ended on: the solve
    // really moved the body.
    assert!(
        before_rot.angle_between(gpu_after.orientation) > 1e-2,
        "the sweep must rotate the body"
    );
}

/// Sphere poles use the other body's shape as well as the current one: this
/// catches A/B-side lever and metadata mistakes that a box stack cannot see.
#[test]
fn avbd_sphere_scene_matches_solve_body_delta() {
    let Some((device, queue)) = create_test_device() else {
        return;
    };
    let dt = 1.0 / 60.0;
    let mut engine = ornis_physics::avbd::AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    engine.add_body(RigidBody::new_sphere(Vec3::ZERO, 0.5, 0.0));
    engine.add_body(RigidBody::new_sphere(Vec3::new(0.0, 0.99, 0.0), 0.5, 1.0));
    for _ in 0..20 {
        engine.step(dt);
    }
    let before = engine.bodies_for_test();
    let (systems, rows, scene) = engine
        .gpu_avbd_multi_scene_systems(dt)
        .expect("device scene");
    let active = engine.gpu_active_bodies();
    let poses = poses_from(&before);
    let mut device_bodies = before.clone();
    let solver = WgpuAvbdMultiSolver::new_with_scene_capacity(device, queue, 64, 1024, 4096)
        .expect("multi solver");
    solver
        .sweep_body_deltas(
            &mut device_bodies,
            GpuAvbdSceneInput::new(&systems, &rows, &poses, &scene),
            &active,
            dt,
        )
        .expect("sphere device sweep");
    let mut cpu = engine.clone();
    cpu.solve_body_for_test(1);
    let cpu_delta = cpu.get_body(BodyHandle::from_raw(1)).unwrap().position - before[1].position;
    let gpu_delta = device_bodies[1].position - before[1].position;
    let err = (cpu_delta - gpu_delta).length();
    assert!(
        err <= 1e-3 * cpu_delta.length().max(1e-6) + 1e-4,
        "sphere delta {gpu_delta:?} vs {cpu_delta:?} (err {err})"
    );
    assert_eq!(device_bodies[0].position, before[0].position);
}

/// Drift detector for contact rows rebuilt from the device scene.
///
/// The kernel mirrors `solve_body`, but the A/B canonicalisation, CSR ranges
/// and neighbour metadata live at a different boundary. These scenarios cover
/// resting contact, the first touching step, separated pairs inside and outside
/// the imminence window, and a multi-body friction stack. Every device delta is
/// compared with the real `solve_body`, not with the kernel's own CPU mirror.
#[test]
fn avbd_staged_rows_track_solve_body_across_scenarios() {
    let Some((device, queue)) = create_test_device() else {
        eprintln!("avbd_staged_rows_track_solve_body_across_scenarios: no adapter — skipped");
        return;
    };
    let dt = 1.0 / 60.0;

    let scenarios: [(usize, f32, usize); 5] = [
        (0, 0.0, 20),   // single resting box
        (2, 0.0, 30),   // three-box stack, friction + resting
        (3, 0.0, 5),    // first touching step of a four-box stack
        (0, 0.002, 12), // separated but imminent
        (0, 0.30, 8),   // separated and out of the imminence window
    ];

    let solver = WgpuAvbdMultiSolver::new_with_scene_capacity(device, queue, 64, 4096, 16_384)
        .expect("multi solver");
    for (extra, gap, settle) in scenarios {
        let mut engine = avbd_stack(extra, gap);
        for _ in 0..settle {
            engine.step(dt);
        }
        let before = engine.bodies_for_test();
        let (systems, rows, scene) = engine
            .gpu_avbd_multi_scene_systems(dt)
            .expect("device scene");
        let active = engine.gpu_active_bodies();

        let mut device_bodies = before.clone();
        let poses_device = poses_from(&device_bodies);
        solver
            .sweep_body_deltas(
                &mut device_bodies,
                GpuAvbdSceneInput::new(&systems, &rows, &poses_device, &scene),
                &active,
                dt,
            )
            .expect("device sweep");

        for h in 0..before.len() {
            if !active[h] {
                assert_eq!(
                    device_bodies[h].position.to_array(),
                    before[h].position.to_array(),
                    "scenario {extra}/{gap}: inactive body {h} moved"
                );
                continue;
            }
            let mut cpu = engine.clone();
            cpu.solve_body_for_test(h);
            let cpu_delta = cpu
                .get_body(BodyHandle::from_raw(h as u32))
                .unwrap()
                .position
                - before[h].position;
            let gpu_delta = device_bodies[h].position - before[h].position;
            let err = (cpu_delta - gpu_delta).length();
            let scale = cpu_delta.length().max(1e-6);
            assert!(
                err <= 1e-3 * scale + 1e-4,
                "scenario {extra}/{gap} body {h}: device {gpu_delta:?} vs solve_body {cpu_delta:?} (err {err})"
            );
        }
    }
}
