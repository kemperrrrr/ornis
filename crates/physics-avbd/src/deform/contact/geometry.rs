//! Geometry kernels for the deformable contacts: a uniform spatial hash and
//! the closest-point oracles (point-triangle, segment-segment).

use glam::Vec3;
use rustc_hash::FxHashMap;

use super::{FlatParticle, ParticleRef};
use ornis_physics_core::constants::NEAR_ZERO;

/// Cell span per axis above which a primitive goes to the always-tested list
/// instead of flooding the hash.
const MAX_CELLS_PER_AXIS: i64 = 8;
/// Guard for the grid cell size: any positive value works, zero does not.
const MIN_CELL: f32 = 1e-6;
/// Spatial dimensions (the `Vec3` axis count, named for array lengths).
const DIMS: usize = 3;

/// Uniform spatial hash over integer cells with an always-tested overflow
/// list for primitives whose box spans too many cells.
pub(super) struct CellGrid {
    /// Cell edge length.
    cell: f32,
    /// Buckets by cell coordinate.
    buckets: FxHashMap<(i64, i64, i64), Vec<u32>>,
    /// Primitives tested against every query (huge or non-finite boxes).
    large: Vec<u32>,
}

impl CellGrid {
    /// Empty grid with the given cell size.
    pub(super) fn new(cell: f32) -> Self {
        Self {
            cell: cell.max(MIN_CELL),
            buckets: FxHashMap::default(),
            large: Vec::new(),
        }
    }

    /// Cell coordinate of one component.
    fn coord(&self, v: f32) -> i64 {
        (v / self.cell).floor() as i64
    }

    /// Cells covered by a box, or `None` when it spans too many.
    fn cells(&self, lo: Vec3, hi: Vec3) -> Option<[(i64, i64); DIMS]> {
        if !lo.is_finite() || !hi.is_finite() {
            return None;
        }
        let mut out = [(0i64, 0i64); DIMS];
        for (axis, slot) in out.iter_mut().enumerate() {
            let l = self.coord(lo[axis]);
            let h = self.coord(hi[axis]);
            if h.saturating_sub(l) >= MAX_CELLS_PER_AXIS {
                return None;
            }
            *slot = (l, h);
        }
        Some(out)
    }

    /// Insert primitive `id` with box `[lo, hi]`.
    pub(super) fn insert(&mut self, id: u32, lo: Vec3, hi: Vec3) {
        let Some(cells) = self.cells(lo, hi) else {
            self.large.push(id);
            return;
        };
        for key in cell_iter(cells) {
            self.buckets.entry(key).or_default().push(id);
        }
    }

    /// Append every primitive whose box may overlap `[lo, hi]` (a superset;
    /// the caller filters exactly and sorts for determinism).
    pub(super) fn query(&self, lo: Vec3, hi: Vec3, out: &mut Vec<u32>) {
        out.extend_from_slice(&self.large);
        match self.cells(lo, hi) {
            Some(cells) => {
                for key in cell_iter(cells) {
                    if let Some(bucket) = self.buckets.get(&key) {
                        out.extend_from_slice(bucket);
                    }
                }
            }
            // Non-finite or huge query: every bucket is a candidate.
            None => {
                for bucket in self.buckets.values() {
                    out.extend_from_slice(bucket);
                }
            }
        }
    }
}

/// Every cell coordinate of the inclusive box ranges, x-major.
fn cell_iter(cells: [(i64, i64); DIMS]) -> impl Iterator<Item = (i64, i64, i64)> {
    let [(lx, hx), (ly, hy), (lz, hz)] = cells;
    (lx..=hx).flat_map(move |x| (ly..=hy).flat_map(move |y| (lz..=hz).map(move |z| (x, y, z))))
}

/// `value < bound` with NaN rejected (the `!(a < b)` guard, spelled so it
/// stays obvious that incomparable values must not pass).
pub(super) fn within(value: f32, bound: f32) -> bool {
    value < bound
}

/// Closest point on a triangle to `p`, plus barycentric weights of the result.
pub(super) fn closest_point_triangle(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> (Vec3, [f32; 3]) {
    let ab = b - a;
    let ac = c - a;
    let ap = p - a;
    let d1 = ab.dot(ap);
    let d2 = ac.dot(ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return (a, [1.0, 0.0, 0.0]);
    }
    let bp = p - b;
    let d3 = ab.dot(bp);
    let d4 = ac.dot(bp);
    if d3 >= 0.0 && d4 <= d3 {
        return (b, [0.0, 1.0, 0.0]);
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        return (a + ab * v, [1.0 - v, v, 0.0]);
    }
    let cp = p - c;
    let d5 = ab.dot(cp);
    let d6 = ac.dot(cp);
    if d6 >= 0.0 && d5 <= d6 {
        return (c, [0.0, 0.0, 1.0]);
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6);
        return (a + ac * w, [1.0 - w, 0.0, w]);
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return (b + (c - b) * w, [0.0, 1.0 - w, w]);
    }
    let denom = 1.0 / (va + vb + vc);
    let v = vb * denom;
    let w = vc * denom;
    (a + ab * v + ac * w, [1.0 - v - w, v, w])
}

/// Closest points between two segments and their parameters `(s, t)`.
pub(super) fn closest_segment_segment(
    p1: Vec3,
    q1: Vec3,
    p2: Vec3,
    q2: Vec3,
) -> (Vec3, Vec3, f32, f32) {
    let d1 = q1 - p1;
    let d2 = q2 - p2;
    let r = p1 - p2;
    let a = d1.dot(d1);
    let e = d2.dot(d2);
    let f = d2.dot(r);
    let (s, t) = if a <= NEAR_ZERO {
        // First segment degenerates to a point.
        (
            0.0,
            if e <= NEAR_ZERO {
                0.0
            } else {
                (f / e).clamp(0.0, 1.0)
            },
        )
    } else {
        let c = d1.dot(r);
        if e <= NEAR_ZERO {
            // Second segment degenerates to a point.
            ((-c / a).clamp(0.0, 1.0), 0.0)
        } else {
            let b = d1.dot(d2);
            let denom = a * e - b * b;
            let s0 = if denom.abs() > NEAR_ZERO {
                ((b * f - c * e) / denom).clamp(0.0, 1.0)
            } else {
                0.0
            };
            clamp_segment_pair(s0, (b * s0 + f) / e, a, b, c)
        }
    };
    (p1 + d1 * s, p2 + d2 * t, s, t)
}

/// Clamp the unconstrained segment parameters to the second segment's
/// `[0, 1]` window, re-projecting onto the first.
fn clamp_segment_pair(s: f32, t: f32, a: f32, b: f32, c: f32) -> (f32, f32) {
    if t < 0.0 {
        ((-c / a).clamp(0.0, 1.0), 0.0)
    } else if t > 1.0 {
        (((b - c) / a).clamp(0.0, 1.0), 1.0)
    } else {
        (s, t)
    }
}

/// Flat roster index of a registry particle.
pub(super) fn flat_index(base: &[u32], r: ParticleRef) -> usize {
    base[r.body as usize] as usize + r.particle as usize
}

/// Canonical (lower, higher) id pair.
pub(super) fn flat_pair(a: u32, b: u32) -> (u32, u32) {
    (a.min(b), a.max(b))
}

/// Endpoint world positions of one edge.
pub(super) fn edge_points(flat: &[FlatParticle], base: &[u32], e: &[ParticleRef; 2]) -> [Vec3; 2] {
    [
        flat[flat_index(base, e[0])].pos,
        flat[flat_index(base, e[1])].pos,
    ]
}

/// Contact radius of one edge (the larger endpoint radius).
pub(super) fn edge_radius(flat: &[FlatParticle], base: &[u32], e: &[ParticleRef; 2]) -> f32 {
    e.iter()
        .map(|r| flat[flat_index(base, *r)].radius)
        .fold(0.0f32, f32::max)
}

/// Whether two edges may not collide: shared endpoint or topological
/// neighbours through an element.
pub(super) fn edges_related(
    base: &[u32],
    adjacent: &rustc_hash::FxHashSet<(u32, u32)>,
    a: &[ParticleRef; 2],
    b: &[ParticleRef; 2],
) -> bool {
    a.iter().any(|va| {
        b.iter().any(|vb| {
            va == vb
                || adjacent.contains(&flat_pair(
                    flat_index(base, *va) as u32,
                    flat_index(base, *vb) as u32,
                ))
        })
    })
}
