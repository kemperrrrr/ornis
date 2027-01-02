//! Packs one frame of GPU-sample tables from the animation lanes.
//!
//! Admission stays in [`crate::sample_pack`]. This module walks the admitted
//! roots and builds the concatenated library the compute pass reads.

use std::collections::HashMap;

use ornis_core::{Entity, SmartStore};

use crate::sample_gpu::{
    SAMPLE_ANIM_WORDS, SAMPLE_JOINT_WORDS, SAMPLE_ROOT_WORDS, SampleClipLibrary, SamplePlayback,
    SampleRootPack, flatten_sample_library, pack_sample_clip, pack_sample_root,
};
use crate::sample_pack::{SampleRootSlice, SampleScene};
use crate::{
    ClipId, JointMask, SkelClip, SkelFade, SkelInertia, SkelLayerStack, SkelPlayer, SkelTree,
    SkelTreePlayer, Skeleton, TreeNodeDef,
};

/// Packs every admitted GPU-sample root of `store`.
// qual:allow(iosp) reason: "the sample pass reuses the scene it already packed, otherwise it packs again"
pub fn pack_sample_scene(store: &SmartStore) -> SampleScene {
    if let Some(scene) = crate::sample_frame::remembered_scene(store) {
        return scene;
    }
    pack_sample_scene_uncached(store)
}

/// Scene for extraction: the sample pass scene when playback inputs still match.
///
/// A change after the sample pass, such as a re-armed inertia capture, packs
/// again so the upload sees the new verdict.
// qual:allow(iosp) reason: "extraction reuses the sample-pass scene while the playback stamps still match"
pub fn pack_sample_scene_for_extract(store: &SmartStore) -> SampleScene {
    if let Some(scene) = crate::sample_frame::extract_scene(store) {
        return scene;
    }
    pack_sample_scene(store)
}

// qual:allow(iosp) reason: "a cursor-only frame reuses the cached library, otherwise the scene is packed and remembered"
pub(crate) fn pack_sample_scene_uncached(store: &SmartStore) -> SampleScene {
    match crate::sample_scene_cache::reuse(store) {
        crate::sample_scene_cache::Reused::Scene(scene) => scene,
        crate::sample_scene_cache::Reused::Miss(keys) => {
            let scene = PackSink::pack_sample_scene_fresh(store);
            crate::sample_scene_cache::remember(store, keys, &scene);
            scene
        }
    }
}

impl PackSink<'_> {
    fn pack_sample_scene_fresh(store: &SmartStore) -> SampleScene {
        let mut scene = SampleScene::default();
        let Some(skeletons) = store.read_lane::<Skeleton>() else {
            return scene;
        };
        let Some(clips) = store.read_cold_lane::<SkelClip>() else {
            return scene;
        };
        let mut library = SampleClipLibrary::default();
        let mut clip_index: HashMap<Entity, u32> = HashMap::new();
        let mut playback = SamplePlayback::default();
        let mut slices: Vec<SampleRootSlice> = Vec::new();
        let mut joint_cursor = 0u32;
        let mut scratch_cursor = 0u32;
        let blends = store.read_lane::<crate::RagdollBlend>();
        let inertias = store.read_lane::<SkelInertia>();
        for &root in &skeletons.entities {
            let blend = blends.as_ref().and_then(|lane| lane.get(root));
            let inertia = inertias.as_ref().and_then(|lane| lane.get(root));
            if !sample_root_admitted_to_pack(blend, inertia, store, root) {
                continue;
            }
            let Some(skeleton) = skeletons.get(root) else {
                continue;
            };
            let joints = skeleton.joint_count() as u32;
            let packed = PackSink {
                library: &mut library,
                clip_index: &mut clip_index,
                playback: &mut playback,
                joint_cursor,
                scratch_cursor,
            }
            .pack_root(store, root, skeleton, inertia, &clips);
            let Some(slots) = packed else {
                continue;
            };
            slices.push(SampleRootSlice {
                root,
                joint_offset: joint_cursor,
                joints,
            });
            joint_cursor += joints;
            scratch_cursor += slots * joints;
        }
        dedupe_rest(&mut playback);
        let library = flatten_sample_library(&library, &playback);
        scene.clip_words = library
            .get(crate::SAMPLE_LIB_REST_BASE)
            .copied()
            .unwrap_or(0);
        scene.library = library.into();
        scene.roots = playback.roots.into();
        scene.slices = slices.into();
        scene.scratch_words = scratch_cursor * SAMPLE_JOINT_WORDS;
        scene.locals_words = joint_cursor * SAMPLE_JOINT_WORDS;
        scene.anim_words = joint_cursor * SAMPLE_ANIM_WORDS;
        let _ = SAMPLE_ROOT_WORDS;
        scene
    }
}

/// Shares one rest block between roots whose rest poses are identical.
///
/// Every packed root appends its rest table to `playback.rest`, so a crowd
/// built from copies of one skeleton would upload the same table once per
/// root. Root records address the rest table by joint offset, so equal
/// blocks can share the first copy. The comparison is exact words, not a
/// pointer: two separately allocated skeletons with equal rest words share
/// one block, and changed rest words never share.
fn dedupe_rest(playback: &mut SamplePlayback) {
    let stride = SAMPLE_JOINT_WORDS as usize;
    let root_words = SAMPLE_ROOT_WORDS as usize;
    let roots = &mut playback.roots;
    let rest = &playback.rest;
    let mut unique: Vec<u32> = Vec::new();
    let mut seen: HashMap<u64, Vec<u32>> = HashMap::new();
    for record in roots.chunks_exact_mut(root_words) {
        let joints = record[0] as usize;
        let old = record[1] as usize;
        let start = old * stride;
        let len = joints * stride;
        let Some(words) = rest.get(start..start + len) else {
            continue;
        };
        let hash = rest_hash(words);
        let candidate = seen.get(&hash).and_then(|offsets| {
            offsets.iter().copied().find(|&offset| {
                let at = offset as usize * stride;
                unique.get(at..at + len) == Some(words)
            })
        });
        let offset = match candidate {
            Some(offset) => offset,
            None => {
                let offset = (unique.len() / stride) as u32;
                unique.extend_from_slice(words);
                seen.entry(hash).or_default().push(offset);
                offset
            }
        };
        record[1] = offset;
    }
    playback.rest = unique;
}

/// FNV-1a 64-bit offset basis.
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
/// FNV-1a 64-bit prime.
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// FNV-1a hash of one rest block's words.
fn rest_hash(words: &[u32]) -> u64 {
    let mut hash = FNV_OFFSET;
    for &word in words {
        hash = (hash ^ u64::from(word)).wrapping_mul(FNV_PRIME);
    }
    hash
}

/// Whether `root` lands in this frame's sample scene.
///
/// Uses the blend and inertia the sample pass already borrowed, so the
/// skip check does not re-lock those lanes. The sample pass packs the
/// scene once and answers from that result; a direct query packs the
/// scene and looks the root up, so the skip and the pack stay one verdict.
// qual:allow(iosp) reason: "the skip answers from the packed scene, and a direct query packs that scene first"
pub(crate) fn sample_root_packs_held(
    store: &SmartStore,
    root: Entity,
    blend: Option<&crate::RagdollBlend>,
    inertia: Option<&SkelInertia>,
) -> bool {
    if let Some(packed) = crate::sample_frame::remembered_packs(store, root) {
        return packed;
    }
    if !sample_root_admitted_to_pack(blend, inertia, store, root) {
        return false;
    }
    pack_sample_scene(store)
        .slices
        .iter()
        .any(|slice| slice.root == root)
}

/// Cheap rejects shared by the pack and the skip. The pack itself is the
/// authority on whether the root's tables fit.
pub(crate) fn sample_root_admitted_to_pack(
    blend: Option<&crate::RagdollBlend>,
    inertia: Option<&SkelInertia>,
    store: &SmartStore,
    root: Entity,
) -> bool {
    if inertia.is_some_and(SkelInertia::pending) {
        return false;
    }
    crate::sample_pack::sample_gpu_admitted_held(store, root, blend)
}

/// Shared tables one scene pack writes into.
struct PackSink<'a> {
    library: &'a mut SampleClipLibrary,
    clip_index: &'a mut HashMap<Entity, u32>,
    playback: &'a mut SamplePlayback,
    joint_cursor: u32,
    scratch_cursor: u32,
}

impl PackSink<'_> {
    /// Packs one root. Returns the scratch slot count, or [`None`] when the
    /// root cannot pack.
    fn pack_root(
        &mut self,
        store: &SmartStore,
        root: Entity,
        skeleton: &Skeleton,
        inertia: Option<&SkelInertia>,
        clips: &ornis_core::ColdComponentStore<SkelClip>,
    ) -> Option<u32> {
        let trees = store.read_cold_lane::<SkelTree>();
        let tree = trees.as_ref().and_then(|lane| lane.get(root));
        let tree_players = store.read_lane::<SkelTreePlayer>();
        let tree_player = tree_players.as_ref().and_then(|lane| lane.get(root));
        let players = store.read_lane::<SkelPlayer>();
        let player = players.as_ref().and_then(|lane| lane.get(root));
        let fades = store.read_lane::<SkelFade>();
        let fade = fades.as_ref().and_then(|lane| lane.get(root));
        let stacks = store.read_lane::<SkelLayerStack>();
        let layers = stacks.as_ref().and_then(|lane| lane.get(root));
        let mut leaf_clips = Vec::new();
        if let Some(tree) = tree {
            for node in &tree.nodes {
                if let TreeNodeDef::Clip { clip } = node {
                    leaf_clips.push(self.ensure_clip(clips, *clip));
                }
            }
        }
        let clip_id = player.map(|player| player.clip).unwrap_or(ClipId(root));
        let packed_clip = if tree.is_some() {
            crate::SAMPLE_CLIP_NONE
        } else {
            self.ensure_clip(clips, clip_id)
        };
        let fade_clip = fade
            .map(|fade| self.ensure_clip(clips, fade.from.clip))
            .unwrap_or(crate::SAMPLE_CLIP_NONE);
        let mut layer_clips = Vec::new();
        let mut layer_masks = Vec::new();
        let masks = store.read_cold_lane::<JointMask>();
        if let Some(stack) = layers
            && !stack.layers.is_empty()
        {
            let masks = masks.as_ref()?;
            for layer in &stack.layers {
                layer_clips.push(self.ensure_clip(clips, layer.player.clip));
                layer_masks.push(masks.get(layer.mask.0)?);
            }
        }
        let slots = if tree.is_some() {
            2 + tree.map(|tree| tree.nodes.len() as u32).unwrap_or(0)
        } else {
            2
        };
        let pack = SampleRootPack {
            skeleton,
            player,
            clip_index: packed_clip,
            fade,
            fade_clip,
            layers,
            layer_clips: &layer_clips,
            layer_masks: &layer_masks,
            tree,
            tree_player,
            leaf_clips: &leaf_clips,
            inertia,
            locals_offset: self.joint_cursor,
            anim_offset: self.joint_cursor,
            scratch_offset: self.scratch_cursor,
        };
        if !pack_sample_root(&pack, self.playback) {
            return None;
        }
        Some(slots)
    }

    fn ensure_clip(
        &mut self,
        clips: &ornis_core::ColdComponentStore<SkelClip>,
        clip: ClipId,
    ) -> u32 {
        if let Some(&packed) = self.clip_index.get(&clip.0) {
            return packed;
        }
        let Some(def) = clips.get(clip.0) else {
            return crate::SAMPLE_CLIP_NONE;
        };
        let packed = pack_sample_clip(def, self.library).index;
        self.clip_index.insert(clip.0, packed);
        packed
    }
}

#[cfg(test)]
mod tests {
    use super::dedupe_rest;
    use crate::{SAMPLE_JOINT_WORDS, SAMPLE_ROOT_WORDS, SamplePlayback};

    #[test]
    fn identical_rest_blocks_share_one_offset() {
        let stride = SAMPLE_JOINT_WORDS as usize;
        let block_a: Vec<u32> = (0..stride as u32).collect();
        let block_b: Vec<u32> = (0..stride as u32).map(|word| word + 100).collect();
        let mut playback = SamplePlayback::default();
        playback.rest.extend_from_slice(&block_a);
        playback.rest.extend_from_slice(&block_a);
        playback.rest.extend_from_slice(&block_b);
        for rest_offset in [0u32, 1, 2] {
            let mut record = vec![0u32; SAMPLE_ROOT_WORDS as usize];
            record[0] = 1;
            record[1] = rest_offset;
            playback.roots.extend_from_slice(&record);
        }
        dedupe_rest(&mut playback);
        let offsets: Vec<u32> = playback
            .roots
            .chunks_exact(SAMPLE_ROOT_WORDS as usize)
            .map(|record| record[1])
            .collect();
        assert_eq!(offsets, [0, 0, 1]);
        assert_eq!(playback.rest.len(), 2 * stride);
        assert_eq!(&playback.rest[stride..], block_b.as_slice());
    }
}
