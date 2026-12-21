//! GPU-IK staging: packs one skeleton root's pre-IK inputs for the render
//! compute pass (issue #381).
//!
//! The CPU reference and the record contract live in `ornis-animation`
//! (`ik_gpu`); the pass itself is [`crate::ik`]. This module is the
//! extraction seam: it reads the ECS lanes, asks
//! [`IkGpuRequest::admit`](ornis_animation::IkGpuRequest::admit) whether the
//! root may run on the GPU at all, and packs the word blocks the kernel
//! reads. Any failure returns [`None`] and the entry stays on the CPU path,
//! whole.

use ornis_animation::{Skeleton, SkinnedMesh};
use ornis_assets::scene::TransformDesc;
use ornis_core::SmartStore;

use super::skinning::palette_ready;

/// Packs one root's GPU-IK inputs, or [`None`] when the root stays on the CPU
/// path (mode off, failed admission, missing lanes, packing refusal).
///
/// `palette_fits` is the [`palette_ready`] verdict of the same entry: the
/// issue's first admission condition (its meshes can render through the GPU
/// skin path). The packed root record carries `palette_slot = 0`; the upload
/// patches the real slot before the compute pass runs.
pub(super) fn gpu_ik_entry(
    store: &SmartStore,
    skin: &SkinnedMesh,
    palette_fits: bool,
) -> Option<crate::ik::IkEntry> {
    use ornis_animation::{
        IkBasePullGpu, IkGpuRequest, IkLocalPose, IkMode, IkRootMeta, IkStack, JointLimits,
        RagdollBlend, RetargetMap, SpineCurves, SpineLut, pack_ik_curves, pack_ik_effectors,
        pack_ik_joint_locals, pack_ik_limits, pack_ik_skeleton, root_model_matrix,
    };
    let skeletons = store.read_lane::<Skeleton>()?;
    let skeleton = skeletons.get(skin.skeleton)?;
    let mode = store
        .read_lane::<IkMode>()
        .and_then(|lane| lane.get(skin.skeleton).copied())
        .unwrap_or_default();
    if !mode.is_gpu() {
        return None;
    }
    let stacks = store.read_lane::<IkStack>();
    let stack = stacks.as_ref().and_then(|lane| lane.get(skin.skeleton));
    let poses = store.read_lane::<IkLocalPose>();
    let pose = poses.as_ref().and_then(|lane| lane.get(skin.skeleton));
    // A blend whose weights are all zero (`RagdollMode::Animated`) does not
    // pose anything: #381 admits it. Any live weight consumes the post-IK
    // rotations and blends after IK.
    let ragdoll = store.read_lane::<RagdollBlend>().is_some_and(|lane| {
        lane.get(skin.skeleton)
            .is_some_and(|blend| blend.weights.iter().any(|weight| weight.get() > 0.0))
    });
    let retargeted = store
        .read_cold_lane::<RetargetMap>()
        .is_some_and(|lane| lane.contains(skin.skeleton));
    let request = IkGpuRequest {
        mode,
        stack,
        pose,
        skeleton,
        ragdoll,
        retargeted,
        palette_fits,
    };
    let plan = request.admit().ok()?;
    let stack = stack?;
    let pose = pose?;
    let mut entry = crate::ik::IkEntry::default();
    pack_ik_joint_locals(&pose.locals, &mut entry.locals);
    pack_ik_skeleton(skeleton, &mut entry.skeleton).ok()?;
    let mut effector_count = pack_ik_effectors(stack, &mut entry.effectors);
    // §8.10: limits follow the stack in the same record stream, so the GPU
    // applies them after every effector exactly like the sample stage.
    if let Some(limits) = store
        .read_lane::<JointLimits>()
        .and_then(|lane| lane.get(skin.skeleton).cloned())
    {
        effector_count += pack_ik_limits(&limits, &mut entry.effectors);
    }
    // §8.11: curves (and their optional table) follow the limits, the same
    // order the sample stage applies them in.
    if let Some(curves) = store
        .read_lane::<SpineCurves>()
        .and_then(|lane| lane.get(skin.skeleton).cloned())
    {
        let lut = store
            .read_lane::<SpineLut>()
            .and_then(|lane| lane.get(skin.skeleton).cloned());
        effector_count += pack_ik_curves(&curves, lut.as_ref(), &mut entry.effectors);
    }
    let globals = store.read_lane::<ornis_core::GlobalTransform>();
    let transforms = store.read_lane::<TransformDesc>();
    let root = root_model_matrix(globals.as_deref(), transforms.as_deref(), skin.skeleton);
    let base = IkBasePullGpu::pack(stack.base.as_ref());
    let meta = IkRootMeta::new(root, 0, 0, 0, 0, effector_count, plan.joints, 0, base);
    let words: &[u32] = bytemuck::cast_slice(std::slice::from_ref(&meta));
    entry.roots.extend_from_slice(words);
    entry.scratch_words =
        plan.joints * crate::ik::SCRATCH_JOINT_WORDS + crate::ik::SCRATCH_AIM_WORDS;
    entry.root_count = 1;
    entry.root = skin.skeleton;
    Some(entry)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_root_without_gpu_mode_is_not_staged() {
        use ornis_animation::{JointPose, Skeleton, SkinnedMesh};
        use ornis_core::Engine;
        let mut engine = Engine::new();
        let store = engine.world_mut().store_mut().expect("store");
        store.register::<Skeleton>();
        store.register::<JointPose>();
        store.register::<SkinnedMesh>();
        let root = store.create_entity();
        store.insert(
            root,
            Skeleton::new(vec![None], vec![glam::Mat4::IDENTITY], vec!["root".into()]),
        );
        store.insert(root, JointPose::identity(1));
        let mesh = SkinnedMesh::new(
            root,
            vec![[0, 0, 0, 0]],
            vec![[1.0, 0.0, 0.0, 0.0]],
            vec![[0.0, 0.0, 0.0]],
            vec![[0.0, 0.0, 1.0]],
            vec![[0.0, 0.0]],
            vec![0, 0, 0],
        );
        assert!(gpu_ik_entry(store, &mesh, true).is_none());
    }
}
