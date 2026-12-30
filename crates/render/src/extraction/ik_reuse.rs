//! Reuses a crowd root's static IK blocks across frames.
//!
//! A root with no effectors, no node records and no ragdoll keeps the same
//! skeleton words. The next frame refreshes only the local pose and the root
//! matrix. Roots with IK, nodes or a ragdoll are packed again.

use std::cell::RefCell;
use std::collections::HashMap;

use ornis_animation::{IkLocalPose, IkStack, Skeleton, pack_ik_joint_locals, root_model_matrix};
use ornis_assets::scene::TransformDesc;
use ornis_core::{Entity, GlobalTransform, SmartStore};

thread_local! {
    static CACHE: RefCell<HashMap<Entity, crate::ik::IkEntry>> = RefCell::new(HashMap::new());
}

/// Returns a refreshed copy of last frame's static entry, when this root still
/// has no effectors, nodes or ragdoll.
pub(super) fn reuse_static(
    store: &SmartStore,
    root: Entity,
    skeleton: &Skeleton,
    stack: &IkStack,
    pose: &IkLocalPose,
    ragdoll_gpu: bool,
) -> Option<crate::ik::IkEntry> {
    if ragdoll_gpu || !stack.effectors.is_empty() || stack.base.is_some() || !pose.nodes.is_empty()
    {
        return None;
    }
    if has_effector_lanes(store, root) {
        return None;
    }
    CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        let entry = cache.get_mut(&root)?;
        if entry.skeleton.len()
            != skeleton.joint_count() * ornis_animation::IK_SKELETON_JOINT_WORDS as usize
            || !entry.effectors.is_empty()
            || !entry.nodes.is_empty()
            || !entry.ragdoll.is_empty()
        {
            return None;
        }
        pack_ik_joint_locals(&pose.locals, &mut entry.locals);
        let globals = store.read_lane::<GlobalTransform>();
        let transforms = store.read_lane::<TransformDesc>();
        let model = root_model_matrix(globals.as_deref(), transforms.as_deref(), root);
        write_root_matrix(&mut entry.roots, model);
        entry.sample_from_gpu = false;
        entry.sample_joint_offset = 0;
        Some(entry.clone())
    })
}

/// Remembers a freshly packed static entry for the next frame.
pub(super) fn remember(root: Entity, entry: &crate::ik::IkEntry) {
    if !entry.effectors.is_empty() || !entry.nodes.is_empty() || !entry.ragdoll.is_empty() {
        CACHE.with(|cache| {
            cache.borrow_mut().remove(&root);
        });
        return;
    }
    CACHE.with(|cache| {
        cache.borrow_mut().insert(root, entry.clone());
    });
}

fn has_effector_lanes(store: &SmartStore, root: Entity) -> bool {
    store
        .read_lane::<ornis_animation::JointLimits>()
        .is_some_and(|lane| lane.get(root).is_some())
        || store
            .read_lane::<ornis_animation::SpineCurves>()
            .is_some_and(|lane| lane.get(root).is_some())
}

fn write_root_matrix(roots: &mut [u32], model: glam::Mat4) {
    let cols = model.to_cols_array();
    let words: &[u32] = bytemuck::cast_slice(&cols);
    if roots.len() >= words.len() {
        roots[..words.len()].copy_from_slice(words);
    }
}
