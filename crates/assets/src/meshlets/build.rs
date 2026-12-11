//! The meshlet split: grows each meshlet over the triangles adjacent to it.
//!
//! Seeds come in the order of a space-filling curve of the triangle
//! centroids (the first triangle no meshlet holds yet). From a seed, the
//! meshlet repeatedly takes, among the free triangles sharing a vertex with
//! it, the one adding the fewest new vertices, the nearest to the
//! meshlet's centroid on a tie (then the first in curve order), until no
//! neighbour fits the limits or none is left. Meshlets thus stay connected
//! patches: cutting the curve order itself, as meshoptimizer's sequential
//! builder does, joins distant patches wherever the curve jumps (on a
//! sphere, between the octants of its bounding box).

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

/// The triangles touching each vertex, as one list per vertex.
struct Adjacency {
    /// Vertex `v`'s triangles are `triangles[offsets[v]..offsets[v + 1]]`.
    offsets: Vec<usize>,
    /// The lists, back to back.
    triangles: Vec<u32>,
}

impl Adjacency {
    /// The adjacency of the triangle list `indices` over `vertex_count`
    /// vertices.
    fn new(indices: &[u32], vertex_count: usize) -> Self {
        let mut offsets = vec![0; vertex_count + 1];
        indices
            .iter()
            .for_each(|&vertex| offsets[vertex as usize + 1] += 1);
        for vertex in 0..vertex_count {
            offsets[vertex + 1] += offsets[vertex];
        }
        let mut cursor = offsets.clone();
        let mut triangles = vec![0; indices.len()];
        for (corner, &vertex) in indices.iter().enumerate() {
            triangles[cursor[vertex as usize]] = (corner / TRIANGLE_CORNERS) as u32;
            cursor[vertex as usize] += 1;
        }
        Self { offsets, triangles }
    }

    /// The triangles touching `vertex`.
    fn of(&self, vertex: u32) -> &[u32] {
        let vertex = vertex as usize;
        &self.triangles[self.offsets[vertex]..self.offsets[vertex + 1]]
    }
}

/// The split's state: the source mesh, which triangles are taken, and the
/// local index of every source vertex in the meshlet under construction.
struct Splitter<'a> {
    /// Triangle list (non-degenerate, in curve order).
    indices: &'a [u32],
    /// Centroid of each triangle.
    centroids: Vec<[f32; 3]>,
    /// Triangles per vertex.
    adjacency: Adjacency,
    /// Whether a meshlet holds each triangle.
    taken: Vec<bool>,
    /// Local index of each source vertex in the current meshlet, or [`FREE`].
    local: Vec<u8>,
}

/// The ranking of a candidate triangle: new vertices, then the squared
/// distance of its centroid from the meshlet's, then its curve position.
type Rank = (usize, f32, u32);

impl Splitter<'_> {
    /// The corners of triangle `triangle`.
    fn corners(&self, triangle: u32) -> [u32; TRIANGLE_CORNERS] {
        let first = triangle as usize * TRIANGLE_CORNERS;
        [0, 1, 2].map(|corner| self.indices[first + corner])
    }

    /// Corners of `triangle` the current meshlet does not hold yet.
    fn new_vertices(&self, triangle: u32) -> usize {
        self.corners(triangle)
            .iter()
            .filter(|&&vertex| self.local[vertex as usize] == FREE)
            .count()
    }

    /// Adds `triangle` to `meshlet`, giving its new corners local indices.
    fn take(&mut self, meshlet: &mut Grown, triangle: u32) {
        self.taken[triangle as usize] = true;
        let corners = self.corners(triangle).map(|vertex| {
            let slot = &mut self.local[vertex as usize];
            if *slot == FREE {
                *slot = meshlet.vertices.len() as u8;
                meshlet.vertices.push(vertex);
            }
            *slot
        });
        meshlet.triangles.push(corners);
    }

    /// The best free neighbour of `meshlet` that fits the limits, by
    /// [`Rank`]; [`None`] when none does.
    fn best_neighbour(&self, meshlet: &Grown, centre: [f32; 3]) -> Option<u32> {
        let room = MAX_MESHLET_VERTICES - meshlet.vertices.len();
        let rank = |triangle: u32| -> Option<Rank> {
            let fresh = self.new_vertices(triangle);
            let [x, y, z] = self.centroids[triangle as usize];
            let (dx, dy, dz) = (x - centre[0], y - centre[1], z - centre[2]);
            (fresh <= room).then_some((fresh, dx * dx + dy * dy + dz * dz, triangle))
        };
        meshlet
            .vertices
            .iter()
            .flat_map(|&vertex| self.adjacency.of(vertex))
            .filter(|&&triangle| !self.taken[triangle as usize])
            .filter_map(|&triangle| rank(triangle))
            .min_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)))
            .map(|(_, _, triangle)| triangle)
    }

    /// Grows one meshlet from `seed` (each triangle taken picks the next),
    /// then frees its vertices' local indices.
    fn grow(&mut self, seed: u32) -> Grown {
        let mut meshlet = Grown::default();
        let mut sum = [0.0; TRIANGLE_CORNERS];
        std::iter::successors(Some(seed), |&triangle| {
            self.take(&mut meshlet, triangle);
            let centroid = self.centroids[triangle as usize];
            sum = [0, 1, 2].map(|lane| sum[lane] + centroid[lane]);
            let count = meshlet.triangles.len();
            let centre = sum.map(|lane| lane / count as f32);
            (count < MAX_MESHLET_TRIANGLES)
                .then(|| self.best_neighbour(&meshlet, centre))
                .flatten()
        })
        .for_each(|_| {});
        meshlet
            .vertices
            .iter()
            .for_each(|&vertex| self.local[vertex as usize] = FREE);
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
    let centroids = centroids(positions, indices);
    let mut splitter = Splitter {
        indices,
        taken: vec![false; centroids.len()],
        centroids,
        adjacency: Adjacency::new(indices, positions.len()),
        local: vec![FREE; positions.len()],
    };
    let mut meshlets = Vec::new();
    (0..splitter.taken.len() as u32).for_each(|seed| {
        if !splitter.taken[seed as usize] {
            meshlets.push(splitter.grow(seed));
        }
    });
    meshlets
}
