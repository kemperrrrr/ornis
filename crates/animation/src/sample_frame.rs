//! Remembers the sample scene packed for the current sample pass.
//!
//! The skip check runs while the sample pass holds blend and inertia write
//! locks, so it must not pack again. Extraction packs after the pass, and a
//! change between the two stays visible to the upload.

use std::cell::RefCell;

use ornis_core::{Entity, SmartStore};

use crate::sample_pack::SampleScene;

thread_local! {
    /// Packed scene of the sample pass running on this thread.
    static FRAME_SCENE: RefCell<Option<(usize, SampleScene)>> = const { RefCell::new(None) };
}

/// Packs the sample scene once and keeps it for the skip checks of this
/// sample pass.
pub(crate) fn remember_sample_scene(store: &SmartStore) {
    let scene = crate::sample_scene::pack_sample_scene_uncached(store);
    FRAME_SCENE.with(|slot| *slot.borrow_mut() = Some((store_key(store), scene)));
}

/// Drops the scene remembered for the sample pass.
pub(crate) fn forget_sample_scene(store: &SmartStore) {
    FRAME_SCENE.with(|slot| {
        let mut slot = slot.borrow_mut();
        if slot
            .as_ref()
            .is_some_and(|(key, _)| *key == store_key(store))
        {
            *slot = None;
        }
    });
}

/// The scene remembered for `store`, if this thread is inside its sample pass.
pub(crate) fn remembered_scene(store: &SmartStore) -> Option<SampleScene> {
    FRAME_SCENE.with(|slot| {
        slot.borrow()
            .as_ref()
            .filter(|(key, _)| *key == store_key(store))
            .map(|(_, scene)| scene.clone())
    })
}

/// Whether the remembered scene contains `root`.
pub(crate) fn remembered_packs(store: &SmartStore, root: Entity) -> Option<bool> {
    FRAME_SCENE.with(|slot| {
        slot.borrow()
            .as_ref()
            .filter(|(key, _)| *key == store_key(store))
            .map(|(_, scene)| scene.slices.iter().any(|slice| slice.root == root))
    })
}

fn store_key(store: &SmartStore) -> usize {
    std::ptr::from_ref(store) as usize
}
