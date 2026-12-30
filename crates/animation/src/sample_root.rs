//! Packs one skeleton root's playback record for the GPU sample pass.

use crate::sample_gpu::{
    SAMPLE_CLIP_NONE, SAMPLE_FLAG_FADE, SAMPLE_FLAG_INERTIA, SAMPLE_FLAG_LAYERS, SAMPLE_FLAG_TREE,
    SAMPLE_JOINT_WORDS, SAMPLE_LAYER_WORDS, SAMPLE_LIB_HEADER_WORDS, SAMPLE_MAX_LAYERS,
    SAMPLE_NODE_WORDS, SAMPLE_ROOT_USED_WORDS, SAMPLE_ROOT_WORDS, SampleClipLibrary,
    SamplePlayback,
};
use crate::sample_tables::{pack_sample_rest, push_f32};
use crate::sample_tree_pack::pack_tree;
use crate::{
    JointMask, SkelFade, SkelInertia, SkelLayerStack, SkelPlayer, SkelTree, SkelTreePlayer,
    Skeleton, fade_progress,
};

/// Inputs of [`pack_sample_root`]: one object's playback, not a table of
/// unrelated entities.
pub struct SampleRootPack<'a> {
    /// Joint count / rest source.
    pub skeleton: &'a Skeleton,
    /// Base player; ignored when `tree` is set.
    pub player: Option<&'a SkelPlayer>,
    /// Packed clip index of the base player.
    pub clip_index: u32,
    /// Optional crossfade.
    pub fade: Option<&'a SkelFade>,
    /// Packed clip index of the outgoing fade player.
    pub fade_clip: u32,
    /// Optional overlay stack.
    pub layers: Option<&'a SkelLayerStack>,
    /// Packed clip index of each layer, same order as the stack.
    pub layer_clips: &'a [u32],
    /// Mask of each layer, same order as the stack.
    pub layer_masks: &'a [&'a JointMask],
    /// Optional tree.
    pub tree: Option<&'a SkelTree>,
    /// Tree player paired with `tree`.
    pub tree_player: Option<&'a SkelTreePlayer>,
    /// Packed clip index of each clip leaf, in leaf order.
    pub leaf_clips: &'a [u32],
    /// Optional inertia.
    pub inertia: Option<&'a SkelInertia>,
    /// Locals output offset in joints.
    pub locals_offset: u32,
    /// `anim_rotations` output offset in joints.
    pub anim_offset: u32,
    /// Scratch offset in joints.
    pub scratch_offset: u32,
}

/// Lengths of `out` before one root's pack, restored when that pack fails.
struct PlaybackMark {
    rest: usize,
    inertia: usize,
    layers: usize,
    masks: usize,
    nodes: usize,
    children: usize,
    params: usize,
    roots: usize,
}

impl PlaybackMark {
    fn capture(out: &SamplePlayback) -> Self {
        Self {
            rest: out.rest.len(),
            inertia: out.inertia.len(),
            layers: out.layers.len(),
            masks: out.masks.len(),
            nodes: out.nodes.len(),
            children: out.children.len(),
            params: out.params.len(),
            roots: out.roots.len(),
        }
    }

    fn restore(self, out: &mut SamplePlayback) {
        out.rest.truncate(self.rest);
        out.inertia.truncate(self.inertia);
        out.layers.truncate(self.layers);
        out.masks.truncate(self.masks);
        out.nodes.truncate(self.nodes);
        out.children.truncate(self.children);
        out.params.truncate(self.params);
        out.roots.truncate(self.roots);
    }
}

/// Packs one root's playback into `out`. Returns `false` when a mask or
/// tree cannot be packed (the caller then falls back to the CPU).
///
/// A failed pack restores `out` to its length on entry, so a later root
/// never reads a partial rest, layer or tree record.
pub fn pack_sample_root(pack: &SampleRootPack<'_>, out: &mut SamplePlayback) -> bool {
    let mark = PlaybackMark::capture(out);
    if pack_sample_root_into(pack, out) {
        return true;
    }
    mark.restore(out);
    false
}

fn pack_sample_root_into(pack: &SampleRootPack<'_>, out: &mut SamplePlayback) -> bool {
    let joints = pack.skeleton.joint_count();
    if pack.skeleton.rest.len() != joints {
        return false;
    }
    let rest_offset = (out.rest.len() as u32) / SAMPLE_JOINT_WORDS;
    pack_sample_rest(&pack.skeleton.rest, &mut out.rest);
    let mut flags = 0u32;
    let mut fade_progress_value = 0.0;
    let mut fade_time = 0.0;
    let mut fade_weight = 0.0;
    if let Some(fade) = pack.fade {
        flags |= SAMPLE_FLAG_FADE;
        fade_progress_value = fade_progress(fade.duration, fade.elapsed);
        fade_time = fade.from.time.get();
        fade_weight = fade.from.weight.get();
    }
    let mut inertia_weight = 0.0;
    let inertia_offset = (out.inertia.len() as u32) / SAMPLE_JOINT_WORDS;
    if let Some(inertia) = pack.inertia
        && inertia.offsets.len() == joints
    {
        flags |= SAMPLE_FLAG_INERTIA;
        inertia_weight = 1.0 - fade_progress(inertia.duration, inertia.elapsed);
        pack_sample_rest(&inertia.offsets, &mut out.inertia);
    }
    let layer_offset = (out.layers.len() as u32) / SAMPLE_LAYER_WORDS;
    let mut layer_count = 0u32;
    if let Some(stack) = pack.layers {
        if stack.layers.len() > SAMPLE_MAX_LAYERS
            || stack.layers.len() != pack.layer_clips.len()
            || stack.layers.len() != pack.layer_masks.len()
        {
            return false;
        }
        for (index, layer) in stack.layers.iter().enumerate() {
            let mask = pack.layer_masks[index];
            if mask.weights.len() != joints {
                return false;
            }
            flags |= SAMPLE_FLAG_LAYERS;
            out.layers.push(pack.layer_clips[index]);
            push_f32(&mut out.layers, layer.player.time.get());
            push_f32(&mut out.layers, layer.player.weight.get());
            let mask_offset = out.masks.len() as u32;
            out.layers.push(mask_offset);
            out.layers.push(0);
            out.layers.push(0);
            out.layers.push(0);
            out.layers.push(0);
            for weight in &mask.weights {
                push_f32(&mut out.masks, weight.get());
            }
            layer_count += 1;
        }
    }
    let node_offset = (out.nodes.len() as u32) / SAMPLE_NODE_WORDS;
    let param_offset = out.params.len() as u32;
    let mut node_count = 0u32;
    let mut time = 0.0;
    let mut weight = 1.0;
    let mut clip_index = pack.clip_index;
    if let (Some(tree), Some(player)) = (pack.tree, pack.tree_player) {
        if !pack_tree(tree, player, pack.leaf_clips, out) {
            return false;
        }
        flags |= SAMPLE_FLAG_TREE;
        node_count = tree.nodes.len() as u32;
        clip_index = SAMPLE_CLIP_NONE;
        for value in &player.params {
            push_f32(&mut out.params, *value);
        }
    } else if let Some(player) = pack.player {
        time = player.time.get();
        weight = player.weight.get();
    } else {
        return false;
    }
    out.roots.push(joints as u32);
    out.roots.push(rest_offset);
    out.roots.push(clip_index);
    push_f32(&mut out.roots, time);
    push_f32(&mut out.roots, weight);
    out.roots.push(flags);
    out.roots.push(pack.fade_clip);
    push_f32(&mut out.roots, fade_time);
    push_f32(&mut out.roots, fade_weight);
    push_f32(&mut out.roots, fade_progress_value);
    push_f32(&mut out.roots, inertia_weight);
    out.roots.push(inertia_offset);
    out.roots.push(layer_offset);
    out.roots.push(layer_count);
    out.roots.push(node_offset);
    out.roots.push(node_count);
    out.roots.push(pack.locals_offset);
    out.roots.push(pack.anim_offset);
    out.roots.push(pack.scratch_offset);
    out.roots.push(param_offset);
    out.roots.push(player_param_count(pack));
    for _ in SAMPLE_ROOT_USED_WORDS..SAMPLE_ROOT_WORDS {
        out.roots.push(0);
    }
    true
}

fn player_param_count(pack: &SampleRootPack<'_>) -> u32 {
    pack.tree_player
        .map(|player| player.params.len() as u32)
        .unwrap_or(0)
}

/// Concatenates the clip library and one frame of playback into the
/// single storage block the kernel reads at binding 1, prefixed by
/// [`SAMPLE_LIB_HEADER_WORDS`] table bases.
pub fn flatten_sample_library(library: &SampleClipLibrary, playback: &SamplePlayback) -> Vec<u32> {
    let mut out = vec![0u32; SAMPLE_LIB_HEADER_WORDS as usize];
    let mut append = |words: &[u32]| {
        let base = out.len() as u32;
        out.extend_from_slice(words);
        base
    };
    let clip_base = append(&library.clips);
    let track_base = append(&library.tracks);
    let vec3_base = append(&library.vec3_keys);
    let quat_base = append(&library.quat_keys);
    let rest_base = append(&playback.rest);
    let layer_base = append(&playback.layers);
    let mask_base = append(&playback.masks);
    let node_base = append(&playback.nodes);
    let child_base = append(&playback.children);
    let param_base = append(&playback.params);
    let inertia_base = append(&playback.inertia);
    out[0] = clip_base;
    out[1] = track_base;
    out[2] = vec3_base;
    out[3] = quat_base;
    out[4] = rest_base;
    out[5] = layer_base;
    out[6] = mask_base;
    out[7] = node_base;
    out[8] = child_base;
    out[9] = param_base;
    out[10] = inertia_base;
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample_gpu::{
        SAMPLE_CLIP_WORDS, SAMPLE_JOINT_WORDS, SAMPLE_QUAT_KEY_WORDS, SAMPLE_ROOT_WORDS,
        SAMPLE_TRACK_WORDS, SAMPLE_VEC3_KEY_WORDS, SampleClipLibrary,
    };
    use crate::sample_tables::pack_sample_clip;
    use crate::{JointId, JointTrack, Key, KeyTrack, SkelClip, SkelPlayer};
    use glam::{Mat4, Quat, Vec3};
    use ornis_core::Clamped01;

    fn skeleton(joints: usize) -> Skeleton {
        Skeleton::new(
            (0..joints)
                .map(|index| {
                    if index == 0 {
                        None
                    } else {
                        Some(JointId::from_raw((index - 1) as u32))
                    }
                })
                .collect(),
            vec![Mat4::IDENTITY; joints],
            vec!["joint".to_string(); joints],
        )
    }

    fn clip() -> SkelClip {
        SkelClip {
            name: "idle".into(),
            duration: 1.0,
            tracks: vec![JointTrack {
                joint: JointId::from_raw(0),
                node: None,
                translation: KeyTrack::linear(vec![
                    Key {
                        time: 0.0,
                        value: Vec3::ZERO,
                    },
                    Key {
                        time: 1.0,
                        value: Vec3::X,
                    },
                ]),
                rotation: KeyTrack::linear(vec![Key {
                    time: 0.0,
                    value: Quat::IDENTITY,
                }]),
                scale: KeyTrack::linear(Vec::new()),
            }],
        }
    }

    #[test]
    fn pack_clip_records_keys() {
        let mut library = SampleClipLibrary::default();
        let packed = pack_sample_clip(&clip(), &mut library);
        assert_eq!(packed.index, 0);
        assert_eq!(library.clips.len(), SAMPLE_CLIP_WORDS as usize);
        assert_eq!(library.tracks.len(), SAMPLE_TRACK_WORDS as usize);
        assert_eq!(library.vec3_keys.len(), 2 * SAMPLE_VEC3_KEY_WORDS as usize);
        assert_eq!(library.quat_keys.len(), SAMPLE_QUAT_KEY_WORDS as usize);
    }

    #[test]
    fn pack_root_writes_playback() {
        let skeleton = skeleton(2);
        let player = SkelPlayer {
            clip: crate::ClipId(ornis_core::Entity::new(1)),
            time: ornis_core::Seconds::new(0.25),
            speed: ornis_core::Seconds::new(1.0),
            weight: Clamped01::ONE,
            playing: true,
            looping: true,
        };
        let mut playback = SamplePlayback::default();
        let packed = pack_sample_root(
            &SampleRootPack {
                skeleton: &skeleton,
                player: Some(&player),
                clip_index: 0,
                fade: None,
                fade_clip: SAMPLE_CLIP_NONE,
                layers: None,
                layer_clips: &[],
                layer_masks: &[],
                tree: None,
                tree_player: None,
                leaf_clips: &[],
                inertia: None,
                locals_offset: 0,
                anim_offset: 0,
                scratch_offset: 0,
            },
            &mut playback,
        );
        assert!(packed);
        assert_eq!(playback.roots.len(), SAMPLE_ROOT_WORDS as usize);
        assert_eq!(playback.rest.len(), 2 * SAMPLE_JOINT_WORDS as usize);
        assert_eq!(playback.roots[0], 2);
    }

    #[test]
    fn failed_pack_restores_playback() {
        let skeleton = skeleton(2);
        let mut playback = SamplePlayback::default();
        playback.rest.push(7);
        let packed = pack_sample_root(
            &SampleRootPack {
                skeleton: &skeleton,
                player: None,
                clip_index: 0,
                fade: None,
                fade_clip: SAMPLE_CLIP_NONE,
                layers: None,
                layer_clips: &[],
                layer_masks: &[],
                tree: None,
                tree_player: None,
                leaf_clips: &[],
                inertia: None,
                locals_offset: 0,
                anim_offset: 0,
                scratch_offset: 0,
            },
            &mut playback,
        );
        assert!(!packed);
        assert_eq!(playback.rest, vec![7]);
        assert!(playback.roots.is_empty());
    }
}
