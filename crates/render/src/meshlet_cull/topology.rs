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

use ornis_assets::meshlets::{MAX_MESHLET_TRIANGLES, MAX_MESHLET_VERTICES, Meshlet, MeshletSet};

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

/// The topology of `set`; [`None`] when its words pass `u32` offsets or
/// a meshlet breaks what the stream relies on: at most 64 triangles and
/// 64 vertices, its ranges inside `set`, every corner below its vertex
/// count.
#[must_use]
pub fn meshlet_topology(set: &MeshletSet) -> Option<MeshletTopology> {
    if !set
        .meshlets
        .iter()
        .all(|meshlet| fits_the_stream(set, meshlet))
    {
        return None;
    }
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

/// Whether `meshlet` of `set` is one the stream can cull: at most
/// [`MAX_MESHLET_TRIANGLES`] triangles (one invocation each of the
/// kernel's 64), at most [`MAX_MESHLET_VERTICES`] vertices (an index is
/// `pair · 64 + corner`), its ranges inside `set` and every corner below
/// its vertex count — a corner past it would decode to the next pair's
/// slot. A [`MeshletSet`] from `ornis-assets` always is one.
fn fits_the_stream(set: &MeshletSet, meshlet: &Meshlet) -> bool {
    let range = |offset: u32, count: u32| {
        let start = offset as usize;
        start..start.saturating_add(count as usize)
    };
    let vertices = range(meshlet.vertex_offset, meshlet.vertex_count);
    let triangles = range(meshlet.triangle_offset, meshlet.triangle_count);
    let sized = meshlet.triangle_count as usize <= MAX_MESHLET_TRIANGLES
        && vertices.len() <= MAX_MESHLET_VERTICES;
    let inside = vertices.end <= set.vertices.len() && triangles.end <= set.triangles.len();
    sized
        && inside
        && set.triangles[triangles]
            .iter()
            .flatten()
            .all(|&corner| u32::from(corner) < meshlet.vertex_count)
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
