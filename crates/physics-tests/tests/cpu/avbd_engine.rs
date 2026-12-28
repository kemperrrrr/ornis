//! M1 gate: `AvbdEngine` behind the shared [`PhysicsEngine`] trait — stack
//! stability, joints, determinism, triggers, raycast parity, seam fit.

use glam::Vec3;
use ornis_physics::trigger::{ContactEventKind, TriggerEventKind};
use ornis_physics::{
    AvbdEngine, AxisConfig, BodyHandle, JointHandle, JointKind, PhysicsEngine, PrismaticLimit,
    PrismaticMotor, Ray, RevoluteLimit, RevoluteMotor, RigidBody, SequentialImpulseEngine,
    Triangle, WheelSuspension,
};

const DT: f32 = 1.0 / 60.0;

fn floor_stack(engine: &mut impl PhysicsEngine) -> Vec<BodyHandle> {
    engine.add_body(RigidBody::new_box(
        Vec3::new(0.0, -1.0, 0.0),
        Vec3::new(5.0, 1.0, 5.0),
        0.0,
    ));
    let mut handles = Vec::new();
    for level in 0..4 {
        handles.push(engine.add_body(RigidBody::new_box(
            Vec3::new(0.0, 0.5 + level as f32 * 1.02, 0.0),
            Vec3::new(0.5, 0.5, 0.5),
            1.0,
        )));
    }
    handles
}

#[test]
fn avbd_stack_stands_like_si() {
    let mut physics = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let handles = floor_stack(&mut physics);
    for _ in 0..300 {
        physics.step(DT);
    }
    for (level, &h) in handles.iter().enumerate() {
        let b = physics.get_body(h).unwrap();
        let expected_y = 0.5 + level as f32;
        assert!(
            (b.position.y - expected_y).abs() < 0.1,
            "box {level} rest height ~{expected_y}, got {}",
            b.position.y
        );
        assert!(
            b.position.x.abs() < 0.15 && b.position.z.abs() < 0.15,
            "box {level} drifted: {:?}",
            b.position
        );
        assert!(
            b.velocity.length() < 0.08,
            "box {level} not settled: {:?}",
            b.velocity
        );
        assert!(
            b.angular_velocity.length() < 0.08,
            "box {level} spinning: {:?}",
            b.angular_velocity
        );
    }
}

#[test]
fn avbd_sphere_pile_settles() {
    // Spheres dropped in a spaced row settle on the floor (sphere-floor
    // catch + rest; M1 scope). Sphere-on-sphere stacking needs rolling
    // multi-point contact (M2 gap, see module docs) and is not exercised.
    let mut physics = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    physics.add_body(RigidBody::new_box(
        Vec3::new(0.0, -1.0, 0.0),
        Vec3::new(5.0, 1.0, 5.0),
        0.0,
    ));
    let mut handles = Vec::new();
    for (i, x) in [-1.2f32, 0.0, 1.2].iter().enumerate() {
        handles.push(physics.add_body(RigidBody::new_sphere(
            Vec3::new(*x, 1.5 + i as f32 * 0.1, 0.0),
            0.5,
            1.0,
        )));
    }
    for _ in 0..300 {
        physics.step(DT);
    }
    for &h in &handles {
        let b = physics.get_body(h).unwrap();
        assert!(
            b.position.y > 0.3 && b.position.y < 0.8,
            "sphere fell through or launched: {}",
            b.position.y
        );
        assert!(
            b.velocity.length() < 0.5,
            "sphere not settled: {:?}",
            b.velocity
        );
    }
}

#[test]
fn avbd_ball_joint_pendulum_holds_anchor() {
    // Mirror the builtin G5 scene: assembled at coincidence, bob released
    // off to the side — it must swing, not fall. (Large-offset assembly
    // convergence is a known M1 limitation, see module docs.)
    let mut physics = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let anchor = physics.add_body(RigidBody::new_sphere(Vec3::ZERO, 0.1, 0.0));
    let bob = physics.add_body(RigidBody::new_sphere(Vec3::new(1.0, -1.0, 0.0), 0.25, 1.0));
    let lb = Vec3::new(-1.0, 1.0, 0.0); // world anchor = origin
    let joint = physics.add_joint(
        anchor,
        bob,
        JointKind::Ball {
            local_anchor_a: Vec3::ZERO,
            local_anchor_b: lb,
        },
    );
    assert!(joint.is_ok());
    for _ in 0..300 {
        physics.step(DT);
        let b = physics.get_body(bob).unwrap();
        let anchor_world = b.position + b.orientation * lb;
        // AVBD joints are penalty-based: ~cm compliance with ~10cm dynamic
        // stretch at swing bottom (M2: stiffness). Bounded is what matters.
        assert!(
            anchor_world.length() < 0.15,
            "ball anchor drifted: {anchor_world:?}"
        );
    }
    let b = physics.get_body(bob).unwrap();
    let dist = b.position.length();
    assert!(
        (dist - std::f32::consts::SQRT_2).abs() < 0.2,
        "pendulum length drifted: {dist}"
    );
}

#[test]
fn avbd_revolute_hinge_keeps_axis() {
    // Assembled at coincidence (hinge center shared), arm hanging straight
    // down with a sideways nudge: the hinge must carry the swing on its
    // axis without anchor drift.
    let mut physics = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let a = physics.add_body(RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.25), 0.0));
    let b = physics.add_body(RigidBody::new_box(
        Vec3::new(0.3, -1.0, 0.0),
        Vec3::new(0.2, 1.0, 0.2),
        1.0,
    ));
    let lb = Vec3::new(-0.3, 1.0, 0.0); // world hinge center = origin
    let joint = physics.add_joint(
        a,
        b,
        JointKind::Revolute {
            local_anchor_a: Vec3::ZERO,
            local_anchor_b: lb,
            local_axis_a: Vec3::Z,
            local_axis_b: Vec3::Z,
            limit: None,
            motor: None,
        },
    );
    assert!(joint.is_ok());
    for _ in 0..300 {
        physics.step(DT);
    }
    let ba = physics.get_body(a).unwrap();
    let bb = physics.get_body(b).unwrap();
    let axa = ba.orientation * Vec3::Z;
    let axb = bb.orientation * Vec3::Z;
    assert!(
        axa.dot(axb) > 0.99,
        "hinge axes diverged: {axa:?} vs {axb:?}"
    );
    let anchor_world = bb.position + bb.orientation * lb;
    assert!(
        anchor_world.length() < 0.15,
        "hinge anchor drifted: {anchor_world:?}"
    );
}

#[test]
fn avbd_unsupported_joints_return_none() {
    let mut physics = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let a = physics.add_body(RigidBody::new_sphere(Vec3::ZERO, 0.5, 1.0));
    let b = physics.add_body(RigidBody::new_sphere(Vec3::X, 0.5, 1.0));
    // Gear/SixDof row models are implemented (see gear/sixdof tests below).
    // Still refused: self-joints, gears with dangling references or
    // non-hinge kinds, non-finite ratios (builtin validation parity).
    assert!(
        physics
            .add_joint(
                a,
                a,
                JointKind::Ball {
                    local_anchor_a: Vec3::ZERO,
                    local_anchor_b: Vec3::ZERO,
                }
            )
            .is_err()
    );
    assert!(
        physics
            .add_joint(
                b,
                b,
                JointKind::Gear {
                    joint_a: JointHandle::from_raw(7),
                    joint_b: JointHandle::from_raw(8),
                    ratio: 2.0
                }
            )
            .is_err(),
        "gear with dangling references must be refused"
    );
    assert!(
        physics
            .add_joint(
                a,
                b,
                JointKind::Gear {
                    joint_a: JointHandle::from_raw(0),
                    joint_b: JointHandle::from_raw(1),
                    ratio: f32::NAN,
                },
            )
            .is_err(),
        "gear with non-finite ratio must be refused"
    );
    let ball = physics
        .add_joint(
            a,
            b,
            JointKind::Ball {
                local_anchor_a: Vec3::ZERO,
                local_anchor_b: Vec3::ZERO,
            },
        )
        .expect("valid ball");
    assert!(
        physics
            .add_joint(
                a,
                b,
                JointKind::Gear {
                    joint_a: ball,
                    joint_b: ball,
                    ratio: 1.0,
                },
            )
            .is_err(),
        "gear over non-hinge joints must be refused"
    );
}

#[test]
fn avbd_determinism_run_to_run() {
    fn run() -> Vec<[f32; 3]> {
        let mut physics = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
        let handles = floor_stack(&mut physics);
        for _ in 0..60 {
            physics.step(DT);
        }
        handles
            .iter()
            .map(|&h| physics.get_body(h).unwrap().position.to_array())
            .collect()
    }
    let a = run();
    let b = run();
    assert_eq!(a, b, "AVBD must be bit-identical run-to-run");
}

#[test]
fn avbd_trigger_enter_exit_roundtrip() {
    let mut physics = AvbdEngine::new(Vec3::ZERO);
    let mut sensor = RigidBody::new_sphere(Vec3::ZERO, 1.0, 0.0);
    sensor.is_trigger = true;
    let s = physics.add_body(sensor);
    let m = physics.add_body(RigidBody::new_sphere(Vec3::new(5.0, 0.0, 0.0), 0.5, 1.0));
    physics.step(DT);
    assert!(physics.drain_trigger_events().is_empty());
    physics.get_body_mut(m).unwrap().position = Vec3::ZERO;
    physics.step(DT);
    let entered = physics.drain_trigger_events();
    assert_eq!(entered.len(), 1);
    assert_eq!(entered[0].kind, TriggerEventKind::Entered);
    assert_eq!((entered[0].body_a, entered[0].body_b), (s.min(m), s.max(m)));
    physics.get_body_mut(m).unwrap().position = Vec3::new(5.0, 0.0, 0.0);
    physics.step(DT);
    let exited = physics.drain_trigger_events();
    assert_eq!(exited.len(), 1);
    assert_eq!(exited[0].kind, TriggerEventKind::Exited);
}

#[test]
fn avbd_contact_begin_end_roundtrip() {
    let mut physics = AvbdEngine::new(Vec3::ZERO);
    let a = physics.add_body(RigidBody::new_sphere(Vec3::ZERO, 0.5, 0.0));
    let b = physics.add_body(RigidBody::new_sphere(Vec3::new(5.0, 0.0, 0.0), 0.5, 1.0));
    physics.step(DT);
    assert!(physics.drain_contact_events().is_empty());
    physics.get_body_mut(b).unwrap().position = Vec3::new(0.9, 0.0, 0.0);
    physics.step(DT);
    let begin: Vec<_> = physics.drain_contact_events();
    assert!(
        begin
            .iter()
            .any(|e| matches!(e.kind, ContactEventKind::Begin)),
        "expected a Begin, got {begin:?}"
    );
    let _ = (a, b);
    physics.get_body_mut(b).unwrap().position = Vec3::new(5.0, 0.0, 0.0);
    physics.step(DT);
    let end: Vec<_> = physics.drain_contact_events();
    assert!(
        end.iter().any(|e| matches!(e.kind, ContactEventKind::End)),
        "expected an End, got {end:?}"
    );
}

#[test]
fn avbd_raycast_matches_builtin() {
    let mut avbd = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let mut builtin = SequentialImpulseEngine::new(Vec3::new(0.0, -9.81, 0.0));
    for engine in [
        &mut avbd as &mut dyn PhysicsEngine,
        &mut builtin as &mut dyn PhysicsEngine,
    ] {
        engine.add_body(RigidBody::new_box(
            Vec3::new(0.0, -1.0, 0.0),
            Vec3::new(5.0, 1.0, 5.0),
            0.0,
        ));
        engine.add_body(RigidBody::new_sphere(Vec3::new(2.0, 1.0, 0.0), 0.5, 1.0));
    }
    let ray = Ray {
        origin: Vec3::new(2.0, 5.0, 0.0),
        direction: Vec3::new(0.0, -1.0, 0.0),
    };
    let ha = avbd
        .raycast(ray, 10.0)
        .expect("valid query")
        .expect("avbd hit");
    let hb = builtin
        .raycast(ray, 10.0)
        .expect("valid query")
        .expect("builtin hit");
    assert_eq!(ha.handle, hb.handle);
    assert!((ha.distance - hb.distance).abs() < 1e-4);
    assert!((ha.point - hb.point).length() < 1e-4);
}

#[test]
fn avbd_seam_fits_trait_object() {
    fn drive(engine: &mut dyn PhysicsEngine) -> f32 {
        let h = engine.add_body(RigidBody::new_sphere(Vec3::new(0.0, 5.0, 0.0), 0.5, 1.0));
        for _ in 0..60 {
            engine.step(DT);
        }
        engine.get_body(h).unwrap().position.y
    }
    let ya = drive(&mut AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0)));
    let yb = drive(&mut SequentialImpulseEngine::new(Vec3::new(
        0.0, -9.81, 0.0,
    )));
    assert!(ya < 5.0 && yb < 5.0, "both engines integrate gravity");
}

#[test]
fn avbd_rolling_friction_stops_ball() {
    // Pure-roll initialization (v=1, w=-v/r) skips the slide phase and
    // isolates rolling: slide friction is blind to no-slip roll. The
    // single-step Δw assert proves the rows fire (isolated from whirl,
    // which needs steps to develop anchor carry); the run-out proves
    // function (damped stops, control coasts strictly farther).
    fn run(rolling: f32) -> (Vec3, f32, f32, f32) {
        let mut physics = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
        let mut floor =
            RigidBody::new_box(Vec3::new(0.0, -1.0, 0.0), Vec3::new(30.0, 1.0, 30.0), 0.0);
        floor.rolling_friction = rolling;
        physics.add_body(floor);
        let mut ball = RigidBody::new_sphere(Vec3::new(0.0, 0.5, 0.0), 0.5, 1.0);
        ball.rolling_friction = rolling;
        // Pure roll toward +X (no slip => no slide-friction confound).
        ball.velocity = Vec3::new(1.0, 0.0, 0.0);
        ball.angular_velocity = Vec3::new(0.0, 0.0, -2.0);
        let h = physics.add_body(ball);
        physics.step(DT);
        let dw = (physics.get_body(h).unwrap().angular_velocity.z + 2.0).abs();
        for _ in 0..239 {
            physics.step(DT);
        }
        let b = physics.get_body(h).unwrap();
        (b.velocity, b.position.y, b.position.x, dw)
    }
    let (stopped, ys, xs, dw_damped) = run(0.1);
    let (_, yr, xr, dw_free) = run(0.0);
    // Step-one spin loss: the rows must bite immediately (isolated from
    // whirl, which needs steps to develop anchor carry).
    assert!(
        dw_damped > dw_free + 0.01,
        "rolling rows must bite in step one: damped {dw_damped} free {dw_free}"
    );
    assert!(
        stopped.length() < 1.5 && (ys - 0.5).abs() < 0.15,
        "rolling friction must stop the ball ON the floor, got {stopped:?} y={ys}"
    );
    assert!(
        xs < xr && (yr - 0.5).abs() < 0.15,
        "undamped ball must coast strictly farther: damped x={xs} control x={xr}"
    );
}

#[test]
fn avbd_torsion_friction_kills_spin() {
    // Spinning ball (w=10 about Y, no slip so slide friction is blind).
    // The single-step Δw assert proves the torsion rows fire (isolated from
    // whirl, which needs steps to develop anchor carry); the run-out proves
    // function (damped spin dies).
    fn run(torsion: f32) -> (f32, Vec3) {
        let mut physics = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
        let mut floor =
            RigidBody::new_box(Vec3::new(0.0, -1.0, 0.0), Vec3::new(5.0, 1.0, 5.0), 0.0);
        floor.torsion_friction = torsion;
        physics.add_body(floor);
        let mut ball = RigidBody::new_sphere(Vec3::new(0.0, 0.5, 0.0), 0.5, 1.0);
        ball.torsion_friction = torsion;
        ball.angular_velocity = Vec3::new(0.0, 10.0, 0.0);
        let h = physics.add_body(ball);
        physics.step(DT);
        let dw = (physics.get_body(h).unwrap().angular_velocity.y - 10.0).abs();
        for _ in 0..599 {
            physics.step(DT);
        }
        let late = physics.get_body(h).unwrap().angular_velocity;
        (dw, late)
    }
    let (dw_damped, damped_late) = run(0.05);
    let (dw_free, _) = run(0.0);
    assert!(
        dw_damped > dw_free + 0.01,
        "torsion rows must bite in step one: damped {dw_damped} free {dw_free}"
    );
    assert!(
        damped_late.y.abs() < 2.0,
        "torsion friction must kill spin, got {damped_late:?}"
    );
}

#[test]
fn avbd_free_spin_preserved() {
    // No contacts, no joints, no gravity: rotation kinematics alone must
    // preserve spin (regression: chord-Euler integration lost 0.25%/step).
    let mut physics = AvbdEngine::new(Vec3::ZERO);
    let mut ball = RigidBody::new_sphere(Vec3::ZERO, 0.5, 1.0);
    ball.angular_velocity = Vec3::new(0.0, 10.0, 0.0);
    let h = physics.add_body(ball);
    for _ in 0..120 {
        physics.step(DT);
    }
    let w = physics.get_body(h).unwrap().angular_velocity;
    assert!(w.y > 9.0, "free spin must persist in air, got {w:?}");
}

#[test]
fn avbd_anisotropic_friction_channels() {
    // Slide decel over 10 steps along fdir1 (mu=0.1) vs transverse (mu2=1.0):
    // expect ~10x ratio. Short run so friction torque cannot tip the box.
    fn run(dir: Vec3) -> f32 {
        let mut physics = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
        // Floor friction matches the slide axis so max-combining (builtin
        // parity) does not contaminate the channel with the floor default.
        let mut floor =
            RigidBody::new_box(Vec3::new(0.0, -1.0, 0.0), Vec3::new(5.0, 1.0, 5.0), 0.0);
        floor.friction = 0.1;
        physics.add_body(floor);
        let mut b = RigidBody::new_box(Vec3::new(0.0, 0.5, 0.0), Vec3::splat(0.5), 1.0);
        b.friction = 0.1;
        b.friction_transverse = 1.0;
        b.friction_dir = Some(Vec3::X);
        b.velocity = dir * 5.0;
        let h = physics.add_body(b);
        for _ in 0..10 {
            physics.step(DT);
        }
        physics.get_body(h).unwrap().velocity.dot(dir)
    }
    let vx = run(Vec3::X);
    let vz = run(Vec3::Z);
    let drop_x = 5.0 - vx;
    let drop_z = 5.0 - vz;
    assert!(
        drop_z > 4.0 * drop_x.max(1e-6),
        "transverse slide must decay much faster: dx={drop_x} dz={drop_z}"
    );
}

/// Hinge twist about Z read back from a body orientation (the test-side
/// mirror of the shared twist measurement; valid while the hinge rows keep
/// X/Y near zero).
fn z_twist(q: glam::Quat) -> f32 {
    2.0 * q.z.asin()
}

#[test]
fn avbd_hinge_limit_holds_bound() {
    // Pendulum released sideways with a ±0.5 rad window: the swing must
    // clamp at the bound instead of passing through.
    let mut physics = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let anchor = physics.add_body(RigidBody::new_sphere(Vec3::ZERO, 0.1, 0.0));
    let bob = physics.add_body(RigidBody::new_sphere(Vec3::new(1.0, -1.0, 0.0), 0.25, 1.0));
    let lb = Vec3::new(-1.0, 1.0, 0.0);
    assert!(
        physics
            .add_joint(
                anchor,
                bob,
                JointKind::Revolute {
                    local_anchor_a: Vec3::ZERO,
                    local_anchor_b: lb,
                    local_axis_a: Vec3::Z,
                    local_axis_b: Vec3::Z,
                    limit: Some(RevoluteLimit {
                        min: -0.5,
                        max: 0.5
                    }),
                    motor: None,
                },
            )
            .is_ok()
    );
    let mut max_abs = 0.0f32;
    for _ in 0..300 {
        physics.step(DT);
        let b = physics.get_body(bob).unwrap();
        let anchor_world = b.position + b.orientation * lb;
        assert!(
            anchor_world.length() < 0.2,
            "limited hinge anchor drifted: {anchor_world:?}"
        );
        max_abs = max_abs.max(z_twist(b.orientation).abs());
    }
    assert!(
        max_abs <= 0.62,
        "hinge blew past its limit window: {max_abs}"
    );
    assert!(max_abs > 0.2, "hinge never swung into its bound: {max_abs}");
}

#[test]
fn avbd_hinge_motor_spins_up() {
    // Spin about the bob's own center (zero lever): no orbital motion, so
    // the ball position-servo damping (documented M1 gap on long levers)
    // cannot mask the motor. The anchor is a trigger (no contact fight,
    // joints still apply) coincident with the bob center.
    let mut physics = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let anchor = physics.add_body(RigidBody::new_sphere(Vec3::ZERO, 0.05, 0.0));
    physics.get_body_mut(anchor).unwrap().is_trigger = true;
    let bob = physics.add_body(RigidBody::new_sphere(Vec3::ZERO, 0.1, 1.0));
    assert!(
        physics
            .add_joint(
                anchor,
                bob,
                JointKind::Revolute {
                    local_anchor_a: Vec3::ZERO,
                    local_anchor_b: Vec3::ZERO,
                    local_axis_a: Vec3::Z,
                    local_axis_b: Vec3::Z,
                    limit: None,
                    motor: Some(RevoluteMotor {
                        target_speed: 3.0,
                        max_torque: 20.0,
                    }),
                },
            )
            .is_ok()
    );
    for _ in 0..300 {
        physics.step(DT);
    }
    // The deadbeat holds 3.0 on average; gravity ripples the tumbling bob
    // ±2 rad/s instantaneously, so average over the tail, not one sample.
    let mut mean_w = 0.0f32;
    for _ in 0..60 {
        physics.step(DT);
        mean_w += physics.get_body(bob).unwrap().angular_velocity.z;
    }
    mean_w /= 60.0;
    assert!(
        (mean_w - 3.0).abs() < 0.6,
        "motor did not hold target speed: {mean_w}"
    );
}

#[test]
fn avbd_prismatic_slider_holds_line_and_limit() {
    // Vertical slide: the anchor sits at the origin, the bob hangs 2.9m
    // below (assembled 0.9m BELOW the [-2, 0] window, so the limit row
    // carries the full gravity load from step one — a sustained-load
    // stability test, not an approach test). Gravity pulls along -Y;
    // x/z and the axis alignment must hold, and the window must haul the
    // bob up to its lower bound (s = -2 ↔ bob y = -4.9) and KEEP it there
    // for 300 steps with no limit-cycle blowup (regression: the old
    // primal/dual chase snapped to +5.7m / ±100m after ~200 steps).
    let mut physics = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let anchor = physics.add_body(RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.25), 0.0));
    let bob = physics.add_body(RigidBody::new_sphere(Vec3::new(0.0, -2.9, 0.0), 0.25, 1.0));
    let lb = Vec3::new(0.0, 1.0, 0.0);
    assert!(
        physics
            .add_joint(
                anchor,
                bob,
                JointKind::Prismatic {
                    local_anchor_a: Vec3::ZERO,
                    local_anchor_b: lb,
                    local_axis_a: Vec3::Y,
                    local_axis_b: Vec3::Y,
                    limit: Some(PrismaticLimit {
                        min: -2.0,
                        max: 0.0
                    }),
                    motor: None,
                },
            )
            .is_ok()
    );
    for _ in 0..300 {
        physics.step(DT);
        let b = physics.get_body(bob).unwrap();
        assert!(
            b.position.x.abs() < 0.08 && b.position.z.abs() < 0.08,
            "slider left its line: {:?}",
            b.position
        );
    }
    let b = physics.get_body(bob).unwrap();
    assert!(
        b.position.y > -5.4 && b.position.y < -4.4,
        "slider did not rest at its lower limit: {:?}",
        b.position
    );
}

#[test]
fn avbd_prismatic_limit_sustained_no_ratchet() {
    // Long-horizon guard for the proportional `lim_dual` discipline
    // (`clamp(pen*c)`, assigned — deliberately NOT accumulated like the
    // revolute `acc_lim` row: per-iteration accumulation against a capped
    // penalty winds up on the persistent slop residual and escapes).
    // Under a sustained limit load the slot must settle: regression
    // history is vy=±100 with escape after ~1300 steps, reproduced at
    // vy=272 by the accumulating form before it was reverted.
    let mut physics = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let anchor = physics.add_body(RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.25), 0.0));
    let bob = physics.add_body(RigidBody::new_sphere(Vec3::new(0.0, -2.9, 0.0), 0.25, 1.0));
    let lb = Vec3::new(0.0, 1.0, 0.0);
    assert!(
        physics
            .add_joint(
                anchor,
                bob,
                JointKind::Prismatic {
                    local_anchor_a: Vec3::ZERO,
                    local_anchor_b: lb,
                    local_axis_a: Vec3::Y,
                    local_axis_b: Vec3::Y,
                    limit: Some(PrismaticLimit {
                        min: -2.0,
                        max: 0.0
                    }),
                    motor: None,
                },
            )
            .is_ok()
    );
    for i in 0..1500 {
        physics.step(DT);
        // Trajectory guard (sustained phase only — the first ~200 steps
        // are the initial haul-up transient): an intermediate
        // spike-and-return would pass end-of-run asserts while hiding the
        // ratchet. The historical failure hit ±100 m/s; anything above
        // 10 m/s here is the same class reappearing.
        if i >= 200 {
            let v = physics.get_body(bob).unwrap().velocity.length();
            assert!(
                v < 10.0,
                "slider velocity spiked mid-run: {v:?} at {:?}",
                physics.get_body(bob).unwrap().position
            );
        }
    }
    let b = physics.get_body(bob).unwrap();
    assert!(
        b.position.y > -5.6 && b.position.y < -4.2,
        "slider escaped its lower limit over 1500 steps: {:?}",
        b.position
    );
    assert!(
        b.velocity.length() < 1.0,
        "slider carries stale catapult velocity: {:?}",
        b.velocity
    );
}

#[test]
fn avbd_degenerate_friction_ellipse_keeps_live_axis() {
    // A6: mu=(0, 0.5) must lock the zero axis and clamp the live one to
    // its own bound — not zero both. Box A slides along the live axis
    // (must brake), box B along the locked axis (must coast).
    let mut physics = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let mut floor = RigidBody::new_box(Vec3::new(0.0, -1.0, 0.0), Vec3::new(10.0, 1.0, 10.0), 0.0);
    floor.friction = 0.0;
    floor.friction_transverse = 0.5;
    floor.friction_dir = Some(Vec3::Z);
    physics.add_body(floor);
    let mut a = RigidBody::new_box(Vec3::new(0.0, 0.5, 0.0), Vec3::splat(0.5), 1.0);
    a.velocity = Vec3::new(5.0, 0.0, 0.0);
    a.friction = 0.0;
    a.friction_transverse = 0.5;
    a.friction_dir = Some(Vec3::Z);
    let ha = physics.add_body(a);
    let mut b = RigidBody::new_box(Vec3::new(6.0, 0.5, 0.0), Vec3::splat(0.5), 1.0);
    b.velocity = Vec3::new(0.0, 0.0, 5.0);
    b.friction = 0.0;
    b.friction_transverse = 0.5;
    b.friction_dir = Some(Vec3::Z);
    let hb = physics.add_body(b);
    // 100 steps: B (5 m/s) stays on the 20 m floor (exits at ~step 114),
    // A must be braked to rest by then.
    for _ in 0..100 {
        physics.step(DT);
    }
    let va = physics.get_body(ha).unwrap().velocity.length();
    let vb = physics.get_body(hb).unwrap().velocity.length();
    assert!(
        va < 1.0,
        "live friction axis must brake the slide, got speed {va}"
    );
    assert!(
        vb > 4.5,
        "locked zero-mu axis must let it coast, got speed {vb}"
    );
}

#[test]
fn avbd_speculative_pair_does_not_create_momentum() {
    // A2: a separated-but-closing pair must see ONE pair-consistent
    // stiffness, not per-body K. Mixed masses 1 vs 100 kg, zero gravity
    // (pure damper interaction): momentum must survive the step and no
    // kinetic energy may appear from nothing.
    let mut physics = AvbdEngine::new(Vec3::ZERO);
    let mut a = RigidBody::new_sphere(Vec3::new(1.01, 0.0, 0.0), 0.5, 1.0);
    a.velocity = Vec3::NEG_X;
    a.friction = 0.0;
    a.restitution = 0.0;
    let mut b = RigidBody::new_sphere(Vec3::ZERO, 0.5, 100.0);
    b.friction = 0.0;
    b.restitution = 0.0;
    let ha = physics.add_body(a);
    let hb = physics.add_body(b);
    physics.step(DT);
    let a = physics.get_body(ha).unwrap();
    let b = physics.get_body(hb).unwrap();
    let momentum = a.mass * a.velocity + b.mass * b.velocity;
    assert!(momentum.is_finite());
    assert!(
        (momentum - Vec3::NEG_X).length() < 0.05,
        "speculative damper created momentum: {momentum:?}"
    );
    let energy =
        0.5 * (a.mass * a.velocity.length_squared() + b.mass * b.velocity.length_squared());
    assert!(
        energy <= 0.51,
        "speculative damper created energy: {energy}"
    );
}

#[test]
fn avbd_prismatic_motor_drives() {
    // Horizontal slide: no gravity along the drive axis (a velocity servo
    // droops under sustained load), gravity transverse (perp rows carry it).
    let mut physics = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let anchor = physics.add_body(RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.25), 0.0));
    let bob = physics.add_body(RigidBody::new_sphere(Vec3::new(1.0, 0.0, 0.0), 0.25, 1.0));
    assert!(
        physics
            .add_joint(
                anchor,
                bob,
                JointKind::Prismatic {
                    local_anchor_a: Vec3::ZERO,
                    local_anchor_b: Vec3::new(-1.0, 0.0, 0.0),
                    local_axis_a: Vec3::X,
                    local_axis_b: Vec3::X,
                    limit: None,
                    motor: Some(PrismaticMotor {
                        target_speed: 2.0,
                        max_force: 50.0,
                    }),
                },
            )
            .is_ok()
    );
    for _ in 0..300 {
        physics.step(DT);
    }
    let b = physics.get_body(bob).unwrap();
    assert!(
        (b.velocity.x - 2.0).abs() < 0.4,
        "motor did not reach slide speed: {:?}",
        b.velocity
    );
    assert!(
        b.position.y.abs() < 0.15 && b.position.z.abs() < 0.1,
        "motor drive left the slide line: {:?}",
        b.position
    );
}

#[test]
fn avbd_gear_linear_sides_no_wrap_teleport() {
    // Audit round 2: `wrap_pi` on a prismatic raw coordinate (meters)
    // teleported 0 -> 4 m to -2.28. Two motor-linked sliders (ratio -1.0
    // for co-directional travel: the contract is ca + ratio*cb = const)
    // must travel meters together, never wrap to +/-PI.
    let mut physics = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let anchor = physics.add_body(RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.25), 0.0));
    let mut mk_slider = |x: f32, motor: bool| {
        let bob = physics.add_body(RigidBody::new_sphere(Vec3::new(x, 0.0, 0.0), 0.25, 1.0));
        let j = physics
            .add_joint(
                anchor,
                bob,
                JointKind::Prismatic {
                    local_anchor_a: Vec3::new(x, 0.0, 0.0),
                    local_anchor_b: Vec3::ZERO,
                    local_axis_a: Vec3::X,
                    local_axis_b: Vec3::X,
                    limit: None,
                    motor: motor.then_some(PrismaticMotor {
                        target_speed: 2.0,
                        max_force: 50.0,
                    }),
                },
            )
            .expect("valid prismatic");
        (bob, j)
    };
    let (bob_a, ja) = mk_slider(1.0, true);
    let (bob_b, jb) = mk_slider(3.0, false);
    physics
        .add_joint(
            bob_a,
            bob_b,
            JointKind::Gear {
                joint_a: ja,
                joint_b: jb,
                ratio: -1.0,
            },
        )
        .expect("valid gear");
    for _ in 0..120 {
        physics.step(DT);
    }
    // Host teleport: a > PI jump inside one memory interval. With `wrap_pi`
    // on meters this corrupts the ratio residual by -2*PI permanently;
    // without the unwrap fix the gear drags B ~6.28 m off.
    physics.get_body_mut(bob_a).unwrap().position.x += 4.0;
    for _ in 0..120 {
        physics.step(DT);
    }
    let (pa, pb) = (
        physics.get_body(bob_a).unwrap().position,
        physics.get_body(bob_b).unwrap().position,
    );
    let (sa, sb) = (pa.x - 1.0, pb.x - 3.0);
    assert!(
        sa > 2.0 && sb > 2.0,
        "sliders must travel meters, got {sa}/{sb}"
    );
    assert!(
        (sa - sb).abs() < 0.6,
        "ratio-1 gear must couple slides: {sa} vs {sb}"
    );
}

#[test]
fn avbd_fixed_weld_holds() {
    // Two welded boxes dropped together: separation and relative rotation
    // must survive free fall and landing.
    let mut physics = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    physics.add_body(RigidBody::new_box(
        Vec3::new(0.0, -1.0, 0.0),
        Vec3::new(5.0, 1.0, 5.0),
        0.0,
    ));
    let a = physics.add_body(RigidBody::new_box(
        Vec3::new(-0.5, 3.0, 0.0),
        Vec3::splat(0.5),
        1.0,
    ));
    let b = physics.add_body(RigidBody::new_box(
        Vec3::new(0.5, 3.0, 0.0),
        Vec3::splat(0.5),
        1.0,
    ));
    assert!(
        physics
            .add_joint(
                a,
                b,
                JointKind::Fixed {
                    local_anchor_a: Vec3::new(0.5, 0.0, 0.0),
                    local_anchor_b: Vec3::new(-0.5, 0.0, 0.0),
                },
            )
            .is_ok()
    );
    for _ in 0..300 {
        physics.step(DT);
    }
    let ba = physics.get_body(a).unwrap();
    let bb = physics.get_body(b).unwrap();
    let sep = (bb.position - ba.position).length();
    assert!((sep - 1.0).abs() < 0.15, "weld separation drifted: {sep}");
    let align = (ba.orientation * Vec3::X).dot(bb.orientation * Vec3::X);
    assert!(align > 0.98, "weld rotated apart: {align}");
    assert!(
        ba.position.y > 0.2 && bb.position.y > 0.2,
        "welded pair tunneled: {:?} {:?}",
        ba.position,
        bb.position
    );
}

#[test]
fn avbd_distance_rod_holds_length() {
    // Rod pendulum: assembled 2m apart horizontally, the anchor separation
    // keeps its length while rotation stays free (the bob swings down).
    let mut physics = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let anchor = physics.add_body(RigidBody::new_sphere(Vec3::ZERO, 0.1, 0.0));
    let bob = physics.add_body(RigidBody::new_sphere(Vec3::new(2.0, 0.0, 0.0), 0.25, 1.0));
    assert!(
        physics
            .add_joint(
                anchor,
                bob,
                JointKind::Distance {
                    local_anchor_a: Vec3::ZERO,
                    local_anchor_b: Vec3::ZERO,
                },
            )
            .is_ok()
    );
    let mut swung = false;
    for _ in 0..300 {
        physics.step(DT);
        let b = physics.get_body(bob).unwrap();
        let len = b.position.length();
        assert!((len - 2.0).abs() < 0.25, "rod length drifted: {len}");
        swung |= b.position.y < -0.5;
    }
    assert!(swung, "rod bob never swung down");
}

#[test]
fn avbd_wheel_suspension_holds_chassis() {
    // Mirror of the builtin scene: sprung chassis (2kg) over a wheel (1kg),
    // 3Hz/0.7 damping. Both free-fall; the spring must hold their relative
    // separation near the 1.0m rest length instead of collapsing.
    let mut physics = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let chassis = physics.add_body(RigidBody::new_box(
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.5, 0.2, 0.3),
        2.0,
    ));
    let wheel = physics.add_body(RigidBody::new_box(
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.25, 0.25, 0.15),
        1.0,
    ));
    assert!(
        physics
            .add_joint(
                chassis,
                wheel,
                JointKind::Wheel {
                    local_anchor_a: Vec3::ZERO,
                    local_anchor_b: Vec3::ZERO,
                    local_suspension_a: Vec3::Y,
                    local_suspension_b: Vec3::Y,
                    local_axle_a: Vec3::Z,
                    local_axle_b: Vec3::Z,
                    suspension: WheelSuspension {
                        frequency_hz: 3.0,
                        damping_ratio: 0.7,
                    },
                    motor: None,
                },
            )
            .is_ok()
    );
    for _ in 0..300 {
        physics.step(DT);
    }
    let (pc, pw) = (
        physics.get_body(chassis).unwrap(),
        physics.get_body(wheel).unwrap(),
    );
    let sep = pc.position.y - pw.position.y;
    assert!(
        (0.5..=1.1).contains(&sep),
        "spring must hold the chassis near rest (1.0 m), got {sep}"
    );
}

#[test]
fn avbd_wheel_motor_spins_axle() {
    // Mirror of the builtin scene: free wheel about its Z axle in zero
    // gravity spins up toward 6 rad/s.
    let mut physics = AvbdEngine::new(Vec3::ZERO);
    let anchor = physics.add_body(RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.2), 0.0));
    let wheel = physics.add_body(RigidBody::new_box(
        Vec3::new(0.0, -0.5, 0.0),
        Vec3::new(0.2, 0.2, 0.1),
        1.0,
    ));
    assert!(
        physics
            .add_joint(
                anchor,
                wheel,
                JointKind::Wheel {
                    local_anchor_a: Vec3::ZERO,
                    local_anchor_b: Vec3::ZERO,
                    local_suspension_a: Vec3::Y,
                    local_suspension_b: Vec3::Y,
                    local_axle_a: Vec3::Z,
                    local_axle_b: Vec3::Z,
                    suspension: WheelSuspension {
                        frequency_hz: 2.0,
                        damping_ratio: 0.5,
                    },
                    motor: Some(RevoluteMotor {
                        target_speed: 6.0,
                        max_torque: 50.0,
                    }),
                },
            )
            .is_ok()
    );
    for _ in 0..240 {
        physics.step(DT);
    }
    let w = physics.get_body(wheel).unwrap().angular_velocity;
    assert!(
        (w.z - 6.0).abs() < 1.5,
        "axle must spin up toward 6 rad/s, got {w:?}"
    );
}

#[test]
fn avbd_sleep_freezes_settled_stack_and_wakes_on_touch() {
    let mut physics = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let floor = physics.add_body(RigidBody::new_box(
        Vec3::new(0.0, -1.0, 0.0),
        Vec3::new(5.0, 1.0, 5.0),
        0.0,
    ));
    let _ = floor;
    let mut boxes = Vec::new();
    for i in 0..3 {
        boxes.push(physics.add_body(RigidBody::new_box(
            Vec3::new(0.0, 0.25 + i as f32 * 0.5, 0.0),
            Vec3::splat(0.25),
            1.0,
        )));
    }
    for _ in 0..600 {
        physics.step(DT);
    }
    assert_eq!(
        physics.sleeping_count(),
        3,
        "settled stack must sleep as a whole"
    );
    let tops: Vec<f32> = boxes
        .iter()
        .map(|h| physics.get_body(*h).unwrap().position.y)
        .collect();
    // A dropped box wakes the pile on impact; the pile holds.
    let dropped = physics.add_body(RigidBody::new_box(
        Vec3::new(0.0, 3.0, 0.0),
        Vec3::splat(0.25),
        1.0,
    ));
    let mut woke = false;
    for _ in 0..180 {
        physics.step(DT);
        if physics.sleeping_count() < 3 {
            woke = true;
            break;
        }
    }
    assert!(woke, "fresh impact must wake the sleeper");
    for _ in 0..600 {
        physics.step(DT);
    }
    for (h, y0) in boxes.iter().zip(tops.iter()) {
        let y = physics.get_body(*h).unwrap().position.y;
        assert!(
            (y - y0).abs() < 0.05,
            "pile must hold through wake + resettle"
        );
    }
    let dy = physics.get_body(dropped).unwrap().position.y;
    assert!(
        (dy - 1.75).abs() < 0.15,
        "dropped box must rest on the pile, got {dy}"
    );
    // An externally set velocity wakes immediately.
    physics.get_body_mut(boxes[0]).unwrap().velocity = Vec3::new(2.0, 0.0, 0.0);
    physics.step(DT);
    assert!(
        physics.sleeping_count() < 4,
        "velocity kick must wake the sleeper"
    );
}
#[test]
fn avbd_substeps_honor_host_dt() {
    // Reference: 60 steps at the native 1/60 s.
    let mut ref_physics = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let r = ref_physics.add_body(RigidBody::new_box(
        Vec3::new(0.0, 5.0, 0.0),
        Vec3::splat(0.25),
        1.0,
    ));
    for _ in 0..60 {
        ref_physics.step(DT);
    }
    let y_ref = ref_physics.get_body(r).unwrap().position.y;
    // 120 Hz host: alternate sim/skip must reproduce the reference.
    let mut fast = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let f = fast.add_body(RigidBody::new_box(
        Vec3::new(0.0, 5.0, 0.0),
        Vec3::splat(0.25),
        1.0,
    ));
    for _ in 0..120 {
        fast.step(DT / 2.0);
    }
    let y_fast = fast.get_body(f).unwrap().position.y;
    assert!(
        (y_fast - y_ref).abs() < 1e-4,
        "120 Hz must match the 60 Hz reference: {y_fast} vs {y_ref}"
    );
    // Hitch frame (1/30 s) replays two whole steps.
    let mut hitch = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let hh = hitch.add_body(RigidBody::new_box(
        Vec3::new(0.0, 5.0, 0.0),
        Vec3::splat(0.25),
        1.0,
    ));
    for _ in 0..30 {
        hitch.step(2.0 * DT);
    }
    let y_hitch = hitch.get_body(hh).unwrap().position.y;
    assert!(
        (y_hitch - y_ref).abs() < 1e-4,
        "hitch frames must match the reference: {y_hitch} vs {y_ref}"
    );
    // Spiral guard: a 1 s debt simulates at most MAX_SUBSTEPS, never the
    // full fall (slow motion instead of explosion).
    let mut stall = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let s = stall.add_body(RigidBody::new_box(
        Vec3::new(0.0, 5.0, 0.0),
        Vec3::splat(0.25),
        1.0,
    ));
    stall.step(1.0);
    let y_stall = stall.get_body(s).unwrap().position.y;
    assert!(
        y_stall > 4.9,
        "capped debt must not free-fall a full second, got {y_stall}"
    );
}

#[test]
fn avbd_sphere_tower_holds_like_builtin() {
    // Sphere towers need no multi-point contact in the stable regime: a
    // perturbed 3-stack and a dimple pocket settle and hold at builtin
    // parity (measured: same offsets, both asleep).
    let mut physics = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    physics.add_body(RigidBody::new_box(
        Vec3::new(0.0, -1.0, 0.0),
        Vec3::new(5.0, 1.0, 5.0),
        0.0,
    ));
    let mut hs = Vec::new();
    for i in 0..3 {
        let mut b = RigidBody::new_sphere(
            Vec3::new(if i == 2 { 0.05 } else { 0.0 }, 0.5 + i as f32 * 1.0, 0.0),
            0.5,
            1.0,
        );
        b.rolling_friction = 0.3;
        hs.push(physics.add_body(b));
    }
    for _ in 0..600 {
        physics.step(DT);
    }
    for (h, y0) in hs.iter().zip([0.5, 1.5, 2.5]) {
        let b = physics.get_body(*h).unwrap();
        assert!(
            (b.position.y - y0).abs() < 0.05 && b.position.x.abs() < 0.1,
            "tower must hold its levels"
        );
    }
    // Dimple pocket: a dropped sphere settles between two base spheres.
    let mut pocket = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    pocket.add_body(RigidBody::new_box(
        Vec3::new(0.0, -1.0, 0.0),
        Vec3::new(5.0, 1.0, 5.0),
        0.0,
    ));
    for x in [-0.5, 0.5] {
        let mut b = RigidBody::new_sphere(Vec3::new(x, 0.5, 0.0), 0.5, 1.0);
        b.rolling_friction = 0.3;
        pocket.add_body(b);
    }
    let mut t = RigidBody::new_sphere(Vec3::new(0.0, 2.5, 0.0), 0.5, 1.0);
    t.rolling_friction = 0.3;
    let th = pocket.add_body(t);
    for _ in 0..900 {
        pocket.step(DT);
    }
    let tb = pocket.get_body(th).unwrap();
    assert!(
        tb.velocity.length() < 0.05
            && tb.position.x.abs() < 0.05
            && (tb.position.y - 1.37).abs() < 0.1,
        "dropped sphere must rest in the pocket"
    );
}

#[test]
fn avbd_tall_tower_drop_settle_holds() {
    // Tall-tower regime (past the stable 3-stack): a settled 3-stack
    // takes three more spheres dropped from ~1 m above their rest pose
    // one at a time; the 6-stack settles and holds. Asserts contact
    // state (rest pose AND near-zero velocity), never velocity alone.
    let mut physics = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    physics.add_body(RigidBody::new_box(
        Vec3::new(0.0, -1.0, 0.0),
        Vec3::new(5.0, 1.0, 5.0),
        0.0,
    ));
    let mut hs = Vec::new();
    for i in 0..3 {
        let mut b = RigidBody::new_sphere(Vec3::new(0.0, 0.5 + i as f32, 0.0), 0.5, 1.0);
        b.rolling_friction = 0.3;
        hs.push(physics.add_body(b));
    }
    for _ in 0..600 {
        physics.step(DT);
    }
    for i in 3..6 {
        let rest = 0.5 + i as f32;
        let mut t = RigidBody::new_sphere(Vec3::new(0.0, rest + 1.2, 0.0), 0.5, 1.0);
        t.rolling_friction = 0.3;
        hs.push(physics.add_body(t));
        for _ in 0..900 {
            physics.step(DT);
        }
    }
    for (k, (h, y0)) in hs.iter().zip([0.5, 1.5, 2.5, 3.5, 4.5, 5.5]).enumerate() {
        let b = physics.get_body(*h).unwrap();
        assert!(
            (b.position.y - y0).abs() < 0.1
                && b.position.x.abs() < 0.15
                && b.velocity.length() < 0.1,
            "tower level {k} must hold its rest pose"
        );
    }
}

#[test]
fn avbd_fast_box_stops_at_thin_wall() {
    // G6 parity: a 0.5 m box at 10 m/s (17 cm/step) against a 4 cm wall —
    // without the TOI clamp it tunnels; with it, it rests on the face
    // (restitution 0: the test is about tunneling, not bouncing).
    let mut physics = AvbdEngine::new(Vec3::ZERO);
    physics.add_body(RigidBody::new_box(
        Vec3::new(5.0, 0.0, 0.0),
        Vec3::new(0.02, 2.0, 2.0),
        0.0,
    ));
    let mut b = RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.25), 1.0);
    b.velocity = Vec3::new(10.0, 0.0, 0.0);
    b.restitution = 0.0;
    let h = physics.add_body(b);
    for _ in 0..120 {
        physics.step(DT);
    }
    let x = physics.get_body(h).unwrap().position.x;
    assert!(
        x < 5.0 && x > 4.0,
        "fast box must rest on the wall face, got {x}"
    );
}

#[test]
fn avbd_wheel_degenerate_axle_falls_back() {
    // Parallel axle must orthogonalize deterministically (no NaN), mirror
    // of the builtin fallback test.
    let mut physics = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let a = physics.add_body(RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.5), 1.0));
    let b = physics.add_body(RigidBody::new_box(
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::splat(0.5),
        1.0,
    ));
    assert!(
        physics
            .add_joint(
                a,
                b,
                JointKind::Wheel {
                    local_anchor_a: Vec3::ZERO,
                    local_anchor_b: Vec3::ZERO,
                    local_suspension_a: Vec3::Y,
                    local_suspension_b: Vec3::Y,
                    local_axle_a: Vec3::Y,
                    local_axle_b: Vec3::Y,
                    suspension: WheelSuspension {
                        frequency_hz: 2.0,
                        damping_ratio: 0.5,
                    },
                    motor: None,
                },
            )
            .is_ok()
    );
    for _ in 0..60 {
        physics.step(DT);
    }
    for h in [a, b] {
        let body = physics.get_body(h).unwrap();
        assert!(
            body.position.is_finite() && body.velocity.is_finite(),
            "no NaN after degenerate assembly"
        );
    }
}

#[test]
fn avbd_gear_ratio_couples_hinges() {
    // Mirror of the builtin scene: motor-driven hinge A coupled 2:1 to a
    // free hinge B. AVBD solves the gear at position level (Box2D-style),
    // unlike the builtin velocity-only pass.
    let mut physics = AvbdEngine::new(Vec3::ZERO);
    let ground = physics.add_body(RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.2), 0.0));
    let arm_a = physics.add_body(RigidBody::new_box(
        Vec3::new(0.0, 0.6, 0.0),
        Vec3::new(0.1, 0.6, 0.1),
        1.0,
    ));
    let arm_b = physics.add_body(RigidBody::new_box(
        Vec3::new(1.0, 0.6, 0.0),
        Vec3::new(0.1, 0.6, 0.1),
        1.0,
    ));
    let ja = physics
        .add_joint(
            ground,
            arm_a,
            JointKind::Revolute {
                local_anchor_a: Vec3::ZERO,
                local_anchor_b: Vec3::new(0.0, -0.6, 0.0),
                local_axis_a: Vec3::Z,
                local_axis_b: Vec3::Z,
                limit: None,
                motor: Some(RevoluteMotor {
                    target_speed: 1.5,
                    max_torque: 20.0,
                }),
            },
        )
        .expect("valid joint");
    let jb = physics
        .add_joint(
            ground,
            arm_b,
            JointKind::Revolute {
                local_anchor_a: Vec3::new(1.0, 0.0, 0.0),
                local_anchor_b: Vec3::new(0.0, -0.6, 0.0),
                local_axis_a: Vec3::Z,
                local_axis_b: Vec3::Z,
                limit: None,
                motor: None,
            },
        )
        .expect("valid joint");
    physics
        .add_joint(
            arm_a,
            arm_b,
            JointKind::Gear {
                joint_a: ja,
                joint_b: jb,
                ratio: 2.0,
            },
        )
        .expect("valid gear");
    // Multi-turn aware: the motor spins A past PI. The z_twist readout
    // (2*asin) FOLDS past PI (it cannot distinguish th/2 from PI-th/2),
    // so accumulate an atan2-based twist instead — same folding-free
    // measure the solver uses (quat_twist). Same gate on the true residual.
    let wrap = |x: f32| {
        (x + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
    };
    let atan_twist = |q: glam::Quat| 2.0 * q.z.atan2(q.w);
    let (mut ua, mut ub) = (0.0f32, 0.0f32);
    let (mut pa, mut pb) = (0.0f32, 0.0f32);
    for i in 0..180 {
        physics.step(DT);
        let xa = atan_twist(physics.get_body(arm_a).unwrap().orientation);
        let xb = atan_twist(physics.get_body(arm_b).unwrap().orientation);
        if i == 0 {
            pa = xa;
            pb = xb;
        }
        ua += wrap(xa - pa);
        ub += wrap(xb - pb);
        pa = xa;
        pb = xb;
    }
    let qa = physics.get_body(arm_a).unwrap().orientation;
    let ta = z_twist(qa);
    assert!(ta.abs() > 0.5, "motor must turn hinge A, got twist {ta}");
    let c = (ua + 2.0 * ub).abs();
    assert!(
        c < 0.35 * ua.abs().max(1.0),
        "gear must hold a + 2b = 0, got a={ua} b={ub}"
    );
}

#[test]
fn avbd_sixdof_all_locked_behaves_like_fixed() {
    // Mirror of the builtin scene: all axes locked welds the pair.
    let locked = [AxisConfig::Locked; 3];
    let mut physics = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let a = physics.add_body(RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.5), 1.0));
    let b = physics.add_body(RigidBody::new_box(
        Vec3::new(0.0, 1.4, 0.0),
        Vec3::splat(0.5),
        1.0,
    ));
    physics
        .add_joint(
            a,
            b,
            JointKind::SixDof {
                local_anchor_a: Vec3::ZERO,
                local_anchor_b: Vec3::ZERO,
                linear: locked,
                angular: locked,
            },
        )
        .expect("valid joint");
    for _ in 0..180 {
        physics.step(DT);
    }
    let (pa, pb) = (physics.get_body(a).unwrap(), physics.get_body(b).unwrap());
    let gap = (pb.position - pa.position).y;
    assert!(
        (gap - 1.4).abs() < 0.05,
        "all-locked six-DOF must weld, got gap {gap}"
    );
}

#[test]
fn avbd_sixdof_free_axis_slides_but_locked_holds() {
    // Mirror of the builtin scene: X slides under impulse, Y holds.
    let mut physics = AvbdEngine::new(Vec3::ZERO);
    let a = physics.add_body(RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.5), 1.0));
    let b = physics.add_body(RigidBody::new_box(Vec3::X, Vec3::splat(0.5), 1.0));
    physics
        .add_joint(
            a,
            b,
            JointKind::SixDof {
                local_anchor_a: Vec3::ZERO,
                local_anchor_b: Vec3::ZERO,
                linear: [AxisConfig::Free, AxisConfig::Locked, AxisConfig::Locked],
                angular: [AxisConfig::Locked; 3],
            },
        )
        .expect("valid joint");
    physics.get_body_mut(b).unwrap().velocity = Vec3::new(3.0, 1.0, 0.0);
    for _ in 0..60 {
        physics.step(DT);
    }
    let (pa, pb) = (physics.get_body(a).unwrap(), physics.get_body(b).unwrap());
    let d = pb.position - pa.position;
    assert!(d.x > 1.5, "free X must slide, got {d:?}");
    assert!(d.y.abs() < 0.08, "locked Y must hold, got {d:?}");
}

#[test]
fn avbd_sixdof_angular_limit_blocks_spin() {
    // Mirror of the builtin scene: fast Z spin clamps at the window.
    let mut physics = AvbdEngine::new(Vec3::ZERO);
    let a = physics.add_body(RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.5), 0.0));
    let b = physics.add_body(RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.4), 1.0));
    physics
        .add_joint(
            a,
            b,
            JointKind::SixDof {
                local_anchor_a: Vec3::ZERO,
                local_anchor_b: Vec3::ZERO,
                linear: [AxisConfig::Locked; 3],
                angular: [
                    AxisConfig::Locked,
                    AxisConfig::Locked,
                    AxisConfig::Limited {
                        min: -0.2,
                        max: 0.2,
                    },
                ],
            },
        )
        .expect("valid joint");
    physics.get_body_mut(b).unwrap().angular_velocity = Vec3::new(0.0, 0.0, 8.0);
    for _ in 0..120 {
        physics.step(DT);
    }
    let qb = physics.get_body(b).unwrap().orientation;
    let tw = z_twist(qb);
    assert!(
        tw.abs() < 0.4,
        "Z twist must clamp near the 0.2 window, got {tw}"
    );
}

/// Canonical cross-platform determinism snapshot for AVBD (mirrors the builtin `determinism_snapshot_*` scene 1:1): floor, 4-box
/// stack, dropped sphere, fast box, ball-jointed pendulum — stepped 120
/// times, hashed bit-for-bit against `data/avbd_snapshot.hex` generated on
/// ARM. AVBD is single-threaded by construction, so this pins codegen/float
/// drift (fma fusion, libm) rather than thread scheduling; run-to-run
/// scheduling independence is already covered by
/// `avbd_determinism_run_to_run`. Re-baseline ONLY for intentional solver
/// changes: run `avbd_snapshot_regenerate` (ignored), inspect the diff.
fn avbd_snapshot_scene() -> (AvbdEngine, Vec<BodyHandle>) {
    let mut physics = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let mut handles = Vec::new();
    handles.push(physics.add_body(RigidBody::new_box(
        Vec3::new(0.0, -1.0, 0.0),
        Vec3::new(10.0, 1.0, 10.0),
        0.0,
    )));
    for i in 0..4 {
        handles.push(physics.add_body(RigidBody::new_box(
            Vec3::new(0.0, 0.5 + i as f32 * 1.02, 0.0),
            Vec3::splat(0.5),
            1.0,
        )));
    }
    handles.push(physics.add_body(RigidBody::new_sphere(Vec3::new(3.0, 6.0, 0.0), 0.5, 1.0)));
    let mut fast = RigidBody::new_box(Vec3::new(-3.0, 8.0, 0.0), Vec3::splat(0.4), 1.0);
    fast.velocity = Vec3::new(0.0, -30.0, 0.0);
    handles.push(physics.add_body(fast));
    let anchor = physics.add_body(RigidBody::new_box(
        Vec3::new(6.0, 3.0, 0.0),
        Vec3::splat(0.5),
        0.0,
    ));
    let arm = physics.add_body(RigidBody::new_box(
        Vec3::new(6.0, 1.0, 0.0),
        Vec3::splat(0.5),
        1.0,
    ));
    handles.push(anchor);
    handles.push(arm);
    assert!(
        physics
            .add_joint(
                anchor,
                arm,
                JointKind::Ball {
                    local_anchor_a: Vec3::new(0.0, -1.0, 0.0),
                    local_anchor_b: Vec3::new(0.0, 1.0, 0.0),
                },
            )
            .is_ok(),
        "snapshot pendulum joint must build"
    );
    (physics, handles)
}

fn avbd_snapshot_render(physics: &AvbdEngine, handles: &[BodyHandle]) -> String {
    let mut out = format!(
        "ornis-avbd-snapshot v1 bodies={} steps=120 dt=0.0166667\n",
        handles.len()
    );
    for &h in handles {
        let b = physics.get_body(h).unwrap();
        let mut first = true;
        for x in b
            .position
            .to_array()
            .into_iter()
            .chain(b.orientation.to_array())
            .chain(b.velocity.to_array())
            .chain(b.angular_velocity.to_array())
        {
            if !first {
                out.push(' ');
            }
            first = false;
            out.push_str(&format!("{:08x}", x.to_bits()));
        }
        out.push('\n');
    }
    out
}

#[test]
fn avbd_snapshot_matches_canonical() {
    let (mut physics, handles) = avbd_snapshot_scene();
    for _ in 0..120 {
        physics.step(DT);
    }
    let expected = include_str!("../data/avbd_snapshot.hex");
    assert_eq!(
        avbd_snapshot_render(&physics, &handles),
        expected,
        "AVBD bits drifted: intentional solver change? re-baseline via \
         avbd_snapshot_regenerate, else float/codegen drift"
    );
}

#[test]
#[ignore]
fn avbd_snapshot_regenerate() {
    let (mut physics, handles) = avbd_snapshot_scene();
    for _ in 0..120 {
        physics.step(DT);
    }
    let path = format!(
        "{}/tests/data/avbd_snapshot.hex",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::write(path, avbd_snapshot_render(&physics, &handles)).unwrap();
}

// Slow (~37s: 265-body scene, 80 AVBD steps under 1- and 32-thread pools).
// Skipped by the default suite; full profile: cargo test -p ornis-physics -- --ignored
#[test]
#[ignore]
fn avbd_confluence_one_vs_many_threads() {
    // Thread-schedule independence: parallel pair discovery must not leak
    // the thread schedule into the simulation. A heterogeneous scene above the 256-body
    // parallel threshold (tiled boxes + stack + sphere + fast drop +
    // pendulum) runs 80 steps under 1-thread and 32-thread rayon pools;
    // full states must match bit-for-bit. Diet: 80 steps keep every dynamic
    // phase (fast-box bounce ~step 15, sphere landing ~step 64 + contact
    // settle) at ~2/3 the cost. The sweep stays
    // single-threaded (Gauss-Seidel order is load-bearing), so this pins
    // discovery determinism: pure bundles in, canonical ordered merge.
    type Snapshot = ([u32; 3], [u32; 4], [u32; 3], [u32; 3]);
    fn build() -> (AvbdEngine, Vec<BodyHandle>) {
        let mut physics = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
        let mut handles = Vec::new();
        handles.push(physics.add_body(RigidBody::new_box(
            Vec3::new(0.0, -1.0, 0.0),
            Vec3::new(10.0, 1.0, 10.0),
            0.0,
        )));
        for gx in 0..16 {
            for gz in 0..16 {
                handles.push(physics.add_body(RigidBody::new_box(
                    Vec3::new(gx as f32 * 1.1 - 8.25, 0.5, gz as f32 * 1.1 - 8.25),
                    Vec3::splat(0.5),
                    1.0,
                )));
            }
        }
        for i in 0..4 {
            handles.push(physics.add_body(RigidBody::new_box(
                Vec3::new(0.0, 0.5 + i as f32 * 1.02, 0.0),
                Vec3::splat(0.5),
                1.0,
            )));
        }
        handles.push(physics.add_body(RigidBody::new_sphere(Vec3::new(3.0, 6.0, 0.0), 0.5, 1.0)));
        let mut fast = RigidBody::new_box(Vec3::new(-3.0, 8.0, 0.0), Vec3::splat(0.4), 1.0);
        fast.velocity = Vec3::new(0.0, -30.0, 0.0);
        handles.push(physics.add_body(fast));
        let anchor = physics.add_body(RigidBody::new_box(
            Vec3::new(6.0, 3.0, 0.0),
            Vec3::splat(0.5),
            0.0,
        ));
        let arm = physics.add_body(RigidBody::new_box(
            Vec3::new(6.0, 1.0, 0.0),
            Vec3::splat(0.5),
            1.0,
        ));
        handles.push(anchor);
        handles.push(arm);
        physics
            .add_joint(
                anchor,
                arm,
                JointKind::Ball {
                    local_anchor_a: Vec3::new(0.0, -1.0, 0.0),
                    local_anchor_b: Vec3::new(0.0, 1.0, 0.0),
                },
            )
            .expect("valid joint");
        (physics, handles)
    }
    fn snapshot(physics: &AvbdEngine, handles: &[BodyHandle]) -> Vec<Snapshot> {
        handles
            .iter()
            .map(|&h| {
                let b = physics.get_body(h).unwrap();
                (
                    b.position.to_array().map(f32::to_bits),
                    b.orientation.to_array().map(f32::to_bits),
                    b.velocity.to_array().map(f32::to_bits),
                    b.angular_velocity.to_array().map(f32::to_bits),
                )
            })
            .collect()
    }
    fn run(threads: usize) -> Vec<Snapshot> {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .unwrap();
        pool.install(|| {
            let (mut physics, handles) = build();
            assert!(
                handles.len() > 256,
                "confluence scene must engage the parallel path"
            );
            for _ in 0..80 {
                physics.step(DT);
            }
            snapshot(&physics, &handles)
        })
    }
    let single = run(1);
    let multi = run(32);
    assert_eq!(single.len(), multi.len(), "body count differs between runs");
    for (i, (a, b)) in single.iter().zip(multi.iter()).enumerate() {
        assert_eq!(
            a, b,
            "body {i} diverged between 1-thread and 32-thread runs"
        );
    }
}

#[test]
fn avbd_bounced_retouch_catches_at_offset() {
    // Second impact past a 30 m/s bounce: the box bounces off the floor,
    // falls back at ~9.5 m/s and must be caught — including under lateral
    // offset from the floor center, where per-body patch centers keep the
    // small body's true face corners admitted (a shared body-center
    // midpoint drifts off the patch, gates corners out 1.5 m away and
    // tunnels). Asserts contact state (rest pose AND near-zero velocity),
    // never velocity alone.
    for x0 in [-3.0, 0.0] {
        let mut physics = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
        physics.add_body(RigidBody::new_box(
            Vec3::new(0.0, -1.0, 0.0),
            Vec3::new(10.0, 1.0, 10.0),
            0.0,
        ));
        let mut falling = RigidBody::new_box(Vec3::new(x0, 8.0, 0.0), Vec3::splat(0.4), 1.0);
        falling.velocity = Vec3::new(0.0, -30.0, 0.0);
        let h = physics.add_body(falling);
        let mut min_y = f32::INFINITY;
        for _ in 0..300 {
            physics.step(DT);
            min_y = min_y.min(physics.get_body(h).unwrap().position.y);
        }
        let b = physics.get_body(h).unwrap();
        assert!(
            min_y > 0.0,
            "retouch at x={x0} must not tunnel, min_y={min_y}"
        );
        assert!(
            (b.position.y - 0.4).abs() < 0.05
                && (b.position.x - x0).abs() < 0.15
                && b.velocity.length() < 0.5,
            "retouch at x={x0} must rest on the floor, got pos={:?} v={:?}",
            b.position,
            b.velocity
        );
    }
}

/// Custom-collider bridge end to end on AVBD: a per-entity custom soup
/// (vertex soup + triangle indices, the shape a render/editor bridge hands
/// over) built with `RigidBody::new_trimesh` as a static floor — a dropped
/// ball rests at mesh top + radius through the BVH triangle loop. The SI
/// twin is `ball_rests_on_trimesh_floor`; both engines must honor the same
/// TriMesh path (see `Shape::pair_support` for the two undefined pairs).
#[test]
fn avbd_ball_rests_on_trimesh_floor() {
    use ornis_physics::PairSupport;
    let mut physics = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let floor_tris = [Triangle::from_raw([0, 1, 2]), Triangle::from_raw([0, 3, 1])];
    let floor = physics.add_body(RigidBody::new_trimesh(
        Vec3::ZERO,
        &[
            Vec3::new(-5.0, 0.0, -5.0),
            Vec3::new(5.0, 0.0, 5.0),
            Vec3::new(5.0, 0.0, -5.0),
            Vec3::new(-5.0, 0.0, 5.0),
        ],
        &floor_tris,
        0.0,
    ));
    // The bridge pair is on the closed supported list — a custom soup is a
    // first-class collider here, not a quiet skip.
    assert_eq!(
        physics
            .get_body(floor)
            .unwrap()
            .shape
            .pair_support(&RigidBody::new_sphere(Vec3::ZERO, 0.5, 1.0).shape),
        PairSupport::Supported
    );
    let ball = physics.add_body(RigidBody::new_sphere(Vec3::new(0.4, 4.0, -0.3), 0.5, 1.0));
    for _ in 0..600 {
        physics.step(DT);
    }
    let b = physics.get_body(ball).unwrap();
    assert!(
        (b.position.y - 0.5).abs() < 0.08,
        "ball must rest at mesh top (0.0)+radius(0.5), got {}",
        b.position.y
    );
    assert!(
        b.velocity.length() < 0.2,
        "resting velocity near zero, got {}",
        b.velocity
    );
}
