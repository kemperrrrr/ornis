//! Element region of the packed AVBD scene (#350).
//!
//! Elements are the scene tail:
//! `[..][joint incidence][elements][element incidence]`. Each record is
//! `[kind, v0..v3, vertex_count, extra_start, extra_count, payload[16],
//! lam[4], pen[4]]`; a vertex reads its records through the CSR range the
//! system record carries in `row_start`/`row_count`.

use super::GpuContactScene;
use super::GpuContactSceneError;
use super::f32_index;

/// Words per packed element record (`ornis_gpu_avbd::SCENE_ELEMENT_WORDS`).
pub(crate) const ELEMENT_WORDS: usize = ornis_gpu_avbd::SCENE_ELEMENT_WORDS as usize;
/// Offset of the element kind in an element record.
pub(crate) const ELEMENT_KIND: usize = ornis_gpu_avbd::SCENE_ELEMENT_KIND as usize;
/// Offset of the first vertex slot in an element record.
pub(crate) const ELEMENT_V0: usize = ornis_gpu_avbd::SCENE_ELEMENT_V0 as usize;
/// Offset of the vertex count in an element record.
pub(crate) const ELEMENT_VERTEX_COUNT: usize = ornis_gpu_avbd::SCENE_ELEMENT_VERTEX_COUNT as usize;
/// Payload words in an element record.
pub(crate) const ELEMENT_PAYLOAD_WORDS: usize =
    ornis_gpu_avbd::SCENE_ELEMENT_PAYLOAD_WORDS as usize;
/// Dual slots per multiplier or penalty block in an element record.
pub(crate) const ELEMENT_DUAL_SLOTS: usize = ornis_gpu_avbd::SCENE_ELEMENT_DUAL_SLOTS as usize;
/// Fewest vertices an element may reference.
const ELEMENT_MIN_VERTS: u32 = 2;
/// Most vertices an element may reference.
const ELEMENT_MAX_VERTS: u32 = ornis_gpu_avbd::SCENE_ELEMENT_MAX_VERTICES;

/// One elastic element ready for the kernel's element region (#350).
///
/// The payload is per-kind (`16` words): membrane `Dm^-1`, rest area, `mu`,
/// `lambda`; bending rest angle and stiffness; tet `Dm^-1`, rest volume, `mu`,
/// `lambda`; edge rest length and stiffness (see `ornis_gpu_avbd`'s
/// `ELEMENT_*` payload offsets).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GpuElement {
    /// Element kind (`ornis_gpu_avbd::ELEMENT_KIND_*`).
    pub kind: u32,
    /// Vertex indices; only `vertex_count` entries are meaningful.
    pub vertices: [u32; 4],
    /// Vertices referenced by this element (2..4).
    pub vertex_count: u32,
    /// Per-kind rest data and material parameters.
    pub payload: [f32; 16],
    /// ALM multipliers, one per row slot.
    pub lam: [f32; 4],
    /// Penalty stiffness, one per row slot.
    pub pen: [f32; 4],
}

impl GpuContactScene {
    /// Append element records and the vertex→element incidence list.
    ///
    /// Must run after the joint incidence list (and the weighted contact side
    /// list, when one is attached) is in place: the element region is the
    /// scene tail: `[..][joint incidence][sides][elements][element
    /// incidence]`. Returns `(start, count)` per vertex, the range the kernel
    /// reads from each system record's `row_start`/`row_count` words; rigid
    /// vertices have empty ranges.
    ///
    /// # Errors
    /// Returns [`GpuContactSceneError::MalformedElementRegion`] when the
    /// element region does not start at the current scene end,
    /// [`GpuContactSceneError::ElementVertexCount`] for a record outside
    /// `2..=4` vertices or with duplicate/out-of-roster vertices, and
    /// [`GpuContactSceneError::IndexNotExact`] for an index that cannot cross
    /// the `f32` ABI.
    pub fn attach_elements(
        &mut self,
        bodies: usize,
        elements: &[GpuElement],
    ) -> Result<Vec<(u32, u32)>, GpuContactSceneError> {
        if self.words.len() != self.elements_off {
            return Err(GpuContactSceneError::MalformedElementRegion {
                elements_off: self.elements_off,
                words: self.words.len(),
            });
        }
        for (index, element) in elements.iter().enumerate() {
            if !(ELEMENT_MIN_VERTS..=ELEMENT_MAX_VERTS).contains(&element.vertex_count) {
                return Err(GpuContactSceneError::ElementVertexCount {
                    element: index,
                    vertex_count: element.vertex_count,
                });
            }
            for slot in 0..element.vertex_count as usize {
                let vertex = element.vertices[slot];
                if vertex as usize >= bodies || element.vertices[..slot].contains(&vertex) {
                    return Err(GpuContactSceneError::ElementVertex {
                        element: index,
                        vertex,
                        bodies,
                    });
                }
                f32_index(vertex as usize, "element.vertex")?;
            }
            let base = self.elements_off + index * ELEMENT_WORDS;
            self.words.resize(base + ELEMENT_WORDS, 0.0);
            // Header: four vertex slots (two are meaningful for an edge) and
            // the variadic extra-vertex list, empty until a kind needs it.
            self.words[base + ornis_gpu_avbd::SCENE_ELEMENT_KIND as usize] = element.kind as f32;
            for slot in 0..ELEMENT_VERTEX_SLOTS {
                self.words[base + ELEMENT_V0 + slot] = element.vertices[slot] as f32;
            }
            self.words[base + ELEMENT_VERTEX_COUNT] = element.vertex_count as f32;
            for slot in 0..ELEMENT_PAYLOAD_WORDS {
                self.words[base + ornis_gpu_avbd::SCENE_ELEMENT_PAYLOAD as usize + slot] =
                    element.payload[slot];
            }
            for slot in 0..ELEMENT_DUAL_SLOTS {
                self.words[base + ornis_gpu_avbd::SCENE_ELEMENT_LAM as usize + slot] =
                    element.lam[slot];
                self.words[base + ornis_gpu_avbd::SCENE_ELEMENT_PEN as usize + slot] =
                    element.pen[slot];
            }
        }
        self.elements = elements.len();
        self.element_incidence_off = self.words.len();
        let mut incidences = Vec::new();
        for (index, element) in elements.iter().enumerate() {
            for slot in 0..element.vertex_count as usize {
                incidences.push((element.vertices[slot], index as u32));
            }
        }
        let (order, ranges) =
            ornis_wgpu_backend::payload_adjacency(bodies, &incidences)?.into_parts();
        self.element_incidence = order.len();
        for index in order {
            self.words
                .push(f32_index(index as usize, "element incidence")?);
        }
        Ok(ranges
            .into_iter()
            .map(|range| (range.start, range.count))
            .collect())
    }
}

/// Vertex slots in an element record.
const ELEMENT_VERTEX_SLOTS: usize = ornis_gpu_avbd::SCENE_ELEMENT_VERTEX_SLOTS as usize;

#[cfg(test)]
mod tests {
    use super::*;

    fn edge(a: u32, b: u32) -> GpuElement {
        let mut vertices = [0u32; ELEMENT_VERTEX_SLOTS];
        vertices[0] = a;
        vertices[1] = b;
        let mut payload = [0.0f32; ELEMENT_PAYLOAD_WORDS];
        payload[ornis_gpu_avbd::ELEMENT_EDGE_REST as usize] = 0.25;
        payload[ornis_gpu_avbd::ELEMENT_EDGE_STIFFNESS as usize] = 100.0;
        let mut lam = [0.0f32; ELEMENT_DUAL_SLOTS];
        lam[0] = -1.5;
        let mut pen = [0.0f32; ELEMENT_DUAL_SLOTS];
        pen[0] = 100.0;
        GpuElement {
            kind: ornis_gpu_avbd::ELEMENT_KIND_EDGE,
            vertices,
            vertex_count: 2,
            payload,
            lam,
            pen,
        }
    }

    #[test]
    fn element_region_packs_header_payload_and_duals_at_the_abi_offsets() {
        let mut scene = GpuContactScene::pack(&[], &[]).expect("empty scene");
        let ranges = scene
            .attach_elements(3, &[edge(0, 1), edge(1, 2)])
            .expect("element region");
        assert_eq!(scene.elements, 2);
        assert_eq!(scene.elements_off, 0);
        assert_eq!(scene.element_incidence, 4);
        // Vertex 1 is incident to both elements, in ascending element order.
        assert_eq!(ranges, [(0, 1), (1, 2), (3, 1)]);
        assert_eq!(
            &scene.words[scene.element_incidence_off..],
            &[0.0, 0.0, 1.0, 1.0],
            "incidence is grouped by vertex, ascending element"
        );
        let base = 0;
        assert_eq!(
            scene.words[base + ELEMENT_KIND],
            ornis_gpu_avbd::ELEMENT_KIND_EDGE as f32
        );
        assert_eq!(scene.words[base + ELEMENT_V0], 0.0);
        assert_eq!(scene.words[base + ELEMENT_V0 + 1], 1.0);
        assert_eq!(scene.words[base + ELEMENT_VERTEX_COUNT], 2.0);
        assert_eq!(
            scene.words[base
                + ornis_gpu_avbd::SCENE_ELEMENT_PAYLOAD as usize
                + ornis_gpu_avbd::ELEMENT_EDGE_REST as usize],
            0.25
        );
        assert_eq!(
            scene.words[base + ornis_gpu_avbd::SCENE_ELEMENT_LAM as usize],
            -1.5
        );
        assert_eq!(
            scene.words[base + ornis_gpu_avbd::SCENE_ELEMENT_PEN as usize],
            100.0
        );
        // The second record starts exactly one record later.
        let second = ELEMENT_WORDS;
        assert_eq!(scene.words[second + ELEMENT_V0], 1.0);
        assert_eq!(scene.words[second + ELEMENT_V0 + 1], 2.0);
    }

    #[test]
    fn element_region_rejects_bad_vertices_and_short_records() {
        let mut scene = GpuContactScene::pack(&[], &[]).expect("empty scene");
        assert!(matches!(
            scene.attach_elements(2, &[edge(0, 2)]),
            Err(GpuContactSceneError::ElementVertex { .. })
        ));
        let mut duplicate = edge(0, 1);
        duplicate.vertices[1] = 0;
        let mut scene = GpuContactScene::pack(&[], &[]).expect("empty scene");
        assert!(matches!(
            scene.attach_elements(2, &[duplicate]),
            Err(GpuContactSceneError::ElementVertex { .. })
        ));
        let mut short = edge(0, 1);
        short.vertex_count = 1;
        let mut scene = GpuContactScene::pack(&[], &[]).expect("empty scene");
        assert!(matches!(
            scene.attach_elements(2, &[short]),
            Err(GpuContactSceneError::ElementVertexCount { .. })
        ));
    }
}
