//! Element-metadata validation of the device scene readback (#350).
//!
//! Split out of `scene.rs` for the SRP file-length budget: one transaction
//! checks that the packed element records the device hands back are exactly
//! the staged ones (kind, vertices, payload, reserved dual slots), plus the
//! particle-count helper the readback boundary uses.

use super::AvbdEngine;
use crate::avbd::deform::element::Element;

fn validate_element_header(
    index: usize,
    record: &[f32],
    kind: u32,
    vertex_count: u32,
) -> Result<(), String> {
    use ornis_gpu_avbd as abi;
    let word = |offset: u32| record[offset as usize];
    if word(abi::SCENE_ELEMENT_KIND) as u32 != kind
        || word(abi::SCENE_ELEMENT_VERTEX_COUNT) as u32 != vertex_count
    {
        return Err(format!(
            "device element kind/count mismatch at element {index}: kind {}, count {}",
            word(abi::SCENE_ELEMENT_KIND),
            word(abi::SCENE_ELEMENT_VERTEX_COUNT),
        ));
    }
    for slot in vertex_count..abi::SCENE_ELEMENT_VERTEX_SLOTS {
        if word(abi::SCENE_ELEMENT_V0 + slot) != 0.0 {
            return Err(format!(
                "device element vertex slot {slot} is set at element {index}"
            ));
        }
    }
    for offset in [
        abi::SCENE_ELEMENT_VERTEX_COUNT + 1,
        abi::SCENE_ELEMENT_VERTEX_COUNT + 2,
    ] {
        if word(offset) != 0.0 {
            return Err(format!(
                "device element header word {offset} is set at element {index}"
            ));
        }
    }
    Ok(())
}

/// Check the staged vertex slots against the registry element's local indices
/// shifted by `vertex_base` (rigid prefix + this body's particle base).
fn validate_element_vertices(
    index: usize,
    record: &[f32],
    vertices: &[u32],
    vertex_base: u32,
) -> Result<(), String> {
    use ornis_gpu_avbd as abi;
    for (slot, &v) in vertices.iter().enumerate() {
        let expected = (vertex_base + v) as f32;
        let actual = record[abi::SCENE_ELEMENT_V0 as usize + slot];
        if actual != expected {
            return Err(format!(
                "device element vertex mismatch at element {index} slot {slot}: {actual} != {expected}"
            ));
        }
    }
    Ok(())
}

/// Check payload words `(payload offset, expected value)` of one record.
fn validate_element_payload(
    index: usize,
    record: &[f32],
    entries: &[(u32, f32)],
) -> Result<(), String> {
    use ornis_gpu_avbd as abi;
    for &(offset, expected) in entries {
        let actual = record[abi::SCENE_ELEMENT_PAYLOAD as usize + offset as usize];
        if actual != expected {
            return Err(format!(
                "device element payload mismatch at element {index} word {offset}: {actual} != {expected}"
            ));
        }
    }
    Ok(())
}

/// Check the whole payload region of one record against the staged payload,
/// including the words a kind leaves zero.
fn validate_element_payload_words(
    index: usize,
    record: &[f32],
    expected: &[f32; ornis_gpu_avbd::ELEMENT_PAYLOAD_WORDS],
) -> Result<(), String> {
    use ornis_gpu_avbd as abi;
    for (offset, expected) in expected.iter().enumerate() {
        let actual = record[abi::SCENE_ELEMENT_PAYLOAD as usize + offset];
        if actual != *expected {
            return Err(format!(
                "device element payload mismatch at element {index} word {offset}: {actual} != {expected}"
            ));
        }
    }
    Ok(())
}

/// Check the reserved dual slots: every multiplier is zero and only the first
/// penalty slot may carry `pen0` (the stiffness of a penalty-row kind).
fn validate_element_duals(index: usize, record: &[f32], pen0: f32) -> Result<(), String> {
    use ornis_gpu_avbd as abi;
    for slot in 0..abi::SCENE_ELEMENT_DUAL_SLOTS {
        let expected_pen = if slot == 0 { pen0 } else { 0.0 };
        if record[(abi::SCENE_ELEMENT_LAM + slot) as usize] != 0.0
            || record[(abi::SCENE_ELEMENT_PEN + slot) as usize] != expected_pen
        {
            return Err(format!(
                "device element dual slot {slot} mismatch at element {index}"
            ));
        }
    }
    Ok(())
}

impl AvbdEngine {
    /// Check one packed element record against its registry element.
    pub(super) fn validate_element(
        index: usize,
        record: &[f32],
        element: &Element,
        vertex_base: u32,
    ) -> Result<(), String> {
        use ornis_gpu_avbd as abi;
        match element {
            Element::Membrane(m) => {
                validate_element_header(
                    index,
                    record,
                    abi::ELEMENT_KIND_MEMBRANE,
                    abi::element_kind_vertices(abi::ELEMENT_KIND_MEMBRANE),
                )?;
                validate_element_vertices(index, record, &m.v, vertex_base)?;
                validate_element_payload(
                    index,
                    record,
                    &[
                        (abi::ELEMENT_MEMBRANE_DM_INV, m.dm_inv[0][0]),
                        (abi::ELEMENT_MEMBRANE_DM_INV + 1, m.dm_inv[0][1]),
                        (abi::ELEMENT_MEMBRANE_DM_INV + 2, m.dm_inv[1][0]),
                        (abi::ELEMENT_MEMBRANE_DM_INV_LAST, m.dm_inv[1][1]),
                        (abi::ELEMENT_MEMBRANE_REST_AREA, m.rest_area),
                        (abi::ELEMENT_MEMBRANE_MU, m.mu),
                        (abi::ELEMENT_MEMBRANE_LAMBDA, m.lambda),
                    ],
                )?;
                validate_element_duals(index, record, 0.0)
            }
            Element::Bend(b) => {
                validate_element_header(
                    index,
                    record,
                    abi::ELEMENT_KIND_BEND,
                    abi::element_kind_vertices(abi::ELEMENT_KIND_BEND),
                )?;
                validate_element_vertices(index, record, &b.v, vertex_base)?;
                validate_element_payload(
                    index,
                    record,
                    &[
                        (abi::ELEMENT_BEND_REST_ANGLE, b.rest_angle),
                        (abi::ELEMENT_BEND_STIFFNESS, b.stiffness),
                    ],
                )?;
                validate_element_duals(index, record, 0.0)
            }
            Element::Edge(e) => {
                validate_element_header(
                    index,
                    record,
                    abi::ELEMENT_KIND_EDGE,
                    abi::element_kind_vertices(abi::ELEMENT_KIND_EDGE),
                )?;
                validate_element_vertices(index, record, &e.v, vertex_base)?;
                validate_element_payload(
                    index,
                    record,
                    &[(abi::ELEMENT_EDGE_REST, e.rest_length)],
                )?;
                // The edge row is the one penalty row: its first penalty slot
                // carries the stiffness, every multiplier stays reserved.
                validate_element_duals(index, record, e.stiffness)
            }
            Element::Tet(t) => {
                validate_element_header(
                    index,
                    record,
                    abi::ELEMENT_KIND_TET,
                    abi::element_kind_vertices(abi::ELEMENT_KIND_TET),
                )?;
                validate_element_vertices(index, record, &t.v, vertex_base)?;
                validate_element_payload_words(index, record, &t.payload())?;
                validate_element_duals(index, record, 0.0)
            }
        }
    }

    /// Total particles of the registry.
    pub(super) fn deformable_particle_count(&self) -> usize {
        self.deformables
            .iter()
            .map(|body| body.positions.len())
            .sum()
    }
}
