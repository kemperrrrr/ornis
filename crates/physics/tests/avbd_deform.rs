//! AVBD deformables gate (#348): cloth (StVK membrane + dihedral bending)
//! and volumetric Neo-Hookean bodies step through [`AvbdEngine`] on the CPU
//! with a stable, convergent, deterministic solver. The XPBD soft path is
//! untouched and is the comparison reference where a common scenario exists.

use glam::Vec3;
use ornis_physics::avbd::{ClothDesc, DeformHandle, DeformableBody, StrandDesc, TetDesc};
use ornis_physics::soft::ClothPin;
use ornis_physics::{AvbdEngine, Engine, PhysicsEngine, SoftBody, SolverKind};

const DT: f32 = 1.0 / 60.0;
const GRAVITY: Vec3 = Vec3::new(0.0, -9.81, 0.0);

/// Cloth description with the gate's standard material.
fn cloth_desc(cols: usize, rows: usize, pin: ClothPin) -> ClothDesc {
    ClothDesc {
        spacing: 0.1,
        mass: 0.02,
        mu: 1.0e4,
        lambda: 5.0e3,
        bending: 1.0e-3,
        pin,
        ..ClothDesc::new(Vec3::ZERO, cols, rows)
    }
}

/// 8x8 hanging cloth (top row pinned), the standard scene of the gate.
fn cloth(engine: &mut AvbdEngine) -> DeformHandle {
    engine.add_deformable(DeformableBody::cloth_grid(cloth_desc(
        8,
        8,
        ClothPin::TopRow,
    )))
}

/// Mean `y` of the bottom grid row.
fn bottom_row_mean(positions: &[Vec3], cols: usize) -> f32 {
    let start = positions.len() - cols;
    positions[start..].iter().map(|p| p.y).sum::<f32>() / cols as f32
}

/// Total mechanical energy of a registered deformable.
fn total_energy(engine: &AvbdEngine, handle: DeformHandle) -> f32 {
    let body = engine.deformable(handle).expect("deformable survives");
    body.elastic_energy() + body.kinetic_energy()
}

/// Pinned distance chain: the pin is exact, and edges carry load without
/// unbounded stretch.
#[test]
fn strand_stretches_under_gravity_with_exact_pins() {
    let mut engine = AvbdEngine::new(GRAVITY);
    let mut desc = StrandDesc::new(Vec3::new(0.0, 2.0, 0.0), 5);
    desc.stiffness = 2000.0;
    desc.pin = ClothPin::TopRow;
    let handle = engine.add_deformable(DeformableBody::strand(desc));
    // Mass damping settles the undamped chain so the stretch band is the
    // equilibrium residual, not an oscillation phase.
    engine.deformable_mut(handle).expect("registered").damping = 10.0;
    for _ in 0..180 {
        engine.step(DT);
    }
    let body = engine.deformable(handle).expect("deformable survives");
    assert_eq!(
        body.position(0),
        Some(Vec3::new(0.0, 2.0, 0.0)),
        "the pinned particle never moves"
    );
    // Static equilibrium under gravity: edge `i` (from the pin) carries the
    // weight of the particles below it, so its stretch is
    // `(count - 1 - i)·m·g / stiffness`.
    let positions = body.positions();
    for (edge, pair) in positions.windows(2).enumerate() {
        let expected = (4 - edge) as f32 * 9.81 / 2000.0;
        let stretch = (pair[1] - pair[0]).length() - 0.1;
        assert!(
            (stretch - expected).abs() < 0.05 * expected + 1e-4,
            "edge {edge} stretch {stretch} vs analytic {expected}"
        );
    }
    assert!(
        body.elastic_energy().is_finite(),
        "edge rows stay finite: {}",
        body.elastic_energy()
    );
}

/// Cloth hangs from its pinned top row under gravity and comes to rest.
#[test]
fn cloth_hangs_from_pins_and_settles() {
    let mut engine = AvbdEngine::new(GRAVITY);
    let handle = cloth(&mut engine);
    engine.deformable_mut(handle).expect("registered").damping = 2.0;
    for _ in 0..600 {
        engine.step(DT);
    }
    let body = engine.deformable(handle).expect("deformable survives");
    let positions = body.positions();
    for (i, p) in positions[..8].iter().enumerate() {
        assert_eq!(p.y, 0.0, "pin {i} moved");
    }
    let bottom = bottom_row_mean(&positions, 8);
    // Seven rows of 0.1 m; finite stiffness sags a little past the
    // inextensible -0.7.
    assert!(
        (-0.76..=-0.6).contains(&bottom),
        "bottom row mean y {bottom}, want ~-0.7"
    );
    let max_speed = body
        .velocities()
        .iter()
        .map(|v| v.length())
        .fold(0.0f32, f32::max);
    assert!(max_speed < 0.05, "cloth not settled: max speed {max_speed}");
}

/// Membrane elements preserve the sheet: edges and triangle areas stay
/// within a documented finite-stiffness band while carrying the hanging load.
#[test]
fn cloth_keeps_edge_lengths_and_area() {
    let mut engine = AvbdEngine::new(GRAVITY);
    let handle = cloth(&mut engine);
    engine.deformable_mut(handle).expect("registered").damping = 2.0;
    for _ in 0..600 {
        engine.step(DT);
    }
    let body = engine.deformable(handle).expect("deformable survives");
    let positions = body.positions();
    let cols = 8usize;
    let mut worst_edge = 0.0f32;
    for r in 0..8 {
        for c in 0..8 {
            let i = r * cols + c;
            for (dr, dc) in [(0usize, 1usize), (1, 0)] {
                if r + dr < 8 && c + dc < 8 {
                    let j = (r + dr) * cols + (c + dc);
                    let len = (positions[i] - positions[j]).length();
                    worst_edge = worst_edge.max((len / 0.1 - 1.0).abs());
                }
            }
        }
    }
    // Finite-stiffness stretch under 7 rows of load: measured well under
    // 5%; the gate keeps 10% to leave the material parameters free.
    assert!(worst_edge < 0.1, "worst edge strain {worst_edge}");
    let mut worst_area = 0.0f32;
    for tri in body.surface() {
        let [a, b, c] = tri.map(|i| positions[i as usize]);
        let area = 0.5 * (b - a).cross(c - a).length();
        worst_area = worst_area.max((area / 0.005 - 1.0).abs());
    }
    assert!(worst_area < 0.15, "worst triangle area error {worst_area}");
}

/// Pins are exact hard constraints through the engine: their positions are
/// bit-identical after hundreds of gravity steps.
#[test]
fn pins_hold_exactly() {
    let mut engine = AvbdEngine::new(GRAVITY);
    let handle = cloth(&mut engine);
    let pins: Vec<Vec3> = (0..8)
        .map(|i| {
            engine
                .deformable(handle)
                .expect("registered")
                .position(i)
                .expect("pin")
        })
        .collect();
    for _ in 0..300 {
        engine.step(DT);
    }
    let body = engine.deformable(handle).expect("deformable survives");
    for (i, pin) in pins.iter().enumerate() {
        assert_eq!(body.position(i), Some(*pin), "pin {i} moved");
        assert!(body.is_pinned(i));
    }
}

/// Pins can be placed, released and velocity-seeded through the API (the
/// state a unified GPU vertex roster needs), and out-of-range indices are
/// never reported as pinned.
#[test]
fn pins_release_and_velocity_seeds() {
    let mut engine = AvbdEngine::new(GRAVITY);
    // Soft membrane: the released particle must be able to move against it.
    let mut desc = cloth_desc(3, 3, ClothPin::Corners);
    desc.mu = 1.0;
    desc.lambda = 1.0;
    desc.bending = 0.0;
    let handle = engine.add_deformable(DeformableBody::cloth_grid(desc));
    let start = engine
        .deformable(handle)
        .expect("registered")
        .position(1)
        .expect("valid index");
    {
        let body = engine.deformable_mut(handle).expect("registered");
        assert!(!body.is_pinned(1), "interior particle starts free");
        assert!(body.pin(1), "pin a valid particle");
        assert!(body.is_pinned(1), "pin holds");
        assert!(body.set_inverse_mass(1, 1.0 / 0.02), "release the pin");
        assert!(!body.is_pinned(1), "released pin is free again");
        assert!(body.set_velocity(1, Vec3::new(0.0, -2.0, 0.0)));
        assert_eq!(body.velocities()[1], Vec3::new(0.0, -2.0, 0.0));
    }
    for _ in 0..10 {
        engine.step(DT);
    }
    let body = engine.deformable(handle).expect("registered");
    assert!(
        body.position(1).expect("valid index").y < start.y,
        "released and seeded particle moves"
    );
    assert!(!body.is_pinned(99), "out-of-range indices are not pinned");
    assert!(body.is_pinned(0), "corner pin stays pinned");
}

/// A tet cube squeezed to 80% recovers its volume under the Neo-Hookean
/// volumetric response (no gravity, damped settle).
#[test]
fn tet_cube_recovers_volume() {
    let mut engine = AvbdEngine::new(Vec3::ZERO);
    let mut cube = DeformableBody::tet_cube(TetDesc {
        mu: 1.0e4,
        lambda: 5.0e3,
        ..TetDesc::new(Vec3::ZERO, 1.0, 2)
    });
    cube.damping = 2.0;
    let rest = cube.volume();
    assert!(rest > 0.0, "tet cube has positive rest volume");
    let center = Vec3::splat(0.5);
    for i in 0..cube.particle_count() {
        let p = cube.position(i).expect("valid index");
        assert!(cube.set_position(i, center + (p - center) * 0.8));
    }
    let squeezed = cube.volume();
    assert!(squeezed < rest, "compression reduces volume");
    let handle = engine.add_deformable(cube);
    for _ in 0..300 {
        engine.step(DT);
    }
    let body = engine.deformable(handle).expect("deformable survives");
    let volume = body.volume();
    assert!(
        (volume / rest - 1.0).abs() < 0.05,
        "volume {volume} did not recover to {rest}"
    );
}

/// Free vibration without external force never gains energy: implicit VBD
/// dissipates, and the PSD blocks must not pump.
#[test]
fn energy_does_not_pump() {
    let mut engine = AvbdEngine::new(Vec3::ZERO);
    let mut body = DeformableBody::cloth_grid(ClothDesc {
        mu: 5.0e3,
        lambda: 2.0e3,
        pin: ClothPin::Corners,
        ..cloth_desc(6, 6, ClothPin::None)
    });
    for i in 0..body.particle_count() {
        let p = body.position(i).expect("valid index");
        assert!(body.set_position(i, p + Vec3::new(0.0, 0.0, 0.05 * (i as f32).sin())));
    }
    let handle = engine.add_deformable(body);
    let initial = total_energy(&engine, handle);
    assert!(initial > 0.0, "perturbed cloth carries energy");
    let mut peak = initial;
    for _ in 0..600 {
        engine.step(DT);
        let e = total_energy(&engine, handle);
        assert!(e.is_finite(), "non-finite energy");
        peak = peak.max(e);
    }
    // Implicit integration dissipates; the 5% band only guards against
    // pumping (a genuinely unstable block shows growth orders larger).
    assert!(peak <= initial * 1.05, "energy pumped: {initial} -> {peak}");
}

/// Bit-identical run-to-run.
#[test]
fn determinism_run_to_run() {
    fn run() -> Vec<[f32; 3]> {
        let mut engine = AvbdEngine::new(GRAVITY);
        let handle = cloth(&mut engine);
        engine.deformable_mut(handle).expect("registered").damping = 10.0;
        for _ in 0..120 {
            engine.step(DT);
        }
        engine
            .deformable(handle)
            .expect("deformable survives")
            .positions()
            .iter()
            .map(|p| p.to_array())
            .collect()
    }
    assert_eq!(run(), run(), "AVBD deformables must be bit-identical");
}

/// Thread-pool independent: the deform sweep is sequential and never reads
/// the rayon pool that pair discovery uses.
#[test]
fn determinism_across_thread_pools() {
    fn run() -> Vec<[f32; 3]> {
        let mut engine = AvbdEngine::new(GRAVITY);
        let handle = cloth(&mut engine);
        for _ in 0..60 {
            engine.step(DT);
        }
        engine
            .deformable(handle)
            .expect("deformable survives")
            .positions()
            .iter()
            .map(|p| p.to_array())
            .collect()
    }
    let one = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .build()
        .expect("pool")
        .install(run);
    let many = rayon::ThreadPoolBuilder::new()
        .num_threads(4)
        .build()
        .expect("pool")
        .install(run);
    assert_eq!(one, many, "thread count must not leak into deformables");
}

/// More VBD sweeps converge toward the deep-iteration reference: the
/// position error drops monotonically from 5 to 10 to 20 sweeps
/// (the Fig. 13 shape). The state is warmed up first so all runs share one
/// basin of attraction (from rest the 2000-sweep solve may buckle into a
/// different fold, which is a different solution, not a convergence error).
#[test]
fn converges_toward_deep_reference() {
    let mut body = DeformableBody::cloth_grid(ClothDesc {
        mu: 1.0e3,
        lambda: 5.0e2,
        ..cloth_desc(5, 5, ClothPin::TopRow)
    });
    body.damping = 0.5;
    for _ in 0..60 {
        body.step_standalone(DT, GRAVITY, 10);
    }
    let reference = {
        let mut deep = body.clone();
        deep.step_standalone(DT, GRAVITY, 2000);
        deep.positions()
    };
    let mut previous = f32::INFINITY;
    for iterations in [5usize, 10, 20] {
        let mut solved = body.clone();
        solved.step_standalone(DT, GRAVITY, iterations);
        let error = solved
            .positions()
            .iter()
            .zip(&reference)
            .map(|(a, b)| (*a - *b).length())
            .fold(0.0f32, f32::max);
        // 5% slack: f32 reduction is platform-dependent at the last bits,
        // the trend (each doubling of sweeps cuts the error) is the gate.
        assert!(
            error <= previous * 1.05 + 1e-6,
            "error must shrink with sweeps: {iterations} sweeps -> {error} (previous {previous})"
        );
        previous = error;
    }
    // 20 sweeps of a per-step solve are already close to 2000.
    assert!(previous < 5e-2, "20-sweep error {previous}");
}

/// Common hanging-cloth scenario against the XPBD soft path. The two
/// discretizations differ (XPBD distance rows vs StVK triangle FEM), so the
/// gate compares the settled sag and the stretch band, not trajectories:
/// bottom-row height within 1 cm (measured 2.2 mm) and finite positions.
#[test]
fn settled_cloth_shape_close_to_xpbd() {
    const COLS: usize = 6;
    const ROWS: usize = 6;
    const SPACING: f32 = 0.1;
    let mut avbd = AvbdEngine::new(GRAVITY);
    let handle = avbd.add_deformable(DeformableBody::cloth_grid(cloth_desc(
        COLS,
        ROWS,
        ClothPin::TopRow,
    )));
    for _ in 0..600 {
        avbd.step(DT);
    }
    let avbd_bottom = bottom_row_mean(
        &avbd.deformable(handle).expect("registered").positions(),
        COLS,
    );

    let mut xpbd = Engine::new(SolverKind::Xpbd, GRAVITY);
    let mut sheet = SoftBody::cloth_grid(
        Vec3::ZERO,
        COLS,
        ROWS,
        SPACING,
        0.02,
        0.0,
        0.0,
        0.0,
        ClothPin::TopRow,
    );
    sheet.damping = 10.0;
    let soft = xpbd.add_soft_body(sheet);
    for _ in 0..600 {
        xpbd.step(DT);
    }
    let body = xpbd.get_soft_body(soft).expect("soft survives");
    let xpbd_positions: Vec<Vec3> = body.particles.iter().map(|p| p.position).collect();
    let xpbd_bottom = bottom_row_mean(&xpbd_positions, COLS);
    // Measured 2.2 mm apart at these parameters; 1 cm keeps the gate tight
    // without freezing the material choice.
    assert!(
        (avbd_bottom - xpbd_bottom).abs() < 0.01,
        "AVBD bottom {avbd_bottom} vs XPBD {xpbd_bottom}"
    );
    assert!(xpbd_positions.iter().all(|p| p.is_finite()));
    assert!(
        avbd.deformable(handle)
            .expect("registered")
            .positions()
            .iter()
            .all(|p| p.is_finite())
    );
}

/// Two thousand solver steps on a small cloth stay finite (no NaN, no
/// blow-up); the periodic check keeps the failure near its first step.
#[test]
fn long_run_stays_finite() {
    let mut engine = AvbdEngine::new(GRAVITY);
    let handle = engine.add_deformable(DeformableBody::cloth_grid(cloth_desc(
        4,
        4,
        ClothPin::Corners,
    )));
    engine.deformable_mut(handle).expect("registered").damping = 10.0;
    for step in 0..2000 {
        engine.step(DT);
        if step % 100 == 0 {
            let body = engine.deformable(handle).expect("deformable survives");
            let positions = body.positions();
            assert!(
                positions
                    .iter()
                    .all(|p| p.is_finite() && p.length() < 100.0),
                "blow-up at step {step}: {positions:?}"
            );
        }
    }
}

/// Deformables are a separate registry: adding and removing one never
/// changes the rigid trajectory when it is out of contact reach, and handles
/// stay independent of body handles. (In-range cloth now couples to rigid
/// bodies through #349 contact rows; the contact gate covers that.)
#[test]
fn deformables_do_not_disturb_rigid_bodies() {
    fn run(with_cloth: bool) -> [f32; 3] {
        let mut engine = AvbdEngine::new(GRAVITY);
        let box_handle = engine.add_body(ornis_physics::RigidBody::new_box(
            Vec3::new(0.0, 2.0, 0.0),
            Vec3::splat(0.5),
            1.0,
        ));
        engine.add_body(ornis_physics::RigidBody::new_box(
            Vec3::new(0.0, -0.5, 0.0),
            Vec3::new(10.0, 0.5, 10.0),
            0.0,
        ));
        if with_cloth {
            // Far outside the box's bounding sphere plus the contact margin.
            let handle = engine.add_deformable(DeformableBody::cloth_grid(ClothDesc {
                origin: Vec3::new(100.0, 0.0, 0.0),
                ..cloth_desc(8, 8, ClothPin::TopRow)
            }));
            assert_eq!(engine.deformable_count(), 1);
            let _ = handle;
        }
        for _ in 0..120 {
            engine.step(DT);
        }
        engine
            .get_body(box_handle)
            .expect("box survives")
            .position
            .to_array()
    }
    assert_eq!(run(false), run(true), "soft sweep leaked into rigid state");
    let mut engine = AvbdEngine::new(GRAVITY);
    let handle = cloth(&mut engine);
    engine.remove_deformable(handle);
    assert_eq!(engine.deformable_count(), 0);
    assert!(engine.deformable(handle).is_none());
}
