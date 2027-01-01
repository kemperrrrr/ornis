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

use ornis_animation::{
    IkBasePullGpu, IkGpuRequest, IkLocalPose, IkMode, IkNodeGpu, IkRootMeta, IkStack, JointLimits,
    RagdollBlend, RagdollCompute, RetargetMap, Skeleton, SkinnedMesh, SpineCurves, SpineLut,
    pack_ik_curves, pack_ik_effectors, pack_ik_joint_locals, pack_ik_limits, pack_ik_ragdoll,
    pack_ik_skeleton, root_model_matrix,
};
use ornis_assets::scene::TransformDesc;
use ornis_core::{Entity, SmartStore};

/// Packs one root's GPU-IK inputs, or [`None`] when the root stays on the CPU path.
///
/// `palette_fits` is the [`palette_ready`](super::skinning::palette_ready) verdict of the same entry: the
/// issue's first admission condition (its meshes can render through the GPU
/// skin path). The packed root record carries `palette_slot = 0`; the upload
/// patches the real slot before the compute pass runs.
// qual:allow(complexity, max_cognitive=23) reason: "the staging is one linear pass over the root's blocks; each block is a guard and a pack"
// qual:allow(complexity, max_function_lines=158) reason: "one root's staging: admission and every packed block (locals, skeleton, effectors, limits, curves, ragdoll, node chain, meta) in the kernel's order"
pub(super) fn gpu_ik_entry(
    store: &SmartStore,
    skin: &SkinnedMesh,
    palette_fits: bool,
    sampled: bool,
) -> Option<crate::ik::Shared<crate::ik::IkEntry>> {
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
    let stored_stack = stacks.as_ref().and_then(|lane| lane.get(skin.skeleton));
    // A crowd root has no `IkStack`. GPU sample still needs a palette, so
    // an admitted sample root is staged as an effector-less FK solve.
    let empty_stack = IkStack {
        effectors: Vec::new(),
        base: None,
    };
    let stack = match stored_stack {
        Some(stack) => Some(stack),
        None if sampled => Some(&empty_stack),
        None => None,
    };
    let poses = store.read_lane::<IkLocalPose>();
    let pose = poses.as_ref().and_then(|lane| lane.get(skin.skeleton));
    // A live `RagdollBlend` may only leave the CPU path when the root also
    // opted into the GPU blend (`RagdollCompute::Gpu`) and the records pack:
    // then the compute pass blends the physical pose before FK, exactly like
    // the CPU sample stage does after IK. Without the mode, or with unpackable
    // data, the root stays on the CPU path (the fallback of #381).
    let ragdolls = store.read_lane::<RagdollBlend>();
    let blend = ragdolls.as_ref().and_then(|lane| lane.get(skin.skeleton));
    let ragdoll = blend.is_some_and(|blend| blend.weights.iter().any(|weight| weight.get() > 0.0));
    let ragdoll_gpu = ragdoll
        && store
            .read_lane::<RagdollCompute>()
            .and_then(|lane| lane.get(skin.skeleton).copied())
            .unwrap_or_default()
            .is_gpu();
    let retargeted = store
        .read_cold_lane::<RetargetMap>()
        .is_some_and(|lane| lane.contains(skin.skeleton));
    let request = IkGpuRequest {
        mode,
        stack,
        pose,
        skeleton,
        ragdoll,
        ragdoll_gpu,
        retargeted,
        palette_fits,
    };
    let plan = request.admit().ok()?;
    let stack = stack?;
    let pose = pose?;
    if let Some(entry) =
        super::ik_reuse::reuse_static(store, skin.skeleton, skeleton, stack, pose, ragdoll_gpu)
    {
        return Some(entry);
    }
    let mut entry = crate::ik::IkEntry::default();
    pack_ik_joint_locals(&pose.locals, &mut entry.locals);
    pack_ik_skeleton(skeleton, &mut entry.skeleton).ok()?;
    entry.skeleton_key = crate::ik::SkeletonKey::of(skeleton);
    let effector_count = pack_effector_stream(store, skin.skeleton, stack, &mut entry.effectors);
    let globals = store.read_lane::<ornis_core::GlobalTransform>();
    let transforms = store.read_lane::<TransformDesc>();
    let root = root_model_matrix(globals.as_deref(), transforms.as_deref(), skin.skeleton);
    let base = IkBasePullGpu::pack(stack.base.as_ref());
    if ragdoll_gpu {
        // The kernel indexes one record per joint: a blend out of step with
        // the skeleton cannot be staged (the CPU blend would skip it too).
        let blend = blend?;
        if blend.physical.len() != plan.joints as usize {
            return None;
        }
        if !stage_ragdoll(store, skin.skeleton, plan.joints, blend, &mut entry) {
            return None;
        }
    }
    let mut meta = IkRootMeta::new(root, 0, 0, 0, 0, effector_count, plan.joints, 0, base);
    if ragdoll_gpu {
        meta.ragdoll_enabled = 1;
    }
    // Node-bound tracks (#532): the CPU node write propagates the *node*
    // hierarchy, so pack every ancestor the propagation walks (parent first)
    // with its fallback local. A bound record carries the solved joint and the
    // channels the clip authored; an ancestor only carries its local, exactly
    // like an untouched node. A node without a local `Transform` is skipped,
    // as `publish_local_transforms` skips it.
    let node_locals = store.read_lane::<ornis_core::Transform>();
    let node_parents = store.read_lane::<ornis_core::ChildOf>();
    let node_offset = plan.joints * crate::ik::SCRATCH_JOINT_WORDS + crate::ik::SCRATCH_AIM_WORDS;
    let mut index_of: std::collections::HashMap<Entity, u32> = std::collections::HashMap::new();
    for track in &pose.nodes {
        if node_locals
            .as_ref()
            .is_none_or(|lane| lane.get(track.node).is_none())
        {
            continue;
        }
        // Ancestors of this node, nearest first; the loop stops at a parent
        // the propagation would treat as a root (no `Transform`).
        let mut chain = vec![track.node];
        let mut current = track.node;
        let mut steps = 0usize;
        while steps < ornis_core::HIERARCHY_WALK_LIMIT {
            steps += 1;
            let Some(parent) = node_parents
                .as_ref()
                .and_then(|lane| lane.get(current))
                .map(|link| link.parent())
            else {
                break;
            };
            if index_of.contains_key(&parent) {
                break;
            }
            if node_locals
                .as_ref()
                .is_none_or(|lane| lane.get(parent).is_none())
            {
                break;
            }
            chain.push(parent);
            current = parent;
        }
        for &entity in chain.iter().rev() {
            if index_of.contains_key(&entity) {
                continue;
            }
            let Some(local) = node_locals.as_ref().and_then(|lane| lane.get(entity)) else {
                continue;
            };
            let record_index = index_of.len() as u32;
            index_of.insert(entity, record_index);
            let bound = pose.nodes.iter().find(|track| track.node == entity);
            let parent = node_parents
                .as_ref()
                .and_then(|lane| lane.get(entity))
                .map(|link| link.parent())
                .and_then(|parent| index_of.get(&parent).copied())
                .unwrap_or(ornis_animation::IK_JOINT_NONE);
            let record = IkNodeGpu {
                joint: bound.map_or(ornis_animation::IK_JOINT_NONE, |track| track.joint.as_u32()),
                translation: bound.map_or(0, |track| u32::from(track.translation)),
                rotation: bound.map_or(0, |track| u32::from(track.rotation)),
                scale: bound.map_or(0, |track| u32::from(track.scale)),
                attach_offset: 0,
                attach_count: 0,
                parent,
                _pad: 0,
                fallback_translation: local.translation.extend(0.0).to_array(),
                fallback_rotation: local.rotation.get().to_array(),
                fallback_scale: local.scale.extend(0.0).to_array(),
                global: [0.0; ornis_animation::IK_NODE_GLOBAL_WORDS],
                _tail: [0; ornis_animation::IK_NODE_TAIL_WORDS],
            };
            entry
                .nodes
                .extend_from_slice(bytemuck::cast_slice(std::slice::from_ref(&record)));
            entry.node_entities.push(entity);
        }
    }
    let node_count = (entry.nodes.len() / ornis_animation::IK_NODE_WORDS as usize) as u32;
    meta.node_offset = node_offset;
    meta.node_count = node_count;
    meta.attach_count = 0;
    let words: &[u32] = bytemuck::cast_slice(std::slice::from_ref(&meta));
    entry.roots.extend_from_slice(words);
    entry.scratch_words = node_offset + entry.nodes.len() as u32;
    entry.root_count = 1;
    entry.root = skin.skeleton;
    let entry = crate::ik::Shared::new(entry);
    super::ik_reuse::remember(skin.skeleton, &entry);
    Some(entry)
}

/// Packs one root's CPU ragdoll blend into its IK entry and attaches the
/// root's device pose source when one fits (`docs/ragdoll-design.md` §8.7):
/// a chain that publishes its pose overwrites the packed records GPU→GPU
/// before the solve. Returns `false` when the blend is not packable (the
/// root stays on the CPU path).
fn stage_ragdoll(
    store: &SmartStore,
    root: Entity,
    joints: u32,
    blend: &RagdollBlend,
    entry: &mut crate::ik::IkEntry,
) -> bool {
    if !pack_ik_ragdoll(blend, &mut entry.ragdoll) {
        return false;
    }
    // The source lane is native-only at the store (wgpu handles are `!Send`
    // on wasm); an out-of-step source stays unattached and the CPU-packed
    // blend remains the input.
    #[cfg(not(target_arch = "wasm32"))]
    {
        entry.ragdoll_pose = store
            .read_lane::<crate::ik::RagdollPoseSource>()
            .and_then(|lane| lane.get(root).cloned())
            .filter(|source| source.fits(joints));
    }
    #[cfg(target_arch = "wasm32")]
    let _ = (store, root, joints);
    true
}

/// Packs the effector stream of one root in sample order: the authored stack,
/// then joint limits (§8.10), then spine curves with their optional LUT
/// (§8.11) — the order the CPU sample stage applies them. Returns the packed
/// effector count.
fn pack_effector_stream(
    store: &SmartStore,
    root: Entity,
    stack: &IkStack,
    out: &mut Vec<u32>,
) -> u32 {
    let mut count = pack_ik_effectors(stack, out);
    if let Some(limits) = store
        .read_lane::<JointLimits>()
        .and_then(|lane| lane.get(root).cloned())
    {
        count += pack_ik_limits(&limits, out);
    }
    if let Some(curves) = store
        .read_lane::<SpineCurves>()
        .and_then(|lane| lane.get(root).cloned())
    {
        let lut = store
            .read_lane::<SpineLut>()
            .and_then(|lane| lane.get(root).cloned());
        count += pack_ik_curves(&curves, lut.as_ref(), out);
    }
    count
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
        assert!(gpu_ik_entry(store, &mesh, true, false).is_none());
    }
}
