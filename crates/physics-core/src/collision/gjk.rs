//! GJK/EPA distance queries between convex shapes.
//!
//! Fallback narrow phase for pairs involving cylinder, cone and convex
//! hull: the analytic pairwise routines in `distance` cover
//! sphere/box/capsule only. GJK gives the separation (distance +
//! witnesses), EPA the penetration (normal + depth + witnesses) — together
//! they answer the [`GjkDistance`](crate::collision::gjk::GjkDistance) query the generic contact builder needs.
//! Heightfields never enter here (they are not convex; they collide
//! column-wise in `distance`).
//!
//! Determinism: fixed iteration caps (64 + 32), index-ordered simplex
//! reduction, exact predicates for skips (never tolerances on the hot
//! path), no hashing, no RNG. Degenerate cases (coincident witnesses,
//! exhausted budget) return best-effort values instead of panicking.

use glam::{Quat, Vec3};

use crate::constants::COINCIDENT_LEN2;
use crate::distance::ShapeRef;
use crate::shape::Shape;

/// Numerical zero for squared-length degeneracy guards: rim radial projections, enclosing-simplex gaps and EPA seed dedupe distances at or below this carry no direction (collapsed circle, straddling simplex, repeated support) — values are f32 dust on O(1) geometry, not features.
const DEGENERATE_EPS: f32 = 1e-12;
/// GJK support-progress tolerance (relative): a new Minkowski vertex must push past the current closest point by more than this fraction of its scale to count as progress — smaller advances are rim-circle zigzag, so the shapes are declared separated with the current weights instead of iterating forever.
const GJK_PROGRESS_EPS: f32 = 1e-6;
/// GJK zero-stall distance (m): a separated weight blend this short straddles the origin (the interior-segment trap, not a contact), so the query routes to EPA — reporting a zero-depth contact from here would disable positional correction and sink the pair.
const GJK_STALL_DIST: f32 = 1e-6;
/// Relative-volume tolerance for tetrahedron degeneracy: volumes below this fraction of the edge-length scale are flat (repeated or coplanar supports), so the inside test would coin-flip false enclosure for separated shapes — the reduction falls back to the best face without enclosing.
const TET_VOLUME_EPS: f32 = 1e-9;
/// EPA horizon strictness (m of plane distance): a face joins the visible set only past this — grazing faces stay sealed so the resealed fan keeps positive area instead of growing slivers that stall convergence.
/// Same value as `TET_VOLUME_EPS` with a different meaning (hull visibility, not simplex flatness), hence a separate const.
const EPA_VISIBLE_EPS: f32 = 1e-9;
/// Degenerate-growth cap for the EPA polytope (vertices): past this the expansion is zigzagging on curved features rather than converging, so the loop reports the best face so far instead of growing unbounded.
const EPA_MAX_VERTS: usize = 128;
/// Face cap for one EPA expansion. A non-disk visible set (degenerate
/// cylinder/box overlap) makes every directed edge look horizon-bound, so
/// the fan triples the face count each iteration and the twin search never
/// returns. Past this the best face so far is the answer.
const EPA_MAX_FACES: usize = 64;
/// GJK/EPA simplex capacity (tetrahedron = 4 Minkowski vertices).
const SIMPLEX_CAPACITY: usize = 4;
/// Vertices per EPA/simplex face (triangle).
const FACE_VERTS: usize = 3;

/// Separation/depth query result: surface distance (negative =
/// penetration), the contact normal (first shape toward the second), and
/// one witness point on each shape. The normal always comes from the
/// resolving query (GJK witness axis when separated, EPA face normal when
/// overlapping) — never rebuilt from the witnesses downstream, because
/// degenerate blends point sideways while the plane is right.
#[derive(Clone, Copy, Debug)]
pub struct GjkDistance {
    /// Surface-to-surface distance (negative when overlapping).
    pub dist: f32,
    /// Contact normal: from the first shape toward the second.
    pub normal: Vec3,
    /// Witness on the first shape.
    pub point_a: Vec3,
    /// Witness on the second shape.
    pub point_b: Vec3,
}

/// Support point of a convex shape in world direction `dir` (farthest
/// point along `dir`). Closed forms per shape; hulls scan vertices in
/// index order (first maximum wins — deterministic). Compounds take the
/// farthest child support (deterministic child order); rounded shapes
/// offset the inner support along `dir`.
fn support_sphere(pos: Vec3, radius: f32, dir: Vec3) -> Vec3 {
    pos + dir.normalize_or(Vec3::X) * radius
}

fn support_box(pos: Vec3, rot: Quat, half_extents: Vec3, dir: Vec3) -> Vec3 {
    let local = rot.conjugate() * dir;
    let s = Vec3::new(
        if local.x >= 0.0 { 1.0 } else { -1.0 },
        if local.y >= 0.0 { 1.0 } else { -1.0 },
        if local.z >= 0.0 { 1.0 } else { -1.0 },
    );
    pos + rot * (half_extents * s)
}

fn support_capsule(pos: Vec3, rot: Quat, radius: f32, half_height: f32, dir: Vec3) -> Vec3 {
    let axis = rot * Vec3::Y;
    let tip = if dir.dot(axis) >= 0.0 { axis } else { -axis } * half_height;
    pos + tip + dir.normalize_or(Vec3::X) * radius
}

fn support_cylinder(pos: Vec3, rot: Quat, radius: f32, half_height: f32, dir: Vec3) -> Vec3 {
    let axis = rot * Vec3::Y;
    let along = dir.dot(axis);
    let cap = axis
        * if along >= 0.0 {
            half_height
        } else {
            -half_height
        };
    let radial = dir - axis * along;
    let rim = if radial.length_squared() > DEGENERATE_EPS {
        radial.normalize() * radius
    } else {
        Vec3::ZERO
    };
    pos + cap + rim
}

fn support_cone(pos: Vec3, rot: Quat, radius: f32, half_height: f32, dir: Vec3) -> Vec3 {
    let axis = rot * Vec3::Y;
    let apex = pos + axis * half_height;
    let base = pos - axis * half_height;
    let along = dir.dot(axis);
    let radial = dir - axis * along;
    let rim = if radial.length_squared() > DEGENERATE_EPS {
        base + radial.normalize() * radius
    } else {
        base
    };
    if dir.dot(apex) >= dir.dot(rim) {
        apex
    } else {
        rim
    }
}

fn support_hull(pos: Vec3, rot: Quat, vertices: &[Vec3], dir: Vec3) -> Vec3 {
    let mut best = pos;
    let mut best_d = f32::MIN;
    for v in vertices {
        let w = pos + rot * *v;
        let d = w.dot(dir);
        if d > best_d {
            best_d = d;
            best = w;
        }
    }
    best
}

fn pick_farthest(best: (Vec3, f32), candidate: Vec3, dir: Vec3) -> (Vec3, f32) {
    let d = candidate.dot(dir);
    if d > best.1 { (candidate, d) } else { best }
}

fn support_compound(
    pos: Vec3,
    rot: Quat,
    shapes: &[(Shape, crate::shape::Pose)],
    dir: Vec3,
) -> Vec3 {
    shapes
        .iter()
        .fold((pos, f32::MIN), |best, (child, pose)| {
            let s = support(child, pos + rot * pose.position, pose.world_rot(rot), dir);
            pick_farthest(best, s, dir)
        })
        .0
}

fn offset_along(point: Vec3, dir: Vec3, border_radius: f32) -> Vec3 {
    point + dir.normalize_or(Vec3::X) * border_radius
}

fn support_round(pos: Vec3, rot: Quat, inner: &Shape, border_radius: f32, dir: Vec3) -> Vec3 {
    offset_along(support(inner, pos, rot, dir), dir, border_radius)
}

fn support_unsupported(pos: Vec3, msg: &str) -> Vec3 {
    debug_assert!(false, "{msg}");
    pos
}

/// Convex support point of `shape` in world direction `dir`.
pub fn support(shape: &Shape, pos: Vec3, rot: Quat, dir: Vec3) -> Vec3 {
    match shape {
        Shape::Sphere { radius } => support_sphere(pos, *radius, dir),
        Shape::Box { half_extents } => support_box(pos, rot, *half_extents, dir),
        Shape::Capsule {
            radius,
            half_height,
        } => support_capsule(pos, rot, *radius, *half_height, dir),
        Shape::Cylinder {
            radius,
            half_height,
        } => support_cylinder(pos, rot, *radius, *half_height, dir),
        Shape::Cone {
            radius,
            half_height,
        } => support_cone(pos, rot, *radius, *half_height, dir),
        Shape::ConvexHull(hull) => support_hull(pos, rot, &hull.vertices, dir),
        Shape::Heightfield(_) => support_unsupported(pos, "heightfield has no support function"),
        Shape::TriMesh(_) => support_unsupported(pos, "mesh has no support function"),
        Shape::Compound { shapes } => support_compound(pos, rot, shapes, dir),
        Shape::Round {
            inner,
            border_radius,
        } => support_round(pos, rot, inner, *border_radius, dir),
        Shape::HalfSpace { .. } => support_unsupported(pos, "half-space has no support function"),
    }
}

/// One Minkowski-difference vertex with its two witness preimages.
#[derive(Clone, Copy)]
struct SVertex {
    /// `sa - sb`.
    v: Vec3,
    /// Support point on A.
    sa: Vec3,
    /// Support point on B.
    sb: Vec3,
}

impl SVertex {
    fn from_pair(sa: Vec3, sb: Vec3) -> Self {
        Self { v: sa - sb, sa, sb }
    }
}

/// Minkowski support along `dir` with witnesses.
fn minkowski(a: ShapeRef, b: ShapeRef, dir: Vec3) -> SVertex {
    let sa = support(a.shape, a.pos, a.rot, dir);
    let sb = support(b.shape, b.pos, b.rot, -dir);
    SVertex::from_pair(sa, sb)
}

/// Closest point on segment [p, q] to the origin with barycentric weights
/// (wp, wq) for (p, q).
fn closest_segment(p: Vec3, q: Vec3) -> (Vec3, f32, f32) {
    let pq = q - p;
    let len_sq = pq.length_squared();
    if len_sq < COINCIDENT_LEN2 {
        return (p, 1.0, 0.0);
    }
    let t = (-p.dot(pq) / len_sq).clamp(0.0, 1.0);
    (p + pq * t, 1.0 - t, t)
}

/// Closest point on triangle (a, b, c) to the origin with barycentric
/// weights (Ericson, RTCD §5.1.5 — Voronoi regions, exact predicates).
pub fn closest_triangle(a: Vec3, b: Vec3, c: Vec3) -> (Vec3, f32, f32, f32) {
    let ab = b - a;
    let ac = c - a;
    let ap = -a;
    let d1 = ab.dot(ap);
    let d2 = ac.dot(ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return (a, 1.0, 0.0, 0.0);
    }
    let bp = -b;
    let d3 = ab.dot(bp);
    let d4 = ac.dot(bp);
    if d3 >= 0.0 && d4 <= d3 {
        return (b, 0.0, 1.0, 0.0);
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        return (a + ab * v, 1.0 - v, v, 0.0);
    }
    let cp = -c;
    let d5 = ab.dot(cp);
    let d6 = ac.dot(cp);
    if d6 >= 0.0 && d5 <= d6 {
        return (c, 0.0, 0.0, 1.0);
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6);
        return (a + ac * w, 1.0 - w, 0.0, w);
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return (b + (c - b) * w, 0.0, 1.0 - w, w);
    }
    // Inside face region: barycentric via (va, vb, vc).
    let denom = 1.0 / (va + vb + vc);
    let v = vb * denom;
    let w = vc * denom;
    (a + ab * v + ac * w, 1.0 - v - w, v, w)
}

/// GJK distance: separation between two convex shapes with witnesses.
/// Returns `None` when the origin is enclosed (penetration — hand over to
/// EPA) or on a degenerate simplex. Fixed 64-iteration cap: curved
/// closest features (rim circles) zigzag before settling.
struct GjkState {
    simplex: [SVertex; SIMPLEX_CAPACITY],
    count: usize,
    weights: [f32; SIMPLEX_CAPACITY],
    closest: Vec3,
}

fn initial_gjk_dir(a_pos: Vec3, b_pos: Vec3) -> Vec3 {
    let dir = a_pos - b_pos;
    if dir.length_squared() < COINCIDENT_LEN2 {
        Vec3::X
    } else {
        dir
    }
}

impl GjkState {
    fn new(first: SVertex) -> Self {
        Self {
            simplex: [first; SIMPLEX_CAPACITY],
            count: 1,
            weights: [1.0, 0.0, 0.0, 0.0],
            closest: first.v,
        }
    }

    fn initial_touch(&self, a_pos: Vec3, b_pos: Vec3) -> Option<GjkDistance> {
        if self.closest.length_squared() < COINCIDENT_LEN2 {
            Some(GjkDistance {
                dist: 0.0,
                normal: (b_pos - a_pos).normalize_or(Vec3::Y),
                point_a: self.simplex[0].sa,
                point_b: self.simplex[0].sb,
            })
        } else {
            None
        }
    }

    fn search_dir(&self) -> Vec3 {
        -self.closest
    }

    fn blend_witnesses(&self) -> (Vec3, Vec3) {
        let (mut pa, mut pb) = (Vec3::ZERO, Vec3::ZERO);
        for i in 0..self.count {
            pa += self.simplex[i].sa * self.weights[i];
            pb += self.simplex[i].sb * self.weights[i];
        }
        (pa, pb)
    }

    fn check_stalled(
        &self,
        w: SVertex,
        dir: Vec3,
        a_pos: Vec3,
        b_pos: Vec3,
    ) -> Option<Option<GjkDistance>> {
        if w.v.dot(dir) - self.closest.dot(dir)
            <= GJK_PROGRESS_EPS * self.closest.length_squared().max(1.0)
        {
            let (pa, pb) = self.blend_witnesses();
            let delta = pa - pb;
            if delta.length() <= GJK_STALL_DIST {
                Some(None)
            } else {
                Some(Some(GjkDistance {
                    dist: delta.length(),
                    normal: delta.normalize_or((b_pos - a_pos).normalize_or(Vec3::Y)),
                    point_a: pa,
                    point_b: pb,
                }))
            }
        } else {
            None
        }
    }

    fn push(&mut self, w: SVertex) {
        self.simplex[self.count] = w;
        self.count += 1;
    }

    fn apply_reduction(
        &mut self,
        next: Vec3,
        reduced: [bool; SIMPLEX_CAPACITY],
        wts: [f32; SIMPLEX_CAPACITY],
    ) -> bool {
        let mut next_count = 0;
        for (i, &keep) in reduced.iter().enumerate() {
            if keep {
                self.simplex[next_count] = self.simplex[i];
                self.weights[next_count] = wts[i];
                next_count += 1;
            }
        }
        self.count = next_count;
        if self.count == 0 || next.length_squared() <= DEGENERATE_EPS {
            return false;
        }
        self.closest = next;
        true
    }

    fn finish_exhausted(&self, a_pos: Vec3, b_pos: Vec3) -> GjkDistance {
        let (pa, pb) = self.blend_witnesses();
        let delta = pa - pb;
        GjkDistance {
            dist: delta.length(),
            normal: delta.normalize_or((b_pos - a_pos).normalize_or(Vec3::Y)),
            point_a: pa,
            point_b: pb,
        }
    }
}

fn gjk_step(
    mut state: GjkState,
    a: ShapeRef,
    b: ShapeRef,
) -> std::ops::ControlFlow<Option<GjkDistance>, GjkState> {
    let dir = state.search_dir();
    let w = minkowski(a, b, dir);
    match state.check_stalled(w, dir, a.pos, b.pos) {
        Some(done) => std::ops::ControlFlow::Break(done),
        None => {
            state.push(w);
            let (next, reduced, wts) = reduce_simplex(&state.simplex[..state.count]);
            match state.apply_reduction(next, reduced, wts) {
                true => std::ops::ControlFlow::Continue(state),
                false => std::ops::ControlFlow::Break(None),
            }
        }
    }
}

fn gjk_separated(a: ShapeRef, b: ShapeRef) -> Option<GjkDistance> {
    const MAX_ITERS: usize = 64;
    let first = minkowski(a, b, initial_gjk_dir(a.pos, b.pos));
    let state = GjkState::new(first);
    match state.initial_touch(a.pos, b.pos) {
        Some(hit) => Some(hit),
        None => match (0..MAX_ITERS).try_fold(state, |st, _| gjk_step(st, a, b)) {
            std::ops::ControlFlow::Break(done) => done,
            std::ops::ControlFlow::Continue(st) => Some(st.finish_exhausted(a.pos, b.pos)),
        },
    }
}

/// Reduce a 2–4 point simplex to the sub-simplex closest to the origin.
/// Returns the closest point, a keep-mask, and barycentric weights aligned
/// with the input order. A 4-point simplex enclosing the origin reduces to
/// nothing (empty mask = penetration signal).
fn reduce_simplex(s: &[SVertex]) -> (Vec3, [bool; SIMPLEX_CAPACITY], [f32; SIMPLEX_CAPACITY]) {
    match s.len() {
        1 => (s[0].v, [true, false, false, false], [1.0, 0.0, 0.0, 0.0]),
        2 => {
            let (p, wa, wb) = closest_segment(s[0].v, s[1].v);
            let keep = [wa > 0.0, wb > 0.0, false, false];
            (p, keep, [wa, wb, 0.0, 0.0])
        }
        FACE_VERTS => {
            let (p, wa, wb, wc) = closest_triangle(s[0].v, s[1].v, s[2].v);
            let keep = [wa > 0.0, wb > 0.0, wc > 0.0, false];
            (p, keep, [wa, wb, wc, 0.0])
        }
        _ => reduce_tetra(s),
    }
}

/// Tetrahedron reduction: the closest of the four faces (each tested with
/// outward orientation) wins; an origin strictly inside all four means
/// penetration (empty mask). Barycentrics map back to tet vertices.
fn reduce_tetra(s: &[SVertex]) -> (Vec3, [bool; SIMPLEX_CAPACITY], [f32; SIMPLEX_CAPACITY]) {
    // Degenerate tetra (flat: repeated or coplanar supports): volume ~ 0
    // makes the inside test a coin flip and reports false enclosure for
    // separated shapes. Fall back to the best face without enclosing.
    let e1 = s[1].v - s[0].v;
    let e2 = s[2].v - s[0].v;
    let e3 = s[3].v - s[0].v;
    let vol = e1.dot(e2.cross(e3)).abs();
    let scale = e1.length() * e2.length() * e3.length();
    if vol <= TET_VOLUME_EPS * scale.max(COINCIDENT_LEN2) {
        /// Degenerate-tetra face index triples (vertex order into `s`).
        const DEG_FACES: [(usize, usize, usize); SIMPLEX_CAPACITY] =
            [(0, 1, 2), (0, 1, 3), (0, 2, 3), (1, 2, 3)];
        let mut best: Option<(Vec3, f32, [f32; SIMPLEX_CAPACITY])> = None;
        for (a, b, c) in DEG_FACES {
            let (p, wa, wb, wc) = closest_triangle(s[a].v, s[b].v, s[c].v);
            let gap = p.length();
            if best.is_none_or(|(_, g, _)| gap < g) {
                let mut w = [0.0f32; SIMPLEX_CAPACITY];
                w[a] = wa;
                w[b] = wb;
                w[c] = wc;
                best = Some((p, gap, w));
            }
        }
        let (p, _, w) = best.unwrap_or((Vec3::ZERO, 0.0, [0.0; SIMPLEX_CAPACITY]));
        let keep = [w[0] > 0.0, w[1] > 0.0, w[2] > 0.0, w[3] > 0.0];
        return (p, keep, w);
    }
    // Faces with outward winding checked both ways; the split below keeps
    // the face whose plane separates the origin with the smallest gap.
    const FACES: [(usize, usize, usize, usize); SIMPLEX_CAPACITY] =
        [(0, 1, 2, 3), (0, 3, 1, 2), (0, 2, 3, 1), (1, 3, 2, 0)];
    let mut best: Option<(Vec3, f32, [f32; SIMPLEX_CAPACITY])> = None;
    for (a, b, c, _apex) in FACES {
        let (p, wa, wb, wc) = closest_triangle(s[a].v, s[b].v, s[c].v);
        let gap = p.length();
        let better = best.is_none_or(|(_, g, _)| gap < g);
        if better {
            let mut w = [0.0f32; SIMPLEX_CAPACITY];
            w[a] = wa;
            w[b] = wb;
            w[c] = wc;
            best = Some((p, gap, w));
        }
    }
    let (p, _, w) = best.unwrap_or((Vec3::ZERO, 0.0, [0.0; SIMPLEX_CAPACITY]));
    // Inside test: origin strictly behind every face plane means enclosed.
    // Reuse the gap: if the closest face still contains the origin in its
    // Voronoi interior AND all four face distances are ~0, the tet holds
    // the origin. Cheaper exact check: all four signed face distances <= 0.
    let mut inside = true;
    for (a, b, c, apex) in FACES {
        let n = (s[b].v - s[a].v).cross(s[c].v - s[a].v);
        // Orient outward (away from the apex vertex).
        let n = if n.dot(s[apex].v - s[a].v) > 0.0 {
            -n
        } else {
            n
        };
        // Origin beyond the outward face plane (n·(0 - a) > 0) means
        // strictly outside this face: not enclosed.
        if n.dot(-s[a].v) > 0.0 {
            inside = false;
            break;
        }
    }
    if inside {
        return (
            Vec3::ZERO,
            [false; SIMPLEX_CAPACITY],
            [0.0; SIMPLEX_CAPACITY],
        );
    }
    let keep = [w[0] > 0.0, w[1] > 0.0, w[2] > 0.0, w[3] > 0.0];
    (p, keep, w)
}

/// EPA penetration query from an enclosing tetrahedron: expands the
/// polytope toward the closest face until the support converges. Returns
/// (depth, normal toward B, witness_a, witness_b). Fixed 32-iteration cap;
/// degenerates return a zero-depth contact instead of panicking.
struct EpaPolytope {
    verts: Vec<SVertex>,
    faces: Vec<[usize; FACE_VERTS]>,
    best: (f32, Vec3, Vec3, Vec3),
}

struct ClosestFace {
    index: usize,
    dist: f32,
    normal: Vec3,
}

impl EpaPolytope {
    fn new(tet: [SVertex; SIMPLEX_CAPACITY], a_pos: Vec3, b_pos: Vec3) -> Self {
        let verts: Vec<SVertex> = tet.into_iter().collect();
        let mut faces: Vec<[usize; FACE_VERTS]> = vec![[0, 2, 1], [0, 3, 2], [0, 1, 3], [1, 2, 3]];
        for f in faces.iter_mut() {
            let n = (verts[f[1]].v - verts[f[0]].v).cross(verts[f[2]].v - verts[f[0]].v);
            let apex = (0..verts.len()).find(|i| *i != f[0] && *i != f[1] && *i != f[2]);
            if let Some(ai) = apex
                && n.dot(verts[ai].v - verts[f[0]].v) > 0.0
            {
                f.swap(1, 2);
            }
        }
        Self {
            verts,
            faces,
            best: (0.0, Vec3::X, a_pos, b_pos),
        }
    }

    fn closest_face(&self) -> Option<ClosestFace> {
        if self.faces.is_empty() || self.faces.len() > EPA_MAX_FACES {
            return None;
        }
        let mut bi = 0usize;
        let mut bdist = f32::MAX;
        let mut bnormal = Vec3::X;
        for (i, f) in self.faces.iter().enumerate() {
            let n = (self.verts[f[1]].v - self.verts[f[0]].v)
                .cross(self.verts[f[2]].v - self.verts[f[0]].v);
            let len = n.length();
            if len < COINCIDENT_LEN2 {
                continue;
            }
            let n = n / len;
            let d = n.dot(self.verts[f[0]].v);
            if d < bdist {
                bdist = d;
                bnormal = n;
                bi = i;
            }
        }
        Some(ClosestFace {
            index: bi,
            dist: bdist,
            normal: bnormal,
        })
    }

    fn is_converged(face: &ClosestFace, w: SVertex) -> bool {
        const EPS: f32 = 1e-6;
        w.v.dot(face.normal) - face.dist <= EPS * face.dist.max(1.0)
    }

    fn face_vertices(&self, face_idx: usize) -> (SVertex, SVertex, SVertex) {
        let f = self.faces[face_idx];
        (self.verts[f[0]], self.verts[f[1]], self.verts[f[2]])
    }

    fn blend_face(
        v0: SVertex,
        v1: SVertex,
        v2: SVertex,
        dist: f32,
        normal: Vec3,
        weights: (Vec3, f32, f32, f32),
    ) -> (f32, Vec3, Vec3, Vec3) {
        let (_, wa, wb, wc) = weights;
        let pa = v0.sa * wa + v1.sa * wb + v2.sa * wc;
        let pb = v0.sb * wa + v1.sb * wb + v2.sb * wc;
        (dist.max(0.0), normal, pa, pb)
    }

    fn expand(&mut self, face: &ClosestFace, w: SVertex, a_pos: Vec3, b_pos: Vec3) -> bool {
        let mut visible = vec![false; self.faces.len()];
        for (i, f) in self.faces.iter().enumerate() {
            let n = (self.verts[f[1]].v - self.verts[f[0]].v)
                .cross(self.verts[f[2]].v - self.verts[f[0]].v);
            let len = n.length();
            if len < COINCIDENT_LEN2 {
                continue;
            }
            if (n / len).dot(w.v - self.verts[f[0]].v) > EPA_VISIBLE_EPS {
                visible[i] = true;
            }
        }
        let mut edges: Vec<(usize, usize)> = Vec::new();
        for (i, f) in self.faces.iter().enumerate() {
            if !visible[i] {
                continue;
            }
            for e in 0..FACE_VERTS {
                edges.push((f[e], f[(e + 1) % FACE_VERTS]));
            }
        }
        let mut horizon: Vec<(usize, usize)> = Vec::new();
        for &e in &edges {
            let twin = edges.iter().filter(|&&o| o.0 == e.1 && o.1 == e.0).count();
            if twin == 0 {
                horizon.push(e);
            }
        }
        if face.dist < f32::MAX {
            self.best = (face.dist.max(0.0), face.normal, a_pos, b_pos);
        }
        if horizon.len() > self.faces.len() {
            return false;
        }
        let mut kept: Vec<[usize; FACE_VERTS]> =
            Vec::with_capacity(self.faces.len() + horizon.len());
        for (i, f) in self.faces.drain(..).enumerate() {
            if !visible[i] {
                kept.push(f);
            }
        }
        self.faces = kept;
        let wi = self.verts.len();
        self.verts.push(w);
        for (e0, e1) in horizon {
            self.faces.push([e0, e1, wi]);
        }
        let centroid = self.verts.iter().fold(Vec3::ZERO, |s, v| s + v.v) / self.verts.len() as f32;
        for f in self.faces.iter_mut() {
            let n = (self.verts[f[1]].v - self.verts[f[0]].v)
                .cross(self.verts[f[2]].v - self.verts[f[0]].v);
            if n.dot(centroid - self.verts[f[0]].v) > 0.0 {
                f.swap(1, 2);
            }
        }
        self.verts.len() <= EPA_MAX_VERTS
    }
}

fn epa_converged_result(poly: &EpaPolytope, face: &ClosestFace) -> (f32, Vec3, Vec3, Vec3) {
    let (v0, v1, v2) = poly.face_vertices(face.index);
    let weights = closest_triangle(v0.v, v1.v, v2.v);
    EpaPolytope::blend_face(v0, v1, v2, face.dist, face.normal, weights)
}

fn epa_step(
    mut poly: EpaPolytope,
    a: ShapeRef,
    b: ShapeRef,
) -> std::ops::ControlFlow<(f32, Vec3, Vec3, Vec3), EpaPolytope> {
    match poly.closest_face() {
        None => std::ops::ControlFlow::Break(poly.best),
        Some(face) => {
            let w = minkowski(a, b, face.normal);
            match EpaPolytope::is_converged(&face, w) {
                true => std::ops::ControlFlow::Break(epa_converged_result(&poly, &face)),
                false => match poly.expand(&face, w, a.pos, b.pos) {
                    true => std::ops::ControlFlow::Continue(poly),
                    false => std::ops::ControlFlow::Break(poly.best),
                },
            }
        }
    }
}

fn epa(a: ShapeRef, b: ShapeRef, tet: [SVertex; SIMPLEX_CAPACITY]) -> (f32, Vec3, Vec3, Vec3) {
    const MAX_ITERS: usize = 32;
    let poly = EpaPolytope::new(tet, a.pos, b.pos);
    match (0..MAX_ITERS).try_fold(poly, |p, _| epa_step(p, a, b)) {
        std::ops::ControlFlow::Break(result) => result,
        std::ops::ControlFlow::Continue(p) => p.best,
    }
}

fn push_unique_tet_vertex(
    (mut tet, mut found): ([SVertex; SIMPLEX_CAPACITY], usize),
    w: SVertex,
) -> ([SVertex; SIMPLEX_CAPACITY], usize) {
    if found < SIMPLEX_CAPACITY
        && (0..found).all(|i| (tet[i].v - w.v).length_squared() > DEGENERATE_EPS)
    {
        tet[found] = w;
        found += 1;
    }
    (tet, found)
}

fn sample_epa_tet(a: ShapeRef, b: ShapeRef) -> Option<[SVertex; SIMPLEX_CAPACITY]> {
    const DIRS: [Vec3; 6] = [
        Vec3::X,
        Vec3::NEG_X,
        Vec3::Y,
        Vec3::NEG_Y,
        Vec3::Z,
        Vec3::NEG_Z,
    ];
    let init = [minkowski(a, b, Vec3::X); SIMPLEX_CAPACITY];
    let (tet, found) = DIRS.into_iter().fold((init, 0usize), |acc, d| {
        push_unique_tet_vertex(acc, minkowski(a, b, d))
    });
    (found == SIMPLEX_CAPACITY).then_some(tet)
}

fn degenerate_penetration(a_pos: Vec3, b_pos: Vec3) -> GjkDistance {
    GjkDistance {
        dist: 0.0,
        normal: (b_pos - a_pos).normalize_or(Vec3::Y),
        point_a: a_pos,
        point_b: b_pos,
    }
}

fn penetration_from_epa((depth, normal, point_a, point_b): (f32, Vec3, Vec3, Vec3)) -> GjkDistance {
    GjkDistance {
        dist: -depth,
        normal,
        point_a,
        point_b,
    }
}

fn resolve_penetration(a: ShapeRef, b: ShapeRef) -> GjkDistance {
    match sample_epa_tet(a, b) {
        Some(tet) => penetration_from_epa(epa(a, b, tet)),
        None => degenerate_penetration(a.pos, b.pos),
    }
}

/// Full convex query: GJK separation, EPA penetration. Both shapes must be
/// convex (never a heightfield — the dispatcher guarantees it).
pub fn convex_distance(a: ShapeRef, b: ShapeRef) -> GjkDistance {
    gjk_separated(a, b).unwrap_or_else(|| resolve_penetration(a, b))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shape::{ConvexHull, Heightfield};

    const EPS: f32 = 1e-4;

    fn hull_cube() -> Shape {
        let mut verts = Vec::new();
        for &x in &[-1.0f32, 1.0] {
            for &y in &[-1.0f32, 1.0] {
                for &z in &[-1.0f32, 1.0] {
                    verts.push(Vec3::new(x, y, z));
                }
            }
        }
        Shape::ConvexHull(ConvexHull::from_vertices(verts).expect("valid test hull"))
    }

    #[test]
    fn gjk_sphere_vs_cylinder_separation() {
        let sphere = Shape::Sphere { radius: 1.0 };
        let cyl = Shape::Cylinder {
            radius: 1.0,
            half_height: 1.0,
        };
        let d = convex_distance(
            ShapeRef {
                shape: &sphere,
                pos: Vec3::new(4.0, 0.0, 0.0),
                rot: Quat::IDENTITY,
            },
            ShapeRef {
                shape: &cyl,
                pos: Vec3::ZERO,
                rot: Quat::IDENTITY,
            },
        );
        // Sphere surface at x=3, cylinder rim at x=1: gap 2.
        assert!((d.dist - 2.0).abs() < EPS, "gap, got {}", d.dist);
        // Witness tolerance 1e-3, not EPS: the wall point (1,0,0) is a
        // 50/50 blend of the two rim-circle supports, and GJK weight
        // settling has a slow linear tail. The residual is purely
        // tangential (both witnesses shift together), so the contact
        // normal stays exact — zero physics impact.
        assert!(
            (d.point_a - Vec3::new(3.0, 0.0, 0.0)).length() < 1e-3,
            "pa={} pb={}",
            d.point_a,
            d.point_b
        );
        assert!(
            (d.point_b - Vec3::new(1.0, 0.0, 0.0)).length() < 1e-3,
            "pb={}",
            d.point_b
        );
    }

    /// Regression: a tetrahedron vertex buried 0.4 deep in a box must
    /// report penetration (negative distance), not a stalled separation.
    /// The tetra reduction's inside test once had its sign inverted, so
    /// GJK never saw enclosure: the loop kept discarding the improving
    /// vertex and returned a false gap from the iteration budget.
    #[test]
    fn gjk_tetra_vertex_buried_reports_penetration() {
        let tetra = Shape::ConvexHull(
            ConvexHull::from_vertices(vec![
                Vec3::new(1.0, 0.0, -1.0 / 2.0f32.sqrt()),
                Vec3::new(-1.0, 0.0, -1.0 / 2.0f32.sqrt()),
                Vec3::new(0.0, 1.0, 1.0 / 2.0f32.sqrt()),
                Vec3::new(0.0, -1.0, 1.0 / 2.0f32.sqrt()),
            ])
            .expect("valid test tetra"),
        );
        let floor = Shape::Box {
            half_extents: Vec3::new(5.0, 0.5, 5.0),
        };
        let d = convex_distance(
            ShapeRef {
                shape: &floor,
                pos: Vec3::new(0.0, -0.5, 0.0),
                rot: Quat::IDENTITY,
            },
            ShapeRef {
                shape: &tetra,
                pos: Vec3::new(0.0, 0.6, 0.0),
                rot: Quat::IDENTITY,
            },
        );
        // Vertex (0,-0.4,0.707) is 0.4 below the floor top: exact depth.
        assert!(
            (d.dist + 0.4).abs() < 1e-3,
            "dist={} n={}",
            d.dist,
            d.normal
        );
        // Contact normal runs floor toward tetra (up).
        assert!(d.normal.dot(Vec3::Y) > 0.999, "n={}", d.normal);
    }

    #[test]
    fn gjk_cube_hull_matches_box_oracle() {
        // A hull of the unit-cube corners must agree with the analytic box
        // distance to within GJK tolerance.
        let hull = hull_cube();
        let other = Shape::Sphere { radius: 0.5 };
        let d = convex_distance(
            ShapeRef {
                shape: &hull,
                pos: Vec3::ZERO,
                rot: Quat::IDENTITY,
            },
            ShapeRef {
                shape: &other,
                pos: Vec3::new(3.0, 0.0, 0.0),
                rot: Quat::IDENTITY,
            },
        );
        // Cube face at x=1, sphere surface at 2.5: gap 1.5.
        assert!((d.dist - 1.5).abs() < 1e-3, "gap, got {}", d.dist);
    }

    #[test]
    fn epa_reports_box_box_penetration() {
        let a = Shape::Box {
            half_extents: Vec3::splat(1.0),
        };
        let b = Shape::Box {
            half_extents: Vec3::splat(1.0),
        };
        let d = convex_distance(
            ShapeRef {
                shape: &a,
                pos: Vec3::ZERO,
                rot: Quat::IDENTITY,
            },
            ShapeRef {
                shape: &b,
                pos: Vec3::new(1.5, 0.0, 0.0),
                rot: Quat::IDENTITY,
            },
        );
        // 0.5 penetration along x.
        assert!(d.dist < 0.0, "must report overlap, got {}", d.dist);
        assert!((d.dist + 0.5).abs() < 1e-3, "depth, got {}", d.dist);
    }

    /// Cylinder resting through a box used to never return: a non-disk
    /// visible set made every edge look horizon-bound, and the face fan
    /// tripled until the twin scan did not finish. The query must come
    /// back with a finite penetration.
    #[test]
    fn epa_cylinder_box_overlap_returns() {
        let box_shape = Shape::Box {
            half_extents: Vec3::splat(0.5),
        };
        let cylinder = Shape::Cylinder {
            radius: 0.5,
            half_height: 0.5,
        };
        let d = convex_distance(
            ShapeRef {
                shape: &box_shape,
                pos: Vec3::new(-4.7e-5, 0.453, 2.6e-6),
                rot: Quat::IDENTITY,
            },
            ShapeRef {
                shape: &cylinder,
                pos: Vec3::new(6.3e-7, 1.414, -1.2e-8),
                rot: Quat::IDENTITY,
            },
        );
        assert!(
            d.dist.is_finite() && d.normal.is_finite(),
            "non-finite dist {} n {}",
            d.dist,
            d.normal
        );
        assert!(
            d.dist < 0.0,
            "sinking cylinder/box must penetrate, dist {}",
            d.dist
        );
        assert!(
            d.normal.dot(Vec3::Y) > 0.99,
            "upright overlap must push up, n={} dist={}",
            d.normal,
            d.dist
        );
    }

    #[test]
    fn support_cone_apex_vs_base() {
        let cone = Shape::Cone {
            radius: 1.0,
            half_height: 1.0,
        };
        // Straight up: apex.
        let s = support(&cone, Vec3::ZERO, Quat::IDENTITY, Vec3::Y);
        assert!((s - Vec3::new(0.0, 1.0, 0.0)).length() < EPS);
        // Straight down: base center.
        let s = support(&cone, Vec3::ZERO, Quat::IDENTITY, Vec3::NEG_Y);
        assert!((s - Vec3::new(0.0, -1.0, 0.0)).length() < EPS);
        // Sideways: base rim.
        let s = support(&cone, Vec3::ZERO, Quat::IDENTITY, Vec3::X);
        assert!((s - Vec3::new(1.0, -1.0, 0.0)).length() < EPS);
    }

    #[test]
    fn hull_triangulates_cube_faces() {
        // 8 cube corners, exact ±1 arithmetic: every quad yields all
        // C(4,3) = 4 coplanar triples, each in its 3 outward (even
        // permutation) orderings — 4 * 3 * 6 = 72 oriented faces, all
        // outward. Overlapping coplanar triangles share one normal, which
        // is harmless for SAT/GJK (support never reads faces).
        let Shape::ConvexHull(hull) = hull_cube() else {
            panic!("hull");
        };
        assert_eq!(hull.faces.len(), 72);
        for f in &hull.faces {
            let (a, b, c) = (
                hull.vertices[f.0.index()],
                hull.vertices[f.1.index()],
                hull.vertices[f.2.index()],
            );
            let n = (b - a).cross(c - a).normalize();
            let center = (a + b + c) / FACE_VERTS as f32;
            assert!(n.dot(center) > 0.0, "face must point outward: {f:?} n={n}");
        }
    }

    #[test]
    fn hull_over_cap_skips_faces_but_keeps_support() {
        let verts: Vec<Vec3> = (0..70).map(|i| Vec3::new(i as f32, 0.0, 0.0)).collect();
        let hull = ConvexHull::from_vertices(verts).expect("valid test hull");
        assert!(hull.faces.is_empty());
        assert_eq!(hull.vertices.len(), 70);
        let s = support(
            &Shape::ConvexHull(hull),
            Vec3::ZERO,
            Quat::IDENTITY,
            Vec3::X,
        );
        assert!((s.x - 69.0).abs() < EPS);
    }

    #[test]
    fn heightfield_height_at_bilinear() {
        let hf =
            Heightfield::new(vec![0.0, 0.0, 0.0, 2.0], 2, 2, 1.0).expect("valid test heightfield");
        // Corners clamp to edge samples.
        assert!((hf.height_at(-10.0, -10.0) - 0.0).abs() < EPS);
        assert!((hf.height_at(10.0, 10.0) - 2.0).abs() < EPS);
        // Center of the single quad: mean of corners.
        assert!((hf.height_at(0.0, 0.0) - 0.5).abs() < EPS);
    }
}
