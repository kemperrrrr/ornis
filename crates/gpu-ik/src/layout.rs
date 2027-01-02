//! Word layout of the IK compute pass, mirrored from the host contract.
//!
//! `ornis-animation` owns the Rust records (`IkRootMeta`, `IkJointLocal`,
//! `IkEffectorGpu`, `IkSkeletonJointGpu`, `IkBasePullGpu`) and their
//! `bool`-free packing; this module is the shader's copy of the same
//! numbers. The constants shared with the host render contract (record
//! widths, field offsets, the history source block) are asserted against
//! `ornis-render`'s copies by its parity test, so a layout change breaks a
//! test instead of silently reading the wrong words; the rest are internal
//! to the kernel.
//!
//! Bindings are word-addressed `Storage<u32>`: a kernel sees words, and
//! the host stages `#[repr(C)]` records. Matrices are column-major, the
//! order WGSL `mat4x4` uses and the palette already stores.

// ── Bindings of the entry ─────────────────────────────────────────────

/// Binding 0: per-root dispatch records ([`ROOT_META_WORDS`] words each).
pub const ROOTS: u32 = 0;
/// Binding 1: pre-IK local pose records ([`JOINT_LOCAL_WORDS`] words each).
pub const LOCALS: u32 = 1;
/// Binding 2: static skeleton records ([`SKELETON_JOINT_WORDS`] each).
pub const SKELETON: u32 = 2;
/// Binding 3: packed effector records ([`EFFECTOR_WORDS`] each).
pub const EFFECTORS: u32 = 3;
/// Binding 4: solver scratch (read-write).
pub const SCRATCH: u32 = 4;
/// Binding 5: joint palette storage (read-write).
pub const PALETTES: u32 = 5;
/// Binding 6: side data (read-only): the palette slot list of the root's
/// meshes, then the ragdoll blend records (`RAGDOLL_JOINT_WORDS` each) at
/// `slot_list_offset + slot_count`.
pub const SLOTS: u32 = 6;
/// Binding 7: per-object records (read-write): the node stage patches the
/// model/normal matrices of objects attached to solved nodes in place.
pub const PER_OBJECTS: u32 = 7;
/// Binding 0 of the history entries: the history source block
/// ([`HISTORY_SOURCE_WORDS`] header words plus one mapping word per slot):
/// slot count, order flag, publication generation, then the mapping.
/// Shares the number with [`ROOTS`]; the history entries bind a different
/// buffer there.
// qual:api reason: the binding numbers are the GPU contract shared with the render host
pub const HISTORY_SOURCE: u32 = 0;
/// Binding 4 of the history entries: one model matrix per per-object slot,
/// the previous frame's models. Shares the number with [`SCRATCH`].
// qual:api reason: the binding numbers are the GPU contract shared with the render host
pub const HISTORY_MODELS: u32 = 4;
/// Word of the slot count in the history source buffer.
pub const HISTORY_SOURCE_COUNT: u32 = 0;
/// Word of the order flag in the history source buffer: `0` means the dense
/// slot order did not change since the history was published, so history
/// slot `i` belongs to the entity at slot `i` and the mapping is not read;
/// any other value makes the previous-model copy read the mapping below.
pub const HISTORY_SOURCE_ORDER_KEPT: u32 = 1;
/// Word of the publication generation the mapping was computed against.
/// Diagnostic only: the kernel keys the mapping path off the order flag and
/// never reads this word; the host decides alignment with its own generation
/// counter and writes the word for readback and tests.
pub const HISTORY_SOURCE_GENERATION: u32 = 2;
/// First word of the slot mapping: word `HISTORY_SOURCE_MAPPING + i` holds
/// the dense index slot `i`'s entity occupied when the history was
/// published, or [`HISTORY_SLOT_NONE`].
pub const HISTORY_SOURCE_MAPPING: u32 = 3;
/// Header words of the history source block; the mapping follows.
pub const HISTORY_SOURCE_WORDS: u32 = HISTORY_SOURCE_MAPPING;
/// Mapping sentinel: the entity at this slot has no published history.
pub const HISTORY_SLOT_NONE: u32 = u32::MAX;

// ── Per-root record (mirrors `IkRootMeta`) ───────────────────────────

/// Words per root record.
pub const ROOT_META_WORDS: u32 = 32;
/// Word of the root matrix's first column.
pub const META_ROOT: u32 = 0;
/// Word of the local-pose block offset.
pub const META_LOCALS_OFFSET: u32 = 16;
/// Word of the skeleton block offset.
pub const META_SKELETON_OFFSET: u32 = 17;
/// Word of the scratch block offset.
pub const META_MODELS_OFFSET: u32 = 18;
/// Word of the effector block offset.
pub const META_EFFECTOR_OFFSET: u32 = 19;
/// Word of the effector count.
pub const META_EFFECTOR_COUNT: u32 = 20;
/// Word of the joint count.
pub const META_JOINT_COUNT: u32 = 21;
/// Word of the palette slot list base (the first slot the root writes).
pub const META_PALETTE_SLOT: u32 = 22;
/// Word of the base-pull joint.
pub const META_BASE_JOINT: u32 = 23;
/// Word of the base-pull enabled flag.
pub const META_BASE_ENABLED: u32 = 24;
/// Word of the base-pull weight.
pub const META_BASE_WEIGHT: u32 = 25;
/// Word of the palette slot list offset (inside the root buffer).
pub const META_SLOT_LIST_OFFSET: u32 = 26;
/// Word of the palette slot count.
pub const META_SLOT_COUNT: u32 = 27;
/// Word of the ragdoll blend flag (`0`/`1`).
pub const META_RAGDOLL_ENABLED: u32 = 28;
/// Word of the node-record offset (relative to the scratch base).
pub const META_NODE_OFFSET: u32 = 29;
/// Word of the node-record count.
pub const META_NODE_COUNT: u32 = 30;
/// Word of the attachment-record count (records start at
/// `node_offset + node_count · IK_NODE_WORDS`).
pub const META_ATTACH_COUNT: u32 = 31;

// ── Local pose record (mirrors `IkJointLocal`) ───────────────────────

/// Words per local-pose record: three padded `vec4`s in the order
/// translation (`xyz`), rotation (`xyzw`), scale (`xyz`).
pub const JOINT_LOCAL_WORDS: u32 = 12;

// ── Skeleton record (mirrors `IkSkeletonJointGpu`) ───────────────────

/// Words per skeleton joint record.
pub const SKELETON_JOINT_WORDS: u32 = 20;
/// Word of the parent index (`u32::MAX` = root).
pub const SKELETON_PARENT: u32 = 0;
/// Word of the bind inverse's first column.
pub const SKELETON_INVERSE_BIND: u32 = 4;

// ── Effector record (mirrors `IkEffectorGpu`) ────────────────────────

/// Words per effector record.
pub const EFFECTOR_WORDS: u32 = 16;
/// Word of the solver kind.
pub const EFFECTOR_KIND: u32 = 0;
/// Word of the first chain joint.
pub const EFFECTOR_JOINTS: u32 = 1;
/// Word of the target `vec4`.
pub const EFFECTOR_TARGET: u32 = 4;
/// Word of the look-at aim `vec4`.
pub const EFFECTOR_AIM: u32 = 8;
/// Word of the blend weight.
pub const EFFECTOR_WEIGHT: u32 = 12;
/// Solver kind: two-bone chain.
pub const KIND_TWO_BONE: u32 = 0;
/// Solver kind: single-joint look-at.
pub const KIND_LOOK_AT: u32 = 1;
/// Solver kind: tail CCD.
pub const KIND_CCD: u32 = 2;
/// Solver kind: two-bone with an explicit bend plane (the `aim` lane
/// carries the pole point).
pub const KIND_POLE_TWO_BONE: u32 = 3;
/// Solver kind: hinge limit (the `aim` lane is the axis, the target holds
/// the min/max angle).
pub const KIND_HINGE: u32 = 4;
/// Solver kind: cone limit (the `aim` lane is the axis, the target holds
/// the half angle).
pub const KIND_CONE: u32 = 5;
/// Solver kind: swing-twist limit (the `aim` lane is the twist axis, the
pub const KIND_SWING_TWIST: u32 = 6;
/// Solver kind: spine/tail curve (the `aim` lane is the axis with the LUT
/// flag in `w`, the target holds the angle, the LUT offset and the table
/// dimensions).
pub const KIND_CURVE: u32 = 8;
/// Solver kind: three-bone analytic chain (the target's `w` lane carries the
/// tip joint, the aim lane the second-to-first bend ratio).
pub const KIND_THREE_BONE: u32 = 7;
/// Joint sentinel: no joint.
pub const JOINT_NONE: u32 = u32::MAX;

// ── Solver scratch, per joint ────────────────────────────────────────

/// Working translation (4 words).
pub const SCRATCH_TRANSLATION: u32 = 0;
/// Working rotation (4 words).
pub const SCRATCH_ROTATION: u32 = 4;
/// Working scale (4 words).
pub const SCRATCH_SCALE: u32 = 8;
/// IK FK model position (3 words + pad).
pub const SCRATCH_FK_POSITION: u32 = 12;
/// IK FK model rotation (4 words).
pub const SCRATCH_FK_ROTATION: u32 = 16;
/// Model matrix (16 words), written after the IK stage.
pub const SCRATCH_MODEL: u32 = 20;
/// Words per joint of scratch.
pub const SCRATCH_JOINT_WORDS: u32 = 36;

/// Aim word (per root, after its joints): model rotation of the base's parent.
pub const SCRATCH_AIM_PARENT_ROOT: u32 = 0;
/// Aim word: model rotation of the hinge's parent.
pub const SCRATCH_AIM_PARENT_MID: u32 = 4;
/// Aim word: solved base delta.
pub const SCRATCH_AIM_DELTA_ROOT: u32 = 8;
/// Aim word: solved hinge delta.
pub const SCRATCH_AIM_DELTA_MID: u32 = 12;

// ── Ragdoll blend record (mirrors `IkRagdollJoint`) ──────────────────

/// Words per ragdoll blend record.
pub const RAGDOLL_JOINT_WORDS: u32 = 12;
/// Word of the physical local translation (`xyz`, `w` padding).
pub const RAGDOLL_TRANSLATION: u32 = 0;
/// Word of the physical local rotation (`xyzw`).
pub const RAGDOLL_ROTATION: u32 = 4;
/// Word of the live blend weight (lane 0, rest padding).
pub const RAGDOLL_WEIGHT: u32 = 8;

// ── Node and attachment records (mirrors `IkNodeGpu` / `IkAttachGpu`) ──

/// Words per node record.
pub const NODE_WORDS: u32 = 36;
/// Word of the solved joint index.
pub const NODE_JOINT: u32 = 0;
/// Word of the translation-present flag.
pub const NODE_TRANSLATION: u32 = 1;
/// Word of the rotation-present flag.
pub const NODE_ROTATION: u32 = 2;
/// Word of the scale-present flag.
pub const NODE_SCALE: u32 = 3;
/// Word of the first attachment record's offset.
pub const NODE_ATTACH_OFFSET: u32 = 4;
/// Word of the attachment record count.
pub const NODE_ATTACH_COUNT: u32 = 5;
/// Word of the parent node record index (`JOINT_NONE` at a hierarchy root).
pub const NODE_PARENT: u32 = 6;
/// Word of the fallback translation `vec4`.
pub const NODE_FALLBACK_TRANSLATION: u32 = 8;
/// Word of the fallback rotation `vec4`.
pub const NODE_FALLBACK_ROTATION: u32 = 12;
/// Word of the fallback scale `vec4`.
pub const NODE_FALLBACK_SCALE: u32 = 16;
/// Word of the output global translation.
pub const NODE_GLOBAL_TRANSLATION: u32 = 20;
/// Word of the output global rotation.
pub const NODE_GLOBAL_ROTATION: u32 = 24;
/// Word of the output global scale.
pub const NODE_GLOBAL_SCALE: u32 = 28;

// ── Per-object record (mirrors `PerObjectGpu`) ──────────────────────

/// Words per per-object record.
pub const PER_OBJECT_WORDS: u32 = 52;
/// Word of the model matrix.
pub const PER_OBJECT_MODEL: u32 = 0;
/// Word of the normal matrix.
pub const PER_OBJECT_NORMAL: u32 = 16;
/// Word of the previous-model matrix (the history pass rotates it).
pub const PER_OBJECT_PREVIOUS_MODEL: u32 = 32;

/// Words per attachment record.
pub const ATTACH_WORDS: u32 = 20;
/// Word of the per-object instance slot.
pub const ATTACH_SLOT: u32 = 0;
/// Word of the palette slot a skinned target draws through.
pub const ATTACH_PALETTE: u32 = 1;
/// Word of the palette joint count (`0`: per-object patch only).
pub const ATTACH_JOINTS: u32 = 2;
/// Word of the local matrix (the attach pass stores the delta back here).
pub const ATTACH_LOCAL: u32 = 4;

// ── Palette storage ─────────────────────────────────────────────────

/// Words per palette slot (16 KiB).
pub const PALETTE_SLOT_WORDS: u32 = 4096;
/// Words per joint: skin matrix then normal matrix.
pub const PALETTE_JOINT_WORDS: u32 = 32;
/// Word of the skin matrix.
pub const PALETTE_MATRIX: u32 = 0;
/// Word of the normal matrix.
pub const PALETTE_NORMAL: u32 = 16;

// ── Lane arithmetic ─────────────────────────────────────────────────

/// Words per matrix column; one column is one homogeneous coordinate.
pub const COLUMN_WORDS: u32 = 4;
/// Last lane of a `vec3`/`vec4` index triple.
pub const LAST_LANE: u32 = 3;
