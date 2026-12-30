//! Remembers which clips shaped a GPU-sample root's host rest pose.
//!
//! The GPU pass writes the live locals. The host pose stays at rest, so a
//! later frame keeps it while those clips stay the same.

use std::cell::RefCell;
use std::collections::HashMap;

use ornis_core::{Entity, SmartStore};

use crate::{
    ClipId, IkLocalPose, IkNodeTrack, SkelClip, SkelFade, SkelLayerStack, SkelPlayer, SkelTree,
    SkelTreePlayer, Skeleton, TreeNodeDef,
};

thread_local! {
    static POSE_CLIPS: RefCell<HashMap<Entity, Vec<ClipId>>> = RefCell::new(HashMap::new());
}

/// Whether `root` still plays the clips recorded when its rest pose was filled.
pub(crate) fn cached_clips_unchanged(store: &SmartStore, root: Entity) -> bool {
    let clips = playback_clip_key(store, root);
    POSE_CLIPS.with(|cache| cache.borrow().get(&root).is_some_and(|seen| *seen == clips))
}

/// Records the clips that shaped the rest pose just published for `root`.
pub(crate) fn remember_pose_clips(store: &SmartStore, root: Entity) {
    let clips = playback_clip_key(store, root);
    POSE_CLIPS.with(|cache| {
        cache.borrow_mut().insert(root, clips);
    });
}

/// Clip key checked every frame: the base clip, or every tree leaf.
fn playback_clip_key(store: &SmartStore, root: Entity) -> Vec<ClipId> {
    if store
        .read_lane::<SkelTreePlayer>()
        .is_some_and(|lane| lane.get(root).is_some())
    {
        return root_clip_ids(store, root);
    }
    let mut clips = Vec::new();
    if let Some(player) = store
        .read_lane::<SkelPlayer>()
        .as_ref()
        .and_then(|lane| lane.get(root))
    {
        clips.push(player.clip);
    }
    if let Some(fade) = store
        .read_lane::<SkelFade>()
        .as_ref()
        .and_then(|lane| lane.get(root))
    {
        clips.push(fade.from.clip);
    }
    if let Some(stack) = store
        .read_lane::<SkelLayerStack>()
        .as_ref()
        .and_then(|lane| lane.get(root))
    {
        for layer in &stack.layers {
            clips.push(layer.player.clip);
        }
    }
    clips
}

/// Clip ids that shape `root` this frame.
fn root_clip_ids(store: &SmartStore, root: Entity) -> Vec<ClipId> {
    let mut clip_ids = Vec::new();
    let trees = store.read_cold_lane::<SkelTree>();
    if let Some(tree) = trees.as_ref().and_then(|lane| lane.get(root)) {
        for node in &tree.nodes {
            if let TreeNodeDef::Clip { clip } = node {
                clip_ids.push(*clip);
            }
        }
    } else if let Some(player) = store
        .read_lane::<SkelPlayer>()
        .as_ref()
        .and_then(|lane| lane.get(root))
    {
        clip_ids.push(player.clip);
        if let Some(fade) = store
            .read_lane::<SkelFade>()
            .as_ref()
            .and_then(|lane| lane.get(root))
        {
            clip_ids.push(fade.from.clip);
        }
    }
    if let Some(stack) = store
        .read_lane::<SkelLayerStack>()
        .as_ref()
        .and_then(|lane| lane.get(root))
    {
        for layer in &stack.layers {
            clip_ids.push(layer.player.clip);
        }
    }
    clip_ids
}

/// Publishes the node-track metadata of an admitted GPU-sample root.
///
/// Locals stay at rest: the compute pass writes the real pre-IK pose into
/// the GPU buffer, and the host never uploads those words.
pub fn publish_gpu_sample_pose(store: &SmartStore, root: Entity) {
    let Some(mut poses) = store.write_lane::<IkLocalPose>() else {
        return;
    };
    fill_gpu_sample_pose(store, root, &mut poses);
}

/// Same publication as [`publish_gpu_sample_pose`], using a pose lane the
/// sample pass already holds.
pub(crate) fn fill_gpu_sample_pose(
    store: &SmartStore,
    root: Entity,
    poses: &mut ornis_core::ComponentStore<IkLocalPose>,
) {
    let Some(skeletons) = store.read_lane::<Skeleton>() else {
        return;
    };
    let Some(skeleton) = skeletons.get(root) else {
        return;
    };
    // The GPU sample writes the live pose. The host pose stays at rest, so a
    // later frame keeps it while the root's clips stay the same.
    if poses.get(root).is_some_and(|pose| {
        pose.locals.len() == skeleton.joint_count() && pose.nodes.is_empty() && !pose.node_tracks
    }) && cached_clips_unchanged(store, root)
    {
        return;
    }
    if poses.get(root).is_none() {
        poses.insert(root, IkLocalPose::default());
    }
    let Some(pose) = poses.get_mut(root) else {
        return;
    };
    pose.locals.clear();
    pose.locals.extend(skeleton.rest.iter().copied());
    pose.nodes.clear();
    let Some(clips) = store.read_cold_lane::<SkelClip>() else {
        pose.node_tracks = false;
        remember_pose_clips(store, root);
        return;
    };
    let clip_ids = root_clip_ids(store, root);
    let mut painted = vec![false; skeleton.joint_count()];
    for clip in clip_ids {
        let Some(def) = clips.get(clip.0) else {
            continue;
        };
        for track in &def.tracks {
            let joint = track.joint.index();
            if joint >= painted.len() || painted[joint] {
                continue;
            }
            painted[joint] = true;
            let Some(node) = track.node else {
                continue;
            };
            if pose.nodes.iter().any(|entry| entry.node == node) {
                continue;
            }
            pose.nodes.push(IkNodeTrack {
                joint: track.joint,
                node,
                translation: !track.translation.keys.is_empty(),
                rotation: !track.rotation.keys.is_empty(),
                scale: !track.scale.keys.is_empty(),
            });
        }
    }
    pose.node_tracks = !pose.nodes.is_empty();
    remember_pose_clips(store, root);
}
