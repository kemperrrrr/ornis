//! Distance (edge) element: a two-vertex row with a rest length.
//!
//! The row is `C = |x1 - x0| - rest`, solved as a primal penalty row with
//! fixed stiffness `stiffness` (no ALM state in M1: #348's elements carry no
//! duals, and a fixed-penalty multiplier update measured unstable on an
//! underdamped chain). The packed device record still reserves its
//! `lam`/`pen` slots; `pen` carries the stiffness.
//!
//! The gradient and Gauss-Newton Hessian block come from the shared
//! [`ornis_gpu_avbd::edge_vertex_terms`], the exact function the device kernel
//! calls, so the CPU sweep and the GPU cannot drift.

use glam::Vec3;

use super::{AXES, HALF};

/// Distance element: two particle indices, a rest length and a penalty
/// stiffness.
#[derive(Clone, Debug)]
pub(super) struct Edge {
    /// Particle indices.
    pub(super) v: [u32; 2],
    /// Rest length (m).
    pub(super) rest_length: f32,
    /// Penalty stiffness (N/m), also the Hessian scale.
    pub(super) stiffness: f32,
}

impl Edge {
    /// Current row violation `|x1 - x0| - rest` at positions `x`.
    pub(super) fn violation(&self, x: &[Vec3]) -> f32 {
        let d = x[self.v[1] as usize] - x[self.v[0] as usize];
        d.length() - self.rest_length
    }

    /// Elastic energy `½ k C²` at positions `x`.
    pub(super) fn energy(&self, x: &[Vec3]) -> f32 {
        let c = self.violation(x);
        HALF * self.stiffness * c * c
    }

    /// Gradient and PSD Hessian block of local vertex `local`.
    pub(super) fn vertex_terms(&self, x: &[Vec3], local: usize) -> ([[f32; AXES]; AXES], Vec3) {
        let p0 = x[self.v[0] as usize];
        let p1 = x[self.v[1] as usize];
        let mut grad = [0.0f32; AXES];
        let mut hess = [[0.0f32; AXES]; AXES];
        ornis_gpu_avbd::edge_vertex_terms(
            ornis_gpu_avbd::EdgeVertex {
                x0: p0.to_array(),
                x1: p1.to_array(),
                rest_length: self.rest_length,
                pen: self.stiffness,
                // No ALM state on M1 elements: the reserved record slot stays
                // zero and the row is the pure penalty force.
                lambda: 0.0,
                local: local as u32,
            },
            &mut grad,
            &mut hess,
        );
        (hess, Vec3::from_array(grad))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Edge over `x` whose rest length equals the current length, so the exact
    /// Hessian equals the GN one.
    fn edge_at(x: &[Vec3; 2]) -> Edge {
        Edge {
            v: [0, 1],
            rest_length: (x[1] - x[0]).length(),
            stiffness: 3.5,
        }
    }

    #[test]
    fn gradient_matches_finite_difference_of_the_energy() {
        let x = [Vec3::new(0.1, -0.2, 0.3), Vec3::new(1.4, 0.5, -0.1)];
        let edge = edge_at(&x);
        let energy = |p: &[Vec3; 2]| {
            let c = (p[1] - p[0]).length() - edge.rest_length;
            HALF * edge.stiffness * c * c
        };
        let eps = 1e-3f32;
        for local in 0..2usize {
            let (_, grad) = edge.vertex_terms(&x, local);
            for axis in 0..AXES {
                let mut plus = x;
                plus[local][axis] += eps;
                let mut minus = x;
                minus[local][axis] -= eps;
                let fd = (energy(&plus) - energy(&minus)) / (2.0 * eps);
                assert!(
                    (grad[axis] - fd).abs() < 1e-2,
                    "local {local} axis {axis}: analytic {} vs fd {fd}",
                    grad[axis]
                );
            }
        }
    }

    #[test]
    fn hessian_matches_finite_difference_of_the_gradient_at_zero_stretch() {
        let x = [Vec3::new(0.1, -0.2, 0.3), Vec3::new(1.4, 0.5, -0.1)];
        let edge = edge_at(&x);
        let eps = 1e-3f32;
        for local in 0..2usize {
            let (hess, _) = edge.vertex_terms(&x, local);
            for axis in 0..AXES {
                let mut plus = x;
                plus[local][axis] += eps;
                let mut minus = x;
                minus[local][axis] -= eps;
                let (_, gp) = edge.vertex_terms(&plus, local);
                let (_, gm) = edge.vertex_terms(&minus, local);
                for other in 0..AXES {
                    let fd = (gp[other] - gm[other]) / (2.0 * eps);
                    let scale = hess[axis][other].abs().max(1.0);
                    assert!(
                        (hess[axis][other] - fd).abs() < 5e-2 * scale,
                        "local {local} hess[{axis}][{other}]: analytic {} vs fd {fd}",
                        hess[axis][other]
                    );
                }
            }
        }
    }

    #[test]
    fn energy_is_zero_at_rest_and_positive_when_stretched() {
        let edge = Edge {
            v: [0, 1],
            rest_length: 1.0,
            stiffness: 2.0,
        };
        let rest = [Vec3::ZERO, Vec3::X];
        assert!(edge.energy(&rest).abs() < 1e-6);
        let stretched = [Vec3::ZERO, Vec3::X * 1.5];
        assert!((edge.energy(&stretched) - 0.25).abs() < 1e-6);
    }
}
