//! The meshlet split: grows each meshlet over the triangles adjacent to it.
//!
//! Triangles are neighbours when they share a vertex *position* (the
//! vertices are welded by position for the adjacency only), so a UV or
//! hard-edge seam, whose positions the mesh duplicates, does not cut a
//! meshlet; the meshlets keep the source vertex indices.
//!
//! From a seed, a meshlet repeatedly takes, among the free triangles on its
//! frontier (sharing a position with it), the one adding the fewest new
//! vertices; on a tie the one whose corners have the fewest free triangles
//! left (meshoptimizer's "live" count: it fills concave notches before they
//! close into islands), then the nearest to the meshlet's centroid, then
//! the first in curve order — until no frontier triangle fits the limits.
//! The next seed is the free triangle of the finished meshlet's frontier
//! with the fewest live triangles, so meshlets tile the surface from one
//! edge instead of leaving holes; only an exhausted frontier falls back to
//! the first free triangle in the order of a space-filling curve of the
//! centroids. Cutting that curve order itself, as meshoptimizer's
//! sequential builder does, joins distant patches wherever the curve jumps.

use std::collections::HashMap;

use super::{MAX_MESHLET_TRIANGLES, MAX_MESHLET_VERTICES, TRIANGLE_CORNERS};

/// Local index of a vertex no meshlet under construction holds.
const FREE: u8 = u8::MAX;

/// One grown meshlet: its vertices (indices into the source positions) and
/// its triangles (local indices into those vertices, in source winding).
#[derive(Default)]
pub(super) struct Grown {
    /// Source vertex of each local vertex.
    pub(super) vertices: Vec<u32>,
    /// Triangles as local indices.
    pub(super) triangles: Vec<[u8; TRIANGLE_CORNERS]>,
}

/// The triangles touching each welded vertex, as one list per vertex.
struct Adjacency {
    /// Vertex `v`'s triangles are `triangles[offsets[v]..offsets[v + 1]]`.
    offsets: Vec<usize>,
    /// The lists, back to back.
    triangles: Vec<u32>,
}

impl Adjacency {
    /// The adjacency of the triangle list `indices` (welded by `weld`)
    /// over `vertex_count` vertices.
    fn new(indices: &[u32], weld: &[u32], vertex_count: usize) -> Self {
        let mut offsets = vec![0; vertex_count + 1];
        indices
            .iter()
            .for_each(|&vertex| offsets[weld[vertex as usize] as usize + 1] += 1);
        (0..vertex_count).for_each(|vertex| offsets[vertex + 1] += offsets[vertex]);
        let mut cursor = offsets.clone();
        let mut triangles = vec![0; indices.len()];
        indices.iter().enumerate().for_each(|(corner, &vertex)| {
            let slot = &mut cursor[weld[vertex as usize] as usize];
            triangles[*slot] = (corner / TRIANGLE_CORNERS) as u32;
            *slot += 1;
        });
        Self { offsets, triangles }
    }

    /// The triangles touching welded vertex `vertex`.
    fn of(&self, vertex: u32) -> &[u32] {
        let vertex = vertex as usize;
        &self.triangles[self.offsets[vertex]..self.offsets[vertex + 1]]
    }
}

/// The first vertex at each vertex's position (`-0.0` and `0.0` are one
/// position): the weld the adjacency runs on.
fn weld(positions: &[[f32; 3]]) -> Vec<u32> {
    let mut first = HashMap::with_capacity(positions.len());
    positions
        .iter()
        .zip(0..)
        .map(|(position, vertex)| {
            *first
                .entry(position.map(|lane| (lane + 0.0).to_bits()))
                .or_insert(vertex)
        })
        .collect()
}

/// The split's state: the source mesh, which triangles are taken, the
/// frontier and local indices of the meshlet under construction.
struct Splitter<'a> {
    /// Triangle list (non-degenerate, in curve order).
    indices: &'a [u32],
    /// Welded vertex of each source vertex.
    weld: Vec<u32>,
    /// Centroid of each triangle.
    centroids: Vec<[f32; 3]>,
    /// Triangles per welded vertex.
    adjacency: Adjacency,
    /// Free triangles left per welded vertex.
    live: Vec<u32>,
    /// Whether a meshlet holds each triangle.
    taken: Vec<bool>,
    /// Local index of each source vertex in the current meshlet, or [`FREE`].
    local: Vec<u8>,
    /// Triangles sharing a position with the current (or, between two
    /// meshlets, the last) meshlet; taken ones are dropped lazily.
    frontier: Vec<u32>,
    /// The meshlet whose frontier each triangle last joined (`0`: none).
    queued: Vec<u32>,
    /// Number of the current meshlet, from `1`.
    stamp: u32,
    /// No triangle before this one in curve order is free.
    cursor: u32,
}

/// The ranking of a candidate triangle: new vertices, live triangles of
/// its corners, the squared distance of its centroid from the meshlet's,
/// then its curve position.
type Rank = (usize, u32, f32, u32);

impl Splitter<'_> {
    /// The corners of triangle `triangle`.
    fn corners(&self, triangle: u32) -> [u32; TRIANGLE_CORNERS] {
        let first = triangle as usize * TRIANGLE_CORNERS;
        [0, 1, 2].map(|corner| self.indices[first + corner])
    }

    /// Free triangles left around the corners of `triangle`.
    fn live_around(&self, triangle: u32) -> u32 {
        self.corners(triangle)
            .iter()
            .map(|&vertex| self.live[self.weld[vertex as usize] as usize])
            .sum()
    }

    /// The next seed: the free frontier triangle of the last meshlet with
    /// the fewest live triangles, else the first free one in curve order;
    /// [`None`] once every triangle is taken.
    fn next_seed(&mut self) -> Option<u32> {
        let frontier = self
            .frontier
            .iter()
            .copied()
            .filter(|&triangle| !self.taken[triangle as usize])
            .min_by_key(|&triangle| (self.live_around(triangle), triangle));
        frontier.or_else(|| {
            let count = self.taken.len() as u32;
            let free = (self.cursor..count).find(|&triangle| !self.taken[triangle as usize]);
            self.cursor = free.unwrap_or(count);
            free
        })
    }

    /// Adds `triangle` to `meshlet`, giving its new corners local indices,
    /// and queues its free neighbours on the frontier.
    fn take(&mut self, meshlet: &mut Grown, triangle: u32) {
        self.taken[triangle as usize] = true;
        let corners = self.corners(triangle);
        let local = corners.map(|vertex| {
            let slot = &mut self.local[vertex as usize];
            if *slot == FREE {
                *slot = meshlet.vertices.len() as u8;
                meshlet.vertices.push(vertex);
            }
            *slot
        });
        meshlet.triangles.push(local);
        corners.iter().for_each(|&vertex| {
            let welded = self.weld[vertex as usize];
            self.live[welded as usize] -= 1;
            self.adjacency.of(welded).iter().for_each(|&neighbour| {
                let queued = &mut self.queued[neighbour as usize];
                if !self.taken[neighbour as usize] && *queued != self.stamp {
                    *queued = self.stamp;
                    self.frontier.push(neighbour);
                }
            });
        });
    }

    /// The best free frontier triangle of `meshlet` that fits the limits,
    /// by [`Rank`]; [`None`] when none does.
    fn best_neighbour(&mut self, meshlet: &Grown, centre: [f32; 3]) -> Option<u32> {
        let taken = &self.taken;
        self.frontier.retain(|&triangle| !taken[triangle as usize]);
        let room = MAX_MESHLET_VERTICES - meshlet.vertices.len();
        let rank = |triangle: u32| -> Option<Rank> {
            let fresh = self
                .corners(triangle)
                .iter()
                .filter(|&&vertex| self.local[vertex as usize] == FREE)
                .count();
            let [x, y, z] = self.centroids[triangle as usize];
            let (dx, dy, dz) = (x - centre[0], y - centre[1], z - centre[2]);
            let distance = dx * dx + dy * dy + dz * dz;
            (fresh <= room).then_some((fresh, self.live_around(triangle), distance, triangle))
        };
        self.frontier
            .iter()
            .filter_map(|&triangle| rank(triangle))
            .min_by(|a, b| {
                (a.0, a.1)
                    .cmp(&(b.0, b.1))
                    .then(a.2.total_cmp(&b.2))
                    .then(a.3.cmp(&b.3))
            })
            .map(|(_, _, _, triangle)| triangle)
    }

    /// Grows one meshlet from `seed`, then frees its vertices' local
    /// indices (its frontier stays, for [`Self::next_seed`]).
    // qual:allow(iosp) reason: "the growth loop: each step takes a triangle, updates the centroid and picks the next; the steps live in take/best_neighbour"
    fn grow(&mut self, seed: u32) -> Grown {
        self.stamp += 1;
        self.frontier.clear();
        let mut meshlet = Grown::default();
        let mut sum = [0.0; TRIANGLE_CORNERS];
        let mut next = Some(seed);
        while let Some(triangle) = next {
            self.take(&mut meshlet, triangle);
            let centroid = self.centroids[triangle as usize];
            sum = [0, 1, 2].map(|lane| sum[lane] + centroid[lane]);
            let count = meshlet.triangles.len();
            next = if count < MAX_MESHLET_TRIANGLES {
                self.best_neighbour(&meshlet, sum.map(|lane| lane / count as f32))
            } else {
                None
            };
        }
        for &vertex in &meshlet.vertices {
            self.local[vertex as usize] = FREE;
        }
        meshlet
    }
}

/// The centroid of each triangle of `indices` over `positions`.
fn centroids(positions: &[[f32; 3]], indices: &[u32]) -> Vec<[f32; 3]> {
    let third = 1.0 / TRIANGLE_CORNERS as f32;
    indices
        .chunks_exact(TRIANGLE_CORNERS)
        .map(|corners| {
            let [a, b, c] = [0, 1, 2].map(|corner| positions[corners[corner] as usize]);
            [0, 1, 2].map(|lane| (a[lane] + b[lane] + c[lane]) * third)
        })
        .collect()
}

/// Splits the triangle list `indices` (in-range, non-degenerate, in curve
/// order) over `positions` into connected meshlets within the limits.
pub(super) fn grow_meshlets(positions: &[[f32; 3]], indices: &[u32]) -> Vec<Grown> {
    let weld = weld(positions);
    let adjacency = Adjacency::new(indices, &weld, positions.len());
    let live = (0..positions.len() as u32)
        .map(|vertex| adjacency.of(vertex).len() as u32)
        .collect();
    let centroids = centroids(positions, indices);
    let mut splitter = Splitter {
        indices,
        weld,
        live,
        taken: vec![false; centroids.len()],
        queued: vec![0; centroids.len()],
        centroids,
        adjacency,
        local: vec![FREE; positions.len()],
        frontier: Vec::new(),
        stamp: 0,
        cursor: 0,
    };
    std::iter::from_fn(|| {
        let seed = splitter.next_seed()?;
        Some(splitter.grow(seed))
    })
    .collect()
}
