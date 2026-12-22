//! Element rows of the CPU colour-ordered reference (#350 M1).
//!
//! Mirrors the kernel's `stamp_scene_element_rows`: a vertex walks its element
//! CSR range in ascending element order and stamps each distance row into the
//! top-left `3×3` block with the shared [`edge_vertex_terms`].

use super::frame::h_add;
use super::{DOF, LINEAR, Sweep};
use crate::gpu::{GpuAvbdMultiSystem, GpuAvbdPose, GpuContactScene};
use ornis_gpu_avbd::{
    ELEMENT_EDGE_REST, ELEMENT_KIND_EDGE, EdgeVertex, SCENE_ELEMENT_KIND, SCENE_ELEMENT_PAYLOAD,
    SCENE_ELEMENT_PEN, SCENE_ELEMENT_V0, SCENE_ELEMENT_V1, SCENE_ELEMENT_VERTEX_COUNT,
    SCENE_ELEMENT_WORDS, edge_vertex_terms,
};

/// One vertex block being stamped plus the scene inputs the element rows read.
pub(super) struct ElementBlock<'a> {
    /// Assembled top-left system of the sweeping vertex.
    pub(super) h: &'a mut [f32; DOF * DOF],
    /// Residual of the sweeping vertex.
    pub(super) b: &'a mut [f32; DOF],
    /// Packed scene words.
    pub(super) words: &'a [f32],
    /// Live pose of every vertex.
    pub(super) poses: &'a [GpuAvbdPose],
}

impl Sweep<'_> {
    /// Stamp one element's row into the top-left 3×3 block of `vertex`,
    /// mirroring the kernel's `stamp_scene_element_rows`.
    pub(super) fn stamp_element(
        &self,
        block: &mut ElementBlock<'_>,
        element: usize,
        vertex: usize,
    ) {
        let base = self.elements_off + element * SCENE_ELEMENT_WORDS as usize;
        if block.words[base + SCENE_ELEMENT_KIND as usize] as u32 != ELEMENT_KIND_EDGE {
            return;
        }
        let v0 = block.words[base + SCENE_ELEMENT_V0 as usize] as u32 as usize;
        let v1 = block.words[base + SCENE_ELEMENT_V1 as usize] as u32 as usize;
        let rest = block.words[base + SCENE_ELEMENT_PAYLOAD as usize + ELEMENT_EDGE_REST as usize];
        let pen = block.words[base + SCENE_ELEMENT_PEN as usize];
        let local = u32::from(v0 != vertex);
        let mut grad = [0.0f32; LINEAR];
        let mut hess = [[0.0f32; LINEAR]; LINEAR];
        edge_vertex_terms(
            EdgeVertex {
                x0: block.poses[v0].position,
                x1: block.poses[v1].position,
                rest_length: rest,
                pen,
                // M1 rows are primal-only, exactly like the kernel.
                lambda: 0.0,
                local,
            },
            &mut grad,
            &mut hess,
        );
        for (row, hess_row) in hess.iter().enumerate() {
            for (col, value) in hess_row.iter().enumerate().take(row + 1) {
                h_add(block.h, row, col, *value);
            }
            block.b[row] += grad[row];
        }
    }
}

/// Incident element records per vertex, in ascending record order.
///
/// The vertex CSR range comes from the system record (exactly what the kernel
/// reads), and every entry must name an edge that contains the vertex.
pub(super) fn element_ranges(
    systems: &[GpuAvbdMultiSystem],
    scene: &GpuContactScene,
) -> Option<Vec<Vec<usize>>> {
    validate_element_records(systems, scene)?;
    let incidence_off = scene
        .elements_off
        .checked_add(scene.elements.checked_mul(SCENE_ELEMENT_WORDS as usize)?)?;
    let incidence_end = incidence_off.checked_add(scene.element_incidence)?;
    if incidence_end > scene.words.len() {
        return None;
    }
    let mut elements = vec![Vec::new(); systems.len()];
    for (vertex, system) in systems.iter().enumerate() {
        let start = crate::gpu::avbd_scene::exact_u32(system.row_start)? as usize;
        let count = crate::gpu::avbd_scene::exact_u32(system.row_count)? as usize;
        let end = start
            .checked_add(count)
            .filter(|end| *end <= scene.element_incidence)?;
        for entry in start..end {
            let element =
                crate::gpu::avbd_scene::exact_u32(scene.words[incidence_off + entry])? as usize;
            if element >= scene.elements {
                return None;
            }
            let base = scene.elements_off + element * SCENE_ELEMENT_WORDS as usize;
            let v0 = scene.words[base + SCENE_ELEMENT_V0 as usize] as u32;
            let v1 = scene.words[base + SCENE_ELEMENT_V1 as usize] as u32;
            if v0 != vertex as u32 && v1 != vertex as u32 {
                return None;
            }
            elements[vertex].push(element);
        }
    }
    Some(elements)
}

/// Every staged element record must be a distance edge over two distinct
/// in-roster vertices.
fn validate_element_records(systems: &[GpuAvbdMultiSystem], scene: &GpuContactScene) -> Option<()> {
    for element in 0..scene.elements {
        let base = scene.elements_off + element * SCENE_ELEMENT_WORDS as usize;
        let exact = |offset: usize| {
            scene
                .words
                .get(base + offset)
                .copied()
                .and_then(crate::gpu::avbd_scene::exact_u32)
        };
        if exact(SCENE_ELEMENT_KIND as usize)? != ELEMENT_KIND_EDGE {
            return None;
        }
        if exact(SCENE_ELEMENT_VERTEX_COUNT as usize)? != 2 {
            return None;
        }
        let v0 = exact(SCENE_ELEMENT_V0 as usize)? as usize;
        let v1 = exact(SCENE_ELEMENT_V1 as usize)? as usize;
        if v0 >= systems.len() || v1 >= systems.len() || v0 == v1 {
            return None;
        }
    }
    Some(())
}
