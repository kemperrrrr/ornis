// qual:allow(srp, file_length=507) reason: "one contract module: the mode, the POD records, their packing and the admission gate are the whole GPU-IK seam"
//! GPU-IK contract (design `docs/animation-design.md` §8.9): the mode
//! switch, the POD records a compute pass reads, and the admission gate.
//!
//! The CPU path ([`crate::ik::apply_ik_stack`]) stays the reference: it
//! solves the local-TRS pose, composes model matrices, and hands the final
//! joint palette to the renderer. The GPU path moves the same
//! `IK → FK → palette` chain into one compute pass writing `SkinJoint`
//! slots directly, so this module owns only the *data contract* between
//! the two:
//!
//! - [`IkMode`] (a hot lane on the skeleton root, [`IkMode::Cpu`] by
//!   default) says which path the root requested;
//! - [`IkLocalPose`] is the pre-IK local pose the sample stage publishes
//!   for GPU-mode roots ([`IkStack`] is the only authored input);
//! - the record types ([`IkJointLocal`], [`IkEffectorGpu`],
//!   [`IkBasePullGpu`], [`IkSkeletonJointGpu`], [`IkRootMeta`]) are the
//!   word layouts of the storage buffers;
//! - [`IkGpuRequest::admit`] decides whether a root may run on the GPU,
//!   with [`IkGpuFallback`] naming the first violated condition.
//!
//! Every record is `#[repr(C)]` + [`bytemuck::Pod`] and the shader reads
//! the same bytes as `u32` words; the layout constants here are the single
//! source of truth the kernel mirrors. Packing never truncates: an
//! inadmissible skeleton is rejected (`IkGpuFallback`), the same
//! "verdict, not clipping" rule as [`crate::SkinningResources::build`].

use glam::{Mat4, Vec3};
use ornis_core::Entity;

use crate::{
    IkStack, JointId, JointLimits, JointTrs, RagdollBlend, Skeleton, SpineCurves, SpineLut,
};

/// How a skeleton root's IK runs: on the host or in the GPU compute pass.
///
/// Shaped like [`crate::SkinningMode`]: `Cpu` is the default and the
/// fallback for every inadmissible root, `Gpu` is an opt-in request that the
/// render admission may still reject (the request is not a promise).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum IkMode {
    /// Host-side `apply_ik_stack` (the reference).
    #[default]
    Cpu,
    /// Compute pass `IK → FK → palette`; the host only stages inputs.
    Gpu,
}

impl IkMode {
    /// Whether this mode requests the GPU pass.
    pub const fn is_gpu(self) -> bool {
        matches!(self, Self::Gpu)
    }
}

/// Pre-IK local pose of one skeleton root, published by the sample stage
/// for roots with [`IkMode::Gpu`] and an [`IkStack`].
///
/// The post-IK [`JointPose`](crate::JointPose) stays untouched (it is the
/// CPU reference/fallback); a GPU-IK root's palette is built by the compute
/// pass from these locals instead. The lane is opt-in: the sample stage
/// fills an existing entry and never creates one, like
/// [`RootMotionDelta`](crate::RootMotionDelta).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct IkLocalPose {
    /// Local TRS per joint, exactly the pose the CPU solver would start
    /// from (after tree/layer blending and inertia, before IK).
    pub locals: Vec<JointTrs>,
    /// Joint tracks bound to hierarchy nodes
    /// ([`JointTrack::node`](crate::JointTrack::node)), in the order the CPU
    /// node write visits them (first track per joint wins across the clips
    /// shaping the root, one entry per node). The GPU pass derives those
    /// nodes' poses from the solved joints instead of reading them back on
    /// the host; a retargeted root writes no nodes and publishes none.
    pub nodes: Vec<IkNodeTrack>,
    /// Whether [`Self::nodes`] is non-empty (the pre-#532 flag, kept for
    /// readers that only need the yes/no).
    pub node_tracks: bool,
}

/// One joint track bound to a hierarchy node: which solved joint drives it
/// and which channels the clip actually authored.
///
/// Absent channels keep the node's existing local value on the CPU path, so
/// the GPU pass mixes them from the staged fallback (see
/// [`IkNodeGpu`](crate::IkNodeGpu)).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IkNodeTrack {
    /// Animated joint index into the root's skeleton.
    pub joint: JointId,
    /// Hierarchy node entity the joint writes.
    pub node: Entity,
    /// Whether the clip supplies a translation channel.
    pub translation: bool,
    /// Whether the clip supplies a rotation channel.
    pub rotation: bool,
    /// Whether the clip supplies a scale channel.
    pub scale: bool,
}

/// One joint of the local pose as a storage record: three padded `vec4`s.
///
/// `translation`/`scale` carry their `xyz` lanes (the `w` lane is padding,
/// stored as `0`), `rotation` is the quaternion `xyzw`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct IkJointLocal {
    /// Joint-local translation (`xyz`, `w = 0`).
    pub translation: [f32; 4],
    /// Joint-local rotation `xyzw`.
    pub rotation: [f32; 4],
    /// Joint-local scale (`xyz`, `w = 0`).
    pub scale: [f32; 4],
}

/// Words per [`IkJointLocal`] record.
pub const IK_JOINT_LOCAL_WORDS: u32 = 12;

/// One joint of the ragdoll blend as a storage record: the physical local
/// transform (`docs/ragdoll-design.md` §4.1; its scale is unused — the blend
/// keeps the animated scale) and the live blend weight (`1` = physics).
///
/// Packed by [`pack_ik_ragdoll`] from [`RagdollBlend`]; the GPU IK pass
/// blends it over its working locals after the effectors and before FK when
/// the root record flags it.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct IkRagdollJoint {
    /// Physical local translation (`xyz`, `w = 0`).
    pub translation: [f32; 4],
    /// Physical local rotation `xyzw`.
    pub rotation: [f32; 4],
    /// Live blend weight in lane 0, the rest padding.
    pub weight: [f32; 4],
}

/// Words per [`IkRagdollJoint`] record.
pub const IK_RAGDOLL_JOINT_WORDS: u32 = 12;

impl IkRagdollJoint {
    /// Packs one physical local pose and its weight (the scale of `trs` is
    /// dropped: the blend never takes physics scale).
    pub fn from_parts(trs: &JointTrs, weight: ornis_core::units::Clamped01) -> Self {
        Self {
            translation: trs.translation.extend(0.0).to_array(),
            rotation: trs.rotation.to_array(),
            weight: [weight.get(), 0.0, 0.0, 0.0],
        }
    }
}

impl IkJointLocal {
    /// Packs one local transform.
    pub fn from_trs(trs: &JointTrs) -> Self {
        Self {
            translation: trs.translation.extend(0.0).to_array(),
            rotation: trs.rotation.to_array(),
            scale: trs.scale.extend(0.0).to_array(),
        }
    }

    /// Unpacks the local transform (the packing is lossless).
    // qual:api reason: the lossless inverse of the staging record, part of the contract even when only tests read it today
    pub fn to_trs(self) -> JointTrs {
        JointTrs {
            translation: Vec3::from_array([
                self.translation[0],
                self.translation[1],
                self.translation[2],
            ]),
            rotation: glam::Quat::from_array(self.rotation),
            scale: Vec3::from_array([self.scale[0], self.scale[1], self.scale[2]]),
        }
    }
}

/// One node-bound joint as a storage record (issue #532): the input the GPU
/// node stage reads and the global TRS it writes.
///
/// The record lives in the solver scratch after the per-joint block and the
/// aim block; the kernel writes [`Self::global`] in place. `translation`,
/// `rotation` and `scale` are `1` when the clip authored the channel, `0`
/// when the node's staged fallback stays. `attach_offset` is the absolute
/// word offset (inside the scratch buffer) of the node's first
/// [`IkAttachGpu`], `attach_count` how many follow. `parent` links the node
/// hierarchy so the kernel can compose parent-before-child, exactly like
/// `ornis_core`'s transform propagation.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct IkNodeGpu {
    /// Solved joint index.
    pub joint: u32,
    /// `1` when the solved translation replaces the fallback.
    pub translation: u32,
    /// `1` when the solved rotation replaces the fallback.
    pub rotation: u32,
    /// `1` when the solved scale replaces the fallback.
    pub scale: u32,
    /// Word offset of the first attachment record.
    pub attach_offset: u32,
    /// Number of attachment records.
    pub attach_count: u32,
    /// Parent node record index, or [`IK_JOINT_NONE`] at a hierarchy root.
    pub parent: u32,
    /// Padding to the fallback block.
    pub _pad: u32,
    /// Node local translation the absent channel keeps (`xyz`, `w = 0`).
    pub fallback_translation: [f32; 4],
    /// Node local rotation the absent channel keeps (`xyzw`).
    pub fallback_rotation: [f32; 4],
    /// Node local scale the absent channel keeps (`xyz`, `w = 0`).
    pub fallback_scale: [f32; 4],
    /// Output: the node's global TRS, written by the kernel (translation
    /// `xyz`, rotation `xyzw`, scale `xyz`) exactly as
    /// [`GlobalTransform`](ornis_core::GlobalTransform) composes it.
    pub global: [f32; IK_NODE_GLOBAL_WORDS],
    /// Padding to the record width.
    pub _tail: [u32; IK_NODE_TAIL_WORDS],
}

/// Words of the node global TRS output (`translation`, `rotation`, `scale`).
pub const IK_NODE_GLOBAL_WORDS: usize = 12;
/// Words of node-record padding after the global TRS.
pub const IK_NODE_TAIL_WORDS: usize = 4;

/// Words per [`IkNodeGpu`] record.
pub const IK_NODE_WORDS: u32 = 36;
/// Word of the solved joint index.
pub const IK_NODE_JOINT: u32 = 0;
/// Word of the translation-present flag.
pub const IK_NODE_TRANSLATION: u32 = 1;
/// Word of the rotation-present flag.
pub const IK_NODE_ROTATION: u32 = 2;
/// Word of the scale-present flag.
pub const IK_NODE_SCALE: u32 = 3;
/// Word of the first attachment record's offset.
pub const IK_NODE_ATTACH_OFFSET: u32 = 4;
/// Word of the attachment record count.
pub const IK_NODE_ATTACH_COUNT: u32 = 5;
/// Word of the parent node record index.
pub const IK_NODE_PARENT: u32 = 6;
/// Word of the fallback translation `vec4`.
pub const IK_NODE_FALLBACK_TRANSLATION: u32 = 8;
/// Word of the fallback rotation `vec4`.
pub const IK_NODE_FALLBACK_ROTATION: u32 = 12;
/// Word of the fallback scale `vec4`.
pub const IK_NODE_FALLBACK_SCALE: u32 = 16;
/// Word of the output global translation.
pub const IK_NODE_GLOBAL_TRANSLATION: u32 = 20;
/// Word of the output global rotation.
pub const IK_NODE_GLOBAL_ROTATION: u32 = 24;
/// Word of the output global scale.
pub const IK_NODE_GLOBAL_SCALE: u32 = 28;

/// One object attached under a node, as a storage record: the per-object slot
/// its instance record lives in, the palette a skinned target draws through,
/// and its object-local correction.
///
/// The correction is `inverse(node_global) · instance_model`, measured at
/// extraction: it isolates everything below the node (the attach chain plus
/// the mesh's own size bake) from the node pose. The kernel computes
/// `node_global · local`; for a non-skinned target it writes that (with its
/// inverse transpose) into the per-object record at `instance_slot`, for a
/// skinned one it stores it back here and the attach pass composes it into
/// `palette_slot`'s joints after every solve (#563).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct IkAttachGpu {
    /// Per-object record slot of the attached renderable.
    pub instance_slot: u32,
    /// Palette slot the skinned target draws through (unused otherwise).
    pub palette_slot: u32,
    /// Joints of that palette the attach pass transforms; `0` keeps the
    /// per-object patch.
    pub palette_joints: u32,
    /// Padding to the matrix alignment.
    pub _pad: u32,
    /// Local matrix from the node down to the attached object.
    pub local: [[f32; 4]; 4],
}

/// Words per [`IkAttachGpu`] record.
pub const IK_ATTACH_WORDS: u32 = 20;
/// Word of the per-object instance slot.
pub const IK_ATTACH_SLOT: u32 = 0;
/// Word of the palette slot a skinned target draws through.
pub const IK_ATTACH_PALETTE: u32 = 1;
/// Word of the palette joint count (`0`: per-object patch only).
pub const IK_ATTACH_JOINTS: u32 = 2;
/// Words of padding between the fields and the matrix.
pub const IK_ATTACH_PAD_WORDS: usize = 1;
/// Word of the local matrix.
pub const IK_ATTACH_LOCAL: u32 = 4;

/// One IK effector as a storage record.
///
/// `kind` selects the solver ([`Self::KIND_TWO_BONE`],
/// [`Self::KIND_THREE_BONE`], [`Self::KIND_LOOK_AT`], [`Self::KIND_CCD`];
/// the limit kinds share the layout). `joints` names the chain in solver
/// order (`[root, mid, end]`, `[joint, NONE, NONE]` for look-at); `target`
/// is the model-space goal (`xyz`; the three-bone kind puts its tip index in
/// `w`), `aim` the local axis of look-at (the pole point, three-bone ratio
/// or limit axis for their kinds), `weight` the blend strength. Unused
/// lanes are `0`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct IkEffectorGpu {
    /// Solver kind ([`Self::KIND_TWO_BONE`], [`Self::KIND_THREE_BONE`],
    /// [`Self::KIND_LOOK_AT`], [`Self::KIND_CCD`]).
    pub kind: u32,
    /// Chain joints in solver order; unused slots are [`IK_JOINT_NONE`].
    pub joints: [u32; 3],
    /// Model-space goal (`xyz`; `w` carries the three-bone tip).
    pub target: [f32; 4],
    /// Look-at local axis (`xyz`, `w = 0`); zero for other kinds.
    pub aim: [f32; 4],
    /// Blend strength in `[0, 1]`.
    pub weight: f32,
    /// Padding to a 16-byte-aligned record.
    pub _pad: [f32; 3],
}

/// Words per [`IkEffectorGpu`] record.
pub const IK_EFFECTOR_WORDS: u32 = 16;

impl IkEffectorGpu {
    /// Two-bone chain, design §8.2.
    pub const KIND_TWO_BONE: u32 = 0;
    /// Single-joint look-at, design §8.6.
    pub const KIND_LOOK_AT: u32 = 1;
    /// Tail CCD, design §8.6.
    pub const KIND_CCD: u32 = 2;
    /// Two-bone with an explicit bend plane, design §8.10 (`aim` carries the
    /// pole point).
    pub const KIND_POLE_TWO_BONE: u32 = 3;
    /// Hinge limit, design §8.10 (`aim` = axis, `target.xy` = min/max).
    pub const KIND_HINGE: u32 = 4;
    /// Cone limit, design §8.10 (`aim` = axis, `target.x` = half angle).
    pub const KIND_CONE: u32 = 5;
    /// Swing-twist limit, design §8.10 (`aim` = twist axis, `target.xy` =
    /// swing/twist bounds).
    pub const KIND_SWING_TWIST: u32 = 6;
    /// Spine/tail curve, design §8.11 (`aim` = bend axis with the LUT flag in
    /// `w`, `target` = angle, LUT offset and dimensions in `x/y/z/w`, the
    /// third dimension in `_pad[0]`).
    pub const KIND_CURVE: u32 = 8;
    /// Three-bone analytic chain, design §8.2: `joints = [root, mid, end]`,
    /// `target.w` carries the tip joint index as a float, `aim.x` the
    /// second-to-first bend ratio.
    pub const KIND_THREE_BONE: u32 = 7;

    /// Packs one effector (`joints` is the solver-order chain).
    // qual:allow(dry, boilerplate) reason: "three record variants share one layout; a per-arm helper would be more code than the repeated fields"
    pub fn pack(effector: &crate::Effector) -> Self {
        match effector {
            crate::Effector::TwoBone(chain) => Self {
                kind: Self::KIND_TWO_BONE,
                joints: [chain.root.as_u32(), chain.mid.as_u32(), chain.end.as_u32()],
                target: chain.target.extend(0.0).to_array(),
                aim: NO_AIM,
                weight: chain.weight.get(),
                _pad: NO_PAD,
            },
            crate::Effector::LookAt(look) => Self {
                kind: Self::KIND_LOOK_AT,
                joints: [look.joint.as_u32(), IK_JOINT_NONE, IK_JOINT_NONE],
                target: look.target.extend(0.0).to_array(),
                aim: look.aim.extend(0.0).to_array(),
                weight: look.weight.get(),
                _pad: NO_PAD,
            },
            crate::Effector::Ccd(chain) => Self {
                kind: Self::KIND_CCD,
                joints: [chain.root.as_u32(), chain.end.as_u32(), IK_JOINT_NONE],
                target: chain.target.extend(0.0).to_array(),
                aim: NO_AIM,
                weight: chain.weight.get(),
                _pad: NO_PAD,
            },
            crate::Effector::PoleTwoBone(pole) => Self {
                kind: Self::KIND_POLE_TWO_BONE,
                joints: [
                    pole.chain.root.as_u32(),
                    pole.chain.mid.as_u32(),
                    pole.chain.end.as_u32(),
                ],
                target: pole.chain.target.extend(0.0).to_array(),
                // The pole rides the aim lane: both are model-space points.
                aim: pole.pole.extend(0.0).to_array(),
                weight: pole.chain.weight.get(),
                _pad: NO_PAD,
            },
            crate::Effector::ThreeBone(chain) => Self {
                kind: Self::KIND_THREE_BONE,
                joints: [chain.root.as_u32(), chain.mid.as_u32(), chain.end.as_u32()],
                // The tip has no joint lane left: it rides `target.w` (an
                // exact integer below 2^24, read back as `u32` by the kernel).
                target: chain.target.extend(chain.tip.as_u32() as f32).to_array(),
                // The ratio rides the aim lane (the kind has no aim axis).
                aim: [chain.ratio, 0.0, 0.0, 0.0],
                weight: chain.weight.get(),
                _pad: NO_PAD,
            },
        }
    }
}

/// Sentinel joint index meaning "no joint" (an absent parent, an unused
/// effector lane).
pub const IK_JOINT_NONE: u32 = u32::MAX;

/// Zero aim lane of effectors that do not read one.
const NO_AIM: [f32; 4] = [0.0; 4];
/// Zero padding lane of a packed record.
const NO_PAD: [f32; 3] = [0.0; 3];
/// Zero padding word of a packed record.
const NO_WORD: [u32; 3] = [0; 3];

/// The optional base pull as a storage record, design §8.7.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct IkBasePullGpu {
    /// Base joint the pull translates; unused when `enabled == 0`.
    pub joint: u32,
    /// `1` when the stack carries a base pull, `0` otherwise.
    pub enabled: u32,
    /// Pull strength in `[0, 1]`.
    pub weight: f32,
    /// Padding to 16 bytes.
    pub _pad: u32,
}

/// Words per [`IkBasePullGpu`] record.
pub const IK_BASE_PULL_WORDS: u32 = 4;

impl IkBasePullGpu {
    /// Disabled record: no pull.
    pub const NONE: Self = Self {
        joint: 0,
        enabled: 0,
        weight: 0.0,
        _pad: 0,
    };

    /// Packs an optional authored base pull.
    pub fn pack(base: Option<&crate::BasePull>) -> Self {
        match base {
            Some(base) => Self {
                joint: base.joint.as_u32(),
                enabled: 1,
                weight: base.weight.get(),
                _pad: 0,
            },
            None => Self::NONE,
        }
    }
}

/// One joint of the static skeleton record: the parent link and the bind
/// inverse.
///
/// The inverse-transpose for normals is computed in the shader from the
/// final palette matrix (degenerate joints fall back to identity, the
/// same rule as [`crate::joint_normal_matrix`]), so it is not stored.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct IkSkeletonJointGpu {
    /// Parent joint index, or [`IK_JOINT_NONE`] at a root.
    pub parent: u32,
    /// Padding to the matrix alignment.
    pub _pad: [u32; 3],
    /// Bind-pose inverse (column-major).
    pub inverse_bind: [[f32; 4]; 4],
}

/// Words per [`IkSkeletonJointGpu`] record.
pub const IK_SKELETON_JOINT_WORDS: u32 = 20;

/// One root's dispatch record: where its inputs live and how to write the
/// palette.
///
/// The compute pass runs one invocation per root: it reads this record,
/// walks the root's joint range for FK, applies the effectors at
/// `effector_offset..effector_offset + effector_count`, and writes the
/// final [`SkinJoint`](crate::skinning) records into palette slot
/// `palette_slot`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct IkRootMeta {
    /// Model-space root matrix (the skeleton root's world transform).
    pub root: [[f32; 4]; 4],
    /// Word offset of this root's [`IkJointLocal`] block in the local-pose buffer.
    pub locals_offset: u32,
    /// Word offset of this root's [`IkSkeletonJointGpu`] block in the skeleton buffer.
    pub skeleton_offset: u32,
    /// Word offset of this root's scratch block in the solver scratch buffer.
    pub models_offset: u32,
    /// Word offset of this root's [`IkEffectorGpu`] block in the stack buffer.
    pub effector_offset: u32,
    /// Number of packed effectors.
    pub effector_count: u32,
    /// Number of joints (also the palette write length).
    pub joint_count: u32,
    /// Palette slot the pass writes (the first of the root's slots).
    pub palette_slot: u32,
    /// Base joint of the pull (from [`IkBasePullGpu::joint`]).
    pub base_joint: u32,
    /// Whether the pull is enabled (`0`/`1`).
    pub base_enabled: u32,
    /// Pull strength.
    pub base_weight: f32,
    /// Word offset (inside the root-record buffer) of this root's palette slot
    /// list: one solve writes every slot of every mesh bound to the root.
    pub slot_list_offset: u32,
    /// Number of palette slots at [`IkRootMeta::slot_list_offset`].
    pub slot_count: u32,
    /// Whether the pass blends a staged ragdoll pose (`0`/`1`): the records
    /// are [`IkRagdollJoint`] entries indexed by joint, staged after the slot
    /// list in the side-data buffer.
    pub ragdoll_enabled: u32,
    /// Word offset (inside the solver scratch) of this root's first
    /// [`IkNodeGpu`] record.
    pub node_offset: u32,
    /// Number of [`IkNodeGpu`] records.
    pub node_count: u32,
    /// Number of [`IkAttachGpu`] records (they start after the node records).
    pub attach_count: u32,
}

/// Words per [`IkRootMeta`] record.
pub const IK_ROOT_META_WORDS: u32 = 32;

impl IkRootMeta {
    /// Builds one root record from packed parts.
    #[allow(clippy::too_many_arguments)]
    // qual:allow(srp, max_parameters=9) reason: "the record's fields, one parameter each: a builder struct would just move the same nine values"
    pub fn new(
        root: Mat4,
        locals_offset: u32,
        skeleton_offset: u32,
        models_offset: u32,
        effector_offset: u32,
        effector_count: u32,
        joint_count: u32,
        palette_slot: u32,
        base: IkBasePullGpu,
    ) -> Self {
        Self {
            root: root.to_cols_array_2d(),
            locals_offset,
            skeleton_offset,
            models_offset,
            effector_offset,
            effector_count,
            joint_count,
            palette_slot,
            base_joint: base.joint,
            base_enabled: base.enabled,
            base_weight: base.weight,
            slot_list_offset: 0,
            slot_count: 0,
            ragdoll_enabled: 0,
            node_offset: 0,
            node_count: 0,
            attach_count: 0,
        }
    }
}

/// Why a root cannot run IK on the GPU: the first violated condition of
/// design §8.9 / the issue's admission rules. Any variant keeps the root on
/// the CPU path, whole (never a partial GPU result).
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum IkGpuFallback {
    /// The root did not request the GPU mode ([`IkMode::Cpu`], the default).
    #[error("ik mode is cpu")]
    ModeCpu,
    /// No [`IkStack`] on the root: nothing to solve.
    #[error("no ik stack on the root")]
    NoStack,
    /// No [`IkLocalPose`] published (the sample stage did not run, or the
    /// root was not staged for the GPU path).
    #[error("no pre-ik local pose published")]
    NoPose,
    /// The published pose is out of step with the skeleton.
    #[error("pre-ik pose has {pose} joints, skeleton has {skeleton}")]
    PoseMismatch {
        /// Joints in the published pose.
        pose: u32,
        /// Joints in the skeleton.
        skeleton: u32,
    },
    /// The skeleton has no joints.
    #[error("empty skeleton")]
    EmptySkeleton,
    /// More joints than [`JointLimit::GPU`](crate::JointLimit::GPU).
    #[error("skeleton has {count} joints, over the gpu palette limit of {limit}")]
    OverLimit {
        /// Rejected joint count.
        count: u32,
        /// Limit that rejected it.
        limit: u32,
    },
    /// A parent does not precede its child; the GPU FK walks indices in
    /// order (the CPU `fk_model` treats such a joint as a root instead).
    #[error("skeleton parents are not ordered before children")]
    ParentOrder,
    /// The stack carries an effector that cannot run on the GPU (reserved
    /// kinds beyond the implemented solvers).
    #[error("the ik stack contains an unsupported effector")]
    UnsupportedEffector,
    /// An effector names an out-of-range joint (raw lane inserts bypass
    /// the facade validation).
    #[error("an ik effector names a joint outside the skeleton")]
    EffectorOutOfRange,
    /// A [`RagdollBlend`](crate::RagdollBlend) with a live joint weight sits
    /// on the root and its blend is not staged for the GPU
    /// ([`RagdollCompute::Gpu`](crate::RagdollCompute) absent): it consumes
    /// the post-IK rotations and blends after IK. An all-zero blend
    /// (`RagdollMode::Animated`) is admitted, and so is a live blend whose
    /// GPU records are staged.
    #[error("ragdoll blend is active on the root")]
    Ragdoll,
    /// The meshes of the root do not stage a GPU skin palette (over-limit
    /// skin, stale pose, bad joint indices).
    #[error("no gpu skin palette for the root's meshes")]
    NoPalette,
}

/// Admission facts of one skeleton root, gathered by the render extraction.
#[derive(Debug, Clone, Copy)]
pub struct IkGpuRequest<'a> {
    /// Requested mode (the root's [`IkMode`] lane, CPU when absent).
    pub mode: IkMode,
    /// The root's authored stack.
    pub stack: Option<&'a IkStack>,
    /// The pre-IK pose the sample stage published.
    pub pose: Option<&'a IkLocalPose>,
    /// The root's skeleton.
    pub skeleton: &'a Skeleton,
    /// Whether a [`RagdollBlend`](crate::RagdollBlend) lane entry with a live
    /// weight exists (an all-zero Animated blend does not count).
    pub ragdoll: bool,
    /// Whether that live blend is staged for the GPU pass
    /// ([`RagdollCompute::Gpu`](crate::RagdollCompute) on the root and the
    /// records packed): only then may the root leave the CPU path with a
    /// live ragdoll weight.
    pub ragdoll_gpu: bool,
    /// Whether a [`RetargetMap`](crate::RetargetMap) sits on the root.
    ///
    /// Informational since #532: node-bound tracks no longer gate admission
    /// (a retargeted root publishes no node tracks anyway).
    pub retargeted: bool,
    /// Whether the root's skinned meshes stage the GPU palette.
    pub palette_fits: bool,
}

/// What an admitted root will dispatch: the packed sizes the render side
/// allocates for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IkGpuPlan {
    /// Joints in the root's palette write.
    pub joints: u32,
    /// Packed effectors.
    pub effectors: u32,
}

impl IkGpuRequest<'_> {
    /// Decides whether this root may run IK on the GPU.
    ///
    /// Every condition of the issue's §5 is checked here, in one place, in
    /// a fixed order so the first failure is deterministic. `Ok` means
    /// admissible; the caller still packs and may fail on allocation.
    ///
    /// # Errors
    ///
    /// Returns the first violated condition as [`IkGpuFallback`]; the
    /// caller then keeps the whole root on the CPU path.
    pub fn admit(&self) -> Result<IkGpuPlan, IkGpuFallback> {
        if !self.mode.is_gpu() {
            return Err(IkGpuFallback::ModeCpu);
        }
        let Some(stack) = self.stack else {
            return Err(IkGpuFallback::NoStack);
        };
        let Some(pose) = self.pose else {
            return Err(IkGpuFallback::NoPose);
        };
        let joints = self.skeleton.joint_count();
        if joints == 0 {
            return Err(IkGpuFallback::EmptySkeleton);
        }
        let limit = crate::JointLimit::GPU.index();
        if joints > limit {
            return Err(IkGpuFallback::OverLimit {
                count: joints.min(u32::MAX as usize) as u32,
                limit: limit as u32,
            });
        }
        if pose.locals.len() != joints {
            return Err(IkGpuFallback::PoseMismatch {
                pose: pose.locals.len().min(u32::MAX as usize) as u32,
                skeleton: joints as u32,
            });
        }
        if !parents_ordered(&self.skeleton.parents) {
            return Err(IkGpuFallback::ParentOrder);
        }
        if !stack
            .effectors
            .iter()
            .all(|effector| effector.installable(joints))
            || stack.base.is_some_and(|base| !base.installable(joints))
        {
            return Err(IkGpuFallback::EffectorOutOfRange);
        }
        if self.ragdoll && !self.ragdoll_gpu {
            return Err(IkGpuFallback::Ragdoll);
        }
        // Node-bound tracks no longer gate the GPU path (#532): the node
        // poses and the attached objects' records are computed by the same
        // compute pass from the solved joints. `retargeted` stays in the
        // request as a description of the root; a retargeted root publishes
        // no node tracks in the first place.
        if !self.palette_fits {
            return Err(IkGpuFallback::NoPalette);
        }
        Ok(IkGpuPlan {
            joints: joints as u32,
            effectors: stack.effectors.len().min(u32::MAX as usize) as u32,
        })
    }
}

/// Whether every parent precedes its child (`parent.index() < index`), the
/// order the GPU FK walks. A root (`None`) always passes.
pub fn parents_ordered(parents: &[Option<JointId>]) -> bool {
    parents
        .iter()
        .enumerate()
        .all(|(index, parent)| parent.is_none_or(|parent| parent.index() < index))
}

/// Packs one local pose into [`IK_JOINT_LOCAL_WORDS`]-word records.
///
/// The packing is lossless ([`IkJointLocal::to_trs`] returns the input);
/// `out` is cleared and refilled so a frame reuses the buffer.
pub fn pack_ik_joint_locals(locals: &[JointTrs], out: &mut Vec<u32>) {
    out.clear();
    for trs in locals {
        extend_record(out, &IkJointLocal::from_trs(trs));
    }
}

/// Packs the ragdoll blend of one root into [`IK_RAGDOLL_JOINT_WORDS`]-word
/// records, returning whether the blend is stageable.
///
/// Refuses (leaving `out` empty) when the physical pose or the weight table
/// is out of step with the other, or a physical lane is non-finite: the CPU
/// blend would skip such a frame too (`apply_ragdoll`), and a GPU path must
/// then stay on the CPU rather than blend garbage. `out` is cleared and
/// refilled so a frame reuses the buffer.
pub fn pack_ik_ragdoll(blend: &RagdollBlend, out: &mut Vec<u32>) -> bool {
    out.clear();
    if blend.physical.len() != blend.weights.len() {
        return false;
    }
    if !blend
        .physical
        .iter()
        .all(|trs| trs.translation.is_finite() && trs.rotation.is_finite() && trs.scale.is_finite())
    {
        return false;
    }
    for (trs, weight) in blend.physical.iter().zip(&blend.weights) {
        extend_record(out, &IkRagdollJoint::from_parts(trs, *weight));
    }
    true
}

/// Packs the effectors of `stack` into [`IK_EFFECTOR_WORDS`]-word records
/// and returns the count.
///
/// CCD effectors pack with their own kind (reserved) even though admission
/// rejects them; the packing never decides admissibility.
pub fn pack_ik_effectors(stack: &IkStack, out: &mut Vec<u32>) -> u32 {
    out.clear();
    for effector in &stack.effectors {
        extend_record(out, &IkEffectorGpu::pack(effector));
    }
    stack.effectors.len().min(u32::MAX as usize) as u32
}

/// Packs the skeleton topology into [`IK_SKELETON_JOINT_WORDS`]-word
/// records and returns the joint count.
///
/// # Errors
///
/// Returns [`IkGpuFallback::EmptySkeleton`], [`IkGpuFallback::OverLimit`]
/// or [`IkGpuFallback::ParentOrder`] when the skeleton cannot run the GPU
/// FK; `out` is then left cleared (no partial record).
pub fn pack_ik_skeleton(skeleton: &Skeleton, out: &mut Vec<u32>) -> Result<u32, IkGpuFallback> {
    out.clear();
    let joints = skeleton.joint_count();
    if joints == 0 {
        return Err(IkGpuFallback::EmptySkeleton);
    }
    let limit = crate::JointLimit::GPU.index();
    if joints > limit {
        return Err(IkGpuFallback::OverLimit {
            count: joints.min(u32::MAX as usize) as u32,
            limit: limit as u32,
        });
    }
    if !parents_ordered(&skeleton.parents) {
        return Err(IkGpuFallback::ParentOrder);
    }
    for (parent, inverse_bind) in skeleton.parents.iter().zip(skeleton.inverse_bind.iter()) {
        let record = IkSkeletonJointGpu {
            parent: parent.map_or(IK_JOINT_NONE, |id| id.as_u32()),
            _pad: NO_WORD,
            inverse_bind: inverse_bind.to_cols_array_2d(),
        };
        extend_record(out, &record);
    }
    Ok(joints as u32)
}

/// Appends one `Pod` record to a word buffer as its raw bytes.
fn extend_record<T: bytemuck::Pod>(out: &mut Vec<u32>, record: &T) {
    let words = bytemuck::cast_slice(std::slice::from_ref(record));
    out.extend_from_slice(words);
}

/// Packs joint limits as effector records, in `JointLimits` order (hinge,
/// cone, swing-twist): the same order the CPU stage applies them in.
///
/// The record carries the limit's parameters in the fields the solver reads:
/// `aim` is the local axis, `target` the scalar bounds. Returns the record
/// count.
// qual:allow(dry, boilerplate) reason: "three limit kinds share one record layout; one helper per kind would repeat the same field list"
pub fn pack_ik_limits(limits: &JointLimits, out: &mut Vec<u32>) -> u32 {
    let start = out.len();
    for limit in &limits.hinges {
        extend_record(
            out,
            &IkEffectorGpu {
                kind: IkEffectorGpu::KIND_HINGE,
                joints: [limit.joint.as_u32(), IK_JOINT_NONE, IK_JOINT_NONE],
                target: [limit.min, limit.max, 0.0, 0.0],
                aim: limit.axis.extend(0.0).to_array(),
                weight: 0.0,
                _pad: NO_PAD,
            },
        );
    }
    for limit in &limits.cones {
        extend_record(
            out,
            &IkEffectorGpu {
                kind: IkEffectorGpu::KIND_CONE,
                joints: [limit.joint.as_u32(), IK_JOINT_NONE, IK_JOINT_NONE],
                target: [limit.half_angle, 0.0, 0.0, 0.0],
                aim: limit.axis.extend(0.0).to_array(),
                weight: 0.0,
                _pad: NO_PAD,
            },
        );
    }
    for limit in &limits.swings {
        extend_record(
            out,
            &IkEffectorGpu {
                kind: IkEffectorGpu::KIND_SWING_TWIST,
                joints: [limit.joint.as_u32(), IK_JOINT_NONE, IK_JOINT_NONE],
                target: [limit.swing, limit.twist, 0.0, 0.0],
                aim: limit.twist_axis.extend(0.0).to_array(),
                weight: 0.0,
                _pad: NO_PAD,
            },
        );
    }
    ((out.len() - start) / IK_EFFECTOR_WORDS as usize) as u32
}

/// Packs spine/tail curves (and the optional 3D LUT) as effector records,
/// after the stack and limits the CPU also applies them after.
///
/// Each curve is one record; the LUT values follow as raw `f32` words after
/// the counted records, and the record's `target.y` is their word offset
/// (the kernel reads the table from the same binding). Returns the record
/// count — the LUT words are data, not effectors, and the pass's
/// `effector_count` must not iterate them.
pub fn pack_ik_curves(curves: &SpineCurves, lut: Option<&SpineLut>, out: &mut Vec<u32>) -> u32 {
    let count = curves.curves.len().min(u32::MAX as usize) as u32;
    let lut_offset = (out.len() + count as usize * IK_EFFECTOR_WORDS as usize) as u32;
    // The record stores the last index per axis (dimension - 1): the shader
    // never forms a `size - 1`, which LLVM would fold into a saturating
    // subtraction the translator rejects.
    let dims = lut.map_or([0, 0, 0], |lut| {
        [
            lut.dims[0].saturating_sub(1),
            lut.dims[1].saturating_sub(1),
            lut.dims[2].saturating_sub(1),
        ]
    });
    for curve in &curves.curves {
        extend_record(
            out,
            &IkEffectorGpu {
                kind: IkEffectorGpu::KIND_CURVE,
                joints: [curve.root.as_u32(), curve.end.as_u32(), IK_JOINT_NONE],
                target: [
                    curve.angle,
                    lut_offset as f32,
                    dims[0] as f32,
                    dims[1] as f32,
                ],
                aim: [
                    curve.axis.x,
                    curve.axis.y,
                    curve.axis.z,
                    if lut.is_some() { 1.0 } else { 0.0 },
                ],
                weight: curve.weight.get(),
                _pad: [dims[2] as f32, 0.0, 0.0],
            },
        );
    }
    if let Some(lut) = lut {
        out.extend(lut.values.iter().map(|value| value.to_bits()));
    }
    count
}

/// The model-space root matrix of one skeleton root: its propagated
/// [`GlobalTransform`](ornis_core::GlobalTransform), else its local
/// [`TransformDesc`](ornis_assets::scene::TransformDesc), else identity.
///
/// Shared by the sample stage (CPU compose) and the render extraction (GPU
/// root record) so both start from the same frame.
pub fn root_model_matrix(
    globals: Option<&ornis_core::ComponentStore<ornis_core::GlobalTransform>>,
    transforms: Option<&ornis_core::ComponentStore<ornis_assets::scene::TransformDesc>>,
    entity: ornis_core::Entity,
) -> Mat4 {
    if let Some(global) = globals.and_then(|lane| lane.get(entity)) {
        return global.to_mat4();
    }
    let Some(desc) = transforms.and_then(|lane| lane.get(entity)) else {
        return Mat4::IDENTITY;
    };
    Mat4::from_scale_rotation_translation(desc.scale, desc.rotation.get(), desc.translation)
}

#[cfg(test)]
mod tests {
    use std::f32::consts::FRAC_PI_2;

    use glam::Quat;

    use super::*;
    use crate::Clamped01;
    use crate::{BasePull, Effector, LookAt, ThreeBoneIk, TwoBoneIk};

    fn skeleton(joints: usize) -> Skeleton {
        Skeleton::new(
            (0..joints)
                .map(|index| {
                    if index == 0 {
                        None
                    } else {
                        Some(JointId::from_raw((index - 1) as u32))
                    }
                })
                .collect(),
            vec![Mat4::IDENTITY; joints],
            vec!["joint".to_string(); joints],
        )
    }

    fn stack() -> IkStack {
        IkStack {
            effectors: vec![
                Effector::TwoBone(TwoBoneIk {
                    root: JointId::from_raw(0),
                    mid: JointId::from_raw(1),
                    end: JointId::from_raw(2),
                    target: Vec3::new(1.0, 2.0, 3.0),
                    weight: Clamped01::new(0.5),
                }),
                Effector::LookAt(LookAt {
                    joint: JointId::from_raw(1),
                    target: Vec3::X,
                    aim: Vec3::Z,
                    weight: Clamped01::ONE,
                }),
            ],
            base: Some(BasePull {
                joint: JointId::from_raw(0),
                weight: Clamped01::new(0.25),
            }),
        }
    }

    fn pose(joints: usize) -> IkLocalPose {
        IkLocalPose {
            locals: (0..joints)
                .map(|index| JointTrs {
                    translation: Vec3::new(index as f32, 0.5, -0.5),
                    rotation: Quat::from_rotation_z(FRAC_PI_2 * index as f32 * 0.1),
                    scale: Vec3::splat(0.5 + index as f32),
                })
                .collect(),
            nodes: Vec::new(),
            node_tracks: false,
        }
    }

    fn request<'a>(
        stack: &'a IkStack,
        pose: &'a IkLocalPose,
        skeleton: &'a Skeleton,
    ) -> IkGpuRequest<'a> {
        IkGpuRequest {
            mode: IkMode::Gpu,
            stack: Some(stack),
            pose: Some(pose),
            skeleton,
            ragdoll: false,
            ragdoll_gpu: false,
            retargeted: false,
            palette_fits: true,
        }
    }

    #[test]
    // qual:allow(test_quality, no_sut) reason: "the layout constants are the subject: sizes and offsets are asserted against the documented word counts"
    fn record_sizes_and_offsets_are_the_shader_layout() {
        use std::mem::{offset_of, size_of};
        assert_eq!(size_of::<IkJointLocal>(), IK_JOINT_LOCAL_WORDS as usize * 4);
        assert_eq!(offset_of!(IkJointLocal, translation), 0);
        assert_eq!(offset_of!(IkJointLocal, rotation), 16);
        assert_eq!(offset_of!(IkJointLocal, scale), 32);
        assert_eq!(size_of::<IkEffectorGpu>(), IK_EFFECTOR_WORDS as usize * 4);
        assert_eq!(offset_of!(IkEffectorGpu, kind), 0);
        assert_eq!(offset_of!(IkEffectorGpu, joints), 4);
        assert_eq!(offset_of!(IkEffectorGpu, target), 16);
        assert_eq!(offset_of!(IkEffectorGpu, aim), 32);
        assert_eq!(offset_of!(IkEffectorGpu, weight), 48);
        assert_eq!(size_of::<IkBasePullGpu>(), IK_BASE_PULL_WORDS as usize * 4);
        assert_eq!(
            size_of::<IkSkeletonJointGpu>(),
            IK_SKELETON_JOINT_WORDS as usize * 4
        );
        assert_eq!(offset_of!(IkSkeletonJointGpu, parent), 0);
        assert_eq!(offset_of!(IkSkeletonJointGpu, inverse_bind), 16);
        assert_eq!(size_of::<IkRootMeta>(), IK_ROOT_META_WORDS as usize * 4);
        assert_eq!(offset_of!(IkRootMeta, root), 0);
        assert_eq!(offset_of!(IkRootMeta, locals_offset), 64);
        assert_eq!(offset_of!(IkRootMeta, skeleton_offset), 68);
        assert_eq!(offset_of!(IkRootMeta, models_offset), 72);
        assert_eq!(offset_of!(IkRootMeta, effector_offset), 76);
        assert_eq!(offset_of!(IkRootMeta, effector_count), 80);
        assert_eq!(offset_of!(IkRootMeta, joint_count), 84);
        assert_eq!(offset_of!(IkRootMeta, palette_slot), 88);
        assert_eq!(offset_of!(IkRootMeta, base_joint), 92);
        assert_eq!(offset_of!(IkRootMeta, base_enabled), 96);
        assert_eq!(offset_of!(IkRootMeta, base_weight), 100);
        assert_eq!(offset_of!(IkRootMeta, slot_list_offset), 104);
        assert_eq!(offset_of!(IkRootMeta, slot_count), 108);
        assert_eq!(offset_of!(IkRootMeta, ragdoll_enabled), 112);
        assert_eq!(offset_of!(IkRootMeta, node_offset), 116);
        assert_eq!(offset_of!(IkRootMeta, node_count), 120);
        assert_eq!(offset_of!(IkRootMeta, attach_count), 124);
        assert_eq!(
            size_of::<IkRagdollJoint>(),
            IK_RAGDOLL_JOINT_WORDS as usize * 4
        );
        assert_eq!(offset_of!(IkRagdollJoint, translation), 0);
        assert_eq!(offset_of!(IkRagdollJoint, rotation), 16);
        assert_eq!(offset_of!(IkRagdollJoint, weight), 32);
        assert_eq!(size_of::<IkNodeGpu>(), IK_NODE_WORDS as usize * 4);
        assert_eq!(offset_of!(IkNodeGpu, joint), 0);
        assert_eq!(offset_of!(IkNodeGpu, translation), 4);
        assert_eq!(offset_of!(IkNodeGpu, rotation), 8);
        assert_eq!(offset_of!(IkNodeGpu, scale), 12);
        assert_eq!(offset_of!(IkNodeGpu, attach_offset), 16);
        assert_eq!(offset_of!(IkNodeGpu, attach_count), 20);
        assert_eq!(offset_of!(IkNodeGpu, parent), 24);
        assert_eq!(offset_of!(IkNodeGpu, fallback_translation), 32);
        assert_eq!(offset_of!(IkNodeGpu, fallback_rotation), 48);
        assert_eq!(offset_of!(IkNodeGpu, fallback_scale), 64);
        assert_eq!(offset_of!(IkNodeGpu, global), 80);
        assert_eq!(offset_of!(IkNodeGpu, _tail), 128);
        assert_eq!(size_of::<IkAttachGpu>(), IK_ATTACH_WORDS as usize * 4);
        assert_eq!(offset_of!(IkAttachGpu, instance_slot), 0);
        assert_eq!(offset_of!(IkAttachGpu, palette_slot), 4);
        assert_eq!(offset_of!(IkAttachGpu, palette_joints), 8);
        assert_eq!(offset_of!(IkAttachGpu, local), 16);
    }

    #[test]
    fn local_pose_packing_round_trips_losslessly() {
        let locals = pose(5).locals;
        let mut words = Vec::new();
        pack_ik_joint_locals(&locals, &mut words);
        assert_eq!(words.len(), 5 * IK_JOINT_LOCAL_WORDS as usize);
        let records: &[IkJointLocal] = bytemuck::cast_slice(&words);
        for (record, expected) in records.iter().zip(&locals) {
            assert_eq!(record.to_trs(), *expected);
        }
        // Reusing the buffer replaces, never appends.
        pack_ik_joint_locals(&locals[..2], &mut words);
        assert_eq!(words.len(), 2 * IK_JOINT_LOCAL_WORDS as usize);
    }

    #[test]
    fn ragdoll_packing_carries_pose_and_weight() {
        let blend = RagdollBlend {
            physical: vec![
                JointTrs {
                    translation: Vec3::new(0.25, -0.5, 0.75),
                    rotation: Quat::from_rotation_x(0.4),
                    scale: Vec3::splat(7.0),
                },
                JointTrs::IDENTITY,
            ],
            weights: vec![Clamped01::new(0.5), Clamped01::ZERO],
            ..Default::default()
        };
        let mut words = Vec::new();
        assert!(pack_ik_ragdoll(&blend, &mut words));
        let records: &[IkRagdollJoint] = bytemuck::cast_slice(&words);
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].translation, [0.25, -0.5, 0.75, 0.0]);
        assert_eq!(records[0].rotation, Quat::from_rotation_x(0.4).to_array());
        assert_eq!(records[0].weight, [0.5, 0.0, 0.0, 0.0]);
        assert_eq!(records[1].weight, [0.0, 0.0, 0.0, 0.0]);
        // The physical scale is never staged: the blend keeps the animated one.
        assert_eq!(records[0].translation[3], 0.0);
        // A length mismatch or a non-finite physical lane refuses, empty.
        let mut broken = blend.clone();
        broken.weights.pop();
        assert!(!pack_ik_ragdoll(&broken, &mut words));
        assert!(words.is_empty(), "no partial record");
        let mut broken = blend;
        broken.physical[1].translation.x = f32::NAN;
        assert!(!pack_ik_ragdoll(&broken, &mut words));
    }

    #[test]
    fn effector_packing_keeps_kind_and_payload() {
        let stack = stack();
        let mut words = Vec::new();
        assert_eq!(pack_ik_effectors(&stack, &mut words), 2);
        let records: &[IkEffectorGpu] = bytemuck::cast_slice(&words);
        assert_eq!(records[0].kind, IkEffectorGpu::KIND_TWO_BONE);
        assert_eq!(records[0].joints, [0, 1, 2]);
        assert_eq!(records[0].target, [1.0, 2.0, 3.0, 0.0]);
        assert_eq!(records[0].weight, 0.5);
        assert_eq!(records[1].kind, IkEffectorGpu::KIND_LOOK_AT);
        assert_eq!(records[1].joints, [1, IK_JOINT_NONE, IK_JOINT_NONE]);
        assert_eq!(records[1].aim, [0.0, 0.0, 1.0, 0.0]);
        // The base record mirrors the authored pull.
        let base = IkBasePullGpu::pack(stack.base.as_ref());
        assert_eq!((base.joint, base.enabled, base.weight), (0, 1, 0.25));
        assert_eq!(IkBasePullGpu::pack(None), IkBasePullGpu::NONE);
    }

    #[test]
    fn three_bone_packing_carries_the_tip_and_ratio() {
        let mut chain = ThreeBoneIk::new(
            JointId::from_raw(0),
            JointId::from_raw(1),
            JointId::from_raw(2),
            JointId::from_raw(3),
            Vec3::new(1.0, 2.0, 3.0),
            Clamped01::ONE,
        );
        chain.ratio = 0.5;
        let stack = IkStack {
            effectors: vec![Effector::ThreeBone(chain)],
            base: None,
        };
        let mut words = Vec::new();
        assert_eq!(pack_ik_effectors(&stack, &mut words), 1);
        let records: &[IkEffectorGpu] = bytemuck::cast_slice(&words);
        assert_eq!(records[0].kind, IkEffectorGpu::KIND_THREE_BONE);
        assert_eq!(records[0].joints, [0, 1, 2]);
        // The tip rides `target.w`, the ratio `aim.x`.
        assert_eq!(records[0].target, [1.0, 2.0, 3.0, 3.0]);
        assert_eq!(records[0].aim, [0.5, 0.0, 0.0, 0.0]);
        assert_eq!(records[0].weight, 1.0);
        // The record keeps its layout: one kind, three joints, four lanes.
        assert_eq!(records[0]._pad, NO_PAD);
    }

    #[test]
    fn skeleton_packing_writes_parents_and_binds() {
        let mut rig = skeleton(3);
        rig.inverse_bind = std::sync::Arc::from(vec![
            Mat4::from_translation(Vec3::X),
            Mat4::from_rotation_z(FRAC_PI_2),
            Mat4::IDENTITY,
        ]);
        let mut words = Vec::new();
        assert_eq!(pack_ik_skeleton(&rig, &mut words), Ok(3));
        let records: &[IkSkeletonJointGpu] = bytemuck::cast_slice(&words);
        assert_eq!(records[0].parent, IK_JOINT_NONE);
        assert_eq!(records[1].parent, 0);
        assert_eq!(records[2].parent, 1);
        assert_eq!(
            Mat4::from_cols_array_2d(&records[1].inverse_bind),
            rig.inverse_bind[1]
        );
    }

    #[test]
    fn admission_accepts_a_well_formed_root() {
        let (skeleton, stack, pose) = (skeleton(3), stack(), pose(3));
        assert_eq!(
            request(&stack, &pose, &skeleton).admit(),
            Ok(IkGpuPlan {
                joints: 3,
                effectors: 2
            })
        );
    }

    #[test]
    fn admission_rejects_each_condition_with_its_reason() {
        let (rig, stack, local) = (skeleton(3), stack(), pose(3));
        // Mode is the default gate.
        let mut req = request(&stack, &local, &rig);
        req.mode = IkMode::Cpu;
        assert_eq!(req.admit(), Err(IkGpuFallback::ModeCpu));
        assert!(!IkMode::default().is_gpu());
        // Missing stack / pose.
        let mut req = request(&stack, &local, &rig);
        req.stack = None;
        assert_eq!(req.admit(), Err(IkGpuFallback::NoStack));
        let mut req = request(&stack, &local, &rig);
        req.pose = None;
        assert_eq!(req.admit(), Err(IkGpuFallback::NoPose));
        // Pose length mismatch.
        let short = pose(2);
        assert_eq!(
            request(&stack, &short, &rig).admit(),
            Err(IkGpuFallback::PoseMismatch {
                pose: 2,
                skeleton: 3
            })
        );
        // Over the palette limit.
        let big = skeleton(crate::JointLimit::GPU.index() + 1);
        let big_pose = pose(big.joint_count());
        assert!(matches!(
            request(&stack, &big_pose, &big).admit(),
            Err(IkGpuFallback::OverLimit { .. })
        ));
        // Parent order.
        let mut unordered = skeleton(3);
        unordered.parents = std::sync::Arc::from(vec![
            Some(JointId::from_raw(2)),
            Some(JointId::from_raw(0)),
            None,
        ]);
        assert_eq!(
            request(&stack, &local, &unordered).admit(),
            Err(IkGpuFallback::ParentOrder)
        );
        // A CCD effector is admitted too (one root runs in one invocation,
        // so the sequential chain walk fits the GPU pass).
        let mut ccd = stack.clone();
        ccd.effectors.push(Effector::Ccd(crate::CcdIk {
            root: JointId::from_raw(0),
            end: JointId::from_raw(2),
            target: Vec3::X,
            weight: Clamped01::ONE,
        }));
        assert!(request(&ccd, &local, &rig).admit().is_ok());
        // Out-of-range effector (raw insert bypasses the facade).
        let mut out = stack.clone();
        out.effectors[0] = Effector::TwoBone(TwoBoneIk {
            root: JointId::from_raw(0),
            mid: JointId::from_raw(1),
            end: JointId::from_raw(9),
            target: Vec3::X,
            weight: Clamped01::ONE,
        });
        assert_eq!(
            request(&out, &local, &rig).admit(),
            Err(IkGpuFallback::EffectorOutOfRange)
        );
        // Ragdoll, palette.
        let mut req = request(&stack, &local, &rig);
        req.ragdoll = true;
        assert_eq!(req.admit(), Err(IkGpuFallback::Ragdoll));
        // A live ragdoll whose blend records are staged is admitted: the
        // kernel blends it before FK and the palette write.
        req.ragdoll_gpu = true;
        assert!(req.admit().is_ok());
        // Node-bound tracks are admitted (#532): the pass derives the node
        // poses from the solved joints instead of reading them back.
        let mut bound = local.clone();
        bound.node_tracks = true;
        bound.nodes.push(IkNodeTrack {
            joint: JointId::from_raw(1),
            node: ornis_core::Entity::new(7),
            translation: true,
            rotation: true,
            scale: false,
        });
        assert!(request(&stack, &bound, &rig).admit().is_ok());
        let mut req = request(&stack, &bound, &rig);
        req.retargeted = true;
        assert!(req.admit().is_ok());
        let mut req = request(&stack, &local, &rig);
        req.palette_fits = false;
        assert_eq!(req.admit(), Err(IkGpuFallback::NoPalette));
        // The Display of each reason is non-empty (thiserror contract).
        for reason in [
            IkGpuFallback::ModeCpu,
            IkGpuFallback::NoStack,
            IkGpuFallback::NoPose,
            IkGpuFallback::Ragdoll,
            IkGpuFallback::NoPalette,
        ] {
            assert!(!reason.to_string().is_empty());
        }
    }

    #[test]
    fn skeleton_packing_rejects_inadmissible_topologies() {
        let mut words = vec![7u32];
        assert_eq!(
            pack_ik_skeleton(&skeleton(0), &mut words),
            Err(IkGpuFallback::EmptySkeleton)
        );
        assert!(words.is_empty(), "no partial record");
        let big = skeleton(crate::JointLimit::GPU.index() + 1);
        assert!(matches!(
            pack_ik_skeleton(&big, &mut words),
            Err(IkGpuFallback::OverLimit { .. })
        ));
        let mut unordered = skeleton(2);
        unordered.parents = std::sync::Arc::from(vec![Some(JointId::from_raw(1)), None]);
        assert_eq!(
            pack_ik_skeleton(&unordered, &mut words),
            Err(IkGpuFallback::ParentOrder)
        );
    }

    #[test]
    fn root_meta_packs_the_dispatch_record() {
        let root = Mat4::from_translation(Vec3::X);
        let base = IkBasePullGpu::pack(stack().base.as_ref());
        let meta = IkRootMeta::new(root, 12, 24, 36, 48, 2, 3, 5, base);
        assert_eq!(meta.root, root.to_cols_array_2d());
        assert_eq!(
            (
                meta.locals_offset,
                meta.skeleton_offset,
                meta.models_offset,
                meta.effector_offset,
                meta.effector_count,
                meta.joint_count,
                meta.palette_slot
            ),
            (12, 24, 36, 48, 2, 3, 5)
        );
        assert_eq!(
            (meta.base_joint, meta.base_enabled, meta.base_weight),
            (0, 1, 0.25)
        );
        // The palette slot list is patched at upload time: one solve writes
        // every mesh slot of the root.
        assert_eq!((meta.slot_list_offset, meta.slot_count), (0, 0));
    }

    #[test]
    fn root_model_matrix_prefers_global_then_local() {
        use ornis_assets::scene::TransformDesc;
        use ornis_core::units::UnitQuat;
        use ornis_core::{ComponentStore, Entity, GlobalTransform};
        let entity = Entity::new(1);
        let mut globals = ComponentStore::<GlobalTransform>::default();
        let mut transforms = ComponentStore::<TransformDesc>::default();
        assert_eq!(
            root_model_matrix(Some(&globals), Some(&transforms), entity),
            Mat4::IDENTITY
        );
        let local = TransformDesc {
            translation: Vec3::X,
            rotation: UnitQuat::IDENTITY,
            scale: Vec3::ONE,
        };
        transforms.insert(entity, local.clone());
        assert_eq!(
            root_model_matrix(Some(&globals), Some(&transforms), entity),
            Mat4::from_translation(Vec3::X)
        );
        globals.insert(
            entity,
            GlobalTransform::from_local(ornis_core::Transform::from_translation(Vec3::Y)),
        );
        assert_eq!(
            root_model_matrix(Some(&globals), Some(&transforms), entity),
            Mat4::from_translation(Vec3::Y)
        );
    }
}
