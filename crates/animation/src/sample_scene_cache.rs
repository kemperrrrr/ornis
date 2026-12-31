//! Reuses last frame's sample library when only playback cursors moved.
//!
//! Clip tables and rest poses stay put while the admitted roots, their
//! clips and their skeletons stay the same. The next pack then copies that
//! scene and writes the new cursor words into the root records.

use std::cell::RefCell;

use glam::{Quat, Vec3};
use ornis_core::{Entity, SmartStore};

use crate::sample_pack::SampleScene;
use crate::sample_tables::{cubic_tangents, interp_tag, tangent_or_zero};
use crate::{
    ClipId, SkelClip, SkelFade, SkelInertia, SkelLayerStack, SkelPlayer, SkelTree, Skeleton,
    fade_progress,
};

/// Root-record word of the base player cursor.
const ROOT_TIME: usize = 3;
/// Root-record word of the base player weight.
const ROOT_WEIGHT: usize = 4;
/// Root-record word of the playback flags.
const ROOT_FLAGS: usize = 5;
/// Root-record word of the outgoing fade cursor.
const ROOT_FADE_TIME: usize = 7;
/// Root-record word of the outgoing fade weight.
const ROOT_FADE_WEIGHT: usize = 8;
/// Root-record word of the fade progress.
const ROOT_FADE_PROGRESS: usize = 9;
/// Fade bit already stored in the packed root flags.
const FLAG_FADE: u32 = crate::SAMPLE_FLAG_FADE;

thread_local! {
    static CACHE: RefCell<Option<CachedScene>> = const { RefCell::new(None) };
}

struct CachedScene {
    key: usize,
    roots: Vec<RootKey>,
    scene: SampleScene,
}

/// Static inputs of one packed root. Cursor times are patched separately.
#[derive(PartialEq)]
struct RootKey {
    root: Entity,
    joints: u32,
    rest: usize,
    clip: ClipId,
    clip_stamp: u64,
    fade_clip: Option<ClipId>,
    fade_stamp: u64,
    fade_duration: u32,
}

/// Last scene, with this frame's cursors written into the root records.
pub(crate) fn reuse(store: &SmartStore) -> Option<SampleScene> {
    let keys = CachedScene::root_keys(store)?;
    CACHE.with(|cache| {
        let cache = cache.borrow();
        let cached = cache.as_ref()?;
        if cached.key != store_key(store) || cached.roots != keys {
            return None;
        }
        let mut scene = cached.scene.clone();
        CachedScene::patch_cursors(store, &mut scene)?;
        Some(scene)
    })
}

/// Remembers `scene` when every packed root is a plain player cursor.
// qual:allow(iosp) reason: "the cache keeps the scene only when every packed root is still a plain player cursor"
pub(crate) fn remember(store: &SmartStore, scene: &SampleScene) {
    let Some(roots) = CachedScene::root_keys(store) else {
        CACHE.with(|cache| *cache.borrow_mut() = None);
        return;
    };
    if roots.len() != scene.slices.len()
        || roots
            .iter()
            .zip(scene.slices.iter())
            .any(|(key, slice)| key.root != slice.root)
    {
        CACHE.with(|cache| *cache.borrow_mut() = None);
        return;
    }
    CACHE.with(|cache| {
        *cache.borrow_mut() = Some(CachedScene {
            key: store_key(store),
            roots,
            scene: scene.clone(),
        });
    });
}

impl CachedScene {
    // qual:allow(iosp) reason: "one walk records the static inputs of every admitted root and rejects a root the cursor patch cannot cover"
    fn root_keys(store: &SmartStore) -> Option<Vec<RootKey>> {
        let skeletons = store.read_lane::<Skeleton>()?;
        let clips = store.read_cold_lane::<SkelClip>()?;
        let players = store.read_lane::<SkelPlayer>()?;
        let fades = store.read_lane::<SkelFade>();
        let layers = store.read_lane::<SkelLayerStack>();
        let trees = store.read_cold_lane::<SkelTree>();
        let inertias = store.read_lane::<SkelInertia>();
        let blends = store.read_lane::<crate::RagdollBlend>();
        let mut keys = Vec::new();
        let mut stamps: std::collections::HashMap<ClipId, u64> = std::collections::HashMap::new();
        for &root in &skeletons.entities {
            let blend = blends.as_ref().and_then(|lane| lane.get(root));
            let inertia = inertias.as_ref().and_then(|lane| lane.get(root));
            let gpu = store
                .read_lane::<crate::SampleMode>()
                .and_then(|lane| lane.get(root).copied())
                .is_some_and(|mode| mode.is_gpu())
                && store
                    .read_lane::<crate::IkMode>()
                    .and_then(|lane| lane.get(root).copied())
                    .is_some_and(|mode| mode.is_gpu());
            if !gpu || inertia.is_some_and(SkelInertia::pending) {
                continue;
            }
            if store
                .read_cold_lane::<crate::RetargetMap>()
                .is_some_and(|lane| lane.contains(root))
            {
                return None;
            }
            if blend.is_some_and(|blend| blend.weights.iter().any(|weight| weight.get() > 0.0))
                || inertia.is_some()
                || trees.as_ref().is_some_and(|lane| lane.get(root).is_some())
                || layers
                    .as_ref()
                    .and_then(|lane| lane.get(root))
                    .is_some_and(|stack| !stack.layers.is_empty())
            {
                return None;
            }
            let skeleton = skeletons.get(root)?;
            if skeleton.rest.len() != skeleton.joint_count() {
                return None;
            }
            let player = players.get(root)?;
            let fade = fades.as_ref().and_then(|lane| lane.get(root));
            let clip_stamp = if let Some(stamp) = stamps.get(&player.clip) {
                *stamp
            } else {
                let stamp = Self::clip_stamp(clips.get(player.clip.0)?);
                stamps.insert(player.clip, stamp);
                stamp
            };
            let fade_stamp = match fade.map(|fade| fade.from.clip) {
                Some(fade_clip) if fade_clip == player.clip => clip_stamp,
                Some(fade_clip) if let Some(stamp) = stamps.get(&fade_clip) => *stamp,
                Some(fade_clip) => {
                    let stamp = Self::clip_stamp(clips.get(fade_clip.0)?);
                    stamps.insert(fade_clip, stamp);
                    stamp
                }
                None => 0,
            };
            keys.push(RootKey {
                root,
                joints: skeleton.joint_count() as u32,
                rest: std::sync::Arc::as_ptr(&skeleton.rest).cast::<()>() as usize,
                clip: player.clip,
                clip_stamp,
                fade_clip: fade.map(|fade| fade.from.clip),
                fade_stamp,
                fade_duration: fade.map(|fade| fade.duration.get().to_bits()).unwrap_or(0),
            });
        }
        Some(keys)
    }

    // qual:allow(iosp) reason: "the cursor patch writes this frame's player and fade words into the cached root records"
    fn patch_cursors(store: &SmartStore, scene: &mut SampleScene) -> Option<()> {
        let players = store.read_lane::<SkelPlayer>()?;
        let fades = store.read_lane::<SkelFade>();
        let stride = crate::SAMPLE_ROOT_WORDS as usize;
        for (index, slice) in scene.slices.iter().enumerate() {
            let record = scene.roots.get_mut(index * stride..(index + 1) * stride)?;
            let player = players.get(slice.root)?;
            record[ROOT_TIME] = player.time.get().to_bits();
            record[ROOT_WEIGHT] = player.weight.get().to_bits();
            Self::patch_fade(
                record,
                fades.as_deref().and_then(|lane| lane.get(slice.root)),
            );
        }
        Some(())
    }

    fn patch_fade(record: &mut [u32], fade: Option<&SkelFade>) {
        let Some(fade) = fade else {
            record[ROOT_FLAGS] &= !FLAG_FADE;
            record[ROOT_FADE_TIME] = 0;
            record[ROOT_FADE_WEIGHT] = 0;
            record[ROOT_FADE_PROGRESS] = 0;
            return;
        };
        record[ROOT_FLAGS] |= FLAG_FADE;
        record[ROOT_FADE_TIME] = fade.from.time.get().to_bits();
        record[ROOT_FADE_WEIGHT] = fade.from.weight.get().to_bits();
        record[ROOT_FADE_PROGRESS] = fade_progress(fade.duration, fade.elapsed).to_bits();
    }

    // qual:allow(iosp) reason: "the stamp hashes the clip duration and every track's interpolation, key times, key values and tangents in place"
    fn clip_stamp(clip: &SkelClip) -> u64 {
        let mix = |hash: u64, word: u32| (hash ^ u64::from(word)).wrapping_mul(FNV_PRIME);
        let mut hash = mix(
            mix(FNV_OFFSET, clip.duration.to_bits()),
            clip.tracks.len() as u32,
        );
        for track in &clip.tracks {
            hash = mix(hash, track.joint.as_u32());
            for channel in [&track.translation, &track.scale] {
                hash = mix(
                    mix(hash, interp_tag(&channel.interpolation)),
                    channel.keys.len() as u32,
                );
                let (ins, outs) = cubic_tangents(&channel.interpolation);
                for (index, key) in channel.keys.iter().enumerate() {
                    let value = key.value;
                    for word in [key.time, value.x, value.y, value.z] {
                        hash = mix(hash, word.to_bits());
                    }
                    for tangent in [
                        tangent_or_zero(ins, index, Vec3::ZERO),
                        tangent_or_zero(outs, index, Vec3::ZERO),
                    ] {
                        for word in [tangent.x, tangent.y, tangent.z] {
                            hash = mix(hash, word.to_bits());
                        }
                    }
                }
            }
            let rotation = &track.rotation;
            hash = mix(
                mix(hash, interp_tag(&rotation.interpolation)),
                rotation.keys.len() as u32,
            );
            let (ins, outs) = cubic_tangents(&rotation.interpolation);
            for (index, key) in rotation.keys.iter().enumerate() {
                let value = key.value;
                for word in [key.time, value.x, value.y, value.z, value.w] {
                    hash = mix(hash, word.to_bits());
                }
                for tangent in [
                    tangent_or_zero(ins, index, ZERO_QUAT),
                    tangent_or_zero(outs, index, ZERO_QUAT),
                ] {
                    for word in [tangent.x, tangent.y, tangent.z, tangent.w] {
                        hash = mix(hash, word.to_bits());
                    }
                }
            }
        }
        hash
    }
}

/// Quaternion packed for a missing cubic tangent, as the packed key stores it.
const ZERO_QUAT: Quat = Quat::from_xyzw(0.0, 0.0, 0.0, 0.0);

/// FNV-1a 64-bit offset basis.
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
/// FNV-1a 64-bit prime.
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

fn store_key(store: &SmartStore) -> usize {
    std::ptr::from_ref(store) as usize
}
