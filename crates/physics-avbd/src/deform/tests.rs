//! Element and body correctness tests for the AVBD deformables.

use super::bend::Bend;
use super::builder::{ClothDesc, TetDesc};
use super::element::Element;
use super::membrane::Membrane;
use super::tet::Tet;
use super::*;
use ornis_gpu_avbd::{clamp_psd_2, identity_3, psd_project_3};
use ornis_physics_core::constants::TET_VOLUME_DIVISOR;
use ornis_physics_xpbd::soft::ClothPin;

fn identity_2() -> [[f32; 2]; 2] {
    [[1.0, 0.0], [0.0, 1.0]]
}

/// Cloth with test stiffness (0.25 m grid, 1 kg per particle).
fn cloth_body(cols: usize, rows: usize, pin: ClothPin) -> DeformableBody {
    DeformableBody::cloth_grid(ClothDesc {
        spacing: 0.25,
        bending: 10.0,
        pin,
        ..ClothDesc::new(Vec3::ZERO, cols, rows)
    })
}

/// Tet cube with test stiffness.
fn tet_body(subdivisions: usize) -> DeformableBody {
    DeformableBody::tet_cube(TetDesc::new(Vec3::ZERO, 1.0, subdivisions))
}

/// Displace every particle deterministically so all element types see a
/// non-trivial (non-planar) configuration.
fn deform(body: &mut DeformableBody) {
    for i in 0..body.positions.len() {
        let f = i as f32;
        body.positions[i] += Vec3::new(0.02 * f.sin(), 0.02 * f.cos(), 0.01 * f.sin());
    }
}

/// Every per-vertex block must be PSD (VBD's block-solve requirement).
fn check_blocks_psd(body: &DeformableBody) {
    for v in 0..body.particle_count() {
        let (h, _) = body.vertex_terms(v);
        let projected = psd_project_3(h);
        for (i, row) in h.iter().enumerate() {
            for (j, x) in row.iter().enumerate() {
                let scale = x.abs().max(1.0);
                assert!(
                    (projected[i][j] - x).abs() <= 1e-3 * scale,
                    "vertex {v}: block not PSD at ({i},{j}): {x} vs {}",
                    projected[i][j]
                );
            }
        }
    }
}

#[test]
fn membrane_analytic_uniaxial_energy() {
    let membrane = Membrane {
        v: [0, 1, 2],
        dm_inv: identity_2(),
        rest_area: HALF,
        mu: 100.0,
        lambda: 50.0,
    };
    let x = [
        Vec3::ZERO,
        Vec3::new(2.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
    ];
    // F = diag(2, 1) -> E = diag(1.5, 0), tr = 1.5.
    let expected = HALF * (100.0 * 1.5 * 1.5 + HALF * 50.0 * 1.5 * 1.5);
    let energy = membrane.energy(&x);
    assert!((energy - expected).abs() < 1e-3, "{energy} vs {expected}");
}

#[test]
fn tet_analytic_uniform_scale_energy() {
    let tet = Tet {
        v: [0, 1, 2, 3],
        dm_inv: identity_3(),
        rest_volume: 1.0 / TET_VOLUME_DIVISOR,
        mu: 100.0,
        lambda: 50.0,
    };
    let s = 1.1f32;
    let x = [
        Vec3::ZERO,
        Vec3::new(s, 0.0, 0.0),
        Vec3::new(0.0, s, 0.0),
        Vec3::new(0.0, 0.0, s),
    ];
    let j = s * s * s;
    let expected = (1.0 / TET_VOLUME_DIVISOR)
        * (HALF * 100.0 * (3.0 * s * s - 3.0) - 100.0 * j.ln()
            + HALF * 50.0 * (j - 1.0) * (j - 1.0));
    let energy = tet.energy(&x);
    assert!((energy - expected).abs() < 1e-3, "{energy} vs {expected}");
}

#[test]
fn bend_known_fold_energy() {
    let bend = Bend {
        v: [0, 1, 2, 3],
        rest_angle: 0.0,
        stiffness: 10.0,
    };
    let x = [
        Vec3::new(-1.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
    ];
    let quarter_turn = std::f32::consts::FRAC_PI_2;
    let expected = HALF * 10.0 * quarter_turn * quarter_turn;
    let energy = bend.energy(&x);
    assert!((energy - expected).abs() < 1e-3, "{energy} vs {expected}");
}

#[test]
fn rest_bodies_are_stress_free() {
    let cloth = cloth_body(4, 4, ClothPin::TopRow);
    assert!(
        cloth.elastic_energy().abs() < 1e-4,
        "{}",
        cloth.elastic_energy()
    );
    let cube = tet_body(2);
    assert!(
        cube.elastic_energy().abs() < 1e-4,
        "{}",
        cube.elastic_energy()
    );
    assert!(cube.volume() > 0.0);
}

/// Analytic per-vertex gradients of one element, in element-vertex order.
fn gradients(verts: &[u32], terms: impl Fn(usize) -> Vec3) -> Vec<Vec3> {
    (0..verts.len()).map(terms).collect()
}

/// Gradient check for a four-vertex element (tet or bending hinge).
fn check_four_vertex_element(
    x: [Vec3; TET_VERTS],
    energy: impl Fn(&[Vec3]) -> f32,
    terms: impl Fn(usize) -> Vec3,
) {
    let analytic = gradients(&[0, 1, 2, 3], terms);
    check_element_gradient(&x, &[0, 1, 2, 3], energy, &analytic);
}

/// Central-difference check of one element's analytic gradient. `x` is the
/// whole position array, `verts` the element's particle indices and
/// `analytic` its per-vertex gradients in the same order.
fn check_element_gradient(
    x: &[Vec3],
    verts: &[u32],
    energy: impl Fn(&[Vec3]) -> f32,
    analytic: &[Vec3],
) {
    // f32 central differences: eps trades truncation against the energy's
    // rounding floor (~1e-7 relative), so the gate is loose (a wrong formula
    // is off by tens of percent, a rounding artefact by a few).
    let eps = 1e-3;
    let tol = 5e-2;
    // One scale for the whole element (its largest gradient): near-zero
    // components are inherently noise-dominated and must not get a
    // per-component relative gate.
    let scale = analytic
        .iter()
        .map(|g| g.length())
        .fold(0.0f32, f32::max)
        .max(1e-3);
    for (a, &va) in verts.iter().enumerate() {
        for axis in Vec3::AXES {
            let mut plus = x.to_vec();
            let mut minus = x.to_vec();
            plus[va as usize] += axis * eps;
            minus[va as usize] -= axis * eps;
            let fd = (energy(&plus) - energy(&minus)) / (2.0 * eps);
            let expected = analytic[a].dot(axis);
            assert!(
                (fd - expected).abs() <= tol * scale,
                "vertex {va} axis {axis:?}: fd {fd} vs analytic {expected}"
            );
        }
    }
}

/// Central-difference check of one element's analytic per-vertex Hessian
/// against the finite difference of its gradient.
///
/// The block is PSD-projected, so the configuration must have a
/// positive-definite block for the comparison to be meaningful: the Cholesky
/// pivots are asserted first (a projected indefinite block keeps a near-zero
/// pivot), then each entry `H[other][axis] = d grad[other] / d x[axis]` is
/// compared to the central difference with a tight relative gate.
fn check_element_hessian(
    x: &[Vec3],
    verts: &[u32],
    terms: impl Fn(&[Vec3], usize) -> ([[f32; AXES]; AXES], Vec3),
) {
    // A larger step than the gradient check: the block is a derivative of the
    // gradient, whose f32 rounding floor divided by the step is the dominant
    // error at 1e-3.
    let eps = 5e-3;
    for (a, &va) in verts.iter().enumerate() {
        let (hess, _) = terms(x, a);
        let d0 = hess[0][0];
        let l10 = hess[1][0] / d0;
        let d1 = hess[1][1] - l10 * hess[1][0];
        let l20 = hess[2][0] / d0;
        let l21 = (hess[2][1] - l20 * hess[1][0]) / d1;
        let d2 = hess[2][2] - l20 * hess[2][0] - l21 * (hess[2][1] - l20 * hess[1][0]);
        assert!(
            d0 > 1e-3 && d1 > 1e-3 && d2 > 1e-3,
            "vertex {va}: block not positive definite (pivots {d0}, {d1}, {d2}): \
             the PSD projection is active and the FD comparison would be meaningless"
        );
        for (axis_index, axis) in Vec3::AXES.into_iter().enumerate() {
            let mut plus = x.to_vec();
            let mut minus = x.to_vec();
            plus[va as usize] += axis * eps;
            minus[va as usize] -= axis * eps;
            let (_, gp) = terms(&plus, a);
            let (_, gm) = terms(&minus, a);
            for other in 0..AXES {
                let fd = (gp[other] - gm[other]) / (2.0 * eps);
                let analytic = hess[other][axis_index];
                let scale = analytic.abs().max(1.0);
                assert!(
                    (analytic - fd).abs() < 1e-3 * scale,
                    "vertex {va} d grad[{other}] / d x[{axis}]: analytic {analytic} vs fd {fd}"
                );
            }
        }
    }
}

#[test]
fn membrane_gradient_matches_finite_difference() {
    let membrane = Membrane {
        v: [0, 1, 2],
        dm_inv: [[0.9, 0.2], [0.0, 1.1]],
        rest_area: 0.4,
        mu: 60.0,
        lambda: 30.0,
    };
    let x = [
        Vec3::ZERO,
        Vec3::new(0.3, 0.05, 0.02),
        Vec3::new(0.03, 0.3, 0.04),
    ];
    let analytic = gradients(&[0, 1, 2], |k| membrane.vertex_terms(&x, k).1);
    check_element_gradient(&x, &[0, 1, 2], |p| membrane.energy(p), &analytic);
}

#[test]
fn bend_gradient_matches_finite_difference() {
    let bend = Bend {
        v: [0, 1, 2, 3],
        rest_angle: 0.1,
        stiffness: 2.0,
    };
    let x = [
        Vec3::ZERO,
        Vec3::new(1.0, 0.1, 0.0),
        Vec3::new(0.2, 1.0, 0.1),
        Vec3::new(0.1, 0.2, 1.0),
    ];
    check_four_vertex_element(x, |p| bend.energy(p), |k| bend.vertex_terms(&x, k).1);
}

#[test]
fn tet_gradient_matches_finite_difference_single() {
    let tet = Tet {
        v: [0, 1, 2, 3],
        dm_inv: identity_3(),
        rest_volume: 0.2,
        mu: 60.0,
        lambda: 30.0,
    };
    let x = [
        Vec3::ZERO,
        Vec3::new(1.05, 0.05, 0.02),
        Vec3::new(0.03, 0.95, 0.04),
        Vec3::new(0.02, 0.03, 1.1),
    ];
    check_four_vertex_element(x, |p| tet.energy(p), |k| tet.vertex_terms(&x, k).1);
}

/// Inverted tets stay finite: the determinant clamp is a guard, not a
/// physical model (inversion-free handling is #349).
#[test]
fn inverted_tet_stays_finite() {
    let tet = Tet {
        v: [0, 1, 2, 3],
        dm_inv: identity_3(),
        rest_volume: 0.2,
        mu: 60.0,
        lambda: 30.0,
    };
    // Fourth vertex through the base plane: det F < 0.
    let x = [Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::new(0.1, 0.1, -0.5)];
    let energy = tet.energy(&x);
    let (hess, grad) = tet.vertex_terms(&x, 3);
    assert!(energy.is_finite() && grad.is_finite());
    assert!(hess.iter().flatten().all(|v| v.is_finite()));
}

/// A singular (flattened) tet is inert instead of producing NaN.
#[test]
fn singular_tet_is_inert() {
    let tet = Tet {
        v: [0, 1, 2, 3],
        dm_inv: identity_3(),
        rest_volume: 0.2,
        mu: 60.0,
        lambda: 30.0,
    };
    // Coplanar vertices: det F = 0.
    let x = [Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::new(1.0, 1.0, 0.0)];
    assert_eq!(tet.energy(&x), 0.0);
    let (hess, grad) = tet.vertex_terms(&x, 0);
    assert_eq!(grad, Vec3::ZERO);
    assert!(hess.iter().flatten().all(|&v| v == 0.0));
}

/// Every membrane and bending element of a deformed cloth matches its
/// finite-difference gradient at the in-body configuration.
#[test]
fn cloth_elements_match_finite_difference_in_body() {
    let mut cloth = cloth_body(3, 3, ClothPin::Corners);
    deform(&mut cloth);
    let x = cloth.positions.clone();
    let mut checked = 0usize;
    for element in &cloth.elements {
        match element {
            Element::Membrane(e) => {
                let analytic = gradients(&e.v, |k| e.vertex_terms(&x, k).1);
                check_element_gradient(&x, &e.v, |q| e.energy(q), &analytic);
                checked += 1;
            }
            Element::Bend(e) => {
                let analytic = gradients(&e.v, |k| e.vertex_terms(&x, k).1);
                check_element_gradient(&x, &e.v, |q| e.energy(q), &analytic);
                checked += 1;
            }
            Element::Tet(_) => {}
            Element::Edge(_) => {}
        }
    }
    assert!(checked > 0, "cloth carries membrane/bending elements");
}

/// Every tet of a deformed tet cube matches its finite-difference gradient
/// at the in-body configuration.
#[test]
fn tet_elements_match_finite_difference_in_body() {
    let mut cube = tet_body(2);
    deform(&mut cube);
    let x = cube.positions.clone();
    let mut checked = 0usize;
    for element in &cube.elements {
        let Element::Tet(e) = element else {
            continue;
        };
        let analytic = gradients(&e.v, |k| e.vertex_terms(&x, k).1);
        check_element_gradient(&x, &e.v, |q| e.energy(q), &analytic);
        checked += 1;
    }
    assert!(checked > 0, "tet cube carries tets");
}

/// Every tet of a deformed tet cube has its per-vertex Hessian block matching
/// the finite difference of the analytic gradient.
///
/// The CPU pin of the shared block: #534's block assembled the variation
/// with the row/column swapped (asymmetric, ~24 % off the true Hessian); this
/// is the check that would have caught it.
#[test]
fn tet_hessian_matches_finite_difference_in_body() {
    let mut cube = tet_body(2);
    deform(&mut cube);
    let x = cube.positions.clone();
    let mut checked = 0usize;
    for element in &cube.elements {
        let Element::Tet(e) = element else {
            continue;
        };
        check_element_hessian(&x, &e.v, |p, k| e.vertex_terms(p, k));
        checked += 1;
    }
    assert!(checked > 0, "tet cube carries tets");
}

#[test]
fn deformed_vertex_blocks_are_psd() {
    let mut cloth = cloth_body(3, 3, ClothPin::None);
    deform(&mut cloth);
    check_blocks_psd(&cloth);
    let mut cube = tet_body(2);
    deform(&mut cube);
    check_blocks_psd(&cube);
}

#[test]
fn psd_projection_clamps_negative_eigenvalues() {
    let m = [[1.0, 0.0, 0.0], [0.0, -2.0, 0.0], [0.0, 0.0, 3.0]];
    let p = psd_project_3(m);
    assert!((p[0][0] - 1.0).abs() < 1e-4);
    assert!(p[1][1].abs() < 1e-4);
    assert!((p[2][2] - 3.0).abs() < 1e-4);
    let clamped = clamp_psd_2([[-1.0, 0.0], [0.0, 2.0]]);
    assert!(clamped[0][0].abs() < 1e-6);
    assert!((clamped[1][1] - 2.0).abs() < 1e-6);
}

#[test]
fn isolated_hinge_does_not_pump() {
    let mut body = DeformableBody::empty();
    for p in [
        Vec3::ZERO,
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.5, 1.0, 0.0),
        Vec3::new(0.5, 0.0, 1.0),
    ] {
        body.push_particle(p, 1.0);
    }
    body.push_element(Element::Bend(Bend {
        v: [0, 1, 2, 3],
        rest_angle: 0.0,
        stiffness: 1.0,
    }));
    let initial = body.elastic_energy();
    let mut peak = initial;
    for _ in 0..200 {
        body.step_standalone(1.0 / 60.0, Vec3::ZERO, 10);
        peak = peak.max(body.elastic_energy() + body.kinetic_energy());
    }
    assert!(peak <= initial * 1.05, "hinge pumped: {initial} -> {peak}");
}

#[test]
fn pinned_particles_hold_standalone() {
    let mut cloth = cloth_body(4, 4, ClothPin::TopRow);
    let pins: Vec<Vec3> = (0..4).map(|i| cloth.positions[i]).collect();
    for _ in 0..120 {
        cloth.step_standalone(1.0 / 60.0, Vec3::new(0.0, -9.81, 0.0), 10);
    }
    for (i, pin) in pins.iter().enumerate() {
        assert_eq!(cloth.positions[i], *pin, "pin {i} moved");
    }
    assert!(cloth.velocities().iter().all(|v| v.is_finite()));
}
