// qual:allow(srp, file_length=351) reason: "one GPU chain owner: staging, the fixed-plan step and the pose hand-off share one runtime record; the device tests live in ragdoll_gpu/tests.rs"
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
use ornis_animation::{RagdollBlend, RagdollCompute, RagdollDesc, Skeleton};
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

/// Identity of the CPU chain and skeleton a device chain was built from:
/// a reinstall (new chain `Arc`) or a skeleton swap makes the staged records
/// stale, so the owner drops and rebuilds instead of stepping another
/// runtime's topology.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ChainIdentity {
    engine: usize,
    parents: usize,
    rest: usize,
    joints: u32,
}

impl ChainIdentity {
    /// Identity of `runtime`'s chain under `skeleton`; `None` on the G5 path
    /// (no chain engine) or a skeleton past `u32` joints.
    fn of(runtime: &RagdollRuntime, skeleton: &Skeleton) -> Option<Self> {
        let crate::ragdoll_runtime::RagdollChain::Aba(engine) = &runtime.chain else {
            return None;
        };
        Some(Self {
            engine: std::sync::Arc::as_ptr(engine) as usize,
            // The slice data pointers identify a skeleton allocation: a swap
            // replaces the `Arc`s, a clone keeps them.
            parents: skeleton.parents.as_ptr() as usize,
            rest: skeleton.rest.as_ptr() as usize,
            joints: u32::try_from(skeleton.parents.len()).ok()?,
        })
    }
}

/// Device chain of one ragdoll root plus the host records it stages.
struct GpuRagdollChain {
    solver: WgpuAbaSolver,
    staged: GpuAbaChain,
    /// The CPU chain and skeleton the staged records were built from.
    identity: ChainIdentity,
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
        let identity = ChainIdentity::of(runtime, skeleton)?;
        if device.0.limits().max_storage_buffers_per_shader_stage
            < ornis_physics::gpu::REQUIRED_STORAGE_BUFFERS
        {
            return None;
        }
        // A bone whose joint left the skeleton (a swapped skeleton with fewer
        // joints) cannot be staged: `set_pose` would panic on the slot.
        if desc
            .bones
            .iter()
            .any(|bone| usize::from(bone.joint) >= skeleton.parents.len())
        {
            return None;
        }
        let joints = identity.joints;
        let (bindings, bones, joint_of) = stage_bindings(desc, skeleton, runtime);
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
            identity,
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
    ///
    /// When `anim` is a GPU sample source, the chain copies those
    /// quaternions GPU→GPU and uploads only the blend weights.
    fn tick(
        &mut self,
        blend: &RagdollBlend,
        dt: f32,
        anim: Option<&ornis_render::sample::SampleAnimSource>,
    ) {
        self.stage_drive_weights(blend);
        self.stage_host_anim(blend, anim.is_none());
        let drive = GpuDriveTick {
            anim_rotations: &self.anim,
            weights: &self.weights,
            bones: &self.bones,
        };
        self.staged.set_drive(&drive);
        self.upload_tick_drive(anim);
        self.solver.submit(dt);
    }

    /// Copies blend weights into the link order the kernel drives.
    fn stage_drive_weights(&mut self, blend: &RagdollBlend) {
        for (link, joint) in self.joint_of.iter().enumerate() {
            self.weights[link] = blend.weights.get(*joint).map_or(0.0, |weight| weight.get());
        }
    }

    /// Copies host `anim_rotations` when the GPU sample buffer is not the source.
    fn stage_host_anim(&mut self, blend: &RagdollBlend, from_host: bool) {
        if !from_host {
            return;
        }
        for (link, joint) in self.joint_of.iter().enumerate() {
            self.anim[link] = blend
                .anim_rotations
                .get(*joint)
                .copied()
                .unwrap_or(Quat::IDENTITY);
        }
    }

    /// Uploads weights and, when the sample pass owns the quaternions, copies them on the device.
    fn upload_tick_drive(&self, anim: Option<&ornis_render::sample::SampleAnimSource>) {
        if let Some(source) = anim {
            self.solver.upload_drive_weights(&self.staged);
            self.solver
                .copy_anim_from(&source.source, source.joint_offset, &self.joint_of);
        } else {
            self.solver.upload_drive(&self.staged);
        }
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

/// Host records of one chain, per bone in description order: the pose binding
/// (skeleton joint slot, parent bone, the parent's accumulated bind scale the
/// inverse seam divides out), the drive binding, and the joint slot of every
/// link.
fn stage_bindings(
    desc: &RagdollDesc,
    skeleton: &Skeleton,
    runtime: &RagdollRuntime,
) -> (Vec<GpuPoseBinding>, Vec<GpuDriveBone>, Vec<usize>) {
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
    (bindings, bones, joint_of)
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

/// Drops the device chain of `root` and its published pose when the live
/// runtime or skeleton no longer matches the records it was built from.
fn retire_stale(
    chains: &mut HashMap<Entity, GpuRagdollChain>,
    poses: Option<&mut ComponentStore<RagdollPoseSource>>,
    root: Entity,
    runtime: &RagdollRuntime,
    skeleton: &Skeleton,
) {
    let stale = chains
        .get(&root)
        .is_some_and(|chain| ChainIdentity::of(runtime, skeleton) != Some(chain.identity));
    if !stale {
        return;
    }
    chains.remove(&root);
    if let Some(poses) = poses {
        poses.remove(root);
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
            .reads_lane::<RagdollRuntime>()
            .reads_lane::<Skeleton>()
            .reads_lane::<ornis_render::sample::SampleAnimSource>()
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
        let blends = store.read_lane::<RagdollBlend>();
        let sample_anims = store.read_lane::<ornis_render::sample::SampleAnimSource>();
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
            // A reinstall or a skeleton swap replaces the records the device
            // chain was built from: drop it (and its pose) and rebuild below.
            retire_stale(
                &mut chains.chains,
                poses.as_deref_mut(),
                root,
                runtime,
                skeleton,
            );
            let Some(blend) = blends.as_ref().and_then(|lane| lane.get(root)) else {
                continue;
            };
            // Only a live weight dispatches. Without one (Animated settled,
            // or every pin at zero) the last pose is stale: drop the hand-off
            // instead of letting the IK pass blend it. A fade or a pin keeps
            // its decaying weight live, so the blend follows it down instead
            // of snapping at the end.
            if !blend.weights.iter().any(|weight| weight.get() > 0.0) {
                if let Some(poses) = poses.as_deref_mut() {
                    poses.remove(root);
                }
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
            let sample_anim = sample_anims
                .as_ref()
                .and_then(|lane| lane.get(root))
                .filter(|source| source.joints as usize == skeleton.joint_count());
            chain.tick(blend, dt, sample_anim);
            if let Some(poses) = poses.as_deref_mut() {
                poses.insert(root, chain.pose_source());
            }
        }
    }
}

#[cfg(test)]
mod tests;
