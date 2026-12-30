//! Reuses a crowd root's static IK blocks across frames.
//!
//! A root with no effectors, no node records and no ragdoll keeps the same
//! skeleton words. The next frame refreshes the local pose and the root
//! matrix only when they changed, and hands out the same shared entry.

use std::cell::RefCell;
use std::collections::HashMap;

use ornis_animation::{IkLocalPose, IkStack, Skeleton, pack_ik_joint_locals, root_model_matrix};
use ornis_assets::scene::TransformDesc;
use ornis_core::{Entity, GlobalTransform, SmartStore};

thread_local! {
    static CACHE: RefCell<HashMap<Entity, crate::ik::Shared<crate::ik::IkEntry>>> =
        RefCell::new(HashMap::new());
    static SCRATCH: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
}

/// Lane guards reused while sampled crowd roots are restaged.
pub(super) struct SampledLanes<'a> {
    skeletons: Option<std::sync::RwLockReadGuard<'a, ornis_core::ComponentStore<Skeleton>>>,
    stacks: Option<std::sync::RwLockReadGuard<'a, ornis_core::ComponentStore<IkStack>>>,
    poses: Option<std::sync::RwLockReadGuard<'a, ornis_core::ComponentStore<IkLocalPose>>>,
    ragdolls: Option<
        std::sync::RwLockReadGuard<'a, ornis_core::ComponentStore<ornis_animation::RagdollBlend>>,
    >,
    limits: Option<
        std::sync::RwLockReadGuard<'a, ornis_core::ComponentStore<ornis_animation::JointLimits>>,
    >,
    curves: Option<
        std::sync::RwLockReadGuard<'a, ornis_core::ComponentStore<ornis_animation::SpineCurves>>,
    >,
    globals: Option<std::sync::RwLockReadGuard<'a, ornis_core::ComponentStore<GlobalTransform>>>,
    transforms: Option<std::sync::RwLockReadGuard<'a, ornis_core::ComponentStore<TransformDesc>>>,
}

impl<'a> SampledLanes<'a> {
    /// Reads the lanes a sampled-root reuse checks.
    pub(super) fn read(store: &'a SmartStore) -> Self {
        Self {
            skeletons: store.read_lane::<Skeleton>(),
            stacks: store.read_lane::<IkStack>(),
            poses: store.read_lane::<IkLocalPose>(),
            ragdolls: store.read_lane::<ornis_animation::RagdollBlend>(),
            limits: store.read_lane::<ornis_animation::JointLimits>(),
            curves: store.read_lane::<ornis_animation::SpineCurves>(),
            globals: store.read_lane::<GlobalTransform>(),
            transforms: store.read_lane::<TransformDesc>(),
        }
    }
}

/// Reuses a sampled crowd root without rebuilding its IK admission inputs.
///
/// The sample pass owns this root's locals, so the cached entry keeps last
/// frame's local words and only the sample offset is written.
pub(super) fn reuse_sampled(
    lanes: &SampledLanes<'_>,
    root: Entity,
    joint_offset: u32,
) -> Option<crate::ik::Shared<crate::ik::IkEntry>> {
    let skeleton = lanes.skeletons.as_ref()?.get(root)?;
    let empty = IkStack {
        effectors: Vec::new(),
        base: None,
    };
    let stack = lanes
        .stacks
        .as_ref()
        .and_then(|lane| lane.get(root))
        .unwrap_or(&empty);
    let pose = lanes.poses.as_ref()?.get(root)?;
    if lanes
        .ragdolls
        .as_ref()
        .and_then(|lane| lane.get(root))
        .is_some_and(|blend| blend.weights.iter().any(|weight| weight.get() > 0.0))
    {
        return None;
    }
    if !stack.effectors.is_empty() || stack.base.is_some() || !pose.nodes.is_empty() {
        return None;
    }
    if lanes
        .limits
        .as_ref()
        .is_some_and(|lane| lane.get(root).is_some())
        || lanes
            .curves
            .as_ref()
            .is_some_and(|lane| lane.get(root).is_some())
    {
        return None;
    }
    CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        let shared = cache.get_mut(&root)?;
        {
            let entry = crate::ik::Shared::make_mut(shared);
            if entry.skeleton.len()
                != skeleton.joint_count() * ornis_animation::IK_SKELETON_JOINT_WORDS as usize
                || !entry.effectors.is_empty()
                || !entry.nodes.is_empty()
                || !entry.ragdoll.is_empty()
            {
                return None;
            }
            entry.sample_from_gpu = true;
            entry.sample_joint_offset = joint_offset;
            let model =
                root_model_matrix(lanes.globals.as_deref(), lanes.transforms.as_deref(), root);
            write_root_matrix(&mut entry.roots, model);
        }
        Some(crate::ik::Shared::clone(shared))
    })
}

/// Writes the sample offset onto the cached entry while this cache holds it.
pub(super) fn stamp_sample(root: Entity, joint_offset: u32) {
    stamp_cached(root, joint_offset);
}

fn stamp_cached(root: Entity, joint_offset: u32) {
    CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        let Some(shared) = cache.get_mut(&root) else {
            return;
        };
        let entry = crate::ik::Shared::make_mut(shared);
        entry.sample_from_gpu = true;
        entry.sample_joint_offset = joint_offset;
    });
}

/// Returns last frame's static entry, refreshed when the pose or root moved.
pub(super) fn reuse_static(
    store: &SmartStore,
    root: Entity,
    skeleton: &Skeleton,
    stack: &IkStack,
    pose: &IkLocalPose,
    ragdoll_gpu: bool,
) -> Option<crate::ik::Shared<crate::ik::IkEntry>> {
    if ragdoll_gpu || !stack.effectors.is_empty() || stack.base.is_some() || !pose.nodes.is_empty()
    {
        return None;
    }
    if has_effector_lanes(store, root) {
        return None;
    }
    CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        let shared = cache.get_mut(&root)?;
        {
            let entry = crate::ik::Shared::make_mut(shared);
            if entry.skeleton.len()
                != skeleton.joint_count() * ornis_animation::IK_SKELETON_JOINT_WORDS as usize
                || !entry.effectors.is_empty()
                || !entry.nodes.is_empty()
                || !entry.ragdoll.is_empty()
            {
                return None;
            }
            refresh_locals(entry, pose);
            let globals = store.read_lane::<GlobalTransform>();
            let transforms = store.read_lane::<TransformDesc>();
            let model = root_model_matrix(globals.as_deref(), transforms.as_deref(), root);
            write_root_matrix(&mut entry.roots, model);
        }
        Some(crate::ik::Shared::clone(shared))
    })
}

/// Remembers a freshly packed static entry for the next frame.
pub(super) fn remember(root: Entity, entry: &crate::ik::Shared<crate::ik::IkEntry>) {
    if !entry.effectors.is_empty() || !entry.nodes.is_empty() || !entry.ragdoll.is_empty() {
        CACHE.with(|cache| {
            cache.borrow_mut().remove(&root);
        });
        return;
    }
    CACHE.with(|cache| {
        cache
            .borrow_mut()
            .insert(root, crate::ik::Shared::clone(entry));
    });
}

fn refresh_locals(entry: &mut crate::ik::IkEntry, pose: &IkLocalPose) {
    SCRATCH.with(|scratch| {
        let mut scratch = scratch.borrow_mut();
        pack_ik_joint_locals(&pose.locals, &mut scratch);
        if scratch.as_slice() != entry.locals.as_slice() {
            entry.locals.clone_from(&scratch);
        }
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
    if roots.len() >= words.len() && roots[..words.len()] != *words {
        roots[..words.len()].copy_from_slice(words);
    }
}
