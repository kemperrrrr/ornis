//! GPU clip/layer/tree sample contract (issue #636): the opt-in mode, the
//! flat `#[repr(C)]` tables a compute pass reads, and the admission gate.
//!
//! The CPU path ([`crate::run_skel_sample`]) stays the reference. The GPU
//! path samples the same clips, crossfades, masked layers, inertialization
//! and [`crate::SkelTree`] into the pre-IK [`crate::IkLocalPose`] locals
//! and the pre-blend [`crate::RagdollBlend::anim_rotations`] targets, so
//! this module owns only the *data contract*:
//!
//! - [`SampleMode`] (a hot lane on the skeleton root, [`SampleMode::Cpu`]
//!   by default) says which path the root requested;
//! - the record types are the word layouts of the storage buffers;
//! - [`SampleGpuRequest::admit`] decides whether a root may run on the
//!   GPU, with [`SampleGpuFallback`] naming the first violated condition.
//!
//! Every record is `#[repr(C)]` + [`bytemuck::Pod`]. Packing never
//! truncates: an inadmissible skeleton is rejected, the same "verdict, not
//! clipping" rule as [`crate::IkGpuRequest::admit`].
//!
//! Boundary left on the CPU (documented, not a silent drop):
//! - retarget maps stay a CPU fallback (the GPU kernel samples source
//!   joints as authored);
//! - `match_motion` stays a host query that picks a frame;
//! - clip events stay cursor crossings on the host, so the frame never
//!   reads a pose back to fire them;
//! - tree parameters, machine/switch transitions and cursor clocks stay
//!   on the host as a compact per-root descriptor.

use crate::{IkMode, JointLimit, RagdollBlend, RagdollCompute, Skeleton, parents_ordered};

/// Marker that the previous frame published this root's GPU sample buffers.
///
/// A live ragdoll keeps one CPU sample until this marker exists, so the
/// first drive tick still has host `anim_rotations`. After that the GPU
/// chain copies the sample buffer and the CPU sampler skips the root.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SampleGpuReady;

/// How a skeleton root's clip/layer/tree sample runs.
///
/// Shaped like [`crate::IkMode`]: `Cpu` is the default and the fallback
/// for every inadmissible root, `Gpu` is an opt-in request that admission
/// may still reject.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum SampleMode {
    /// Host-side `skel_sample` (the reference).
    #[default]
    Cpu,
    /// Compute pass writes the pre-IK pose and `anim_rotations`.
    Gpu,
}

impl SampleMode {
    /// Whether this mode requests the GPU sample pass.
    pub const fn is_gpu(self) -> bool {
        matches!(self, Self::Gpu)
    }
}

/// Words per packed clip header.
pub const SAMPLE_CLIP_WORDS: u32 = 4;
/// Words per packed joint track.
pub const SAMPLE_TRACK_WORDS: u32 = 12;
/// Words per packed `Vec3` key (time, xyz, in-tangent xyz, out-tangent xyz).
pub const SAMPLE_VEC3_KEY_WORDS: u32 = 12;
/// Words per packed quaternion key (time, xyzw, in-tangent, out-tangent).
pub const SAMPLE_QUAT_KEY_WORDS: u32 = 16;
/// Words per packed rest / pose joint (same layout as [`crate::IkJointLocal`]).
pub const SAMPLE_JOINT_WORDS: u32 = 12;
/// Words per packed root playback record.
pub const SAMPLE_ROOT_WORDS: u32 = 32;
/// Words written into a root record before the zero pad.
pub const SAMPLE_ROOT_USED_WORDS: u32 = 21;
/// Words per `anim_rotations` quaternion.
pub const SAMPLE_ANIM_WORDS: u32 = 4;
/// Words per packed overlay layer.
pub const SAMPLE_LAYER_WORDS: u32 = 8;
/// Words per packed tree node.
pub const SAMPLE_NODE_WORDS: u32 = 16;
/// Words per packed tree child (`node`, `weight` bits, pad, pad).
pub const SAMPLE_CHILD_WORDS: u32 = 4;
/// Words of the concatenated library header (bases of every table).
pub const SAMPLE_LIB_HEADER_WORDS: u32 = 16;
/// Header word holding the rest-table base. Clip tables end there.
pub const SAMPLE_LIB_REST_BASE: usize = 4;
/// Sentinel clip index: this root is tree-driven.
pub const SAMPLE_CLIP_NONE: u32 = u32::MAX;
/// Interpolation tag: linear.
pub const SAMPLE_INTERP_LINEAR: u32 = 0;
/// Interpolation tag: step.
pub const SAMPLE_INTERP_STEP: u32 = 1;
/// Interpolation tag: cubic Hermite.
pub const SAMPLE_INTERP_CUBIC: u32 = 2;
/// Tree node kind: clip leaf.
pub const SAMPLE_NODE_CLIP: u32 = 0;
/// Tree node kind: 1-D blend.
pub const SAMPLE_NODE_BLEND1D: u32 = 1;
/// Tree node kind: 2-D lattice blend.
pub const SAMPLE_NODE_BLEND2D: u32 = 2;
/// Tree node kind: freeform 2-D blend.
pub const SAMPLE_NODE_FREEFORM: u32 = 3;
/// Tree node kind: state machine.
pub const SAMPLE_NODE_MACHINE: u32 = 4;
/// Tree node kind: switch.
pub const SAMPLE_NODE_SWITCH: u32 = 5;
/// Root flag: a crossfade is in flight.
pub const SAMPLE_FLAG_FADE: u32 = 1;
/// Root flag: inertialization is live.
pub const SAMPLE_FLAG_INERTIA: u32 = 2;
/// Root flag: overlay layers are present.
pub const SAMPLE_FLAG_LAYERS: u32 = 4;
/// Root flag: the root is tree-driven.
pub const SAMPLE_FLAG_TREE: u32 = 8;
/// Cap of overlay layers packed for one root.
pub const SAMPLE_MAX_LAYERS: usize = 16;
/// Cap of tree nodes packed for one root.
pub const SAMPLE_MAX_NODES: usize = 64;

/// Why a root cannot sample clips on the GPU. Any variant keeps the root
/// on the CPU path, whole.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum SampleGpuFallback {
    /// The root did not request the GPU mode ([`SampleMode::Cpu`]).
    #[error("sample mode is cpu")]
    ModeCpu,
    /// GPU sample writes the pre-IK pose the GPU IK pass consumes; without
    /// [`IkMode::Gpu`] the pose would have to come back to the host.
    #[error("ik mode is cpu")]
    IkCpu,
    /// The skeleton has no joints.
    #[error("empty skeleton")]
    EmptySkeleton,
    /// More joints than [`JointLimit::GPU`].
    #[error("skeleton has {count} joints, over the gpu palette limit of {limit}")]
    OverLimit {
        /// Rejected joint count.
        count: u32,
        /// Limit that rejected it.
        limit: u32,
    },
    /// A parent does not precede its child.
    #[error("skeleton parents are not ordered before children")]
    ParentOrder,
    /// The rest table does not match the joint count.
    #[error("rest pose length does not match the skeleton")]
    RestMismatch,
    /// A [`crate::RetargetMap`] sits on the root; GPU sample does not remap joints.
    #[error("retarget map is active on the root")]
    Retarget,
    /// A live ragdoll blend is not staged for the GPU chain.
    #[error("ragdoll blend is active without gpu compute")]
    Ragdoll,
    /// A referenced clip is missing.
    #[error("a referenced clip is missing")]
    MissingClip,
    /// A layer mask is missing or the wrong length.
    #[error("a layer mask is missing or the wrong length")]
    BadMask,
    /// More overlay layers than [`SAMPLE_MAX_LAYERS`].
    #[error("layer stack exceeds the gpu sample cap")]
    LayerCap,
    /// The tree is missing, broken, or larger than [`SAMPLE_MAX_NODES`].
    #[error("animation tree cannot be packed for the gpu")]
    BadTree,
}

/// Admission facts of one skeleton root.
#[derive(Debug, Clone, Copy)]
pub struct SampleGpuRequest<'a> {
    /// Requested sample mode (`Cpu` when the lane is absent).
    pub mode: SampleMode,
    /// Requested IK mode: GPU sample is only useful with GPU IK.
    pub ik_mode: IkMode,
    /// The root's skeleton.
    pub skeleton: &'a Skeleton,
    /// Whether a [`crate::RetargetMap`] sits on the root.
    pub retargeted: bool,
    /// Whether a live [`RagdollBlend`] weight exists.
    pub ragdoll: bool,
    /// Whether that live blend is staged for [`RagdollCompute::Gpu`].
    pub ragdoll_gpu: bool,
    /// Whether every referenced clip is present and packable.
    pub clips_ready: bool,
    /// Whether every overlay mask matches the joint count.
    pub masks_ready: bool,
    /// Overlay layer count.
    pub layers: u32,
    /// Whether the tree (if any) packs.
    pub tree_ready: bool,
    /// Tree node count (`0` when the root is player-driven).
    pub nodes: u32,
}

/// What an admitted root will dispatch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SampleGpuPlan {
    /// Joints the kernel writes.
    pub joints: u32,
}

impl SampleGpuRequest<'_> {
    /// Decides whether this root may sample on the GPU.
    ///
    /// # Errors
    ///
    /// Returns the first violated condition as [`SampleGpuFallback`].
    pub fn admit(&self) -> Result<SampleGpuPlan, SampleGpuFallback> {
        if !self.mode.is_gpu() {
            return Err(SampleGpuFallback::ModeCpu);
        }
        if !self.ik_mode.is_gpu() {
            return Err(SampleGpuFallback::IkCpu);
        }
        let joints = self.skeleton.joint_count();
        if joints == 0 {
            return Err(SampleGpuFallback::EmptySkeleton);
        }
        let limit = JointLimit::GPU.index();
        if joints > limit {
            return Err(SampleGpuFallback::OverLimit {
                count: joints.min(u32::MAX as usize) as u32,
                limit: limit as u32,
            });
        }
        if self.skeleton.rest.len() != joints {
            return Err(SampleGpuFallback::RestMismatch);
        }
        if !parents_ordered(&self.skeleton.parents) {
            return Err(SampleGpuFallback::ParentOrder);
        }
        if self.retargeted {
            return Err(SampleGpuFallback::Retarget);
        }
        if self.ragdoll && !self.ragdoll_gpu {
            return Err(SampleGpuFallback::Ragdoll);
        }
        if !self.clips_ready {
            return Err(SampleGpuFallback::MissingClip);
        }
        if self.layers > SAMPLE_MAX_LAYERS as u32 {
            return Err(SampleGpuFallback::LayerCap);
        }
        if self.layers > 0 && !self.masks_ready {
            return Err(SampleGpuFallback::BadMask);
        }
        if self.nodes > SAMPLE_MAX_NODES as u32 || (self.nodes > 0 && !self.tree_ready) {
            return Err(SampleGpuFallback::BadTree);
        }
        Ok(SampleGpuPlan {
            joints: joints as u32,
        })
    }
}

/// Packed clip library: headers, tracks and keys, uploaded when clips change.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SampleClipLibrary {
    /// Clip headers, [`SAMPLE_CLIP_WORDS`] each.
    pub clips: Vec<u32>,
    /// Joint tracks, [`SAMPLE_TRACK_WORDS`] each.
    pub tracks: Vec<u32>,
    /// Translation and scale keys, [`SAMPLE_VEC3_KEY_WORDS`] each.
    pub vec3_keys: Vec<u32>,
    /// Rotation keys, [`SAMPLE_QUAT_KEY_WORDS`] each.
    pub quat_keys: Vec<u32>,
}

/// Packed per-root playback for one frame: compact cursors, not poses.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SamplePlayback {
    /// Root records, [`SAMPLE_ROOT_WORDS`] each.
    pub roots: Vec<u32>,
    /// Rest poses, [`SAMPLE_JOINT_WORDS`] per joint.
    pub rest: Vec<u32>,
    /// Overlay layers, [`SAMPLE_LAYER_WORDS`] each.
    pub layers: Vec<u32>,
    /// Mask weights, one `f32` word per joint per layer.
    pub masks: Vec<u32>,
    /// Tree nodes, [`SAMPLE_NODE_WORDS`] each.
    pub nodes: Vec<u32>,
    /// Tree children, [`SAMPLE_CHILD_WORDS`] each.
    pub children: Vec<u32>,
    /// Live tree parameters, one `f32` word each.
    pub params: Vec<u32>,
    /// Inertia offsets, [`SAMPLE_JOINT_WORDS`] per joint.
    pub inertia: Vec<u32>,
}

pub use crate::sample_root::{SampleRootPack, flatten_sample_library, pack_sample_root};
pub use crate::sample_tables::{PackedClip, pack_sample_clip, pack_sample_rest};

/// Whether a live ragdoll weight sits on `blend`.
pub fn ragdoll_live(blend: Option<&RagdollBlend>) -> bool {
    blend.is_some_and(|blend| blend.weights.iter().any(|weight| weight.get() > 0.0))
}

/// Whether `compute` stages the GPU blend.
pub fn ragdoll_gpu(compute: Option<RagdollCompute>) -> bool {
    compute.is_some_and(RagdollCompute::is_gpu)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::JointId;
    use glam::Mat4;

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

    fn request<'a>(
        skeleton: &'a Skeleton,
        mode: SampleMode,
        ik_mode: IkMode,
        retargeted: bool,
    ) -> SampleGpuRequest<'a> {
        SampleGpuRequest {
            mode,
            ik_mode,
            skeleton,
            retargeted,
            ragdoll: false,
            ragdoll_gpu: false,
            clips_ready: true,
            masks_ready: true,
            layers: 0,
            tree_ready: true,
            nodes: 0,
        }
    }

    #[test]
    fn default_mode_is_cpu() {
        assert_eq!(SampleMode::default(), SampleMode::Cpu);
        assert!(!SampleMode::Cpu.is_gpu());
        assert!(SampleMode::Gpu.is_gpu());
    }

    #[test]
    fn admit_cpu_mode_falls_back() {
        let skeleton = skeleton(2);
        let request = request(&skeleton, SampleMode::Cpu, IkMode::Gpu, false);
        assert_eq!(request.admit(), Err(SampleGpuFallback::ModeCpu));
    }

    #[test]
    fn admit_gpu_without_ik_falls_back() {
        let skeleton = skeleton(2);
        let request = request(&skeleton, SampleMode::Gpu, IkMode::Cpu, false);
        assert_eq!(request.admit(), Err(SampleGpuFallback::IkCpu));
    }

    #[test]
    fn admit_retarget_falls_back() {
        let skeleton = skeleton(2);
        let request = request(&skeleton, SampleMode::Gpu, IkMode::Gpu, true);
        assert_eq!(request.admit(), Err(SampleGpuFallback::Retarget));
    }
}
