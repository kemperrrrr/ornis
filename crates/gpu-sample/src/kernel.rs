// qual:allow(srp, file_length=730) reason: "one compute pass: clip sampling, fades, layers, inertia and the tree fold are one kernel"
//! The clip / layer / tree sample compute pass.
//!
//! One invocation per root. The pass samples the packed clips, applies
//! rest weights, crossfades, masked layers and inertialization, folds the
//! blend tree, then writes the pre-IK locals and `anim_rotations`.

use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::ReadWrite;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::clamp;
use ornis_gpu_shader::gpu_entry;

use crate::layout::{
    ANIM_WORDS, C_WEIGHT, CHILD_WORDS, CLIP_WORDS, FLAG_FADE, FLAG_INERTIA, FLAG_LAYERS, FLAG_TREE,
    H_CHILD, H_CLIP, H_INERTIA, H_LAYER, H_MASK, H_NODE, H_QUAT, H_REST, H_TRACK, H_VEC3,
    INTERP_CUBIC, INTERP_LINEAR, INTERP_STEP, J_RX, J_SX, J_TX, JOINT_WORDS, K_W, K_X, K_Y, K_Z,
    L_MASK, L_TIME, L_WEIGHT, LAST_LANE, LAYER_WORDS, LIB_HEADER_WORDS, N_A, N_B, N_CHILD,
    N_CHILD_COUNT, N_TIME, N_WEIGHT, NEAR_ZERO, NODE_BLEND1D, NODE_BLEND2D, NODE_CLIP,
    NODE_FREEFORM, NODE_MACHINE, NODE_SWITCH, NODE_WORDS, NONE, Q_IN_W, Q_IN_X, Q_IN_Y, Q_IN_Z,
    Q_OUT_W, Q_OUT_X, Q_OUT_Y, Q_OUT_Z, QUAT_KEY_WORDS, R_ANIM, R_CLIP, R_FADE_CLIP,
    R_FADE_PROGRESS, R_FADE_TIME, R_FADE_WEIGHT, R_FLAGS, R_INERTIA, R_INERTIA_WEIGHT, R_JOINTS,
    R_LAYER, R_LAYER_COUNT, R_LOCALS, R_NODE, R_NODE_COUNT, R_REST, R_SCRATCH, R_TIME, R_WEIGHT,
    ROOT_WORDS, T_COUNT_R, T_COUNT_S, T_COUNT_T, T_HAS_RS, T_HAS_T, T_INTERP_R, T_INTERP_S,
    T_INTERP_T, T_JOINT, T_OFF_R, T_OFF_S, T_OFF_T, TRACK_WORDS, V_IN_X, V_IN_Y, V_IN_Z, V_OUT_X,
    V_OUT_Y, V_OUT_Z, VEC3_KEY_WORDS,
};
use crate::math::{Quat, Trs, V3, sample_hermite_scalar};

/// Reads an `f32` word.
#[inline(always)]
fn sample_load_f32<const B: u32, A: ornis_gpu_shader::StorageAccess>(
    source: &Storage<u32, 0, B, A>,
    at: u32,
) -> f32 {
    f32::from_bits(source.load(at))
}

/// Writes an `f32` word.
#[inline(always)]
fn sample_store_f32<const B: u32>(dest: &Storage<u32, 0, B, ReadWrite>, at: u32, value: f32) {
    dest.store(at, value.to_bits());
}

/// Loads a joint pose from a 12-word record.
#[inline(always)]
fn sample_load_trs<const B: u32, A: ornis_gpu_shader::StorageAccess>(
    source: &Storage<u32, 0, B, A>,
    at: u32,
) -> Trs {
    Trs {
        t: V3::new(
            sample_load_f32(source, at + J_TX),
            sample_load_f32(source, at + J_TX + 1),
            sample_load_f32(source, at + J_TX + 2),
        ),
        r: Quat::from_xyzw(
            sample_load_f32(source, at + J_RX),
            sample_load_f32(source, at + J_RX + 1),
            sample_load_f32(source, at + J_RX + 2),
            sample_load_f32(source, at + J_RX + LAST_LANE),
        ),
        s: V3::new(
            sample_load_f32(source, at + J_SX),
            sample_load_f32(source, at + J_SX + 1),
            sample_load_f32(source, at + J_SX + 2),
        ),
    }
}

/// Stores a joint pose as a 12-word record.
#[inline(always)]
fn sample_store_trs<const B: u32>(dest: &Storage<u32, 0, B, ReadWrite>, at: u32, pose: Trs) {
    sample_store_f32(dest, at + J_TX, pose.t.x);
    sample_store_f32(dest, at + J_TX + 1, pose.t.y);
    sample_store_f32(dest, at + J_TX + 2, pose.t.z);
    sample_store_f32(dest, at + J_TX + LAST_LANE, 0.0);
    sample_store_f32(dest, at + J_RX, pose.r.x);
    sample_store_f32(dest, at + J_RX + 1, pose.r.y);
    sample_store_f32(dest, at + J_RX + 2, pose.r.z);
    sample_store_f32(dest, at + J_RX + LAST_LANE, pose.r.w);
    sample_store_f32(dest, at + J_SX, pose.s.x);
    sample_store_f32(dest, at + J_SX + 1, pose.s.y);
    sample_store_f32(dest, at + J_SX + 2, pose.s.z);
    sample_store_f32(dest, at + J_SX + LAST_LANE, 0.0);
}

/// Scratch word of joint `joint` in pose slot `slot`.
#[inline(always)]
fn scratch_at(base_joints: u32, slot: u32, joint: u32, joints: u32) -> u32 {
    (base_joints + slot * joints + joint) * JOINT_WORDS
}

/// Segment of a key track at `time`: `(before, after, alpha)`.
#[inline(always)]
fn segment_from_times(
    count: u32,
    time: f32,
    before_time: f32,
    after_time: f32,
    upper: u32,
) -> (u32, u32, f32) {
    if count == 0 || count == 1 {
        return (0, 0, 0.0);
    }
    if upper == 0 {
        return (0, 0, 0.0);
    }
    if upper >= count {
        let mut last = count;
        last -= 1;
        return (last, last, 0.0);
    }
    let span = after_time - before_time;
    let alpha = if span > NEAR_ZERO {
        let raw = (time - before_time) / span;
        clamp(raw, 0.0, 1.0)
    } else {
        0.0
    };
    let mut before = upper;
    before -= 1;
    (before, upper, alpha)
}

/// First key whose time is greater than `time`, for a `Vec3` track.
#[inline(always)]
fn vec3_upper<const B: u32, A: ornis_gpu_shader::StorageAccess>(
    lib: &Storage<u32, 0, B, A>,
    key_base: u32,
    offset: u32,
    count: u32,
    time: f32,
) -> u32 {
    let mut upper = 0;
    while upper < count
        && sample_load_f32(lib, key_base + (offset + upper) * VEC3_KEY_WORDS) <= time
    {
        upper += 1;
    }
    upper
}

/// First key whose time is greater than `time`, for a quaternion track.
#[inline(always)]
fn quat_upper<const B: u32, A: ornis_gpu_shader::StorageAccess>(
    lib: &Storage<u32, 0, B, A>,
    key_base: u32,
    offset: u32,
    count: u32,
    time: f32,
) -> u32 {
    let mut upper = 0;
    while upper < count
        && sample_load_f32(lib, key_base + (offset + upper) * QUAT_KEY_WORDS) <= time
    {
        upper += 1;
    }
    upper
}

/// Samples a packed `Vec3` channel.
#[inline(always)]
fn sample_vec3_keys<const B: u32, A: ornis_gpu_shader::StorageAccess>(
    lib: &Storage<u32, 0, B, A>,
    key_base: u32,
    offset: u32,
    count: u32,
    interp: u32,
    time: f32,
) -> V3 {
    let upper = vec3_upper(lib, key_base, offset, count, time);
    // qual:allow(dry, fragment) reason: "vec3 and quaternion key walks share the segment setup; the shader subset has no shared iterator"
    let before_time = if count == 0 {
        0.0
    } else {
        let mut before_index = upper.saturating_sub(1);
        let mut last = count;
        last -= 1;
        if before_index > last {
            before_index = last;
        }
        sample_load_f32(lib, key_base + (offset + before_index) * VEC3_KEY_WORDS)
    };
    let after_time = if count == 0 {
        0.0
    } else {
        let mut last = count;
        last -= 1;
        let mut clamped = upper;
        if clamped > last {
            clamped = last;
        }
        sample_load_f32(lib, key_base + (offset + clamped) * VEC3_KEY_WORDS)
    };
    let (before, after, alpha) = segment_from_times(count, time, before_time, after_time, upper);
    let a = V3::new(
        sample_load_f32(lib, key_base + (offset + before) * VEC3_KEY_WORDS + K_X),
        sample_load_f32(lib, key_base + (offset + before) * VEC3_KEY_WORDS + K_Y),
        sample_load_f32(lib, key_base + (offset + before) * VEC3_KEY_WORDS + K_Z),
    );
    if before == after || interp == INTERP_STEP {
        return a;
    }
    let b = V3::new(
        sample_load_f32(lib, key_base + (offset + after) * VEC3_KEY_WORDS + K_X),
        sample_load_f32(lib, key_base + (offset + after) * VEC3_KEY_WORDS + K_Y),
        sample_load_f32(lib, key_base + (offset + after) * VEC3_KEY_WORDS + K_Z),
    );
    if interp == INTERP_CUBIC {
        let dt = sample_load_f32(lib, key_base + (offset + after) * VEC3_KEY_WORDS)
            - sample_load_f32(lib, key_base + (offset + before) * VEC3_KEY_WORDS);
        if dt <= NEAR_ZERO {
            return a;
        }
        return V3::new(
            sample_hermite_scalar(
                a.x,
                sample_load_f32(lib, key_base + (offset + before) * VEC3_KEY_WORDS + V_OUT_X),
                b.x,
                sample_load_f32(lib, key_base + (offset + after) * VEC3_KEY_WORDS + V_IN_X),
                dt,
                alpha,
            ),
            sample_hermite_scalar(
                a.y,
                sample_load_f32(lib, key_base + (offset + before) * VEC3_KEY_WORDS + V_OUT_Y),
                b.y,
                sample_load_f32(lib, key_base + (offset + after) * VEC3_KEY_WORDS + V_IN_Y),
                dt,
                alpha,
            ),
            sample_hermite_scalar(
                a.z,
                sample_load_f32(lib, key_base + (offset + before) * VEC3_KEY_WORDS + V_OUT_Z),
                b.z,
                sample_load_f32(lib, key_base + (offset + after) * VEC3_KEY_WORDS + V_IN_Z),
                dt,
                alpha,
            ),
        );
    }
    if interp == INTERP_LINEAR {
        return a.lerp(b, alpha);
    }
    a.lerp(b, alpha)
}

/// Samples a packed quaternion channel.
#[inline(always)]
// qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
fn sample_quat_keys<const B: u32, A: ornis_gpu_shader::StorageAccess>(
    lib: &Storage<u32, 0, B, A>,
    key_base: u32,
    offset: u32,
    count: u32,
    interp: u32,
    time: f32,
) -> Quat {
    let upper = quat_upper(lib, key_base, offset, count, time);
    // qual:allow(dry, fragment) reason: "vec3 and quaternion key walks share the segment setup; the shader subset has no shared iterator"
    let before_time = if count == 0 {
        0.0
    } else {
        let mut before_index = upper.saturating_sub(1);
        let mut last = count;
        last -= 1;
        if before_index > last {
            before_index = last;
        }
        sample_load_f32(lib, key_base + (offset + before_index) * QUAT_KEY_WORDS)
    };
    let after_time = if count == 0 {
        0.0
    } else {
        let mut last = count;
        last -= 1;
        let mut clamped = upper;
        if clamped > last {
            clamped = last;
        }
        sample_load_f32(lib, key_base + (offset + clamped) * QUAT_KEY_WORDS)
    };
    let (before, after, alpha) = segment_from_times(count, time, before_time, after_time, upper);
    let a = Quat::from_xyzw(
        sample_load_f32(lib, key_base + (offset + before) * QUAT_KEY_WORDS + K_X),
        sample_load_f32(lib, key_base + (offset + before) * QUAT_KEY_WORDS + K_Y),
        sample_load_f32(lib, key_base + (offset + before) * QUAT_KEY_WORDS + K_Z),
        sample_load_f32(lib, key_base + (offset + before) * QUAT_KEY_WORDS + K_W),
    );
    if before == after || interp == INTERP_STEP {
        return a;
    }
    let b = Quat::from_xyzw(
        sample_load_f32(lib, key_base + (offset + after) * QUAT_KEY_WORDS + K_X),
        sample_load_f32(lib, key_base + (offset + after) * QUAT_KEY_WORDS + K_Y),
        sample_load_f32(lib, key_base + (offset + after) * QUAT_KEY_WORDS + K_Z),
        sample_load_f32(lib, key_base + (offset + after) * QUAT_KEY_WORDS + K_W),
    );
    if interp == INTERP_CUBIC {
        let dt = sample_load_f32(lib, key_base + (offset + after) * QUAT_KEY_WORDS)
            - sample_load_f32(lib, key_base + (offset + before) * QUAT_KEY_WORDS);
        if dt <= NEAR_ZERO {
            return a;
        }
        let m0 = Quat::from_xyzw(
            sample_load_f32(lib, key_base + (offset + before) * QUAT_KEY_WORDS + Q_OUT_X),
            sample_load_f32(lib, key_base + (offset + before) * QUAT_KEY_WORDS + Q_OUT_Y),
            sample_load_f32(lib, key_base + (offset + before) * QUAT_KEY_WORDS + Q_OUT_Z),
            sample_load_f32(lib, key_base + (offset + before) * QUAT_KEY_WORDS + Q_OUT_W),
        );
        let m1 = Quat::from_xyzw(
            sample_load_f32(lib, key_base + (offset + after) * QUAT_KEY_WORDS + Q_IN_X),
            sample_load_f32(lib, key_base + (offset + after) * QUAT_KEY_WORDS + Q_IN_Y),
            sample_load_f32(lib, key_base + (offset + after) * QUAT_KEY_WORDS + Q_IN_Z),
            sample_load_f32(lib, key_base + (offset + after) * QUAT_KEY_WORDS + Q_IN_W),
        );
        return a.quat_hermite(m0, b, m1, dt, alpha);
    }
    if interp == INTERP_LINEAR {
        return a.quat_slerp(b, alpha);
    }
    a.quat_slerp(b, alpha)
}

/// Samples one clip into scratch slot `slot`, then applies rest weight.
#[inline(always)]
#[allow(clippy::too_many_arguments)]
// qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
fn sample_clip_pose<const L: u32, A: ornis_gpu_shader::StorageAccess>(
    lib: &Storage<u32, 0, L, A>,
    scratch: &Storage<u32, 0, 2, ReadWrite>,
    clip: u32,
    time: f32,
    weight: f32,
    rest_offset: u32,
    scratch_base: u32,
    slot: u32,
    joints: u32,
) {
    let clip_base = lib.load(H_CLIP);
    let track_base = lib.load(H_TRACK);
    let vec3_base = lib.load(H_VEC3);
    let quat_base = lib.load(H_QUAT);
    let rest_base = lib.load(H_REST);
    let header = clip_base + clip * CLIP_WORDS;
    let track_count = lib.load(header + 1);
    let track_offset = lib.load(header + 2);
    let mut joint = 0;
    while joint < joints {
        let rest = sample_load_trs(lib, rest_base + (rest_offset + joint) * JOINT_WORDS);
        sample_store_trs(scratch, scratch_at(scratch_base, slot, joint, joints), rest);
        joint += 1;
    }
    let mut painted_joint = 0;
    while painted_joint < joints {
        let mut track = 0;
        let mut found = false;
        while track < track_count {
            let record = track_base + (track_offset + track) * TRACK_WORDS;
            if lib.load(record + T_JOINT) == painted_joint {
                found = true;
                let rest =
                    sample_load_trs(lib, rest_base + (rest_offset + painted_joint) * JOINT_WORDS);
                let mut pose = rest;
                if lib.load(record + T_HAS_T) != 0 {
                    pose.t = sample_vec3_keys(
                        lib,
                        vec3_base,
                        lib.load(record + T_OFF_T),
                        lib.load(record + T_COUNT_T),
                        lib.load(record + T_INTERP_T),
                        time,
                    );
                }
                let has_rs = lib.load(record + T_HAS_RS);
                if has_rs & 1 != 0 {
                    pose.r = sample_quat_keys(
                        lib,
                        quat_base,
                        lib.load(record + T_OFF_R),
                        lib.load(record + T_COUNT_R),
                        lib.load(record + T_INTERP_R),
                        time,
                    );
                }
                if has_rs & 2 != 0 {
                    pose.s = sample_vec3_keys(
                        lib,
                        vec3_base,
                        lib.load(record + T_OFF_S),
                        lib.load(record + T_COUNT_S),
                        lib.load(record + T_INTERP_S),
                        time,
                    );
                }
                sample_store_trs(
                    scratch,
                    scratch_at(scratch_base, slot, painted_joint, joints),
                    rest.lerp(pose, weight),
                );
                break;
            }
            track += 1;
        }
        let _ = found;
        painted_joint += 1;
    }
}

/// Mixes scratch slot `from` toward slot `to` into slot `from`.
#[inline(always)]
fn mix_slots(
    scratch: &Storage<u32, 0, 2, ReadWrite>,
    scratch_base: u32,
    from: u32,
    to: u32,
    progress: f32,
    joints: u32,
) {
    let mut joint = 0;
    while joint < joints {
        let a = sample_load_trs(scratch, scratch_at(scratch_base, from, joint, joints));
        let b = sample_load_trs(scratch, scratch_at(scratch_base, to, joint, joints));
        sample_store_trs(
            scratch,
            scratch_at(scratch_base, from, joint, joints),
            a.lerp(b, progress),
        );
        joint += 1;
    }
}

/// Copies scratch slot `from` into slot `to`.
#[inline(always)]
fn copy_slot(
    scratch: &Storage<u32, 0, 2, ReadWrite>,
    scratch_base: u32,
    from: u32,
    to: u32,
    joints: u32,
) {
    let mut joint = 0;
    while joint < joints {
        let pose = sample_load_trs(scratch, scratch_at(scratch_base, from, joint, joints));
        sample_store_trs(scratch, scratch_at(scratch_base, to, joint, joints), pose);
        joint += 1;
    }
}

/// Overlay layers bottom-up onto slot 0.
#[inline(always)]
// qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
fn sample_overlay_layers<
    const L: u32,
    const R: u32,
    A: ornis_gpu_shader::StorageAccess,
    B: ornis_gpu_shader::StorageAccess,
>(
    lib: &Storage<u32, 0, L, A>,
    scratch: &Storage<u32, 0, 2, ReadWrite>,
    roots: &Storage<u32, 0, R, B>,
    meta: u32,
    scratch_base: u32,
    joints: u32,
) {
    let flags = roots.load(meta + R_FLAGS);
    if flags & FLAG_LAYERS == 0 {
        return;
    }
    let layer_base = lib.load(H_LAYER);
    let mask_base = lib.load(H_MASK);
    let rest_offset = roots.load(meta + R_REST);
    let layer_offset = roots.load(meta + R_LAYER);
    let layer_count = roots.load(meta + R_LAYER_COUNT);
    let mut layer = 0;
    while layer < layer_count {
        let record = layer_base + (layer_offset + layer) * LAYER_WORDS;
        let clip = lib.load(record);
        let time = sample_load_f32(lib, record + L_TIME);
        let weight = sample_load_f32(lib, record + L_WEIGHT);
        let mask_offset = lib.load(record + L_MASK);
        sample_clip_pose(
            lib,
            scratch,
            clip,
            time,
            1.0,
            rest_offset,
            scratch_base,
            1,
            joints,
        );
        let mut joint = 0;
        while joint < joints {
            let mask = sample_load_f32(lib, mask_base + mask_offset + joint);
            let amount = weight * mask;
            if amount > 0.0 {
                let base = sample_load_trs(scratch, scratch_at(scratch_base, 0, joint, joints));
                let over = sample_load_trs(scratch, scratch_at(scratch_base, 1, joint, joints));
                sample_store_trs(
                    scratch,
                    scratch_at(scratch_base, 0, joint, joints),
                    base.lerp(over, amount),
                );
            }
            joint += 1;
        }
        layer += 1;
    }
}

/// Applies decaying inertia offsets over slot 0.
#[inline(always)]
// qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
fn sample_apply_inertia<
    const L: u32,
    const R: u32,
    A: ornis_gpu_shader::StorageAccess,
    B: ornis_gpu_shader::StorageAccess,
>(
    lib: &Storage<u32, 0, L, A>,
    scratch: &Storage<u32, 0, 2, ReadWrite>,
    roots: &Storage<u32, 0, R, B>,
    meta: u32,
    scratch_base: u32,
    joints: u32,
) {
    if roots.load(meta + R_FLAGS) & FLAG_INERTIA == 0 {
        return;
    }
    let weight = sample_load_f32(roots, meta + R_INERTIA_WEIGHT);
    let inertia_base = lib.load(H_INERTIA);
    let offset = roots.load(meta + R_INERTIA);
    let mut joint = 0;
    while joint < joints {
        let mut pose = sample_load_trs(scratch, scratch_at(scratch_base, 0, joint, joints));
        let delta = sample_load_trs(lib, inertia_base + (offset + joint) * JOINT_WORDS);
        pose.t = V3::new(
            pose.t.x + delta.t.x * weight,
            pose.t.y + delta.t.y * weight,
            pose.t.z + delta.t.z * weight,
        );
        pose.s = V3::new(
            pose.s.x + delta.s.x * weight,
            pose.s.y + delta.s.y * weight,
            pose.s.z + delta.s.z * weight,
        );
        let identity = Quat::from_xyzw(0.0, 0.0, 0.0, 1.0);
        pose.r = identity.quat_slerp(delta.r, weight).mul(pose.r);
        sample_store_trs(scratch, scratch_at(scratch_base, 0, joint, joints), pose);
        joint += 1;
    }
}

/// Tree node poses live in scratch slots `2 + node`.
#[inline(always)]
// qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
fn sample_eval_tree<
    const L: u32,
    const R: u32,
    A: ornis_gpu_shader::StorageAccess,
    B: ornis_gpu_shader::StorageAccess,
>(
    lib: &Storage<u32, 0, L, A>,
    scratch: &Storage<u32, 0, 2, ReadWrite>,
    roots: &Storage<u32, 0, R, B>,
    meta: u32,
    scratch_base: u32,
    joints: u32,
) {
    let node_base = lib.load(H_NODE);
    let child_base = lib.load(H_CHILD);
    let rest_offset = roots.load(meta + R_REST);
    let node_offset = roots.load(meta + R_NODE);
    let node_count = roots.load(meta + R_NODE_COUNT);
    let mut node = 0;
    while node < node_count {
        let record = node_base + (node_offset + node) * NODE_WORDS;
        let kind = lib.load(record);
        let slot = 2 + node;
        if kind == NODE_CLIP {
            sample_clip_pose(
                lib,
                scratch,
                lib.load(record + N_A),
                sample_load_f32(lib, record + N_TIME),
                sample_load_f32(lib, record + N_WEIGHT),
                rest_offset,
                scratch_base,
                slot,
                joints,
            );
        } else if kind == NODE_BLEND1D || kind == NODE_BLEND2D || kind == NODE_FREEFORM {
            let rest_base = lib.load(H_REST);
            let mut joint = 0;
            while joint < joints {
                let rest = sample_load_trs(lib, rest_base + (rest_offset + joint) * JOINT_WORDS);
                sample_store_trs(scratch, scratch_at(scratch_base, slot, joint, joints), rest);
                joint += 1;
            }
            let child_offset = lib.load(record + N_CHILD);
            let child_count = lib.load(record + N_CHILD_COUNT);
            let mut total = 0.0;
            let mut child = 0;
            while child < child_count {
                let packed = child_base + (child_offset + child) * CHILD_WORDS;
                let child_node = lib.load(packed);
                let weight = sample_load_f32(lib, packed + C_WEIGHT);
                if weight > 0.0 {
                    let next = total + weight;
                    let share = weight / next;
                    total = next;
                    mix_slots(scratch, scratch_base, slot, 2 + child_node, share, joints);
                }
                child += 1;
            }
        } else if kind == NODE_MACHINE || kind == NODE_SWITCH {
            let to = lib.load(record + N_A);
            let from = lib.load(record + N_B);
            copy_slot(scratch, scratch_base, 2 + to, slot, joints);
            if from != NONE {
                copy_slot(scratch, scratch_base, 2 + from, 1, joints);
                mix_slots(
                    scratch,
                    scratch_base,
                    1,
                    slot,
                    sample_load_f32(lib, record + N_TIME),
                    joints,
                );
                copy_slot(scratch, scratch_base, 1, slot, joints);
            }
        }
        node += 1;
    }
    if node_count > 0 {
        let mut last_node = node_count;
        last_node -= 1;
        copy_slot(scratch, scratch_base, 2 + last_node, 0, joints);
    }
}

/// GPU clip / layer / tree sample for one root record.
#[gpu_entry(compute(threads(64)))]
#[allow(clippy::too_many_arguments)]
// qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
pub fn cs_main(
    id: u32,
    #[gpu(storage_buffer, group = 0, binding = 0, read_only)] roots: Storage<u32>,
    #[gpu(storage_buffer, group = 0, binding = 1, read_only)] library: Storage<u32>,
    #[gpu(storage_buffer, group = 0, binding = 2)] scratch: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 3)] locals: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 4)] anim: Storage<u32, ReadWrite>,
) {
    let root_count = roots.len() / ROOT_WORDS;
    if id >= root_count {
        return;
    }
    let meta = id * ROOT_WORDS;
    let joints = roots.load(meta + R_JOINTS);
    if joints == 0 || H_INERTIA >= LIB_HEADER_WORDS {
        return;
    }
    let rest_offset = roots.load(meta + R_REST);
    let scratch_base = roots.load(meta + R_SCRATCH);
    let flags = roots.load(meta + R_FLAGS);
    if flags & FLAG_TREE != 0 {
        sample_eval_tree(&library, &scratch, &roots, meta, scratch_base, joints);
    } else {
        sample_clip_pose(
            &library,
            &scratch,
            roots.load(meta + R_CLIP),
            sample_load_f32(&roots, meta + R_TIME),
            sample_load_f32(&roots, meta + R_WEIGHT),
            rest_offset,
            scratch_base,
            0,
            joints,
        );
        if flags & FLAG_FADE != 0 {
            sample_clip_pose(
                &library,
                &scratch,
                roots.load(meta + R_FADE_CLIP),
                sample_load_f32(&roots, meta + R_FADE_TIME),
                sample_load_f32(&roots, meta + R_FADE_WEIGHT),
                rest_offset,
                scratch_base,
                1,
                joints,
            );
            mix_slots(
                &scratch,
                scratch_base,
                1,
                0,
                sample_load_f32(&roots, meta + R_FADE_PROGRESS),
                joints,
            );
            copy_slot(&scratch, scratch_base, 1, 0, joints);
        }
        sample_apply_inertia(&library, &scratch, &roots, meta, scratch_base, joints);
    }
    sample_overlay_layers(&library, &scratch, &roots, meta, scratch_base, joints);
    let locals_offset = roots.load(meta + R_LOCALS);
    let anim_offset = roots.load(meta + R_ANIM);
    let mut joint = 0;
    while joint < joints {
        let pose = sample_load_trs(&scratch, scratch_at(scratch_base, 0, joint, joints));
        sample_store_trs(&locals, (locals_offset + joint) * JOINT_WORDS, pose);
        let anim_at = (anim_offset + joint) * ANIM_WORDS;
        sample_store_f32(&anim, anim_at, pose.r.x);
        sample_store_f32(&anim, anim_at + 1, pose.r.y);
        sample_store_f32(&anim, anim_at + 2, pose.r.z);
        sample_store_f32(&anim, anim_at + LAST_LANE, pose.r.w);
        joint += 1;
    }
}
