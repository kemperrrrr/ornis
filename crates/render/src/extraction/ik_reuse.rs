// qual:allow(srp, file_length=326) reason: "one crowd-root reuse seam: the sampled lanes, the per-root entry cache and the static refresh share one entry contract"
//! Reuses a crowd root's static IK blocks across frames.
//!
//! A root with no effectors, no node records and no ragdoll keeps the same
//! skeleton words. The next frame refreshes the local pose and the root
//! matrix only when they changed, and hands out the same shared entry.

use std::cell::{Cell, RefCell};

use ornis_animation::{
    IK_JOINT_NONE, IK_SKELETON_JOINT_WORDS, IkLocalPose, IkStack, JointPose, Skeleton, SkinnedMesh,
    pack_ik_joint_locals, root_model_matrix,
};
use ornis_assets::scene::TransformDesc;
use ornis_core::{Entity, GlobalTransform, SmartStore};

/// Dense per-root IK entry cache indexed by skeleton root slot.
#[derive(Default)]
struct ReuseCache {
    slots: Vec<Option<(Entity, crate::ik::Shared<crate::ik::IkEntry>)>>,
    live: usize,
}

impl ReuseCache {
    fn get_mut(&mut self, root: Entity) -> Option<&mut crate::ik::Shared<crate::ik::IkEntry>> {
        self.slots
            .get_mut(root.entity_id().index())?
            .as_mut()
            .filter(|(owner, _)| *owner == root)
            .map(|(_, shared)| shared)
    }

    fn insert(&mut self, root: Entity, entry: crate::ik::Shared<crate::ik::IkEntry>) {
        let id = root.entity_id().index();
        if self.slots.len() <= id {
            self.slots.resize_with(id + 1, || None);
        }
        if self.slots[id].is_none() {
            self.live += 1;
        }
        self.slots[id] = Some((root, entry));
    }

    fn remove(&mut self, root: Entity) {
        let id = root.entity_id().index();
        if let Some(slot) = self.slots.get_mut(id)
            && slot.as_ref().is_some_and(|(owner, _)| *owner == root)
        {
            *slot = None;
            self.live -= 1;
        }
    }
}

thread_local! {
    static CACHE: RefCell<ReuseCache> = RefCell::new(ReuseCache::default());
    static SCRATCH: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
    static PRUNE_TICK: Cell<u32> = const { Cell::new(0) };
}

/// Frames between sweeps that drop cache entries of deleted entities.
const PRUNE_EVERY: u32 = 64;

/// Lane guards reused while sampled crowd roots are restaged.
pub(super) struct SampledLanes<'a> {
    skeletons: Option<std::sync::RwLockReadGuard<'a, ornis_core::ComponentStore<Skeleton>>>,
    joint_poses: Option<std::sync::RwLockReadGuard<'a, ornis_core::ComponentStore<JointPose>>>,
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
    /// Reads the lanes a sampled-root reuse checks. Empty lanes are dropped:
    /// they hold no record for any root, so every lookup against them is a
    /// guaranteed miss.
    pub(super) fn read(store: &'a SmartStore) -> Self {
        Self {
            skeletons: store
                .read_lane::<Skeleton>()
                .filter(|lane| !lane.is_empty()),
            joint_poses: store
                .read_lane::<JointPose>()
                .filter(|lane| !lane.is_empty()),
            stacks: store.read_lane::<IkStack>().filter(|lane| !lane.is_empty()),
            poses: store
                .read_lane::<IkLocalPose>()
                .filter(|lane| !lane.is_empty()),
            ragdolls: store
                .read_lane::<ornis_animation::RagdollBlend>()
                .filter(|lane| !lane.is_empty()),
            limits: store
                .read_lane::<ornis_animation::JointLimits>()
                .filter(|lane| !lane.is_empty()),
            curves: store
                .read_lane::<ornis_animation::SpineCurves>()
                .filter(|lane| !lane.is_empty()),
            globals: store
                .read_lane::<GlobalTransform>()
                .filter(|lane| !lane.is_empty()),
            transforms: store
                .read_lane::<TransformDesc>()
                .filter(|lane| !lane.is_empty()),
        }
    }

    /// Whether `mesh`'s skeleton lanes are ready for a GPU palette at all:
    /// skeleton present and valid, pose fresh, every joint index inside it.
    /// Returns the validated skeleton so the caller does not look it up
    /// again.
    ///
    /// Same verdict as [`super::skinning::palette_ready`] without re-locking
    /// the lanes the extraction walk already holds.
    pub(super) fn palette_ready(&self, mesh: &SkinnedMesh) -> Option<&Skeleton> {
        let skeleton = self.skeletons.as_ref()?.get(mesh.skeleton)?;
        let count = skeleton.validate().ok()?;
        let pose = self.joint_poses.as_ref()?.get(mesh.skeleton)?;
        if pose.matrices.len() != count {
            return None;
        }
        if mesh
            .joints
            .iter()
            .flatten()
            .any(|index| (*index as usize) >= count)
        {
            return None;
        }
        Some(skeleton)
    }

    /// Drops cached entries whose skeleton root no longer exists.
    pub(super) fn retain_live(&self) {
        let live = self
            .skeletons
            .as_ref()
            .map_or(0, |lane| lane.entities.len());
        let due = PRUNE_TICK.with(|tick| {
            let next = tick.get().wrapping_add(1);
            tick.set(next);
            next % PRUNE_EVERY == 0
        });
        if !due && CACHE.with(|cache| cache.borrow().live) <= live {
            return;
        }
        CACHE.with(|cache| {
            let mut cache = cache.borrow_mut();
            let mut alive = 0;
            for slot in cache.slots.iter_mut() {
                if let Some((root, _)) = slot {
                    if self
                        .skeletons
                        .as_ref()
                        .is_some_and(|lane| lane.get(*root).is_some())
                    {
                        alive += 1;
                    } else {
                        *slot = None;
                    }
                }
            }
            cache.live = alive;
        });
    }
}

/// Reuses a sampled crowd root without rebuilding its IK admission inputs.
///
/// The sample pass owns this root's locals, so the cached entry keeps last
/// frame's local words and only the sample offset is written.
pub(super) fn reuse_sampled(
    lanes: &SampledLanes<'_>,
    skeleton: &Skeleton,
    root: Entity,
    joint_offset: u32,
) -> Option<crate::ik::Shared<crate::ik::IkEntry>> {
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
        let shared = cache.get_mut(root)?;
        {
            let entry = crate::ik::Shared::make_mut(shared);
            if !skeleton_matches(entry, skeleton)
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
        let Some(shared) = cache.get_mut(root) else {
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
        let shared = cache.get_mut(root)?;
        {
            let entry = crate::ik::Shared::make_mut(shared);
            if !skeleton_matches(entry, skeleton)
                || !entry.effectors.is_empty()
                || !entry.nodes.is_empty()
                || !entry.ragdoll.is_empty()
            {
                return None;
            }
            refresh_locals(entry, pose);
            entry.sample_from_gpu = false;
            entry.sample_joint_offset = 0;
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
            cache.borrow_mut().remove(root);
        });
        return;
    }
    CACHE.with(|cache| {
        cache
            .borrow_mut()
            .insert(root, crate::ik::Shared::clone(entry));
    });
}

fn skeleton_matches(entry: &mut crate::ik::IkEntry, skeleton: &Skeleton) -> bool {
    let joints = skeleton.joint_count();
    let stride = IK_SKELETON_JOINT_WORDS as usize;
    if entry.skeleton.len() != joints.saturating_mul(stride) {
        return false;
    }
    let key = crate::ik::SkeletonKey::of(skeleton);
    if entry.skeleton_key == key {
        return true;
    }
    if skeleton.parents.len() != joints || skeleton.inverse_bind.len() != joints {
        return false;
    }
    let matches = skeleton
        .parents
        .iter()
        .zip(skeleton.inverse_bind.iter())
        .enumerate()
        .all(|(joint, (parent, inverse))| {
            let record = &entry.skeleton[joint * stride..(joint + 1) * stride];
            let parent_word = parent.map_or(IK_JOINT_NONE, |id| id.as_u32());
            if record[0] != parent_word {
                return false;
            }
            let columns = inverse.to_cols_array();
            record[4..]
                .iter()
                .zip(columns)
                .all(|(word, value)| *word == value.to_bits())
        });
    if matches {
        entry.skeleton_key = key;
    }
    matches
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

#[cfg(test)]
mod tests {
    use super::*;
    use ornis_animation::{JointId, JointTrs, pack_ik_skeleton};

    fn changed_bind() -> glam::Mat4 {
        glam::Mat4::from_translation(glam::Vec3::Y)
    }

    fn sample_skeleton(inverse_bind: glam::Mat4) -> Skeleton {
        Skeleton::new(
            vec![None, Some(JointId::from_raw(0))],
            vec![glam::Mat4::IDENTITY, inverse_bind],
            vec!["root".to_string(), "child".to_string()],
        )
        .with_rest(vec![JointTrs::IDENTITY; 2])
    }

    fn remember_packed(root: Entity, skeleton: &Skeleton) {
        let mut entry = crate::ik::IkEntry::default();
        pack_ik_skeleton(skeleton, &mut entry.skeleton).expect("skeleton");
        entry.skeleton_key = crate::ik::SkeletonKey::of(skeleton);
        remember(root, &crate::ik::Shared::new(entry));
    }

    /// Seeds two cached roots whose original skeleton is then dropped.
    fn seeded() -> (SmartStore, Entity, Entity) {
        let mut store = SmartStore::new();
        let static_root = store.create_entity();
        let sampled_root = store.create_entity();
        let skeleton = sample_skeleton(glam::Mat4::IDENTITY);
        for root in [static_root, sampled_root] {
            store.insert(root, skeleton.clone());
            store.insert(root, IkLocalPose::default());
            remember_packed(root, &skeleton);
        }
        (store, static_root, sampled_root)
    }

    fn empty_stack() -> IkStack {
        IkStack {
            effectors: Vec::new(),
            base: None,
        }
    }

    /// Dropping the original skeleton before replacing it must not let a
    /// reused array address keep stale packed skeleton words in either cache.
    #[test]
    fn dropped_skeleton_repacks_static_and_sampled_entries() {
        let (mut store, static_root, sampled_root) = seeded();
        let stack = empty_stack();
        let pose = IkLocalPose::default();
        let replacement = sample_skeleton(changed_bind());
        store.insert(static_root, replacement.clone());
        store.insert(sampled_root, replacement.clone());
        assert!(
            reuse_static(&store, static_root, &replacement, &stack, &pose, false).is_none(),
            "static reuse must repack a replaced skeleton"
        );
        let lanes = SampledLanes::read(&store);
        assert!(
            reuse_sampled(&lanes, &replacement, sampled_root, 0).is_none(),
            "sampled reuse must repack a replaced skeleton"
        );
    }

    /// `Arc::make_mut` on a unique skeleton array must also invalidate both
    /// caches instead of mutating behind the skeleton key's back.
    #[test]
    fn in_place_make_mut_repacks_static_and_sampled_entries() {
        let (store, static_root, sampled_root) = seeded();
        let stack = empty_stack();
        let pose = IkLocalPose::default();
        for root in [static_root, sampled_root] {
            let mut lane = store.write_lane::<Skeleton>().expect("skeleton lane");
            let stored = lane.get_mut(root).expect("skeleton");
            std::sync::Arc::make_mut(&mut stored.inverse_bind)[1] = changed_bind();
        }
        let lanes = SampledLanes::read(&store);
        for root in [static_root, sampled_root] {
            let skeleton = lanes
                .skeletons
                .as_ref()
                .expect("skeleton lane")
                .get(root)
                .expect("skeleton")
                .clone();
            assert!(
                reuse_static(&store, root, &skeleton, &stack, &pose, false).is_none(),
                "static reuse must repack an in-place mutated skeleton"
            );
            assert!(
                reuse_sampled(&lanes, &skeleton, root, 0).is_none(),
                "sampled reuse must repack an in-place mutated skeleton"
            );
        }
    }
}
