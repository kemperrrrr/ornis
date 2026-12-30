//! Remembers the sample scene packed for the current sample pass.
//!
//! The skip check runs while the sample pass holds blend and inertia write
//! locks, so it must not pack again. Extraction reuses that scene when the
//! playback inputs still match, and packs again when a later change, such as
//! a re-armed inertia capture, would change the verdict.

use std::cell::RefCell;

use ornis_core::{Entity, SmartStore};

use crate::sample_pack::SampleScene;
use crate::{
    ClipId, SkelFade, SkelInertia, SkelLayerStack, SkelPlayer, SkelTree, SkelTreePlayer, Skeleton,
};

thread_local! {
    /// Packed scene of the sample pass running on this thread, plus the packed roots.
    static FRAME_SCENE: RefCell<Option<(usize, SampleScene, std::collections::HashSet<Entity>)>> =
        const { RefCell::new(None) };
    /// Scene left by the last sample pass, reused by extraction while fresh.
    static EXTRACT_SCENE: RefCell<Option<(usize, Vec<RootStamp>, SampleScene)>> =
        const { RefCell::new(None) };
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
    let packed = scene.slices.iter().map(|slice| slice.root).collect();
    FRAME_SCENE.with(|slot| *slot.borrow_mut() = Some((store_key(store), scene, packed)));
}

/// Ends the sample pass and keeps the scene for extraction.
pub(crate) fn finish_sample_scene(store: &SmartStore) {
    let key = store_key(store);
    FRAME_SCENE.with(|slot| {
        let mut slot = slot.borrow_mut();
        let Some((scene_key, scene, _)) = slot.take() else {
            return;
        };
        if scene_key != key {
            return;
        }
        let stamps = root_stamps(store);
        EXTRACT_SCENE.with(|extract| *extract.borrow_mut() = Some((key, stamps, scene)));
    });
}

/// Scene extraction can reuse, when the playback inputs still match.
pub(crate) fn extract_scene(store: &SmartStore) -> Option<SampleScene> {
    let key = store_key(store);
    EXTRACT_SCENE.with(|slot| {
        let slot = slot.borrow();
        let (scene_key, stamps, scene) = slot.as_ref()?;
        if *scene_key != key || *stamps != root_stamps(store) {
            return None;
        }
        Some(scene.clone())
    })
}

/// The scene remembered for `store`, if this thread is inside its sample pass.
pub(crate) fn remembered_scene(store: &SmartStore) -> Option<SampleScene> {
    FRAME_SCENE.with(|slot| {
        slot.borrow()
            .as_ref()
            .filter(|(key, _, _)| *key == store_key(store))
            .map(|(_, scene, _)| scene.clone())
    })
}

/// Whether the remembered scene contains `root`.
pub(crate) fn remembered_packs(store: &SmartStore, root: Entity) -> Option<bool> {
    FRAME_SCENE.with(|slot| {
        slot.borrow()
            .as_ref()
            .filter(|(key, _, _)| *key == store_key(store))
            .map(|(_, _, packed)| packed.contains(&root))
    })
}

fn root_stamps(store: &SmartStore) -> Vec<RootStamp> {
    let Some(skeletons) = store.read_lane::<Skeleton>() else {
        return Vec::new();
    };
    let players = store.read_lane::<SkelPlayer>();
    let fades = store.read_lane::<SkelFade>();
    let layers = store.read_lane::<SkelLayerStack>();
    let trees = store.read_lane::<SkelTreePlayer>();
    let inertias = store.read_lane::<SkelInertia>();
    let modes = store.read_lane::<crate::SampleMode>();
    let mut stamps = Vec::with_capacity(skeletons.entities.len());
    for &root in &skeletons.entities {
        let player = players.as_ref().and_then(|lane| lane.get(root));
        let fade = fades.as_ref().and_then(|lane| lane.get(root));
        stamps.push(RootStamp {
            root,
            joints: skeletons
                .get(root)
                .map(|skeleton| skeleton.joint_count() as u32)
                .unwrap_or(0),
            clip: player.map(|player| player.clip),
            time_bits: player
                .map(|player| player.time.get().to_bits())
                .unwrap_or(0),
            fade_clip: fade.map(|fade| fade.from.clip),
            fade_bits: fade.map(|fade| fade.elapsed.get().to_bits()).unwrap_or(0),
            layers: layers
                .as_ref()
                .and_then(|lane| lane.get(root))
                .map(|stack| stack.layers.len() as u32)
                .unwrap_or(0),
            tree: trees.as_ref().is_some_and(|lane| lane.get(root).is_some())
                || store
                    .read_cold_lane::<SkelTree>()
                    .is_some_and(|lane| lane.get(root).is_some()),
            pending_inertia: inertias
                .as_ref()
                .and_then(|lane| lane.get(root))
                .is_some_and(SkelInertia::pending),
            admitted_gpu: modes
                .as_ref()
                .and_then(|lane| lane.get(root))
                .is_some_and(|mode| mode.is_gpu()),
        });
    }
    stamps
}

fn store_key(store: &SmartStore) -> usize {
    std::ptr::from_ref(store) as usize
}
