//! Word layout of the GPU sample pass, mirroring `ornis-animation`'s
//! `sample_gpu` tables.

/// Header words before the concatenated tables.
pub const LIB_HEADER_WORDS: u32 = 16;
/// Words per clip header.
pub const CLIP_WORDS: u32 = 4;
/// Words per joint track.
pub const TRACK_WORDS: u32 = 12;
/// Words per `Vec3` key.
pub const VEC3_KEY_WORDS: u32 = 12;
/// Words per quaternion key.
pub const QUAT_KEY_WORDS: u32 = 16;
/// Words per joint pose / rest record.
pub const JOINT_WORDS: u32 = 12;
/// Words per root playback record.
pub const ROOT_WORDS: u32 = 32;
/// Words per overlay layer.
pub const LAYER_WORDS: u32 = 8;
/// Words per tree node.
pub const NODE_WORDS: u32 = 16;
/// Words per tree child.
pub const CHILD_WORDS: u32 = 4;
/// Words per `anim_rotations` quaternion.
pub const ANIM_WORDS: u32 = 4;
/// Sentinel: no clip / no outgoing state.
pub const NONE: u32 = u32::MAX;
/// Linear interpolation.
pub const INTERP_LINEAR: u32 = 0;
/// Step interpolation.
pub const INTERP_STEP: u32 = 1;
/// Cubic interpolation.
pub const INTERP_CUBIC: u32 = 2;
/// Clip leaf.
pub const NODE_CLIP: u32 = 0;
/// 1-D blend.
pub const NODE_BLEND1D: u32 = 1;
/// 2-D blend.
pub const NODE_BLEND2D: u32 = 2;
/// Freeform blend.
pub const NODE_FREEFORM: u32 = 3;
/// Machine.
pub const NODE_MACHINE: u32 = 4;
/// Switch.
pub const NODE_SWITCH: u32 = 5;
/// Fade flag.
pub const FLAG_FADE: u32 = 1;
/// Inertia flag.
pub const FLAG_INERTIA: u32 = 2;
/// Layers flag.
pub const FLAG_LAYERS: u32 = 4;
/// Tree flag.
pub const FLAG_TREE: u32 = 8;
/// Last lane of a `vec4`.
pub const LAST_LANE: u32 = 3;
/// Keyframe span floor.
pub const NEAR_ZERO: f32 = 1e-6;

/// Library header: clip table base.
pub const H_CLIP: u32 = 0;
/// Library header: track table base.
pub const H_TRACK: u32 = 1;
/// Library header: vec3 key base.
pub const H_VEC3: u32 = 2;
/// Library header: quat key base.
pub const H_QUAT: u32 = 3;
/// Library header: rest table base.
pub const H_REST: u32 = 4;
/// Library header: layer table base.
pub const H_LAYER: u32 = 5;
/// Library header: mask table base.
pub const H_MASK: u32 = 6;
/// Library header: node table base.
pub const H_NODE: u32 = 7;
/// Library header: child table base.
pub const H_CHILD: u32 = 8;
/// Library header: inertia table base.
pub const H_INERTIA: u32 = 10;

/// Root: joint count.
pub const R_JOINTS: u32 = 0;
/// Root: rest offset in joints.
pub const R_REST: u32 = 1;
/// Root: clip index.
pub const R_CLIP: u32 = 2;
/// Root: time bits.
pub const R_TIME: u32 = 3;
/// Root: weight bits.
pub const R_WEIGHT: u32 = 4;
/// Root: flags.
pub const R_FLAGS: u32 = 5;
/// Root: fade clip.
pub const R_FADE_CLIP: u32 = 6;
/// Root: fade time.
pub const R_FADE_TIME: u32 = 7;
/// Root: fade weight.
pub const R_FADE_WEIGHT: u32 = 8;
/// Root: fade progress.
pub const R_FADE_PROGRESS: u32 = 9;
/// Root: inertia weight (`1 - progress`).
pub const R_INERTIA_WEIGHT: u32 = 10;
/// Root: inertia offset in joints.
pub const R_INERTIA: u32 = 11;
/// Root: layer offset.
pub const R_LAYER: u32 = 12;
/// Root: layer count.
pub const R_LAYER_COUNT: u32 = 13;
/// Root: node offset.
pub const R_NODE: u32 = 14;
/// Root: node count.
pub const R_NODE_COUNT: u32 = 15;
/// Root: locals output offset in joints.
pub const R_LOCALS: u32 = 16;
/// Root: anim output offset in joints.
pub const R_ANIM: u32 = 17;
/// Root: scratch offset in joints.
pub const R_SCRATCH: u32 = 18;

/// Track: joint.
pub const T_JOINT: u32 = 0;
/// Track: translation interpolation.
pub const T_INTERP_T: u32 = 1;
/// Track: rotation interpolation.
pub const T_INTERP_R: u32 = 2;
/// Track: scale interpolation.
pub const T_INTERP_S: u32 = 3;
/// Track: translation key offset.
pub const T_OFF_T: u32 = 4;
/// Track: translation key count.
pub const T_COUNT_T: u32 = 5;
/// Track: rotation key offset.
pub const T_OFF_R: u32 = 6;
/// Track: rotation key count.
pub const T_COUNT_R: u32 = 7;
/// Track: scale key offset.
pub const T_OFF_S: u32 = 8;
/// Track: scale key count.
pub const T_COUNT_S: u32 = 9;
/// Track: translation present.
pub const T_HAS_T: u32 = 10;
/// Track: rotation/scale present bits.
pub const T_HAS_RS: u32 = 11;

/// Joint: translation x.
pub const J_TX: u32 = 0;
/// Joint: rotation x.
pub const J_RX: u32 = 4;
/// Joint: scale x.
pub const J_SX: u32 = 8;

/// Key lane: X / quaternion X.
pub const K_X: u32 = 1;
/// Key lane: Y.
pub const K_Y: u32 = 2;
/// Key lane: Z.
pub const K_Z: u32 = 3;
/// Key lane: quaternion W.
pub const K_W: u32 = 4;
/// `Vec3` key: in-tangent X.
pub const V_IN_X: u32 = 4;
/// `Vec3` key: in-tangent Y.
pub const V_IN_Y: u32 = 5;
/// `Vec3` key: in-tangent Z.
pub const V_IN_Z: u32 = 6;
/// `Vec3` key: out-tangent X.
pub const V_OUT_X: u32 = 8;
/// `Vec3` key: out-tangent Y.
pub const V_OUT_Y: u32 = 9;
/// `Vec3` key: out-tangent Z.
pub const V_OUT_Z: u32 = 10;
/// Quaternion key: in-tangent X.
pub const Q_IN_X: u32 = 5;
/// Quaternion key: in-tangent Y.
pub const Q_IN_Y: u32 = 6;
/// Quaternion key: in-tangent Z.
pub const Q_IN_Z: u32 = 7;
/// Quaternion key: in-tangent W.
pub const Q_IN_W: u32 = 8;
/// Quaternion key: out-tangent X.
pub const Q_OUT_X: u32 = 9;
/// Quaternion key: out-tangent Y.
pub const Q_OUT_Y: u32 = 10;
/// Quaternion key: out-tangent Z.
pub const Q_OUT_Z: u32 = 11;
/// Quaternion key: out-tangent W.
pub const Q_OUT_W: u32 = 12;

/// Layer record: time bits.
pub const L_TIME: u32 = 1;
/// Layer record: weight bits.
pub const L_WEIGHT: u32 = 2;
/// Layer record: mask offset.
pub const L_MASK: u32 = 3;

/// Node record: first payload word (clip, child, or transition target).
pub const N_A: u32 = 1;
/// Node record: second payload word.
pub const N_B: u32 = 2;
/// Node record: child-table offset.
pub const N_CHILD: u32 = 3;
/// Node record: child count.
pub const N_CHILD_COUNT: u32 = 4;
/// Node record: time or fade bits.
pub const N_TIME: u32 = 5;
/// Node record: weight bits.
pub const N_WEIGHT: u32 = 6;
/// Child record: weight bits.
pub const C_WEIGHT: u32 = 1;
