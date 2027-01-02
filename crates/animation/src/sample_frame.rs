//! Remembers the sample scene packed for the current sample pass.
//!
//! The skip check runs while the sample pass holds blend and inertia write
//! locks, so it must not pack again. Extraction reuses that scene when the
//! playback inputs still match, and packs again when a later change, such as
//! a re-armed inertia capture, would change the verdict.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use ornis_core::{ComponentStore, Entity, SmartStore};

use crate::sample_pack::{SampleRootSlice, SampleScene};
use crate::{
    ClipId, SkelFade, SkelInertia, SkelLayerStack, SkelPlayer, SkelTree, SkelTreePlayer, Skeleton,
};

/// Slices handle of the cached lookup and the lookup itself.
type PackedRootsCache = (Arc<[SampleRootSlice]>, Rc<PackedRoots>);

thread_local! {
    /// Packed scene of the sample pass running on this thread, plus the packed roots.
    static FRAME_SCENE: RefCell<Option<Rc<FrameScene>>> = const { RefCell::new(None) };
    /// Scene left by the last sample pass, reused by extraction while fresh.
    static EXTRACT_SCENE: RefCell<Option<(usize, Vec<RootStamp>, SampleScene)>> =
        const { RefCell::new(None) };
    /// Packed-root lookup of the last scene slices allocation: a cursor-only
    /// frame reuses the same slices handle, so the lookup is kept instead of
    /// rebuilt from every slice.
    static PACKED_ROOTS: RefCell<Option<PackedRootsCache>> = const { RefCell::new(None) };
}

/// Roots of the packed scene, indexed by entity slot.
///
/// Built once per pack: the skip check asks `contains` for every playing
/// root, so a direct slot lookup keeps it allocation- and hash-free.
pub(crate) struct PackedRoots {
    slots: Vec<Option<(u32, u32)>>,
}

impl PackedRoots {
    fn from_slices(slices: &[SampleRootSlice]) -> Self {
        let max = slices
            .iter()
            .map(|slice| slice.root.entity_id().index())
            .max()
            .unwrap_or(0);
        let mut slots = vec![None; max.saturating_add(1)];
        for slice in slices {
            if let Some(slot) = slots.get_mut(slice.root.entity_id().index()) {
                *slot = Some((slice.root.generation(), slice.joint_offset));
            }
        }
        Self { slots }
    }

    /// Whether `root` is packed in this frame's scene.
    pub(crate) fn contains(&self, root: Entity) -> bool {
        self.offset(root).is_some()
    }

    /// Joint offset of `root` in the sample locals buffer.
    pub(crate) fn offset(&self, root: Entity) -> Option<u32> {
        self.slots
            .get(root.entity_id().index())
            .and_then(|slot| *slot)
            .filter(|(generation, _)| *generation == root.generation())
            .map(|(_, offset)| offset)
    }
}

/// The scene of the running sample pass, with its packed-root lookup.
struct FrameScene {
    key: usize,
    scene: SampleScene,
    packed: Rc<PackedRoots>,
}

/// Playback inputs that change the packed scene.
#[derive(Clone, PartialEq)]
struct RootStamp {
    root: Entity,
    joints: u32,
    clip: Option<ClipId>,
    time_bits: u32,
    fade_clip: Option<ClipId>,
    fade_bits: u32,
    layers: u32,
    tree: bool,
    pending_inertia: bool,
    admitted_gpu: bool,
}

/// Packs the sample scene once and keeps it for the skip checks of this
/// sample pass.
pub(crate) fn remember_sample_scene(store: &SmartStore) {
    let scene = crate::sample_scene::pack_sample_scene_uncached(store);
    let packed = PACKED_ROOTS.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some((slices, packed)) = cache.as_ref()
            && Arc::ptr_eq(slices, &scene.slices)
        {
            return Rc::clone(packed);
        }
        let packed = Rc::new(PackedRoots::from_slices(&scene.slices));
        *cache = Some((Arc::clone(&scene.slices), Rc::clone(&packed)));
        packed
    });
    FRAME_SCENE.with(|slot| {
        *slot.borrow_mut() = Some(Rc::new(FrameScene {
            key: store_key(store),
            scene,
            packed,
        }));
    });
}

/// Packed roots of the sample pass running on this thread, if any.
pub(crate) fn frame_packed(store: &SmartStore) -> Option<Rc<PackedRoots>> {
    FRAME_SCENE.with(|slot| {
        slot.borrow()
            .as_ref()
            .filter(|frame| frame.key == store_key(store))
            .map(|frame| Rc::clone(&frame.packed))
    })
}

/// Ends the sample pass and keeps the scene for extraction.
pub(crate) fn finish_sample_scene(store: &SmartStore) {
    let key = store_key(store);
    let frame = FRAME_SCENE.with(|slot| {
        let mut slot = slot.borrow_mut();
        let frame = slot.take()?;
        (frame.key == key).then_some(frame)
    });
    let Some(frame) = frame else {
        return;
    };
    let scene = Rc::try_unwrap(frame)
        .map(|frame| frame.scene)
        .unwrap_or_else(|frame| frame.scene.clone());
    let stamps = root_stamps(store);
    EXTRACT_SCENE.with(|extract| *extract.borrow_mut() = Some((key, stamps, scene)));
}

/// Scene extraction can reuse, when the playback inputs still match.
///
/// The remembered scene is handed out once: extraction consumes it into the
/// frame upload, so a cursor-only frame moves the scene instead of copying
/// its root records.
pub(crate) fn extract_scene(store: &SmartStore) -> Option<SampleScene> {
    let key = store_key(store);
    EXTRACT_SCENE.with(|slot| {
        let (scene_key, stamps, scene) = slot.borrow_mut().take()?;
        if scene_key != key || !root_stamps_match(store, &stamps) {
            return None;
        }
        Some(scene)
    })
}

/// The scene remembered for `store`, if this thread is inside its sample pass.
pub(crate) fn remembered_scene(store: &SmartStore) -> Option<SampleScene> {
    FRAME_SCENE.with(|slot| {
        slot.borrow()
            .as_ref()
            .filter(|frame| frame.key == store_key(store))
            .map(|frame| frame.scene.clone())
    })
}

/// Whether the remembered scene contains `root`.
pub(crate) fn remembered_packs(store: &SmartStore, root: Entity) -> Option<bool> {
    FRAME_SCENE.with(|slot| {
        slot.borrow()
            .as_ref()
            .filter(|frame| frame.key == store_key(store))
            .map(|frame| frame.packed.contains(root))
    })
}

/// Lanes one root stamp reads, borrowed once per pass.
struct StampLanes<'a> {
    players: Option<&'a ornis_core::ComponentStore<SkelPlayer>>,
    fades: Option<&'a ornis_core::ComponentStore<SkelFade>>,
    layers: Option<&'a ornis_core::ComponentStore<SkelLayerStack>>,
    tree_players: Option<&'a ornis_core::ComponentStore<SkelTreePlayer>>,
    trees: Option<&'a ornis_core::ColdComponentStore<SkelTree>>,
    inertias: Option<&'a ornis_core::ComponentStore<SkelInertia>>,
    modes: Option<&'a ornis_core::ComponentStore<crate::SampleMode>>,
}

impl StampLanes<'_> {
    fn stamp_with_joints(&self, root: Entity, joints: u32) -> RootStamp {
        let player = self.players.and_then(|lane| lane.get(root));
        let fade = self.fades.and_then(|lane| lane.get(root));
        RootStamp {
            root,
            joints,
            clip: player.map(|player| player.clip),
            time_bits: player
                .map(|player| player.time.get().to_bits())
                .unwrap_or(0),
            fade_clip: fade.map(|fade| fade.from.clip),
            fade_bits: fade.map(|fade| fade.elapsed.get().to_bits()).unwrap_or(0),
            layers: self
                .layers
                .and_then(|lane| lane.get(root))
                .map(|stack| stack.layers.len() as u32)
                .unwrap_or(0),
            tree: self
                .tree_players
                .is_some_and(|lane| lane.get(root).is_some())
                || self.trees.is_some_and(|lane| lane.get(root).is_some()),
            pending_inertia: self
                .inertias
                .and_then(|lane| lane.get(root))
                .is_some_and(SkelInertia::pending),
            admitted_gpu: self
                .modes
                .and_then(|lane| lane.get(root))
                .is_some_and(|mode| mode.is_gpu()),
        }
    }
}

/// Runs `visit` with the stamp lanes of `store` and its skeleton lane.
///
/// Returns `None` when the store has no skeleton lane; both stamp walks treat
/// that as an empty skeleton set.
fn with_stamp_lanes<R>(
    store: &SmartStore,
    visit: impl FnOnce(&ComponentStore<Skeleton>, &StampLanes<'_>) -> R,
) -> Option<R> {
    let skeletons = store.read_lane::<Skeleton>()?;
    let players = store.read_lane::<SkelPlayer>();
    let fades = store.read_lane::<SkelFade>();
    let layers = store.read_lane::<SkelLayerStack>();
    let tree_players = store.read_lane::<SkelTreePlayer>();
    let trees = store.read_cold_lane::<SkelTree>();
    let inertias = store.read_lane::<SkelInertia>();
    let modes = store.read_lane::<crate::SampleMode>();
    let lanes = StampLanes {
        players: players.as_deref().filter(|lane| !lane.is_empty()),
        fades: fades.as_deref().filter(|lane| !lane.is_empty()),
        layers: layers.as_deref().filter(|lane| !lane.is_empty()),
        tree_players: tree_players.as_deref().filter(|lane| !lane.is_empty()),
        trees: trees.as_deref().filter(|lane| !lane.is_empty()),
        inertias: inertias.as_deref().filter(|lane| !lane.is_empty()),
        modes: modes.as_deref().filter(|lane| !lane.is_empty()),
    };
    Some(visit(&skeletons, &lanes))
}

fn root_stamps(store: &SmartStore) -> Vec<RootStamp> {
    with_stamp_lanes(store, |skeletons, lanes| {
        skeletons
            .entities
            .iter()
            .zip(skeletons.data.iter())
            .map(|(&root, skeleton)| lanes.stamp_with_joints(root, skeleton.joint_count() as u32))
            .collect()
    })
    .unwrap_or_default()
}

fn root_stamps_match(store: &SmartStore, expected: &[RootStamp]) -> bool {
    with_stamp_lanes(store, |skeletons, lanes| {
        if skeletons.entities.len() != expected.len() {
            return false;
        }
        skeletons
            .entities
            .iter()
            .zip(skeletons.data.iter())
            .zip(expected.iter())
            .all(|((&root, skeleton), stamp)| {
                lanes.stamp_with_joints(root, skeleton.joint_count() as u32) == *stamp
            })
    })
    .unwrap_or(expected.is_empty())
}

fn store_key(store: &SmartStore) -> usize {
    std::ptr::from_ref(store) as usize
}
