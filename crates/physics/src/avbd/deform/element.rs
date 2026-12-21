//! Elastic element dispatch for deformable bodies.

use std::collections::BTreeMap;

use glam::Vec3;

use super::AXES;
use super::TRI_VERTS;
use super::bend::Bend;
use super::edge::Edge;
use super::membrane::Membrane;
use super::tet::Tet;

/// Elastic element of a [`DeformableBody`](super::DeformableBody).
///
/// The variant order is the intended packed device ABI: membrane, bending,
/// tet, edge. Only the ported edge is pinned by a test today
/// (`ornis_gpu_avbd::ELEMENT_KIND_EDGE = 3`); unported kinds get their code
/// and layout test with their milestone. Do not reorder.
#[derive(Clone, Debug)]
pub(super) enum Element {
    /// StVK cloth membrane triangle.
    Membrane(Membrane),
    /// Dihedral-angle bending hinge over an interior edge.
    Bend(Bend),
    /// Neo-Hookean tetrahedron.
    Tet(Tet),
    /// Distance (edge) row between two particles.
    Edge(Edge),
}

impl Element {
    /// Particle indices this element references (distinct by construction).
    pub(super) fn vertices(&self) -> &[u32] {
        match self {
            Element::Membrane(e) => &e.v,
            Element::Bend(e) => &e.v,
            Element::Tet(e) => &e.v,
            Element::Edge(e) => &e.v,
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
            Element::Edge(e) => e.energy(x),
        }
    }

    /// Gradient and PSD Hessian block for local vertex `local`.
    pub(super) fn vertex_terms(&self, x: &[Vec3], local: usize) -> ([[f32; AXES]; AXES], Vec3) {
        match self {
            Element::Membrane(e) => e.vertex_terms(x, local),
            Element::Bend(e) => e.vertex_terms(x, local),
            Element::Tet(e) => e.vertex_terms(x, local),
            Element::Edge(e) => e.vertex_terms(x, local),
        }
    }
}

/// Boundary triangles of a tet mesh (faces owned by exactly one tet), in
/// deterministic sorted-key order. Empty for cloth-only element lists.
pub(super) fn boundary_faces(elements: &[Element]) -> Vec<[u32; TRI_VERTS]> {
    let mut map: BTreeMap<[u32; TRI_VERTS], (usize, [u32; TRI_VERTS])> = BTreeMap::new();
    for element in elements {
        let Element::Tet(tet) = element else {
            continue;
        };
        let v = tet.v;
        for face in [
            [v[0], v[1], v[2]],
            [v[0], v[1], v[3]],
            [v[0], v[2], v[3]],
            [v[1], v[2], v[3]],
        ] {
            let mut key = face;
            key.sort_unstable();
            let entry = map.entry(key).or_insert((0, face));
            entry.0 += 1;
        }
    }
    map.into_values()
        .filter(|(count, _)| *count == 1)
        .map(|(_, face)| face)
        .collect()
}
