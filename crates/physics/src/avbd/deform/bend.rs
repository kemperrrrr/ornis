//! Dihedral-angle bending hinge over an interior edge.
//!
//! The angle, its analytic per-vertex gradient and the Gauss-Newton block come
//! from the shared [`ornis_gpu_avbd::element_vertex`]/[`ornis_gpu_avbd::dihedral`]
//! -- the exact functions the device kernel calls -- so the CPU sweep cannot
//! drift from the shader.

use glam::Vec3;

use super::AXES;
use super::TET_VERTS;
use super::element::shared_vertex_terms;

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
    /// Payload words of this element in the packed element ABI.
    fn payload(&self) -> [f32; ornis_gpu_avbd::ELEMENT_PAYLOAD_WORDS] {
        use ornis_gpu_avbd as abi;
        let mut payload = [0.0f32; abi::ELEMENT_PAYLOAD_WORDS];
        payload[abi::ELEMENT_BEND_REST_ANGLE as usize] = self.rest_angle;
        payload[abi::ELEMENT_BEND_STIFFNESS as usize] = self.stiffness;
        payload
    }

    /// Element energy at positions `x`.
    pub(super) fn energy(&self, x: &[Vec3]) -> f32 {
        let p = [
            x[self.v[0] as usize],
            x[self.v[1] as usize],
            x[self.v[2] as usize],
            x[self.v[3] as usize],
        ];
        ornis_gpu_avbd::bend_energy(&p.map(|p| p.to_array()), self.rest_angle, self.stiffness)
    }

    /// Gradient and Gauss-Newton block of local vertex `local`.
    pub(super) fn vertex_terms(&self, x: &[Vec3], local: usize) -> ([[f32; AXES]; AXES], Vec3) {
        shared_vertex_terms(
            &self.v,
            x,
            ornis_gpu_avbd::ELEMENT_KIND_BEND,
            &self.payload(),
            local,
            0.0,
            0.0,
        )
    }
}

/// Dihedral angle across the edge `(p0, p1)` between the triangles
/// `(p0, p1, p2)` and `(p0, p1, p3)`, plus its analytic gradient per vertex.
///
/// Thin `Vec3` wrapper over the shared [`ornis_gpu_avbd::dihedral`] the device
/// kernel runs.
pub(super) fn dihedral(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3) -> (f32, [Vec3; TET_VERTS]) {
    let x = [p0.to_array(), p1.to_array(), p2.to_array(), p3.to_array()];
    let mut grad = [[0.0f32; 3]; ornis_gpu_avbd::MAX_ELEMENT_VERTICES];
    let theta = ornis_gpu_avbd::dihedral(&x, &mut grad);
    (theta, grad.map(Vec3::from_array))
}
