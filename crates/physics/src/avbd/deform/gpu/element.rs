//! Element region staging: element records and the per-vertex CSR ranges the
//! kernel reads from `row_start`/`row_count` (#350 M1).

use super::super::element::Element;
use super::AvbdEngine;
use crate::gpu::GpuElement;

/// Vertex slots in one packed element record.
const ELEMENT_VERTEX_SLOTS: usize = ornis_gpu_avbd::SCENE_ELEMENT_VERTEX_SLOTS as usize;
/// Payload words in one packed element record.
const ELEMENT_PAYLOAD_WORDS: usize = ornis_gpu_avbd::SCENE_ELEMENT_PAYLOAD_WORDS as usize;
/// Dual slots per multiplier block in one packed element record.
const ELEMENT_DUAL_SLOTS: usize = ornis_gpu_avbd::SCENE_ELEMENT_DUAL_SLOTS as usize;
/// Vertices of a distance (edge) element.
const EDGE_VERTS: u32 = 2;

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
                let Element::Edge(edge) = element else {
                    debug_assert!(false, "unported element kind reached the scene packing");
                    continue;
                };
                let mut vertices = [0u32; ELEMENT_VERTEX_SLOTS];
                vertices[0] = rigid + base[body_index] + edge.v[0];
                vertices[1] = rigid + base[body_index] + edge.v[1];
                let mut payload = [0.0f32; ELEMENT_PAYLOAD_WORDS];
                payload[ornis_gpu_avbd::ELEMENT_EDGE_REST as usize] = edge.rest_length;
                payload[ornis_gpu_avbd::ELEMENT_EDGE_STIFFNESS as usize] = edge.stiffness;
                payload[ornis_gpu_avbd::ELEMENT_EDGE_DAMPING as usize] = 0.0;
                // M1 rows are primal-only: the reserved multiplier slots stay
                // zero and the penalty slot carries the material stiffness.
                let lam = [0.0f32; ELEMENT_DUAL_SLOTS];
                let mut pen = [0.0f32; ELEMENT_DUAL_SLOTS];
                pen[0] = edge.stiffness;
                elements.push(GpuElement {
                    kind: ornis_gpu_avbd::ELEMENT_KIND_EDGE,
                    vertices,
                    vertex_count: EDGE_VERTS,
                    payload,
                    lam,
                    pen,
                });
            }
        }
        elements
    }
}
