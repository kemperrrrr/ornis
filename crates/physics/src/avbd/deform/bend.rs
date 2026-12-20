//! Dihedral-angle bending hinge over an interior edge.

use glam::Vec3;

use super::{AXES, DEGENERATE, HALF, TET_VERTS};

/// Bending hinge over an interior edge.
#[derive(Clone, Debug)]
pub(super) struct Bend {
    /// `[edge_a, edge_b, opposite_a, opposite_b]`.
    pub(super) v: [u32; TET_VERTS],
    /// Rest dihedral angle (rad), captured at build.
    pub(super) rest_angle: f32,
    /// Angular stiffness (N m/rad).
    pub(super) stiffness: f32,
}

impl Bend {
    /// Dihedral angle and its per-vertex gradient at positions `x`.
    fn state(&self, x: &[Vec3]) -> (f32, [Vec3; TET_VERTS]) {
        let p = [
            x[self.v[0] as usize],
            x[self.v[1] as usize],
            x[self.v[2] as usize],
            x[self.v[3] as usize],
        ];
        dihedral(p[0], p[1], p[2], p[3])
    }

    /// Element energy at positions `x`.
    pub(super) fn energy(&self, x: &[Vec3]) -> f32 {
        let err = self.state(x).0 - self.rest_angle;
        HALF * self.stiffness * err * err
    }

    /// Gradient and Gauss-Newton block of local vertex `local`.
    pub(super) fn vertex_terms(&self, x: &[Vec3], local: usize) -> ([[f32; AXES]; AXES], Vec3) {
        let (theta, angle_grad) = self.state(x);
        let err = theta - self.rest_angle;
        let g = angle_grad[local];
        let mut hess = [[0.0f32; AXES]; AXES];
        for (i, row) in hess.iter_mut().enumerate() {
            for (j, slot) in row.iter_mut().enumerate() {
                *slot = self.stiffness * g[i] * g[j];
            }
        }
        (hess, g * (self.stiffness * err))
    }
}

/// Hinge derivative bundle for one vertex and one direction: the position
/// derivatives of the shared edge `e`, the opposite vectors `a`/`b` and the
/// normalized edge direction `eh`.
fn hinge_derivative(vertex: usize, dp: Vec3, eh: Vec3, len: f32) -> (Vec3, Vec3, Vec3, Vec3) {
    let radial = dp - eh * eh.dot(dp);
    if vertex == 0 {
        (-dp, -dp, -dp, -radial / len)
    } else if vertex == 1 {
        (dp, Vec3::ZERO, Vec3::ZERO, radial / len)
    } else if vertex == 2 {
        (Vec3::ZERO, dp, Vec3::ZERO, Vec3::ZERO)
    } else {
        (Vec3::ZERO, Vec3::ZERO, dp, Vec3::ZERO)
    }
}

/// Dihedral angle across the edge `(p0, p1)` between the triangles
/// `(p0, p1, p2)` and `(p0, p1, p3)`, plus its analytic gradient per vertex.
///
/// `theta = atan2(S, C)` with `C = na . nb` and `S = (na x nb) . e_hat` over
/// the unnormalized face normals `na = e x (p2-p0)`, `nb = e x (p3-p0)`, so
/// the length factors cancel in the atan2 and no normalization of the
/// normals is needed. The quotient rule gives
/// `d theta = (C dS - S dC) / (S^2 + C^2)`; `dS`/`dC` follow from the
/// cross-product Jacobians of `na`/`nb` and the normalized edge direction.
pub(super) fn dihedral(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3) -> (f32, [Vec3; TET_VERTS]) {
    let e = p1 - p0;
    let a = p2 - p0;
    let b = p3 - p0;
    let len = e.length();
    let mut grad = [Vec3::ZERO; TET_VERTS];
    if len <= DEGENERATE {
        return (0.0, grad);
    }
    let eh = e / len;
    let na = e.cross(a);
    let nb = e.cross(b);
    let s = na.cross(nb).dot(eh);
    let c = na.dot(nb);
    let denom = s * s + c * c;
    let theta = s.atan2(c);
    if denom <= DEGENERATE {
        return (theta, grad);
    }
    for (vertex, slot) in grad.iter_mut().enumerate() {
        let mut g = Vec3::ZERO;
        for k in 0..AXES {
            let mut dp = Vec3::ZERO;
            dp[k] = 1.0;
            let (de, da, db, deh) = hinge_derivative(vertex, dp, eh, len);
            let dna = de.cross(a) + e.cross(da);
            let dnb = de.cross(b) + e.cross(db);
            let ds = (dna.cross(nb) + na.cross(dnb)).dot(eh) + na.cross(nb).dot(deh);
            let dc = dna.dot(nb) + na.dot(dnb);
            g[k] = (c * ds - s * dc) / denom;
        }
        *slot = g;
    }
    (theta, grad)
}
