//! Two-bone and look-at solver mechanics (`docs/animation-design.md`
//! §8.2, §8.6): forward kinematics, the aim fold and the local-TRS
//! writes. Pure functions of `(pose, constraint)`; [`FkScratch`] carries
//! the per-frame buffers, so a solve allocates nothing. The effector
//! model and the sample stage live in [`crate::ik`].

use glam::{Quat, Vec3};

use crate::ik::{LookAt, ThreeBoneIk, TwoBoneIk, TwoBonePole};
use crate::{JointId, JointTrs};

/// Bone-length floor for the solver: degenerate chains never move.
const ZERO_LENGTH: f32 = 1e-6;

/// Squared length below which an aim axis or a target offset is not a
/// direction. Shared by the look-at solver and the effector validation.
const AIM_EPSILON_SQ: f32 = 1e-12;

/// A finite direction: not NaN and longer than [`AIM_EPSILON_SQ`].
pub(crate) fn axis_ok(axis: Vec3) -> bool {
    axis.is_finite() && axis.length_squared() > AIM_EPSILON_SQ
}

/// The aim of one chain: the model-space parent rotations of the base
/// and hinge, the model-space deltas that put the effector on the
/// target, and how far to apply them.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Aim {
    parent_root: Quat,
    parent_mid: Quat,
    delta_root: Quat,
    delta_mid: Quat,
    weight: f32,
}

/// The rotation that takes direction `from` onto direction `to` — the
/// solver's rotation construction, its own seam.
pub(crate) fn arc_rotation(from: Vec3, to: Vec3) -> Quat {
    Quat::from_rotation_arc(from, to)
}

/// Reusable forward-kinematics buffers of the IK solvers (design §8.2).
///
/// The caller keeps one across calls — hosts hold it in their own state,
/// the sampler keeps one in its frame scratch — so [`solve_two_bone_ik`]
/// and [`solve_look_at`] allocate nothing per solve (the same
/// `*Scratch` contract as the fade shares and the tree weights). Filled
/// in place: one buffer serves skeletons of any joint count back to
/// back.
#[derive(Debug, Default)]
pub struct FkScratch {
    /// Model-space rotations of every joint, parents before children.
    pub(crate) model_rot: Vec<Quat>,
    /// Model-space positions of every joint, parents before children.
    pub(crate) model_pos: Vec<Vec3>,
    /// Input local rotations saved by the CCD solve (`solve_ccd_ik`)
    /// before its iterations, for the one weight blend at the end.
    pub(crate) orig_rot: Vec<Quat>,
}

/// Forward kinematics into `buf` (in place): model-space rotations and
/// positions of every joint (parents before children). Pure.
pub(crate) fn fk_model(trs: &[JointTrs], parents: &[Option<JointId>], buf: &mut FkScratch) {
    buf.model_rot.clear();
    buf.model_rot.resize(trs.len(), Quat::IDENTITY);
    buf.model_pos.clear();
    buf.model_pos.resize(trs.len(), Vec3::ZERO);
    for (index, local) in trs.iter().enumerate() {
        let (rotation, origin) = match parents.get(index).copied().flatten() {
            Some(parent) if parent.index() < index => (
                buf.model_rot[parent.index()] * local.rotation,
                buf.model_pos[parent.index()] + buf.model_rot[parent.index()] * local.translation,
            ),
            _ => (local.rotation, local.translation),
        };
        buf.model_rot[index] = rotation;
        buf.model_pos[index] = origin;
    }
}

/// The aim that puts the `root → mid → end` chain on `target` (clamped
/// to arm reach) — or `None` for a non-chain or degenerate geometry.
/// Pure: validation, the fold and the bend axis kept from the pose.
///
/// The bend side is the pose's own hinge, from its bend normal
/// `(mid - root) × (end - mid)`: projecting the base bone onto the
/// target line flips the hinge whenever the bone crosses that line
/// (knees bending backwards under foot goals). Straight poses fall
/// back to those projections, then to a deterministic arbitrary plane.
pub(crate) fn fold_chain(
    fk: &FkScratch,
    parents: &[Option<JointId>],
    chain: (usize, usize, usize),
    target: Vec3,
    weight: f32,
) -> Option<Aim> {
    fold_chain_side(fk, parents, chain, target, weight, None)
}

/// [`fold_chain`] with an optional explicit bend side (design §8.10): a
/// `pole` point replaces the pose's own plane, projected perpendicular to
/// the root→target direction. A degenerate projection falls back to the
/// pose's plane (the same gates as the implicit form).
// qual:allow(complexity, max_function_lines=88) reason: "validation, the chain walk, the bend side and the aim are the CPU reference's one function; the GPU mirrors it statement for statement"
pub(crate) fn fold_chain_side(
    fk: &FkScratch,
    parents: &[Option<JointId>],
    chain: (usize, usize, usize),
    target: Vec3,
    weight: f32,
    pole: Option<Vec3>,
) -> Option<Aim> {
    let (root, mid, end) = chain;
    let bound = root.max(mid).max(end);
    if bound >= fk.model_pos.len()
        || parents.len() != fk.model_pos.len()
        || !target.is_finite()
        || weight <= 0.0
    {
        return None;
    }
    // Chain check: the walk from `end` upward passes `mid`, then `root`.
    let (mut found_mid, mut found_root) = (false, false);
    let mut cursor = parents[end];
    for _ in 0..parents.len() {
        let Some(id) = cursor else {
            break;
        };
        let index = id.index();
        if index == mid {
            found_mid = true;
        }
        if index == root {
            found_root = found_mid;
        }
        if index >= parents.len() {
            break;
        }
        cursor = parents[index];
    }
    if !found_root {
        return None;
    }
    let (model_rot, model_pos) = (&fk.model_rot[..], &fk.model_pos[..]);
    let (u, v) = (
        model_pos[mid] - model_pos[root],
        model_pos[end] - model_pos[mid],
    );
    let (l1, l2) = (u.length(), v.length());
    if l1 <= ZERO_LENGTH || l2 <= ZERO_LENGTH {
        return None;
    }
    let to_target = target - model_pos[root];
    let d_raw = to_target.length();
    if d_raw <= ZERO_LENGTH {
        return None;
    }
    let dir_t = to_target / d_raw;
    let mut side = dir_t.cross(u.cross(v) / (l1 * l2));
    if let Some(pole) = pole {
        // The explicit plane: the pole's component off the target line.
        side = pole - dir_t * pole.dot(dir_t);
    }
    for bone in [u / l1, v / l2] {
        if side.length_squared() <= ZERO_LENGTH * ZERO_LENGTH {
            side = bone - dir_t * bone.dot(dir_t);
        }
    }
    if side.length_squared() <= ZERO_LENGTH * ZERO_LENGTH {
        side = dir_t.any_orthonormal_vector();
    }
    let side = side.normalize();
    let min_reach = (l1 - l2).abs() + ZERO_LENGTH;
    let d = d_raw.clamp(min_reach, (l1 + l2 - ZERO_LENGTH).max(min_reach));
    let cos_root = ((l1 * l1 + d * d - l2 * l2) / (2.0 * l1 * d)).clamp(-1.0, 1.0);
    // The root angle's sine from the triangle area (Kahan's stable form):
    // near full extension `acos(cos_root)` is ill-conditioned (its
    // derivative 1/√(1−c²) grows without bound) while the area stays
    // accurate, so a clamped target no longer amplifies the rounding of `d`.
    let sin_root = (2.0 * triangle_area(l1, l2, d)) / (l1 * d);
    let u_desired = dir_t * cos_root + side * sin_root;
    let v_desired = (dir_t * d - u_desired * l1).normalize_or_zero();
    if v_desired == Vec3::ZERO {
        return None;
    }
    let delta_root = arc_rotation(u / l1, u_desired);
    let delta_mid = arc_rotation(delta_root * (v / l2), v_desired);
    Some(Aim {
        parent_root: parents[root]
            .filter(|id| id.index() < model_rot.len())
            .map_or(Quat::IDENTITY, |id| model_rot[id.index()]),
        parent_mid: parents[mid]
            .filter(|id| id.index() < model_rot.len())
            .map_or(Quat::IDENTITY, |id| model_rot[id.index()]),
        delta_root,
        delta_mid,
        weight,
    })
}

/// Kahan's stable triangle area from the three side lengths (zero for a
/// degenerate triangle).
///
/// Sorting the sides first is what makes Heron's formula stable: the
/// unsorted product cancels catastrophically when one side approaches the
/// sum of the other two (the near-extended chain).
pub(crate) fn triangle_area(a: f32, b: f32, c: f32) -> f32 {
    let (mut a, mut b, mut c) = (a, b, c);
    if a < b {
        std::mem::swap(&mut a, &mut b);
    }
    if a < c {
        std::mem::swap(&mut a, &mut c);
    }
    if b < c {
        std::mem::swap(&mut b, &mut c);
    }
    let term = (a + (b + c)) * (c - (a - b)) * (c + (a - b)) * (a + (b - c));
    if term <= 0.0 {
        0.0
    } else {
        QUARTER * term.sqrt()
    }
}

/// A quarter: Heron's formula is `¼·√(… )`.
const QUARTER: f32 = 0.25;

/// Writes `aim` back as local rotations of the chain base and hinge,
/// slerped by the aim weight. Pure.
fn write_aim(trs: &mut [JointTrs], chain: (usize, usize, usize), aim: Aim) {
    let (root, mid, _) = chain;
    let root_frame = aim.parent_root;
    let mid_frame = aim.delta_root * aim.parent_mid;
    let solved_root = root_frame.inverse() * aim.delta_root * root_frame * trs[root].rotation;
    let solved_mid = mid_frame.inverse() * aim.delta_mid * mid_frame * trs[mid].rotation;
    trs[root].rotation = if aim.weight >= 1.0 {
        solved_root
    } else {
        trs[root].rotation.slerp(solved_root, aim.weight)
    };
    trs[mid].rotation = if aim.weight >= 1.0 {
        solved_mid
    } else {
        trs[mid].rotation.slerp(solved_mid, aim.weight)
    };
}

/// Solves one two-bone constraint against a local-TRS pose.
///
/// Rotates `root` and `mid` in their local frames so `end` reaches
/// `constraint.target` (clamped to arm reach), slerped by the
/// constraint weight. `parents` is the skeleton parent chain (parents
/// before children); `fk` is the caller's reusable [`FkScratch`] — one
/// scratch serves every solve of a frame. Returns whether the pose
/// changed; degenerate input (bad joints, non-chain, zero-length
/// bones, zero-length target offset, weight `0`) is a strict no-op.
pub fn solve_two_bone_ik(
    trs: &mut [JointTrs],
    parents: &[Option<JointId>],
    constraint: &TwoBoneIk,
    fk: &mut FkScratch,
) -> bool {
    let chain = (
        constraint.root.index(),
        constraint.mid.index(),
        constraint.end.index(),
    );
    fk_model(trs, parents, fk);
    let aim = fold_chain(
        fk,
        parents,
        chain,
        constraint.target,
        constraint.weight.get(),
    );
    let Some(aim) = aim else {
        return false;
    };
    write_aim(trs, chain, aim);
    true
}

/// Solves one two-bone constraint with an explicit bend plane (design
/// §8.10).
///
/// Same as [`solve_two_bone_ik`], except the hinge bends toward
/// `constraint.pole` (projected off the root→target line) instead of the
/// pose's current plane. Degenerate input is the same strict no-op.
pub fn solve_two_bone_pole(
    trs: &mut [JointTrs],
    parents: &[Option<JointId>],
    constraint: &TwoBonePole,
    fk: &mut FkScratch,
) -> bool {
    let chain = (
        constraint.chain.root.index(),
        constraint.chain.mid.index(),
        constraint.chain.end.index(),
    );
    fk_model(trs, parents, fk);
    let aim = fold_chain_side(
        fk,
        parents,
        chain,
        constraint.chain.target,
        constraint.chain.weight.get(),
        Some(constraint.pole),
    );
    let Some(aim) = aim else {
        return false;
    };
    write_aim(trs, chain, aim);
    true
}

/// Model-space rotation of `index`'s parent (`IDENTITY` at a root).
pub(crate) fn parent_model_rot(
    model_rot: &[Quat],
    parents: &[Option<JointId>],
    index: usize,
) -> Quat {
    match parents.get(index).copied().flatten() {
        Some(parent) if parent.index() < index && parent.index() < model_rot.len() => {
            model_rot[parent.index()]
        }
        _ => Quat::IDENTITY,
    }
}

/// Local rotation that points `look.aim` at `look.target`, or `None`
/// when the aim is degenerate. `fk` is the caller's [`FkScratch`],
/// filled for this pose.
fn look_at_local(
    trs: &[JointTrs],
    parents: &[Option<JointId>],
    look: &LookAt,
    fk: &mut FkScratch,
) -> Option<Quat> {
    let index = look.joint.index();
    if index >= trs.len() || parents.len() != trs.len() || look.weight.get() <= 0.0 {
        return None;
    }
    if !look.target.is_finite() || !axis_ok(look.aim) {
        return None;
    }
    fk_model(trs, parents, fk);
    let (model_rot, model_pos) = (&fk.model_rot[..], &fk.model_pos[..]);
    let offset = look.target - model_pos[index];
    let current = model_rot[index] * look.aim;
    if !axis_ok(offset) || !axis_ok(current) {
        return None;
    }
    let delta = arc_rotation(current.normalize(), offset.normalize());
    let parent = parent_model_rot(model_rot, parents, index);
    Some(parent.inverse() * delta * model_rot[index])
}

/// Solves one look-at against a local-TRS pose.
///
/// Rotates `look.joint` in its parent frame so its local `aim` axis
/// points at `look.target`, slerped by the weight. `fk` is the
/// caller's reusable [`FkScratch`]. Returns whether the pose changed;
/// degenerate input (joint out of range, weight `0`, non-finite or
/// zero-length `aim`, zero-length target offset) is a strict no-op.
pub fn solve_look_at(
    trs: &mut [JointTrs],
    parents: &[Option<JointId>],
    look: &LookAt,
    fk: &mut FkScratch,
) -> bool {
    let Some(solved) = look_at_local(trs, parents, look, fk) else {
        return false;
    };
    let index = look.joint.index();
    let weight = look.weight.get();
    trs[index].rotation = if weight >= 1.0 {
        solved
    } else {
        trs[index].rotation.slerp(solved, weight)
    };
    true
}

// ── Three-bone analytic IK (design §8.2) ─────────────────────────────

/// Bend-parameter grid of the three-bone search: samples over `[0, π]`,
/// endpoints included. The GPU kernel repeats the count: both sides must
/// search the same grid for the same fold.
const THREE_BONE_GRID: usize = 16;

/// Bisection steps after the bracketing grid sample (the GPU repeats it).
const THREE_BONE_BISECTIONS: usize = 12;

/// Grid angle of sample `index`: `[0, π]` endpoints included.
fn three_bone_grid(index: usize) -> f32 {
    std::f32::consts::PI * index as f32 / (THREE_BONE_GRID - 1) as f32
}

/// The planar chain vector at bend `phi`, in the frame of the first bone:
/// `x` along it, `y` toward the bend side.
fn three_bone_vector(phi: f32, l1: f32, l2: f32, l3: f32, ratio: f32) -> (f32, f32) {
    let a2 = phi;
    let a3 = phi * (1.0 + ratio);
    let x = l1 + l2 * a2.cos() + l3 * a3.cos();
    let y = l2 * a2.sin() + l3 * a3.sin();
    (x, y)
}

/// Chain radius at bend `phi`: the length of the root→tip vector when the
/// bones leave the first at angles `0`, `phi`, `phi·(1 + ratio)`.
fn three_bone_radius(phi: f32, l1: f32, l2: f32, l3: f32, ratio: f32) -> f32 {
    let (x, y) = three_bone_vector(phi, l1, l2, l3, ratio);
    (x * x + y * y).sqrt()
}

/// Angle of the chain vector at bend `phi` relative to the first bone;
/// `0` for a fully folded vector, where `atan2` is indeterminate.
fn three_bone_psi(phi: f32, l1: f32, l2: f32, l3: f32, ratio: f32) -> f32 {
    let (x, y) = three_bone_vector(phi, l1, l2, l3, ratio);
    if x * x + y * y <= ZERO_LENGTH * ZERO_LENGTH {
        0.0
    } else {
        y.atan2(x)
    }
}

/// Whether the walk from `tip` upward passes `end`, then `mid`, then
/// `root` — the three-bone form of [`fold_chain`]'s ancestry check.
fn three_bone_chain(parents: &[Option<JointId>], chain: (usize, usize, usize, usize)) -> bool {
    let (root, mid, end, tip) = chain;
    let mut stage = 0u32;
    let mut cursor = parents.get(tip).copied().flatten();
    for _ in 0..parents.len() {
        let Some(id) = cursor else {
            return false;
        };
        let index = id.index();
        if stage == 0 && index == end {
            stage = 1;
        } else if stage == 1 && index == mid {
            stage = 2;
        } else if stage == 2 && index == root {
            return true;
        }
        if index >= parents.len() {
            return false;
        }
        cursor = parents[index];
    }
    false
}

/// The in-plane bend side of the three-bone chain, perpendicular to
/// `dir_t`: the pose's own plane turned into the plane, with the
/// [`fold_chain`] fallbacks (first bone, second bone, arbitrary axis).
fn three_bone_side(fk: &FkScratch, chain: (usize, usize, usize, usize), dir_t: Vec3) -> Vec3 {
    let (root, mid, end, tip) = chain;
    let b1 = (fk.model_pos[mid] - fk.model_pos[root]).normalize();
    let b2 = (fk.model_pos[end] - fk.model_pos[mid]).normalize();
    let chord = (fk.model_pos[tip] - fk.model_pos[mid]).normalize_or_zero();
    let mut side = dir_t.cross(b1.cross(chord));
    for bone in [b1, b2] {
        if side.length_squared() <= ZERO_LENGTH * ZERO_LENGTH {
            side = bone - dir_t * bone.dot(dir_t);
        }
    }
    if side.length_squared() <= ZERO_LENGTH * ZERO_LENGTH {
        side = dir_t.any_orthonormal_vector();
    }
    side.normalize()
}

/// The planar fold of the three-bone chain: the bend `phi` whose shape
/// radius matches `distance` closest.
///
/// The reach `R(phi)` is sampled on [`THREE_BONE_GRID`] points; the target
/// distance is clamped to the sampled range, bracketed by the sign change
/// of `R - d` with the closest endpoints, then bisected
/// [`THREE_BONE_BISECTIONS`] times. Every step is a plain arithmetic
/// comparison so the GPU kernel reproduces it exactly.
fn three_bone_phi(l1: f32, l2: f32, l3: f32, ratio: f32, distance: f32) -> f32 {
    let mut min_r = three_bone_radius(0.0, l1, l2, l3, ratio);
    let mut max_r = min_r;
    let mut nearest = 0.0;
    let mut nearest_err = (min_r - distance).abs();
    for index in 1..THREE_BONE_GRID {
        let phi = three_bone_grid(index);
        let r = three_bone_radius(phi, l1, l2, l3, ratio);
        min_r = min_r.min(r);
        max_r = max_r.max(r);
        let err = (r - distance).abs();
        if err < nearest_err {
            nearest_err = err;
            nearest = phi;
        }
    }
    let d = distance.clamp(min_r, max_r);
    // Bracket: the grid interval with a sign change of `R - d` whose
    // endpoints are closest to `d` (the first wins ties).
    let mut best: Option<(f32, f32, f32)> = None;
    let mut lo = 0.0;
    let mut lo_sign = three_bone_radius(0.0, l1, l2, l3, ratio) - d;
    for index in 1..THREE_BONE_GRID {
        let hi = three_bone_grid(index);
        let hi_sign = three_bone_radius(hi, l1, l2, l3, ratio) - d;
        if lo_sign * hi_sign <= 0.0 {
            let err = lo_sign.abs().min(hi_sign.abs());
            if best.is_none_or(|(best_err, _, _)| err < best_err) {
                best = Some((err, lo, hi));
            }
        }
        lo = hi;
        lo_sign = hi_sign;
    }
    let (mut lo, mut hi) = best.map_or((nearest, nearest), |(_, lo, hi)| (lo, hi));
    let mut lo_sign = three_bone_radius(lo, l1, l2, l3, ratio) - d;
    for _ in 0..THREE_BONE_BISECTIONS {
        let mid = (lo + hi) / 2.0;
        let mid_sign = three_bone_radius(mid, l1, l2, l3, ratio) - d;
        if mid_sign * lo_sign <= 0.0 {
            hi = mid;
        } else {
            lo = mid;
            lo_sign = mid_sign;
        }
    }
    (lo + hi) / 2.0
}

/// Solves one three-bone constraint against a local-TRS pose.
///
/// Rotates `root`, `mid` and `end` in their local frames so `tip` reaches
/// `constraint.target` (clamped to the chain's reach), slerped by the
/// constraint weight. The chain folds to the planar shape `phi`, the
/// target direction fixed, and every bone is aimed at its shape direction
/// in order (FK refreshed before each write, as the two-bone aim does).
/// `parents` is the skeleton parent chain (parents before children);
/// `fk` is the caller's reusable [`FkScratch`]. Returns whether the pose
/// changed; degenerate input (bad joints, non-chain, zero-length bones,
/// zero-length target offset, weight `0`) is a strict no-op.
// qual:allow(iosp) reason: "one solver: validation, the planar fold and the three aims are the algorithm; there is no host state to split out"
pub fn solve_three_bone_ik(
    trs: &mut [JointTrs],
    parents: &[Option<JointId>],
    constraint: &ThreeBoneIk,
    fk: &mut FkScratch,
) -> bool {
    let chain = (
        constraint.root.index(),
        constraint.mid.index(),
        constraint.end.index(),
        constraint.tip.index(),
    );
    let weight = constraint.weight.get();
    fk_model(trs, parents, fk);
    let bound = chain.0.max(chain.1).max(chain.2).max(chain.3);
    if bound >= fk.model_pos.len()
        || parents.len() != fk.model_pos.len()
        || !constraint.target.is_finite()
        || !constraint.ratio.is_finite()
        || weight <= 0.0
        || !three_bone_chain(parents, chain)
    {
        return false;
    }
    let (root, mid, end, tip) = chain;
    let (p0, p1, p2, p3) = (
        fk.model_pos[root],
        fk.model_pos[mid],
        fk.model_pos[end],
        fk.model_pos[tip],
    );
    let (l1, l2, l3) = ((p1 - p0).length(), (p2 - p1).length(), (p3 - p2).length());
    if l1 <= ZERO_LENGTH || l2 <= ZERO_LENGTH || l3 <= ZERO_LENGTH {
        return false;
    }
    let to_target = constraint.target - p0;
    let distance = to_target.length();
    if distance <= ZERO_LENGTH {
        return false;
    }
    let dir_t = to_target / distance;
    let e1 = three_bone_side(fk, chain, dir_t);
    let phi = three_bone_phi(l1, l2, l3, constraint.ratio, distance);
    let psi = three_bone_psi(phi, l1, l2, l3, constraint.ratio);
    // Bone directions of the fold: the first cancels the chain-vector angle,
    // the others add their bend on top.
    let angle = |theta: f32| dir_t * theta.cos() + e1 * theta.sin();
    let aims = [
        (root, mid, angle(-psi)),
        (mid, end, angle(phi - psi)),
        (end, tip, angle(phi * (1.0 + constraint.ratio) - psi)),
    ];
    for (joint, child, desired) in aims {
        fk_model(trs, parents, fk);
        let current = (fk.model_pos[child] - fk.model_pos[joint]).normalize();
        let delta = arc_rotation(current, desired);
        let frame = parent_model_rot(&fk.model_rot[..], parents, joint);
        let solved = frame.inverse() * delta * frame * trs[joint].rotation;
        trs[joint].rotation = if weight >= 1.0 {
            solved
        } else {
            trs[joint].rotation.slerp(solved, weight)
        };
    }
    true
}
