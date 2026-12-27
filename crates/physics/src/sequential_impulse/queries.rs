//! Raycast and shapecast queries: conservative advancement, swept-shape
//! overlap tests and exact per-shape ray hits.

use glam::{Quat, Vec3};

use crate::body::RigidBody;
use crate::constants::{CCD_TRAVEL_GATE_FRACTION, NEAR_ZERO, SHAPE_TOUCH};
use crate::distance;
use crate::flags::HitKind;
use crate::math::{Ray, RaycastHit};
use crate::shape::Shape;

use super::SequentialImpulseEngine;
use super::*;

/// Numerical zero for degenerate guards: denominators, lengths and polynomial
/// coefficients at or below this magnitude are treated as exactly zero
/// (singular solve, zero-length direction, repeated root).
const DEGENERATE_EPS: f32 = crate::constants::DEGENERATE_LEN2;

/// Minimum meaningful segment length: shorter extents are treated as
/// collapsed (no sweep direction, no bound worth keeping).
const MIN_SEGMENT_LENGTH: f32 = NEAR_ZERO;

/// Edge-cross length floor for OBB SAT candidates (m): shorter means
/// nearly parallel edges, so the axis is dropped.
const PARALLEL_EDGE_EPS: f32 = 1e-3;
/// Overlap / SAT margin for swept-shape discrete probes (m).
const OVERLAP_EPS: f32 = 1e-5;
/// Angular-CCD touch band (m): tighter than [`SHAPE_TOUCH`] so binary
/// refine does not stop a hair short of the contact.
const ANGULAR_CCD_TOUCH: f32 = 1e-5;
/// Binary-search refine iterations inside the angular TOI bracket.
const BINARY_REFINE_ITERS: usize = 10;
/// Minimum fractional advance of the angular CA loop.
const CA_FRACTION_EPS: f32 = 1e-4;
/// Max rotation per adaptive CCD slice (rad, 30°): the sweep range is split
/// into `ceil(angle / this)` slices so the per-slice Lipschitz bound stays
/// tight for fast spinners; slow spins keep the single-slice path.
const MAX_ROT_PER_CCD_SLICE: f32 = std::f32::consts::FRAC_PI_6;
/// Hard cap on adaptive slices: bounds per-pair oracle calls for extreme
/// spins; the CA loop inside each slice still converges by its bound.
const MAX_CCD_SLICES: usize = 16;
/// Default sweep budget (Rapier `max_ccd_substeps` analog): matches the
/// legacy fixed 32-iteration CA loop, so default scenes are bit-identical.
pub(crate) const DEFAULT_MAX_CCD_SUBSTEPS: usize = 32;
/// Explicit BVH walk stack for mesh raycasts (same depth as distance).
/// Midpoint / half-span scale for CCD and heightfield grid math.
const HALF: f32 = 0.5;

/// P5 compat: compound raycast — minimum over children, each queried in
pub(crate) use ornis_physics_core::collision::raycast::{raycast_body_hit, raycast_shape_hit};

/// Candidate returned by the linear or angular continuous collision query.
pub struct ContinuousHit {
    /// Travel fraction at impact (0..1).
    pub fraction: f32,
    /// Impact normal.
    pub normal: Vec3,
    /// Hit body handle.
    pub handle: crate::body::BodyHandle,
    /// Origin of the hit (linear vs angular sweep).
    pub kind: HitKind,
    /// World contact point on the mover at the hit fraction (angular hits
    /// only): the response levers the spin off it instead of killing it.
    pub contact: Option<Vec3>,
}

impl ContinuousHit {
    /// `true` when the hit came from the angular sweep (compat for the
    /// legacy `angular: bool` field).
    pub fn angular(&self) -> bool {
        self.kind.is_angular()
    }
}

pub(crate) fn shape_min_dimension(shape: &Shape) -> f32 {
    match shape {
        Shape::Sphere { radius } => *radius,
        Shape::Box { half_extents } => half_extents.min_element(),
        Shape::Capsule { radius, .. } => *radius,
        Shape::Cylinder {
            radius,
            half_height,
        } => radius.min(*half_height),
        // The apex is a point: arm CCD early (half the box rule).
        Shape::Cone {
            radius,
            half_height,
        } => HALF * radius.min(*half_height),
        Shape::ConvexHull(hull) => HALF * hull.min_extent(),
        Shape::Heightfield(hf) => HALF * hf.cell(),
        Shape::TriMesh(mesh) => HALF * mesh.min_feature(),
        // P5 compat: thinnest child wins (empty unions never sweep); the
        // rounded gate is the tighter of the inner gate and the skin
        // diameter (conservative: extra sweeps, never tunneling);
        // half-spaces are static-only and never sweep as movers.
        Shape::Compound { shapes } => shapes
            .iter()
            .map(|(child, _)| shape_min_dimension(child))
            .fold(f32::INFINITY, f32::min),
        Shape::Round {
            inner,
            border_radius,
        } => shape_min_dimension(inner).min(border_radius.max(0.0) * 2.0),
        Shape::HalfSpace { .. } => f32::INFINITY,
    }
}

fn shape_max_radius(shape: &Shape) -> f32 {
    match shape {
        Shape::Sphere { radius } => *radius,
        Shape::Box { half_extents } => half_extents.length(),
        Shape::Capsule {
            radius,
            half_height,
        } => half_height + radius,
        Shape::Cylinder {
            radius,
            half_height,
        } => (radius * radius + half_height * half_height).sqrt(),
        Shape::Cone {
            radius,
            half_height,
        } => (radius * radius + half_height * half_height).sqrt(),
        Shape::ConvexHull(hull) => hull
            .vertices()
            .iter()
            .map(|v| v.length())
            .fold(0.0f32, f32::max),
        Shape::Heightfield(hf) => hf.local_extents().length() + hf.local_center().length(),
        Shape::TriMesh(mesh) => mesh.bound_radius(),
        // P5 compat: worst child radius plus its offset (empty unions span
        // nothing); rounded shapes grow by the skin. Half-spaces use a
        // large FINITE stand-in (not infinity: the angular CCD bound
        // multiplies by the angle, and `inf * 0.0` is NaN — the travel
        // gates still always skip them, see `shape_min_dimension`).
        Shape::Compound { shapes } => {
            let mut bound = 0.0f32;
            for (child, pose) in shapes {
                bound = bound.max(shape_max_radius(child) + pose.position.length());
            }
            bound
        }
        Shape::Round {
            inner,
            border_radius,
        } => shape_max_radius(inner) + border_radius.max(0.0),
        Shape::HalfSpace { .. } => f32::MAX,
    }
}

fn shape_rotation_sensitive(shape: &Shape) -> bool {
    !matches!(shape, Shape::Sphere { .. })
}

/// Orientation at a fraction of the current substep's angular motion.
pub(crate) fn swept_orientation(body: &RigidBody, sub_dt: f32, fraction: f32) -> Quat {
    (Quat::from_scaled_axis(body.angular_velocity * (sub_dt * fraction)) * body.orientation)
        .normalize()
}

/// Exact shape distance at a pose on the combined linear/angular sweep.
fn swept_distance(
    body: &RigidBody,
    target: distance::ShapeRef<'_>,
    displacement: Vec3,
    sub_dt: f32,
    fraction: f32,
) -> distance::Distance {
    distance::shape_distance(
        distance::ShapeRef {
            shape: &body.shape,
            pos: body.position + displacement * fraction,
            rot: swept_orientation(body, sub_dt, fraction),
        },
        target,
    )
}

/// Conservative overlap predicate for a swept pose. OBB pairs use SAT because
/// the generic OBB distance oracle is unsigned while overlapping boxes need a
/// signed contact decision; the other pairs use their analytic signed distance.
fn swept_shape_overlaps(
    body: &RigidBody,
    target: distance::ShapeRef<'_>,
    displacement: Vec3,
    sub_dt: f32,
    fraction: f32,
) -> bool {
    let position = body.position + displacement * fraction;
    let orientation = swept_orientation(body, sub_dt, fraction);
    match (&body.shape, target.shape) {
        (
            Shape::Box {
                half_extents: half_a,
            },
            Shape::Box {
                half_extents: half_b,
            },
        ) => obb_sat(
            position,
            *half_a,
            orientation,
            target.pos,
            *half_b,
            target.rot,
            OVERLAP_EPS,
        )
        .is_some(),
        _ => {
            let distance = distance::shape_distance(
                distance::ShapeRef {
                    shape: &body.shape,
                    pos: position,
                    rot: orientation,
                },
                target,
            );
            distance.dist <= OVERLAP_EPS
        }
    }
}

/// Signed separation between a mover at `mover_pos` (frozen orientation
/// `mover_rot`) and a target. Box-box uses the SAT separation — the
/// vertex/edge distance oracle is unsigned and cannot see overlap, so the
/// shared `cast_shape` is blind to box-vs-box crossings and the kinematic
/// sweep advances on this instead. Every other pair uses the exact signed
/// distance (same oracle as the linear cast). Positive = separated.
pub fn sweep_gap(
    mover_shape: &Shape,
    mover_pos: Vec3,
    mover_rot: Quat,
    target: distance::ShapeRef<'_>,
) -> f32 {
    if let (Shape::Box { half_extents: ha }, Shape::Box { half_extents: hb }) =
        (mover_shape, target.shape)
    {
        let aa = [
            mover_rot * Vec3::X,
            mover_rot * Vec3::Y,
            mover_rot * Vec3::Z,
        ];
        let ba = [
            target.rot * Vec3::X,
            target.rot * Vec3::Y,
            target.rot * Vec3::Z,
        ];
        // Separation = max over axes of the negated overlap (Ericson,
        // RTCD §5.1.9): positive while apart, negative while penetrating.
        let mut sep = f32::MIN;
        for u in aa.into_iter().chain(ba) {
            let overlap = obb_overlap_on(mover_pos, *ha, mover_rot, target.pos, *hb, target.rot, u);
            sep = sep.max(-overlap);
        }
        for ai in &aa {
            for bi in &ba {
                let c = ai.cross(*bi);
                if c.length() < PARALLEL_EDGE_EPS {
                    continue;
                }
                let overlap = obb_overlap_on(
                    mover_pos,
                    *ha,
                    mover_rot,
                    target.pos,
                    *hb,
                    target.rot,
                    c.normalize(),
                );
                sep = sep.max(-overlap);
            }
        }
        return sep;
    }
    distance::shape_distance(
        distance::ShapeRef {
            shape: mover_shape,
            pos: mover_pos,
            rot: mover_rot,
        },
        target,
    )
    .dist
}

/// Conservative advancement of one kinematic step segment against one
/// target. Tunnel-proof: every advance is bounded by the exact signed gap
/// ([`sweep_gap`]), so no feature can be crossed mid-step; rotation is
/// frozen, like the linear cast. Returns the absolute travel distance and
/// the sweep normal (pointing back toward the mover, `cast_shape`
/// convention). Touching at t=0 reports no hit — resting contact is the
/// discrete solver's job.
pub fn kinematic_cast(
    mover_shape: &Shape,
    mover_rot: Quat,
    from: Vec3,
    displacement: Vec3,
    target: distance::ShapeRef<'_>,
) -> Option<(f32, Vec3)> {
    let len = displacement.length();
    if len < MIN_SEGMENT_LENGTH {
        return None;
    }
    let dir = displacement / len;
    const MAX_ITERS: usize = 32;
    let mut t = 0.0f32;
    for _ in 0..MAX_ITERS {
        let pos = from + dir * t;
        let gap = sweep_gap(mover_shape, pos, mover_rot, target);
        if gap <= SHAPE_TOUCH {
            if t > 0.0 {
                // Witnesses at the touching pose: near-zero gap, so even the
                // unsigned OBB oracle reads a valid contact frame here.
                let d = distance::shape_distance(
                    distance::ShapeRef {
                        shape: mover_shape,
                        pos,
                        rot: mover_rot,
                    },
                    target,
                );
                let n = (d.point_a - d.point_b).normalize_or(-dir);
                return Some((t, n));
            }
            return None;
        }
        t += gap - SHAPE_TOUCH * HALF;
        if t >= len {
            break;
        }
    }
    None
}

/// Energy-neutral cap for a spin correction `delta`: walk back along it to
/// the closed-form neutral point `t = (d·Iω)/E(d)` when the full correction
/// would add rotational energy (stiff anisotropic levers). Pure arithmetic,
/// hence deterministic; degenerate inputs return `omega` unchanged.
fn cap_spin_correction(omega: Vec3, inertia: Vec3, orientation: Quat, delta: Vec3) -> Vec3 {
    let out = omega - delta;
    // Body-frame energies: E(Ω) = ½ΣIᵢwᵢ². Exact correction first; if it
    // would inject energy, walk back along `delta` to the neutral point.
    let qb = orientation.conjugate();
    let wb = qb * omega;
    let db = qb * delta;
    let iw = inertia * wb;
    let e_omega = HALF * iw.dot(wb);
    let e_out = HALF * (inertia * (wb - db)).dot(wb - db);
    if e_out <= e_omega {
        return out;
    }
    let e_d = HALF * (inertia * db).dot(db);
    if !e_d.is_finite() || e_d <= 0.0 {
        return omega;
    }
    let t = db.dot(iw) / e_d;
    if !t.is_finite() || t <= 0.0 {
        return omega;
    }
    omega - delta * t.min(1.0)
}

/// Frictionless spin response for a CCD stop: remove exactly the spin that
/// drives the contact point into the surface, keep the tangential spin.
/// The correction follows a frictionless contact impulse — `Δω = J·I⁻¹m`
/// with the lever `m = r_c×n̂` and `J = −vn/((I⁻¹m)·m)`, `vn = ((ω×r_c)·n̂)`
/// the approach speed (`n̂` points from the target back toward the mover, so
/// approach is `vn < 0`). Consequences: for isotropic inertia this is the
/// minimum-norm projection; for planar motion with an in-plane contact
/// normal it reduces exactly to the old full stop — the fix only changes
/// contacts with a genuine out-of-plane lever (scrapes keep tangential
/// spin instead of dying). No angular restitution here (inelastic) — the
/// restitution-aware path is [`ccd_impact_velocity`]; friction stays with
/// the contact/joint passes.
///
/// The energy-neutral `cap_spin_correction` applies (see its docs).
/// Pure arithmetic, hence deterministic. Degenerate lever or a separating
/// contact returns `omega` unchanged (never NaN).
pub fn remove_angular_approach(
    omega: Vec3,
    inertia: Vec3,
    orientation: Quat,
    lever: Vec3,
    normal: Vec3,
) -> Vec3 {
    let m = lever.cross(normal);
    let im = mul_inv_inertia(inertia, orientation, m);
    let denom = im.dot(m);
    if !denom.is_finite() || denom <= DEGENERATE_EPS {
        return omega;
    }
    let vn = omega.cross(lever).dot(normal);
    if !vn.is_finite() || vn >= 0.0 {
        return omega;
    }
    cap_spin_correction(omega, inertia, orientation, im * (vn / denom))
}

/// Linear CCD velocity change for the mover and the target.
///
/// `mover` and `target` are `(velocity, inverse mass)`. `normal` points
/// back toward the mover, so a closing pair has `vn < 0`. A static,
/// kinematic, or sleeping target (`target_dynamic == false`) reproduces
/// the mover-only response with the same operations as before:
/// `Δv = -normal * bounce * (v_mover · normal)`, and the target delta is
/// zero. Two awake dynamics share `J = -bounce * vn / (inv_m + inv_t)`
/// with `vn = (v_mover - v_target) · normal`, so the pair's momentum is
/// unchanged. Kinematic velocity is not folded into the static-path `vn`.
pub(crate) fn linear_ccd_deltas(
    mover: (Vec3, f32),
    target: (Vec3, f32),
    normal: Vec3,
    restitution: f32,
    target_dynamic: bool,
) -> (Vec3, Vec3) {
    let (v_mover, inv_mover) = mover;
    let (v_target, inv_target) = target;
    if !target_dynamic {
        let vn = v_mover.dot(normal);
        if vn >= 0.0 {
            return (Vec3::ZERO, Vec3::ZERO);
        }
        let bounce = if vn < -1.0 { 1.0 + restitution } else { 1.0 };
        return (-normal * (bounce * vn), Vec3::ZERO);
    }
    let vn = (v_mover - v_target).dot(normal);
    if !vn.is_finite() || vn >= 0.0 {
        return (Vec3::ZERO, Vec3::ZERO);
    }
    let bounce = if vn < -1.0 { 1.0 + restitution } else { 1.0 };
    let denom = inv_mover + inv_target;
    if !denom.is_finite() || denom <= 0.0 {
        return (Vec3::ZERO, Vec3::ZERO);
    }
    let j = -bounce * vn / denom;
    (normal * (j * inv_mover), -normal * (j * inv_target))
}

/// Unified one-shot impact for an angular CCD hit: the contact-point velocity
/// `v_c = v + ω×r_c` (spin counts toward the approach, not just the center
/// motion), a textbook rigid-body impulse `J = −(1+e)·vn_c/denom` with
/// `denom = inv_mass + (I⁻¹m)·m`, restitution `e` above the shared 1 m/s
/// contact-speed threshold (otherwise inelastic). Tangential surface motion
/// is preserved — friction is the discrete solver's job next substep (it
/// sees a clean touching contact thanks to the clamp+backoff), so CCD never
/// double-applies it. The linear part applies fully (center-mass, bounded);
/// the spin part goes through `cap_spin_correction`. Pure arithmetic,
/// hence deterministic.
#[allow(clippy::too_many_arguments)]
pub fn ccd_impact_velocity(
    velocity: Vec3,
    omega: Vec3,
    inv_mass: f32,
    inertia: Vec3,
    orientation: Quat,
    lever: Vec3,
    normal: Vec3,
    restitution: f32,
) -> (Vec3, Vec3) {
    let contact_vel = velocity + omega.cross(lever);
    let vn_c = contact_vel.dot(normal);
    if !vn_c.is_finite() || vn_c >= 0.0 || !inv_mass.is_finite() || inv_mass <= 0.0 {
        return (velocity, omega);
    }
    let e = if vn_c < -1.0 { restitution } else { 0.0 };
    let m = lever.cross(normal);
    let im = mul_inv_inertia(inertia, orientation, m);
    let denom = inv_mass + im.dot(m);
    if !denom.is_finite() || denom <= DEGENERATE_EPS {
        return (velocity, omega);
    }
    let impulse = -(1.0 + e) * vn_c / denom;
    let new_velocity = velocity + normal * (impulse * inv_mass);
    let new_omega = cap_spin_correction(omega, inertia, orientation, im * -impulse);
    (new_velocity, new_omega)
}

fn find_linear_continuous_hit(
    bodies: &[RigidBody],
    mover_index: usize,
    displacement: Vec3,
) -> Option<ContinuousHit> {
    let body = &bodies[mover_index];
    if body.is_trigger {
        return None;
    }
    let length = displacement.length();
    let min_dimension = shape_min_dimension(&body.shape);
    if length <= CCD_TRAVEL_GATE_FRACTION * min_dimension {
        return None;
    }
    let mover_layer = body.collision_layer;
    let mover_mask = body.collision_mask;
    let mover = distance::ShapeRef {
        shape: &body.shape,
        pos: body.position,
        rot: body.orientation,
    };
    let targets = bodies
        .iter()
        .enumerate()
        .filter(move |&(handle, target)| {
            handle != mover_index
                && !target.is_trigger
                && mover_mask & target.collision_layer != 0
                && target.collision_mask & mover_layer != 0
        })
        .map(|(handle, target)| {
            (
                crate::body::BodyHandle::from(handle),
                distance::ShapeRef {
                    shape: &target.shape,
                    pos: target.position,
                    rot: target.orientation,
                },
            )
        });
    distance::cast_shape(mover, displacement, targets).map(|hit| ContinuousHit {
        fraction: (hit.t / length).clamp(0.0, 1.0),
        normal: hit.normal,
        handle: hit.handle,
        kind: HitKind::Linear,
        contact: None,
    })
}

/// Outcome of one budgeted angular sweep against one target.
#[derive(Clone, Copy, Debug, PartialEq)]
enum AngularSweep {
    /// No overlap on the whole range (or resting at fraction 0, which is
    /// the discrete solver's job).
    Miss,
    /// First overlap bracketed and binary-refined: tunnel-free TOI.
    Hit(f32),
    /// The iteration budget ran out before the sweep finished: `f` is the
    /// proven-safe lower bound reached so far (every advance was `≤ gap/μ`,
    /// so no crossing happened before it). Clamping there is the explicit
    /// fallback — early and safe, but without the TOI precision guarantee.
    Capped(f32),
}

/// Conservative-advancement first overlap for the combined linear+angular
/// sweep. Uses the exact distance at each pose and the uniform bound
/// `|displacement| + max_radius*angle` per unit fraction.
///
/// Why the uniform bound is enough (and deliberately kept): the mover is
/// rigid and the target frozen, so the gap is Lipschitz in the fraction with
/// exactly this constant — the distance cannot change faster than the
/// fastest surface point. A step of `gap/μ` therefore varies the gap by at
/// most `gap`: a pass-through must land interpenetrating, never straddling,
/// so the per-iterate overlap check plus the binary refine catch every
/// crossing for any feature thickness. Any "tighter" witness-based bound
/// would break this (witness switches mid-step), trading a proof for fewer
/// iterations — not worth it; separated pairs already exit in 1–2 oracle
/// calls, only grazing approaches walk the full budget.
///
/// Budgeted sweep core: adaptive angular slices with conservative
/// advancement inside each slice.
///
/// P4 rotational sweep: the range is split into adaptive slices
/// (`ceil(|w|*sub_dt / 30°)` slices, capped). Each slice head is skipped
/// when the exact gap proves it empty (`gap > span*slice_width` under the
/// global `span` Lipschitz bound); otherwise the slice runs the legacy
/// conservative-advancement loop under that same global bound, so the
/// single-slice path is bit-identical to it. The binary refine stays as
/// the fallback precision stage inside the bracketing slice. `max_iters`
/// of `0` disables the sweep (explicit off, never counted as a cap).
fn first_angular_overlap_fraction_budgeted(
    body: &RigidBody,
    target: distance::ShapeRef<'_>,
    displacement: Vec3,
    sub_dt: f32,
    max_iters: usize,
) -> AngularSweep {
    if swept_shape_overlaps(body, target, displacement, sub_dt, 0.0) {
        return AngularSweep::Miss;
    }
    let angle = (body.angular_velocity * sub_dt).length();
    let span = displacement.length() + shape_max_radius(&body.shape) * angle;
    if span < MIN_SEGMENT_LENGTH || max_iters == 0 {
        return AngularSweep::Miss;
    }
    // Adaptive slice count from the substep rotation: one slice for slow
    // spins (bit-identical to the legacy single-range loop), more for fast
    // ones so the per-slice bound stays tight. Never more slices than the
    // iteration budget (each slice costs at least one oracle call).
    let slices = ((angle / MAX_ROT_PER_CCD_SLICE).ceil() as usize)
        .clamp(1, MAX_CCD_SLICES)
        .min(max_iters);
    let mut remaining = max_iters;
    let mut f = 0.0f32;
    let mut prev_f = 0.0f32;
    for s in 0..slices {
        let slice_end = (s as f32 + 1.0) / slices as f32;
        // Sound skip-ahead over a provably empty slice head: the gap is
        // `span`-Lipschitz in the fraction (rigid mover, frozen target), so
        // `gap(f) > span*(slice_end - f)` means no touch is possible before
        // the slice end. Skips never consume the iteration budget (at most
        // `MAX_CCD_SLICES` of them, statically bounded); the budget guards
        // the unbounded CA loop below.
        // (The slice width must NOT be used as a stepping divisor instead:
        // it bounds the total variation over the slice, not the rate — a
        // `gap/local` step could jump over the surface.)
        if f < slice_end {
            if remaining == 0 {
                return AngularSweep::Capped(f.clamp(CA_FRACTION_EPS, 1.0));
            }
            let d = swept_distance(body, target, displacement, sub_dt, f);
            let gap = d.dist - ANGULAR_CCD_TOUCH * HALF;
            if gap > span * (slice_end - f) {
                prev_f = f;
                f = slice_end;
                continue;
            }
        }
        loop {
            if f >= slice_end {
                break;
            }
            if remaining == 0 {
                return AngularSweep::Capped(f.clamp(CA_FRACTION_EPS, 1.0));
            }
            if swept_shape_overlaps(body, target, displacement, sub_dt, f) {
                if f <= 0.0 {
                    return AngularSweep::Miss;
                }
                // Binary refine the bracket [prev_f, f] for sub-sample precision.
                let mut low = prev_f;
                let mut high = f;
                for _ in 0..BINARY_REFINE_ITERS {
                    let mid = (low + high) * HALF;
                    if swept_shape_overlaps(body, target, displacement, sub_dt, mid) {
                        high = mid;
                    } else {
                        low = mid;
                    }
                }
                return AngularSweep::Hit(high);
            }
            let d = swept_distance(body, target, displacement, sub_dt, f);
            // `d.dist` is the exact surface gap (positive = separated). Advance
            // by at most the gap over the worst-case point speed.
            let gap = d.dist - ANGULAR_CCD_TOUCH * HALF;
            if gap <= 0.0 {
                // Numerically touching — treat as overlap at next fraction.
                let next = (f + CA_FRACTION_EPS).min(slice_end);
                if swept_shape_overlaps(body, target, displacement, sub_dt, next) {
                    return AngularSweep::Hit(next);
                }
                return AngularSweep::Miss;
            }
            // `room.max(EPS)`: advancing past the slice end by < EPS only
            // moves the next probe onto the boundary (the bracket stays
            // valid); without the floor `clamp` would panic on `min > max`
            // a hair before any range end — including 1.0 in the legacy
            // single-slice loop.
            let room = slice_end - f;
            let step = (gap / span).clamp(CA_FRACTION_EPS, room.max(CA_FRACTION_EPS));
            remaining -= 1;
            prev_f = f;
            f += step;
            if f <= prev_f {
                return AngularSweep::Miss;
            }
        }
        prev_f = f;
    }
    AngularSweep::Miss
}

/// Fully analytic angular CCD: conservative advancement along the screw
/// motion `pos(t)=pos0+disp*t, rot(t)=slerp(angVel*t)` using the exact
/// distance oracle. No 5° sampling — the bound guarantees zero tunneling
/// for any thin feature, any angle.
pub fn find_angular_continuous_hit(
    bodies: &[RigidBody],
    mover_index: usize,
    displacement: Vec3,
    sub_dt: f32,
) -> Option<ContinuousHit> {
    find_angular_continuous_hit_with_budget(
        bodies,
        mover_index,
        displacement,
        sub_dt,
        DEFAULT_MAX_CCD_SUBSTEPS,
    )
    .0
}

/// Budgeted angular sweep (P4 rotational CCD, Rapier-bullet parity):
/// bullets ([`RigidBody::ccd_enabled`]) always sweep the nonlinear path
/// regardless of the travel gate; non-bullet bodies keep the legacy gated
/// policy. Returns the earliest hit plus whether the accepted clamp is a
/// best-effort cap fallback (the iteration budget ran out on the winning
/// pair — clamp without the TOI precision guarantee). A capped rival that
/// loses to an earlier clean hit is NOT reported: the applied clamp is
/// proven then.
pub(crate) fn find_angular_continuous_hit_with_budget(
    bodies: &[RigidBody],
    mover_index: usize,
    displacement: Vec3,
    sub_dt: f32,
    max_iters: usize,
) -> (Option<ContinuousHit>, bool) {
    let body = &bodies[mover_index];
    if body.is_trigger || !shape_rotation_sensitive(&body.shape) {
        return (None, false);
    }
    // Travel gate, mirror of the linear one (`0.5 * min_dimension` on
    // displacement): rotation alone cannot defeat the discrete phase unless
    // its fastest surface point moves more than half the thinnest feature
    // within the substep. Thin bodies arm CCD at small angles (they tunnel
    // easily); chunky bodies only at large ones — cheaper than a flat angle
    // for cubes, stricter than one for blades. Bullets bypass the gate and
    // always sweep (Rapier `ccd_enabled` parity).
    let angle = (body.angular_velocity * sub_dt).length();
    if !body.ccd_enabled
        && shape_max_radius(&body.shape) * angle
            <= CCD_TRAVEL_GATE_FRACTION * shape_min_dimension(&body.shape)
    {
        return (None, false);
    }
    let bound = displacement.length() + shape_max_radius(&body.shape) * angle;
    if bound < MIN_SEGMENT_LENGTH {
        return (None, false);
    }
    let mover_layer = body.collision_layer;
    let mover_mask = body.collision_mask;
    let mut best: Option<ContinuousHit> = None;
    let mut best_capped = false;

    for (handle, target) in bodies.iter().enumerate() {
        if handle == mover_index
            || target.is_trigger
            || mover_mask & target.collision_layer == 0
            || target.collision_mask & mover_layer == 0
        {
            continue;
        }
        let target_ref = distance::ShapeRef {
            shape: &target.shape,
            pos: target.position,
            rot: target.orientation,
        };
        let (fraction, capped) = match first_angular_overlap_fraction_budgeted(
            body,
            target_ref,
            displacement,
            sub_dt,
            max_iters,
        ) {
            AngularSweep::Miss => continue,
            AngularSweep::Hit(f) => (f, false),
            AngularSweep::Capped(f) => (f, true),
        };
        // Earliest fraction wins regardless of proof status (a capped bound
        // is still a safe lower bound: no crossing happened before it, so
        // accepting it can only stop early, never tunnel).
        let earliest = match &best {
            None => true,
            Some(b) => fraction < b.fraction,
        };
        if !earliest {
            continue;
        }
        let distance = swept_distance(body, target_ref, displacement, sub_dt, fraction);
        let position = body.position + displacement * fraction;
        let fallback = (position - target.position).normalize_or(Vec3::Y);
        let normal = (distance.point_a - distance.point_b).normalize_or(fallback);
        best = Some(ContinuousHit {
            fraction,
            normal,
            handle: crate::body::BodyHandle::from(handle),
            kind: HitKind::Angular,
            contact: Some(distance.point_a),
        });
        best_capped = capped;
    }
    (best, best_capped)
}

fn choose_continuous_hit(
    best: Option<ContinuousHit>,
    candidate: Option<ContinuousHit>,
) -> Option<ContinuousHit> {
    match (best, candidate) {
        (None, candidate) => candidate,
        (best, None) => best,
        (Some(best), Some(candidate)) => Some(if candidate.fraction < best.fraction {
            candidate
        } else {
            best
        }),
    }
}

/// Find the earliest linear or angular time of impact for one dynamic body,
/// threading the angular sweep budget through. Reports whether the accepted
/// clamp is a cap fallback (see
/// [`find_angular_continuous_hit_with_budget`]). The linear sweep is
/// unbudgeted (fixed 24-iteration loop, unchanged); a capped angular rival
/// that loses to an earlier linear hit is not reported.
pub(crate) fn find_continuous_hit_with_budget(
    bodies: &[RigidBody],
    mover_index: usize,
    displacement: Vec3,
    sub_dt: f32,
    max_iters: usize,
) -> (Option<ContinuousHit>, bool) {
    let linear = find_linear_continuous_hit(bodies, mover_index, displacement);
    let (angular, angular_capped) = find_angular_continuous_hit_with_budget(
        bodies,
        mover_index,
        displacement,
        sub_dt,
        max_iters,
    );
    // The cap flag belongs to the angular candidate: it counts only when
    // the angular clamp is the one applied (earlier than any linear hit).
    let capped = angular_capped
        && match (&linear, &angular) {
            (Some(l), Some(a)) => a.fraction < l.fraction,
            (None, Some(_)) => true,
            _ => false,
        };
    let hit = choose_continuous_hit(linear, angular);
    (hit, capped)
}

/// Ray/sphere intersection in the shape's local frame. The returned normal is
impl SequentialImpulseEngine {
    pub(crate) fn raycast_body(
        &self,
        ray: &Ray,
        handle: crate::body::BodyHandle,
        max_dist: f32,
    ) -> Option<RaycastHit> {
        raycast_body_hit(&self.bodies[handle.index()], handle, ray, max_dist)
    }
}
