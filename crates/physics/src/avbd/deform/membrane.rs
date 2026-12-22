//! StVK cloth membrane triangle.
//!
//! The gradient and PSD Hessian block come from the shared
//! [`ornis_gpu_avbd::element_vertex`] (membrane kind) -- the exact function the
//! device kernel calls -- so the CPU sweep cannot drift from the shader. The
//! energy uses the same shared strain helpers.

use glam::Vec3;

use super::AXES;
use super::TRI_VERTS;
use super::element::shared_vertex_terms;

/// StVK membrane triangle: rest inverse 2x2 frame, rest area and Lamé
/// parameters (surface units).
#[derive(Clone, Debug)]
pub(super) struct Membrane {
    /// Particle indices.
    pub(super) v: [u32; TRI_VERTS],
    /// Inverse of the 2x2 rest edge matrix (columns `x1-x0`, `x2-x0` in the
    /// triangle's rest plane).
    pub(super) dm_inv: [[f32; 2]; 2],
    /// Rest area (m^2).
    pub(super) rest_area: f32,
    /// Shear modulus (N/m for a surface).
    pub(super) mu: f32,
    /// First Lamé parameter (N/m).
    pub(super) lambda: f32,
}

impl Membrane {
    /// Payload words of this element in the packed element ABI.
    fn payload(&self) -> [f32; ornis_gpu_avbd::ELEMENT_PAYLOAD_WORDS] {
        use ornis_gpu_avbd as abi;
        let mut payload = [0.0f32; abi::ELEMENT_PAYLOAD_WORDS];
        for (slot, value) in [
            self.dm_inv[0][0],
            self.dm_inv[0][1],
            self.dm_inv[1][0],
            self.dm_inv[1][1],
        ]
        .into_iter()
        .enumerate()
        {
            payload[abi::ELEMENT_MEMBRANE_DM_INV as usize + slot] = value;
        }
        payload[abi::ELEMENT_MEMBRANE_REST_AREA as usize] = self.rest_area;
        payload[abi::ELEMENT_MEMBRANE_MU as usize] = self.mu;
        payload[abi::ELEMENT_MEMBRANE_LAMBDA as usize] = self.lambda;
        payload
    }

    /// Element energy at positions `x`.
    pub(super) fn energy(&self, x: &[Vec3]) -> f32 {
        let p = [
            x[self.v[0] as usize],
            x[self.v[1] as usize],
            x[self.v[2] as usize],
            Vec3::ZERO,
        ];
        ornis_gpu_avbd::membrane_energy(
            &p.map(|p| p.to_array()),
            &self.dm_inv,
            self.rest_area,
            self.mu,
            self.lambda,
        )
    }

    /// Gradient and PSD Hessian block of local vertex `local`.
    pub(super) fn vertex_terms(&self, x: &[Vec3], local: usize) -> ([[f32; AXES]; AXES], Vec3) {
        shared_vertex_terms(
            &self.v,
            x,
            ornis_gpu_avbd::ELEMENT_KIND_MEMBRANE,
            &self.payload(),
            local,
            0.0,
            0.0,
        )
    }
}
