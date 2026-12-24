//! Element rows of the CPU colour-ordered reference (#350 M1/M2/M3).
//!
//! Mirrors the kernel's `stamp_scene_element_rows`: a vertex walks its element
//! CSR range in ascending element order and stamps each element's block into
//! the top-left `3×3` with the shared [`ornis_gpu_avbd::element_vertex`], the
//! exact function the shader calls.

use super::frame::h_add;
use super::{DOF, LINEAR, Sweep};
use crate::gpu::{GpuAvbdMultiSystem, GpuAvbdPose, GpuContactScene};
use ornis_gpu_avbd::{
    ELEMENT_KIND_BEND, ELEMENT_KIND_EDGE, ELEMENT_KIND_MEMBRANE, ELEMENT_KIND_TET,
    ELEMENT_PAYLOAD_WORDS, MAX_ELEMENT_VERTICES, SCENE_ELEMENT_KIND, SCENE_ELEMENT_LAM,
    SCENE_ELEMENT_PAYLOAD, SCENE_ELEMENT_PEN, SCENE_ELEMENT_V0, SCENE_ELEMENT_VERTEX_COUNT,
    SCENE_ELEMENT_WORDS, element_vertex,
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
    /// Stamp one vertex's incident elements into its top-left 3×3 block,
    /// mirroring the kernel's `stamp_scene_element_rows`.
    ///
    /// The kernel walks the CSR range once per kind (membrane, bending, tet,
    /// edge), filtering by the packed kind word; this does the same so the
    /// device and the reference accumulate in the same order.
    // qual:allow(iosp) reason: "the kind-pass loop is the accumulation-order contract and each match issues one shared block call; there is no second call graph to split off"
    pub(super) fn stamp_elements(
        &self,
        block: &mut ElementBlock<'_>,
        elements: &[usize],
        vertex: usize,
    ) {
        for kind in [
            ELEMENT_KIND_MEMBRANE,
            ELEMENT_KIND_BEND,
            ELEMENT_KIND_TET,
            ELEMENT_KIND_EDGE,
        ] {
            for &element in elements {
                let base = self.elements_off + element * SCENE_ELEMENT_WORDS as usize;
                if block.words[base + SCENE_ELEMENT_KIND as usize] as u32 != kind {
                    continue;
                }
                Self::stamp_element(block, base, vertex);
            }
        }
    }

    /// Stamp one element record at `base` into the top-left 3×3 block of
    /// `vertex` with the shared [`element_vertex`].
    fn stamp_element(block: &mut ElementBlock<'_>, base: usize, vertex: usize) {
        let word = |offset: u32| block.words[base + offset as usize];
        let kind = word(SCENE_ELEMENT_KIND);
        let vertex_count = word(SCENE_ELEMENT_VERTEX_COUNT) as u32;
        let mut x = [[0.0f32; ornis_gpu_avbd::AXES]; MAX_ELEMENT_VERTICES];
        let mut local = 0u32;
        let mut slot = 0u32;
        while slot < vertex_count {
            let v = word(SCENE_ELEMENT_V0 + slot) as u32 as usize;
            x[slot as usize] = block.poses[v].position;
            if v == vertex {
                local = slot;
            }
            slot += 1;
        }
        let mut payload = [0.0f32; ELEMENT_PAYLOAD_WORDS];
        payload.copy_from_slice(
            &block.words[base + SCENE_ELEMENT_PAYLOAD as usize
                ..base + SCENE_ELEMENT_PAYLOAD as usize + ELEMENT_PAYLOAD_WORDS],
        );
        let mut grad = [0.0f32; LINEAR];
        let mut hess = [[0.0f32; LINEAR]; LINEAR];
        element_vertex(
            kind,
            local,
            &x,
            &payload,
            word(SCENE_ELEMENT_LAM),
            word(SCENE_ELEMENT_PEN),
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
/// reads), and every entry must name an element that contains the vertex.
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
        // A rigid vertex's row words are host scalar rows, not an element CSR.
        if !system.is_particle() {
            continue;
        }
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
            let vertex_count = scene.words[base + SCENE_ELEMENT_VERTEX_COUNT as usize] as u32;
            let mut contains = false;
            let mut slot = 0u32;
            while slot < vertex_count {
                if scene.words[base + SCENE_ELEMENT_V0 as usize + slot as usize] as u32
                    == vertex as u32
                {
                    contains = true;
                }
                slot += 1;
            }
            if !contains {
                return None;
            }
            elements[vertex].push(element);
        }
    }
    Some(elements)
}

/// Every staged element record must be a ported kind over distinct in-roster
/// vertices, with the vertex count its kind defines.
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
        let kind = exact(SCENE_ELEMENT_KIND as usize)?;
        if !ornis_gpu_avbd::element_kind_ported(kind) {
            return None;
        }
        let expected = ornis_gpu_avbd::element_kind_vertices(kind);
        if exact(SCENE_ELEMENT_VERTEX_COUNT as usize)? != expected {
            return None;
        }
        let mut seen = [0u32; MAX_ELEMENT_VERTICES];
        for slot in 0..expected as usize {
            let v = exact(SCENE_ELEMENT_V0 as usize + slot)?;
            if v as usize >= systems.len() || seen[..slot].contains(&v) {
                return None;
            }
            seen[slot] = v;
        }
    }
    Some(())
}
