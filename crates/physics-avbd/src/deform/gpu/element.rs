//! Element region staging: element records and the per-vertex CSR ranges the
//! kernel reads from `row_start`/`row_count` (#350 M1-M3).

use super::super::element::Element;
use super::super::tet::Tet;
use super::AvbdEngine;
use ornis_physics_gpu_avbd::GpuElement;

/// Vertex slots in one packed element record.
const ELEMENT_VERTEX_SLOTS: usize = ornis_gpu_avbd::SCENE_ELEMENT_VERTEX_SLOTS as usize;
/// Payload words in one packed element record.
const ELEMENT_PAYLOAD_WORDS: usize = ornis_gpu_avbd::SCENE_ELEMENT_PAYLOAD_WORDS as usize;
/// Dual slots per multiplier block in one packed element record.
const ELEMENT_DUAL_SLOTS: usize = ornis_gpu_avbd::SCENE_ELEMENT_DUAL_SLOTS as usize;
/// Vertices of a distance (edge) element.
const EDGE_VERTS: u32 = 2;
/// Vertices of a membrane triangle.
const MEMBRANE_VERTS: u32 = 3;
/// Vertices of a bending hinge.
const BEND_VERTS: u32 = 4;
/// Vertices of a tetrahedron.
const TET_VERTS: u32 = 4;

impl AvbdEngine {
    /// Element CSR range `(start, count)` of every vertex in roster order.
    ///
    /// Rigid vertices have empty ranges. Particle ranges are the body-local
    /// `element_offsets` shifted by the element count of every earlier body, so
    /// they index the packed scene's vertex→element incidence list directly.
    pub(crate) fn gpu_element_ranges(&self) -> Vec<(u32, u32)> {
        let mut ranges = vec![(0u32, 0u32); self.gpu_vertex_count()];
        let mut base = 0u32;
        let mut vertex = self.bodies.len();
        for body in &self.deformables {
            // Builders finalize the CSR eagerly; a dirty body would mean the
            // element list changed after construction, which no API allows.
            debug_assert!(!body.topology_dirty, "element CSR is stale");
            for particle in 0..body.particle_count() {
                let start = body.element_offsets[particle];
                let count = body.element_offsets[particle + 1].saturating_sub(start);
                ranges[vertex] = (base + start, count);
                vertex += 1;
            }
            base += body.element_offsets.last().copied().unwrap_or(0);
        }
        ranges
    }

    /// Packed element records of the current registry, in body then element
    /// order. Only ported kinds are emitted (the projection refuses the rest).
    pub(crate) fn gpu_element_scene(&self) -> Vec<GpuElement> {
        let base = self.gpu_particle_base();
        let rigid = self.bodies.len() as u32;
        let mut elements = Vec::new();
        for (body_index, body) in self.deformables.iter().enumerate() {
            for element in &body.elements {
                let mut vertices = [0u32; ELEMENT_VERTEX_SLOTS];
                let mut payload = [0.0f32; ELEMENT_PAYLOAD_WORDS];
                // Element rows are primal-only through M3: no ALM multiplier
                // is staged. `pen` carries the scalar penalty of a
                // penalty-row kind (edge); energy kinds (membrane, bending,
                // tet) derive their block from the material payload instead.
                let lam = [0.0f32; ELEMENT_DUAL_SLOTS];
                let mut pen = [0.0f32; ELEMENT_DUAL_SLOTS];
                let (kind, vertex_count) = match element {
                    Element::Membrane(membrane) => {
                        stage_vertices(&mut vertices, &membrane.v, rigid, base[body_index]);
                        for (slot, value) in [
                            membrane.dm_inv[0][0],
                            membrane.dm_inv[0][1],
                            membrane.dm_inv[1][0],
                            membrane.dm_inv[1][1],
                        ]
                        .into_iter()
                        .enumerate()
                        {
                            payload[ornis_gpu_avbd::ELEMENT_MEMBRANE_DM_INV as usize + slot] =
                                value;
                        }
                        payload[ornis_gpu_avbd::ELEMENT_MEMBRANE_REST_AREA as usize] =
                            membrane.rest_area;
                        payload[ornis_gpu_avbd::ELEMENT_MEMBRANE_MU as usize] = membrane.mu;
                        payload[ornis_gpu_avbd::ELEMENT_MEMBRANE_LAMBDA as usize] = membrane.lambda;
                        // Body damping is per particle (`pad[1]` of the system
                        // record), never duplicated into each incident element.
                        payload[ornis_gpu_avbd::ELEMENT_MEMBRANE_DAMPING as usize] = 0.0;
                        (ornis_gpu_avbd::ELEMENT_KIND_MEMBRANE, MEMBRANE_VERTS)
                    }
                    Element::Bend(bend) => {
                        stage_vertices(&mut vertices, &bend.v, rigid, base[body_index]);
                        payload[ornis_gpu_avbd::ELEMENT_BEND_REST_ANGLE as usize] = bend.rest_angle;
                        payload[ornis_gpu_avbd::ELEMENT_BEND_STIFFNESS as usize] = bend.stiffness;
                        payload[ornis_gpu_avbd::ELEMENT_BEND_DAMPING as usize] = 0.0;
                        (ornis_gpu_avbd::ELEMENT_KIND_BEND, BEND_VERTS)
                    }
                    Element::Edge(edge) => {
                        stage_vertices(&mut vertices, &edge.v, rigid, base[body_index]);
                        payload[ornis_gpu_avbd::ELEMENT_EDGE_REST as usize] = edge.rest_length;
                        payload[ornis_gpu_avbd::ELEMENT_EDGE_STIFFNESS as usize] = edge.stiffness;
                        payload[ornis_gpu_avbd::ELEMENT_EDGE_DAMPING as usize] = 0.0;
                        pen[0] = edge.stiffness;
                        (ornis_gpu_avbd::ELEMENT_KIND_EDGE, EDGE_VERTS)
                    }
                    Element::Tet(tet) => {
                        pack_tet(tet, rigid, base[body_index], &mut vertices, &mut payload)
                    }
                };
                elements.push(GpuElement {
                    kind,
                    vertices,
                    vertex_count,
                    payload,
                    lam,
                    pen,
                });
            }
        }
        elements
    }
}

/// Pack one Neo-Hookean tet: roster vertices and the shared payload
/// (`Dm^-1`, rest volume, `mu`, `lambda`; the dual slots stay reserved).
fn pack_tet(
    tet: &Tet,
    rigid: u32,
    base: u32,
    vertices: &mut [u32; ELEMENT_VERTEX_SLOTS],
    payload: &mut [f32; ELEMENT_PAYLOAD_WORDS],
) -> (u32, u32) {
    stage_vertices(vertices, &tet.v, rigid, base);
    *payload = tet.payload();
    (ornis_gpu_avbd::ELEMENT_KIND_TET, TET_VERTS)
}

/// Write the roster indices of `vertices` into the record's vertex slots.
fn stage_vertices(
    vertices: &mut [u32; ELEMENT_VERTEX_SLOTS],
    local: &[u32],
    rigid: u32,
    base: u32,
) {
    for (slot, &v) in local.iter().enumerate() {
        vertices[slot] = rigid + base + v;
    }
}
