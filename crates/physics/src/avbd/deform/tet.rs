//! Neo-Hookean tetrahedron.
//!
//! The gradient and PSD Hessian block come from the shared
//! [`ornis_gpu_avbd::element_vertex`] (tet kind) -- the exact function the
//! device kernel calls -- so the CPU sweep cannot drift from the shader. The
//! energy uses the shared Neo-Hookean energy with the same `J_MIN` clamp.

use glam::Vec3;

use super::AXES;
use super::TET_VERTS;
use super::element::shared_vertex_terms;

/// Neo-Hookean tetrahedron: rest inverse 3x3 frame, rest volume and Lamé
/// parameters.
#[derive(Clone, Debug)]
pub(super) struct Tet {
    /// Particle indices.
    pub(super) v: [u32; TET_VERTS],
    /// Inverse of the rest edge matrix (columns `x1-x0`, `x2-x0`, `x3-x0`).
    pub(super) dm_inv: [[f32; AXES]; AXES],
    /// Rest volume (m^3).
    pub(super) rest_volume: f32,
    /// Shear modulus.
    pub(super) mu: f32,
    /// First Lamé parameter.
    pub(super) lambda: f32,
}

impl Tet {
    /// Payload words of this element in the packed element ABI.
    ///
    /// The one definition of the tet payload layout: the CPU block, the device
    /// staging and the readback validation all read it.
    pub(super) fn payload(&self) -> [f32; ornis_gpu_avbd::ELEMENT_PAYLOAD_WORDS] {
        use ornis_gpu_avbd as abi;
        let mut payload = [0.0f32; abi::ELEMENT_PAYLOAD_WORDS];
        for (slot, value) in [
            self.dm_inv[0][0],
            self.dm_inv[0][1],
            self.dm_inv[0][2],
            self.dm_inv[1][0],
            self.dm_inv[1][1],
            self.dm_inv[1][2],
            self.dm_inv[2][0],
            self.dm_inv[2][1],
            self.dm_inv[2][2],
        ]
        .into_iter()
        .enumerate()
        {
            payload[abi::ELEMENT_TET_DM_INV as usize + slot] = value;
        }
        payload[abi::ELEMENT_TET_REST_VOLUME as usize] = self.rest_volume;
        payload[abi::ELEMENT_TET_MU as usize] = self.mu;
        payload[abi::ELEMENT_TET_LAMBDA as usize] = self.lambda;
        // Body mass-proportional damping is staged once per particle in the
        // system record (`pad[1]`, #628), so the per-element slot stays zero
        // (an element vertex would otherwise count it once per incident tet).
        payload[abi::ELEMENT_TET_DAMPING as usize] = 0.0;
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
        ornis_gpu_avbd::tet_energy(
            &p.map(|p| p.to_array()),
            self.dm_inv,
            self.rest_volume,
            self.mu,
            self.lambda,
        )
    }

    /// Gradient and PSD Hessian block of local vertex `local`.
    pub(super) fn vertex_terms(&self, x: &[Vec3], local: usize) -> ([[f32; AXES]; AXES], Vec3) {
        shared_vertex_terms(
            &self.v,
            x,
            ornis_gpu_avbd::ELEMENT_KIND_TET,
            &self.payload(),
            local,
            0.0,
            0.0,
        )
    }
}
