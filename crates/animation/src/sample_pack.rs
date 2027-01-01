//! Packs one frame of GPU-sample tables from the animation lanes.
//!
//! The kernel reads a concatenated library plus per-root playback records.
//! This module walks admitted roots and builds that block; a root that
//! cannot pack stays off the GPU scene and the CPU sampler keeps it.

use std::sync::Arc;

use ornis_core::{Entity, SmartStore};

use crate::sample_gpu::{SampleGpuRequest, SampleMode, ragdoll_gpu, ragdoll_live};
use crate::{
    IkMode, JointMask, RagdollBlend, RagdollCompute, RetargetMap, SkelClip, SkelFade, SkelInertia,
    SkelLayerStack, SkelPlayer, SkelTree, SkelTreePlayer, Skeleton, TreeNodeDef,
};

/// One admitted root's slice of the concatenated output buffers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SampleRootSlice {
    /// Skeleton root.
    pub root: Entity,
    /// Locals / anim offset in joints.
    pub joint_offset: u32,
    /// Joint count.
    pub joints: u32,
}

/// Packed GPU-sample scene of one frame.
///
/// The three word tables are shared handles: a cursor-only frame reuses the
/// cached scene and only rewrites the playback cursor words in place, so
/// handing the scene to the sample pass and to extraction is a handle bump
/// instead of a copy of every root record.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SampleScene {
    /// Root playback records.
    pub roots: Arc<[u32]>,
    /// Flattened library plus playback tables.
    pub library: Arc<[u32]>,
    /// Scratch words (`joints · 12` per scratch slot).
    pub scratch_words: u32,
    /// Locals output words.
    pub locals_words: u32,
    /// `anim_rotations` output words (`joints · 4`).
    pub anim_words: u32,
    /// Per-root output slices, in dispatch order.
    pub slices: Arc<[SampleRootSlice]>,
    /// Words of [`Self::library`] that are the clip tables, including the
    /// header. The playback tail after this prefix changes every frame;
    /// the clip tables change only when a clip changes.
    pub clip_words: u32,
}

/// Whether the CPU sampler may skip `root` this frame.
///
/// The root must pack into this frame's sample scene — the same verdict
/// [`crate::pack_sample_scene`] uses, including a pending [`SkelInertia`],
/// a layer stack whose mask lane is missing, and a tree [`crate::pack_sample_root`]
/// rejects. A live ragdoll also waits for [`crate::SampleGpuReady`]: the
/// first admitted frame still samples on the CPU so the drive tick has
/// `anim_rotations` before the GPU buffer exists.
///
/// Call this only when the sample pass is not already holding the
/// [`RagdollBlend`] or [`SkelInertia`] write lock. The sample pass itself
/// uses the held-guard skip so those lanes are not locked a second time.
pub fn sample_gpu_skips_cpu(store: &SmartStore, root: Entity) -> bool {
    let blend = store
        .read_lane::<RagdollBlend>()
        .and_then(|lane| lane.get(root).cloned());
    let inertia = store
        .read_lane::<SkelInertia>()
        .and_then(|lane| lane.get(root).cloned());
    sample_gpu_skips_cpu_held(store, root, blend.as_ref(), inertia.as_ref())
}

/// Same skip verdict as [`sample_gpu_skips_cpu`], using the blend and
/// inertia the sample pass already borrowed.
///
/// `collect_pose_work` holds the [`RagdollBlend`] and [`SkelInertia`] write
/// locks for the whole pose walk. Re-reading those lanes would deadlock
/// the non-reentrant `RwLock`.
pub(crate) fn sample_gpu_skips_cpu_held(
    store: &SmartStore,
    root: Entity,
    blend: Option<&RagdollBlend>,
    inertia: Option<&SkelInertia>,
) -> bool {
    if !crate::sample_scene::sample_root_packs_held(store, root, blend, inertia) {
        return false;
    }
    if !ragdoll_live(blend) {
        return true;
    }
    store
        .read_lane::<crate::SampleGpuReady>()
        .is_some_and(|lane| lane.contains(root))
}

/// Same skip verdict as [`sample_gpu_skips_cpu_held`] with the packed-root
/// lookup and the ready lane already borrowed by the caller.
pub(crate) fn sample_gpu_skips_cpu_packed(
    store: &SmartStore,
    root: Entity,
    blend: Option<&RagdollBlend>,
    inertia: Option<&SkelInertia>,
    packed: Option<&crate::sample_frame::PackedRoots>,
    ready: Option<&ornis_core::ComponentStore<crate::SampleGpuReady>>,
) -> bool {
    let packs = match packed {
        Some(packed) => packed.contains(root),
        None => crate::sample_scene::sample_root_packs_held(store, root, blend, inertia),
    };
    if !packs {
        return false;
    }
    if !ragdoll_live(blend) {
        return true;
    }
    match ready {
        Some(lane) => lane.contains(root),
        None => store
            .read_lane::<crate::SampleGpuReady>()
            .is_some_and(|lane| lane.contains(root)),
    }
}

/// Whether `root` asked for GPU sample and admission accepts it.
pub fn sample_gpu_admitted(store: &SmartStore, root: Entity) -> bool {
    let blend = store
        .read_lane::<RagdollBlend>()
        .and_then(|lane| lane.get(root).cloned());
    sample_gpu_admitted_with_blend(store, root, blend.as_ref())
}

pub(crate) fn sample_gpu_admitted_held(
    store: &SmartStore,
    root: Entity,
    blend: Option<&RagdollBlend>,
) -> bool {
    sample_gpu_admitted_with_blend(store, root, blend)
}

fn sample_gpu_admitted_with_blend(
    store: &SmartStore,
    root: Entity,
    blend: Option<&RagdollBlend>,
) -> bool {
    let skeletons = store.read_lane::<Skeleton>();
    let Some(skeleton) = skeletons.as_ref().and_then(|lane| lane.get(root)) else {
        return false;
    };
    let mode = store
        .read_lane::<SampleMode>()
        .and_then(|lane| lane.get(root).copied())
        .unwrap_or_default();
    let ik_mode = store
        .read_lane::<IkMode>()
        .and_then(|lane| lane.get(root).copied())
        .unwrap_or_default();
    let retargeted = store
        .read_cold_lane::<RetargetMap>()
        .is_some_and(|lane| lane.contains(root));
    let ragdoll = ragdoll_live(blend);
    let compute = store
        .read_lane::<RagdollCompute>()
        .and_then(|lane| lane.get(root).copied());
    let layers = store
        .read_lane::<SkelLayerStack>()
        .and_then(|lane| lane.get(root).map(|stack| stack.layers.len() as u32))
        .unwrap_or(0);
    let nodes = store
        .read_cold_lane::<SkelTree>()
        .and_then(|lane| lane.get(root).map(|tree| tree.nodes.len() as u32))
        .unwrap_or(0);
    SampleGpuRequest {
        mode,
        ik_mode,
        skeleton,
        retargeted,
        ragdoll,
        ragdoll_gpu: ragdoll_gpu(compute),
        clips_ready: clips_ready(store, root),
        masks_ready: masks_ready(store, root, skeleton.joint_count()),
        layers,
        tree_ready: tree_ready(store, root),
        nodes,
    }
    .admit()
    .is_ok()
}

fn clips_ready(store: &SmartStore, root: Entity) -> bool {
    let Some(clips) = store.read_cold_lane::<SkelClip>() else {
        return false;
    };
    let trees = store.read_cold_lane::<SkelTree>();
    if let Some(tree) = trees.as_ref().and_then(|lane| lane.get(root)) {
        return tree.nodes.iter().all(|node| match node {
            TreeNodeDef::Clip { clip } => clips.get(clip.0).is_some(),
            _ => true,
        });
    }
    let players = store.read_lane::<SkelPlayer>();
    let Some(player) = players.as_ref().and_then(|lane| lane.get(root)) else {
        return false;
    };
    if clips.get(player.clip.0).is_none() {
        return false;
    }
    let fades = store.read_lane::<SkelFade>();
    if let Some(fade) = fades.as_ref().and_then(|lane| lane.get(root))
        && clips.get(fade.from.clip.0).is_none()
    {
        return false;
    }
    let stacks = store.read_lane::<SkelLayerStack>();
    if let Some(stack) = stacks.as_ref().and_then(|lane| lane.get(root))
        && stack
            .layers
            .iter()
            .any(|layer| clips.get(layer.player.clip.0).is_none())
    {
        return false;
    }
    true
}

fn masks_ready(store: &SmartStore, root: Entity, joints: usize) -> bool {
    let stacks = store.read_lane::<SkelLayerStack>();
    let Some(stack) = stacks.as_ref().and_then(|lane| lane.get(root)) else {
        return true;
    };
    let Some(masks) = store.read_cold_lane::<JointMask>() else {
        return stack.layers.is_empty();
    };
    stack.layers.iter().all(|layer| {
        masks
            .get(layer.mask.0)
            .is_some_and(|mask| mask.weights.len() == joints)
    })
}

fn tree_ready(store: &SmartStore, root: Entity) -> bool {
    let trees = store.read_cold_lane::<SkelTree>();
    let Some(tree) = trees.as_ref().and_then(|lane| lane.get(root)) else {
        return true;
    };
    let leaves = tree
        .nodes
        .iter()
        .filter(|node| matches!(node, TreeNodeDef::Clip { .. }))
        .count();
    store
        .read_lane::<SkelTreePlayer>()
        .and_then(|lane| lane.get(root).map(|player| player.leaves.len() == leaves))
        .unwrap_or(false)
}
