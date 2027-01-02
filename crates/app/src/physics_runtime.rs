//! Domain systems that connect the core frame host to sequential-impulse physics,
//! XPBD soft bodies and backend-neutral render extraction.
//!
//! The runtime keeps `SequentialImpulseEngine` as a domain representation while
//! `TransformDesc` and `RigidBody` remain ECS components in the logical
//! [`ornis_core::World`]. Physics systems make the sync-in/step/sync-out
//! boundary explicit; render extraction turns the same ECS lanes into a
//! backend-neutral snapshot. GPU resource ownership and editor protocol
//! details remain outside this module.
//!
//! Soft bodies (PLAN B2/D1.5) ride the same seam through the [`Engine`]
//! orchestrator on its XPBD path: entities carrying a [`SoftBody`](ornis_physics::soft::SoftBody) lane
//! component promote the world onto [`SolverKind::Xpbd`](ornis_physics::SolverKind::Xpbd), are bound to
//! solver handles, stepped with the fixed clock together with the rigid
//! bodies (so soft↔rigid coupling runs in the one substep loop), and
//! written back as world-space [`MeshDesc::Custom`](ornis_assets::scene::MeshDesc::Custom) soups (identity
//! transform) that the existing extraction path draws unchanged.

use std::cmp::Reverse;
use std::collections::HashMap;
use std::sync::Mutex;

use glam::{Quat, Vec3};
#[cfg(test)]
use ornis_assets::scene::MaterialDesc;
use ornis_assets::scene::{MeshDesc, TransformDesc};
use ornis_core::{
    ChildOf, ComponentStore, Engine, Entity, FixedTime, GlobalTransform, Resources, SmartStore,
    System, SystemAccess, Transform, UnitQuat,
};
use ornis_editor::EditorOnly;
use ornis_physics::joint::{JointHandle, JointKind};
use ornis_physics::particle_colliders::ColliderSnapshot;
use ornis_physics::particle_colliders::ParticleCollider as PhysicsParticleCollider;
use ornis_physics::particle_colliders::ParticleColliderShape as PhysicsColliderShape;
use ornis_physics::soft_render::{MIN_TUBE_SIDES, tube_indices, tube_positions};
use ornis_physics::{
    BodyHandle, BodyType, ContactImpulse, PhysicsEngine, RigidBody, SoftBody, SoftHandle,
    SolverKind,
};
#[cfg(test)]
use ornis_render::extract_render_data;
use ornis_render::particles::ParticleCollider;
use ornis_render::particles::ParticleColliders;

/// Spatial components in a world-space position.
const VEC3_COMPONENTS: usize = 3;

/// Render parameters for a chain/rope soft body (PLAN B2/D1 leftover #3).
///
/// Entities with a soft-solver binding, an empty [`SoftBody::surface`] and
/// this lane component upload a tube soup along the solver particles every
/// frame (see `PhysicsRuntime::sync_soft_out`). `radius` is the tube radius
/// in world units, `sides` the cross-section resolution (minimum 3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RopeMesh {
    /// Tube radius in world units (must be finite and positive).
    pub radius: f32,
    /// Cross-section sides (minimum 3).
    pub sides: u32,
}

/// Physics domain state registered in a core [`Engine`] as a resource.
///
/// The sequential-impulse solver owns its optimized body array and the map keeps the
/// association with generational ECS entities. ECS `RigidBody` components are
/// synchronized at the system boundary rather than exposing physics' internal
/// vector to other domains. The common core engine host accumulates
/// render-frame time and invokes this domain at a bounded fixed 60 Hz
/// timestep.
///
/// Soft bodies live in the same orchestrator ([`SolverKind::Xpbd`], PLAN
/// B2/D1): the first [`SoftBody`] lane component promotes the world onto
/// the XPBD path, so rigid + soft share one substep loop and soft↔rigid
/// coupling actually runs. Mesh upload reads the orchestrator directly
/// (world-space soup, identity transform).
pub struct PhysicsRuntime {
    solver: ornis_physics::Engine,
    bindings: HashMap<Entity, BodyHandle>,
    soft_bindings: HashMap<Entity, SoftHandle>,
    gravity: Vec3,
    changed: bool,
    /// Whether the adaptive GPU pair generator is attached to the AVBD solver.
    /// Only ever set under the `gpu` feature; the flag itself stays ungated so
    /// the constructor and tests share one shape.
    gpu_pairs_attached: bool,
    /// A device/limit error already reported: attachment is not retried every
    /// fixed tick (such failures are deterministic for this device).
    #[cfg(feature = "gpu")]
    gpu_pairs_attach_failed: bool,
}

/// Rigid-body solver the game physics uses until the AVBD GPU path is the
/// validated default.
///
/// The calibrated CPU/GPU broadphase `Auto` mode (#675/#698) exists only on
/// the AVBD solver, so the game now runs AVBD. To roll the whole game physics
/// (including GPU broadphase) back to the previous sequential-impulse solver,
/// change this one constant to [`SolverKind::SequentialImpulse`].
pub const GAME_SOLVER_KIND: SolverKind = SolverKind::Avbd;

/// Pair-generator body capacity attached to the game solver. Scenes past it
/// safely fall back to the CPU broadphase.
#[cfg(feature = "gpu")]
const GPU_PAIR_MAX_BODIES: usize = 4_096;
/// Pair-record capacity attached to the game solver (about 16 records per body
/// for the dense game scenes; the readback buffer is sized from this).
#[cfg(feature = "gpu")]
const GPU_PAIR_MAX_PAIRS: usize = 65_536;

impl PhysicsRuntime {
    /// Creates a physics runtime with world-space gravity using the game's
    /// default solver ([`GAME_SOLVER_KIND`]).
    pub fn new(gravity: Vec3) -> Self {
        Self::with_solver_kind(GAME_SOLVER_KIND, gravity)
    }

    /// Creates a physics runtime on an explicit solver. Tests and the
    /// one-line SI rollback use this; production goes through [`Self::new`].
    pub fn with_solver_kind(kind: SolverKind, gravity: Vec3) -> Self {
        Self {
            solver: ornis_physics::Engine::new(kind, gravity),
            bindings: HashMap::new(),
            soft_bindings: HashMap::new(),
            gravity,
            changed: false,
            gpu_pairs_attached: false,
            #[cfg(feature = "gpu")]
            gpu_pairs_attach_failed: false,
        }
    }

    /// Attaches the calibrated adaptive GPU pair generator to the AVBD game
    /// solver once the render device is available.
    ///
    /// Called by the app's GPU attachment system with the renderer's
    /// `GpuDevice`/`GpuQueue`; headless hosts and the SI rollback simply do
    /// nothing. The subsystem registers with the global calibration manager
    /// on attachment, so a cached result is picked up by the first AVBD step and
    /// a missing one is measured on the next loading screen. Returns `true`
    /// when this call performed the attachment.
    #[cfg(feature = "gpu")]
    pub fn ensure_gpu_pair_discovery(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> Result<bool, String> {
        if self.gpu_pairs_attached
            || self.gpu_pairs_attach_failed
            || self.solver.kind() != SolverKind::Avbd
        {
            return Ok(false);
        }
        if let Err(error) = self.solver.enable_adaptive_gpu_pair_discovery(
            device,
            queue,
            GPU_PAIR_MAX_BODIES,
            GPU_PAIR_MAX_PAIRS,
        ) {
            self.gpu_pairs_attach_failed = true;
            return Err(error);
        }
        self.gpu_pairs_attached = true;
        Ok(true)
    }

    /// Diagnostics of the game's adaptive pair discovery, for tests and the
    /// frame overlay. `None` on the SI rollback or before device attachment.
    #[cfg(feature = "gpu")]
    #[must_use]
    pub fn gpu_pair_discovery_stats(&self) -> Option<ornis_physics::avbd::GpuPairDiscoveryStats> {
        self.solver.gpu_pair_discovery_stats()
    }

    /// Whether the adaptive GPU pair generator is attached.
    // qual:api — observability seam for hosts, diagnostics and the app test.
    #[must_use]
    pub fn gpu_pairs_attached(&self) -> bool {
        self.gpu_pairs_attached
    }

    /// Active rigid-body solver kind (the one-line SI/AVBD rollback switch is
    /// [`GAME_SOLVER_KIND`]).
    // qual:api — hosts and tests read the active solver for diagnostics.
    #[must_use]
    pub fn solver_kind(&self) -> SolverKind {
        self.solver.kind()
    }

    /// Solver handle bound to `entity`, or `None` while unbound.
    // qual:api — §8.5 readback remap seam; the ragdoll coupling is the
    // first caller.
    pub fn handle_of(&self, entity: Entity) -> Option<BodyHandle> {
        self.bindings.get(&entity).copied()
    }

    /// Creates the G5 joint `kind` between the [`RigidBody`] components
    /// of entities `a` and `b` (§11 ragdoll path): binds both bodies
    /// immediately — the eager twin of `sync_in`'s bind — and returns the
    /// world joint handle. The component pose is taken as world (the
    /// ragdoll proxies carry no `GlobalTransform`, so `sync_in`'s
    /// world-pose fold leaves it alone). `None` without either component
    /// or when the solver refuses the joint — the caller records no
    /// handle and the world simply has no joint. Joints die with their
    /// bodies: dropping either side destroys the joint (§11 lifecycle).
    pub fn add_joint_between(
        &mut self,
        bodies: &ComponentStore<RigidBody>,
        a: Entity,
        b: Entity,
        kind: JointKind,
    ) -> Option<JointHandle> {
        let handle_a = self.ensure_bound(bodies, a)?;
        let handle_b = self.ensure_bound(bodies, b)?;
        self.solver.add_joint(handle_a, handle_b, kind).ok()
    }

    /// The solver handle of `entity`, binding its [`RigidBody`] component
    /// on the spot when it has none yet. `None` without the component.
    fn ensure_bound(
        &mut self,
        bodies: &ComponentStore<RigidBody>,
        entity: Entity,
    ) -> Option<BodyHandle> {
        if let Some(&handle) = self.bindings.get(&entity) {
            return Some(handle);
        }
        let source = bodies.get(entity)?;
        let handle = self.solver.add_body(source.clone());
        self.bindings.insert(entity, handle);
        Some(handle)
    }

    /// World gravity the solver integrates with (the §8.5 proxy
    /// compensation reads it: pose-driven proxies are written `+ g·h` so
    /// the step's own gravity integration lands them on the driven
    /// velocity).
    // qual:api — §8.5 coupling seam.
    pub fn gravity(&self) -> Vec3 {
        self.gravity
    }

    /// Bounded analytic collider snapshot of the current solver bodies for
    /// the particle simulation, prioritized by proximity to `reference_points`
    /// (e.g. active particle emitters).
    ///
    /// When `reference_points` is empty, sphere, box and half-space bodies are
    /// published in handle order; the rest is dropped and counted. `max` is the
    /// particle-side budget ([`ParticleColliders::capacity`]), so the snapshot
    /// never exceeds what the GPU buffer holds.
    pub fn particle_colliders_near(
        &self,
        max: usize,
        reference_points: &[Vec3],
    ) -> ColliderSnapshot {
        ornis_physics::particle_colliders::collect_particle_colliders_near(
            &self.solver,
            max,
            reference_points,
        )
    }

    /// Teleports the bound body's world pose (`docs/ragdoll-design.md`
    /// §8.5 proxy drive), whatever its [`BodyType`]: [`BodyType::Dynamic`]
    /// bodies are solver-authoritative for `sync_external_pose`, so a
    /// pose-driven proxy (its motion comes from the ragdoll chain, not
    /// from the solver) rides this explicit teleport instead. Wakes the
    /// body — a sleeping proxy would stop solving contacts — and marks the
    /// runtime changed so `sync_out` re-reads. No-op on unbound handles.
    // qual:api — §8.5 proxy drive; ragdoll_proxy_sync is the caller.
    pub fn drive_pose(&mut self, handle: BodyHandle, position: Vec3, rotation: Quat) {
        self.changed = true;
        self.solver.wake_body(handle);
        let Some(body) = self.solver.get_body_mut(handle) else {
            return;
        };
        body.position = position;
        body.orientation = rotation;
    }

    /// Opt-in gate for [`Self::drain_contact_impulses`] (§8.5 readback):
    /// off by default — untracked worlds accumulate nothing.
    // qual:api — §8.5 readback seam.
    pub fn set_contact_impulse_tracking(&mut self, on: bool) {
        self.solver.set_contact_impulse_tracking(on);
    }

    /// Drains the per-point contact impulses accumulated by completed
    /// steps (§8.5 explicit coupling): one record per manifold point per
    /// substep, in deterministic (sorted pair, point) order, `impulse`
    /// delivered to the record's `a`. Observation-only — the drain never
    /// influences the solve.
    // qual:api — §8.5 readback seam; RagdollSyncSystem is the caller.
    pub fn drain_contact_impulses(&mut self) -> Vec<ContactImpulse> {
        self.solver.drain_contact_impulses()
    }

    /// Syncs ECS rigid bodies into the solver, skipping editor chrome.
    ///
    /// Entities carrying [`EditorOnly`] never reach the solver (a gizmo must
    /// not fall under gravity) and lose a stale binding if marked later —
    /// the single [`ornis_editor::is_editor_only`] rule, threaded through
    /// as a lane instead of a second query so the hot loop stays one pass.
    fn sync_in(
        &mut self,
        bodies: &ComponentStore<RigidBody>,
        globals: Option<&ComponentStore<GlobalTransform>>,
        transforms: Option<&ComponentStore<TransformDesc>>,
        excluded: Option<&ComponentStore<EditorOnly>>,
    ) {
        self.remove_stale_bindings(bodies, excluded);

        for (&entity, source) in bodies.entities.iter().zip(&bodies.data) {
            if excluded.is_some_and(|lane| lane.contains(entity)) {
                continue;
            }
            if let Some(&handle) = self.bindings.get(&entity) {
                self.sync_external_pose(handle, source, world_pose(globals, transforms, entity));
                continue;
            }

            let mut body = source.clone();
            if let Some((position, orientation)) = world_pose(globals, transforms, entity) {
                apply_world_pose(&mut body, position, orientation);
            }
            let handle = self.solver.add_body(body);
            self.bindings.insert(entity, handle);
        }
    }

    /// Drops bindings whose lane component is gone — or whose entity
    /// became editor chrome ([`EditorOnly`]): marking an entity later
    /// evicts its body on the next sync instead of simulating it once more.
    fn remove_stale_bindings(
        &mut self,
        bodies: &ComponentStore<RigidBody>,
        excluded: Option<&ComponentStore<EditorOnly>>,
    ) {
        let mut stale: Vec<(Entity, BodyHandle)> = self
            .bindings
            .iter()
            .filter(|(entity, _)| {
                !bodies.contains(**entity) || excluded.is_some_and(|lane| lane.contains(**entity))
            })
            .map(|(&entity, &handle)| (entity, handle))
            .collect();
        stale.sort_unstable_by_key(|&(_, handle)| Reverse(handle));

        for (entity, handle) in stale {
            let last = self.bindings.len().saturating_sub(1);
            let moved = if handle.index() < last {
                self.bindings
                    .iter()
                    .find_map(|(&candidate, &bound)| (bound.index() == last).then_some(candidate))
            } else {
                None
            };
            self.solver.remove_body(handle);
            self.bindings.remove(&entity);
            if let Some(moved) = moved {
                self.bindings.insert(moved, handle);
            }
            self.changed = true;
        }
    }

    fn sync_external_pose(
        &mut self,
        handle: BodyHandle,
        source: &RigidBody,
        pose: Option<(Vec3, Quat)>,
    ) {
        let Some(body) = self.solver.get_body_mut(handle) else {
            return;
        };
        // Static and kinematic bodies are editor-controlled. Dynamic bodies
        // are authoritative in the solver after their initial registration,
        // except for velocity: gameplay intent (`velocity_to_body`) writes
        // it into the ECS lane, so it must be forwarded here or the bridge
        // dead-ends and `sync_out` pins the pose back every tick.
        if matches!(body.body_type, BodyType::Dynamic) {
            body.velocity = source.velocity;
            body.angular_velocity = source.angular_velocity;
        }
        if matches!(body.body_type, BodyType::Static | BodyType::Kinematic)
            && let Some((position, orientation)) = pose
        {
            apply_world_pose(body, position, orientation);
        }
        // A newly edited body role/filter is reflected at the next sync
        // when the ECS source differs from the solver representation.
        if body.body_type != source.body_type
            || body.collision_layer != source.collision_layer
            || body.collision_mask != source.collision_mask
            || body.is_trigger != source.is_trigger
        {
            *body = source.clone();
            if let Some((position, orientation)) = pose {
                apply_world_pose(body, position, orientation);
            }
        }
    }

    /// Advances the physics solver by one host-selected fixed update.
    fn step(&mut self, delta_seconds: f32) {
        let before: Vec<(Entity, Vec3, Quat)> = self
            .bindings
            .iter()
            .filter_map(|(&entity, &handle)| {
                self.solver
                    .get_body(handle)
                    .map(|body| (entity, body.position, body.orientation))
            })
            .collect();

        self.solver.step(delta_seconds);

        self.changed |= before.iter().any(|(entity, position, orientation)| {
            let Some(&handle) = self.bindings.get(entity) else {
                return true;
            };
            let Some(body) = self.solver.get_body(handle) else {
                return true;
            };
            body.position != *position || body.orientation != *orientation
        });
        self.changed |= !self.soft_bindings.is_empty();
    }

    fn sync_out(&mut self, store: &SmartStore) {
        let poses: Vec<(Entity, RigidBody)> = self
            .bindings
            .iter()
            .filter_map(|(&entity, &handle)| {
                self.solver
                    .get_body(handle)
                    .map(|body| (entity, body.clone()))
            })
            .collect();
        let parents: Vec<(Entity, Entity)> = store
            .read_lane::<ChildOf>()
            .map(|lane| {
                lane.entities
                    .iter()
                    .zip(lane.data.iter())
                    .map(|(&child, link)| (child, link.parent()))
                    .collect()
            })
            .unwrap_or_default();
        let globals: Vec<(Entity, GlobalTransform)> = store
            .read_lane::<GlobalTransform>()
            .map(|lane| {
                lane.entities
                    .iter()
                    .zip(lane.data.iter())
                    .map(|(&entity, pose)| (entity, *pose))
                    .collect()
            })
            .unwrap_or_default();
        let locals: Vec<(Entity, Transform)> = store
            .read_lane::<Transform>()
            .map(|lane| {
                lane.entities
                    .iter()
                    .zip(lane.data.iter())
                    .map(|(&entity, pose)| (entity, *pose))
                    .collect()
            })
            .unwrap_or_default();
        if let Some(mut bodies) = store.write_lane::<RigidBody>() {
            for (entity, body) in &poses {
                if let Some(destination) = bodies.get_mut(*entity) {
                    *destination = body.clone();
                }
            }
        }
        // The solver works in world space; the scene lanes of a child are
        // local to its parent. Compute the local pose once and write both.
        let local_poses = local_body_poses(&poses, &parents, &globals, &locals);
        if let Some(mut transforms) = store.write_lane::<TransformDesc>() {
            for (entity, local) in &local_poses {
                if let Some(destination) = transforms.get_mut(*entity) {
                    destination.translation = local.translation;
                    destination.rotation = local.rotation;
                }
            }
        }
        if let Some(mut lane) = store.write_lane::<Transform>() {
            for (entity, local) in &local_poses {
                if let Some(destination) = lane.get_mut(*entity) {
                    *destination = *local;
                }
            }
        }
    }

    pub(crate) fn take_changed(&mut self) -> bool {
        std::mem::take(&mut self.changed)
    }

    /// Binds newly added [`SoftBody`] lane components into the solver.
    /// The first soft body promotes the world onto [`SolverKind::Xpbd`]
    /// (one-way: the promotion rebuilds the rigid scene 1:1, handles stay
    /// valid); solver state is authoritative after registration (no
    /// per-step pose sync in D1 — there is no gameplay intent for
    /// particles yet).
    fn sync_soft_in(&mut self, soft: &ComponentStore<SoftBody>) {
        self.remove_stale_soft_bindings(soft);
        if soft.entities.is_empty() {
            return;
        }
        if self.solver.kind() != SolverKind::Xpbd {
            self.solver.set_solver_kind(SolverKind::Xpbd, self.gravity);
        }
        for (&entity, source) in soft.entities.iter().zip(&soft.data) {
            if self.soft_bindings.contains_key(&entity) {
                continue;
            }
            let handle = self.solver.add_soft_body(source.clone());
            self.soft_bindings.insert(entity, handle);
        }
    }

    /// Drops bindings whose lane component is gone, remapping the
    /// swap-remove survivor exactly like the rigid path.
    fn remove_stale_soft_bindings(&mut self, soft: &ComponentStore<SoftBody>) {
        let mut stale: Vec<(Entity, SoftHandle)> = self
            .soft_bindings
            .iter()
            .filter(|(entity, _)| !soft.contains(**entity))
            .map(|(&entity, &handle)| (entity, handle))
            .collect();
        stale.sort_unstable_by_key(|&(_, handle)| Reverse(handle));

        for (entity, handle) in stale {
            let last = self.soft_bindings.len().saturating_sub(1);
            let moved = if handle.index() < last {
                self.soft_bindings
                    .iter()
                    .find_map(|(&candidate, &bound)| (bound.index() == last).then_some(candidate))
            } else {
                None
            };
            self.solver.remove_soft_body(handle);
            self.soft_bindings.remove(&entity);
            if let Some(moved) = moved {
                self.soft_bindings.insert(moved, handle);
            }
            self.changed = true;
        }
    }

    /// Writes solver particle positions into [`MeshDesc::Custom`] soups and
    /// pins the entity transform to identity (particles are already
    /// world-space — the existing extraction path draws them unchanged).
    /// Bodies with a render `surface` (cloth) upload it directly; bodies
    /// with an empty `surface` but a [`RopeMesh`] lane upload a tube soup
    /// along the chain (positions every frame, indices rebuilt). Chains
    /// without [`RopeMesh`] are still skipped.
    fn sync_soft_out(
        &mut self,
        meshes: &mut ComponentStore<MeshDesc>,
        transforms: &mut ComponentStore<TransformDesc>,
        ropes: Option<&ComponentStore<RopeMesh>>,
    ) -> Vec<Entity> {
        let mut pinned = Vec::new();
        for (&entity, &handle) in &self.soft_bindings {
            let Some(body) = self.solver.get_soft_body(handle) else {
                continue;
            };
            if body.surface.is_empty() {
                let Some(ropes) = ropes else { continue };
                let Some(rope) = ropes.get(entity) else {
                    continue;
                };
                if !rope.radius.is_finite() || rope.radius <= 0.0 || rope.sides < MIN_TUBE_SIDES {
                    continue;
                }
                let count = body.particles.len();
                if count < 2 {
                    continue;
                }
                let positions = tube_positions(&body.particles, rope.radius, rope.sides);
                if positions.is_empty() {
                    continue;
                }
                let indices = tube_indices(count, rope.sides);
                let desc = MeshDesc::Custom { positions, indices };
                if let Some(slot) = meshes.get_mut(entity) {
                    *slot = desc;
                } else {
                    meshes.insert(entity, desc);
                }
                if let Some(transform) = transforms.get_mut(entity) {
                    transform.translation = glam::Vec3::ZERO;
                    transform.rotation = ornis_core::units::UnitQuat::IDENTITY;
                    transform.scale = glam::Vec3::ONE;
                }
                pinned.push(entity);
                continue;
            }
            let positions: Vec<[f32; VEC3_COMPONENTS]> = body
                .positions_snapshot()
                .iter()
                .map(Vec3::to_array)
                .collect();
            let indices: Vec<u32> = body
                .surface
                .iter()
                .flat_map(|tri| [tri[0].as_u32(), tri[1].as_u32(), tri[2].as_u32()])
                .collect();
            let desc = MeshDesc::Custom { positions, indices };
            if let Some(slot) = meshes.get_mut(entity) {
                *slot = desc;
            } else {
                meshes.insert(entity, desc);
            }
            if let Some(transform) = transforms.get_mut(entity) {
                transform.translation = glam::Vec3::ZERO;
                transform.rotation = ornis_core::units::UnitQuat::IDENTITY;
                transform.scale = glam::Vec3::ONE;
            }
            pinned.push(entity);
        }
        pinned
    }
}

/// Installs the physics resource and its sync/step/sync systems in `engine`.
///
/// The ECS must contain `RigidBody` and `TransformDesc` lanes for entities
/// that should participate. The editor registers static rigid bodies for
/// renderable scene entities; callers can insert dynamic bodies before the
/// first frame or through their own domain command. The three systems are
/// registered in reverse order in the engine's fixed schedule, so each
/// host-selected fixed update performs sync-in → step → sync-out. The
/// variable-rate schedule (including render extraction) runs after all fixed
/// updates for the frame.
pub fn install_physics(engine: &mut Engine, gravity: Vec3) {
    install_physics_with_solver(engine, gravity, GAME_SOLVER_KIND);
}

/// Installs the physics runtime on an explicit solver. Production and the
/// game default use [`install_physics`] ([`GAME_SOLVER_KIND`]); tests that
/// exercise a solver-specific readback channel (for example the SI-only
/// contact-impulse accumulation used by the ABA ragdoll coupling) select it
/// here without changing the game default.
pub fn install_physics_with_solver(engine: &mut Engine, gravity: Vec3, kind: SolverKind) {
    let _ = engine
        .world_mut()
        .insert(Mutex::new(PhysicsRuntime::with_solver_kind(kind, gravity)));
    // One world gravity value for every consumer: the solver above and the
    // render particle pass, which reads it as the default particle gravity.
    let _ = engine.world_mut().insert(ornis_core::Gravity(gravity));
    // The particle collision pass reads this bounded analytic set; the
    // physics sync-out republishes it every fixed step.
    let _ = engine
        .world_mut()
        .insert(Mutex::new(ParticleColliders::new()));
    // Prepends land at the front, so registration runs in reverse: the
    // final fixed order is sync-in → soft-sync-in → step → sync-out →
    // soft-sync-out (mesh upload last, reading settled solver state).
    engine
        .fixed_schedule_mut()
        .prepend_system(SoftSyncOut)
        .prepend_system(PhysicsSyncOut)
        .prepend_system(PhysicsStep)
        .prepend_system(SoftSyncIn)
        .prepend_system(PhysicsSyncIn);
    // Last prepend runs first: world poses exist before sync-in reads them.
    ornis_core::install_fixed_transform_propagation(engine);

    // GPU broadphase Auto attachment (no-op without a renderer device).
    #[cfg(all(feature = "gpu", not(target_arch = "wasm32")))]
    crate::physics_gpu_pairs::install(engine);
}

/// ECS → physics synchronization system.
struct PhysicsSyncIn;

impl System for PhysicsSyncIn {
    fn name(&self) -> &'static str {
        "physics_sync_in"
    }

    fn access(&self) -> SystemAccess {
        SystemAccess::new()
            .reads::<SmartStore>()
            .reads_lane::<RigidBody>()
            .reads_lane::<GlobalTransform>()
            .reads_lane::<TransformDesc>()
            .reads_lane::<EditorOnly>()
            .writes::<Mutex<PhysicsRuntime>>()
    }

    fn run(&self, resources: &Resources) {
        let Some(store) = resources.get::<SmartStore>() else {
            return;
        };
        let Some(body_lane) = store.read_lane::<RigidBody>() else {
            return;
        };
        let globals = store.read_lane::<GlobalTransform>();
        let transforms = store.read_lane::<TransformDesc>();
        let excluded = store.read_lane::<EditorOnly>();
        let Some(runtime_resource) = resources.get::<Mutex<PhysicsRuntime>>() else {
            return;
        };
        let mut runtime = runtime_resource.lock().unwrap_or_else(|e| e.into_inner());
        runtime.sync_in(
            &body_lane,
            globals.as_deref(),
            transforms.as_deref(),
            excluded.as_deref(),
        );
    }
}

/// Advances the physics domain by the host-selected fixed step.
struct PhysicsStep;

impl System for PhysicsStep {
    fn name(&self) -> &'static str {
        "physics_step"
    }

    fn access(&self) -> SystemAccess {
        SystemAccess::new()
            .reads::<FixedTime>()
            .writes::<Mutex<PhysicsRuntime>>()
    }

    fn run(&self, resources: &Resources) {
        let Some(time) = resources.get::<FixedTime>() else {
            return;
        };
        let Some(runtime_resource) = resources.get::<Mutex<PhysicsRuntime>>() else {
            return;
        };
        runtime_resource
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .step(time.delta_seconds());
    }
}

/// Physics → ECS synchronization system.
struct PhysicsSyncOut;

impl System for PhysicsSyncOut {
    fn name(&self) -> &'static str {
        "physics_sync_out"
    }

    fn access(&self) -> SystemAccess {
        SystemAccess::new()
            .writes::<SmartStore>()
            .reads::<Mutex<PhysicsRuntime>>()
            .writes::<Mutex<ParticleColliders>>()
            .writes_lane::<RigidBody>()
            .reads_lane::<ChildOf>()
            .reads_lane::<GlobalTransform>()
            .reads_lane::<Transform>()
            .writes_lane::<Transform>()
            .writes_lane::<TransformDesc>()
            .reads_lane::<ornis_render::particles::ParticleEmitter>()
            .reads_lane::<ornis_render::particles::ParticleEffect>()
    }

    fn run(&self, resources: &Resources) {
        let Some(store) = resources.get::<SmartStore>() else {
            return;
        };
        let Some(runtime_resource) = resources.get::<Mutex<PhysicsRuntime>>() else {
            return;
        };
        let emitter_positions = collect_emitter_positions(store);
        let snapshot = {
            let mut runtime = runtime_resource.lock().unwrap_or_else(|e| e.into_inner());
            runtime.sync_out(store);
            runtime.particle_colliders_near(ParticleColliders::capacity(), &emitter_positions)
        };
        if let Some(colliders) = resources.get::<Mutex<ParticleColliders>>() {
            let mut target = colliders.lock().unwrap_or_else(|e| e.into_inner());
            *target = map_collider_snapshot(&snapshot);
        }
    }
}

/// ECS → soft-solver synchronization system (PLAN B2/D1.5).
struct SoftSyncIn;

impl System for SoftSyncIn {
    fn name(&self) -> &'static str {
        "soft_sync_in"
    }

    fn access(&self) -> SystemAccess {
        SystemAccess::new()
            .reads::<SmartStore>()
            .reads_lane::<SoftBody>()
            .writes::<Mutex<PhysicsRuntime>>()
    }

    fn run(&self, resources: &Resources) {
        let Some(store) = resources.get::<SmartStore>() else {
            return;
        };
        let Some(soft_lane) = store.read_lane::<SoftBody>() else {
            return;
        };
        let Some(runtime_resource) = resources.get::<Mutex<PhysicsRuntime>>() else {
            return;
        };
        let mut runtime = runtime_resource.lock().unwrap_or_else(|e| e.into_inner());
        runtime.sync_soft_in(&soft_lane);
    }
}

/// Soft-solver → mesh synchronization system (PLAN B2/D1.5): rewrites
/// [`MeshDesc::Custom`] soups from solver particles every fixed update.
struct SoftSyncOut;

impl System for SoftSyncOut {
    fn name(&self) -> &'static str {
        "soft_sync_out"
    }

    fn access(&self) -> SystemAccess {
        SystemAccess::new()
            .writes::<SmartStore>()
            .reads::<Mutex<PhysicsRuntime>>()
            .reads_lane::<RopeMesh>()
            .writes_lane::<MeshDesc>()
            .writes_lane::<TransformDesc>()
            .writes_lane::<Transform>()
            .writes_lane::<GlobalTransform>()
    }

    fn run(&self, resources: &Resources) {
        let Some(store) = resources.get::<SmartStore>() else {
            return;
        };
        let Some(runtime_resource) = resources.get::<Mutex<PhysicsRuntime>>() else {
            return;
        };
        let pinned = {
            let Some(mut mesh_lane) = store.write_lane::<MeshDesc>() else {
                return;
            };
            let Some(mut transform_lane) = store.write_lane::<TransformDesc>() else {
                return;
            };
            let ropes = store.read_lane::<RopeMesh>();
            runtime_resource
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .sync_soft_out(&mut mesh_lane, &mut transform_lane, ropes.as_deref())
        };
        for entity in pinned {
            pin_hierarchy_identity(store, entity);
        }
    }
}

/// Parent-relative pose of every bound body: the solver pose converted back
/// through the parent's [`GlobalTransform`] (identity for roots).
///
/// The scene lanes are local under a parent, while the solver is world-space;
/// writing the world pose into them would apply the parent twice on the next
/// propagation or reload.
fn local_body_poses(
    poses: &[(Entity, RigidBody)],
    parents: &[(Entity, Entity)],
    globals: &[(Entity, GlobalTransform)],
    locals: &[(Entity, Transform)],
) -> Vec<(Entity, Transform)> {
    // One map per list: the per-body lookups must not rescan them.
    let mut world = WorldPoses {
        solver_poses: poses.iter().map(|(entity, body)| (*entity, body)).collect(),
        parents: parents.iter().copied().collect(),
        locals: locals.iter().copied().collect(),
        globals: globals.iter().copied().collect(),
        resolved: std::collections::HashMap::new(),
        visiting: std::collections::HashSet::new(),
    };
    poses
        .iter()
        .map(|(entity, body)| {
            let previous = world.locals.get(entity).copied().unwrap_or(Transform {
                translation: body.position,
                rotation: UnitQuat::IDENTITY,
                scale: Vec3::ONE,
            });
            let world_rotation = UnitQuat::normalize(body.orientation).unwrap_or(previous.rotation);
            let parent_global = world
                .parents
                .get(entity)
                .copied()
                .and_then(|parent| world.resolve(parent));
            let local = match parent_global {
                Some(parent) => parent.to_local(body.position, world_rotation, previous),
                None => Transform {
                    translation: body.position,
                    rotation: world_rotation,
                    ..previous
                },
            };
            (*entity, local)
        })
        .collect()
}

/// World pose of an entity for the current physics step.
///
/// A bound body uses its fresh solver pose; anything else composes its local
/// transform over the freshly resolved pose of its parent. Memoized and
/// cycle-safe, so a chain `body → plain parent → body` resolves against the
/// grandparent's pose of *this* step, not last frame's `GlobalTransform`.
struct WorldPoses<'a> {
    solver_poses: std::collections::HashMap<Entity, &'a RigidBody>,
    parents: std::collections::HashMap<Entity, Entity>,
    locals: std::collections::HashMap<Entity, Transform>,
    globals: std::collections::HashMap<Entity, GlobalTransform>,
    resolved: std::collections::HashMap<Entity, GlobalTransform>,
    visiting: std::collections::HashSet<Entity>,
}

impl WorldPoses<'_> {
    fn resolve(&mut self, entity: Entity) -> Option<GlobalTransform> {
        if let Some(pose) = self.resolved.get(&entity) {
            return Some(*pose);
        }
        if !self.visiting.insert(entity) {
            return None; // cycle in the parent links: no meaningful pose
        }
        let pose = if let Some(body) = self.solver_poses.get(&entity) {
            Some(GlobalTransform {
                translation: body.position,
                rotation: UnitQuat::normalize(body.orientation).unwrap_or(UnitQuat::IDENTITY),
                scale: self
                    .globals
                    .get(&entity)
                    .map(|global| global.scale)
                    .unwrap_or(Vec3::ONE),
            })
        } else if let Some(parent) = self.parents.get(&entity).copied() {
            match (self.resolve(parent), self.locals.get(&entity).copied()) {
                (Some(parent_global), Some(local)) => Some(parent_global.mul_local(local)),
                (Some(parent_global), None) => Some(parent_global),
                (None, _) => None,
            }
        } else {
            Some(
                self.globals
                    .get(&entity)
                    .copied()
                    .or_else(|| {
                        self.locals
                            .get(&entity)
                            .map(|local| GlobalTransform::from_local(*local))
                    })
                    .unwrap_or(GlobalTransform::IDENTITY),
            )
        };
        self.visiting.remove(&entity);
        if let Some(pose) = pose {
            self.resolved.insert(entity, pose);
        }
        pose
    }
}

/// World pose for physics sync-in.
///
/// [`GlobalTransform`] wins. Entities that have not been propagated yet
/// fall back to [`TransformDesc`], which flat scenes store in world space.
fn world_pose(
    globals: Option<&ComponentStore<GlobalTransform>>,
    transforms: Option<&ComponentStore<TransformDesc>>,
    entity: Entity,
) -> Option<(Vec3, Quat)> {
    if let Some(global) = globals.and_then(|lane| lane.get(entity)) {
        return Some((global.translation, global.rotation.get()));
    }
    transforms
        .and_then(|lane| lane.get(entity))
        .map(|transform| (transform.translation, transform.rotation.get()))
}

/// Applies a world pose to a physics body's position and orientation.
fn apply_world_pose(body: &mut RigidBody, position: Vec3, orientation: Quat) {
    body.position = position;
    body.orientation = orientation;
}

/// Pins local and world TRS to identity so a world-space soft mesh is not
/// transformed a second time. [`TransformDesc`] is pinned by the caller.
fn pin_hierarchy_identity(store: &SmartStore, entity: Entity) {
    if let Some(mut lane) = store.write_lane::<Transform>()
        && let Some(transform) = lane.get_mut(entity)
    {
        *transform = Transform::IDENTITY;
    }
    if let Some(mut lane) = store.write_lane::<GlobalTransform>()
        && let Some(transform) = lane.get_mut(entity)
    {
        *transform = GlobalTransform::IDENTITY;
    }
}

/// Maps the physics collider snapshot onto the render particle set.
///
/// The two crates cannot name each other's collider types: the physics side
/// describes its world, the render side packs the GPU words. The budget is
/// already enforced by the snapshot, and its drop count travels along so the
/// render stats report why the set is smaller than the world.
fn map_collider_snapshot(snapshot: &ColliderSnapshot) -> ParticleColliders {
    let mut colliders = ParticleColliders::new();
    colliders.extend_with_dropped(
        snapshot.colliders.iter().map(map_collider),
        snapshot.dropped,
    );
    colliders
}

/// One physics collider as the render particle set stores it.
fn map_collider(collider: &PhysicsParticleCollider) -> ParticleCollider {
    match collider.shape {
        PhysicsColliderShape::Sphere { radius } => {
            ParticleCollider::sphere(collider.position, radius)
        }
        PhysicsColliderShape::Box { half_extents } => {
            ParticleCollider::boxed(collider.position, half_extents, collider.rotation)
        }
        PhysicsColliderShape::HalfSpace { normal } => {
            ParticleCollider::plane(collider.position, normal)
        }
    }
}

struct EmitterPoseLanes<'a> {
    globals: Option<&'a ComponentStore<GlobalTransform>>,
    transforms: Option<&'a ComponentStore<Transform>>,
    transform_descs: Option<&'a ComponentStore<TransformDesc>>,
    parents: Option<&'a ComponentStore<ChildOf>>,
}

impl EmitterPoseLanes<'_> {
    fn world_pose(&self, entity: Entity) -> Option<(Vec3, Quat)> {
        if let Some(g) = self.globals.as_ref().and_then(|lane| lane.get(entity)) {
            return g
                .translation
                .is_finite()
                .then_some((g.translation, g.rotation.get()));
        }
        if self
            .parents
            .as_ref()
            .and_then(|lane| lane.get(entity))
            .is_some()
        {
            return self.resolve_child_pose(entity);
        }
        if let Some(t) = self.transforms.as_ref().and_then(|lane| lane.get(entity)) {
            return t
                .translation
                .is_finite()
                .then_some((t.translation, t.rotation.get()));
        }
        self.transform_descs
            .as_ref()
            .and_then(|lane| lane.get(entity))
            .and_then(|d| {
                d.translation
                    .is_finite()
                    .then_some((d.translation, d.rotation.get()))
            })
    }

    fn resolve_child_pose(&self, entity: Entity) -> Option<(Vec3, Quat)> {
        let mut chain = Vec::new();
        let mut cur = entity;
        let mut visited = Vec::new();
        let mut base = None;
        while let Some(parent) = self
            .parents
            .as_ref()
            .and_then(|lane| lane.get(cur))
            .map(|c| c.parent())
        {
            if visited.contains(&cur) || visited.len() >= ornis_core::HIERARCHY_WALK_LIMIT {
                return None;
            }
            visited.push(cur);
            let local = self
                .transforms
                .as_ref()
                .and_then(|lane| lane.get(cur))
                .copied()?;
            chain.push(local);
            if let Some(g) = self.globals.as_ref().and_then(|lane| lane.get(parent)) {
                base = Some(*g);
                break;
            }
            cur = parent;
        }
        let mut world = match base {
            Some(g) => g,
            None => {
                let root_local = self
                    .transforms
                    .as_ref()
                    .and_then(|lane| lane.get(cur))
                    .copied()?;
                GlobalTransform::from_local(root_local)
            }
        };
        for local in chain.into_iter().rev() {
            world = world.mul_local(local);
        }
        world
            .translation
            .is_finite()
            .then_some((world.translation, world.rotation.get()))
    }
}

fn collect_emitter_positions(store: &SmartStore) -> Vec<Vec3> {
    let globals = store.read_lane::<GlobalTransform>();
    let transforms = store.read_lane::<Transform>();
    let transform_descs = store.read_lane::<TransformDesc>();
    let parents = store.read_lane::<ChildOf>();
    let lanes = EmitterPoseLanes {
        globals: globals.as_deref(),
        transforms: transforms.as_deref(),
        transform_descs: transform_descs.as_deref(),
        parents: parents.as_deref(),
    };
    let mut positions = Vec::new();
    if let Some(emitters) = store.read_lane::<ornis_render::particles::ParticleEmitter>() {
        for &entity in &emitters.entities {
            if let Some((pos, _rot)) = lanes.world_pose(entity) {
                positions.push(pos);
            }
        }
    }
    if let Some(effects) = store.read_lane::<ornis_render::particles::ParticleEffect>() {
        for (&entity, effect) in effects.entities.iter().zip(effects.iter()) {
            if let Some((base, rotation)) = lanes.world_pose(entity) {
                for entry in &effect.emitters {
                    positions.push(base + rotation * entry.offset);
                }
            }
        }
    }
    positions
}

#[cfg(test)]
mod tests {
    use super::*;
    use ornis_core::units::{Clamped01, PositiveF32};

    fn dynamic_body(position: Vec3) -> RigidBody {
        RigidBody::new_sphere(position, 0.5, 1.0)
    }

    fn transform(position: Vec3) -> TransformDesc {
        TransformDesc::from_translation(position)
    }

    #[test]
    fn default_game_solver_is_avbd_and_si_rollback_is_one_call() {
        let runtime = PhysicsRuntime::new(Vec3::new(0.0, -9.81, 0.0));
        assert_eq!(runtime.solver_kind(), GAME_SOLVER_KIND);
        assert_eq!(runtime.solver_kind(), SolverKind::Avbd);

        let rollback = PhysicsRuntime::with_solver_kind(SolverKind::SequentialImpulse, Vec3::ZERO);
        assert_eq!(rollback.solver_kind(), SolverKind::SequentialImpulse);
        // SI does not host the AVBD-only adaptive pair generator.
        assert!(!rollback.gpu_pairs_attached());
    }

    #[test]
    fn installed_systems_move_dynamic_body_back_into_ecs() {
        let mut engine = Engine::new();
        let entity = engine
            .world_mut()
            .store_mut()
            .expect("world store")
            .create_entity();
        engine
            .world_mut()
            .store_mut()
            .expect("world store")
            .insert(entity, dynamic_body(Vec3::ZERO));
        engine
            .world_mut()
            .store_mut()
            .expect("world store")
            .insert(entity, transform(Vec3::ZERO));
        install_physics(&mut engine, Vec3::new(0.0, -9.81, 0.0));

        engine.run_frame(1.0 / 60.0);

        let store = engine.world().store().expect("world store");
        let lane = store.read_lane::<TransformDesc>().expect("transform lane");
        assert!(lane.get(entity).expect("entity transform").translation[1] < 0.0);
    }

    #[test]
    fn physics_accumulator_runs_fixed_steps_after_partial_frames() {
        let mut engine = Engine::new();
        let entity = engine
            .world_mut()
            .store_mut()
            .expect("world store")
            .create_entity();
        engine
            .world_mut()
            .store_mut()
            .expect("world store")
            .insert(entity, dynamic_body(Vec3::ZERO));
        engine
            .world_mut()
            .store_mut()
            .expect("world store")
            .insert(entity, transform(Vec3::ZERO));
        install_physics(&mut engine, Vec3::new(0.0, -9.81, 0.0));

        let fixed_delta = FixedTime::default().delta_seconds();
        engine.run_frame(fixed_delta * 0.51);
        let halfway = engine
            .world()
            .store()
            .expect("world store")
            .read_lane::<TransformDesc>()
            .expect("transform lane")
            .get(entity)
            .expect("entity transform")
            .translation[1];
        assert_eq!(halfway, 0.0);

        engine.run_frame(fixed_delta * 0.51);
        let after_step = engine
            .world()
            .store()
            .expect("world store")
            .read_lane::<TransformDesc>()
            .expect("transform lane")
            .get(entity)
            .expect("entity transform")
            .translation[1];
        assert!(after_step < 0.0);
    }

    #[test]
    fn systems_preserve_static_body_pose() {
        let mut engine = Engine::new();
        let entity = engine
            .world_mut()
            .store_mut()
            .expect("world store")
            .create_entity();
        engine.world_mut().store_mut().expect("world store").insert(
            entity,
            RigidBody::new_sphere(Vec3::new(2.0, 3.0, 4.0), 0.5, 0.0),
        );
        engine
            .world_mut()
            .store_mut()
            .expect("world store")
            .insert(entity, transform(Vec3::new(2.0, 3.0, 4.0)));
        install_physics(&mut engine, Vec3::new(0.0, -9.81, 0.0));

        engine.run_frame(1.0 / 60.0);

        let store = engine.world().store().expect("world store");
        let lane = store.read_lane::<TransformDesc>().expect("transform lane");
        assert_eq!(
            lane.get(entity)
                .expect("entity transform")
                .translation
                .to_array(),
            [2.0, 3.0, 4.0]
        );
    }

    #[test]
    fn physics_sync_reads_world_pose_and_writes_local() {
        use ornis_core::{ChildOf, GlobalTransform, Transform};
        let mut engine = Engine::new();
        let store = engine.world_mut().store_mut().expect("store");
        let parent = store.create_entity();
        let child = store.create_entity();
        store.insert(
            parent,
            Transform::from_translation(Vec3::new(8.0, 0.0, 0.0)),
        );
        store.insert(child, Transform::from_translation(Vec3::ZERO));
        store.insert(child, TransformDesc::from_translation(Vec3::ZERO));
        store.insert(child, ChildOf(parent));
        store.insert(child, RigidBody::new_sphere(Vec3::ZERO, 0.5, 0.0));
        install_physics(&mut engine, Vec3::new(0.0, -9.81, 0.0));

        engine.run_frame(1.0 / 60.0);

        let store = engine.world().store().expect("store");
        let desc = store
            .read_lane::<TransformDesc>()
            .expect("desc")
            .get(child)
            .expect("child desc")
            .translation;
        let local = store
            .read_lane::<Transform>()
            .expect("local")
            .get(child)
            .expect("child local")
            .translation;
        // Both scene lanes are parent-relative: the file stores the local
        // pose under `parent` and the inspector edits the same value.
        assert!(
            desc.x.abs() < 1e-3,
            "sync-out must write the parent-relative pose into TransformDesc, got {desc:?}"
        );
        assert!(
            local.x.abs() < 1e-3,
            "sync-out must keep the parent-relative local pose, got {local:?}"
        );
        let global = store
            .read_lane::<GlobalTransform>()
            .expect("global")
            .get(child)
            .expect("child global")
            .translation;
        assert!(
            (global.x - 8.0).abs() < 1e-3,
            "the propagated world pose is 8, got {global:?}"
        );
    }

    /// Both parent and child are solver bodies: the child's local pose must
    /// be computed against the parent's *fresh* pose, not last frame's
    /// `GlobalTransform`, or it drifts by the parent's motion every step.
    #[test]
    fn dynamic_child_of_a_dynamic_parent_keeps_the_composed_pose() {
        let mut engine = Engine::new();
        let store = engine.world_mut().store_mut().expect("store");
        let parent = store.create_entity();
        let child = store.create_entity();
        store.insert(
            parent,
            Transform::from_translation(Vec3::new(10.0, 0.0, 0.0)),
        );
        store.insert(
            parent,
            TransformDesc::from_translation(Vec3::new(10.0, 0.0, 0.0)),
        );
        store.insert(child, Transform::from_translation(Vec3::new(1.0, 0.0, 0.0)));
        store.insert(
            child,
            TransformDesc::from_translation(Vec3::new(1.0, 0.0, 0.0)),
        );
        store.insert(child, ChildOf(parent));
        let mut parent_body = RigidBody::new_sphere(Vec3::new(10.0, 0.0, 0.0), 0.5, 1.0);
        // A different motion than the child's so the two poses diverge.
        parent_body.velocity = Vec3::new(0.0, 5.0, 0.0);
        store.insert(parent, parent_body);
        store.insert(
            child,
            RigidBody::new_sphere(Vec3::new(11.0, 0.0, 0.0), 0.5, 1.0),
        );
        install_physics(&mut engine, Vec3::new(0.0, -9.81, 0.0));

        engine.run_frame(1.0 / 60.0);

        let store = engine.world().store().expect("store");
        let child_body = body_of(store, child);
        let composed = body_global(&body_of(store, parent)).mul_local(local_of(store, child));
        assert!(
            (composed.translation - child_body.position).length() < 1e-3,
            "composed {:?} must match the solver pose {:?}",
            composed.translation,
            child_body.position
        );
    }

    /// ECS solver body of `entity`.
    fn body_of(store: &SmartStore, entity: Entity) -> RigidBody {
        store
            .read_lane::<RigidBody>()
            .and_then(|lane| lane.get(entity).cloned())
            .expect("solver body")
    }

    /// Core local pose of `entity`.
    fn local_of(store: &SmartStore, entity: Entity) -> Transform {
        store
            .read_lane::<Transform>()
            .and_then(|lane| lane.get(entity).copied())
            .expect("local pose")
    }

    /// World pose of a solver body (scale is not solved).
    fn body_global(body: &RigidBody) -> GlobalTransform {
        GlobalTransform {
            translation: body.position,
            rotation: UnitQuat::normalize(body.orientation).expect("unit orientation"),
            scale: Vec3::ONE,
        }
    }

    /// `body grandparent → plain parent → body child`: the middle world pose
    /// must be resolved from the fresh grandparent pose, not last frame's
    /// `GlobalTransform`.
    #[test]
    fn three_level_chain_resolves_the_middle_parent_freshly() {
        let mut engine = Engine::new();
        let store = engine.world_mut().store_mut().expect("store");
        let grand = store.create_entity();
        let middle = store.create_entity();
        let child = store.create_entity();
        for (entity, x) in [(grand, 10.0), (middle, 2.0), (child, 1.0)] {
            store.insert(entity, Transform::from_translation(Vec3::new(x, 0.0, 0.0)));
            store.insert(
                entity,
                TransformDesc::from_translation(Vec3::new(x, 0.0, 0.0)),
            );
        }
        store.insert(middle, ChildOf(grand));
        store.insert(child, ChildOf(middle));
        let mut grand_body = RigidBody::new_sphere(Vec3::new(10.0, 0.0, 0.0), 0.5, 1.0);
        grand_body.velocity = Vec3::new(0.0, 5.0, 0.0);
        store.insert(grand, grand_body);
        store.insert(
            child,
            RigidBody::new_sphere(Vec3::new(13.0, 0.0, 0.0), 0.5, 1.0),
        );
        install_physics(&mut engine, Vec3::new(0.0, -9.81, 0.0));

        engine.run_frame(1.0 / 60.0);

        let store = engine.world().store().expect("store");
        let child_body = body_of(store, child);
        let composed = body_global(&body_of(store, grand))
            .mul_local(local_of(store, middle))
            .mul_local(local_of(store, child));
        assert!(
            (composed.translation - child_body.position).length() < 1e-3,
            "composed {:?} must match the solver pose {:?}",
            composed.translation,
            child_body.position
        );
    }

    #[test]
    fn removing_component_removes_physics_binding() {
        let mut engine = Engine::new();
        let entity = engine
            .world_mut()
            .store_mut()
            .expect("world store")
            .create_entity();
        engine
            .world_mut()
            .store_mut()
            .expect("world store")
            .insert(entity, dynamic_body(Vec3::ZERO));
        engine
            .world_mut()
            .store_mut()
            .expect("world store")
            .insert(entity, transform(Vec3::ZERO));
        install_physics(&mut engine, Vec3::ZERO);
        engine.run_frame(1.0 / 60.0);

        let removed = engine
            .world_mut()
            .store_mut()
            .expect("world store")
            .write_lane::<RigidBody>()
            .expect("rigid-body lane")
            .remove(entity);
        assert!(removed.is_some());
        engine.run_frame(1.0 / 60.0);

        let runtime = engine
            .world()
            .resources()
            .get::<Mutex<PhysicsRuntime>>()
            .expect("physics resource")
            .lock()
            .expect("physics runtime lock");
        assert_eq!(runtime.bindings.len(), 0);
    }

    #[test]
    fn removing_middle_body_preserves_swap_remove_bindings() {
        let mut engine = Engine::new();
        let mut entities = Vec::new();
        for i in 0..4 {
            let entity = engine
                .world_mut()
                .store_mut()
                .expect("world store")
                .create_entity();
            engine
                .world_mut()
                .store_mut()
                .expect("world store")
                .insert(entity, dynamic_body(Vec3::new(i as f32, 0.0, 0.0)));
            engine
                .world_mut()
                .store_mut()
                .expect("world store")
                .insert(entity, transform(Vec3::new(i as f32, 0.0, 0.0)));
            entities.push(entity);
        }
        install_physics(&mut engine, Vec3::ZERO);
        let fixed_delta = FixedTime::default().delta_seconds();
        engine.run_frame(fixed_delta);

        let removed = engine
            .world_mut()
            .store_mut()
            .expect("world store")
            .write_lane::<RigidBody>()
            .expect("rigid-body lane")
            .remove(entities[1]);
        assert!(removed.is_some());
        engine.run_frame(fixed_delta);

        let runtime = engine
            .world()
            .resources()
            .get::<Mutex<PhysicsRuntime>>()
            .expect("physics resource")
            .lock()
            .expect("physics runtime lock");
        assert_eq!(
            runtime.bindings.get(&entities[0]),
            Some(&BodyHandle::from_raw(0))
        );
        assert_eq!(
            runtime.bindings.get(&entities[2]),
            Some(&BodyHandle::from_raw(2))
        );
        assert_eq!(
            runtime.bindings.get(&entities[3]),
            Some(&BodyHandle::from_raw(1))
        );
    }

    #[test]
    fn physics_bodies_publish_particle_colliders() {
        use ornis_render::particles::ParticleColliderShape;
        use ornis_render::particles::ParticleCollision;
        use ornis_render::particles::ParticleSettings;
        use ornis_render::particles::reference;

        let mut engine = Engine::new();
        let store = engine.world_mut().store_mut().expect("world store");
        let floor = store.create_entity();
        store.insert(
            floor,
            RigidBody::try_new_halfspace(Vec3::ZERO, Vec3::Y, 0.0).expect("static floor"),
        );
        let ball = store.create_entity();
        store.insert(ball, dynamic_body(Vec3::new(5.0, 1.0, 0.0)));
        store.insert(ball, transform(Vec3::new(5.0, 1.0, 0.0)));
        install_physics(&mut engine, Vec3::ZERO);
        engine.run_frame(1.0 / 60.0);

        let colliders = engine
            .world()
            .resources()
            .get::<Mutex<ParticleColliders>>()
            .expect("particle colliders resource")
            .lock()
            .expect("collider lock")
            .clone();
        assert_eq!(colliders.len(), 2, "the floor and the sphere are published");
        assert_eq!(colliders.stats(0).dropped, 0);
        assert_eq!(
            colliders.into_iter().next().expect("one collider").shape,
            ParticleColliderShape::Plane { normal: Vec3::Y },
            "the floor is a half-space"
        );

        // A particle falling onto the published floor bounces back up.
        let settings = ParticleSettings {
            gravity: Vec3::new(0.0, -10.0, 0.0),
            dt: 1.0 / 60.0,
            collision: ParticleCollision::Bounce {
                restitution: 0.5,
                friction: 0.0,
            },
            ..Default::default()
        };
        let env = reference::StepEnv::new(settings, Vec3::ZERO, Vec3::NEG_Z);
        let mut particle = reference::SimParticle::sentinel();
        particle.position = Vec3::new(0.0, 2.0, 0.0);
        particle.velocity = Vec3::new(0.0, -1.0, 0.0);
        particle.lifetime = 10.0;
        particle.size_start = 0.1;
        particle.size_end = 0.1;
        particle.forward = Vec3::NEG_Z;
        // qual:allow(dry, fragment) reason: "the bridge test repeats the reference bounce loop of the particle module; it checks the published physics floor end to end"
        let mut bounced = false;
        for _ in 0..180 {
            reference::integrate(&mut particle, &env);
            reference::collide_bodies(&mut particle, &colliders, settings.collision);
            if particle.velocity.y > 0.0 {
                bounced = true;
            }
            assert!(
                particle.position.y > -0.2,
                "the floor holds: {:?}",
                particle.position
            );
        }
        assert!(bounced, "the particle bounced off the physics floor");
    }

    #[test]
    fn render_extract_collects_complete_ecs_entities() {
        let mut engine = Engine::new();
        let entity = engine
            .world_mut()
            .store_mut()
            .expect("world store")
            .create_entity();
        engine
            .world_mut()
            .store_mut()
            .expect("world store")
            .insert(entity, transform(Vec3::new(1.0, 2.0, 3.0)));
        engine.world_mut().store_mut().expect("world store").insert(
            entity,
            MeshDesc::Sphere {
                radius: PositiveF32::expect_valid(2.0),
                segments: 48,
                rings: 32,
            },
        );
        engine.world_mut().store_mut().expect("world store").insert(
            entity,
            MaterialDesc::Metal {
                base_color: [0.9, 0.8, 0.2],
                roughness: Clamped01::new(0.2),
                emission: [0.0, 0.0, 0.0],
                metallic: ornis_core::Metallic::new(1.0),
            },
        );

        engine.run_frame(0.0);

        // X4: direct lane read — no scheduled snapshot anymore.
        let extracted = extract_render_data(engine.world().store().expect("world store"));
        assert_eq!(extracted.mesh_params, (48, 32));
        assert_eq!(extracted.materials.len(), 1);
        assert_eq!(extracted.instances.len(), 1);
        assert_eq!(
            extracted.instances[0].material_index,
            ornis_render::MaterialIdx::from_raw(0)
        );
        assert_eq!(
            extracted.instances[0].model_matrix.w_axis.truncate(),
            Vec3::new(1.0, 2.0, 3.0)
        );
    }

    #[test]
    fn physics_sync_output_is_visible_to_render_lane_reads() {
        let mut engine = Engine::new();
        let entity = engine
            .world_mut()
            .store_mut()
            .expect("world store")
            .create_entity();
        engine
            .world_mut()
            .store_mut()
            .expect("world store")
            .insert(entity, dynamic_body(Vec3::ZERO));
        engine
            .world_mut()
            .store_mut()
            .expect("world store")
            .insert(entity, transform(Vec3::ZERO));
        engine.world_mut().store_mut().expect("world store").insert(
            entity,
            MeshDesc::Sphere {
                radius: PositiveF32::expect_valid(0.5),
                segments: 16,
                rings: 8,
            },
        );
        engine.world_mut().store_mut().expect("world store").insert(
            entity,
            MaterialDesc::Dielectric {
                base_color: [0.5, 0.5, 0.5],
                roughness: Clamped01::new(0.5),
                emission: [0.0, 0.0, 0.0],
                metallic: ornis_core::Metallic::new(0.0),
            },
        );
        install_physics(&mut engine, Vec3::new(0.0, -9.81, 0.0));

        engine.run_frame(1.0 / 60.0);

        let transform_lane = engine
            .world()
            .store()
            .expect("world store")
            .read_lane::<TransformDesc>()
            .expect("transform lane");
        let transform = transform_lane.get(entity).expect("entity transform");
        assert!(transform.translation[1] < 0.0);
        // X4: the render side reads the same lanes directly — the physics
        // sync output must be visible to that read after the frame.
        let extracted = extract_render_data(engine.world().store().expect("world store"));
        assert_eq!(
            extracted.instances[0].model_matrix.w_axis.truncate().y,
            transform.translation[1]
        );
    }

    #[test]
    fn render_extract_skips_entities_without_complete_render_components() {
        let mut engine = Engine::new();
        let entity = engine
            .world_mut()
            .store_mut()
            .expect("world store")
            .create_entity();
        engine
            .world_mut()
            .store_mut()
            .expect("world store")
            .insert(entity, transform(Vec3::ZERO));

        engine.run_frame(0.0);

        let extracted = extract_render_data(engine.world().store().expect("world store"));
        assert!(extracted.instances.is_empty());
        assert!(extracted.materials.is_empty());
    }

    #[test]
    fn physics_accesses_are_declared_for_schedule_enforcement() {
        assert!(
            PhysicsSyncIn
                .access()
                .reads_lanes
                .contains(&std::any::TypeId::of::<RigidBody>())
        );
        assert!(
            PhysicsSyncIn
                .access()
                .reads_lanes
                .contains(&std::any::TypeId::of::<EditorOnly>()),
            "sync-in must declare the EditorOnly exclusion lane"
        );
        assert!(
            PhysicsSyncOut
                .access()
                .writes_lanes
                .contains(&std::any::TypeId::of::<TransformDesc>())
        );
        assert!(
            SoftSyncIn
                .access()
                .reads_lanes
                .contains(&std::any::TypeId::of::<SoftBody>())
        );
        assert!(
            SoftSyncOut
                .access()
                .writes_lanes
                .contains(&std::any::TypeId::of::<MeshDesc>())
        );
        assert!(
            SoftSyncOut
                .access()
                .reads_lanes
                .contains(&std::any::TypeId::of::<RopeMesh>())
        );
    }

    /// PLAN B2/D1.5: a cloth entity's `MeshDesc::Custom` tracks solver
    /// particles every frame, its transform is pinned to identity
    /// (world-space soup), and the existing extraction path draws it.
    #[test]
    fn soft_body_mesh_tracks_solver_particles() {
        use ornis_physics::{ClothPin, SoftBody};

        let mut engine = Engine::new();
        let entity = engine
            .world_mut()
            .store_mut()
            .expect("world store")
            .create_entity();
        let origin = Vec3::new(0.0, 2.0, 0.0);
        engine.world_mut().store_mut().expect("world store").insert(
            entity,
            SoftBody::cloth_grid(origin, 4, 4, 0.25, 1.0, 0.0, 0.0, 1e-4, ClothPin::TopRow),
        );
        engine.world_mut().store_mut().expect("world store").insert(
            entity,
            MeshDesc::Custom {
                positions: Vec::new(),
                indices: Vec::new(),
            },
        );
        // Deliberately non-identity: the bridge must reset it (world soup).
        engine
            .world_mut()
            .store_mut()
            .expect("world store")
            .insert(entity, transform(Vec3::new(9.0, 9.0, 9.0)));
        engine.world_mut().store_mut().expect("world store").insert(
            entity,
            MaterialDesc::Dielectric {
                base_color: [0.5, 0.5, 0.5],
                roughness: Clamped01::new(0.5),
                emission: [0.0, 0.0, 0.0],
                metallic: ornis_core::Metallic::new(0.0),
            },
        );
        install_physics(&mut engine, Vec3::new(0.0, -9.81, 0.0));

        // Kick the free particles sideways: a hanging sheet at rest is an
        // exact equilibrium (nothing would move), so the solver run is
        // proven by the resulting pendulum swing, not by gravity alone.
        engine
            .world_mut()
            .store_mut()
            .expect("world store")
            .write_lane::<SoftBody>()
            .expect("soft lane")
            .get_mut(entity)
            .expect("entity soft body")
            .particles
            .iter_mut()
            .filter(|p| p.inv_mass > 0.0)
            .for_each(|p| p.velocity.x = 1.5);
        for _ in 0..60 {
            engine.run_frame(1.0 / 60.0);
        }

        let store = engine.world().store().expect("world store");
        let mesh_lane = store.read_lane::<MeshDesc>().expect("mesh lane");
        let mesh = mesh_lane.get(entity).expect("entity mesh");
        let (positions, indices) = mesh.as_custom().expect("still a Custom soup");
        assert_eq!(positions.len(), 16, "one vertex per particle");
        assert_eq!(indices.len(), 2 * 3 * 3 * 3, "two tris per cell");
        // Pinned corner never moved; a free particle swung sideways.
        assert_eq!(positions[0], origin.to_array());
        let swung = positions
            .iter()
            .any(|p| (p[0] - origin.to_array()[0]).abs() > 0.05);
        assert!(swung, "free cloth swung under its initial kick");
        let transform_lane = store.read_lane::<TransformDesc>().expect("transform lane");
        let transform = transform_lane.get(entity).expect("entity transform");
        assert_eq!(transform.translation.to_array(), [0.0, 0.0, 0.0]);
        assert_eq!(transform.rotation_array(), [0.0, 0.0, 0.0, 1.0]);
        // The pre-existing extraction path draws the soup unchanged.
        let extracted = extract_render_data(store);
        assert_eq!(extracted.custom_meshes.len(), 1);
        assert_eq!(extracted.custom_meshes[0].vertices.len(), 16);
        assert_eq!(
            extracted.custom_meshes[0].instance.model_matrix,
            glam::Mat4::IDENTITY
        );
    }

    /// PLAN B2/D1 leftover #3: a chain entity (empty `surface`) with a
    /// [`RopeMesh`] lane uploads a tube soup tracking the solver particles
    /// every frame, its transform pinned to identity (world-space soup), and
    /// the existing extraction path draws it.
    #[test]
    fn rope_mesh_uploads_tube_soup_tracking_solver() {
        use ornis_physics::SoftBody;

        let mut engine = Engine::new();
        let entity = engine
            .world_mut()
            .store_mut()
            .expect("world store")
            .create_entity();
        let origin = Vec3::new(0.0, 2.0, 0.0);
        engine.world_mut().store_mut().expect("world store").insert(
            entity,
            SoftBody::chain(origin, Vec3::NEG_Y, 6, 0.25, 1.0, 0.0),
        );
        engine.world_mut().store_mut().expect("world store").insert(
            entity,
            RopeMesh {
                radius: 0.05,
                sides: 6,
            },
        );
        engine.world_mut().store_mut().expect("world store").insert(
            entity,
            MeshDesc::Custom {
                positions: Vec::new(),
                indices: Vec::new(),
            },
        );
        // Deliberately non-identity: the bridge must reset it (world soup).
        engine
            .world_mut()
            .store_mut()
            .expect("world store")
            .insert(entity, transform(Vec3::new(9.0, 9.0, 9.0)));
        engine.world_mut().store_mut().expect("world store").insert(
            entity,
            MaterialDesc::Dielectric {
                base_color: [0.5, 0.5, 0.5],
                roughness: Clamped01::new(0.5),
                emission: [0.0, 0.0, 0.0],
                metallic: ornis_core::Metallic::new(0.0),
            },
        );
        install_physics(&mut engine, Vec3::new(0.0, -9.81, 0.0));

        // Same kick as the cloth test: a hanging chain at rest is an exact
        // equilibrium, so motion is proven by the resulting pendulum swing.
        engine
            .world_mut()
            .store_mut()
            .expect("world store")
            .write_lane::<SoftBody>()
            .expect("soft lane")
            .get_mut(entity)
            .expect("entity soft body")
            .particles
            .iter_mut()
            .filter(|p| p.inv_mass > 0.0)
            .for_each(|p| p.velocity.x = 1.5);
        for _ in 0..60 {
            engine.run_frame(1.0 / 60.0);
        }

        let store = engine.world().store().expect("world store");
        let mesh_lane = store.read_lane::<MeshDesc>().expect("mesh lane");
        let mesh = mesh_lane.get(entity).expect("entity mesh");
        let (positions, indices) = mesh.as_custom().expect("still a Custom soup");
        assert_eq!(positions.len(), 6 * 6, "one ring of 6 per particle");
        assert_eq!(indices.len(), (6 - 1) * 6 * 6, "two tris per side quad");
        assert!(positions.len() > 6, "tube soup outnumbers the particles");
        // Pinned particle never moved: its whole ring hugs the origin.
        for v in &positions[0..6] {
            let dist = Vec3::from_array(*v).distance(origin);
            assert!((dist - 0.05).abs() < 1e-3, "pinned ring at radius: {v:?}");
        }
        // A free particle swung sideways under its initial kick.
        let swung = positions
            .iter()
            .any(|p| (p[0] - origin.to_array()[0]).abs() > 0.05);
        assert!(swung, "free chain swung under its initial kick");
        let transform_lane = store.read_lane::<TransformDesc>().expect("transform lane");
        let transform = transform_lane.get(entity).expect("entity transform");
        assert_eq!(transform.translation.to_array(), [0.0, 0.0, 0.0]);
        assert_eq!(transform.rotation_array(), [0.0, 0.0, 0.0, 1.0]);
        // The pre-existing extraction path draws the soup unchanged.
        let extracted = extract_render_data(store);
        assert_eq!(extracted.custom_meshes.len(), 1);
        assert_eq!(extracted.custom_meshes[0].vertices.len(), 6 * 6);
        assert_eq!(
            extracted.custom_meshes[0].instance.model_matrix,
            glam::Mat4::IDENTITY
        );
    }

    #[test]
    fn physics_sync_out_rotates_particle_effect_emitter_offsets() {
        use ornis_core::{GlobalTransform, Transform, UnitQuat};
        use ornis_render::particles::{ParticleEffect, ParticleEffectEmitter, ParticleEmitter};

        let mut engine = Engine::new();
        {
            let store = engine.world_mut().store_mut().expect("world store");
            let effect_entity = store.create_entity();
            let rot = UnitQuat::normalize(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2))
                .expect("unit quat");
            store.insert(
                effect_entity,
                Transform {
                    translation: Vec3::ZERO,
                    rotation: rot,
                    scale: Vec3::ONE,
                },
            );
            store.insert(
                effect_entity,
                GlobalTransform {
                    translation: Vec3::ZERO,
                    rotation: rot,
                    scale: Vec3::ONE,
                },
            );
            store.insert(
                effect_entity,
                ParticleEffect {
                    emitters: vec![ParticleEffectEmitter {
                        emitter: ParticleEmitter::default(),
                        // Local +Z rotated by +90° around Y lands at +X = (10, 0, 0).
                        offset: Vec3::new(0.0, 0.0, 10.0),
                    }],
                    ..Default::default()
                },
            );

            // Fill 64+ bodies near the UNROTATED offset (0, 0, 10) first.
            for i in 0..65 {
                let b = store.create_entity();
                let pos = Vec3::new(0.0, 0.0, 10.0 + i as f32 * 0.01);
                store.insert(b, RigidBody::new_sphere(pos, 0.25, 0.0));
                store.insert(b, transform(pos));
            }
            // Add one body right at the ROTATED emitter world position (10, 0, 0) last.
            let near_rotated = store.create_entity();
            let rotated_pos = Vec3::new(10.0, 0.0, 0.0);
            store.insert(near_rotated, RigidBody::new_sphere(rotated_pos, 0.25, 0.0));
            store.insert(near_rotated, transform(rotated_pos));
        }

        install_physics(&mut engine, Vec3::ZERO);
        engine.run_frame(1.0 / 60.0);

        let colliders = engine
            .world()
            .resources()
            .get::<Mutex<ParticleColliders>>()
            .expect("particle colliders resource")
            .lock()
            .expect("collider lock")
            .clone();
        assert_eq!(colliders.len(), ParticleColliders::capacity());
        assert_eq!(colliders.stats(0).dropped, 2);
        let has_rotated_target = colliders
            .into_iter()
            .any(|c| (c.position - Vec3::new(10.0, 0.0, 0.0)).length() < 1e-3);
        assert!(
            has_rotated_target,
            "rotated effect emitter offset must select the collider at (10, 0, 0)"
        );
    }

    #[test]
    fn collect_emitter_positions_resolves_child_without_global_transform() {
        use ornis_core::{ChildOf, GlobalTransform, Transform};
        use ornis_render::particles::ParticleEmitter;

        let mut store = SmartStore::new();
        let parent = store.create_entity();
        store.insert(
            parent,
            GlobalTransform::from_local(Transform::from_translation(Vec3::new(50.0, 0.0, 0.0))),
        );
        let child = store.create_entity();
        store.insert(child, ChildOf(parent));
        store.insert(child, Transform::from_translation(Vec3::new(1.0, 2.0, 0.0)));
        store.insert(child, ParticleEmitter::default());

        // Broken hierarchy child (parent has no transform) must be skipped, not placed at local coords.
        let orphan_parent = store.create_entity();
        let broken_child = store.create_entity();
        store.insert(broken_child, ChildOf(orphan_parent));
        store.insert(
            broken_child,
            Transform::from_translation(Vec3::new(9.0, 9.0, 9.0)),
        );
        store.insert(broken_child, ParticleEmitter::default());

        let positions = collect_emitter_positions(&store);
        assert_eq!(positions, vec![Vec3::new(51.0, 2.0, 0.0)]);
    }

    fn build_over_64_collider_scene(
        emitter: &ornis_render::particles::ParticleEmitter,
        emitter_pos: Vec3,
        nearest_first: bool,
    ) -> ParticleColliders {
        let mut engine = Engine::new();
        {
            let store = engine.world_mut().store_mut().expect("world store");
            let emitter_entity = store.create_entity();
            store.insert(emitter_entity, emitter.clone());
            store.insert(emitter_entity, transform(emitter_pos));
            store.insert(
                emitter_entity,
                ornis_core::Transform::from_translation(emitter_pos),
            );
            let add_nearest = |store: &mut SmartStore| {
                let floor = store.create_entity();
                store.insert(
                    floor,
                    RigidBody::try_new_halfspace(Vec3::ZERO, Vec3::Y, 0.0).expect("static floor"),
                );
            };
            let add_far = |store: &mut SmartStore, i: usize| {
                let far = store.create_entity();
                let pos = Vec3::new(100.0 + i as f32 * 2.0, 0.0, 0.0);
                store.insert(far, RigidBody::new_sphere(pos, 0.5, 0.0));
                store.insert(far, transform(pos));
            };
            if nearest_first {
                add_nearest(store);
                for i in (0..70).rev() {
                    add_far(store, i);
                }
            } else {
                for i in 0..70 {
                    add_far(store, i);
                }
                add_nearest(store);
            }
        }
        install_physics(&mut engine, Vec3::ZERO);
        engine.run_frame(1.0 / 60.0);

        let colliders = engine
            .world()
            .resources()
            .get::<Mutex<ParticleColliders>>()
            .expect("particle colliders resource")
            .lock()
            .expect("collider lock")
            .clone();
        assert_eq!(colliders.len(), ParticleColliders::capacity());
        assert_eq!(colliders.stats(0).dropped, 7);
        colliders
    }

    #[test]
    fn gpu_particle_colliders_select_nearest_among_more_than_64_bodies() {
        use ornis_render::particles::{
            EmitterInstance, ParticleCollision, ParticleEmitter, ParticleSettings, ParticleState,
        };

        let Some((device, queue)) = ornis_render::try_headless_device() else {
            eprintln!(
                "SKIPPED (gpu_particle_colliders_select_nearest_among_more_than_64_bodies): no wgpu adapter"
            );
            return;
        };

        let emitter = ParticleEmitter {
            spawn_rate: 60.0,
            lifetime: [10.0, 10.0],
            speed: [4.0, 4.0],
            direction: Vec3::NEG_Y,
            spread_degrees: 0.0,
            size: [0.1, 0.1],
            max_particles: 16,
            seed: 9,
            ..Default::default()
        };
        let emitter_pos = Vec3::new(0.0, 2.0, 0.0);
        let settings = ParticleSettings {
            dt: 1.0 / 60.0,
            gravity: Vec3::ZERO,
            collision: ParticleCollision::Bounce {
                restitution: 0.5,
                friction: 0.2,
            },
            ..Default::default()
        };
        let placed =
            EmitterInstance::placed(Entity::new(1), emitter.clone(), emitter_pos, Quat::IDENTITY);

        let mut results = Vec::new();
        for nearest_first in [false, true] {
            let colliders = build_over_64_collider_scene(&emitter, emitter_pos, nearest_first);
            let mut state = ParticleState::default();
            state.set_colliders(colliders);
            let mut records = state
                .run_headless_frames_for_test(
                    &device,
                    &queue,
                    std::slice::from_ref(&placed),
                    settings,
                    60,
                )
                .expect("headless GPU particle readback");
            records.sort_by_key(|r| r.0);
            assert!(!records.is_empty(), "particles spawned on GPU");
            assert!(
                records.iter().any(|(_, _, vel)| vel.y > 0.5),
                "particles bounced off nearest body (nearest_first={nearest_first}): {records:?}"
            );
            assert!(
                records.iter().all(|(_, pos, _)| pos.y > -0.05),
                "particles stayed above floor (nearest_first={nearest_first}): {records:?}"
            );
            results.push(records);
        }

        assert_eq!(results[0].len(), results[1].len(), "live count parity");
        for (a, b) in results[0].iter().zip(results[1].iter()) {
            assert_eq!(a.0, b.0, "birth id parity");
            assert!(
                (a.1 - b.1).length() < 1e-3,
                "position parity: {:?} vs {:?}",
                a.1,
                b.1
            );
            assert!(
                (a.2 - b.2).length() < 1e-3,
                "velocity parity: {:?} vs {:?}",
                a.2,
                b.2
            );
        }
    }
}
