//! Raycasts against convex hulls, heightfields, and triangle meshes.

use glam::Vec3;

use crate::constants::{DEGENERATE_LEN2, NEAR_ZERO};

use super::keep_closest_hit;

const DEGENERATE_EPS: f32 = DEGENERATE_LEN2;
const MIN_SEGMENT_LENGTH: f32 = NEAR_ZERO;
const BVH_STACK_CAP: usize = 64;
const HALF: f32 = 0.5;

/// [`crate::shape::ConvexHull`].
pub(super) fn ray_hull_hit(
    origin: Vec3,
    direction: Vec3,
    hull: &crate::shape::ConvexHull,
    max_dist: f32,
) -> Option<(f32, Vec3)> {
    const EPS: f32 = MIN_SEGMENT_LENGTH;
    let mut best: Option<(f32, Vec3)> = None;
    for f in &hull.faces {
        let (a, b, c) = (
            hull.vertices[f.0.index()],
            hull.vertices[f.1.index()],
            hull.vertices[f.2.index()],
        );
        let n = (b - a).cross(c - a);
        let denom = n.dot(direction);
        if denom.abs() < EPS {
            continue;
        }
        let t = n.dot(a - origin) / denom;
        if t < 0.0 || t > max_dist {
            continue;
        }
        let p = origin + direction * t;
        // Inside-triangle edge tests (same winding as the outward face).
        let e0 = b - a;
        let e1 = c - b;
        let e2 = a - c;
        if e0.cross(p - a).dot(n) < -EPS
            || e1.cross(p - b).dot(n) < -EPS
            || e2.cross(p - c).dot(n) < -EPS
        {
            continue;
        }
        let normal = if denom < 0.0 {
            n.normalize()
        } else {
            -n.normalize()
        };
        best = keep_closest_hit(best, Some((t, normal)));
    }
    best
}

/// Ray vs a heightfield (local frame): Amanatides–Woo DDA over the grid,
/// each visited cell tested as a solid column box (the union entry is the
/// minimum box entry — a point inside another box would contradict
/// minimality). Bounded walk, deterministic order.
pub(super) fn ray_heightfield_hit(
    origin: Vec3,
    direction: Vec3,
    hf: &crate::shape::Heightfield,
    max_dist: f32,
) -> Option<(f32, Vec3)> {
    // Canonical validity gate: legacy-constructed grids degrade to a miss
    // instead of walking garbage (see `Heightfield::try_height_at`).
    if !hf.is_valid() || max_dist < 0.0 {
        return None;
    }
    // Local grid coordinates (float cell indices).
    let to_cell = |x: f32, n: usize| x / hf.cell + (n - 1) as f32 * HALF;
    let mut cx = to_cell(origin.x, hf.cols).floor() as isize;
    let mut cz = to_cell(origin.z, hf.rows).floor() as isize;
    let step_x = if direction.x > 0.0 {
        1
    } else if direction.x < 0.0 {
        -1
    } else {
        0
    };
    let step_z = if direction.z > 0.0 {
        1
    } else if direction.z < 0.0 {
        -1
    } else {
        0
    };
    // Parametric distance to the next cell boundary per axis.
    let x_origin = -((hf.cols - 1) as f32) * HALF * hf.cell;
    let z_origin = -((hf.rows - 1) as f32) * HALF * hf.cell;
    let mut t_max_x = if step_x == 0 {
        f32::INFINITY
    } else {
        let boundary = x_origin + (if step_x > 0 { cx + 1 } else { cx }) as f32 * hf.cell;
        (boundary - origin.x) / direction.x
    };
    let mut t_max_z = if step_z == 0 {
        f32::INFINITY
    } else {
        let boundary = z_origin + (if step_z > 0 { cz + 1 } else { cz }) as f32 * hf.cell;
        (boundary - origin.z) / direction.z
    };
    let t_delta_x = if step_x == 0 {
        f32::INFINITY
    } else {
        (hf.cell / direction.x).abs()
    };
    let t_delta_z = if step_z == 0 {
        f32::INFINITY
    } else {
        (hf.cell / direction.z).abs()
    };
    let (y_min, _) = hf.height_range();
    // Bounded walk: at most one full grid diagonal plus margin.
    const HF_WALK_DIAG_MUL: usize = 4;
    const HF_WALK_MARGIN: usize = 8;
    let max_steps = HF_WALK_DIAG_MUL * (hf.rows + hf.cols) + HF_WALK_MARGIN;
    let mut best: Option<(f32, Vec3)> = None;
    // Degenerate ray (straight down the Y axis): a single cell owns the
    // whole walk — test it and return.
    if step_x == 0 && step_z == 0 {
        if cx >= 0 && cx < hf.cols as isize && cz >= 0 && cz < hf.rows as isize {
            let h = hf.heights[cz as usize * hf.cols + cx as usize].max(y_min);
            let bmin = Vec3::new(
                x_origin + cx as f32 * hf.cell,
                y_min,
                z_origin + cz as f32 * hf.cell,
            );
            let bmax = Vec3::new(bmin.x + hf.cell, h, bmin.z + hf.cell);
            return ray_aabb_hit(origin, direction, bmin, bmax, max_dist);
        }
        return None;
    }
    for _ in 0..max_steps {
        if cx >= 0 && cx < hf.cols as isize && cz >= 0 && cz < hf.rows as isize {
            let h = hf.heights[cz as usize * hf.cols + cx as usize].max(y_min);
            let bmin = Vec3::new(
                x_origin + cx as f32 * hf.cell,
                y_min,
                z_origin + cz as f32 * hf.cell,
            );
            let bmax = Vec3::new(bmin.x + hf.cell, h, bmin.z + hf.cell);
            if let Some((t, n)) = ray_aabb_hit(origin, direction, bmin, bmax, max_dist) {
                best = keep_closest_hit(best, Some((t, n)));
                // A hit nearer than the next cell boundary is final: later
                // cells start farther along the ray.
                if t <= t_max_x.min(t_max_z) {
                    break;
                }
            }
        }
        // Advance to the next cell.
        if t_max_x < t_max_z {
            if t_max_x > max_dist && best.is_some() {
                break;
            }
            cx += step_x;
            t_max_x += t_delta_x;
        } else {
            if t_max_z > max_dist && best.is_some() {
                break;
            }
            cz += step_z;
            t_max_z += t_delta_z;
        }
        if t_max_x > max_dist && t_max_z > max_dist {
            break;
        }
        if cx < -1 || cx > hf.cols as isize || cz < -1 || cz > hf.rows as isize {
            break;
        }
    }
    best
}

/// Ray vs a triangle mesh (local frame): BVH walk with slab pruning,
/// each surviving triangle tested with the hull face slab. Deterministic
/// leaf order; nearest hit wins.
pub(super) fn ray_trimesh_hit(
    origin: Vec3,
    direction: Vec3,
    mesh: &crate::shape::TriMesh,
    max_dist: f32,
) -> Option<(f32, Vec3)> {
    if mesh.tris.is_empty() || max_dist < 0.0 {
        return None;
    }
    let mut best: Option<(f32, Vec3)> = None;
    let mut limit = max_dist;
    let mut stack = [0u32; BVH_STACK_CAP];
    let mut len = 1usize;
    while len > 0 {
        len -= 1;
        let ni = stack[len] as usize;
        if ni >= mesh.nodes.len() {
            continue;
        }
        let node = &mesh.nodes[ni];
        // Slab prune: skip subtrees entered past the best hit so far.
        if ray_aabb_hit(origin, direction, node.min, node.max, limit).is_none() {
            continue;
        }
        if let Some((start, count)) = node.link.leaf_range() {
            let end = (start + count) as usize;
            for o in start as usize..end.min(mesh.order.len()) {
                let Some(t) = mesh.ordered_triangle(o) else {
                    continue;
                };
                let crate::shape::Shape::ConvexHull(hull) = &mesh.tris[t] else {
                    continue;
                };
                // Triangle verts are centroid-relative: shift the ray.
                let c = mesh.centroids[t];
                if let Some((d, n)) = ray_hull_hit(origin - c, direction, hull, limit)
                    && d < limit
                {
                    limit = d;
                    best = Some((d, n));
                }
            }
        } else if let Some((left, right)) = node.link.children() {
            if len + 2 > BVH_STACK_CAP {
                break; // Depth guard: keep the best hit so far.
            }
            // Near-first order is irrelevant for correctness (best-tracked
            // pruning); push right-then-left so left pops first.
            stack[len] = right;
            stack[len + 1] = left;
            len += 2;
        }
    }
    best
}

/// Ray vs an axis-aligned box given by corners (local frame). Returns
/// distance and the entry-face normal.
fn ray_aabb_hit(
    origin: Vec3,
    direction: Vec3,
    box_min: Vec3,
    box_max: Vec3,
    max_dist: f32,
) -> Option<(f32, Vec3)> {
    let mut near = 0.0f32;
    let mut far = max_dist;
    let mut normal = Vec3::X;
    for (o, d, mn, mx, neg, pos) in [
        (
            origin.x,
            direction.x,
            box_min.x,
            box_max.x,
            Vec3::NEG_X,
            Vec3::X,
        ),
        (
            origin.y,
            direction.y,
            box_min.y,
            box_max.y,
            Vec3::NEG_Y,
            Vec3::Y,
        ),
        (
            origin.z,
            direction.z,
            box_min.z,
            box_max.z,
            Vec3::NEG_Z,
            Vec3::Z,
        ),
    ] {
        if d.abs() <= DEGENERATE_EPS {
            if o < mn || o > mx {
                return None;
            }
            continue;
        }
        let (t0, t1, n0) = if d > 0.0 {
            ((mn - o) / d, (mx - o) / d, neg)
        } else {
            ((mx - o) / d, (mn - o) / d, pos)
        };
        if t0 > near {
            near = t0;
            normal = n0;
        }
        far = far.min(t1);
        if near > far {
            return None;
        }
    }
    Some((near, normal))
}
