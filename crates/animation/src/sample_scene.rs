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
    if let Some(scene) = crate::sample_scene_cache::reuse(store) {
        return scene;
    }
    let scene = PackSink::pack_sample_scene_fresh(store);
    crate::sample_scene_cache::remember(store, &scene);
    scene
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
            scene.slices.push(SampleRootSlice {
                root,
                joint_offset: joint_cursor,
                joints,
            });
            joint_cursor += joints;
            scratch_cursor += slots * joints;
        }
        scene.library = flatten_sample_library(&library, &playback);
        scene.clip_words = scene
            .library
            .get(crate::SAMPLE_LIB_REST_BASE)
            .copied()
            .unwrap_or(0);
        scene.roots = playback.roots;
        scene.scratch_words = scratch_cursor * SAMPLE_JOINT_WORDS;
        scene.locals_words = joint_cursor * SAMPLE_JOINT_WORDS;
        scene.anim_words = joint_cursor * SAMPLE_ANIM_WORDS;
        let _ = SAMPLE_ROOT_WORDS;
        scene
    }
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
