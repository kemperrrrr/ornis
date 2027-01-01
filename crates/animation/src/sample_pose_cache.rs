//! Remembers which clips shaped a GPU-sample root's host rest pose.
//!
//! The GPU pass writes the live locals. The host pose stays at rest, so a
//! later frame keeps it while those clips stay the same.

use std::cell::RefCell;

use ornis_core::{ColdComponentStore, ComponentStore, Entity, SmartStore};

use crate::{
    ClipId, IkLocalPose, IkNodeTrack, SkelClip, SkelFade, SkelLayerStack, SkelPlayer, SkelTree,
    SkelTreePlayer, Skeleton, TreeNodeDef,
};

/// Cached clip key of one root: the entity generation, the joint count and
/// the clips that shaped its rest pose. Indexed by entity slot, so the check
/// is O(1).
type ClipEntry = Option<(u32, u32, Vec<ClipId>)>;

thread_local! {
    static POSE_CLIPS: RefCell<Vec<ClipEntry>> = const { RefCell::new(Vec::new()) };
}

/// Lanes the per-root pose cache reads, borrowed once per sample pass.
pub(crate) struct PoseCacheLanes<'a> {
    pub(crate) skeletons: &'a ComponentStore<Skeleton>,
    pub(crate) players: Option<&'a ComponentStore<SkelPlayer>>,
    pub(crate) fades: Option<&'a ComponentStore<SkelFade>>,
    pub(crate) layers: Option<&'a ComponentStore<SkelLayerStack>>,
    pub(crate) tree_players: Option<&'a ComponentStore<SkelTreePlayer>>,
    pub(crate) trees: Option<&'a ColdComponentStore<SkelTree>>,
    pub(crate) clips: Option<&'a ColdComponentStore<SkelClip>>,
}

impl PoseCacheLanes<'_> {
    /// Whether `root`'s published rest pose still matches `joints` and the
    /// clips it was filled from.
    fn pose_matches(&self, root: Entity, joints: usize) -> bool {
        let is_tree = self
            .tree_players
            .is_some_and(|lane| lane.get(root).is_some());
        POSE_CLIPS.with(|cache| {
            let cache = cache.borrow();
            let Some((generation, seen_joints, seen)) = cache
                .get(root.entity_id().index())
                .and_then(|entry| entry.as_ref())
            else {
                return false;
            };
            if *generation != root.generation() || *seen_joints as usize != joints {
                return false;
            }
            if is_tree {
                return *seen == self.clip_ids(root);
            }
            let mut index = 0usize;
            let mut same = |clip: ClipId| {
                let ok = seen.get(index) == Some(&clip);
                index += 1;
                ok
            };
            if let Some(player) = self.players.and_then(|lane| lane.get(root))
                && !same(player.clip)
            {
                return false;
            }
            if let Some(fade) = self.fades.and_then(|lane| lane.get(root))
                && !same(fade.from.clip)
            {
                return false;
            }
            if let Some(stack) = self.layers.and_then(|lane| lane.get(root)) {
                for layer in &stack.layers {
                    if !same(layer.player.clip) {
                        return false;
                    }
                }
            }
            index == seen.len()
        })
    }

    /// Records the clips that shaped the rest pose just published for `root`.
    fn remember(&self, root: Entity, joints: usize) {
        let clips = self.clip_ids(root);
        POSE_CLIPS.with(|cache| {
            let mut cache = cache.borrow_mut();
            let index = root.entity_id().index();
            if cache.len() <= index {
                cache.resize_with(index + 1, || None);
            }
            cache[index] = Some((root.generation(), joints as u32, clips));
        });
    }

    /// Clip ids that shape `root` this frame.
    fn clip_ids(&self, root: Entity) -> Vec<ClipId> {
        let mut clip_ids = Vec::new();
        if self
            .tree_players
            .is_some_and(|lane| lane.get(root).is_some())
        {
            if let Some(tree) = self.trees.and_then(|lane| lane.get(root)) {
                for node in &tree.nodes {
                    if let TreeNodeDef::Clip { clip } = node {
                        clip_ids.push(*clip);
                    }
                }
            } else if let Some(player) = self.players.and_then(|lane| lane.get(root)) {
                clip_ids.push(player.clip);
                if let Some(fade) = self.fades.and_then(|lane| lane.get(root)) {
                    clip_ids.push(fade.from.clip);
                }
            }
        } else {
            if let Some(player) = self.players.and_then(|lane| lane.get(root)) {
                clip_ids.push(player.clip);
            }
            if let Some(fade) = self.fades.and_then(|lane| lane.get(root)) {
                clip_ids.push(fade.from.clip);
            }
        }
        if let Some(stack) = self.layers.and_then(|lane| lane.get(root)) {
            for layer in &stack.layers {
                clip_ids.push(layer.player.clip);
            }
        }
        clip_ids
    }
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
    poses: &mut ComponentStore<IkLocalPose>,
) {
    let Some(skeletons) = store.read_lane::<Skeleton>() else {
        return;
    };
    let players = store.read_lane::<SkelPlayer>();
    let fades = store.read_lane::<SkelFade>();
    let layers = store.read_lane::<SkelLayerStack>();
    let tree_players = store.read_lane::<SkelTreePlayer>();
    let trees = store.read_cold_lane::<SkelTree>();
    let clips = store.read_cold_lane::<SkelClip>();
    let lanes = PoseCacheLanes {
        skeletons: &skeletons,
        players: players.as_deref().filter(|lane| !lane.is_empty()),
        fades: fades.as_deref().filter(|lane| !lane.is_empty()),
        layers: layers.as_deref().filter(|lane| !lane.is_empty()),
        tree_players: tree_players.as_deref().filter(|lane| !lane.is_empty()),
        trees: trees.as_deref().filter(|lane| !lane.is_empty()),
        clips: clips.as_deref().filter(|lane| !lane.is_empty()),
    };
    fill_gpu_sample_pose_with(&lanes, root, poses);
}

/// Same publication as [`fill_gpu_sample_pose`] with every lane borrowed
/// once by the sample pass.
pub(crate) fn fill_gpu_sample_pose_with(
    lanes: &PoseCacheLanes<'_>,
    root: Entity,
    poses: &mut ComponentStore<IkLocalPose>,
) {
    let Some(skeleton) = lanes.skeletons.get(root) else {
        return;
    };
    let joints = skeleton.joint_count();
    // The GPU sample writes the live pose. The host pose stays at rest, so a
    // later frame keeps it while the root's joints and clips stay the same.
    if let Some(pose) = poses.get(root)
        && pose.locals.len() == joints
        && pose.nodes.is_empty()
        && !pose.node_tracks
        && lanes.pose_matches(root, joints)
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
    let Some(clips) = lanes.clips else {
        pose.node_tracks = false;
        lanes.remember(root, joints);
        return;
    };
    let clip_ids = lanes.clip_ids(root);
    let mut painted = vec![false; joints];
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
    lanes.remember(root, joints);
}
