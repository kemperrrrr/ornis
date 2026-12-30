// qual:allow(srp, file_length=1693) reason: "one compute pass: layout helpers, the solver stages and the entry are one kernel, and splitting them would scatter the word contract"
// qual:allow(srp, max_independent_clusters=3) reason: "the module has three independent groups: word access, the solvers and the palette write"
//! The IK → FK → palette compute pass.
//!
//! One invocation per root record. The pass copies the root's pre-IK local
//! pose into scratch, runs the §8.7 base pull, applies every effector in
//! order (each solver refills FK first, exactly like the CPU reference),
//! optionally blends the staged ragdoll pose, then composes model matrices
//! with the root transform and full local matrices and writes `SkinJoint`
//! records (skin matrix + inverse transpose) into the root's palette slot.
//!
//! Every stage mirrors `ornis-animation`'s CPU solvers operation for
//! operation; see [`crate::math`] for why the formulation is copied rather
//! than re-derived.

use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::ReadWrite;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::gpu_entry;

use crate::layout::{
    ATTACH_JOINTS, ATTACH_LOCAL, ATTACH_PALETTE, ATTACH_SLOT, ATTACH_WORDS, COLUMN_WORDS,
    EFFECTOR_AIM, EFFECTOR_JOINTS, EFFECTOR_KIND, EFFECTOR_TARGET, EFFECTOR_WEIGHT, EFFECTOR_WORDS,
    EFFECTORS, JOINT_LOCAL_WORDS, JOINT_NONE, KIND_CCD, KIND_CONE, KIND_CURVE, KIND_HINGE,
    KIND_LOOK_AT, KIND_POLE_TWO_BONE, KIND_SWING_TWIST, KIND_THREE_BONE, KIND_TWO_BONE, LAST_LANE,
    LOCALS, META_BASE_ENABLED, META_BASE_JOINT, META_BASE_WEIGHT, META_EFFECTOR_COUNT,
    META_EFFECTOR_OFFSET, META_JOINT_COUNT, META_LOCALS_OFFSET, META_MODELS_OFFSET,
    META_NODE_COUNT, META_NODE_OFFSET, META_RAGDOLL_ENABLED, META_ROOT, META_SKELETON_OFFSET,
    META_SLOT_COUNT, META_SLOT_LIST_OFFSET, NODE_ATTACH_COUNT, NODE_ATTACH_OFFSET,
    NODE_FALLBACK_ROTATION, NODE_FALLBACK_SCALE, NODE_FALLBACK_TRANSLATION, NODE_GLOBAL_ROTATION,
    NODE_GLOBAL_SCALE, NODE_GLOBAL_TRANSLATION, NODE_JOINT, NODE_PARENT, NODE_ROTATION, NODE_SCALE,
    NODE_TRANSLATION, NODE_WORDS, PALETTE_JOINT_WORDS, PALETTE_MATRIX, PALETTE_NORMAL,
    PALETTE_SLOT_WORDS, PALETTES, PER_OBJECT_MODEL, PER_OBJECT_NORMAL, PER_OBJECT_WORDS,
    PER_OBJECTS, RAGDOLL_JOINT_WORDS, RAGDOLL_ROTATION, RAGDOLL_TRANSLATION, RAGDOLL_WEIGHT,
    ROOT_META_WORDS, ROOTS, SCRATCH, SCRATCH_AIM_DELTA_MID, SCRATCH_AIM_DELTA_ROOT,
    SCRATCH_AIM_PARENT_MID, SCRATCH_AIM_PARENT_ROOT, SCRATCH_FK_POSITION, SCRATCH_FK_ROTATION,
    SCRATCH_JOINT_WORDS, SCRATCH_MODEL, SCRATCH_ROTATION, SCRATCH_SCALE, SCRATCH_TRANSLATION,
    SKELETON, SKELETON_INVERSE_BIND, SKELETON_JOINT_WORDS, SKELETON_PARENT, SLOTS,
};
use crate::math::{M4, Quat, V3, V4, abs_f32, finite};

/// Bone-length floor: degenerate chains never move.
const ZERO_LENGTH: f32 = 1e-6;
/// Squared length below which a vector is not a direction.
const AIM_EPSILON_SQ: f32 = 1e-12;
/// Half a turn: the cone bound.
const PI: f32 = core::f32::consts::PI;

/// `a` when `a > b`, else `b`.
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
fn max_f32(a: f32, b: f32) -> f32 {
    if a > b { a } else { b }
}

/// Kahan's stable triangle area from the three side lengths (zero for a
/// degenerate triangle) — the CPU `triangle_area`, with explicit swaps.
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
// The swaps are written out: `core::mem::swap` lowers to pointer arguments
// the translator rejects, while scalar moves stay in the supported subset.
#[allow(clippy::manual_swap)]
fn ik_triangle_area(a: f32, b: f32, c: f32) -> f32 {
    let mut a = a;
    let mut b = b;
    let mut c = c;
    if a < b {
        let swap = a;
        a = b;
        b = swap;
    }
    if a < c {
        let swap = a;
        a = c;
        c = swap;
    }
    if b < c {
        let swap = b;
        b = c;
        c = swap;
    }
    let term = (a + (b + c)) * (c - (a - b)) * (c + (a - b)) * (a + (b - c));
    if term <= 0.0 {
        0.0
    } else {
        QUARTER * ornis_gpu_shader::sqrt(term)
    }
}

/// A quarter: Heron's formula is `¼·√(… )`.
const QUARTER: f32 = 0.25;

/// `value` clamped to `low..=high` with the SDK's comparison order.
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
fn clamp_f32(value: f32, low: f32, high: f32) -> f32 {
    ornis_gpu_shader::clamp(value, low, high)
}

/// Reads an `f32` word.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
fn load_f32<const B: u32, A: ornis_gpu_shader::StorageAccess>(
    source: &Storage<u32, 0, B, A>,
    at: u32,
) -> f32 {
    f32::from_bits(source.load(at))
}

/// Writes an `f32` word.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
fn store_f32<const B: u32>(dest: &Storage<u32, 0, B, ReadWrite>, at: u32, value: f32) {
    dest.store(at, value.to_bits());
}

/// Reads three lanes at `at` (`at + 2` last).
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
fn load_v3<const B: u32, A: ornis_gpu_shader::StorageAccess>(
    source: &Storage<u32, 0, B, A>,
    at: u32,
) -> V3 {
    V3::new(
        load_f32(source, at),
        load_f32(source, at + 1),
        load_f32(source, at + 2),
    )
}

/// Writes three lanes at `at`.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
fn store_v3<const B: u32>(dest: &Storage<u32, 0, B, ReadWrite>, at: u32, value: V3) {
    store_f32(dest, at, value.x);
    store_f32(dest, at + 1, value.y);
    store_f32(dest, at + 2, value.z);
}

/// Reads a quaternion `xyzw` at `at`.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
fn load_quat<const B: u32, A: ornis_gpu_shader::StorageAccess>(
    source: &Storage<u32, 0, B, A>,
    at: u32,
) -> Quat {
    Quat::from_xyzw(
        load_f32(source, at),
        load_f32(source, at + 1),
        load_f32(source, at + 2),
        load_f32(source, at + LAST_LANE),
    )
}

/// Writes a quaternion `xyzw` at `at`.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
fn store_quat<const B: u32>(dest: &Storage<u32, 0, B, ReadWrite>, at: u32, value: Quat) {
    store_f32(dest, at, value.x);
    store_f32(dest, at + 1, value.y);
    store_f32(dest, at + 2, value.z);
    store_f32(dest, at + LAST_LANE, value.w);
}

/// Reads a column-major 4×4 matrix at `at`.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
fn load_m4<const B: u32, A: ornis_gpu_shader::StorageAccess>(
    source: &Storage<u32, 0, B, A>,
    at: u32,
) -> M4 {
    let column = |index: u32| {
        V4::new(
            load_f32(source, at + index * COLUMN_WORDS),
            load_f32(source, at + index * COLUMN_WORDS + 1),
            load_f32(source, at + index * COLUMN_WORDS + 2),
            load_f32(source, at + index * COLUMN_WORDS + LAST_LANE),
        )
    };
    M4::from_cols(column(0), column(1), column(2), column(LAST_LANE))
}

/// Writes a column-major 4×4 matrix at `at`.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
fn store_m4<const B: u32>(dest: &Storage<u32, 0, B, ReadWrite>, at: u32, value: M4) {
    let columns = [value.x_axis, value.y_axis, value.z_axis, value.w_axis];
    let mut index = 0u32;
    while index < COLUMN_WORDS {
        let column = columns[index as usize];
        let base = at + index * COLUMN_WORDS;
        store_f32(dest, base, column.x);
        store_f32(dest, base + 1, column.y);
        store_f32(dest, base + 2, column.z);
        store_f32(dest, base + LAST_LANE, column.w);
        index += 1;
    }
}

/// Working local rotation of `joint`.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
fn local_rotation(scratch: &Storage<u32, 0, SCRATCH, ReadWrite>, base: u32, joint: u32) -> Quat {
    load_quat(
        scratch,
        base + joint * SCRATCH_JOINT_WORDS + SCRATCH_ROTATION,
    )
}

/// Overwrites the working local rotation of `joint`.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
fn set_local_rotation(
    scratch: &Storage<u32, 0, SCRATCH, ReadWrite>,
    base: u32,
    joint: u32,
    value: Quat,
) {
    store_quat(
        scratch,
        base + joint * SCRATCH_JOINT_WORDS + SCRATCH_ROTATION,
        value,
    );
}

/// Working local translation of `joint`.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
fn local_translation(scratch: &Storage<u32, 0, SCRATCH, ReadWrite>, base: u32, joint: u32) -> V3 {
    load_v3(
        scratch,
        base + joint * SCRATCH_JOINT_WORDS + SCRATCH_TRANSLATION,
    )
}

/// Adds `delta` to the working local translation of `joint`.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
// qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
fn add_local_translation(
    scratch: &Storage<u32, 0, SCRATCH, ReadWrite>,
    base: u32,
    joint: u32,
    delta: V3,
) {
    let at = base + joint * SCRATCH_JOINT_WORDS + SCRATCH_TRANSLATION;
    store_v3(scratch, at, load_v3(scratch, at).add(delta));
}

/// Working local scale of `joint`.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
fn local_scale(scratch: &Storage<u32, 0, SCRATCH, ReadWrite>, base: u32, joint: u32) -> V3 {
    load_v3(scratch, base + joint * SCRATCH_JOINT_WORDS + SCRATCH_SCALE)
}

/// FK model-space position of `joint`.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
fn model_position(scratch: &Storage<u32, 0, SCRATCH, ReadWrite>, base: u32, joint: u32) -> V3 {
    load_v3(
        scratch,
        base + joint * SCRATCH_JOINT_WORDS + SCRATCH_FK_POSITION,
    )
}

/// FK model-space rotation of `joint`.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
fn model_rotation(scratch: &Storage<u32, 0, SCRATCH, ReadWrite>, base: u32, joint: u32) -> Quat {
    load_quat(
        scratch,
        base + joint * SCRATCH_JOINT_WORDS + SCRATCH_FK_ROTATION,
    )
}

/// Parent index of `joint` (`JOINT_NONE` at a root).
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
fn parent_of(skeleton: &Storage<u32, 0, SKELETON>, skeleton_base: u32, joint: u32) -> u32 {
    skeleton.load(skeleton_base + joint * SKELETON_JOINT_WORDS + SKELETON_PARENT)
}

/// Model-space rotation of `index`'s parent (`IDENTITY` at a root or an
/// out-of-range link), the CPU `parent_model_rot`.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
fn parent_model_rotation(
    scratch: &Storage<u32, 0, SCRATCH, ReadWrite>,
    base: u32,
    skeleton: &Storage<u32, 0, SKELETON>,
    skeleton_base: u32,
    index: u32,
) -> Quat {
    let parent = parent_of(skeleton, skeleton_base, index);
    // One construction point (see `fk_refill`): a phi over quaternions would
    // lower to a rejected `memcpy`.
    let mut x = 0.0;
    let mut y = 0.0;
    let mut z = 0.0;
    let mut w = 1.0;
    if parent != JOINT_NONE && parent < index {
        let rotation = model_rotation(scratch, base, parent);
        x = rotation.x;
        y = rotation.y;
        z = rotation.z;
        w = rotation.w;
    }
    Quat::from_xyzw(x, y, z, w)
}

/// Forward kinematics into scratch: model rotations and positions of every
/// joint, parents before children (the CPU `fk_model`, scale ignored).
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
// qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
fn fk_refill(
    scratch: &Storage<u32, 0, SCRATCH, ReadWrite>,
    base: u32,
    skeleton: &Storage<u32, 0, SKELETON>,
    skeleton_base: u32,
    joint_count: u32,
) {
    let mut joint = 0u32;
    while joint < joint_count {
        let parent = parent_of(skeleton, skeleton_base, joint);
        let local_t = local_translation(scratch, base, joint);
        let local_r = local_rotation(scratch, base, joint);
        // Scalar locals, no aggregate phi: a struct selected across a branch
        // lowers to a `memcpy` the translator rejects.
        let mut rotation = local_r;
        let mut origin = local_t;
        if parent != JOINT_NONE && parent < joint {
            let parent_r = model_rotation(scratch, base, parent);
            rotation = parent_r.mul(local_r);
            origin = model_position(scratch, base, parent).add(parent_r.rotate(local_t));
        }
        let at = base + joint * SCRATCH_JOINT_WORDS;
        store_quat(scratch, at + SCRATCH_FK_ROTATION, rotation);
        store_v3(scratch, at + SCRATCH_FK_POSITION, origin);
        joint += 1;
    }
}

/// Whether `value` is a usable direction (finite, longer than the
/// epsilon): `1` or `0`.
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
fn axis_ok(value: V3) -> u32 {
    if finite(value.x) * finite(value.y) * finite(value.z) == 1 && value.dot(value) > AIM_EPSILON_SQ
    {
        1
    } else {
        0
    }
}

/// The aim that puts the `root → mid → end` chain on `target`: writes the
/// four aim quaternions at `aim_base` and answers `1`, or answers `0` for a
/// non-chain or degenerate geometry (the CPU `fold_chain`).
///
/// The aim travels through the scratch storage rather than an aggregate
/// local: a struct local initialized from a constant lowers to an
/// `llvm.memcpy` from a constant address, which the translator rejects.
#[allow(clippy::too_many_arguments)]
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
// qual:allow(srp, max_parameters=11) reason: "a dispatch stage takes its buffers and block offsets together; one record of the pass, not separable concerns"
// qual:allow(complexity, max_cyclomatic=22) reason: "the solver mirrors the CPU reference branch for branch; each guard is a documented no-op case"
// qual:allow(complexity, max_function_lines=85) reason: "one solver stage: the CPU reference is one function too, and splitting it would duplicate the fold"
// qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
fn fold_chain(
    scratch: &Storage<u32, 0, SCRATCH, ReadWrite>,
    base: u32,
    aim_base: u32,
    skeleton: &Storage<u32, 0, SKELETON>,
    skeleton_base: u32,
    joint_count: u32,
    chain: (u32, u32, u32),
    target: V3,
    weight: f32,
    pole: V3,
    has_pole: u32,
) -> u32 {
    let (root, mid, end) = chain;
    if root >= joint_count
        || mid >= joint_count
        || end >= joint_count
        || finite(target.x) == 0
        || finite(target.y) == 0
        || finite(target.z) == 0
        || weight <= 0.0
    {
        return 0;
    }
    // Chain check: the walk from `end` upward passes `mid`, then `root`.
    let mut found_mid = 0u32;
    let mut found_root = 0u32;
    let mut cursor = parent_of(skeleton, skeleton_base, end);
    let mut step = 0u32;
    while step < joint_count && cursor != JOINT_NONE && cursor < joint_count {
        if cursor == mid {
            found_mid = 1;
        }
        if cursor == root && found_mid == 1 {
            found_root = 1;
        }
        cursor = parent_of(skeleton, skeleton_base, cursor);
        step += 1;
    }
    if found_root == 0 {
        return 0;
    }
    let root_position = model_position(scratch, base, root);
    let u = model_position(scratch, base, mid).sub(root_position);
    let v = model_position(scratch, base, end).sub(model_position(scratch, base, mid));
    let (l1, l2) = (u.length(), v.length());
    if l1 <= ZERO_LENGTH || l2 <= ZERO_LENGTH {
        return 0;
    }
    let to_target = target.sub(root_position);
    let d_raw = to_target.length();
    if d_raw <= ZERO_LENGTH {
        return 0;
    }
    let dir_t = to_target.scale_v3(1.0 / d_raw);
    let mut side = dir_t.cross3(u.cross3(v).div(l1 * l2));
    if has_pole != 0 {
        // The explicit plane (design §8.10): the pole's component off the
        // target line, exactly like the CPU `fold_chain_side`.
        side = pole.sub(dir_t.scale_v3(pole.dot(dir_t)));
    }
    // The pose's own bend side, bone by bone (the CPU loop over `[u/l1, v/l2]`,
    // unrolled: a local array would need a dynamic index).
    let bone = u.div(l1);
    if side.dot(side) <= ZERO_LENGTH * ZERO_LENGTH {
        side = bone.sub(dir_t.scale_v3(bone.dot(dir_t)));
    }
    let bone = v.div(l2);
    if side.dot(side) <= ZERO_LENGTH * ZERO_LENGTH {
        side = bone.sub(dir_t.scale_v3(bone.dot(dir_t)));
    }
    if side.dot(side) <= ZERO_LENGTH * ZERO_LENGTH {
        side = dir_t.v3_orthonormal();
    }
    let side = side.normalize();
    let min_reach = abs_f32(l1 - l2) + ZERO_LENGTH;
    let d = clamp_f32(d_raw, min_reach, max_f32(l1 + l2 - ZERO_LENGTH, min_reach));
    let cos_root = clamp_f32((l1 * l1 + d * d - l2 * l2) / (2.0 * l1 * d), -1.0, 1.0);
    // Kahan's stable area for the sine (see the CPU `triangle_area`): near
    // full extension the angle is ill-conditioned while the area is not.
    let sin_root = (2.0 * ik_triangle_area(l1, l2, d)) / (l1 * d);
    let u_desired = dir_t.scale_v3(cos_root).add(side.scale_v3(sin_root));
    let v_desired = dir_t
        .scale_v3(d)
        .sub(u_desired.scale_v3(l1))
        .v3_normalize_or_zero();
    if v_desired == V3::ZERO {
        return 0;
    }
    let delta_root = Quat::from_rotation_arc(u.div(l1), u_desired);
    let delta_mid = Quat::from_rotation_arc(delta_root.rotate(v.div(l2)), v_desired);
    store_quat(scratch, aim_base + SCRATCH_AIM_DELTA_ROOT, delta_root);
    store_quat(scratch, aim_base + SCRATCH_AIM_DELTA_MID, delta_mid);
    store_quat(
        scratch,
        aim_base + SCRATCH_AIM_PARENT_ROOT,
        parent_model_rotation(scratch, base, skeleton, skeleton_base, root),
    );
    store_quat(
        scratch,
        aim_base + SCRATCH_AIM_PARENT_MID,
        parent_model_rotation(scratch, base, skeleton, skeleton_base, mid),
    );
    1
}

/// Writes a solved aim back as local rotations of the chain base and hinge,
/// slerped by the aim weight (the CPU `write_aim`).
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
// qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
fn write_aim(
    scratch: &Storage<u32, 0, SCRATCH, ReadWrite>,
    base: u32,
    aim_base: u32,
    chain: (u32, u32, u32),
    weight: f32,
) {
    let (root, mid, _end) = chain;
    let root_frame = load_quat(scratch, aim_base + SCRATCH_AIM_PARENT_ROOT);
    let mid_frame = load_quat(scratch, aim_base + SCRATCH_AIM_DELTA_ROOT)
        .mul(load_quat(scratch, aim_base + SCRATCH_AIM_PARENT_MID));
    let delta_root = load_quat(scratch, aim_base + SCRATCH_AIM_DELTA_ROOT);
    let delta_mid = load_quat(scratch, aim_base + SCRATCH_AIM_DELTA_MID);
    let root_local = local_rotation(scratch, base, root);
    let mid_local = local_rotation(scratch, base, mid);
    let solved_root = root_frame
        .quat_inverse()
        .mul(delta_root)
        .mul(root_frame)
        .mul(root_local);
    let solved_mid = mid_frame
        .quat_inverse()
        .mul(delta_mid)
        .mul(mid_frame)
        .mul(mid_local);
    let root_value = if weight >= 1.0 {
        solved_root
    } else {
        root_local.quat_slerp(solved_root, weight)
    };
    let mid_value = if weight >= 1.0 {
        solved_mid
    } else {
        mid_local.quat_slerp(solved_mid, weight)
    };
    set_local_rotation(scratch, base, root, root_value);
    set_local_rotation(scratch, base, mid, mid_value);
}

/// Solves one two-bone effector (the CPU `solve_two_bone_ik`), with an
/// optional explicit bend plane (the CPU `solve_two_bone_pole`). Returns
/// whether the pose changed.
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
// qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
// qual:allow(srp, max_parameters=7) reason: "the scratch, skeleton and effector addresses: one solve's whole input"
fn solve_chain(
    scratch: &Storage<u32, 0, SCRATCH, ReadWrite>,
    base: u32,
    skeleton: &Storage<u32, 0, SKELETON>,
    skeleton_base: u32,
    joint_count: u32,
    effector: u32,
    effectors: &Storage<u32, 0, EFFECTORS>,
) -> u32 {
    let chain = (
        effectors.load(effector + EFFECTOR_JOINTS),
        effectors.load(effector + EFFECTOR_JOINTS + 1),
        effectors.load(effector + EFFECTOR_JOINTS + 2),
    );
    fk_refill(scratch, base, skeleton, skeleton_base, joint_count);
    let weight = load_f32(effectors, effector + EFFECTOR_WEIGHT);
    // The pole variant carries its point in the aim lane; the plain chain
    // never reads it.
    let has_pole = if effectors.load(effector + EFFECTOR_KIND) == KIND_POLE_TWO_BONE {
        1
    } else {
        0
    };
    let pole = load_v3(effectors, effector + EFFECTOR_AIM);
    let aim_base = base + joint_count * SCRATCH_JOINT_WORDS;
    let valid = fold_chain(
        scratch,
        base,
        aim_base,
        skeleton,
        skeleton_base,
        joint_count,
        chain,
        load_v3(effectors, effector + EFFECTOR_TARGET),
        weight,
        pole,
        has_pole,
    );
    if valid == 0 {
        return 0;
    }
    write_aim(scratch, base, aim_base, chain, weight);
    1
}

/// The local rotation that turns direction `current` onto direction
/// `target` at `joint`, written in the joint's parent frame (the shared tail
/// of look-at and CCD).
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
// qual:allow(srp, max_parameters=7) reason: "the scratch, skeleton and joint addresses plus the two directions"
fn aimed_local(
    scratch: &Storage<u32, 0, SCRATCH, ReadWrite>,
    base: u32,
    skeleton: &Storage<u32, 0, SKELETON>,
    skeleton_base: u32,
    joint: u32,
    current: V3,
    target: V3,
) -> Quat {
    let delta = Quat::from_rotation_arc(current.normalize(), target.normalize());
    let parent = parent_model_rotation(scratch, base, skeleton, skeleton_base, joint);
    parent
        .quat_inverse()
        .mul(delta)
        .mul(model_rotation(scratch, base, joint))
}

/// Solves one look-at effector (the CPU `solve_look_at`). Returns whether
/// the pose changed.
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
// qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
// qual:allow(srp, max_parameters=7) reason: "a dispatch stage takes its buffers and block offsets together; one record of the pass, not separable concerns"
fn solve_look_at(
    scratch: &Storage<u32, 0, SCRATCH, ReadWrite>,
    base: u32,
    skeleton: &Storage<u32, 0, SKELETON>,
    skeleton_base: u32,
    joint_count: u32,
    effector: u32,
    effectors: &Storage<u32, 0, EFFECTORS>,
) -> u32 {
    let index = effectors.load(effector + EFFECTOR_JOINTS);
    let weight = load_f32(effectors, effector + EFFECTOR_WEIGHT);
    let target = load_v3(effectors, effector + EFFECTOR_TARGET);
    let aim = load_v3(effectors, effector + EFFECTOR_AIM);
    if index >= joint_count
        || weight <= 0.0
        || finite(target.x) == 0
        || finite(target.y) == 0
        || finite(target.z) == 0
    {
        return 0;
    }
    if axis_ok(aim) == 0 {
        return 0;
    }
    fk_refill(scratch, base, skeleton, skeleton_base, joint_count);
    let offset = target.sub(model_position(scratch, base, index));
    let current = model_rotation(scratch, base, index).rotate(aim);
    if axis_ok(offset) == 0 || axis_ok(current) == 0 {
        return 0;
    }
    let solved = aimed_local(
        scratch,
        base,
        skeleton,
        skeleton_base,
        index,
        current,
        offset,
    );
    let local = local_rotation(scratch, base, index);
    let value = if weight >= 1.0 {
        solved
    } else {
        local.quat_slerp(solved, weight)
    };
    set_local_rotation(scratch, base, index, value);
    1
}

/// Iteration cap of the tail CCD (the CPU `CCD_ITERATIONS`): a fixed count
/// keeps the solve deterministic and bounded.
const CCD_ITERATIONS: u32 = 8;
/// Convergence radius of the tip on the target (the CPU `CCD_REACH_EPS`).
const CCD_REACH_EPS: f32 = 1e-4;
/// Same-rotation cutoff of one CCD write (the CPU `CCD_WRITE_EPS`).
const CCD_WRITE_EPS: f32 = 1e-6;

/// Whether two quaternions agree lane by lane within `eps` (glam's
/// `abs_diff_eq`): `1` or `0`.
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
fn quat_abs_diff_eq(a: Quat, b: Quat, eps: f32) -> u32 {
    if abs_f32(a.x - b.x) <= eps
        && abs_f32(a.y - b.y) <= eps
        && abs_f32(a.z - b.z) <= eps
        && abs_f32(a.w - b.w) <= eps
    {
        1
    } else {
        0
    }
}

/// Whether `root` sits on the parent walk from `end` (the CPU chain check).
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
fn is_ancestor(
    skeleton: &Storage<u32, 0, SKELETON>,
    skeleton_base: u32,
    joint_count: u32,
    root: u32,
    end: u32,
) -> u32 {
    let mut cursor = parent_of(skeleton, skeleton_base, end);
    let mut step = 0u32;
    while step < joint_count && cursor != JOINT_NONE && cursor < joint_count {
        if cursor == root {
            return 1;
        }
        cursor = parent_of(skeleton, skeleton_base, cursor);
        step += 1;
    }
    0
}

/// One CCD step (the CPU `ccd_step`): rotate `joint` in its parent frame so
/// the direction to the tip turns onto the direction to the target, then
/// refresh FK. Returns whether the local rotation changed.
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
// qual:allow(srp, max_parameters=8) reason: "the scratch, skeleton and effector addresses plus the joint under test"
// qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
#[allow(clippy::too_many_arguments)]
fn ccd_step(
    scratch: &Storage<u32, 0, SCRATCH, ReadWrite>,
    base: u32,
    skeleton: &Storage<u32, 0, SKELETON>,
    skeleton_base: u32,
    joint_count: u32,
    effector: u32,
    effectors: &Storage<u32, 0, EFFECTORS>,
    joint: u32,
) -> u32 {
    let end = effectors.load(effector + EFFECTOR_JOINTS + 1);
    let target = load_v3(effectors, effector + EFFECTOR_TARGET);
    let tip = model_position(scratch, base, end);
    let origin = model_position(scratch, base, joint);
    let to_tip = tip.sub(origin);
    let to_target = target.sub(origin);
    if axis_ok(to_tip) == 0 || axis_ok(to_target) == 0 {
        return 0;
    }
    let solved = aimed_local(
        scratch,
        base,
        skeleton,
        skeleton_base,
        joint,
        to_tip,
        to_target,
    );
    if quat_abs_diff_eq(solved, local_rotation(scratch, base, joint), CCD_WRITE_EPS) == 1 {
        return 0;
    }
    set_local_rotation(scratch, base, joint, solved);
    fk_refill(scratch, base, skeleton, skeleton_base, joint_count);
    1
}

/// One tip-to-base CCD sweep (the CPU `ccd_sweep`): every chain joint but
/// the tip, FK refreshed after each write. Returns whether anything moved.
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
// qual:allow(srp, max_parameters=7) reason: "the scratch, skeleton and effector addresses: one sweep's whole input"
// qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
fn ccd_sweep(
    scratch: &Storage<u32, 0, SCRATCH, ReadWrite>,
    base: u32,
    skeleton: &Storage<u32, 0, SKELETON>,
    skeleton_base: u32,
    joint_count: u32,
    effector: u32,
    effectors: &Storage<u32, 0, EFFECTORS>,
) -> u32 {
    let root = effectors.load(effector + EFFECTOR_JOINTS);
    let end = effectors.load(effector + EFFECTOR_JOINTS + 1);
    let mut moved = 0u32;
    let mut cursor = parent_of(skeleton, skeleton_base, end);
    let mut running = 1u32;
    let mut step = 0u32;
    while running == 1 && cursor != JOINT_NONE && cursor < joint_count && step < joint_count {
        moved |= ccd_step(
            scratch,
            base,
            skeleton,
            skeleton_base,
            joint_count,
            effector,
            effectors,
            cursor,
        );
        if cursor == root {
            running = 0;
        } else {
            cursor = parent_of(skeleton, skeleton_base, cursor);
        }
        step += 1;
    }
    moved
}

/// Solves one tail-chain CCD (the CPU `solve_ccd_ik`): up to
/// [`CCD_ITERATIONS`] sweeps with an early exit at [`CCD_REACH_EPS`], then a
/// per-joint slerp from the saved input rotations by the weight. Only
/// rotations - bone lengths survive. Returns whether the pose changed.
///
/// The input rotations are saved in the model-matrix region of the scratch
/// (only the palette stage reads it later, and it rewrites it first).
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
// qual:allow(srp, max_parameters=7) reason: "the scratch, skeleton and effector addresses: one solve's whole input"
// qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
fn solve_ccd(
    scratch: &Storage<u32, 0, SCRATCH, ReadWrite>,
    base: u32,
    skeleton: &Storage<u32, 0, SKELETON>,
    skeleton_base: u32,
    joint_count: u32,
    effector: u32,
    effectors: &Storage<u32, 0, EFFECTORS>,
) -> u32 {
    let root = effectors.load(effector + EFFECTOR_JOINTS);
    let end = effectors.load(effector + EFFECTOR_JOINTS + 1);
    let weight = load_f32(effectors, effector + EFFECTOR_WEIGHT);
    let target = load_v3(effectors, effector + EFFECTOR_TARGET);
    if weight <= 0.0
        || finite(target.x) * finite(target.y) * finite(target.z) == 0
        || root >= joint_count
        || end >= joint_count
        || root == end
        || is_ancestor(skeleton, skeleton_base, joint_count, root, end) == 0
    {
        return 0;
    }
    let mut joint = 0u32;
    while joint < joint_count {
        let rotation = local_rotation(scratch, base, joint);
        store_quat(
            scratch,
            base + joint * SCRATCH_JOINT_WORDS + SCRATCH_MODEL,
            rotation,
        );
        joint += 1;
    }
    let mut moved = 0u32;
    let mut iteration = 0u32;
    while iteration < CCD_ITERATIONS {
        fk_refill(scratch, base, skeleton, skeleton_base, joint_count);
        if model_position(scratch, base, end).sub(target).length() <= CCD_REACH_EPS {
            // The CPU `break`: the sweep loop ends without another sweep.
            iteration = CCD_ITERATIONS;
        } else {
            moved |= ccd_sweep(
                scratch,
                base,
                skeleton,
                skeleton_base,
                joint_count,
                effector,
                effectors,
            );
            iteration += 1;
        }
    }
    if moved == 0 {
        return 0;
    }
    if weight < 1.0 {
        let mut cursor = parent_of(skeleton, skeleton_base, end);
        let mut running = 1u32;
        let mut step = 0u32;
        while running == 1 && cursor != JOINT_NONE && cursor < joint_count && step < joint_count {
            let original = load_quat(scratch, base + cursor * SCRATCH_JOINT_WORDS + SCRATCH_MODEL);
            let current = local_rotation(scratch, base, cursor);
            set_local_rotation(scratch, base, cursor, original.quat_slerp(current, weight));
            if cursor == root {
                running = 0;
            } else {
                cursor = parent_of(skeleton, skeleton_base, cursor);
            }
            step += 1;
        }
    }
    1
}

/// Bend-parameter grid of the three-bone search (the CPU reference's
/// `THREE_BONE_GRID`): both sides search the same samples.
const THREE_BONE_GRID: u32 = 16;
/// Bisection steps after the bracketing grid sample (the CPU reference's).
const THREE_BONE_BISECTIONS: u32 = 12;

/// Grid angle of sample `index`: `[0, π]` endpoints included.
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
fn three_bone_grid(index: u32) -> f32 {
    PI * (index as f32) / ((THREE_BONE_GRID - 1) as f32)
}

/// The planar chain vector at bend `phi` in the first bone's frame (`x`
/// along it, `y` toward the bend side; `z` unused) — the CPU
/// `three_bone_vector`.
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
fn three_bone_vector(phi: f32, l1: f32, l2: f32, l3: f32, ratio: f32) -> V3 {
    let a2 = phi;
    let a3 = phi * (1.0 + ratio);
    let x = l1 + l2 * ornis_gpu_shader::cos(a2) + l3 * ornis_gpu_shader::cos(a3);
    let y = l2 * ornis_gpu_shader::sin(a2) + l3 * ornis_gpu_shader::sin(a3);
    V3::new(x, y, 0.0)
}

/// Chain radius at bend `phi` (the CPU `three_bone_radius`).
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
fn three_bone_radius(phi: f32, l1: f32, l2: f32, l3: f32, ratio: f32) -> f32 {
    let vector = three_bone_vector(phi, l1, l2, l3, ratio);
    ornis_gpu_shader::sqrt(vector.x * vector.x + vector.y * vector.y)
}

/// Chain-vector angle at bend `phi`, relative to the first bone (the CPU
/// `three_bone_psi`); `0` for a fully folded vector, where `atan2` is
/// indeterminate.
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
fn three_bone_psi(phi: f32, l1: f32, l2: f32, l3: f32, ratio: f32) -> f32 {
    let vector = three_bone_vector(phi, l1, l2, l3, ratio);
    let mut angle = 0.0;
    if vector.x * vector.x + vector.y * vector.y > ZERO_LENGTH * ZERO_LENGTH {
        angle = ornis_gpu_shader::atan2(vector.y, vector.x);
    }
    angle
}

/// The bend `phi` whose chain radius matches `distance` closest (the CPU
/// `three_bone_phi`): grid bracket, then bisection.
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
fn three_bone_phi(l1: f32, l2: f32, l3: f32, ratio: f32, distance: f32) -> f32 {
    let mut min_r = three_bone_radius(0.0, l1, l2, l3, ratio);
    let mut max_r = min_r;
    let mut nearest = 0.0;
    let mut nearest_err = abs_f32(min_r - distance);
    let mut index = 1u32;
    while index < THREE_BONE_GRID {
        let phi = three_bone_grid(index);
        let r = three_bone_radius(phi, l1, l2, l3, ratio);
        if r < min_r {
            min_r = r;
        }
        if r > max_r {
            max_r = r;
        }
        let err = abs_f32(r - distance);
        if err < nearest_err {
            nearest_err = err;
            nearest = phi;
        }
        index += 1;
    }
    let d = clamp_f32(distance, min_r, max_r);
    let mut best_lo = 0.0;
    let mut best_hi = 0.0;
    let mut best_err = crate::math::FINITE_BOUND;
    let mut found = 0u32;
    let mut lo = 0.0;
    let mut lo_sign = three_bone_radius(0.0, l1, l2, l3, ratio) - d;
    index = 1;
    while index < THREE_BONE_GRID {
        let hi = three_bone_grid(index);
        let hi_sign = three_bone_radius(hi, l1, l2, l3, ratio) - d;
        if lo_sign * hi_sign <= 0.0 {
            let lo_err = abs_f32(lo_sign);
            let hi_err = abs_f32(hi_sign);
            let err = if lo_err < hi_err { lo_err } else { hi_err };
            if found == 0 || err < best_err {
                best_err = err;
                best_lo = lo;
                best_hi = hi;
                found = 1;
            }
        }
        lo = hi;
        lo_sign = hi_sign;
        index += 1;
    }
    if found == 0 {
        best_lo = nearest;
        best_hi = nearest;
    }
    let mut lo = best_lo;
    let mut hi = best_hi;
    let mut lo_sign = three_bone_radius(lo, l1, l2, l3, ratio) - d;
    let mut step = 0u32;
    while step < THREE_BONE_BISECTIONS {
        let mid = (lo + hi) / 2.0;
        let mid_sign = three_bone_radius(mid, l1, l2, l3, ratio) - d;
        if mid_sign * lo_sign <= 0.0 {
            hi = mid;
        } else {
            lo = mid;
            lo_sign = mid_sign;
        }
        step += 1;
    }
    (lo + hi) / 2.0
}

/// Aims `joint`'s bone (the segment toward `child`) at `desired` in the
/// joint's parent frame, blended by `weight` (the CPU three-bone write).
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
// qual:allow(srp, max_parameters=8) reason: "the buffers and offsets plus the joint, its child, the desired direction and the blend"
// qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
#[allow(clippy::too_many_arguments)]
fn aim_bone(
    scratch: &Storage<u32, 0, SCRATCH, ReadWrite>,
    base: u32,
    skeleton: &Storage<u32, 0, SKELETON>,
    skeleton_base: u32,
    joint: u32,
    child: u32,
    desired: V3,
    weight: f32,
) {
    let current = model_position(scratch, base, child)
        .sub(model_position(scratch, base, joint))
        .normalize();
    let delta = Quat::from_rotation_arc(current, desired);
    let parent = parent_model_rotation(scratch, base, skeleton, skeleton_base, joint);
    let local = local_rotation(scratch, base, joint);
    let solved = parent.quat_inverse().mul(delta).mul(parent).mul(local);
    let value = if weight >= 1.0 {
        solved
    } else {
        local.quat_slerp(solved, weight)
    };
    set_local_rotation(scratch, base, joint, value);
}

/// Solves one three-bone effector (the CPU `solve_three_bone_ik`): fold the
/// chain to the planar shape `phi`, then aim every bone at its shape
/// direction in order. Returns whether the pose changed.
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
// qual:allow(srp, max_parameters=7) reason: "the scratch, skeleton and effector addresses: one solve's whole input"
// qual:allow(complexity, max_cyclomatic=26) reason: "the solver mirrors the CPU reference guard for guard; each one is a documented no-op case"
// qual:allow(complexity, max_function_lines=110) reason: "one solver stage: the CPU reference is one function too, and splitting it would duplicate the fold"
// qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
fn solve_three_bone(
    scratch: &Storage<u32, 0, SCRATCH, ReadWrite>,
    base: u32,
    skeleton: &Storage<u32, 0, SKELETON>,
    skeleton_base: u32,
    joint_count: u32,
    effector: u32,
    effectors: &Storage<u32, 0, EFFECTORS>,
) -> u32 {
    let (root, mid, end) = (
        effectors.load(effector + EFFECTOR_JOINTS),
        effectors.load(effector + EFFECTOR_JOINTS + 1),
        effectors.load(effector + EFFECTOR_JOINTS + 2),
    );
    // The tip has no joint lane: `target.w` carries it as a float.
    let tip_value = load_f32(effectors, effector + EFFECTOR_TARGET + LAST_LANE);
    let weight = load_f32(effectors, effector + EFFECTOR_WEIGHT);
    // The ratio rides the aim lane.
    let ratio = load_f32(effectors, effector + EFFECTOR_AIM);
    let target = load_v3(effectors, effector + EFFECTOR_TARGET);
    if root >= joint_count
        || mid >= joint_count
        || end >= joint_count
        || finite(tip_value) == 0
        || tip_value < 0.0
        || tip_value >= (joint_count as f32)
        || finite(target.x) * finite(target.y) * finite(target.z) == 0
        || finite(ratio) == 0
        || weight <= 0.0
    {
        return 0;
    }
    let tip = tip_value as u32;
    // Chain check: the walk from `tip` upward passes `end`, then `mid`,
    // then `root`.
    let mut stage = 0u32;
    let mut cursor = parent_of(skeleton, skeleton_base, tip);
    let mut step = 0u32;
    let mut valid = 0u32;
    while step < joint_count && cursor != JOINT_NONE && cursor < joint_count {
        if stage == 0 && cursor == end {
            stage = 1;
        } else if stage == 1 && cursor == mid {
            stage = 2;
        } else if stage == 2 && cursor == root {
            valid = 1;
            stage = 3;
        }
        cursor = parent_of(skeleton, skeleton_base, cursor);
        step += 1;
    }
    if valid == 0 {
        return 0;
    }
    fk_refill(scratch, base, skeleton, skeleton_base, joint_count);
    let p0 = model_position(scratch, base, root);
    let p1 = model_position(scratch, base, mid);
    let p2 = model_position(scratch, base, end);
    let p3 = model_position(scratch, base, tip);
    let b1 = p1.sub(p0);
    let b2 = p2.sub(p1);
    let b3 = p3.sub(p2);
    let (l1, l2, l3) = (b1.length(), b2.length(), b3.length());
    if l1 <= ZERO_LENGTH || l2 <= ZERO_LENGTH || l3 <= ZERO_LENGTH {
        return 0;
    }
    let to_target = target.sub(p0);
    let distance = to_target.length();
    if distance <= ZERO_LENGTH {
        return 0;
    }
    let dir_t = to_target.div(distance);
    // Bend side: the pose's plane turned into the plane, then the CPU
    // fallbacks (first bone, second bone, arbitrary axis).
    let chord = p3.sub(p1);
    let bone1 = b1.normalize();
    let bone2 = b2.normalize();
    let mut side = dir_t.cross3(bone1.cross3(chord.v3_normalize_or_zero()));
    if side.dot(side) <= ZERO_LENGTH * ZERO_LENGTH {
        side = bone1.sub(dir_t.scale_v3(bone1.dot(dir_t)));
    }
    if side.dot(side) <= ZERO_LENGTH * ZERO_LENGTH {
        side = bone2.sub(dir_t.scale_v3(bone2.dot(dir_t)));
    }
    if side.dot(side) <= ZERO_LENGTH * ZERO_LENGTH {
        side = dir_t.v3_orthonormal();
    }
    let e1 = side.normalize();
    let phi = three_bone_phi(l1, l2, l3, ratio, distance);
    let psi = three_bone_psi(phi, l1, l2, l3, ratio);
    // Bone directions of the fold: the first cancels the chain-vector
    // angle, the others add their bend on top.
    let a1 = -psi;
    let a2 = phi - psi;
    let a3 = phi * (1.0 + ratio) - psi;
    let u1 = dir_t
        .scale_v3(ornis_gpu_shader::cos(a1))
        .add(e1.scale_v3(ornis_gpu_shader::sin(a1)));
    let u2 = dir_t
        .scale_v3(ornis_gpu_shader::cos(a2))
        .add(e1.scale_v3(ornis_gpu_shader::sin(a2)));
    let u3 = dir_t
        .scale_v3(ornis_gpu_shader::cos(a3))
        .add(e1.scale_v3(ornis_gpu_shader::sin(a3)));
    fk_refill(scratch, base, skeleton, skeleton_base, joint_count);
    aim_bone(
        scratch,
        base,
        skeleton,
        skeleton_base,
        root,
        mid,
        u1,
        weight,
    );
    fk_refill(scratch, base, skeleton, skeleton_base, joint_count);
    aim_bone(scratch, base, skeleton, skeleton_base, mid, end, u2, weight);
    fk_refill(scratch, base, skeleton, skeleton_base, joint_count);
    aim_bone(scratch, base, skeleton, skeleton_base, end, tip, u3, weight);
    1
}

/// One limit record: clamps its joint's local rotation in place. Returns
/// whether a limit ran (the CPU stage counts the same way).
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
// qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
fn apply_limit(
    scratch: &Storage<u32, 0, SCRATCH, ReadWrite>,
    base: u32,
    joint_count: u32,
    effector: u32,
    effectors: &Storage<u32, 0, EFFECTORS>,
) -> u32 {
    let kind = effectors.load(effector + EFFECTOR_KIND);
    let joint = effectors.load(effector + EFFECTOR_JOINTS);
    if joint >= joint_count {
        return 0;
    }
    let axis = load_v3(effectors, effector + EFFECTOR_AIM);
    let bounds = load_v3(effectors, effector + EFFECTOR_TARGET);
    if kind == KIND_HINGE {
        limit_hinge(scratch, base, joint, axis, bounds.x, bounds.y)
    } else if kind == KIND_CONE {
        limit_cone(scratch, base, joint, axis, bounds.x)
    } else if kind == KIND_SWING_TWIST {
        limit_swing_twist(scratch, base, joint, axis, bounds.x, bounds.y)
    } else {
        0
    }
}

/// Hinge clamp (the CPU `hinge`): clamp the signed angle about `axis`.
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
// qual:allow(srp, max_parameters=6) reason: "the joint, its axis and the two bounds"
// qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
fn limit_hinge(
    scratch: &Storage<u32, 0, SCRATCH, ReadWrite>,
    base: u32,
    joint: u32,
    axis: V3,
    min: f32,
    max: f32,
) -> u32 {
    let axis = axis.v3_normalize_or_zero();
    if axis == V3::ZERO || finite(min) == 0 || finite(max) == 0 || min > max {
        return 0;
    }
    let rotation = local_rotation(scratch, base, joint);
    let vector = V3::new(rotation.x, rotation.y, rotation.z);
    let angle = 2.0 * ornis_gpu_shader::atan2(vector.dot(axis), rotation.w);
    let clamped = clamp_f32(angle, min, max);
    set_local_rotation(scratch, base, joint, Quat::from_axis_angle(axis, clamped));
    1
}

/// Cone clamp (the CPU `cone`): bring the rotated axis back onto the cone.
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
// qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
// The bound check stays two comparisons: `RangeInclusive::contains` is host
// sugar the shader subset does not need to lower.
#[allow(clippy::manual_range_contains)]
fn limit_cone(
    scratch: &Storage<u32, 0, SCRATCH, ReadWrite>,
    base: u32,
    joint: u32,
    axis: V3,
    half_angle: f32,
) -> u32 {
    let axis = axis.v3_normalize_or_zero();
    if axis == V3::ZERO || finite(half_angle) == 0 || half_angle < 0.0 || half_angle > PI {
        return 0;
    }
    let rotation = local_rotation(scratch, base, joint);
    let current = rotation.rotate(axis).v3_normalize_or_zero();
    if current == V3::ZERO {
        return 0;
    }
    let cosine = clamp_f32(current.dot(axis), -1.0, 1.0);
    let half_sin = ornis_gpu_shader::sin(half_angle);
    let half_cos = ornis_gpu_shader::cos(half_angle);
    if cosine >= half_cos {
        return 1;
    }
    let perpendicular = current.sub(axis.scale_v3(cosine)).v3_normalize_or_zero();
    if perpendicular == V3::ZERO {
        return 0;
    }
    let boundary = axis
        .scale_v3(half_cos)
        .add(perpendicular.scale_v3(half_sin));
    set_local_rotation(
        scratch,
        base,
        joint,
        Quat::from_rotation_arc(current, boundary).mul(rotation),
    );
    1
}

/// Swing-twist clamp (the CPU `swing_twist`): clamp both parts.
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
// qual:allow(srp, max_parameters=6) reason: "the joint, its twist axis and the two bounds"
// qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
fn limit_swing_twist(
    scratch: &Storage<u32, 0, SCRATCH, ReadWrite>,
    base: u32,
    joint: u32,
    twist_axis: V3,
    swing_limit: f32,
    twist_limit: f32,
) -> u32 {
    let axis = twist_axis.v3_normalize_or_zero();
    if axis == V3::ZERO
        || finite(swing_limit) == 0
        || finite(twist_limit) == 0
        || swing_limit < 0.0
        || twist_limit < 0.0
    {
        return 0;
    }
    let rotation = local_rotation(scratch, base, joint);
    let vector = V3::new(rotation.x, rotation.y, rotation.z);
    let projected = vector.dot(axis);
    // Twist: the vector part along the axis; scalar lanes, so the fallback
    // never becomes a constant aggregate phi.
    let mut tx = axis.x * projected;
    let mut ty = axis.y * projected;
    let mut tz = axis.z * projected;
    let mut tw = rotation.w;
    let twist_length_squared = tx * tx + ty * ty + tz * tz + tw * tw;
    if twist_length_squared > AIM_EPSILON_SQ {
        let reciprocal = 1.0 / ornis_gpu_shader::sqrt(twist_length_squared);
        tx *= reciprocal;
        ty *= reciprocal;
        tz *= reciprocal;
        tw *= reciprocal;
    } else {
        tx = 0.0;
        ty = 0.0;
        tz = 0.0;
        tw = 1.0;
    }
    let swing_part = rotation.mul(Quat::from_xyzw(-tx, -ty, -tz, tw));
    let swing_axis = V3::new(swing_part.x, swing_part.y, swing_part.z);
    let swing_angle = 2.0 * ornis_gpu_shader::atan2(swing_axis.length(), abs_f32(swing_part.w));
    let mut sx = swing_part.x;
    let mut sy = swing_part.y;
    let mut sz = swing_part.z;
    let mut sw = swing_part.w;
    if swing_angle > swing_limit {
        let direction = swing_axis.v3_normalize_or_zero();
        if direction == V3::ZERO {
            return 0;
        }
        let half = swing_limit / 2.0;
        let sine = ornis_gpu_shader::sin(half);
        sx = direction.x * sine;
        sy = direction.y * sine;
        sz = direction.z * sine;
        sw = ornis_gpu_shader::cos(half);
    }
    let twist_angle = 2.0 * ornis_gpu_shader::atan2(projected, rotation.w);
    let twist_clamped =
        Quat::from_axis_angle(axis, clamp_f32(twist_angle, -twist_limit, twist_limit));
    set_local_rotation(
        scratch,
        base,
        joint,
        Quat::from_xyzw(sx, sy, sz, sw).mul(twist_clamped),
    );
    1
}

/// Chain cap of the curve solver: the palette joint limit.
const MAX_CHAIN: u32 = 128;
/// Middle coordinate of the LUT probe (the reserved z axis).
const CURVE_MID: f32 = 0.5;

/// `a` when `a < b`, else `b`.
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
fn min_u32(a: u32, b: u32) -> u32 {
    if a < b { a } else { b }
}

/// `start + (end - start)·factor` (one lerp).
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
fn mix_f32(start: f32, end: f32, factor: f32) -> f32 {
    start + (end - start) * factor
}

/// One table entry, clamped to the dimensions (the CPU `SpineLut::at`).
// qual:allow(srp, max_parameters=6) reason: "the effector table, the record address and the three table coordinates"
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
fn lut_at(
    effectors: &Storage<u32, 0, EFFECTORS>,
    offset: u32,
    dims: (u32, u32, u32),
    x: u32,
    y: u32,
    z: u32,
) -> f32 {
    // `last` is the stored dimension (0 allowed) and the table edge is
    // `last + 1`, so no `x - 1` is ever formed: LLVM folds `max(x,1) - 1`
    // into a saturating subtraction the translator rejects.
    let (last_x, last_y) = (dims.0, dims.1);
    let (dx, dy) = (last_x + 1, last_y + 1);
    let index = min_u32(x, last_x) + dx * (min_u32(y, last_y) + dy * min_u32(z, dims.2));
    load_f32(effectors, offset + index)
}

/// Trilinear sample of the staged table at `point` in `[0, 1]³`, clamped
/// (the CPU `SpineLut::sample`).
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
fn sample_lut(
    effectors: &Storage<u32, 0, EFFECTORS>,
    offset: u32,
    dims: (u32, u32, u32),
    point: V3,
) -> f32 {
    let (last_x, last_y, last_z) = (dims.0, dims.1, dims.2);
    let scaled_x = clamp_f32(point.x, 0.0, 1.0) * last_x as f32;
    let scaled_y = clamp_f32(point.y, 0.0, 1.0) * last_y as f32;
    let scaled_z = clamp_f32(point.z, 0.0, 1.0) * last_z as f32;
    let floor_x = ornis_gpu_shader::floor(scaled_x);
    let floor_y = ornis_gpu_shader::floor(scaled_y);
    let floor_z = ornis_gpu_shader::floor(scaled_z);
    let x0 = min_u32(floor_x as u32, last_x);
    let y0 = min_u32(floor_y as u32, last_y);
    let z0 = min_u32(floor_z as u32, last_z);
    let x1 = min_u32(x0 + 1, last_x);
    let y1 = min_u32(y0 + 1, last_y);
    let z1 = min_u32(z0 + 1, last_z);
    let tx = scaled_x - floor_x;
    let ty = scaled_y - floor_y;
    let tz = scaled_z - floor_z;
    let below = mix_f32(
        mix_f32(
            lut_at(effectors, offset, dims, x0, y0, z0),
            lut_at(effectors, offset, dims, x1, y0, z0),
            tx,
        ),
        mix_f32(
            lut_at(effectors, offset, dims, x0, y1, z0),
            lut_at(effectors, offset, dims, x1, y1, z0),
            tx,
        ),
        ty,
    );
    let above = mix_f32(
        mix_f32(
            lut_at(effectors, offset, dims, x0, y0, z1),
            lut_at(effectors, offset, dims, x1, y0, z1),
            tx,
        ),
        mix_f32(
            lut_at(effectors, offset, dims, x0, y1, z1),
            lut_at(effectors, offset, dims, x1, y1, z1),
            tx,
        ),
        ty,
    );
    mix_f32(below, above, tz)
}

/// Share of one joint: the staged LUT profile when present, else `t²`.
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
fn curve_share(
    effectors: &Storage<u32, 0, EFFECTORS>,
    effector: u32,
    lut_flag: f32,
    angle: f32,
    t: f32,
) -> f32 {
    if lut_flag == 0.0 {
        return t * t;
    }
    let lut_offset = load_f32(effectors, effector + EFFECTOR_TARGET + 1) as u32;
    let dims = (
        load_f32(effectors, effector + EFFECTOR_TARGET + 2) as u32,
        load_f32(effectors, effector + EFFECTOR_TARGET + LAST_LANE) as u32,
        load_f32(effectors, effector + EFFECTOR_WEIGHT + 1) as u32,
    );
    max_f32(
        sample_lut(
            effectors,
            lut_offset,
            dims,
            V3::new(t, clamp_f32(abs_f32(angle) / PI, 0.0, 1.0), CURVE_MID),
        ),
        0.0,
    )
}

/// One spine/tail curve record (the CPU `apply_curve`): distributes the bend
/// over the chain, parent first, with the `t²` profile or the 3D LUT.
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
// qual:allow(complexity, max_function_lines=81) reason: "one curve stage: the chain walk, the share table and the parent-first writes are the CPU reference in one function"
// qual:allow(complexity, max_cyclomatic=21) reason: "the chain walk and the two loops mirror the CPU reference branch for branch"
// qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
// qual:allow(srp, max_parameters=7) reason: "the scratch, skeleton and effector addresses: one curve's whole input"
fn solve_curve(
    scratch: &Storage<u32, 0, SCRATCH, ReadWrite>,
    base: u32,
    skeleton: &Storage<u32, 0, SKELETON>,
    skeleton_base: u32,
    joint_count: u32,
    effector: u32,
    effectors: &Storage<u32, 0, EFFECTORS>,
) -> u32 {
    let root = effectors.load(effector + EFFECTOR_JOINTS);
    let end = effectors.load(effector + EFFECTOR_JOINTS + 1);
    let weight = load_f32(effectors, effector + EFFECTOR_WEIGHT);
    let angle = load_f32(effectors, effector + EFFECTOR_TARGET);
    let lut_flag = load_f32(effectors, effector + EFFECTOR_AIM + LAST_LANE);
    let axis = load_v3(effectors, effector + EFFECTOR_AIM).v3_normalize_or_zero();
    if axis == V3::ZERO
        || finite(angle) == 0
        || weight <= 0.0
        || root >= joint_count
        || end >= joint_count
        || root == end
    {
        return 0;
    }
    // The chain, end first (the parent walk), exactly like the CPU.
    let mut chain: [u32; MAX_CHAIN as usize] = [0; MAX_CHAIN as usize];
    let mut count = 0u32;
    let mut cursor = end;
    let mut found_root = 0u32;
    let mut running = 1u32;
    while running == 1 && count < MAX_CHAIN {
        chain[count as usize] = cursor;
        count += 1;
        if cursor == root {
            found_root = 1;
            running = 0;
        } else if cursor >= joint_count {
            running = 0;
        } else {
            let parent = parent_of(skeleton, skeleton_base, cursor);
            if parent == JOINT_NONE || parent >= joint_count {
                running = 0;
            } else {
                cursor = parent;
            }
        }
    }
    if found_root == 0 || count < 2 {
        return 0;
    }
    // Shares from the profile, normalized so the chain bends by `angle`.
    let mut shares: [f32; MAX_CHAIN as usize] = [0.0; MAX_CHAIN as usize];
    let mut total = 0.0f32;
    let mut slot = 0u32;
    while slot < count {
        // The tip is slot 0, the root slot count-1: `t` grows root → tip.
        let t = (count - slot) as f32 / count as f32;
        let raw = curve_share(effectors, effector, lut_flag, angle, t);
        shares[slot as usize] = raw;
        total += raw;
        slot += 1;
    }
    if total <= 0.0 || finite(total) == 0 {
        return 0;
    }
    let mut written = 0u32;
    let mut position = 0u32;
    while position < count {
        // Parent first: the chain is end-first, so walk it backwards.
        let joint = chain[(count - 1 - position) as usize];
        let share = shares[(count - 1 - position) as usize] / total;
        if share > 0.0 {
            fk_refill(scratch, base, skeleton, skeleton_base, joint_count);
            let parent = parent_model_rotation(scratch, base, skeleton, skeleton_base, joint);
            let delta = Quat::from_axis_angle(axis, angle * share);
            let local = local_rotation(scratch, base, joint);
            let solved = parent.quat_inverse().mul(delta).mul(parent).mul(local);
            let value = if weight >= 1.0 {
                solved
            } else {
                local.quat_slerp(solved, weight)
            };
            set_local_rotation(scratch, base, joint, value);
            written += 1;
        }
        position += 1;
    }
    written
}

/// One two-bone effector's pull contribution: writes the pull vector and
/// its strength, and answers `0` when the solver would not run it (the CPU
/// `base_shift` filter).
// qual:allow(srp, max_parameters=6) reason: "the scratch, skeleton and effector addresses plus two outputs"
#[allow(clippy::too_many_arguments)]
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
// qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
// qual:allow(srp, max_parameters=9) reason: "a dispatch stage takes its buffers and block offsets together; one record of the pass, not separable concerns"
fn pull_contribution(
    scratch: &Storage<u32, 0, SCRATCH, ReadWrite>,
    base: u32,
    skeleton: &Storage<u32, 0, SKELETON>,
    skeleton_base: u32,
    joint_count: u32,
    effector: u32,
    effectors: &Storage<u32, 0, EFFECTORS>,
    pull: &mut V3,
    weight_out: &mut f32,
) -> u32 {
    let strength = load_f32(effectors, effector + EFFECTOR_WEIGHT);
    if strength <= 0.0 {
        return 0;
    }
    let triple = (
        effectors.load(effector + EFFECTOR_JOINTS),
        effectors.load(effector + EFFECTOR_JOINTS + 1),
        effectors.load(effector + EFFECTOR_JOINTS + 2),
    );
    let aim_base = base + joint_count * SCRATCH_JOINT_WORDS;
    let valid = fold_chain(
        scratch,
        base,
        aim_base,
        skeleton,
        skeleton_base,
        joint_count,
        triple,
        load_v3(effectors, effector + EFFECTOR_TARGET),
        strength,
        // The pull never uses an explicit plane (`has_pole = 0`); the lane is
        // passed as a runtime value because a constant aggregate cannot cross
        // the inlined helper's pointer parameter.
        load_v3(effectors, effector + EFFECTOR_AIM),
        0,
    );
    if valid == 0 {
        return 0;
    }
    let (root, mid, end) = triple;
    let reach = model_position(scratch, base, mid)
        .sub(model_position(scratch, base, root))
        .length()
        + model_position(scratch, base, end)
            .sub(model_position(scratch, base, mid))
            .length();
    let to_target =
        load_v3(effectors, effector + EFFECTOR_TARGET).sub(model_position(scratch, base, root));
    let distance = to_target.length();
    if reach <= 0.0 || distance <= 0.0 {
        return 0;
    }
    *pull = to_target
        .div(distance)
        .scale_v3(max_f32(distance - reach, 0.0) * strength);
    *weight_out = strength;
    1
}

/// Runs the §8.7 base pull (the CPU `pull_base`): the base joint's local
/// translation takes the weighted mean shortfall, written in its parent
/// frame.
// qual:allow(srp, max_parameters=6) reason: "the root's buffers and block offsets: one stage's whole input"
#[allow(clippy::too_many_arguments)]
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
// qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
// qual:allow(srp, max_parameters=10) reason: "a dispatch stage takes its buffers and block offsets together; one record of the pass, not separable concerns"
fn pull_base(
    roots: &Storage<u32, 0, ROOTS>,
    meta: u32,
    scratch: &Storage<u32, 0, SCRATCH, ReadWrite>,
    base: u32,
    skeleton: &Storage<u32, 0, SKELETON>,
    skeleton_base: u32,
    joint_count: u32,
    effectors: &Storage<u32, 0, EFFECTORS>,
    effector_offset: u32,
    effector_count: u32,
) {
    let base_joint = roots.load(meta + META_BASE_JOINT);
    let base_weight = load_f32(roots, meta + META_BASE_WEIGHT);
    if base_joint >= joint_count || base_weight <= 0.0 {
        return;
    }
    fk_refill(scratch, base, skeleton, skeleton_base, joint_count);
    let mut total = V3::ZERO;
    let mut weight_sum = 0.0f32;
    let mut index = 0u32;
    while index < effector_count {
        let effector = effector_offset + index * EFFECTOR_WORDS;
        if effectors.load(effector + EFFECTOR_KIND) == KIND_TWO_BONE {
            let mut pull = V3::ZERO;
            let mut strength = 0.0f32;
            let pulled = pull_contribution(
                scratch,
                base,
                skeleton,
                skeleton_base,
                joint_count,
                effector,
                effectors,
                &mut pull,
                &mut strength,
            );
            if pulled != 0 {
                total = total.add(pull);
                weight_sum += strength;
            }
        }
        index += 1;
    }
    if weight_sum <= 0.0 {
        return;
    }
    let shift = total.div(weight_sum).scale_v3(base_weight);
    if shift.is_finite() == 0 {
        return;
    }
    let parent = parent_model_rotation(scratch, base, skeleton, skeleton_base, base_joint);
    add_local_translation(
        scratch,
        base,
        base_joint,
        parent.quat_inverse().rotate(shift),
    );
}

/// Applies every effector in order (the CPU `apply_ik_stack` tail).
// qual:allow(srp, max_parameters=6) reason: "the root's buffers and block offsets: one stage's whole input"
#[allow(clippy::too_many_arguments)]
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
// qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
// qual:allow(srp, max_parameters=8) reason: "a dispatch stage takes its buffers and block offsets together; one record of the pass, not separable concerns"
fn apply_effectors(
    scratch: &Storage<u32, 0, SCRATCH, ReadWrite>,
    base: u32,
    skeleton: &Storage<u32, 0, SKELETON>,
    skeleton_base: u32,
    joint_count: u32,
    effectors: &Storage<u32, 0, EFFECTORS>,
    effector_offset: u32,
    effector_count: u32,
) {
    let mut index = 0u32;
    while index < effector_count {
        let effector = effector_offset + index * EFFECTOR_WORDS;
        let kind = effectors.load(effector + EFFECTOR_KIND);
        if kind == KIND_TWO_BONE || kind == KIND_POLE_TWO_BONE {
            solve_chain(
                scratch,
                base,
                skeleton,
                skeleton_base,
                joint_count,
                effector,
                effectors,
            );
        } else if kind == KIND_LOOK_AT {
            solve_look_at(
                scratch,
                base,
                skeleton,
                skeleton_base,
                joint_count,
                effector,
                effectors,
            );
        } else if kind == KIND_CCD {
            solve_ccd(
                scratch,
                base,
                skeleton,
                skeleton_base,
                joint_count,
                effector,
                effectors,
            );
        } else if kind == KIND_THREE_BONE {
            solve_three_bone(
                scratch,
                base,
                skeleton,
                skeleton_base,
                joint_count,
                effector,
                effectors,
            );
        } else if kind == KIND_CURVE {
            // §8.11 curves: whole-chain bend, after the limits.
            solve_curve(
                scratch,
                base,
                skeleton,
                skeleton_base,
                joint_count,
                effector,
                effectors,
            );
        } else if kind >= KIND_HINGE {
            // §8.10 limits: the local-rotation clamp needs no FK, and the
            // records follow the stack so they run after every effector.
            apply_limit(scratch, base, joint_count, effector, effectors);
        }
        index += 1;
    }
}

/// Local matrix `T·R·S` of one working joint.
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
fn local_matrix(scratch: &Storage<u32, 0, SCRATCH, ReadWrite>, base: u32, joint: u32) -> M4 {
    M4::from_scale_rotation_translation(
        local_scale(scratch, base, joint),
        local_rotation(scratch, base, joint),
        local_translation(scratch, base, joint),
    )
}

/// Composes model matrices with the root transform and writes the palette
/// (`model * inverse_bind` and its inverse transpose) for every joint.
///
/// The first loop stores each model matrix in the palette's matrix slot
/// (parents precede children, so the parent is already there); the second
/// multiplies by the bind inverse in place. Nothing else reads the slot in
/// between, so no second matrix buffer is needed.
// qual:allow(srp, max_parameters=6) reason: "the root record, its buffers and block offsets: the palette stage's whole input"
#[allow(clippy::too_many_arguments)]
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
// qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
// qual:allow(srp, max_parameters=9) reason: "a dispatch stage takes its buffers and block offsets together; one record of the pass, not separable concerns"
fn write_palette(
    roots: &Storage<u32, 0, ROOTS>,
    meta: u32,
    scratch: &Storage<u32, 0, SCRATCH, ReadWrite>,
    base: u32,
    skeleton: &Storage<u32, 0, SKELETON>,
    skeleton_base: u32,
    palettes: &Storage<u32, 0, PALETTES, ReadWrite>,
    slots: &Storage<u32, 0, SLOTS>,
    joint_count: u32,
) {
    let root = load_m4(roots, meta + META_ROOT);
    let slot_list_offset = roots.load(meta + META_SLOT_LIST_OFFSET);
    let slot_count = roots.load(meta + META_SLOT_COUNT);
    // One solve, every mesh slot of the root: the list holds the slots the
    // extraction grouped under this root.
    let mut slot_index = 0u32;
    while slot_index < slot_count {
        let palette_base = slots.load(slot_list_offset + slot_index) * PALETTE_SLOT_WORDS;
        let mut joint = 0u32;
        while joint < joint_count {
            let local = local_matrix(scratch, base, joint);
            let parent = parent_of(skeleton, skeleton_base, joint);
            let model = if parent != JOINT_NONE && parent < joint {
                load_m4(
                    palettes,
                    palette_base + parent * PALETTE_JOINT_WORDS + PALETTE_MATRIX,
                )
                .mul(local)
            } else {
                root.mul(local)
            };
            store_m4(
                palettes,
                palette_base + joint * PALETTE_JOINT_WORDS + PALETTE_MATRIX,
                model,
            );
            joint += 1;
        }
        joint = 0u32;
        while joint < joint_count {
            let at = palette_base + joint * PALETTE_JOINT_WORDS;
            let model = load_m4(palettes, at + PALETTE_MATRIX);
            let inverse_bind = load_m4(
                skeleton,
                skeleton_base + joint * SKELETON_JOINT_WORDS + SKELETON_INVERSE_BIND,
            );
            let skin = model.mul(inverse_bind);
            store_m4(palettes, at + PALETTE_MATRIX, skin);
            store_m4(palettes, at + PALETTE_NORMAL, skin.normal_matrix());
            joint += 1;
        }
        slot_index += 1;
    }
}

/// `solved` when `flag != 0`, else `fallback` (one scalar, no aggregate
/// select a phi would turn into a copy).
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
fn select_f32(flag: u32, solved: f32, fallback: f32) -> f32 {
    if flag != 0 { solved } else { fallback }
}

/// Writes the node poses and the attached objects' records.
///
/// For every node record the solved local TRS is masked by the channels the
/// clip authored (absent channels keep the staged fallback, exactly the CPU
/// node write), composed under the node's parent global TRS the same way
/// `GlobalTransform::mul_local` does, and stored in the record. Every
/// attachment then gets `node_global · correction`: a non-skinned target's
/// per-object model (plus its inverse transpose) is written in place, a
/// skinned target's delta is stored back into the attach record for
/// [`cs_main_attach`] to compose into the palette after every solve (#563).
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
// qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
fn write_nodes(
    roots: &Storage<u32, 0, ROOTS>,
    meta: u32,
    scratch: &Storage<u32, 0, SCRATCH, ReadWrite>,
    base: u32,
    per_objects: &Storage<u32, 0, PER_OBJECTS, ReadWrite>,
) {
    let node_offset = roots.load(meta + META_NODE_OFFSET);
    let node_count = roots.load(meta + META_NODE_COUNT);
    let mut index = 0u32;
    while index < node_count {
        let record = base + node_offset + index * NODE_WORDS;
        let joint = scratch.load(record + NODE_JOINT);
        // Masked local TRS: solved channels where the clip authored them,
        // the staged node fallback otherwise — exactly the CPU node write.
        // Scalars first, one construction after: a phi over aggregates
        // lowers to a rejected copy.
        let mut tx = load_f32(scratch, record + NODE_FALLBACK_TRANSLATION);
        let mut ty = load_f32(scratch, record + NODE_FALLBACK_TRANSLATION + 1);
        let mut tz = load_f32(scratch, record + NODE_FALLBACK_TRANSLATION + 2);
        let mut rx = load_f32(scratch, record + NODE_FALLBACK_ROTATION);
        let mut ry = load_f32(scratch, record + NODE_FALLBACK_ROTATION + 1);
        let mut rz = load_f32(scratch, record + NODE_FALLBACK_ROTATION + 2);
        let mut rw = load_f32(scratch, record + NODE_FALLBACK_ROTATION + LAST_LANE);
        let mut sx = load_f32(scratch, record + NODE_FALLBACK_SCALE);
        let mut sy = load_f32(scratch, record + NODE_FALLBACK_SCALE + 1);
        let mut sz = load_f32(scratch, record + NODE_FALLBACK_SCALE + 2);
        if joint != JOINT_NONE {
            let solved = local_translation(scratch, base, joint);
            tx = select_f32(scratch.load(record + NODE_TRANSLATION), solved.x, tx);
            ty = select_f32(scratch.load(record + NODE_TRANSLATION), solved.y, ty);
            tz = select_f32(scratch.load(record + NODE_TRANSLATION), solved.z, tz);
            let solved = local_scale(scratch, base, joint);
            sx = select_f32(scratch.load(record + NODE_SCALE), solved.x, sx);
            sy = select_f32(scratch.load(record + NODE_SCALE), solved.y, sy);
            sz = select_f32(scratch.load(record + NODE_SCALE), solved.z, sz);
            // The CPU normalizes the written rotation and keeps the node's
            // when it is degenerate (`UnitQuat::normalize`); mirror both by
            // writing only a normalized solved value.
            if scratch.load(record + NODE_ROTATION) != 0 {
                let solved = local_rotation(scratch, base, joint);
                let length_squared = solved.x * solved.x
                    + solved.y * solved.y
                    + solved.z * solved.z
                    + solved.w * solved.w;
                if length_squared >= NODE_DEGENERATE_LEN2 && finite(length_squared) == 1 {
                    let reciprocal = 1.0 / ornis_gpu_shader::sqrt(length_squared);
                    rx = solved.x * reciprocal;
                    ry = solved.y * reciprocal;
                    rz = solved.z * reciprocal;
                    rw = solved.w * reciprocal;
                }
            }
        }
        // Parent global TRS: node records are packed parent-before-child and
        // store their output TRS, so the parent is already there. Identity at
        // a hierarchy root (`GlobalTransform::from_local`).
        let parent = scratch.load(record + NODE_PARENT);
        let mut ptx = 0.0;
        let mut pty = 0.0;
        let mut ptz = 0.0;
        let mut prx = 0.0;
        let mut pry = 0.0;
        let mut prz = 0.0;
        let mut prw = 1.0;
        let mut psx = 1.0;
        let mut psy = 1.0;
        let mut psz = 1.0;
        if parent != JOINT_NONE {
            let at = base + node_offset + parent * NODE_WORDS;
            ptx = load_f32(scratch, at + NODE_GLOBAL_TRANSLATION);
            pty = load_f32(scratch, at + NODE_GLOBAL_TRANSLATION + 1);
            ptz = load_f32(scratch, at + NODE_GLOBAL_TRANSLATION + 2);
            prx = load_f32(scratch, at + NODE_GLOBAL_ROTATION);
            pry = load_f32(scratch, at + NODE_GLOBAL_ROTATION + 1);
            prz = load_f32(scratch, at + NODE_GLOBAL_ROTATION + 2);
            prw = load_f32(scratch, at + NODE_GLOBAL_ROTATION + LAST_LANE);
            psx = load_f32(scratch, at + NODE_GLOBAL_SCALE);
            psy = load_f32(scratch, at + NODE_GLOBAL_SCALE + 1);
            psz = load_f32(scratch, at + NODE_GLOBAL_SCALE + 2);
        }
        let parent_rotation = Quat::from_xyzw(prx, pry, prz, prw);
        // `GlobalTransform::mul_local`, operation for operation: translation
        // through the parent's rotation and scale, scales multiplied, the
        // rotation product renormalized with the parent kept when degenerate.
        let scaled = V3::new(psx * tx, psy * ty, psz * tz);
        let rotated = parent_rotation.rotate(scaled);
        let gtx = ptx + rotated.x;
        let gty = pty + rotated.y;
        let gtz = ptz + rotated.z;
        let gsx = psx * sx;
        let gsy = psy * sy;
        let gsz = psz * sz;
        let combined = parent_rotation.mul(Quat::from_xyzw(rx, ry, rz, rw));
        let mut gx = prx;
        let mut gy = pry;
        let mut gz = prz;
        let mut gw = prw;
        let length_squared = combined.x * combined.x
            + combined.y * combined.y
            + combined.z * combined.z
            + combined.w * combined.w;
        if length_squared >= NODE_DEGENERATE_LEN2 && finite(length_squared) == 1 {
            let reciprocal = 1.0 / ornis_gpu_shader::sqrt(length_squared);
            gx = combined.x * reciprocal;
            gy = combined.y * reciprocal;
            gz = combined.z * reciprocal;
            gw = combined.w * reciprocal;
        }
        store_f32(scratch, record + NODE_GLOBAL_TRANSLATION, gtx);
        store_f32(scratch, record + NODE_GLOBAL_TRANSLATION + 1, gty);
        store_f32(scratch, record + NODE_GLOBAL_TRANSLATION + 2, gtz);
        store_f32(scratch, record + NODE_GLOBAL_ROTATION, gx);
        store_f32(scratch, record + NODE_GLOBAL_ROTATION + 1, gy);
        store_f32(scratch, record + NODE_GLOBAL_ROTATION + 2, gz);
        store_f32(scratch, record + NODE_GLOBAL_ROTATION + LAST_LANE, gw);
        store_f32(scratch, record + NODE_GLOBAL_SCALE, gsx);
        store_f32(scratch, record + NODE_GLOBAL_SCALE + 1, gsy);
        store_f32(scratch, record + NODE_GLOBAL_SCALE + 2, gsz);
        // The attached objects' correction was measured against the CPU
        // `GlobalTransform` matrix, so build the same matrix here.
        let model = M4::from_scale_rotation_translation(
            V3::new(gsx, gsy, gsz),
            Quat::from_xyzw(gx, gy, gz, gw),
            V3::new(gtx, gty, gtz),
        );
        // Attached objects read the node's model and their object-local
        // correction. A skinned target draws through a skeleton palette, which
        // another root invocation (or the host) may write in the same dispatch
        // in any order: its delta is stored back into the record and applied by
        // `cs_main_attach` after every solve (#563), never as a per-object model.
        let attach_offset = scratch.load(record + NODE_ATTACH_OFFSET);
        let attach_count = scratch.load(record + NODE_ATTACH_COUNT);
        let mut attach = 0u32;
        while attach < attach_count {
            let source = base + attach_offset + attach * ATTACH_WORDS;
            let slot = scratch.load(source + ATTACH_SLOT);
            let joints = scratch.load(source + ATTACH_JOINTS);
            let object = model.mul(load_m4(scratch, source + ATTACH_LOCAL));
            if joints > 0 {
                store_m4(scratch, source + ATTACH_LOCAL, object);
            } else {
                let at = slot * PER_OBJECT_WORDS;
                store_m4(per_objects, at + PER_OBJECT_MODEL, object);
                store_m4(per_objects, at + PER_OBJECT_NORMAL, object.normal_matrix());
            }
            attach += 1;
        }
        index += 1;
    }
}

/// Squared length below which the node write keeps its previous rotation
/// (`UnitQuat::normalize`'s threshold, `ornis_core::units`).
const NODE_DEGENERATE_LEN2: f32 = 1e-12;

/// Copies one root's local pose from the extraction buffer into scratch.
// qual:allow(test_quality, untested) reason: "shader helper; the headless parity gate runs the generated WGSL on a device against the CPU reference"
fn stage_locals(
    locals: &Storage<u32, 0, LOCALS>,
    locals_offset: u32,
    scratch: &Storage<u32, 0, SCRATCH, ReadWrite>,
    base: u32,
    joint_count: u32,
) {
    let mut joint = 0u32;
    while joint < joint_count {
        let source = locals_offset + joint * JOINT_LOCAL_WORDS;
        let dest = base + joint * SCRATCH_JOINT_WORDS;
        let mut word = 0u32;
        while word < JOINT_LOCAL_WORDS {
            scratch.store(dest + word, locals.load(source + word));
            word += 1;
        }
        joint += 1;
    }
}

/// GPU IK → FK → palette for one root record.
///
/// Bindings are the word layouts of [`crate::layout`]: root records,
/// pre-IK locals, skeleton topology, effectors, solver scratch and the
/// joint palette. One invocation per root; `id` past the root count is a
/// no-op.
#[gpu_entry(compute(threads(64)))]
#[allow(clippy::too_many_arguments)]
// qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
// qual:allow(srp, max_parameters=9) reason: "a dispatch stage takes its buffers and block offsets together; one record of the pass, not separable concerns"
pub fn cs_main(
    id: u32,
    #[gpu(storage_buffer, group = 0, binding = 0, read_only)] roots: Storage<u32>,
    #[gpu(storage_buffer, group = 0, binding = 1, read_only)] locals: Storage<u32>,
    #[gpu(storage_buffer, group = 0, binding = 2, read_only)] skeleton: Storage<u32>,
    #[gpu(storage_buffer, group = 0, binding = 3, read_only)] effectors: Storage<u32>,
    #[gpu(storage_buffer, group = 0, binding = 4)] scratch: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 5)] palettes: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 6, read_only)] slots: Storage<u32>,
    #[gpu(storage_buffer, group = 0, binding = 7)] per_objects: Storage<u32, ReadWrite>,
) {
    let root_count = roots.len() / ROOT_META_WORDS;
    if id >= root_count {
        return;
    }
    let meta = id * ROOT_META_WORDS;
    let locals_offset = roots.load(meta + META_LOCALS_OFFSET);
    let skeleton_base = roots.load(meta + META_SKELETON_OFFSET);
    let base = roots.load(meta + META_MODELS_OFFSET);
    let effector_offset = roots.load(meta + META_EFFECTOR_OFFSET);
    let effector_count = roots.load(meta + META_EFFECTOR_COUNT);
    let joint_count = roots.load(meta + META_JOINT_COUNT);
    stage_locals(&locals, locals_offset, &scratch, base, joint_count);
    if roots.load(meta + META_BASE_ENABLED) != 0 {
        pull_base(
            &roots,
            meta,
            &scratch,
            base,
            &skeleton,
            skeleton_base,
            joint_count,
            &effectors,
            effector_offset,
            effector_count,
        );
    }
    apply_effectors(
        &scratch,
        base,
        &skeleton,
        skeleton_base,
        joint_count,
        &effectors,
        effector_offset,
        effector_count,
    );
    // The ragdoll blends after every effector (IK, limits, curves), exactly
    // where the CPU sample stage applies it over the solved local pose:
    // translation lerps toward the physical one, rotation slerps, the
    // animated scale stays (physics carries none), weight 0 is a no-op.
    if roots.load(meta + META_RAGDOLL_ENABLED) != 0 {
        // The blend records ride the side-data buffer right after this root's
        // palette slot list (binding 6), so the per-object patch keeps binding 7.
        // A crowd pack concatenates those lists, so the base is the list offset
        // plus the list length. A single-root upload keeps the offset at 0.
        let ragdoll_base =
            roots.load(meta + META_SLOT_LIST_OFFSET) + roots.load(meta + META_SLOT_COUNT);
        let mut joint = 0u32;
        while joint < joint_count {
            let at = ragdoll_base + joint * RAGDOLL_JOINT_WORDS;
            let weight = load_f32(&slots, at + RAGDOLL_WEIGHT);
            if weight > 0.0 {
                let keep = 1.0 - weight;
                let local_t = local_translation(&scratch, base, joint);
                let physical_t = load_v3(&slots, at + RAGDOLL_TRANSLATION);
                store_v3(
                    &scratch,
                    base + joint * SCRATCH_JOINT_WORDS + SCRATCH_TRANSLATION,
                    local_t.scale_v3(keep).add(physical_t.scale_v3(weight)),
                );
                let local_r = local_rotation(&scratch, base, joint);
                let physical_r = load_quat(&slots, at + RAGDOLL_ROTATION);
                set_local_rotation(
                    &scratch,
                    base,
                    joint,
                    local_r.quat_slerp(physical_r, weight),
                );
            }
            joint += 1;
        }
    }
    write_palette(
        &roots,
        meta,
        &scratch,
        base,
        &skeleton,
        skeleton_base,
        &palettes,
        &slots,
        joint_count,
    );
    // Node-bound tracks (#532): derive the node poses from the solved joints
    // and patch the attached objects' per-object records in place. A root
    // without node records does nothing.
    write_nodes(&roots, meta, &scratch, base, &per_objects);
}

/// Composes the skinned attached objects' node deltas into their skeletons'
/// palettes, after every solve.
///
/// [`cs_main`] writes each node's global pose and stores `node_global ·
/// correction` back into the attach record of a skinned target. The target
/// palette may be written by another root invocation of the same dispatch (or
/// by the host) in any order, so the delta cannot be applied there: this entry
/// runs as a second dispatch over the same root records and pre-multiplies
/// each delta into the target palette's joints, exactly the world-space
/// transform the per-object model applied after skinning before #563. The
/// normal matrix is recomputed from the patched skin matrix.
///
/// Bindings: `0` root records (read), `4` solver scratch (read-write: the node
/// globals and the attach records), `5` joint palettes (read-write).
#[gpu_entry(compute(threads(64)))]
// qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
pub fn cs_main_attach(
    id: u32,
    #[gpu(storage_buffer, group = 0, binding = 0, read_only)] roots: Storage<u32>,
    #[gpu(storage_buffer, group = 0, binding = 4)] scratch: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 5)] palettes: Storage<u32, ReadWrite>,
) {
    let root_count = roots.len() / ROOT_META_WORDS;
    if id >= root_count {
        return;
    }
    let meta = id * ROOT_META_WORDS;
    let node_offset = roots.load(meta + META_NODE_OFFSET);
    let node_count = roots.load(meta + META_NODE_COUNT);
    let base = roots.load(meta + META_MODELS_OFFSET);
    let mut index = 0u32;
    while index < node_count {
        let record = base + node_offset + index * NODE_WORDS;
        let attach_offset = scratch.load(record + NODE_ATTACH_OFFSET);
        let attach_count = scratch.load(record + NODE_ATTACH_COUNT);
        let mut attach = 0u32;
        while attach < attach_count {
            let source = base + attach_offset + attach * ATTACH_WORDS;
            let joints = scratch.load(source + ATTACH_JOINTS);
            if joints > 0 {
                let slot = scratch.load(source + ATTACH_PALETTE);
                let delta = load_m4(&scratch, source + ATTACH_LOCAL);
                let mut joint = 0u32;
                while joint < joints {
                    let at = slot * PALETTE_SLOT_WORDS + joint * PALETTE_JOINT_WORDS;
                    let patched = delta.mul(load_m4(&palettes, at + PALETTE_MATRIX));
                    store_m4(&palettes, at + PALETTE_MATRIX, patched);
                    store_m4(&palettes, at + PALETTE_NORMAL, patched.normal_matrix());
                    joint += 1;
                }
            }
            attach += 1;
        }
        index += 1;
    }
}

const _: () = {
    // The entry reads these as `Storage<u32>` words; a record wider than the
    // scratch stride would overlap the next joint.
    assert!(SCRATCH_MODEL + 16 <= SCRATCH_JOINT_WORDS);
    assert!(PALETTE_JOINT_WORDS * 128 == PALETTE_SLOT_WORDS);
};
