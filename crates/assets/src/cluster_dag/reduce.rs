//! One group's simplification and the bounds of its clusters.

use std::collections::BTreeMap;

use ornis_meshopt::simplify::{SimplificationOptions, simplify_with_attributes};
use ornis_meshopt::vertex::Vertex;

use super::{ATTRIBUTES, Corner, LodSphere, Point};

/// Corners in one triangle.
const TRIANGLE_CORNERS: usize = 3;

/// Triangles the simplification aims to keep per triangle of the group.
const TARGET_RATIO: usize = 2;

/// Oriented boundary over exact source-local indices. Reject malformed,
/// non-manifold and inconsistently wound groups instead of guessing.
type Boundary = BTreeMap<(u32, u32), bool>;

pub(super) fn indexed_boundary(indices: &[u32]) -> Option<Boundary> {
    if indices.is_empty() || !indices.len().is_multiple_of(TRIANGLE_CORNERS) {
        return None;
    }
    let mut edges = BTreeMap::<(u32, u32), (u32, u32)>::new();
    for t in indices.chunks_exact(TRIANGLE_CORNERS) {
        for (from, to) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            if from == to {
                return None;
            }
            let entry = edges.entry((from.min(to), from.max(to))).or_default();
            if from < to {
                entry.0 += 1;
            } else {
                entry.1 += 1;
            }
        }
    }
    let mut boundary = Boundary::new();
    for (edge, counts) in edges {
        match counts {
            (1, 1) => {}
            (1, 0) => {
                boundary.insert(edge, true);
            }
            (0, 1) => {
                boundary.insert(edge, false);
            }
            _ => return None,
        }
    }
    Some(boundary)
}

/// One group's triangles over its own vertices: what the simplification
/// and the split of a group run on, so a group costs its size, not the
/// mesh's.
pub(super) struct Local {
    /// Positions of the group's vertices, in source vertex order.
    pub(super) positions: Vec<Point>,
    /// The group's vertices with their attributes, as [`Self::positions`].
    corners: Vec<Corner>,
    /// Whether each of the group's vertices is locked.
    locked: Vec<bool>,
    /// The group's triangle list over [`Self::positions`].
    indices: Vec<u32>,
    /// The source vertex of each of the group's vertices, ascending.
    source: Vec<u32>,
}

impl Local {
    /// The group of the triangle list `indices` over `mesh` (the source
    /// vertices and locked vertices).
    pub(super) fn new(mesh: (&[Corner], &[bool]), indices: &[u32]) -> Self {
        let (corners, locked) = mesh;
        let mut source = indices.to_vec();
        source.sort_unstable();
        source.dedup();
        let local = |vertex: &u32| {
            let found = source.binary_search(vertex);
            found.expect("`source` holds every vertex of `indices`") as u32
        };
        let corners: Vec<Corner> = source
            .iter()
            .map(|&vertex| corners[vertex as usize])
            .collect();
        Self {
            positions: corners.iter().map(|corner| corner.position).collect(),
            corners,
            locked: source
                .iter()
                .map(|&vertex| locked[vertex as usize])
                .collect(),
            indices: indices.iter().map(local).collect(),
            source,
        }
    }

    /// Lock both endpoints of every indexed boundary, including split
    /// vertices. Same index means same source skinning data within a single
    /// unchanged primitive; it says nothing about a different primitive.
    pub(super) fn lock_indexed_boundary(&mut self) -> Option<Boundary> {
        let boundary = indexed_boundary(&self.indices)?;
        for &(a, b) in boundary.keys() {
            self.locked[a as usize] = true;
            self.locked[b as usize] = true;
        }
        Some(boundary)
    }

    /// The group simplified to about half with the attribute `weights`
    /// (on positions alone without),
    /// the locked vertices kept in place, and the error it took (object
    /// units); [`None`] when it kept more than `stuck_ratio` of the
    /// triangles or the error is not finite (huge coordinates can overflow
    /// it, and a NaN error would hide the cluster from every cut: a stuck
    /// group stays drawable at its own level).
    pub(super) fn simplify(
        &self,
        weights: Option<&[f32; ATTRIBUTES]>,
        stuck_ratio: f32,
    ) -> Option<(Vec<u32>, f32)> {
        let triangles = self.indices.len() / TRIANGLE_CORNERS;
        let target = triangles / TARGET_RATIO * TRIANGLE_CORNERS;
        let mut destination = vec![0; self.indices.len()];
        let mut error = 0.0;
        let count = match weights {
            Some(weights) => {
                self.collapse(&mut destination, &self.corners, weights, target, &mut error)
            }
            None => self.collapse(&mut destination, &self.positions, &[], target, &mut error),
        };
        destination.truncate(count);
        let kept = count as f32 / self.indices.len().max(1) as f32;
        (count > 0 && kept <= stuck_ratio && error.is_finite()).then_some((destination, error))
    }

    /// One simplification of the group over `vertices` (its vertices, with
    /// or without attributes) towards `target` indices into `destination`:
    /// the indices it wrote; the error it took lands in `error`.
    fn collapse<V: Vertex<ATTR>, const ATTR: usize>(
        &self,
        destination: &mut [u32],
        vertices: &[V],
        weights: &[f32; ATTR],
        target: usize,
        error: &mut f32,
    ) -> usize {
        // Absolute: errors of different groups compare in object units.
        simplify_with_attributes(
            destination,
            &self.indices,
            vertices,
            weights,
            Some(&self.locked),
            target,
            f32::MAX,
            SimplificationOptions::SimplifyErrorAbsolute,
            Some(error),
        )
    }

    /// Turns `vertices`, indices of the group's vertices, into source
    /// vertex indices.
    pub(super) fn globalize(&self, vertices: &mut [u32]) {
        for vertex in vertices {
            *vertex = self.source[*vertex as usize];
        }
    }
}

/// The sphere bounding every sphere of `spheres`, with their largest
/// error; the default for none.
pub(super) fn merge(spheres: impl Iterator<Item = LodSphere>) -> LodSphere {
    spheres.reduce(merge_pair).unwrap_or_default()
}

/// The sphere bounding `a` and `b`, with the larger error.
fn merge_pair(a: LodSphere, b: LodSphere) -> LodSphere {
    let error = a.error.max(b.error);
    let offset: Point = std::array::from_fn(|lane| b.center[lane] - a.center[lane]);
    let distance = offset.iter().map(|lane| lane * lane).sum::<f32>().sqrt();
    if distance + b.radius <= a.radius {
        return LodSphere { error, ..a };
    }
    if distance + a.radius <= b.radius {
        return LodSphere { error, ..b };
    }
    let radius = (distance + a.radius + b.radius) / 2.0;
    let along = (radius - a.radius) / distance;
    LodSphere {
        center: std::array::from_fn(|lane| a.center[lane] + offset[lane] * along),
        radius,
        error,
    }
}

#[cfg(test)]
mod tests {
    use super::{LodSphere, indexed_boundary, merge};

    #[test]
    fn indexed_boundaries_reject_split_winding_and_nonmanifold() {
        let patch = [0, 1, 4, 1, 2, 4, 2, 3, 4, 3, 0, 4];
        let reduced = [0, 1, 2, 0, 2, 3];
        let split = [0, 5, 2, 5, 1, 2, 0, 2, 3];
        assert_eq!(indexed_boundary(&patch), indexed_boundary(&reduced));
        assert_ne!(indexed_boundary(&patch), indexed_boundary(&split));
        assert!(indexed_boundary(&[0, 1, 2, 0, 1, 3]).is_none());
        assert!(indexed_boundary(&[0, 1, 1]).is_none());
    }

    /// A sphere's radius.
    const RADIUS: f32 = 0.5;
    /// The second sphere's distance from the first.
    const DISTANCE: f32 = 3.0;
    /// The two spheres' errors.
    const ERRORS: [f32; 2] = [0.25, 0.125];

    #[test]
    fn the_merged_sphere_bounds_both_with_the_larger_error() {
        let a = LodSphere {
            center: [0.0; 3],
            radius: RADIUS,
            error: ERRORS[0],
        };
        let b = LodSphere {
            center: [DISTANCE, 0.0, 0.0],
            radius: RADIUS,
            error: ERRORS[1],
        };
        let merged = merge([a, b].into_iter());
        assert_eq!(merged.radius, (DISTANCE + RADIUS + RADIUS) / 2.0);
        assert_eq!(merged.center, [DISTANCE / 2.0, 0.0, 0.0]);
        assert_eq!(merged.error, ERRORS[0]);
        let inner = LodSphere { radius: 0.0, ..b };
        let outer = LodSphere {
            radius: DISTANCE,
            ..b
        };
        assert_eq!(merge([inner, outer].into_iter()).center, outer.center);
        assert_eq!(merge(std::iter::empty()), LodSphere::default());
    }
}
