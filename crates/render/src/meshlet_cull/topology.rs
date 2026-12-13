//! The meshlets' topology for the triangle stream (#235): what the
//! `ornis-gpu-meshlet-cull` kernel's `cs_main_meshlet_triangles` reads to
//! test a kept pair triangle by triangle, and the stream's vertex stage to
//! decode an index back to a vertex.
//!
//! One `u32` buffer: per meshlet its first vertex, first triangle and
//! triangle count ([`TOPOLOGY_WORDS`] words, offsets into the sections
//! below), then from [`MeshletTopology::triangles_at`] the triangles —
//! three corners (vertices within the meshlet) of [`CORNER_BITS`] bits per
//! word, the first lowest — then from [`MeshletTopology::vertices_at`] the
//! meshlets' vertices (the mesh's own vertex numbers).

use ornis_assets::meshlets::MeshletSet;

/// Words of one meshlet's topology (the kernel's `TOPOLOGY_WORDS`).
pub const TOPOLOGY_WORDS: usize = 3;
/// Bits of one corner in a triangle word (the kernel's `CORNER_BITS`).
pub const CORNER_BITS: u32 = 8;
/// Corners of one triangle.
pub(super) const CORNERS: usize = super::TRIANGLE_CORNERS as usize;

/// A [`MeshletSet`]'s topology words and where their sections start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeshletTopology {
    /// The words: the meshlets, the triangles, the vertices.
    pub words: Vec<u32>,
    /// Word of the first triangle.
    pub triangles_at: u32,
    /// Word of the first meshlet vertex.
    pub vertices_at: u32,
}

/// The topology of `set`; [`None`] when its words pass `u32` offsets.
#[must_use]
pub fn meshlet_topology(set: &MeshletSet) -> Option<MeshletTopology> {
    let triangles_at = set.meshlets.len().checked_mul(TOPOLOGY_WORDS)?;
    let vertices_at = triangles_at.checked_add(set.triangles.len())?;
    let total = vertices_at.checked_add(set.vertices.len())?;
    u32::try_from(total).ok()?;
    let mut words = Vec::with_capacity(total);
    words.extend(set.meshlets.iter().flat_map(|meshlet| {
        [
            meshlet.vertex_offset,
            meshlet.triangle_offset,
            meshlet.triangle_count,
        ]
    }));
    words.extend(set.triangles.iter().map(|&corners| pack(corners)));
    words.extend_from_slice(&set.vertices);
    Some(MeshletTopology {
        words,
        triangles_at: u32::try_from(triangles_at).ok()?,
        vertices_at: u32::try_from(vertices_at).ok()?,
    })
}

/// One triangle's corners in one word, the first lowest.
fn pack(corners: [u8; CORNERS]) -> u32 {
    corners
        .iter()
        .rev()
        .fold(0, |word, &corner| (word << CORNER_BITS) | u32::from(corner))
}

#[cfg(test)]
mod tests;
