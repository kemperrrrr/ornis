//! Elastic element dispatch for deformable bodies.

use glam::Vec3;

use super::AXES;
use super::bend::Bend;
use super::membrane::Membrane;
use super::tet::Tet;

/// Elastic element of a [`DeformableBody`](super::DeformableBody).
#[derive(Clone, Debug)]
pub(super) enum Element {
    /// StVK cloth membrane triangle.
    Membrane(Membrane),
    /// Dihedral-angle bending hinge over an interior edge.
    Bend(Bend),
    /// Neo-Hookean tetrahedron.
    Tet(Tet),
}

impl Element {
    /// Particle indices this element references (distinct by construction).
    pub(super) fn vertices(&self) -> &[u32] {
        match self {
            Element::Membrane(e) => &e.v,
            Element::Bend(e) => &e.v,
            Element::Tet(e) => &e.v,
        }
    }

    /// Local slot of particle `v` (`0` defensively when absent).
    pub(super) fn local_index(&self, v: usize) -> usize {
        self.vertices()
            .iter()
            .position(|&x| x as usize == v)
            .unwrap_or(0)
    }

    /// Element energy at positions `x`.
    pub(super) fn energy(&self, x: &[Vec3]) -> f32 {
        match self {
            Element::Membrane(e) => e.energy(x),
            Element::Bend(e) => e.energy(x),
            Element::Tet(e) => e.energy(x),
        }
    }

    /// Gradient and PSD Hessian block for local vertex `local`.
    pub(super) fn vertex_terms(&self, x: &[Vec3], local: usize) -> ([[f32; AXES]; AXES], Vec3) {
        match self {
            Element::Membrane(e) => e.vertex_terms(x, local),
            Element::Bend(e) => e.vertex_terms(x, local),
            Element::Tet(e) => e.vertex_terms(x, local),
        }
    }
}
