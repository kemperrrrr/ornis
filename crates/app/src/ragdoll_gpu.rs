//! GPU ABA chain owner on the fixed plan (`docs/ragdoll-design.md` §8.7):
//! one device-resident chain per ragdoll root that opted into
//! [`RagdollCompute::Gpu`], stepped next to the CPU chain, and its pose
//! published as a [`RagdollPoseSource`] for the render IK pass to copy
//! GPU→GPU into its ragdoll region.
//!
//! The device and queue are the render context's ECS resources
//! ([`GpuDevice`]/[`GpuQueue`]): the app never creates a device and never
//! touches wgpu types directly. Without those resources (headless test, a
//! host without a renderer) the system does nothing and the CPU chain stays
//! the only owner.
//!
//! The GPU chain is a mirror seeded from the CPU chain when it is created:
//! the CPU blend stays the fallback until the drive targets can come from a
//! GPU sample of the animation tree (§8.7), so both chains step while the
//! GPU placement is on. Contact impulses folded into the CPU chain are not
//! mirrored yet.

use std::collections::HashMap;
use std::sync::Mutex;

use glam::{Quat, Vec3};
use ornis_animation::{RagdollBlend, RagdollCompute, RagdollDesc, RagdollMode, Skeleton};
use ornis_core::{
    ComponentStore, Engine, Entity, FixedTime, Resources, SmartStore, System, SystemAccess,
};
use ornis_physics::gpu::{
    GpuAbaChain, GpuDriveBone, GpuDriveTick, GpuPoseBinding, GpuPoseInput, WgpuAbaSolver,
};
use ornis_render::gpu_resources::{GpuDevice, GpuQueue};
use ornis_render::ik::RagdollPoseSource;

use crate::ragdoll_runtime::RagdollRuntime;
use crate::ragdoll_sync::DRIVE_STIFFNESS;

/// Device chain of one ragdoll root plus the host records it stages.
struct GpuRagdollChain {
    solver: WgpuAbaSolver,
    staged: GpuAbaChain,
    /// Drive input per link, refilled in place every tick (no per-tick
    /// allocation once warm).
    anim: Vec<Quat>,
    weights: Vec<f32>,
    bones: Vec<GpuDriveBone>,
    /// Skeleton joint slot of every link (description order).
    joint_of: Vec<usize>,
    /// Skeleton joint count of the pose output.
    joints: u32,
}

impl GpuRagdollChain {
    /// Builds the device chain of `runtime` from the CPU chain's current
    /// state and uploads it: the mirror starts in phase with the CPU chain.
    /// `None` without a chain engine (G5), when the device cannot bind the
    /// kernel's storage buffers, or when the runtime cannot be read.
    fn new(
        device: &GpuDevice,
        queue: &GpuQueue,
        runtime: &RagdollRuntime,
        desc: &RagdollDesc,
        skeleton: &Skeleton,
    ) -> Option<Self> {
        if runtime.is_g5()
            || device.0.limits().max_storage_buffers_per_shader_stage
                < ornis_physics::gpu::REQUIRED_STORAGE_BUFFERS
        {
            return None;
        }
        let joints = u32::try_from(skeleton.parents.len()).ok()?;
        let bind = runtime.bind_frames();
        let parents = runtime.parents();
        let mut bindings = Vec::with_capacity(desc.bones.len());
        let mut bones = Vec::with_capacity(desc.bones.len());
        let mut joint_of = Vec::with_capacity(desc.bones.len());
        for (index, bone) in desc.bones.iter().enumerate() {
            let joint = usize::from(bone.joint);
            let parent = parents.get(index).copied().flatten();
            bindings.push(GpuPoseBinding {
                joint: u32::from(bone.joint),
                parent,
                // The inverse seam divides the parent's accumulated bind
                // scale out; the kernel gets the same factor here.
                parent_scale: parent
                    .and_then(|parent| bind.get(parent))
                    .map(|frame| frame.2)
                    .unwrap_or(Vec3::ONE),
            });
            bones.push(GpuDriveBone {
                rest_rotation: skeleton
                    .rest
                    .get(joint)
                    .map(|rest| rest.rotation)
                    .unwrap_or(Quat::IDENTITY),
                axis: bone.axis,
                stiffness: DRIVE_STIFFNESS,
                damping: bone.motor.damping,
                max_torque: bone.motor.max_torque,
            });
            joint_of.push(joint);
        }
        let anim = vec![Quat::IDENTITY; desc.bones.len()];
        let weights = vec![0.0; desc.bones.len()];
        let staged = runtime.with_engine(|engine| {
            let drive = GpuDriveTick {
                anim_rotations: &anim,
                weights: &weights,
                bones: &bones,
            };
            let mut staged = GpuAbaChain::capture(engine, &drive);
            staged.set_pose(&GpuPoseInput {
                bindings: &bindings,
                joints,
            });
            staged
        })?;
        let solver = WgpuAbaSolver::new_with_pose(
            std::sync::Arc::new(device.0.clone()),
            std::sync::Arc::new(queue.0.clone()),
            staged.link_count,
            joints as usize,
        );
        // The first upload carries the assembled chain (constants, state,
        // order); every later tick only refreshes the drive lanes.
        solver.upload(&staged);
        Some(Self {
            solver,
            staged,
            anim,
            weights,
            bones,
            joint_of,
            joints,
        })
    }

    /// Stages one tick of drive input from the live blend (`anim_rotations`
    /// and weights are indexed by joint, the kernel by link) and dispatches
    /// the chain step without waiting.
    fn tick(&mut self, blend: &RagdollBlend, dt: f32) {
        for (link, joint) in self.joint_of.iter().enumerate() {
            self.anim[link] = blend
                .anim_rotations
                .get(*joint)
                .copied()
                .unwrap_or(Quat::IDENTITY);
            self.weights[link] = blend.weights.get(*joint).map_or(0.0, |weight| weight.get());
        }
        let drive = GpuDriveTick {
            anim_rotations: &self.anim,
            weights: &self.weights,
            bones: &self.bones,
        };
        self.staged.set_drive(&drive);
        self.solver.upload_drive(&self.staged);
        self.solver.submit(dt);
    }

    /// The pose hand-off of this chain: the device buffer the render pass
    /// copies into its ragdoll records.
    fn pose_source(&self) -> RagdollPoseSource {
        RagdollPoseSource {
            source: self.solver.pose_buffer().clone(),
            source_offset: 0,
            joints: self.joints,
        }
    }
}

/// Device chains of the GPU ragdoll roots, keyed by skeleton root: a hot
/// resource behind a [`Mutex`] (systems run against `&Resources`), like the
/// render context's GPU resources.
#[derive(Default)]
pub struct GpuRagdollChains {
    chains: HashMap<Entity, GpuRagdollChain>,
    /// Roots whose chain was pruned this tick: scratch reused so the steady
    /// state does not allocate.
    stale: Vec<Entity>,
}

/// Whether `root` is placed on the GPU (`RagdollCompute::Gpu`): only those
/// roots get a device chain and a published pose.
fn gpu_placed(root: Entity, computes: Option<&ComponentStore<RagdollCompute>>) -> bool {
    computes.is_some_and(|lane| lane.get(root).copied().unwrap_or_default().is_gpu())
}

/// Drops chains whose root vanished or left the GPU placement, and the pose
/// sources they published (the device buffers drop with the chain). `stale`
/// is the owner's scratch, so the steady state does not allocate.
fn prune(
    owner: &mut GpuRagdollChains,
    runtimes: &ComponentStore<RagdollRuntime>,
    computes: Option<&ComponentStore<RagdollCompute>>,
    mut poses: Option<&mut ComponentStore<RagdollPoseSource>>,
) {
    let GpuRagdollChains { chains, stale } = owner;
    stale.clear();
    chains.retain(|root, _| {
        let keep = runtimes.contains(*root) && gpu_placed(*root, computes);
        if !keep {
            stale.push(*root);
        }
        keep
    });
    if let Some(poses) = poses.as_mut() {
        for root in stale.drain(..) {
            poses.remove(root);
        }
    }
}

/// Installs the GPU ragdoll chain owner into `engine`: the chain resource,
/// the pose-source lane and the fixed-plan system after `ragdoll_sync`.
///
/// Idempotent: a second call is a no-op. The system does nothing until the
/// render context's [`GpuDevice`]/[`GpuQueue`] resources exist, so hosts
/// install it before or after the renderer without ordering constraints.
pub fn install_gpu_ragdoll(engine: &mut Engine) {
    if engine
        .fixed_schedule()
        .mermaid()
        .contains("gpu_ragdoll_sync")
    {
        return;
    }
    if let Some(store) = engine.world_mut().store_mut() {
        store.register::<RagdollPoseSource>();
    }
    engine
        .world_mut()
        .insert(Mutex::new(GpuRagdollChains::default()));
    engine.fixed_schedule_mut().add_system(GpuRagdollSync);
    // Registration order is the plan order for unrelated systems; the
    // explicit edge pins the drive contract where both exist. The edge is
    // forward (ragdoll registered first), the only direction the plan honors.
    let _ = engine
        .fixed_schedule_mut()
        .try_order_before("ragdoll_sync", "gpu_ragdoll_sync");
}

/// Fixed-plan system stepping every GPU-placed ragdoll chain and publishing
/// its pose for the render IK pre-pass.
pub struct GpuRagdollSync;

impl System for GpuRagdollSync {
    fn name(&self) -> &'static str {
        "gpu_ragdoll_sync"
    }

    fn access(&self) -> SystemAccess {
        // Cold `RagdollDesc` has no declaration slot, like in `ragdoll_sync`.
        SystemAccess::new()
            .reads::<FixedTime>()
            .reads::<SmartStore>()
            .reads::<GpuDevice>()
            .reads::<GpuQueue>()
            .reads_lane::<RagdollBlend>()
            .reads_lane::<RagdollCompute>()
            .reads_lane::<RagdollMode>()
            .reads_lane::<RagdollRuntime>()
            .reads_lane::<Skeleton>()
            .writes_lane::<RagdollPoseSource>()
            .writes::<Mutex<GpuRagdollChains>>()
    }

    fn run(&self, resources: &Resources) {
        let (Some(store), Some(device), Some(queue), Some(chains), Some(time)) = (
            resources.get::<SmartStore>(),
            resources.get::<GpuDevice>(),
            resources.get::<GpuQueue>(),
            resources.get::<Mutex<GpuRagdollChains>>(),
            resources.get::<FixedTime>(),
        ) else {
            return;
        };
        let mut chains = chains
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let Some(runtimes) = store.read_lane::<RagdollRuntime>() else {
            return;
        };
        let computes = store.read_lane::<RagdollCompute>();
        let modes = store.read_lane::<RagdollMode>();
        let blends = store.read_lane::<RagdollBlend>();
        let skeletons = store.read_lane::<Skeleton>();
        let descs = store.read_cold_lane::<RagdollDesc>();
        let mut poses = store.write_lane::<RagdollPoseSource>();
        prune(
            &mut chains,
            &runtimes,
            computes.as_deref(),
            poses.as_deref_mut(),
        );
        let dt = time.delta_seconds();
        for &root in &runtimes.entities {
            if !gpu_placed(root, computes.as_deref()) {
                continue;
            }
            let Some(runtime) = runtimes.get(root) else {
                continue;
            };
            let Some(skeleton) = skeletons.as_ref().and_then(|lane| lane.get(root)) else {
                continue;
            };
            let mode = modes
                .as_ref()
                .and_then(|lane| lane.get(root).copied())
                .unwrap_or(RagdollMode::Animated);
            let Some(blend) = blends.as_ref().and_then(|lane| lane.get(root)) else {
                continue;
            };
            // Animated sleeps (weights zero, the pose would be stale) and an
            // all-zero blend has nothing to blend: no dispatch, no hand-off.
            if matches!(mode, RagdollMode::Animated)
                || !blend.weights.iter().any(|weight| weight.get() > 0.0)
            {
                continue;
            }
            if let std::collections::hash_map::Entry::Vacant(slot) = chains.chains.entry(root) {
                let Some(desc) = descs.as_ref().and_then(|descs| descs.get(root)) else {
                    continue;
                };
                let Some(chain) = GpuRagdollChain::new(device, queue, runtime, desc, skeleton)
                else {
                    continue;
                };
                slot.insert(chain);
            }
            let Some(chain) = chains.chains.get_mut(&root) else {
                continue;
            };
            chain.tick(blend, dt);
            if let Some(poses) = poses.as_deref_mut() {
                poses.insert(root, chain.pose_source());
            }
        }
    }
}

#[cfg(test)]
mod tests;
