//! Meshlets of a triangle mesh (#235, stage 2): small clusters a renderer
//! culls one by one instead of the whole mesh.
//!
//! [`MeshletSet::push_level`] splits one detail level into meshlets of at
//! most [`MAX_MESHLET_VERTICES`] vertices and [`MAX_MESHLET_TRIANGLES`]
//! triangles with the pure-Rust meshoptimizer port (`meshopt-rs`): the
//! triangles are first sorted along a space-filling curve of their
//! centroids, so each meshlet is a compact patch rather than a strip, then
//! cut greedily in that order. Each meshlet keeps
//!
//! * its vertices, as indices into the source vertex list (plus the level's
//!   base vertex), and its triangles as triples of *local* indices into
//!   that list, at most `u8::MAX` (the GPU packs a triangle into one word);
//! * a bounding sphere of its corners, for the frustum test;
//! * the normal cone of its triangles for the back-face test: with `c`
//!   the sphere centre, `r` its radius and `e` the eye, every triangle of
//!   the meshlet faces away from `e` when
//!   `dot(c − e, axis) ≥ cutoff · |c − e| + r` (meshoptimizer's form
//!   without the cone apex). A cone wider than about 168° stores
//!   `cutoff = 1`, which no eye passes.
//!
//! Degenerate triangles (two equal indices) are left out: they draw no
//! fragment. The levels of one mesh go back to back
//! ([`MeshletSet::levels`]), finest first, like the index ranges of a
//! renderer's detail levels.

use std::ops::Range;

use meshopt_rs::cluster::{
    Meshlet as RawMeshlet, build_meshlets, build_meshlets_bound, compute_meshlet_bounds,
};
use meshopt_rs::spatial_order::spatial_sort_triangles;

use crate::mesh_lod::simplifier_input;

/// Corners in one triangle.
const TRIANGLE_CORNERS: usize = 3;

/// Vertices one meshlet references at most.
pub const MAX_MESHLET_VERTICES: usize = 64;

/// Triangles one meshlet holds at most.
pub const MAX_MESHLET_TRIANGLES: usize = 64;

/// One meshlet: where its vertices and triangles sit in the
/// [`MeshletSet`], and its culling bounds in object space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Meshlet {
    /// First entry of the meshlet in [`MeshletSet::vertices`].
    pub vertex_offset: u32,
    /// Vertices of the meshlet (at most [`MAX_MESHLET_VERTICES`]).
    pub vertex_count: u32,
    /// First entry of the meshlet in [`MeshletSet::triangles`].
    pub triangle_offset: u32,
    /// Triangles of the meshlet (at most [`MAX_MESHLET_TRIANGLES`]).
    pub triangle_count: u32,
    /// Centre of the bounding sphere of the meshlet's corners.
    pub center: [f32; 3],
    /// Radius of that sphere.
    pub radius: f32,
    /// Unit axis of the normal cone (zero for a meshlet without a triangle
    /// of positive area).
    pub cone_axis: [f32; 3],
    /// Cutoff of the back-face test (see the module docs); `1` disables it.
    pub cone_cutoff: f32,
}

/// The meshlets of every detail level of one mesh.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MeshletSet {
    /// Every level's meshlets back to back, finest level first.
    pub meshlets: Vec<Meshlet>,
    /// Vertex indices of the meshlets, base vertex included.
    pub vertices: Vec<u32>,
    /// Triangles of the meshlets, as local indices into their vertices.
    pub triangles: Vec<[u8; TRIANGLE_CORNERS]>,
    /// Range of each level in [`Self::meshlets`].
    pub levels: Vec<Range<u32>>,
}

impl MeshletSet {
    /// Splits the triangle list `indices` over `positions` into meshlets
    /// and appends them as the next level; every vertex index the meshlets
    /// store is offset by `base_vertex`.
    ///
    /// Deterministic, and never panics on bad input: an index list that is
    /// not made of whole triangles, an index past `positions` or a
    /// non-finite position appends an empty level (a renderer draws such a
    /// mesh without meshlets).
    pub fn push_level(&mut self, positions: &[[f32; 3]], indices: &[u32], base_vertex: u32) {
        let first = self.meshlets.len() as u32;
        for raw in split(positions, indices) {
            self.push(&raw, positions, base_vertex);
        }
        self.levels.push(first..self.meshlets.len() as u32);
    }

    /// Meshlets of level `level`, or [`None`] past the coarsest level.
    #[must_use]
    pub fn level(&self, level: usize) -> Option<&[Meshlet]> {
        let range = self.levels.get(level)?;
        self.meshlets.get(range.start as usize..range.end as usize)
    }

    /// The triangles of `meshlet` as vertex indices (base vertex
    /// included), in the order the meshlet stores them.
    pub fn corners(&self, meshlet: &Meshlet) -> impl Iterator<Item = [u32; TRIANGLE_CORNERS]> + '_ {
        let first = meshlet.triangle_offset as usize;
        let vertices = &self.vertices[meshlet.vertex_offset as usize..];
        self.triangles[first..first + meshlet.triangle_count as usize]
            .iter()
            .map(move |triangle| triangle.map(|local| vertices[usize::from(local)]))
    }

    /// Appends one meshlet of meshoptimizer's split.
    fn push(&mut self, raw: &RawMeshlet, positions: &[[f32; 3]], base_vertex: u32) {
        let bounds = compute_meshlet_bounds(raw, positions);
        let vertex_count = usize::from(raw.vertex_count);
        let triangle_count = usize::from(raw.triangle_count);
        self.meshlets.push(Meshlet {
            vertex_offset: self.vertices.len() as u32,
            vertex_count: vertex_count as u32,
            triangle_offset: self.triangles.len() as u32,
            triangle_count: triangle_count as u32,
            center: bounds.center,
            radius: bounds.radius,
            cone_axis: bounds.cone_axis,
            cone_cutoff: bounds.cone_cutoff,
        });
        self.vertices.extend(
            raw.vertices[..vertex_count]
                .iter()
                .map(|&vertex| vertex.unsigned_abs() + base_vertex),
        );
        self.triangles
            .extend_from_slice(&raw.indices[..triangle_count]);
    }
}

/// meshoptimizer's meshlets of the non-degenerate triangles of `indices`,
/// in space-filling-curve order; none for input it cannot split.
fn split(positions: &[[f32; 3]], indices: &[u32]) -> Vec<RawMeshlet> {
    let Some(input) = simplifier_input(positions, indices) else {
        return Vec::new();
    };
    let mut sorted = vec![0; input.len()];
    spatial_sort_triangles(&mut sorted, &input, positions);
    let bound = build_meshlets_bound(sorted.len(), MAX_MESHLET_VERTICES, MAX_MESHLET_TRIANGLES);
    let mut raw = vec![RawMeshlet::default(); bound];
    let count = build_meshlets(
        &mut raw,
        &sorted,
        positions.len(),
        MAX_MESHLET_VERTICES,
        MAX_MESHLET_TRIANGLES,
    );
    raw.truncate(count);
    raw
}

#[cfg(test)]
mod tests;
