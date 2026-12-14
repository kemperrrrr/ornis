//! Meshlets of a triangle mesh (#235, stage 2): small clusters a renderer
//! culls one by one instead of the whole mesh.
//!
//! [`MeshletSet::push_level`](crate::meshlets::MeshletSet::push_level)
//! splits one detail level into meshlets of at most
//! [`MAX_MESHLET_VERTICES`](crate::meshlets::MAX_MESHLET_VERTICES) vertices
//! and [`MAX_MESHLET_TRIANGLES`](crate::meshlets::MAX_MESHLET_TRIANGLES)
//! triangles: the triangles are sorted along a space-filling curve of their
//! centroids (the pure-Rust meshoptimizer port, `meshopt-rs`), and each
//! meshlet grows over the triangles sharing a vertex position with it,
//! seeded next to the previous one (see `build.rs`), so it is one compact,
//! connected patch, seams included, and few meshlets run short. Each
//! meshlet keeps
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
//! ([`MeshletSet::levels`](crate::meshlets::MeshletSet::levels)), finest
//! first, like the index ranges of a renderer's detail levels.

use std::ops::Range;

use meshopt_rs::cluster::compute_cluster_bounds;
use meshopt_rs::spatial_order::spatial_sort_triangles;

use crate::mesh_lod::simplifier_input;

mod build;

pub(crate) use build::weld;
use build::{Grown, grow_meshlets};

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
    /// not made of whole triangles, an index past `positions`, a
    /// non-finite position, or a mesh whose vertex numbers (`base_vertex`
    /// included) or whose totals in the set would pass `u32::MAX` appends
    /// an empty level (a renderer draws such a mesh without meshlets).
    pub fn push_level(&mut self, positions: &[[f32; 3]], indices: &[u32], base_vertex: u32) {
        let level = self.push_meshlets(positions, indices, base_vertex);
        self.levels.push(level);
    }

    /// Appends the meshlets of `indices` as [`push_level`](Self::push_level)
    /// splits them, without closing a level, and returns their range in
    /// [`Self::meshlets`] (empty where `push_level` appends an empty level).
    pub(crate) fn push_meshlets(
        &mut self,
        positions: &[[f32; 3]],
        indices: &[u32],
        base_vertex: u32,
    ) -> Range<u32> {
        // `fits` keeps every count of the set within `u32`.
        let first = self.meshlets.len() as u32;
        Some(split(positions, indices, base_vertex))
            .filter(|grown| self.fits(grown))
            .unwrap_or_default()
            .iter()
            .for_each(|grown| self.push(grown, positions, base_vertex));
        first..self.meshlets.len() as u32
    }

    /// The vertex indices of `meshlet` (base vertex included).
    pub(crate) fn meshlet_vertices(&self, meshlet: &Meshlet) -> &[u32] {
        let first = meshlet.vertex_offset as usize;
        &self.vertices[first..first + meshlet.vertex_count as usize]
    }

    /// Whether appending `grown` keeps the meshlet, vertex and triangle
    /// counts of the set within `u32`.
    fn fits(&self, grown: &[Grown]) -> bool {
        let vertices: usize = grown.iter().map(|meshlet| meshlet.vertices.len()).sum();
        let triangles: usize = grown.iter().map(|meshlet| meshlet.triangles.len()).sum();
        [
            self.meshlets.len() + grown.len(),
            self.vertices.len() + vertices,
            self.triangles.len() + triangles,
        ]
        .into_iter()
        .all(|count| u32::try_from(count).is_ok())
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

    /// Appends one grown meshlet with its bounds.
    fn push(&mut self, grown: &Grown, positions: &[[f32; 3]], base_vertex: u32) {
        let indices: Vec<u32> = grown
            .triangles
            .iter()
            .flatten()
            .map(|&local| grown.vertices[usize::from(local)])
            .collect();
        let bounds = compute_cluster_bounds(&indices, positions);
        self.meshlets.push(Meshlet {
            vertex_offset: self.vertices.len() as u32,
            vertex_count: grown.vertices.len() as u32,
            triangle_offset: self.triangles.len() as u32,
            triangle_count: grown.triangles.len() as u32,
            center: bounds.center,
            radius: bounds.radius,
            cone_axis: bounds.cone_axis,
            cone_cutoff: bounds.cone_cutoff,
        });
        // `split` keeps every `vertex + base_vertex` within `u32`.
        self.vertices
            .extend(grown.vertices.iter().map(|&vertex| vertex + base_vertex));
        self.triangles.extend_from_slice(&grown.triangles);
    }
}

/// The meshlets of the non-degenerate triangles of `indices`, grown in
/// space-filling-curve order; none for input that cannot be split or whose
/// vertex numbers, offset by `base_vertex`, pass `u32::MAX`.
fn split(positions: &[[f32; 3]], indices: &[u32], base_vertex: u32) -> Vec<Grown> {
    let numbered = u32::try_from(positions.len())
        .ok()
        .and_then(|count| count.checked_add(base_vertex))
        .is_some();
    simplifier_input(positions, indices)
        .filter(|_| numbered)
        .map(|input| {
            let mut sorted = vec![0; input.len()];
            spatial_sort_triangles(&mut sorted, &input, positions);
            grow_meshlets(positions, &sorted)
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests;
