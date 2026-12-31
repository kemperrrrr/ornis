//! Generated detail levels of a triangle mesh (#126, step 3).
//!
//! [`generate_lod_chain`](crate::mesh_lod::generate_lod_chain) simplifies one indexed triangle mesh into up to
//! [`MAX_GENERATED_LEVELS`](crate::mesh_lod::MAX_GENERATED_LEVELS) coarser index lists with the pure-Rust
//! meshoptimizer port (`meshopt-rs`). Every level indexes the **same**
//! vertices as the source, so a renderer keeps one vertex buffer and draws a
//! level as an index range of one buffer holding all levels back to back
//! ([`LodChain::indices`](crate::mesh_lod::LodChain::indices), [`LodChain::levels`](crate::mesh_lod::LodChain::levels)).
//!
//! Each level is simplified from the previous one (about twice as fast as
//! simplifying every level from the source, for the same triangle counts)
//! towards [`LEVEL_RATIO`](crate::mesh_lod::LEVEL_RATIO) of the previous target. Its error against the
//! source stays within its bound ([`LEVEL_ERRORS`](crate::mesh_lod::LEVEL_ERRORS), relative to the mesh
//! extent): each step may only add the difference to the previous bound. The bounds grow as the screen sizes at which a renderer
//! switches to that level shrink (see `ornis_render::LodSelection`), so the
//! on-screen error of every level stays about the same: well under a pixel
//! for the boundaries the render benches use. A level that does not reduce
//! the previous one by at least [`MIN_REDUCTION`](crate::mesh_lod::MIN_REDUCTION) is left out, and the chain
//! ends early on a mesh the simplifier cannot reduce any further.
//!
//! The simplifier sees positions only, but it finds attribute seams
//! itself: vertices sharing a position with different attributes (a UV
//! seam, a hard normal edge) are split wedges, and a seam edge collapses
//! only along the seam with both sides together, so seams stay closed.
//! Attribute distortion inside a chart is not weighed.
//!
//! Authored levels (glTF `MSFT_lod`) arrive instead as [`AuthoredLods`](crate::mesh_lod::AuthoredLods)
//! (`MeshAttributes::lods`): separate soups a renderer prefers over
//! generated levels.

use std::ops::Range;

mod authored;

pub use authored::{AuthoredLod, AuthoredLods};

/// Corners in one triangle.
const TRIANGLE_CORNERS: usize = 3;

/// Coarser levels a chain carries at most besides the source (the render
/// side draws up to four levels in total).
pub const MAX_GENERATED_LEVELS: usize = 3;

/// Target index count of a level relative to the previous level's target:
/// a quarter, the triangle ratio of the halved sphere levels of the shared
/// batch.
pub const LEVEL_RATIO: f32 = 0.25;

/// Error bound of each generated level against the source, relative to
/// the mesh extent (`meshopt` `target_error`, spent across the steps from
/// level to level).
pub const LEVEL_ERRORS: [f32; MAX_GENERATED_LEVELS] = [0.02, 0.05, 0.12];

/// Share of the previous level's indices a new level has to drop to be kept.
pub const MIN_REDUCTION: f32 = 0.2;

/// Triangles below which no further level is generated.
pub const MIN_LEVEL_TRIANGLES: usize = 8;

/// The source index list followed by its generated levels, finest first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LodChain {
    /// Every level's indices back to back; all of them index the source
    /// vertices.
    pub indices: Vec<u32>,
    /// Index range of each level in [`Self::indices`]; level 0 is the
    /// source index list, verbatim.
    pub levels: Vec<Range<u32>>,
}

impl LodChain {
    /// The chain holding only the source indices.
    #[must_use]
    pub fn source(indices: &[u32]) -> Self {
        Self {
            indices: indices.to_vec(),
            levels: std::iter::once(0..indices.len() as u32).collect(),
        }
    }

    /// Indices of level `level`, or [`None`] past the coarsest level.
    #[must_use]
    pub fn level(&self, level: usize) -> Option<&[u32]> {
        let range = self.levels.get(level)?;
        self.indices.get(range.start as usize..range.end as usize)
    }

    /// Appends one level after the existing ones.
    fn push(&mut self, indices: &[u32]) {
        let first = self.indices.len() as u32;
        self.indices.extend_from_slice(indices);
        self.levels.push(first..self.indices.len() as u32);
    }
}

/// Simplifies the triangle list `indices` over `positions` into a
/// [`LodChain`]: level 0 is `indices` itself, followed by up to
/// [`MAX_GENERATED_LEVELS`] coarser levels (see the module docs for the
/// targets and error bounds).
///
/// Deterministic on one target (another CPU architecture may differ by a
/// few triangles per level), and never panics on bad input: an index list that is not
/// made of whole triangles, an index past `positions`, or a non-finite
/// position returns the source-only chain ([`LodChain::source`]).
/// Degenerate triangles of the source stay in level 0 and are left out of
/// the simplifier's input.
#[must_use]
pub fn generate_lod_chain(positions: &[[f32; 3]], indices: &[u32]) -> LodChain {
    let mut chain = LodChain::source(indices);
    let Some(input) = simplifier_input(positions, indices) else {
        return chain;
    };
    let mut input = input;
    let mut destination = vec![0u32; input.len()];
    let mut target = indices.len();
    let mut previous = indices.len();
    let mut spent = 0.0;
    for error in LEVEL_ERRORS {
        target = whole_triangles(target as f32 * LEVEL_RATIO);
        if target < MIN_LEVEL_TRIANGLES * TRIANGLE_CORNERS {
            break;
        }
        let count = simplify(&mut destination, &input, positions, target, error - spent);
        if count == 0 || !reduces(previous, count) {
            continue;
        }
        chain.push(&destination[..count]);
        input.truncate(count);
        input.copy_from_slice(&destination[..count]);
        previous = count;
        spent = error;
    }
    chain
}

/// The non-degenerate triangles of `indices`, or [`None`] when `indices`
/// or `positions` cannot be simplified at all (also the input of the
/// meshlet split, `crate::meshlets`).
pub(crate) fn simplifier_input(positions: &[[f32; 3]], indices: &[u32]) -> Option<Vec<u32>> {
    let whole = indices.len().is_multiple_of(TRIANGLE_CORNERS);
    let in_range = indices
        .iter()
        .all(|&index| (index as usize) < positions.len());
    let finite = positions.iter().flatten().all(|value| value.is_finite());
    if !(whole && in_range && finite) {
        return None;
    }
    let input: Vec<u32> = indices
        .chunks_exact(TRIANGLE_CORNERS)
        .filter(|corners| {
            corners[0] != corners[1] && corners[1] != corners[2] && corners[0] != corners[2]
        })
        .flatten()
        .copied()
        .collect();
    (!input.is_empty()).then_some(input)
}

/// One `meshopt` simplification of `input` towards `target` indices within
/// `error`, capped at the input size.
fn simplify(
    destination: &mut [u32],
    input: &[u32],
    positions: &[[f32; 3]],
    target: usize,
    error: f32,
) -> usize {
    let target = target.min(input.len());
    // meshopt-rs 0.2.0 added `options` and `result_error`. The 0.1.2
    // simplifier had no options: it kept borders as its topology rules do
    // and measured `error` relative to the mesh extents. Empty options keep
    // that behaviour (no border lock, no sparse/absolute/prune modes), and
    // the resulting error is not needed because each level is accepted by
    // its index reduction.
    meshopt_rs::simplify::simplify(
        destination,
        input,
        positions,
        target,
        error,
        meshopt_rs::simplify::SimplificationOptions::empty(),
        None,
    )
}

/// Whether a level of `count` indices drops at least [`MIN_REDUCTION`] of
/// the `previous` level's indices.
fn reduces(previous: usize, count: usize) -> bool {
    (count as f32) <= previous as f32 * (1.0 - MIN_REDUCTION)
}

/// `indices` rounded down to whole triangles.
fn whole_triangles(indices: f32) -> usize {
    let indices = indices.max(0.0) as usize;
    indices - indices % TRIANGLE_CORNERS
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A `cells`×`cells` grid of quads bent into a sphere-like cap: enough
    /// curvature that the simplifier keeps some triangles, flat enough that
    /// it can collapse most of them.
    fn grid(cells: u32) -> (Vec<[f32; 3]>, Vec<u32>) {
        let side = cells + 1;
        let mut positions = Vec::new();
        for row in 0..side {
            for column in 0..side {
                let (x, z) = (column as f32 / cells as f32, row as f32 / cells as f32);
                let (dx, dz) = (x - 0.5, z - 0.5);
                positions.push([x, -(dx * dx + dz * dz), z]);
            }
        }
        let mut indices = Vec::new();
        for row in 0..cells {
            for column in 0..cells {
                let corner = row * side + column;
                let (right, below) = (corner + 1, corner + side);
                indices.extend([corner, below, right, right, below, below + 1]);
            }
        }
        (positions, indices)
    }

    #[test]
    fn levels_shrink_and_index_the_source_vertices() {
        let (positions, indices) = grid(32);
        let chain = generate_lod_chain(&positions, &indices);
        assert_eq!(chain.level(0), Some(indices.as_slice()));
        assert!(chain.levels.len() > 1, "{:?}", chain.levels);
        assert!(chain.levels.len() <= MAX_GENERATED_LEVELS + 1);
        for pair in chain.levels.windows(2) {
            assert_eq!(pair[0].end, pair[1].start, "levels back to back");
            assert!(pair[1].len() < pair[0].len(), "{:?}", chain.levels);
        }
        for range in &chain.levels {
            assert!(range.len().is_multiple_of(TRIANGLE_CORNERS));
        }
        let vertices = positions.len() as u32;
        assert!(chain.indices.iter().all(|&index| index < vertices));
    }

    /// [`grid`] with its right half a separate UV chart: the seam column's
    /// vertices are duplicated for the right half's triangles. Returns the
    /// index of the first duplicate too.
    fn split_grid(cells: u32) -> (Vec<[f32; 3]>, Vec<u32>, u32) {
        let (mut positions, mut indices) = grid(cells);
        let (side, seam) = (cells + 1, cells / 2);
        let first_twin = positions.len() as u32;
        for row in 0..side {
            positions.push(positions[(row * side + seam) as usize]);
        }
        for triangle in indices.chunks_exact_mut(TRIANGLE_CORNERS) {
            if triangle.iter().any(|&index| index % side > seam) {
                for index in triangle.iter_mut().filter(|index| **index % side == seam) {
                    *index = first_twin + *index / side;
                }
            }
        }
        (positions, indices, first_twin)
    }

    #[test]
    fn uv_seams_stay_closed() {
        let cells = 32;
        let (positions, indices, first_twin) = split_grid(cells);
        let on_seam = |index: u32, right: bool| {
            if right {
                index >= first_twin
            } else {
                index < first_twin && index % (cells + 1) == cells / 2
            }
        };
        let chain = generate_lod_chain(&positions, &indices);
        assert!(chain.levels.len() > 1, "{:?}", chain.levels);
        for level in 1..chain.levels.len() {
            let triangles = chain.level(level).unwrap_or_default();
            // The seam edges of one chart, as position pairs.
            let seam_edges = |right: bool| {
                let mut edges = std::collections::BTreeSet::new();
                for corners in triangles.chunks_exact(TRIANGLE_CORNERS) {
                    for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                        let (a, b) = (corners[a], corners[b]);
                        if on_seam(a, right) && on_seam(b, right) {
                            let key = |index: u32| positions[index as usize].map(f32::to_bits);
                            edges.insert([key(a), key(b)].min([key(b), key(a)]));
                        }
                    }
                }
                edges
            };
            let left = seam_edges(false);
            assert!(!left.is_empty(), "level {level}");
            assert_eq!(left, seam_edges(true), "level {level}: both sides match");
        }
    }

    #[test]
    fn generation_is_deterministic() {
        let (positions, indices) = grid(24);
        assert_eq!(
            generate_lod_chain(&positions, &indices),
            generate_lod_chain(&positions, &indices)
        );
    }

    #[test]
    fn small_and_bad_meshes_keep_only_the_source() {
        let (positions, indices) = grid(1);
        assert_eq!(
            generate_lod_chain(&positions, &indices),
            LodChain::source(&indices)
        );
        let (mut positions, indices) = grid(16);
        let broken = [indices.as_slice(), &[0]].concat();
        assert_eq!(
            generate_lod_chain(&positions, &broken),
            LodChain::source(&broken)
        );
        let past = [indices.as_slice(), &[0, 1, positions.len() as u32]].concat();
        assert_eq!(
            generate_lod_chain(&positions, &past),
            LodChain::source(&past)
        );
        positions[3][1] = f32::NAN;
        assert_eq!(
            generate_lod_chain(&positions, &indices),
            LodChain::source(&indices)
        );
        assert_eq!(generate_lod_chain(&[], &[]), LodChain::source(&[]));
    }

    #[test]
    fn degenerate_triangles_stay_in_level_zero_only() {
        let (positions, mut indices) = grid(32);
        indices.extend([0, 0, 1]);
        let chain = generate_lod_chain(&positions, &indices);
        assert_eq!(chain.level(0), Some(indices.as_slice()));
        assert!(chain.levels.len() > 1);
        for level in 1..chain.levels.len() {
            let triangles = chain.level(level).unwrap_or_default();
            assert!(
                triangles
                    .chunks_exact(TRIANGLE_CORNERS)
                    .all(|c| c[0] != c[1] && c[1] != c[2] && c[0] != c[2])
            );
        }
        assert_eq!(chain.level(chain.levels.len()), None);
    }
}
