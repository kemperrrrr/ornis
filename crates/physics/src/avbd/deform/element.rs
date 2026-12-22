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
/// The variant order is the packed device ABI: membrane, bending, tet, edge.
/// A layout test pins membrane `0`, bending `1`, tet `2` and edge `3`
/// (`ornis_gpu_avbd::ELEMENT_KIND_*`); all four kinds are staged and solved on
/// the device since M3. Do not reorder.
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

    /// Packed-ABI kind code of this element
    /// (`ornis_gpu_avbd::ELEMENT_KIND_*`).
    ///
    /// Only the device projection reads it, so it follows the `gpu` feature.
    #[cfg(feature = "gpu")]
    // qual:allow(dry, boilerplate) reason: "the variant-to-ABI-code map is the packed ABI definition itself; a lookup table would restate the enum order this match pins"
    pub(super) fn kind(&self) -> u32 {
        match self {
            Element::Membrane(_) => ornis_gpu_avbd::ELEMENT_KIND_MEMBRANE,
            Element::Bend(_) => ornis_gpu_avbd::ELEMENT_KIND_BEND,
            Element::Tet(_) => ornis_gpu_avbd::ELEMENT_KIND_TET,
            Element::Edge(_) => ornis_gpu_avbd::ELEMENT_KIND_EDGE,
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

/// Gradient and Hessian block of one vertex through the shared element seam.
///
/// Builds the packed-ABI view from the body-local element fields and calls
/// [`ornis_gpu_avbd::element_vertex`], the function the device kernel runs:
/// the CPU sweep and the shader share one implementation of every element's
/// math.
// qual:allow(srp, max_parameters=7) reason: "one adapter from body-local element fields to the packed ABI view; splitting it would hand out half a block"
// qual:allow(iosp) reason: "the adapter gathers the element's positions and issues the one shared call -- that sequence is its whole job"
pub(super) fn shared_vertex_terms(
    vertices: &[u32],
    x: &[Vec3],
    kind: u32,
    payload: &[f32; ornis_gpu_avbd::ELEMENT_PAYLOAD_WORDS],
    local: usize,
    lambda: f32,
    pen: f32,
) -> ([[f32; AXES]; AXES], Vec3) {
    let mut positions = [[0.0f32; AXES]; ornis_gpu_avbd::MAX_ELEMENT_VERTICES];
    for (slot, &index) in vertices.iter().enumerate() {
        positions[slot] = x[index as usize].to_array();
    }
    let mut grad = [0.0f32; AXES];
    let mut hess = [[0.0f32; AXES]; AXES];
    ornis_gpu_avbd::element_vertex(
        kind as f32,
        local as u32,
        &positions,
        payload,
        lambda,
        pen,
        &mut grad,
        &mut hess,
    );
    (hess, Vec3::from_array(grad))
}
