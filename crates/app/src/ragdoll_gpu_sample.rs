//! Sample-drive copies for the GPU ragdoll chain owner.
//!
//! An admitted GPU-sample root copies `anim_rotations` GPU→GPU into the
//! chain. The host uploads only the blend weights on that tick.

use std::collections::HashMap;

use ornis_animation::Skeleton;
use ornis_core::{ComponentStore, Entity};
use ornis_physics::gpu::AnimCopyBatch;
use ornis_render::ik::RagdollPoseSource;
use ornis_render::sample::SampleAnimSource;

use super::GpuRagdollChain;

impl GpuRagdollChain {
    /// Copies host `anim_rotations` when the GPU sample buffer is not the source.
    pub(super) fn stage_host_anim(
        &mut self,
        blend: &ornis_animation::RagdollBlend,
        from_host: bool,
    ) {
        if !from_host {
            return;
        }
        for (link, joint) in self.joint_of.iter().enumerate() {
            self.anim[link] = blend
                .anim_rotations
                .get(*joint)
                .copied()
                .unwrap_or(glam::Quat::IDENTITY);
        }
    }

    /// Records this chain's GPU→GPU anim copy into `batch`.
    pub(super) fn record_sample_anim(&self, batch: &mut AnimCopyBatch, anim: &SampleAnimSource) {
        batch.record(
            &self.solver,
            &anim.source,
            anim.joint_offset,
            &self.joint_of,
        );
    }

    /// Opens the tick's anim-copy batch on this chain's device.
    pub(super) fn begin_anim_copies(&self) -> AnimCopyBatch {
        self.solver.begin_anim_copies()
    }
}

/// Sample source of `root` when its joint count matches the skeleton.
pub(super) fn sample_anim_source<'a>(
    sample_anims: Option<&'a ComponentStore<SampleAnimSource>>,
    skeleton: &Skeleton,
    root: Entity,
) -> Option<&'a SampleAnimSource> {
    sample_anims
        .and_then(|lane| lane.get(root))
        .filter(|source| source.joints as usize == skeleton.joint_count())
}

/// Submits the recorded sample copies, then steps every staged chain.
pub(super) fn dispatch_stepped(
    chains: &HashMap<Entity, GpuRagdollChain>,
    stepped: &[Entity],
    copies: Option<AnimCopyBatch>,
    sample_anims: Option<&ComponentStore<SampleAnimSource>>,
    skeletons: Option<&ComponentStore<Skeleton>>,
    poses: Option<&mut ComponentStore<RagdollPoseSource>>,
    dt: f32,
) {
    if let Some(batch) = copies {
        batch.submit();
    }
    let mut poses = poses;
    for &root in stepped {
        let Some(chain) = chains.get(&root) else {
            continue;
        };
        let from_sample = skeletons
            .and_then(|lane| lane.get(root))
            .is_some_and(|skeleton| sample_anim_source(sample_anims, skeleton, root).is_some());
        chain.dispatch_tick(dt, from_sample);
        if let Some(poses) = poses.as_deref_mut() {
            poses.insert(root, chain.pose_source());
        }
    }
}
