//! Contact discovery and row assembly for the AVBD engine.
//!
//! Owns contact-pair discovery/generation, the Taylor contact-row helpers and
//! the shared scalar kernels (assembly-exclusive 3x3 helpers plus quaternion,
//! limit, inertia and liveness helpers also used by [`assembly`](super::assembly),
//! [`joints_ext`](super::joints_ext) and the step pipeline). Joint rows and
//! dual updates live in [`joints_ext`](super::joints_ext). Moved verbatim
//! from `avbd.rs` (phase 3).

use super::*;
use ornis_physics_core::constants::{AXIS_REST_LEN2, DEGENERATE_LEN2, NEAR_ZERO};
use ornis_physics_core::distance::box_box_signed_gap;
use rustc_hash::FxHashMap;
use std::f32::consts::TAU;

/// Hooks for timing the phases of CPU pair discovery.
trait PairDiscoveryTimer {
    type Output;

    fn lap(&mut self);

    /// Complete the pass and release the discovery scratch data.
    fn finish<I, S>(
        self,
        triggers: BTreeSet<(usize, usize)>,
        count: usize,
        resources: (I, S),
    ) -> Self::Output;
}

/// Normal CPU path: no timing.
struct NoTimer;

impl PairDiscoveryTimer for NoTimer {
    type Output = (BTreeSet<(usize, usize)>, usize);

    #[inline(always)]
    fn lap(&mut self) {}

    #[inline(always)]
    fn finish<I, S>(
        self,
        triggers: BTreeSet<(usize, usize)>,
        count: usize,
        resources: (I, S),
    ) -> Self::Output {
        drop(resources);
        (triggers, count)
    }
}

#[cfg(test)]
#[cfg(feature = "gpu")]
const DISCOVERY_PHASES: usize = 5;

/// Benchmark path: records the time between successive phases.
#[cfg(test)]
#[cfg(feature = "gpu")]
struct RecordingTimer<'a> {
    whole: std::time::Instant,
    start: std::time::Instant,
    phases: std::slice::IterMut<'a, f64>,
}

#[cfg(test)]
#[cfg(feature = "gpu")]
impl RecordingTimer<'_> {
    fn milliseconds(start: std::time::Instant) -> f64 {
        start.elapsed().as_secs_f64() / std::time::Duration::from_millis(1).as_secs_f64()
    }

    fn record(&mut self, elapsed: f64) {
        if let Some(slot) = self.phases.next() {
            *slot = elapsed;
        }
    }
}

#[cfg(test)]
#[cfg(feature = "gpu")]
impl PairDiscoveryTimer for RecordingTimer<'_> {
    type Output = f64;

    fn lap(&mut self) {
        let elapsed = Self::milliseconds(self.start);
        self.record(elapsed);
        self.start = std::time::Instant::now();
    }

    fn finish<I, S>(
        mut self,
        triggers: BTreeSet<(usize, usize)>,
        _count: usize,
        resources: (I, S),
    ) -> Self::Output {
        let (pair_index, spans) = resources;
        let cleanup = std::time::Instant::now();
        drop(triggers);
        drop(pair_index);
        drop(spans);
        self.record(Self::milliseconds(cleanup));
        Self::milliseconds(self.whole)
    }
}

/// Midpoint / half-extent scale.
const HALF: f32 = 0.5;
/// Number of spatial axes in a point or vector.
const AXIS_COUNT: usize = 3;
/// Anisotropic contact frame (ODE `fdir1`/`mu`/`mu2` parity, local mirror of
/// the builtin rule): body A wins `t1` (its local dir to world, projected
/// onto the plane ⊥ `n`); degenerate projections fall back to the default
/// basis. Per-axis coefficients take the `max` across the pair; a body
/// without a direction contributes `(friction, friction)`.
///
/// Directions validate through the shared typed view
/// ([`RigidBody::friction_frame`](ornis_physics_core::body::RigidBody::friction_frame)),
/// like the sequential-impulse path — an invalid axis is isotropic here,
/// and a checked error at [`RigidBody::set_friction_axis`](ornis_physics_core::body::RigidBody::set_friction_axis)
/// time for new input.
///
/// With all defaults the frame is exactly `tangent_basis(n)` with
/// `mu == mu2`, routing through the legacy circular cone bit-identically.
pub(super) fn friction_frame(a: &RigidBody, b: &RigidBody, n: Vec3) -> (Vec3, f32, f32) {
    let pick_dir = |body: &RigidBody| -> Option<Vec3> {
        let axis = body.friction_frame().ok()?.axis()?.get();
        let world = body.orientation * axis;
        let proj = world - n * world.dot(n);
        ornis_physics_core::invariants::UnitVec3::normalize_checked(proj).map(|u| u.get())
    };
    let t1 = pick_dir(a)
        .or_else(|| pick_dir(b))
        .unwrap_or_else(|| tangent_basis(n).0);
    let axis = |body: &RigidBody| -> (f32, f32) {
        if body.friction_dir.is_some() {
            (body.friction, body.friction_transverse)
        } else {
            (body.friction, body.friction)
        }
    };
    let (a1, a2) = axis(a);
    let (b1, b2) = axis(b);
    (t1, a1.max(b1), a2.max(b2))
}
/// Outer product `a (x) b` as a row-major 3x3.
pub(super) fn outer(a: Vec3, b: Vec3) -> [[f32; 3]; 3] {
    let av = [a.x, a.y, a.z];
    let bv = [b.x, b.y, b.z];
    [
        [av[0] * bv[0], av[0] * bv[1], av[0] * bv[2]],
        [av[1] * bv[0], av[1] * bv[1], av[1] * bv[2]],
        [av[2] * bv[0], av[2] * bv[1], av[2] * bv[2]],
    ]
}

/// Geometric stiffness of a ball-socket anchor (official
/// `geometricStiffnessBallSocket`): the Newton correction for how the lever
/// arm itself rotates. Skipping it (as a "second-order term") leaves the
/// truncated Hessian pointing the wrong way for follower forces through
/// long levers — the joint spins up exponentially. Row-major like theirs.
pub(super) fn geometric_stiffness_ball_socket(k: usize, v: Vec3) -> [[f32; 3]; 3] {
    let arr = v.to_array();
    let mut m = [[0.0f32; ANGULAR_OFFSET]; ANGULAR_OFFSET];
    m[0][0] = -arr[k];
    m[1][1] = -arr[k];
    m[2][2] = -arr[k];
    m[0][k] += arr[0];
    m[1][k] += arr[1];
    m[2][k] += arr[2];
    m
}

/// Column-length diagonal (official `diagonalize`).
pub(super) fn diagonalize(m: [[f32; 3]; 3]) -> Vec3 {
    Vec3::new(
        Vec3::new(m[0][0], m[1][0], m[2][0]).length(),
        Vec3::new(m[0][1], m[1][1], m[2][1]).length(),
        Vec3::new(m[0][2], m[1][2], m[2][2]).length(),
    )
}
use ornis_physics_gpu_avbd::quat_mul;

/// Rotation composition `exp(v/2) * q` for a rotation vector `v`
/// (angle = `|v|` about `v/|v|`).
///
/// Exact-exponential composition (NOT first-order Euler): the old chord
/// `q + 0.5*w*q` loses ~|w*dt|^2/2 of angle per step (measured 0.25%/
/// step spin decay at 10 rad/s — free spin 10 -> 7.39 in 120 steps), and the
/// loss is in the addition, not the renormalization (scaling preserves
/// angle). The closed-form `exp(v/2)*q` has only fp error (~1e-7, unbiased),
/// so no systematic decay; the trailing `normalize` is a pure drift guard.
/// One sincos per body per step is negligible next to the 6x6 solves.
#[doc(hidden)]
pub fn quat_integrate(q: Quat, v: Vec3) -> Quat {
    let theta = v.length();
    if theta < NEAR_ZERO {
        return q;
    }
    let (s, c) = (HALF * theta).sin_cos();
    let k = s / theta;
    let dq = quat_mul([v.x * k, v.y * k, v.z * k, c], q.to_array());
    Quat::from_xyzw(dq[0], dq[1], dq[2], dq[3]).normalize()
}

#[doc(hidden)]
pub use ornis_physics_gpu_avbd::quat_diff_vec;

/// Wrap an angle to [-PI, PI] (official limit bookkeeping).
pub(super) fn wrap_pi(x: f32) -> f32 {
    (x + PI).rem_euclid(TAU) - PI
}

/// SixDof angular row error for axis `i`, shared by the primal stamp and the
/// dual commit so both always see the same `C`.
///
/// All axes locked (weld): the rotation-vector component `diff . e`.
/// Exactly one axis open (the planar plane lock: two locked, one free): the
/// twist-independent swing error, mirroring the SI position pass
/// (`ornis_physics_core::joint::sixdof_swing_axis`): the free axis of B (carried by
/// `q_ref`) rotates toward A's free axis, and the locked axes measure that
/// swing. The rotation vector's component perpendicular to a large twist is
/// scaled by `(theta/2)/tan(theta/2)` and turned by `theta/2`; near a half
/// turn the lock vanishes and then pushes the wrong way, pumping the body
/// out of the plane (measured: a spinning planar disc lost the lock at
/// |w| ~ 7 rad/s and tilted to 0.9 rad). The swing `ua x ub` keeps its
/// magnitude under twist (its direction turns with the body), so the hold
/// survives the whole free travel.
pub(super) fn sixdof_ang_error(j: &AvbdJoint, a: &RigidBody, b: &RigidBody, i: usize) -> f32 {
    let e = SIXDOF_FRAME[i];
    if let Some(k) = ornis_physics_core::joint::sixdof_swing_axis(&j.six_ang) {
        let ua = (a.orientation * SIXDOF_FRAME[k]).normalize_or(SIXDOF_FRAME[k]);
        let ub =
            (b.orientation * (j.q_ref.conjugate() * SIXDOF_FRAME[k])).normalize_or(SIXDOF_FRAME[k]);
        let dir = (a.orientation * e).normalize_or(e);
        return ua.cross(ub).dot(dir);
    }
    let qrel = a.orientation.conjugate() * b.orientation;
    quat_diff_vec(qrel, j.q_ref).dot(e)
}

/// Which travel bound (if any) a joint violates: `Some(true)` = lower,
/// `Some(false)` = upper, `None` = freely inside the window. Mirrors the
/// official `hinge_limit_state` (one-sided velocity blocks + slop).
pub(super) fn limit_state(value: f32, lo: f32, hi: f32, slop: f32) -> Option<bool> {
    if value <= lo + slop {
        Some(true)
    } else if value >= hi - slop {
        Some(false)
    } else {
        None
    }
}

/// A projected inequality remains active while its multiplier unwinds,
/// even after the pose re-enters the window. Dropping it immediately is
/// an artificial bounce/limit cycle, not the augmented update.
pub(super) fn warm_limit_state(
    value: f32,
    lo: f32,
    hi: f32,
    slop: f32,
    force: f32,
) -> Option<bool> {
    limit_state(value, lo, hi, slop).or(if force < 0.0 {
        Some(true)
    } else if force > 0.0 {
        Some(false)
    } else {
        None
    })
}

/// Relax only pre-existing penetration, not free travel inside a limit.
/// Correcting all old error instantly converts residual error into rebound.
pub(super) fn regularized_limit(value: f32, initial: f32, bound: f32, lower: bool) -> f32 {
    let old = initial - bound;
    let violation = if lower { old.min(0.0) } else { old.max(0.0) };
    value - bound - ALPHA * violation
}

#[doc(hidden)]
pub use ornis_physics_gpu_avbd::world_inertia;

/// Analytic inverse of a symmetric 3x3 (torque path). Falls back to the
/// guarded diagonal when near-singular.
pub(super) fn inverse_symmetric(m: [[f32; 3]; 3], diag: Vec3) -> [[f32; 3]; 3] {
    let (a, b, c) = (m[0][0], m[0][1], m[0][2]);
    let (d, e, f) = (m[1][1], m[1][2], m[2][2]);
    let det = a * (d * f - e * e) - b * (b * f - c * e) + c * (b * e - c * d);
    if det.abs() < DEGENERATE_LEN2 {
        let inv = Vec3::new(
            if diag.x > 0.0 { 1.0 / diag.x } else { 0.0 },
            if diag.y > 0.0 { 1.0 / diag.y } else { 0.0 },
            if diag.z > 0.0 { 1.0 / diag.z } else { 0.0 },
        );
        return [[inv.x, 0.0, 0.0], [0.0, inv.y, 0.0], [0.0, 0.0, inv.z]];
    }
    let id = 1.0 / det;
    [
        [
            (d * f - e * e) * id,
            (c * e - b * f) * id,
            (b * e - c * d) * id,
        ],
        [
            (c * e - b * f) * id,
            (a * f - c * c) * id,
            (b * c - a * e) * id,
        ],
        [
            (b * e - c * d) * id,
            (b * c - a * e) * id,
            (a * d - b * b) * id,
        ],
    ]
}

pub(super) fn joint_anchors(
    j: &AvbdJoint,
    a: &RigidBody,
    b: &RigidBody,
    prev_a: (Vec3, Quat),
    prev_b: (Vec3, Quat),
) -> (Vec3, Vec3, Vec3, Vec3) {
    let pa = a.position + a.orientation * j.la;
    let pb = b.position + b.orientation * j.lb;
    let pa0 = prev_a.0 + prev_a.1 * j.la;
    let pb0 = prev_b.0 + prev_b.1 * j.lb;
    (pa, pb, pa0, pb0)
}

pub(super) fn mat3_vec(m: [[f32; 3]; 3], v: Vec3) -> Vec3 {
    Vec3::new(
        m[0][0] * v.x + m[0][1] * v.y + m[0][2] * v.z,
        m[1][0] * v.x + m[1][1] * v.y + m[1][2] * v.z,
        m[2][0] * v.x + m[2][1] * v.y + m[2][2] * v.z,
    )
}

/// Bounding radius for the O(n2) prefilter (exact for the G1-G4 shapes,
/// conservative estimates elsewhere fall back to always-narrowphase).
#[inline]
fn bound_radius(shape: &Shape) -> f32 {
    // Primitive shapes are the common case and are queried twice per sweep
    // candidate. Return the same value as the general traversal below without
    // allocating its traversal stack.
    let primitive = match shape {
        Shape::Sphere { radius } => Some(*radius),
        Shape::Box { half_extents } => Some(half_extents.length()),
        Shape::Capsule {
            radius,
            half_height,
        } => Some(half_height + radius),
        Shape::Cylinder {
            radius,
            half_height,
        }
        | Shape::Cone {
            radius,
            half_height,
        } => Some((radius * radius + half_height * half_height).sqrt()),
        _ => None,
    };
    if let Some(local) = primitive {
        return 0.0f32.max(local);
    }
    compound_bound_radius(shape)
}

fn compound_bound_radius(shape: &Shape) -> f32 {
    let mut stack = vec![(shape, 0.0f32)];
    let mut best = 0.0f32;
    while let Some((cur, offset)) = stack.pop() {
        let local = match cur {
            Shape::Sphere { radius } => *radius,
            Shape::Box { half_extents } => half_extents.length(),
            Shape::Capsule {
                radius,
                half_height,
            } => half_height + radius,
            Shape::Cylinder {
                radius,
                half_height,
            }
            | Shape::Cone {
                radius,
                half_height,
            } => (radius * radius + half_height * half_height).sqrt(),
            Shape::ConvexHull(hull) => hull
                .vertices()
                .iter()
                .map(|v| v.length())
                .fold(0.0f32, f32::max),
            Shape::Heightfield(_) | Shape::TriMesh(_) | Shape::HalfSpace { .. } => {
                return f32::INFINITY;
            }
            Shape::Compound { shapes } => {
                for (child, pose) in shapes {
                    stack.push((child, offset + pose.position.length()));
                }
                continue;
            }
            Shape::Round {
                inner,
                border_radius,
            } => {
                stack.push((inner, offset + border_radius.max(0.0)));
                continue;
            }
        };
        best = best.max(local + offset);
    }
    best
}

/// Contact normal in the AVBD frame (points B → A; the primal push on B is `-n`).
///
/// Finite shapes take the witness axis, flip it under penetration, then
/// lock to the stored pair frame or (for a new pair) the center delta.
/// A half-space has no center — its position is a point on the plane — so
/// that delta agrees with the crossed witnesses and drives a body whose
/// center has already entered the solid deeper in. The frame is the
/// outward plane normal instead: `-N` when the plane is body A (push B
/// along `+N`), `+N` when the plane is body B (push A along `+N`).
fn orient_contact_normal(
    a: &RigidBody,
    b: &RigidBody,
    witnesses: (Vec3, Vec3),
    dist: f32,
    stored: Option<Vec3>,
) -> Vec3 {
    let (point_a, point_b) = witnesses;
    if let Some(n) = halfspace_frame(a, b) {
        return n;
    }
    let mut normal = point_a - point_b;
    // Penetration witnesses point opposite the separating normal. This
    // also resolves coincident-center containment without relying on
    // the otherwise ambiguous center-to-center direction.
    if dist < 0.0 {
        normal = -normal;
    }
    if normal.length_squared() < AXIS_REST_LEN2 {
        normal = a.position - b.position;
    }
    let mut normal = normal.normalize_or(Vec3::Y);
    if let Some(old) = stored {
        if normal.dot(old) < 0.0 {
            normal = -normal;
        }
    } else if normal.dot(a.position - b.position) < 0.0 {
        normal = -normal;
    }
    normal
}

/// Outward half-space axis in the AVBD B→A frame, or `None` when neither
/// body is a plane.
fn halfspace_frame(a: &RigidBody, b: &RigidBody) -> Option<Vec3> {
    match (&a.shape, &b.shape) {
        (Shape::HalfSpace { normal: plane }, _) => Some(-(a.orientation * plane.get())),
        (_, Shape::HalfSpace { normal: plane }) => Some(b.orientation * plane.get()),
        _ => None,
    }
}

/// Local-space corners of a box (empty for every other shape).
fn box_corners(shape: &Shape) -> Vec<Vec3> {
    /// Corners of an AABB/OBB.
    const BOX_CORNERS: usize = 8;
    match shape {
        Shape::Box { half_extents: h } => {
            let mut out = Vec::with_capacity(BOX_CORNERS);
            for &sx in &[-1.0f32, 1.0] {
                for &sy in &[-1.0f32, 1.0] {
                    for &sz in &[-1.0f32, 1.0] {
                        out.push(Vec3::new(sx * h.x, sy * h.y, sz * h.z));
                    }
                }
            }
            out
        }
        _ => Vec::new(),
    }
}

/// Candidate material support points of a shape for manifold expansion:
/// box corners, convex-hull vertices, and both cylinder rim circles. They
/// seed the coincident point set of a box-involved pair, so a face or a
/// resting edge gets several points instead of a single flickering witness
/// (a witness-only hull manifold let a thin prism creep into the floor box).
fn support_corners(shape: &Shape) -> Vec<Vec3> {
    match shape {
        Shape::Box { .. } => box_corners(shape),
        Shape::ConvexHull(hull) => hull.vertices().to_vec(),
        Shape::Cylinder {
            radius,
            half_height,
        } => {
            // Both rim circles (axis = local Y), 8 samples each.
            const RIM_SAMPLES: usize = 8;
            let (r, hh) = (*radius, *half_height);
            let mut out = Vec::with_capacity(RIM_SAMPLES * 2);
            for i in 0..RIM_SAMPLES {
                let a = std::f32::consts::TAU * i as f32 / RIM_SAMPLES as f32;
                let (s, c) = a.sin_cos();
                for y in [-hh, hh] {
                    out.push(Vec3::new(r * c, y, r * s));
                }
            }
            out
        }
        _ => Vec::new(),
    }
}

/// Whether the pair may ever produce force (layer/mask mutual filter).
pub(super) fn pair_allowed(a: &RigidBody, b: &RigidBody) -> bool {
    (a.collision_layer & b.collision_mask) != 0 && (b.collision_layer & a.collision_mask) != 0
}

/// Smallest shape dimension (builtin TOI parity): a body whose step
/// displacement exceeds HALF of this sweeps `cast_shape` instead of moving
/// blindly. Apex-point shapes (cone/hull/heightfield/trimesh) halve again.
pub(super) fn shape_min_dimension(shape: &Shape) -> f32 {
    let mut stack = vec![shape];
    let mut best = f32::INFINITY;
    while let Some(cur) = stack.pop() {
        let local = match cur {
            Shape::Sphere { radius } => *radius,
            Shape::Box { half_extents } => half_extents.min_element(),
            Shape::Capsule { radius, .. } => *radius,
            Shape::Cylinder {
                radius,
                half_height,
            } => radius.min(*half_height),
            Shape::Cone {
                radius,
                half_height,
            } => HALF * radius.min(*half_height),
            Shape::ConvexHull(hull) => HALF * hull.min_extent(),
            Shape::Heightfield(hf) => HALF * hf.cell(),
            Shape::TriMesh(mesh) => HALF * mesh.min_feature(),
            Shape::Compound { shapes } => {
                for (child, _) in shapes {
                    stack.push(child);
                }
                continue;
            }
            Shape::Round {
                inner,
                border_radius,
            } => {
                best = best.min(border_radius.max(0.0) * 2.0);
                stack.push(inner);
                continue;
            }
            Shape::HalfSpace { .. } => f32::INFINITY,
        };
        best = best.min(local);
    }
    best
}

/// Effective inverse mass: only true dynamics participate in the solve.
pub(super) fn eff_inv_mass(b: &RigidBody) -> f32 {
    if b.body_type == BodyType::Dynamic {
        b.inv_mass
    } else {
        0.0
    }
}

/// Keep every nonzero reaction, including a warm multiplier at zero error.
/// Force/torque magnitudes cannot be compared with a position tolerance:
/// the coupled 6x6 mass/inertia system determines their motion. The C-only
/// tolerance is used by dual accumulation and penalty growth, not to erase
/// a holding force (especially on small-inertia bodies).
pub(super) fn row_live(c: f32, f: f32) -> bool {
    c.abs() >= C_EPS || f != 0.0
}

impl AvbdEngine {
    /// Body count above which pair discovery runs on the rayon pool.
    /// Below it the sequential loop is cheaper than task dispatch; both
    /// feed the same ordered merge, so results are identical either way.
    const PAR_DISCOVERY_BODIES: usize = 256;

    /// Pure per-pair discovery (no `&mut`, safe under rayon): prefilter,
    /// witness distance, signed gap, frame, manifold points and the wake
    /// vote. Returns `None` for pairs that stay unknown this step.
    ///
    /// `pair_index` maps the current pairs by their stored endpoint order to
    /// their position in `self.pairs`, so existence and warmstart lookups are
    /// O(1) instead of a scan per candidate.
    fn discover_pair(
        &self,
        ia: usize,
        ib: usize,
        pair_index: &FxHashMap<(usize, usize), usize>,
    ) -> Option<Discovered> {
        let (a, b) = (&self.bodies[ia], &self.bodies[ib]);
        if !self.pair_eligible(ia, ib, a, b) {
            return None;
        }
        let ra = bound_radius(&a.shape);
        let rb = bound_radius(&b.shape);
        if !within_bound_margin(a.position, b.position, ra, rb) {
            return None;
        }
        let exists = pair_index.contains_key(&(ia, ib));
        let box_signed = box_box_gap_if_both(a, b);
        if reject_box_prefilter(a, b, box_signed, exists) {
            return None;
        }
        let d = query_pair_distance(a, b);
        let signed = box_signed.unwrap_or(d.dist);
        if a.is_trigger || b.is_trigger {
            return Some(build_trigger_discovered(ia, ib, signed));
        }
        let stored = pair_index.get(&(ia, ib)).map(|&idx| self.pairs[idx].n);
        let normal = orient_contact_normal(a, b, (d.point_a, d.point_b), d.dist, stored);
        let separated = is_pair_separated(a, b, normal, signed);
        if separated && !exists {
            return None;
        }
        let mu = resolve_pair_friction(a, b, normal);
        let fresh = if separated {
            Vec::new()
        } else {
            expand_contact_points(a, b, &d, normal, (ra, rb, signed))
        };
        let wake_vote = compute_wake_vote(
            (a, b),
            (self.asleep[ia], self.asleep[ib]),
            exists,
            signed,
            normal,
        );
        Some(Discovered {
            ia,
            ib,
            trigger: false,
            exists,
            normal,
            mu,
            signed,
            fresh,
            wake_vote,
        })
    }

    fn pair_eligible(&self, ia: usize, ib: usize, a: &RigidBody, b: &RigidBody) -> bool {
        if !pair_allowed(a, b) {
            return false;
        }
        if a.is_trigger || b.is_trigger {
            return true;
        }
        !self.is_pin_jointed(ia, ib)
    }

    fn is_pin_jointed(&self, ia: usize, ib: usize) -> bool {
        self.joints.iter().any(|j| {
            matches!(
                j.kind,
                AvbdJointKind::Ball
                    | AvbdJointKind::Revolute
                    | AvbdJointKind::Prismatic
                    | AvbdJointKind::Distance
                    | AvbdJointKind::Rope
                    | AvbdJointKind::Spring
                    | AvbdJointKind::Wheel
                    | AvbdJointKind::Motor
            ) && ((j.a == ia && j.b == ib) || (j.a == ib && j.b == ia))
        })
    }

    /// First-wins index of the current pairs by their stored endpoint order.
    ///
    /// The merge and discovery both look pairs up by `(a, b)`; scanning the
    /// list per near pair is quadratic in the pair count. Keying by the
    /// stored order (not canonicalised) keeps every lookup bit-identical to
    /// the linear scans it replaces, including pairs whose endpoints were
    /// reordered by [`Self::remove_body`].
    pub(super) fn pair_index(&self) -> FxHashMap<(usize, usize), usize> {
        let mut index = FxHashMap::default();
        index.reserve(self.pairs.len());
        for (idx, pair) in self.pairs.iter().enumerate() {
            index.entry((pair.a, pair.b)).or_insert(idx);
        }
        index
    }

    /// Sorted sweep spans on the widest scene axis, or `None` for the
    /// exhaustive fallback.
    ///
    /// Discovery rejects any pair whose centers are farther apart than
    /// `ra + rb + GEN_MARGIN` (`ra`/`rb` are the shape bounding radii), so a
    /// pair that misses that bound can never produce a contact. Sorting the
    /// inflated intervals `[p - (r + GEN_MARGIN/2), p + (r + GEN_MARGIN/2)]`
    /// and sweeping them yields exactly the pairs whose intervals overlap on
    /// one axis - a superset of the sphere test. `discover_pair` still runs
    /// every filter in the same order, and the discovered set is sorted
    /// afterwards, so the result is identical to the exhaustive scan.
    ///
    /// `None` when a position is non-finite: interval order is meaningless
    /// there and the pathological scene must keep the exhaustive scan.
    fn sweep_spans(&self) -> Option<Vec<(f32, f32, usize)>> {
        if self.bodies.iter().any(|body| !body.position.is_finite()) {
            return None;
        }
        let mut lo = [f32::INFINITY; AXIS_COUNT];
        let mut hi = [f32::NEG_INFINITY; AXIS_COUNT];
        for body in &self.bodies {
            let p = body.position.to_array();
            for axis in 0..AXIS_COUNT {
                lo[axis] = lo[axis].min(p[axis]);
                hi[axis] = hi[axis].max(p[axis]);
            }
        }
        let axis = (0..AXIS_COUNT)
            .max_by(|&a, &b| (hi[a] - lo[a]).total_cmp(&(hi[b] - lo[b])))
            .unwrap_or(0);
        let mut spans: Vec<(f32, f32, usize)> = self
            .bodies
            .iter()
            .enumerate()
            .map(|(h, body)| {
                let reach = bound_radius(&body.shape) + GEN_MARGIN * HALF;
                let p = body.position.to_array()[axis];
                (p - reach, p + reach, h)
            })
            .collect();
        spans.sort_by(|a, b| a.0.total_cmp(&b.0));
        Some(spans)
    }

    /// Pairs the sweep emits for span `i`: every later span that starts before
    /// this one ends, canonicalised to `(lower, higher)`.
    ///
    /// Streamed on purpose: a dense scene where all bounds overlap degenerates
    /// to O(n²) pairs, and materialising them would cost O(n²) memory where
    /// the exhaustive scan used O(1).
    fn sweep_neighbours(
        spans: &[(f32, f32, usize)],
        i: usize,
    ) -> impl Iterator<Item = (usize, usize)> + '_ {
        let (_, end, first) = spans[i];
        spans[i + 1..]
            .iter()
            .take_while(move |&&(start, _, _)| start <= end)
            .map(move |&(_, _, second)| (first.min(second), first.max(second)))
    }

    /// Generate/persist contact pairs for this step. Returns the set of
    /// overlapping trigger pairs (canonical order).
    ///
    /// Two phases: discovery (pure per-pair bundles, sequential below
    /// [`Self::PAR_DISCOVERY_BODIES`] bodies, rayon above) and a
    /// sequential merge in canonical `(ia, ib)` order — the ONLY writer
    /// of pair state. The sweep itself stays single-threaded
    /// (Gauss-Seidel order is load-bearing), so thread count cannot leak
    /// into the simulation anywhere: 1-vs-N threads is bit-identical.
    #[inline]
    pub(super) fn generate_pairs(&mut self) -> BTreeSet<(usize, usize)> {
        self.generate_pairs_counted().0
    }

    #[inline]
    pub(super) fn generate_pairs_counted(&mut self) -> (BTreeSet<(usize, usize)>, usize) {
        self.generate_pairs_with(NoTimer)
    }

    /// Shared CPU pipeline. The no-op timer is a zero-sized type, so the
    /// normal path compiles without any timing code.
    #[inline(always)]
    fn generate_pairs_with<T: PairDiscoveryTimer>(&mut self, mut timer: T) -> T::Output {
        let pair_index = self.pair_index();
        let spans = self.sweep_spans();
        if spans.is_none() {
            self.cpu_exhaustive_broadphase_steps += 1;
        }
        timer.lap();
        let mut discovered = self.collect_discovered_pairs(&pair_index, spans.as_deref());
        timer.lap();
        discovered.sort_by_key(|d| (d.ia, d.ib));
        let count = discovered.len();
        timer.lap();
        let triggers = self.merge_discovered_pairs(discovered, &pair_index);
        timer.lap();
        timer.finish(triggers, count, (pair_index, spans))
    }

    /// Test-only timing: total wall time and the phases index + sweep,
    /// discovery, sorting, merge and cleanup, all from the same pass (ms).
    #[cfg(test)]
    #[cfg(feature = "gpu")]
    pub(super) fn generate_pairs_profiled(&mut self) -> (f64, [f64; DISCOVERY_PHASES]) {
        let mut phases = [0.0; DISCOVERY_PHASES];
        let now = std::time::Instant::now();
        let total = self.generate_pairs_with(RecordingTimer {
            whole: now,
            start: now,
            phases: phases.iter_mut(),
        });
        (total, phases)
    }

    /// Number of candidates emitted by the CPU sweep, counted outside timings.
    #[cfg(test)]
    #[cfg(feature = "gpu")]
    pub(super) fn cpu_sweep_candidates(&self) -> usize {
        let spans = self.sweep_spans();
        spans.map_or(0, |s| {
            (0..s.len())
                .map(|i| Self::sweep_neighbours(&s, i).count())
                .sum()
        })
    }

    /// Raw canonically ordered CPU discoveries, before the shared merge
    /// applies stuck-point retention. Used by device parity tests.
    #[cfg(test)]
    #[cfg(feature = "gpu")]
    pub(super) fn raw_discovered_pairs(&self) -> Vec<Discovered> {
        let pair_index = self.pair_index();
        let spans = self.sweep_spans();
        let mut discovered = self.collect_discovered_pairs(&pair_index, spans.as_deref());
        discovered.sort_by_key(|d| (d.ia, d.ib));
        discovered
    }

    fn collect_discovered_pairs(
        &self,
        pair_index: &FxHashMap<(usize, usize), usize>,
        spans: Option<&[(f32, f32, usize)]>,
    ) -> Vec<Discovered> {
        let parallel = self.bodies.len() > Self::PAR_DISCOVERY_BODIES;
        match (spans, parallel) {
            (Some(s), true) => self.discover_sweep_parallel(s, pair_index),
            (Some(s), false) => self.discover_sweep_serial(s, pair_index),
            (None, true) => self.discover_all_parallel(pair_index),
            (None, false) => self.discover_all_serial(pair_index),
        }
    }

    fn discover_sweep_parallel(
        &self,
        spans: &[(f32, f32, usize)],
        pair_index: &FxHashMap<(usize, usize), usize>,
    ) -> Vec<Discovered> {
        use rayon::prelude::*;
        spans
            .par_iter()
            .enumerate()
            .flat_map_iter(|(i, _)| {
                Self::sweep_neighbours(spans, i)
                    .filter_map(|(ia, ib)| self.discover_pair(ia, ib, pair_index))
            })
            .collect()
    }

    fn discover_sweep_serial(
        &self,
        spans: &[(f32, f32, usize)],
        pair_index: &FxHashMap<(usize, usize), usize>,
    ) -> Vec<Discovered> {
        (0..spans.len())
            .flat_map(|i| Self::sweep_neighbours(spans, i))
            .filter_map(|(ia, ib)| self.discover_pair(ia, ib, pair_index))
            .collect()
    }

    fn discover_all_parallel(
        &self,
        pair_index: &FxHashMap<(usize, usize), usize>,
    ) -> Vec<Discovered> {
        use rayon::prelude::*;
        let n = self.bodies.len();
        (0..n)
            .into_par_iter()
            .flat_map_iter(|ia| {
                ((ia + 1)..n).filter_map(move |ib| self.discover_pair(ia, ib, pair_index))
            })
            .collect()
    }

    fn discover_all_serial(
        &self,
        pair_index: &FxHashMap<(usize, usize), usize>,
    ) -> Vec<Discovered> {
        let n = self.bodies.len();
        (0..n)
            .flat_map(|ia| ((ia + 1)..n).map(move |ib| (ia, ib)))
            .filter_map(|(ia, ib)| self.discover_pair(ia, ib, pair_index))
            .collect()
    }

    pub(super) fn merge_discovered_pairs(
        &mut self,
        discovered: Vec<Discovered>,
        pair_index: &FxHashMap<(usize, usize), usize>,
    ) -> BTreeSet<(usize, usize)> {
        let mut seen = vec![false; self.pairs.len()];
        let mut trigger_now = BTreeSet::new();
        let mut wake: Vec<(usize, usize)> = Vec::new();
        for d in discovered {
            self.apply_discovered_pair(d, pair_index, &mut seen, &mut trigger_now, &mut wake);
        }
        self.prune_unseen_pairs(&seen);
        self.wake_pair_list(wake);
        trigger_now
    }

    fn apply_discovered_pair(
        &mut self,
        d: Discovered,
        pair_index: &FxHashMap<(usize, usize), usize>,
        seen: &mut Vec<bool>,
        trigger_now: &mut BTreeSet<(usize, usize)>,
        wake: &mut Vec<(usize, usize)>,
    ) {
        if d.trigger {
            if d.signed <= 0.0 {
                trigger_now.insert((d.ia, d.ib));
            }
            return;
        }
        if d.exists {
            self.merge_existing_pair(d, pair_index, seen, wake);
        } else {
            self.push_new_pair(d, seen, wake);
        }
    }

    fn merge_existing_pair(
        &mut self,
        d: Discovered,
        pair_index: &FxHashMap<(usize, usize), usize>,
        seen: &mut [bool],
        wake: &mut Vec<(usize, usize)>,
    ) {
        let Some(idx) = pair_index.get(&(d.ia, d.ib)).copied() else {
            return;
        };
        seen[idx] = true;
        if d.wake_vote {
            wake.push((d.ia, d.ib));
        }
        let smooth = matches!(self.bodies[d.ia].shape, Shape::Sphere { .. })
            || matches!(self.bodies[d.ib].shape, Shape::Sphere { .. });
        update_existing_pair_points(&mut self.pairs[idx], d, smooth);
    }

    fn push_new_pair(
        &mut self,
        d: Discovered,
        seen: &mut Vec<bool>,
        wake: &mut Vec<(usize, usize)>,
    ) {
        seen.push(true);
        if d.wake_vote {
            wake.push((d.ia, d.ib));
        }
        self.pairs.push(build_new_pair(d));
        self.pair_csr.invalidate();
    }

    fn prune_unseen_pairs(&mut self, seen: &[bool]) {
        for idx in (0..seen.len()).rev() {
            if !seen[idx] {
                self.pairs.swap_remove(idx);
                self.pair_csr.invalidate();
            }
        }
    }

    fn wake_pair_list(&mut self, wake: Vec<(usize, usize)>) {
        for (a, b) in wake {
            self.wake_body(a);
            self.wake_body(b);
        }
    }

    /// Taylor row value `C = C0*(1-alpha) + u.(dA - dB)` plus the live lever
    /// arms, for constraint row direction `u` (A-side).
    pub(super) fn row_c(
        &self,
        pair: &AvbdPair,
        pt: &AvbdPoint,
        u: Vec3,
        c0: f32,
    ) -> (f32, Vec3, Vec3) {
        let a = &self.bodies[pair.a];
        let b = &self.bodies[pair.b];
        let (ra_w, rb_w) = Self::contact_levers(a, b, pair.n, pt);
        self.row_c_levers(pair, u, c0, ra_w, rb_w)
    }

    /// World-space contact levers for a stored point: material anchors,
    /// except a sphere contributes its geometric pole (normal force has
    /// no torque; friction acts at full radius).
    fn contact_levers(a: &RigidBody, b: &RigidBody, n: Vec3, pt: &AvbdPoint) -> (Vec3, Vec3) {
        let ra_w = match a.shape {
            Shape::Sphere { radius } => -n * radius,
            _ => a.orientation * pt.ra,
        };
        let rb_w = match b.shape {
            Shape::Sphere { radius } => n * radius,
            _ => b.orientation * pt.rb,
        };
        (ra_w, rb_w)
    }

    /// Coincident friction levers: the [`contact_levers`] pair with its
    /// normal-direction separation removed (both anchors shifted to their
    /// shared interface midplane). Normal rows keep the material anchors
    /// (per-point depth is the normal signal); friction rows must not see
    /// the depth offset as a torque arm — `stamp_row` builds `t = r × nn`,
    /// so a `d·n` offset turns into a phantom `(d·n)×f_t` torque that grows
    /// with penetration (measured: a buried SixDof spin-clamp escapes its
    /// ±0.2 window to 0.48 on friction levers that carry depth, holds at
    /// 0.07 on coincident ones). Tangential anchor offset is real geometry
    /// and stays. This is NOT the reverted all-rows-midpoint attempt (see
    /// `row_c_levers` NOTE): the normal row keeps material levers, so
    /// sphere poles stay load-bearing.
    pub(super) fn friction_levers(
        a: &RigidBody,
        b: &RigidBody,
        n: Vec3,
        pt: &AvbdPoint,
    ) -> (Vec3, Vec3) {
        let (ra_w, rb_w) = Self::contact_levers(a, b, n, pt);
        align_levers_on_plane(a.position, b.position, n, (ra_w, rb_w))
    }

    /// Residual with explicit world levers (drags the matching stamp
    /// levers along, so C and J can never disagree about the point).
    ///
    /// NOTE (spin-instability bisection): evaluating ALL rows at the
    /// shared interface midpoint was tried here and reverted — it broke
    /// `rolling_sphere_keeps_support_without_gaining_speed` (sphere poles
    /// are load-bearing as levers, not just directions). The helpers stay
    /// for the next attempt: pass explicit levers, get consistent C+J back.
    pub(super) fn row_c_levers(
        &self,
        pair: &AvbdPair,
        u: Vec3,
        c0: f32,
        ra_w: Vec3,
        rb_w: Vec3,
    ) -> (f32, Vec3, Vec3) {
        let a = &self.bodies[pair.a];
        let b = &self.bodies[pair.b];
        let d_a = a.position - self.pos0[pair.a]
            + u * (ra_w
                .cross(u)
                .dot(quat_diff_vec(a.orientation, self.rot0[pair.a])));
        let d_b = b.position - self.pos0[pair.b]
            + u * (rb_w
                .cross(u)
                .dot(quat_diff_vec(b.orientation, self.rot0[pair.b])));
        (c0 * (1.0 - ALPHA) + u.dot(d_a - d_b), ra_w, rb_w)
    }

    /// Clamped contact force triple: push-only normal, elliptical Coulomb
    /// cone on the tangents (`mu` per frame axis). With `mu1 == mu2` this
    /// is bit-identical to the legacy circular cone. A zero-`mu` axis is
    /// a degenerate ellipse (segment/point): that axis locks to zero and
    /// the live axis clamps to its own bound instead of dying with it.
    #[doc(hidden)]
    pub fn contact_force(
        cn: f32,
        pens: [f32; 3],
        lam: [f32; 3],
        ct: [f32; 2],
        mu: [f32; 2],
    ) -> [f32; 3] {
        let fn_c = (pens[0] * cn + lam[0]).min(0.0);
        let ft_raw = [pens[1] * ct[0] + lam[1], pens[2] * ct[1] + lam[2]];
        let b1 = fn_c.abs() * mu[0];
        let b2 = fn_c.abs() * mu[1];
        if b1 <= 0.0 || b2 <= 0.0 {
            let t1 = if b1 <= 0.0 {
                0.0
            } else {
                ft_raw[0].clamp(-b1, b1)
            };
            let t2 = if b2 <= 0.0 {
                0.0
            } else {
                ft_raw[1].clamp(-b2, b2)
            };
            return [fn_c, t1, t2];
        }
        // Elliptical projection: uniform downscale when outside the ellipse.
        let s = (ft_raw[0] / b1) * (ft_raw[0] / b1) + (ft_raw[1] / b2) * (ft_raw[1] / b2);
        let k = if s > 1.0 { 1.0 / s.sqrt() } else { 1.0 };
        [fn_c, ft_raw[0] * k, ft_raw[1] * k]
    }

    /// Stamp one constraint row for a single body side.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn stamp_row(
        lhs: &mut [[f32; SPATIAL_DOF]; SPATIAL_DOF],
        rhs: &mut [f32; SPATIAL_DOF],
        axis: Vec3,
        pen: f32,
        f: f32,
        r: Vec3,
        sign: f32,
    ) {
        let nn = sign * axis;
        let t = r.cross(nn);
        let o_nn = outer(nn, nn);
        let o_tt = outer(t, t);
        let o_nt = outer(nn, t);
        for x in 0..ANGULAR_OFFSET {
            for y in 0..ANGULAR_OFFSET {
                lhs[x][y] += pen * o_nn[x][y];
                lhs[ANGULAR_OFFSET + x][ANGULAR_OFFSET + y] += pen * o_tt[x][y];
                lhs[x][ANGULAR_OFFSET + y] += pen * o_nt[x][y];
                lhs[ANGULAR_OFFSET + x][y] += pen * o_nt[y][x];
            }
        }
        rhs[0] += f * nn.x;
        rhs[1] += f * nn.y;
        rhs[2] += f * nn.z;
        rhs[ANGULAR_OFFSET] += f * t.x;
        rhs[4] += f * t.y;
        rhs[5] += f * t.z;
    }

    /// Stamp a pure angular row in world coordinates.
    pub(super) fn stamp_angular_row(
        lhs: &mut [[f32; SPATIAL_DOF]; SPATIAL_DOF],
        rhs: &mut [f32; SPATIAL_DOF],
        axis: Vec3,
        pen: f32,
        force: f32,
    ) {
        let h = outer(axis, axis);
        for x in 0..ANGULAR_OFFSET {
            for y in 0..ANGULAR_OFFSET {
                lhs[ANGULAR_OFFSET + x][ANGULAR_OFFSET + y] += pen * h[x][y];
            }
        }
        rhs[ANGULAR_OFFSET] += force * axis.x;
        rhs[4] += force * axis.y;
        rhs[5] += force * axis.z;
    }
}

fn align_levers_on_plane(a_pos: Vec3, b_pos: Vec3, n: Vec3, levers: (Vec3, Vec3)) -> (Vec3, Vec3) {
    let (ra_w, rb_w) = levers;
    let sep = ((a_pos + ra_w) - (b_pos + rb_w)).dot(n);
    (ra_w - n * (sep * HALF), rb_w + n * (sep * HALF))
}

fn within_bound_margin(pos_a: Vec3, pos_b: Vec3, ra: f32, rb: f32) -> bool {
    (pos_a - pos_b).length() <= ra + rb + GEN_MARGIN
}

fn box_box_gap_if_both(a: &RigidBody, b: &RigidBody) -> Option<f32> {
    match (&a.shape, &b.shape) {
        (Shape::Box { half_extents: ha }, Shape::Box { half_extents: hb }) => {
            Some(box_box_signed_gap(
                a.position,
                a.orientation,
                *ha,
                b.position,
                b.orientation,
                *hb,
            ))
        }
        _ => None,
    }
}

fn reject_box_prefilter(
    a: &RigidBody,
    b: &RigidBody,
    box_signed: Option<f32>,
    exists: bool,
) -> bool {
    let Some(signed) = box_signed else {
        return false;
    };
    !a.is_trigger
        && !b.is_trigger
        && !exists
        && signed > GEN_MARGIN + (b.velocity - a.velocity).length() * DT_STEP
}

pub(super) fn query_pair_distance(
    a: &RigidBody,
    b: &RigidBody,
) -> ornis_physics_core::distance::Distance {
    shape_distance(
        ShapeRef {
            shape: &a.shape,
            pos: a.position,
            rot: a.orientation,
        },
        ShapeRef {
            shape: &b.shape,
            pos: b.position,
            rot: b.orientation,
        },
    )
}

fn build_trigger_discovered(ia: usize, ib: usize, signed: f32) -> Discovered {
    Discovered {
        ia,
        ib,
        trigger: true,
        exists: false,
        normal: Vec3::Y,
        mu: [0.0; 2],
        signed,
        fresh: Vec::new(),
        wake_vote: false,
    }
}

fn is_pair_separated(a: &RigidBody, b: &RigidBody, normal: Vec3, signed: f32) -> bool {
    let approach = (b.velocity - a.velocity).dot(normal).max(0.0);
    let reach = GEN_MARGIN + approach * DT_STEP;
    signed > reach
}

fn resolve_pair_friction(a: &RigidBody, b: &RigidBody, normal: Vec3) -> [f32; 2] {
    let (_, mu1, mu2) = friction_frame(a, b, normal);
    [mu1.max(0.0), mu2.max(0.0)]
}

struct PatchPlanes {
    normal: Vec3,
    patch: f32,
    signed: f32,
    pa_c: Vec3,
    pb_c: Vec3,
    plane_a: f32,
    plane_b: f32,
}

fn support_plane(body: &RigidBody, normal: Vec3, witness: Vec3, sign: f32) -> f32 {
    if let Shape::Box { half_extents } = body.shape {
        let extent = (body.orientation.conjugate() * normal)
            .abs()
            .dot(half_extents);
        normal.dot(body.position) - sign * extent
    } else {
        normal.dot(witness)
    }
}

fn expand_contact_points(
    a: &RigidBody,
    b: &RigidBody,
    d: &ornis_physics_core::distance::Distance,
    normal: Vec3,
    radii_gap: (f32, f32, f32),
) -> Vec<(Vec3, Vec3)> {
    let (ra, rb, signed) = radii_gap;
    let pp = (d.point_a + d.point_b) * HALF;
    let planes = PatchPlanes {
        normal,
        patch: ra.min(rb) + MARGIN,
        signed,
        pa_c: a.position - normal * (a.position - pp).dot(normal),
        pb_c: b.position - normal * (b.position - pp).dot(normal),
        plane_a: support_plane(a, normal, d.point_a, 1.0),
        plane_b: support_plane(b, normal, d.point_b, -1.0),
    };
    let mut fresh: Vec<(Vec3, Vec3)> = Vec::new();
    collect_side_corners(
        a,
        b,
        &planes,
        (true, d.point_a, 1.0, planes.pa_c),
        &mut fresh,
    );
    collect_side_corners(
        a,
        b,
        &planes,
        (false, d.point_b, -1.0, planes.pb_c),
        &mut fresh,
    );
    maybe_push_center_point(a, b, &planes, (ra, rb), &mut fresh);
    maybe_push_witness_fallback(a, b, d, &mut fresh);
    fresh
}

fn collect_side_corners(
    a: &RigidBody,
    b: &RigidBody,
    planes: &PatchPlanes,
    side: (bool, Vec3, f32, Vec3),
    fresh: &mut Vec<(Vec3, Vec3)>,
) {
    let (is_a, _, _, _) = side;
    let body = if is_a { a } else { b };
    let corners = support_corners(&body.shape);
    append_corners_from_list((a, b), planes, side, &corners, fresh);
}

fn append_corners_from_list(
    bodies: (&RigidBody, &RigidBody),
    planes: &PatchPlanes,
    side: (bool, Vec3, f32, Vec3),
    corners: &[Vec3],
    fresh: &mut Vec<(Vec3, Vec3)>,
) {
    let (a, b) = bodies;
    let (is_a, witness, sign, pc) = side;
    let body = if is_a { a } else { b };
    let inv_a = a.orientation.inverse();
    let inv_b = b.orientation.inverse();
    let normal = planes.normal;
    let slop = EXPAND_SLOP + (-planes.signed).max(0.0);
    for &corner in corners {
        let world = body.position + body.orientation * corner;
        if (world - witness).dot(sign * normal).abs() > slop {
            continue;
        }
        let rel_c = world - pc;
        let tang = rel_c - normal * rel_c.dot(normal);
        if tang.length() > planes.patch {
            continue;
        }
        if fresh.len() >= MAX_POINTS {
            break;
        }
        let (ra_l, rb_l) = if is_a {
            let pb = world + normal * (planes.plane_b - normal.dot(world));
            (corner, inv_b * (pb - b.position))
        } else {
            let pa = world + normal * (planes.plane_a - normal.dot(world));
            (inv_a * (pa - a.position), corner)
        };
        if !fresh.iter().any(|(ea, eb)| {
            (ea - ra_l).length() < POINT_MATCH_DIST && (eb - rb_l).length() < POINT_MATCH_DIST
        }) {
            fresh.push((ra_l, rb_l));
        }
    }
}

fn maybe_push_center_point(
    a: &RigidBody,
    b: &RigidBody,
    planes: &PatchPlanes,
    radii: (f32, f32),
    fresh: &mut Vec<(Vec3, Vec3)>,
) {
    if fresh.len() < 2 || fresh.len() >= MAX_POINTS {
        return;
    }
    let (ra, rb) = radii;
    let normal = planes.normal;
    let mid = if ra < rb {
        planes.pa_c
    } else if rb < ra {
        planes.pb_c
    } else {
        (planes.pa_c + planes.pb_c) * HALF
    };
    let pa = mid + normal * (planes.plane_a - normal.dot(mid));
    let pb = mid + normal * (planes.plane_b - normal.dot(mid));
    let ra_l = a.orientation.inverse() * (pa - a.position);
    let rb_l = b.orientation.inverse() * (pb - b.position);
    if !fresh.iter().any(|(ea, eb)| {
        (ea - ra_l).length() < POINT_MATCH_DIST && (eb - rb_l).length() < POINT_MATCH_DIST
    }) {
        fresh.push((ra_l, rb_l));
    }
}

fn maybe_push_witness_fallback(
    a: &RigidBody,
    b: &RigidBody,
    d: &ornis_physics_core::distance::Distance,
    fresh: &mut Vec<(Vec3, Vec3)>,
) {
    const WITNESS_FALLBACK_MIN: usize = ANGULAR_OFFSET;
    if fresh.len() >= WITNESS_FALLBACK_MIN {
        return;
    }
    let ra_l = a.orientation.inverse() * (d.point_a - a.position);
    let rb_l = b.orientation.inverse() * (d.point_b - b.position);
    if !fresh.iter().any(|(ea, eb)| {
        (ea - ra_l).length() < POINT_MATCH_DIST && (eb - rb_l).length() < POINT_MATCH_DIST
    }) {
        fresh.push((ra_l, rb_l));
    }
}

fn compute_wake_vote(
    bodies: (&RigidBody, &RigidBody),
    asleep: (bool, bool),
    exists: bool,
    signed: f32,
    normal: Vec3,
) -> bool {
    if exists {
        return (asleep.0 || asleep.1) && signed < -WAKE_PENETRATION;
    }
    if signed < -WAKE_PENETRATION {
        return true;
    }
    let (a, b) = bodies;
    let a_hit = asleep.0 && (b.velocity - a.velocity).dot(normal) > WAKE_IMPACT_SPEED;
    let b_hit = asleep.1 && (a.velocity - b.velocity).dot(-normal) > WAKE_IMPACT_SPEED;
    a_hit || b_hit
}

fn update_existing_pair_points(pair: &mut AvbdPair, d: Discovered, smooth: bool) {
    pair.n = d.normal;
    pair.mu = d.mu;
    pair.gap = d.signed;
    let touching = d.signed <= 0.0;
    let mut next: Vec<AvbdPoint> = Vec::with_capacity(d.fresh.len());
    for (ra_l, rb_l) in d.fresh {
        if let Some(old) = pair
            .points
            .iter()
            .find(|p| (p.ra - ra_l).length() < LAMBDA_MATCH_DIST)
        {
            let (ra, rb) = if old.stuck && touching && !smooth {
                (old.ra, old.rb)
            } else {
                (ra_l, rb_l)
            };
            next.push(AvbdPoint {
                ra,
                rb,
                lam: old.lam,
                pen: old.pen,
                stuck: old.stuck,
                roll_lam: old.roll_lam,
            });
        } else {
            next.push(fresh_avbd_point(ra_l, rb_l));
        }
    }
    pair.points = next;
}

fn fresh_avbd_point(ra: Vec3, rb: Vec3) -> AvbdPoint {
    AvbdPoint {
        ra,
        rb,
        lam: [0.0; ANGULAR_OFFSET],
        pen: [PENALTY_INIT; ANGULAR_OFFSET],
        stuck: true,
        roll_lam: [0.0; ANGULAR_OFFSET],
    }
}

fn build_new_pair(d: Discovered) -> AvbdPair {
    AvbdPair {
        a: d.ia,
        b: d.ib,
        n: d.normal,
        mu: d.mu,
        gap: d.signed,
        points: d
            .fresh
            .into_iter()
            .map(|(ra_l, rb_l)| fresh_avbd_point(ra_l, rb_l))
            .collect(),
    }
}

#[cfg(test)]
mod broadphase_tests {
    use super::*;
    use std::collections::HashSet;

    /// Deterministic xorshift so the scene mix is reproducible.
    struct Rng(u64);

    impl Rng {
        fn next_u32(&mut self) -> u32 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 >> 32) as u32
        }

        fn unit(&mut self) -> f32 {
            self.next_u32() as f32 / u32::MAX as f32
        }

        fn range(&mut self, lo: f32, hi: f32) -> f32 {
            lo + (hi - lo) * self.unit()
        }
    }

    fn mixed_scene(seed: u64) -> AvbdEngine {
        let mut rng = Rng(seed);
        let mut engine = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
        for i in 0..48 {
            let position = Vec3::new(
                rng.range(-4.0, 4.0),
                rng.range(-2.0, 2.0),
                rng.range(-4.0, 4.0),
            );
            let body = match i % 4 {
                0 => RigidBody::new_box(
                    position,
                    Vec3::new(
                        rng.range(0.1, 1.0),
                        rng.range(0.1, 1.0),
                        rng.range(0.1, 1.0),
                    ),
                    1.0,
                ),
                1 => RigidBody::new_sphere(position, rng.range(0.1, 0.7), 1.0),
                // Large static floor-like box: its inflated interval spans the scene.
                2 => RigidBody::new_box(position, Vec3::new(4.0, 0.5, 4.0), 0.0),
                _ => RigidBody::new_box(position, Vec3::splat(0.2), 1.0),
            };
            engine.add_body(body);
        }
        engine
    }

    /// The sweep must never lose a pair the exhaustive sphere prefilter admits.
    #[test]
    fn sweep_covers_the_sphere_prefilter() {
        for seed in 1..=32 {
            let engine = mixed_scene(seed);
            let spans = engine.sweep_spans().expect("finite scene");
            let candidates: HashSet<(usize, usize)> = (0..spans.len())
                .flat_map(|i| AvbdEngine::sweep_neighbours(&spans, i))
                .collect();
            let n = engine.bodies.len();
            for ia in 0..n {
                for ib in (ia + 1)..n {
                    let (a, b) = (&engine.bodies[ia], &engine.bodies[ib]);
                    let admit = (a.position - b.position).length()
                        <= bound_radius(&a.shape) + bound_radius(&b.shape) + GEN_MARGIN;
                    if admit {
                        assert!(
                            candidates.contains(&(ia, ib)),
                            "seed {seed}: pair ({ia}, {ib}) lost by the sweep"
                        );
                    }
                }
            }
            for &(a, b) in &candidates {
                assert!(
                    a < b && b < n,
                    "seed {seed}: malformed candidate ({a}, {b})"
                );
            }
        }
    }

    /// Non-finite coordinates fall back to the exhaustive scan instead of
    /// trusting an interval order NaN breaks.
    #[test]
    fn sweep_falls_back_to_the_exhaustive_scan_for_non_finite_positions() {
        let mut engine = mixed_scene(7);
        engine.bodies[3].position.x = f32::NAN;
        assert!(engine.sweep_spans().is_none());
    }

    /// The pair index must answer exactly like the linear scans it replaces,
    /// including duplicate entries and pairs whose endpoints were reordered
    /// by `remove_body`.
    #[test]
    fn pair_index_matches_linear_lookup() {
        let mut engine = mixed_scene(3);
        let point = |ra: Vec3| AvbdPoint {
            ra,
            rb: Vec3::ZERO,
            lam: [0.0; ANGULAR_OFFSET],
            pen: [PENALTY_INIT; ANGULAR_OFFSET],
            stuck: true,
            roll_lam: [0.0; ANGULAR_OFFSET],
        };
        let pair = |a: usize, b: usize, n: Vec3, points: Vec<AvbdPoint>| AvbdPair {
            a,
            b,
            n,
            mu: [0.0; 2],
            gap: 0.0,
            points,
        };
        // Inverted endpoint order plus a duplicate: first wins, like `position`.
        engine.pairs.push(pair(5, 2, Vec3::Y, vec![point(Vec3::X)]));
        engine.pairs.push(pair(2, 5, Vec3::X, vec![point(Vec3::Y)]));
        engine.pairs.push(pair(5, 2, Vec3::Z, Vec::new()));
        let index = engine.pair_index();
        for ia in 0..engine.bodies.len() {
            for ib in 0..engine.bodies.len() {
                let linear = engine.pairs.iter().position(|p| p.a == ia && p.b == ib);
                assert_eq!(index.get(&(ia, ib)).copied(), linear, "({ia}, {ib})");
            }
        }
    }
}
