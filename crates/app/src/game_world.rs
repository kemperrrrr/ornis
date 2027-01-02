//! Single game world: one type, two roles.
//!
//! [`GameWorld`] is the only scene-backed world type: it owns one [`Engine`] plus the scene entity list and a monotonic mutation counter, and serves both the authoritative native/editor host and the browser replica — the two instances differ only in their [`SceneRole`] phantom parameter ([`Authoritative`] vs [`Replica`]) and in how scenes cross the serialization boundary (IDEAS §28), never in the world layout itself.
//!
//! System registration uses the staged [`Engine`] plan
//! directly ([`Stage`](ornis_core::Stage) via
//! [`Engine::add_stage_system`](ornis_core::Engine::add_stage_system) /
//! [`Engine::stage_schedule_mut`](ornis_core::Engine::stage_schedule_mut)):
//! `Input` systems consume the per-frame input, `Gameplay` systems run
//! intent and physics at the fixed step, `PostFrame` runs the variable
//! script tick, propagates poses and extracts audio/render views.

use std::collections::HashMap;
use std::marker::PhantomData;

use editor_backend::remote::SceneRoots;
use ornis_animation::{
    AnimEvent, ClipId, ControlRig, JointId, JointMask, MaskId, SkelLayerStack, SkelTree, Skeleton,
    SyncMark,
};
use ornis_assets::scene::{EntityDesc, Scene};
use ornis_core::{
    Authoritative, Color, Engine, Entity, EnvironmentWeight, Position, Replica, SceneEntities,
    SceneRole, SceneVersion, Seconds, SmartStore, Surface, UnitQuat,
};
use ornis_render::extraction::{RenderLights, extract_render_data};
use ornis_render::particles::{ParticleEffect, ParticleEffectRef};
use ornis_render::{
    DirectionalLight, FrameUpload, OrbitCamera, StudioLights, install_orbit_camera,
};

/// Single scene-backed game world: one [`Engine`] plus its scene entities.
///
/// The native showcase and the editor server run the authoritative instance
/// ([`Authoritative`], the default: a bare
/// `GameWorld` keeps meaning the authoritative world); the browser viewport
/// runs a [`ReplicaGameWorld`] populated from serialized snapshots across
/// the boundary (IDEAS §28) — construct it with
/// [`ReplicaGameWorld::new_replica`]/[`ReplicaGameWorld::from_scene_replica`],
/// never by reusing the authoritative constructors. Physics, audio,
/// scripting and GPU state stay specialized resources installed by the
/// platform through [`GameWorld::engine_mut`], never duplicated here.
/// That `engine_mut` (a `&mut Engine<Running>` late-registration hatch, in
/// the `install_*` family style) is the deliberate legacy seam: the 50+
/// platform installers are not migrated to the builder, so scene-backed
/// setup keeps registering between frames here.
///
/// Scene membership lives in a [`SceneEntities`]
/// newtype and the mutation counter in a
/// [`SceneVersion`]: both serialize as the plain
/// underlying JSON numbers, so snapshots and the WASM boundary are unchanged
/// — the `/api/*` transport stays `u64` on the wire and `SceneVersion`
/// converts with `From` at the edges.
pub struct GameWorld<Role: SceneRole = Authoritative> {
    engine: Engine,
    /// Authored scene entities: the environment is not part of this list
    /// (see [`Self::environment_entities`]).
    entities: SceneEntities,
    /// Loader-owned environment entities spawned from the scene. They live
    /// in the same store (their components carry the environment) but stay
    /// out of [`Self::entities`], so gameplay consumers count only content.
    environment_entities: Vec<Entity>,
    /// Synthetic root entities created by [`Self::spawn_scene`] (which carry
    /// no `Transform`/`Name` of their own) so [`Self::clear_scene`] despawns them.
    spawned_scene_roots: Vec<Entity>,
    version: SceneVersion,
    /// Asset registry for this world. Users load through [`Self::load`] or
    /// [`Self::assets_mut`] rather than constructing a standalone server.
    assets: ornis_assets::AssetServer,
    /// Optional active screen director driving [`crate::screen::GameScreen`] transitions.
    screens: Option<Box<crate::screen::ScreenDirector>>,
    /// Window title. Default is `Ornis Engine`; [`Self::set_title`] replaces it.
    title: String,
    role: PhantomData<Role>,
}

/// Browser replica of the scene-backed world: same layout as the
/// authoritative [`GameWorld`], only the transport differs (snapshots cross
/// the serialization boundary instead of shared memory).
pub type ReplicaGameWorld = GameWorld<Replica>;

impl<Role: SceneRole> Default for GameWorld<Role> {
    fn default() -> Self {
        Self::new_in_role()
    }
}

impl GameWorld {
    /// Creates an empty authoritative world with no scene entities.
    pub fn new() -> Self {
        Self::new_in_role()
    }

    /// Creates an authoritative world populated from a serialized scene
    /// description.
    pub fn from_scene(scene: &Scene) -> Self {
        let mut world = Self::new();
        world.replace_scene(scene);
        world
    }

    /// Installs `screen` as the active [`crate::screen::GameScreen`] and
    /// immediately runs its [`on_enter`](crate::screen::GameScreen::on_enter).
    ///
    /// If a previous screen was active, its `on_exit` runs and all of its
    /// entities and screen-scoped assets are freed first.
    pub fn set_screen(&mut self, screen: impl crate::screen::GameScreen) {
        let mut director = self
            .screens
            .take()
            .unwrap_or_else(|| Box::new(crate::screen::ScreenDirector::new()));
        director.set_initial(self, Box::new(screen));
        self.screens = Some(director);
    }

    /// Requests a transition to `next` using `transition` (processed on the
    /// next [`Self::frame`] / [`Self::frame_secs`]).
    // qual:api — public screen-switching API; in-tree callers are tests or examples.
    pub fn switch_screen(
        &mut self,
        next: impl crate::screen::GameScreen,
        transition: ornis_gameplay::Transition,
    ) {
        let director = self
            .screens
            .get_or_insert_with(|| Box::new(crate::screen::ScreenDirector::new()));
        director.queue(crate::screen::SwitchRequest::Direct {
            next: Box::new(next),
            transition,
        });
    }

    /// Requests a transition through `loading` while `loader` prepares the
    /// next screen.
    // qual:api — public screen-switching API; in-tree callers are tests or examples.
    pub fn switch_screen_via_loading(
        &mut self,
        loading: impl crate::screen::GameScreen,
        loader: impl crate::screen::SceneLoader,
        transition: ornis_gameplay::Transition,
    ) {
        let director = self
            .screens
            .get_or_insert_with(|| Box::new(crate::screen::ScreenDirector::new()));
        director.queue(crate::screen::SwitchRequest::ViaLoading {
            loading: Box::new(loading),
            loader: Box::new(loader),
            transition,
        });
    }

    /// Current screen-transition phase ([`ornis_gameplay::TransitionPhase::Idle`]
    /// when no screen director or transition is active).
    #[must_use]
    pub fn transition_phase(&self) -> ornis_gameplay::TransitionPhase {
        self.screens
            .as_deref()
            .map_or(ornis_gameplay::TransitionPhase::Idle, |d| {
                d.transition_phase()
            })
    }

    /// Whether a screen transition is currently in progress.
    #[must_use]
    pub fn is_transitioning(&self) -> bool {
        self.screens
            .as_deref()
            .is_some_and(|d| d.is_transitioning())
    }

    /// Error message from the most recent failed [`crate::screen::SceneLoader`]
    /// (for example a [`crate::screen::BackgroundLoader`] whose worker panicked
    /// or disconnected), cleared when the next transition begins.
    #[must_use]
    // qual:api — public screen-switching API; in-tree callers are tests or examples.
    pub fn last_load_error(&self) -> Option<&str> {
        self.screens.as_deref().and_then(|d| d.last_load_error())
    }

    /// Reads cross-level state of type `T`: a world resource that screen
    /// exits keep (see [`crate::screen::ScreenContext::state`]).
    #[must_use]
    // qual:api — public screen-switching API; in-tree callers are tests or examples.
    pub fn saved_state<T: Send + Sync + 'static>(&self) -> Option<&T> {
        self.engine.world().resources().get::<T>()
    }

    /// Mutable access to cross-level state of type `T`.
    // qual:api — public screen-switching API; in-tree callers are tests or examples.
    pub fn saved_state_mut<T: Send + Sync + 'static>(&mut self) -> Option<&mut T> {
        self.engine.world_mut().resources_mut().get_mut::<T>()
    }

    /// Stores `value` as cross-level state of its type, returning the
    /// previous value of that type.
    // qual:api — public screen-switching API; in-tree callers are tests or examples.
    pub fn save_state<T: Send + Sync + 'static>(&mut self, value: T) -> Option<T> {
        self.engine.world_mut().insert(value)
    }

    /// Spawns a RON [`Scene`] loaded through [`Self::assets_mut`] and returns
    /// one synthetic root entity.
    ///
    /// The scene's own hierarchy is preserved: only its roots hang under the
    /// returned root, children keep their `parent` links. Every registry
    /// component is hydrated and explicit `Collider`/`Body` entries get a
    /// solver body at the propagated world pose (no animator is created). A
    /// glTF [`Model`](ornis_assets::Model) spawns through [`GameWorld::spawn`]
    /// of its [`Handle`](ornis_assets::Handle). Loading never starts a clip.
    ///
    /// # Errors
    ///
    /// [`AssetError::UnknownHandle`](ornis_assets::AssetError::UnknownHandle)
    /// when `handle` is not loaded, or a scene error (dangling parent,
    /// unknown/runtime-only component) when the file is invalid. The world
    /// is untouched.
    pub fn spawn_scene(
        &mut self,
        handle: &ornis_assets::Handle<Scene>,
    ) -> Result<Entity, ornis_assets::AssetError> {
        let Some(scene) = self.assets.get(handle).cloned() else {
            return Err(ornis_assets::AssetError::UnknownHandle {
                index: handle.id().index(),
            });
        };
        let store = self
            .engine_mut()
            .world_mut()
            .store_mut()
            .expect("engine always carries a store");
        store.register::<ornis_assets::scene::TransformDesc>();
        store.register::<ornis_assets::scene::MeshDesc>();
        store.register::<ornis_assets::scene::MaterialDesc>();
        // Entities first: a rejected scene must not leave a root behind.
        let entities = insert_scene_entities_in(store, &scene)?;
        let root = store.create_entity();
        // Only the scene roots hang under the synthetic root: children keep
        // the parent links the file declared (their transforms are local).
        for (desc, entity) in scene.entities.iter().zip(&entities) {
            if desc.parent_id().is_none()
                && let Err(error) = ornis_core::set_parent(store, *entity, root)
            {
                // The scene was already inserted: undo it all so the
                // documented "world untouched" contract holds.
                destroy_all(store, &entities);
                if store.is_alive(root) {
                    store.destroy_entity(root);
                }
                return Err(ornis_assets::SceneLoadError::new(error.to_string()).into());
            }
        }
        ornis_core::hierarchy::propagate_transforms(store);
        self.spawned_scene_roots.push(root);
        Ok(root)
    }

    /// Starts `name` on `entity`, fading from whatever plays there now.
    ///
    /// The named playback entry for both player kinds: a character root
    /// carrying an [`Animator`](ornis_animation::Animator) catalog starts
    /// the clip on every skeletal target (the first production caller of
    /// [`AnimatorMut::play_crossfade`](ornis_animation::AnimatorMut::play_crossfade)),
    /// an object entity crossfades its [`AnimPlayer`](ornis_animation::AnimPlayer)
    /// to the named clip. Loading never autoplays. A non-positive
    /// `duration` cuts without a fade, as does a start over a fade still
    /// in flight (one fade per entity); the fresh cursor resets `speed`
    /// and `weight` to `1.0`. Paused clocks and stop/replay semantics
    /// stay with [`Self::resume_animation`],
    /// [`Self::pause_animation`] and [`Self::stop_animation`].
    ///
    /// # Errors
    ///
    /// [`PlaybackError::TreeDriven`] when `entity` is driven by an
    /// animation tree ([`clear_skel_tree`](crate::anim_wiring::clear_skel_tree)
    /// takes the root back for the player).
    /// [`PlaybackError::Missing`] when `entity` has no animator catalog
    /// and no player. [`PlaybackError::UnknownClip`] when `name` is not
    /// indexed.
    pub fn play_animation(
        &mut self,
        entity: Entity,
        name: &str,
        duration: Seconds,
    ) -> Result<(), PlaybackError> {
        let store = self.anim_store()?;
        crate::anim_wiring::play_crossfade(store, entity, name, duration)
    }

    /// Resumes the entity's animation player at its held clock (skeletal
    /// or object).
    ///
    /// Does not restart: a paused clock continues where it stopped, as
    /// between [`Self::pause_animation`] and [`Self::stop_animation`].
    /// Named starts go through [`Self::play_animation`].
    ///
    /// # Errors
    ///
    /// [`PlaybackError::Missing`] when `entity` has no player;
    /// [`PlaybackError::TreeDriven`] when `entity` is a `SkelTree`
    /// root (the tree drives it, not a player).
    // qual:api — host playback control; in-tree callers are tests.
    pub fn resume_animation(&mut self, entity: Entity) -> Result<(), PlaybackError> {
        let store = self.anim_store()?;
        if crate::anim_wiring::tree_driven(store, entity) {
            return Err(PlaybackError::TreeDriven);
        }
        if crate::anim_wiring::set_playing(store, entity, true) {
            Ok(())
        } else {
            Err(PlaybackError::Missing)
        }
    }

    /// Pauses the entity's animation player at the current clock.
    ///
    /// # Errors
    ///
    /// [`PlaybackError::Missing`] when `entity` has no player;
    /// [`PlaybackError::TreeDriven`] when `entity` is a `SkelTree`
    /// root.
    pub fn pause_animation(&mut self, entity: Entity) -> Result<(), PlaybackError> {
        let store = self.anim_store()?;
        if crate::anim_wiring::tree_driven(store, entity) {
            return Err(PlaybackError::TreeDriven);
        }
        if crate::anim_wiring::set_playing(store, entity, false) {
            Ok(())
        } else {
            Err(PlaybackError::Missing)
        }
    }

    /// Stops the entity's animation player: pauses and rewinds to zero.
    ///
    /// # Errors
    ///
    /// [`PlaybackError::Missing`] when `entity` has no player;
    /// [`PlaybackError::TreeDriven`] when `entity` is a `SkelTree`
    /// root.
    pub fn stop_animation(&mut self, entity: Entity) -> Result<(), PlaybackError> {
        let store = self.anim_store()?;
        if crate::anim_wiring::tree_driven(store, entity) {
            return Err(PlaybackError::TreeDriven);
        }
        let found = crate::anim_wiring::set_playing(store, entity, false);
        let rewound = crate::anim_wiring::rewind_player(store, entity);
        if found || rewound {
            Ok(())
        } else {
            Err(PlaybackError::Missing)
        }
    }

    /// Store the playback entries write through. The engine always
    /// carries one; without it a playback call reports
    /// [`PlaybackError::Missing`] instead of panicking.
    fn anim_store(&mut self) -> Result<&mut SmartStore, PlaybackError> {
        self.engine_mut()
            .world_mut()
            .store_mut()
            .ok_or(PlaybackError::Missing)
    }

    /// Runs one frame and returns its CPU-side render payload.
    ///
    /// The engine advances bounded fixed steps first, then the
    /// once-per-frame schedule; extraction observes the final poses.
    /// Platform GPU presentation (`RenderFrame3D` / WASM adapter) consumes
    /// the returned [`FrameUpload`] through its own existing path.
    pub fn frame(&mut self, delta_seconds: f32) -> FrameUpload {
        self.frame_secs(Seconds::new(delta_seconds))
    }

    /// Runs one frame with a [`Seconds`] delta and returns its CPU-side
    /// render payload (same contract as [`Self::frame`]: finite and
    /// non-negative).
    pub fn frame_secs(&mut self, delta: Seconds) -> FrameUpload {
        if let Some(mut director) = self.screens.take() {
            director.step(self, delta);
            self.screens = Some(director);
        }
        ornis_core::install_transform_propagation(self.engine_mut());
        self.engine.run_frame_secs(delta);
        self.frame_upload()
    }
}

pub use crate::anim_wiring::PlaybackError;

impl GameWorld<Replica> {
    /// Runs one frame of a replica world and returns its CPU-side render
    /// payload (same contract as [`GameWorld::frame`]).
    ///
    /// Replicas mirror snapshots and never host game screens.
    /// The engine advances bounded fixed steps first, then the
    /// once-per-frame schedule; extraction observes the final poses.
    /// Platform GPU presentation (`RenderFrame3D` / WASM adapter) consumes
    /// the returned [`FrameUpload`] through its own existing path.
    pub fn frame(&mut self, delta_seconds: f32) -> FrameUpload {
        self.frame_secs(Seconds::new(delta_seconds))
    }

    /// Runs one frame with a [`Seconds`] delta and returns its CPU-side
    /// render payload (same contract as [`Self::frame`]: finite and
    /// non-negative).
    pub fn frame_secs(&mut self, delta: Seconds) -> FrameUpload {
        ornis_core::install_transform_propagation(self.engine_mut());
        self.engine.run_frame_secs(delta);
        self.frame_upload()
    }

    /// Creates an empty replica world with no scene entities.
    pub fn new_replica() -> Self {
        Self::new_in_role()
    }

    /// Creates a replica world populated from a serialized scene
    /// description (the snapshot side of the serialization boundary).
    pub fn from_scene_replica(scene: &Scene) -> Self {
        let mut world = Self::new_replica();
        world.replace_scene(scene);
        world
    }
}

impl<Role: SceneRole> GameWorld<Role> {
    fn new_in_role() -> Self {
        Self {
            engine: Engine::new(),
            entities: SceneEntities::new(),
            environment_entities: Vec::new(),
            spawned_scene_roots: Vec::new(),
            version: SceneVersion::ZERO,
            assets: ornis_assets::AssetServer::new(),
            screens: None,
            title: "Ornis Engine".to_owned(),
            role: PhantomData,
        }
    }

    /// The asset registry owned by this world.
    pub fn assets(&self) -> &ornis_assets::AssetServer {
        &self.assets
    }

    /// The asset registry owned by this world.
    ///
    /// Load with [`Self::load`] or `assets_mut().load::<T>(path)`. The returned
    /// [`Handle`](ornis_assets::Handle) is owned, so the borrow ends before
    /// [`Self::spawn`] or [`GameWorld::spawn_scene`].
    pub fn assets_mut(&mut self) -> &mut ornis_assets::AssetServer {
        &mut self.assets
    }

    /// Loads the asset at `path` as `A`.
    ///
    /// Same contract as [`AssetServer::load`](ornis_assets::AssetServer::load):
    /// the type parameter selects the asset and the extension selects the
    /// importer. Delegates to [`Self::assets_mut`].
    ///
    /// # Errors
    ///
    /// The same [`AssetError`](ornis_assets::AssetError) values as
    /// [`AssetServer::load`](ornis_assets::AssetServer::load).
    pub fn load<A: ornis_assets::Asset>(
        &mut self,
        path: impl AsRef<std::path::Path>,
    ) -> Result<ornis_assets::Handle<A>, ornis_assets::AssetError> {
        self.assets_mut().load(path)
    }

    /// Stores the window title.
    ///
    /// The default, set by [`GameWorld::new`] and
    /// [`ReplicaGameWorld::new_replica`], is `Ornis Engine`.
    pub fn set_title(&mut self, title: impl Into<String>) {
        self.title = title.into();
    }

    /// Window title stored by [`Self::set_title`].
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Monotonic scene-mutation counter: bumped by every
    /// [`Self::replace_scene`] (and therefore once by [`Self::from_scene`]).
    /// Frame execution alone never bumps it.
    pub fn version(&self) -> SceneVersion {
        self.version
    }

    /// Returns the shared engine for read-only inspection.
    pub fn engine(&self) -> &Engine {
        &self.engine
    }

    /// Returns the shared engine for platform setup (orbit camera, physics,
    /// gameplay, audio, GPU resources) and custom systems.
    ///
    /// Scene replacement and frame execution should normally use
    /// [`Self::replace_scene`] and [`Self::frame`] so the entity list and
    /// extraction resource remain consistent.
    pub fn engine_mut(&mut self) -> &mut Engine {
        &mut self.engine
    }

    /// Number of authored scene entities currently represented in the ECS.
    ///
    /// Loader-owned environment entities are not content and are not counted
    /// ([`Self::environment_entities`] lists them).
    pub fn entity_count(&self) -> usize {
        self.entities.len()
    }

    /// Returns the handles of authored entities populated from the current
    /// scene.
    ///
    /// The slice excludes auxiliary entities inserted through
    /// [`Self::engine_mut`] (platform-attached physics bodies and the like)
    /// and the loader-owned environment entities, which have their own
    /// [`Self::environment_entities`] accessor: a consumer that counts
    /// renderable/content entities never has to remember a filter.
    pub fn entities(&self) -> &[Entity] {
        self.entities.as_slice()
    }

    /// Returns the scene-entity membership as a
    /// [`SceneEntities`] newtype.
    ///
    /// Same handles as [`Self::entities`], kept distinct from auxiliary
    /// runtime entities at the type level.
    pub fn scene_entities(&self) -> &SceneEntities {
        &self.entities
    }

    /// Live handles of the loader-owned environment entities (lights,
    /// camera, ambient) spawned from the scene.
    ///
    /// The separate half of [`Self::entities`]: they exist in the store so
    /// their components drive the environment, but they are not renderable
    /// content and do not appear in scene counts or gameplay lists. Despawned
    /// handles are filtered out, so the iterator only names entities the
    /// store still knows.
    pub fn environment_entities(&self) -> impl Iterator<Item = Entity> + '_ {
        let store = self.engine.world().store();
        self.environment_entities
            .iter()
            .copied()
            .filter(move |entity| store.is_some_and(|store| store.is_alive(*entity)))
    }

    /// Replaces the scene entities with `scene.entities` and publishes the
    /// scene lighting as the [`RenderLights`] resource.
    ///
    /// The camera stays frame/view state owned by the caller; lights and
    /// ambient are world state now. Bumps [`Self::version`] so snapshot
    /// clients can cheaply detect the replacement. An invalid scene is
    /// logged and leaves the previous world intact
    /// ([`Self::try_replace_scene`] reports the cause).
    pub fn replace_scene(&mut self, scene: &Scene) {
        if let Err(error) = self.try_replace_scene(scene) {
            eprintln!("replace_scene: {error}");
        }
    }

    /// Transactional [`Self::replace_scene`]: the scene is validated (ids,
    /// hierarchy, registry components) and its entities created before any
    /// live entity is destroyed, so a bad file changes nothing.
    ///
    /// # Errors
    ///
    /// [`SceneLoadError`](ornis_assets::SceneLoadError) for a scene the
    /// loader rejects (dangling parent, unknown or runtime-only component,
    /// malformed payload, instance).
    pub fn try_replace_scene(&mut self, scene: &Scene) -> Result<(), ornis_assets::SceneLoadError> {
        // No environment materialization here: file-loaded scenes already
        // carry their environment as components; a programmatic root-only
        // scene still renders through the `RenderLights::from_scene`
        // fallback (ADR 0002). The authored/service split below keeps
        // `entities()` positional with the snapshot metadata, which lists
        // authored entities only.
        let created = insert_scene_entities(&mut self.engine, scene)?;
        let previous = std::mem::take(&mut self.entities);
        let previous_environment = std::mem::take(&mut self.environment_entities);
        if let Some(store) = self.engine.world().store() {
            for entity in previous.iter().copied().chain(previous_environment) {
                if store.is_alive(entity) {
                    store.destroy_entity(entity);
                }
            }
        }
        // Split at the one definition: the authored list feeds gameplay and
        // counts, the service list keeps the environment entities reachable
        // without polluting it.
        let mut authored = Vec::new();
        for (entity, desc) in created.into_iter().zip(&scene.entities) {
            if desc.is_environment_entity() {
                self.environment_entities.push(entity);
            } else {
                authored.push(entity);
            }
        }
        self.entities = authored.into();
        self.publish_render_lights(RenderLights::from_scene(scene));
        self.version.bump();
        Ok(())
    }

    /// Sets the ambient [`Color`].
    ///
    /// Only the ambient color changes. Directional lights already published
    /// by [`Self::spawn`] or [`Self::replace_scene`] stay. When the world
    /// has no lighting yet, this publishes a rig whose light list is empty
    /// — not the key and fill from [`RenderLights::default`]. Those two
    /// arrive only from [`StudioLights`]. [`Self::replace_scene`] replaces
    /// the whole rig, including this ambient.
    ///
    /// The resource stores `color` as given. The GPU upload reads linear
    /// RGB and drops alpha.
    pub fn set_ambient(&mut self, color: Color) {
        self.ensure_render_lights().ambient = color;
    }

    /// Sets the image-based light weight on the lighting resource.
    ///
    /// Does not upload an environment cube. Until this is called the
    /// renderer keeps the automatic weight: `0` with no cube and `1`
    /// after [`Renderer3D::set_image_based_light`](ornis_render::Renderer3D::set_image_based_light).
    /// A stored weight is written into `LightingUniform.ibl_weight` on
    /// submit and is not replaced when a cube is bound or cleared.
    // qual:api — public entry; in-tree callers are tests until a sample uses it.
    pub fn set_environment_light(&mut self, weight: EnvironmentWeight) {
        self.ensure_render_lights().environment_weight = Some(weight);
    }

    /// Records the directory of the scene file this world was loaded from.
    ///
    /// Relative HDRI paths resolve beside that file. `None` clears the
    /// directory, so a text load does not keep the previous file's folder.
    pub fn set_loaded_scene_file(&mut self, path: Option<&std::path::Path>) {
        let dir = path
            .and_then(std::path::Path::parent)
            .map(std::path::Path::to_path_buf);
        self.engine
            .world_mut()
            .resources_mut()
            .insert(ornis_render::SkySceneDir(dir));
    }

    /// Places `value` into the world.
    ///
    /// [`DirectionalLight`] is appended as that one light. A world with no
    /// lighting yet does not also receive the studio key and fill.
    /// [`StudioLights`] appends that pair and leaves ambient unchanged.
    /// [`OrbitCamera`] replaces the client-side view and registers its
    /// input system once. Neither call returns a success flag: a light
    /// the renderer cannot upload is reported by that rig, and the camera
    /// install does not fail. A [`ModelSpawn`] returns the character root,
    /// or [`SpawnModelError`] when the handle is not loaded or the parent
    /// is dead — those paths create no entities.
    pub fn spawn<S: Spawn>(&mut self, value: S) -> S::Output {
        value.spawn_into(self)
    }

    /// Borrows `entity` for component edits, including [`Animator`](ornis_animation::Animator)
    /// playback via [`AnimatorAccess`](ornis_animation::AnimatorAccess).
    pub fn entity_mut(&mut self, entity: Entity) -> EntityMut<'_> {
        let store = self.store();
        EntityMut { store, entity }
    }

    /// Creates the entity holding `mask` and answers its [`MaskId`]
    /// handle — the [`SkelLayer`](ornis_animation::SkelLayer)s of a
    /// stack point at it (§8.6):
    /// [`create_skel_mask`](crate::anim_wiring::create_skel_mask).
    pub fn create_skel_mask(&mut self, mask: JointMask) -> MaskId {
        crate::anim_wiring::create_skel_mask(self.store(), mask)
    }

    /// The engine's component store — the invariant accessor both
    /// [`entity_mut`](Self::entity_mut) and mask authoring go through (a
    /// [`GameWorld`] always carries one).
    fn store(&mut self) -> &mut SmartStore {
        self.engine
            .world_mut()
            .store_mut()
            .expect("engine always carries a store")
    }

    /// Reads the frame payload directly from the component lanes.
    ///
    /// Equivalent to calling [`extract_render_data`] on this world's
    /// store; provided for callers that own the [`GameWorld`].
    pub fn frame_upload(&self) -> FrameUpload {
        match self.engine.world().store() {
            Some(store) => extract_render_data(store),
            None => FrameUpload::default(),
        }
    }
}

impl<Role: SceneRole> GameWorld<Role> {
    /// Parents `child` under `parent`, updating [`ChildOf`](ornis_core::ChildOf)
    /// and the parent's [`Children`](ornis_core::Children) together.
    ///
    /// This is the world entry point for parenting. [`SmartStore`]
    /// has no insert hook, so a raw `insert(ChildOf)` leaves the cache stale
    /// until [`reconcile_children`](ornis_core::reconcile_children).
    ///
    /// # Errors
    ///
    /// [`HierarchyError`](ornis_core::HierarchyError) when either entity is
    /// dead, they are the same entity, or the link would cycle.
    pub fn set_parent(
        &mut self,
        child: Entity,
        parent: Entity,
    ) -> Result<(), ornis_core::HierarchyError> {
        let store = self
            .engine
            .world_mut()
            .store_mut()
            .expect("engine always carries a store");
        ornis_core::set_parent(store, child, parent)
    }

    /// Detaches `child` from its parent and drops the matching cache entry.
    pub fn clear_parent(&mut self, child: Entity) {
        let Some(store) = self.engine.world_mut().store_mut() else {
            return;
        };
        ornis_core::clear_parent(store, child);
    }

    /// Destroys the current screen's world content and bumps [`Self::version`].
    ///
    /// **Removed:**
    /// - Authored scene entities ([`Self::entities`]) and environment entities
    ///   ([`Self::environment_entities`]).
    /// - Synthetic roots returned by [`Self::spawn_scene`].
    /// - Every live entity carrying [`Transform`](ornis_core::Transform),
    ///   [`GlobalTransform`](ornis_core::GlobalTransform),
    ///   [`Name`](ornis_core::Name), [`Children`](ornis_core::Children), or
    ///   [`ChildOf`](ornis_core::ChildOf), together with all descendants.
    ///   Note that this heuristic removes placed entities even if they were
    ///   spawned outside a screen before the first transition.
    /// - The [`ornis_render::RenderLights`] resource.
    ///
    /// **Preserved:**
    /// - Pure data/marker entities that carry none of the components above.
    /// - All other world resources (cross-level state stored via
    ///   [`Self::save_state`] / [`crate::screen::ScreenContext::set_state`],
    ///   `InputState`, `Time`, camera resource, etc.).
    ///
    /// Called automatically when switching between [`crate::screen::GameScreen`]s.
    pub fn clear_scene(&mut self) {
        let previous = std::mem::take(&mut self.entities);
        let previous_environment = std::mem::take(&mut self.environment_entities);
        let previous_roots = std::mem::take(&mut self.spawned_scene_roots);
        // Models (`spawn(ModelSpawn)`) and scenes spawned with `spawn_scene`
        // are not listed in `entities`, so also collect synthetic roots and
        // every entity in the spatial/name/hierarchy lanes.
        let mut doomed: Vec<Entity> = previous
            .iter()
            .copied()
            .chain(previous_environment)
            .chain(previous_roots)
            .collect();
        if let Some(store) = self.engine.world().store() {
            if let Some(lane) = store.read_lane::<ornis_core::Transform>() {
                doomed.extend(lane.entities.iter().copied());
            }
            if let Some(lane) = store.read_lane::<ornis_core::GlobalTransform>() {
                doomed.extend(lane.entities.iter().copied());
            }
            if let Some(lane) = store.read_lane::<ornis_core::Name>() {
                doomed.extend(lane.entities.iter().copied());
            }
            if let Some(lane) = store.read_lane::<ornis_core::Children>() {
                doomed.extend(lane.entities.iter().copied());
            }
            if let Some(lane) = store.read_lane::<ornis_core::ChildOf>() {
                doomed.extend(lane.entities.iter().copied());
            }
        }
        doomed.retain(|entity| {
            self.engine
                .world()
                .store()
                .is_some_and(|store| store.is_alive(*entity))
        });
        doomed.sort_unstable();
        doomed.dedup();
        let had_entities = !doomed.is_empty();
        if let Some(store) = self.engine.world_mut().store_mut() {
            for entity in doomed {
                if store.is_alive(entity) {
                    ornis_core::despawn_recursive(store, entity);
                }
            }
        }
        let _ = self
            .engine
            .world_mut()
            .resources_mut()
            .remove::<RenderLights>();
        if had_entities {
            self.version.bump();
        }
    }

    /// Releases one reference per asset id in [`Self::assets_mut`], unloading
    /// only those whose reference count reaches zero. Returns how many assets
    /// were actually freed (shared/global assets stay loaded).
    pub fn unload_assets(&mut self, ids: &[ornis_assets::AssetId]) -> usize {
        ids.iter().filter(|&&id| self.assets.release_id(id)).count()
    }

    /// Sets the fullscreen transition fade applied at the end of the frame.
    ///
    /// [`ornis_render::ScreenFade::OFF`] skips the final fade pass completely so
    /// the rendered frame stays bit-identical.
    pub fn set_screen_fade(&mut self, fade: ornis_render::ScreenFade) {
        let _ = self.engine.world_mut().insert(fade);
    }

    /// Current fullscreen transition fade (defaults to
    /// [`ornis_render::ScreenFade::OFF`]).
    #[must_use]
    // qual:api — public screen-switching API; in-tree callers are tests or examples.
    pub fn screen_fade(&self) -> ornis_render::ScreenFade {
        self.engine
            .world()
            .resources()
            .get::<ornis_render::ScreenFade>()
            .copied()
            .unwrap_or(ornis_render::ScreenFade::OFF)
    }

    /// Destroys `entity` and its descendants, and drops them from the scene
    /// list and from the parent's [`Children`](ornis_core::Children) cache.
    pub fn despawn_recursive(&mut self, entity: Entity) {
        {
            let Some(store) = self.engine.world_mut().store_mut() else {
                return;
            };
            ornis_core::despawn_recursive(store, entity);
        }
        let Some(store) = self.engine.world().store() else {
            return;
        };
        let live: Vec<Entity> = self
            .entities
            .iter()
            .copied()
            .filter(|entity| store.is_alive(*entity))
            .collect();
        let live_environment: Vec<Entity> = self
            .environment_entities
            .iter()
            .copied()
            .filter(|entity| store.is_alive(*entity))
            .collect();
        let changed = live.len() != self.entities.len()
            || live_environment.len() != self.environment_entities.len();
        self.entities = live.into();
        self.environment_entities = live_environment;
        if changed {
            self.version.bump();
        }
    }

    /// Single write of the light rig. [`Self::new`] does not publish one,
    /// so a world that never calls [`Self::replace_scene`], [`Self::set_ambient`]
    /// or [`Self::spawn`] stays without lights until the platform's fallback.
    fn publish_render_lights(&mut self, lights: RenderLights) {
        let _ = self.engine.world_mut().insert(lights);
    }

    /// Returns the lighting resource, publishing an empty directional list
    /// when the world has none.
    ///
    /// Ambient starts at [`Color::BLACK`] until [`Self::set_ambient`]. The
    /// IBL multipliers stay the [`RenderLights::default`] no-op `Lux(1.0)`.
    /// The key and fill are not copied in; [`StudioLights`] is the explicit
    /// way to add that pair.
    fn ensure_render_lights(&mut self) -> &mut RenderLights {
        if self
            .engine
            .world()
            .resources()
            .get::<RenderLights>()
            .is_none()
        {
            // Keep the IBL multipliers from `Default`. Directional lights stay
            // empty: the studio key and fill are `StudioLights`, not a side
            // effect of publishing ambient.
            self.publish_render_lights(RenderLights {
                ambient: Color::BLACK,
                lights: Vec::new(),
                ..RenderLights::default()
            });
        }
        self.engine
            .world_mut()
            .resources_mut()
            .get_mut::<RenderLights>()
            .expect("RenderLights was just published")
    }
}

fn insert_scene_entities(
    engine: &mut Engine,
    scene: &Scene,
) -> Result<Vec<Entity>, ornis_assets::SceneLoadError> {
    let Some(store) = engine.world_mut().store_mut() else {
        return Err(ornis_assets::SceneLoadError::new(
            "world has no component store",
        ));
    };
    insert_scene_entities_in(store, scene)
}

/// Inserts a scene into `store`: render lanes, every registry component,
/// parent links (after all entities exist) and solver bodies for entities
/// with an explicit `Collider`/`Body` at the propagated world pose.
///
/// This is the runtime counterpart of the editor's scene loader, so the
/// native showcase and the WASM replica read the same scene files as the
/// editor. It validates exactly like the editor (ids, hierarchy, registry
/// names, runtime-only components, payload schema) *before* creating any
/// entity, so a rejected file leaves the world untouched — a
/// `ParticleEffectRef` is resolved the same way (see
/// [`resolve_particle_effect_refs`]), so an unresolvable effect fails the
/// load instead of spawning a silent no-op reference.
///
/// # Errors
///
/// [`SceneLoadError`](ornis_assets::SceneLoadError) for an invalid scene.
fn insert_scene_entities_in(
    store: &mut SmartStore,
    scene: &Scene,
) -> Result<Vec<Entity>, ornis_assets::SceneLoadError> {
    let (ids, mut prepared) = crate::components::prepare_scene_components(
        scene,
        crate::components::ReferencePolicy::Reject,
    )?;
    resolve_particle_effect_refs(scene, &ids, &mut prepared)?;
    let handles = create_scene_entities(store, scene, &ids, prepared)?;
    ornis_core::hierarchy::propagate_transforms(store);
    build_authored_bodies(store, &handles);
    Ok(handles)
}

/// Resolves every `ParticleEffectRef` of `scene` into a parsed
/// [`ParticleEffect`] payload appended to the same entity's components,
/// before anything is created: a broken reference fails the whole load with
/// the world untouched, like every other scene error.
///
/// The runtime counterpart of the editor session's reference expansion: the
/// same workspace sandbox and the same parser
/// ([`load_particle_effect`](crate::components::load_particle_effect)), so
/// an effect file means the same thing on every load path. Workspace
/// defaults anchor the sandbox, matching the editor's production roots.
/// `wasm32` has no filesystem: a hand-built replica scene with a bare
/// reference reports the read error instead of drawing a stale effect.
fn resolve_particle_effect_refs(
    scene: &Scene,
    ids: &[String],
    prepared: &mut [crate::components::ParsedComponents],
) -> Result<(), ornis_assets::SceneLoadError> {
    if !scene
        .entities
        .iter()
        .any(|desc| desc.components.contains_key(ParticleEffectRef::NAME))
    {
        return Ok(());
    }
    let roots = SceneRoots::workspace_defaults();
    let mut cache = std::collections::HashMap::<String, ParticleEffect>::new();
    for ((desc, id), parsed) in scene.entities.iter().zip(ids).zip(prepared.iter_mut()) {
        let Some(reference) = crate::components::component_from_json::<ParticleEffectRef>(
            &desc.components,
            ParticleEffectRef::NAME,
        ) else {
            continue;
        };
        let effect = match cache.get(&reference.path) {
            Some(effect) => effect.clone(),
            None => {
                let (effect, _source) =
                    crate::components::load_particle_effect(&roots, &reference.path).map_err(
                        |error| {
                            ornis_assets::SceneLoadError::new(format!("entity '{id}': {error}"))
                        },
                    )?;
                cache.insert(reference.path.clone(), effect.clone());
                effect
            }
        };
        let payload = crate::components::parse_effect_payload(effect)?;
        parsed.push((ParticleEffect::NAME.to_owned(), payload));
    }
    Ok(())
}

/// Creates the entities, inserts their components and links parents, with a
/// rollback guard: a late error destroys everything created so far.
fn create_scene_entities(
    store: &mut SmartStore,
    scene: &Scene,
    ids: &[String],
    prepared: Vec<crate::components::ParsedComponents>,
) -> Result<Vec<Entity>, ornis_assets::SceneLoadError> {
    let mut handles = Vec::with_capacity(scene.entities.len());
    let legacy = scene.format == ornis_assets::SCENE_FORMAT_LEGACY;
    let applied = {
        let apply = || -> Result<(), ornis_assets::SceneLoadError> {
            for ((desc, id), parsed) in scene.entities.iter().zip(ids).zip(prepared) {
                let handle = store.create_entity();
                handles.push(handle);
                store.insert(handle, ornis_core::SceneEntityId(id.clone()));
                insert_entity_lanes(store, handle, desc, legacy);
                crate::components::insert_parsed_components(store, handle, parsed)?;
            }
            link_scene_parents(store, scene, ids, &handles)
        };
        apply()
    };
    if let Err(error) = applied {
        destroy_all(store, &handles);
        handles.clear();
        return Err(error);
    }
    Ok(handles)
}

/// Inserts the render lanes of one scene entity.
///
/// Environment entities (ADR 0002) carry only `Light`/`Camera`/`Ambient`:
/// they get a pose (harmless, the extraction order is mesh-driven) but no
/// default mesh/material, even in a legacy scene where the render view is
/// otherwise written unconditionally.
fn insert_entity_lanes(store: &mut SmartStore, handle: Entity, desc: &EntityDesc, legacy: bool) {
    crate::insert_flat_pose(store, handle, &desc.transform);
    if !desc.is_environment_entity() {
        crate::components::insert_render_view(store, handle, desc, legacy);
    }
}

/// Destroys every still-alive entity of `created` (rollback of a failed
/// scene insert).
fn destroy_all(store: &SmartStore, created: &[Entity]) {
    for entity in created {
        if store.is_alive(*entity) {
            store.destroy_entity(*entity);
        }
    }
}

/// Applies `parent` links after every entity exists.
fn link_scene_parents(
    store: &mut SmartStore,
    scene: &Scene,
    ids: &[String],
    handles: &[Entity],
) -> Result<(), ornis_assets::SceneLoadError> {
    let by_id: HashMap<&str, Entity> = ids
        .iter()
        .map(String::as_str)
        .zip(handles.iter().copied())
        .collect();
    for (desc, entity) in scene.entities.iter().zip(handles) {
        let Some(parent_id) = desc.parent_id() else {
            continue;
        };
        let Some(&parent) = by_id.get(parent_id) else {
            return Err(ornis_assets::SceneLoadError::new(format!(
                "entity '{}': dangling parent '{parent_id}'",
                desc.id.as_deref().unwrap_or(&desc.name)
            )));
        };
        ornis_core::set_parent(store, *entity, parent).map_err(|error| {
            ornis_assets::SceneLoadError::new(format!(
                "entity '{}': {error}",
                desc.id.as_deref().unwrap_or(&desc.name)
            ))
        })?;
    }
    Ok(())
}

/// Explicit authoring means the runtime should honor it; auto recipes stay
/// with the layer that owns physics (the showcase builds its own bodies).
fn build_authored_bodies(store: &mut SmartStore, handles: &[Entity]) {
    for handle in handles {
        let authored = store
            .read_lane::<ornis_assets::collider::ColliderDesc>()
            .is_some_and(|lane| lane.contains(*handle))
            || store
                .read_lane::<ornis_assets::scene::BodyDesc>()
                .is_some_and(|lane| lane.contains(*handle));
        if authored {
            crate::components::build_scene_body(store, *handle);
        }
    }
}

/// Value [`GameWorld::spawn`] can place into the world.
///
/// Infallible values use `Output = ()`. A fallible spawn uses
/// `Output = Result<_, _>` rather than a `bool` or a count.
/// [`ModelSpawn`] returns [`Result<Entity, SpawnModelError>`]: an unknown
/// handle or a dead parent creates nothing. [`GameWorld::load`] (or
/// [`GameWorld::assets_mut`]) returns the handle and ends the borrow before
/// `spawn`, so the two calls do not overlap.
/// The implementor copies asset data out of [`GameWorld::assets`] before
/// [`GameWorld::engine_mut`], because both methods borrow the whole world.
pub trait Spawn {
    /// What a spawn hands back.
    type Output;

    /// Inserts `self` into `world`.
    fn spawn_into<Role: SceneRole>(self, world: &mut GameWorld<Role>) -> Self::Output;
}

impl Spawn for DirectionalLight {
    type Output = ();

    fn spawn_into<Role: SceneRole>(self, world: &mut GameWorld<Role>) -> Self::Output {
        let desc = self.to_light_desc();
        world.ensure_render_lights().lights.push(desc);
    }
}

impl Spawn for StudioLights {
    type Output = ();

    fn spawn_into<Role: SceneRole>(self, world: &mut GameWorld<Role>) -> Self::Output {
        let rig = world.ensure_render_lights();
        for light in self.lights() {
            rig.lights.push(light.to_light_desc());
        }
    }
}

impl Spawn for OrbitCamera {
    type Output = ();

    fn spawn_into<Role: SceneRole>(self, world: &mut GameWorld<Role>) -> Self::Output {
        install_orbit_camera(world.engine_mut(), self);
    }
}

impl Spawn for ModelSpawn {
    type Output = Result<Entity, SpawnModelError>;

    fn spawn_into<Role: SceneRole>(self, world: &mut GameWorld<Role>) -> Self::Output {
        let Some(model) = world.assets().get(&self.model).cloned() else {
            return Err(SpawnModelError::UnknownHandle {
                index: self.model.id().index(),
            });
        };
        if let Some(parent) = self.parent {
            let alive = world
                .engine()
                .world()
                .store()
                .is_some_and(|store| store.is_alive(parent));
            if !alive {
                return Err(SpawnModelError::InvalidParent { parent });
            }
        }
        Ok(spawn_model_hierarchy(world, &model, self))
    }
}

/// Why [`GameWorld::spawn`] of a [`ModelSpawn`] failed.
///
/// The world is unchanged: no entities are created. A failed
/// [`GameWorld::load`] never produces a handle, so spawn only sees a handle
/// that is absent from this world's asset server. A dead `parent` is
/// rejected the same way, before the hierarchy is built.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum SpawnModelError {
    /// The handle is not present on this world's asset server (never loaded
    /// here, already unloaded, or the dangling [`Default`] handle).
    #[error("model handle {index} is not loaded")]
    UnknownHandle {
        /// Raw [`AssetId::index`](ornis_assets::AssetId::index).
        index: u64,
    },
    /// `parent` is not a live entity.
    #[error("model parent {parent:?} is not alive")]
    InvalidParent {
        /// The entity [`ModelSpawn::parent`] named.
        parent: Entity,
    },
}

/// Placement of one [`Model`](ornis_assets::Model) in the world.
///
/// [`GameWorld::spawn`] builds the node hierarchy under a synthetic root.
/// `position`, `rotation`, and `scale` become that root's local
/// [`Transform`](ornis_core::Transform). `parent`, when set, is applied with
/// [`set_parent`](ornis_core::set_parent). The live node map is a separate
/// [`ModelInstance`] component on the root.
///
/// [`Default`] is the origin, identity rotation, unit scale, no parent,
/// no surface override, and a dangling model handle. Spawning it returns
/// [`SpawnModelError::UnknownHandle`] and creates no entities.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModelSpawn {
    /// Asset to instantiate. Required; the default handle is not loaded.
    pub model: ornis_assets::Handle<ornis_assets::Model>,
    /// Root translation, in meters. Default is the origin.
    pub position: Position,
    /// Root orientation. Default is the identity.
    pub rotation: UnitQuat,
    /// Root scale per axis. Default is `(1, 1, 1)`, not zero.
    pub scale: glam::Vec3,
    /// Parent of the synthetic root. Default is none.
    pub parent: Option<Entity>,
    /// Surface stamped on every primitive. `None` keeps the glTF material.
    pub material: Option<Surface>,
}

impl ModelSpawn {
    /// Places `model` at the origin with identity rotation and unit scale.
    pub fn new(model: ornis_assets::Handle<ornis_assets::Model>) -> Self {
        Self {
            model,
            ..Self::default()
        }
    }

    fn root_transform(self) -> ornis_core::Transform {
        ornis_core::Transform {
            translation: self.position.get(),
            rotation: self.rotation,
            scale: self.scale,
        }
    }
}

impl Default for ModelSpawn {
    /// Origin, identity rotation, unit scale, no parent, no surface override,
    /// dangling model handle.
    fn default() -> Self {
        Self {
            model: ornis_assets::Handle::dangling(),
            position: Position::default(),
            rotation: UnitQuat::IDENTITY,
            scale: glam::Vec3::ONE,
            parent: None,
            material: None,
        }
    }
}

/// Live instance of one [`Model`](ornis_assets::Model).
///
/// `nodes[i]` is the entity spawned for [`NodeIdx`](ornis_assets::NodeIdx)`(i)`.
/// The component sits on the synthetic root [`GameWorld::spawn`] returns.
/// Object-animation tracks and skin lookups resolve a node through this
/// vec; joint clips still sample the skin-order joint index.
#[derive(Debug, Clone)]
pub struct ModelInstance {
    /// Handle the instance was spawned from.
    pub model: ornis_assets::Handle<ornis_assets::Model>,
    /// One entity per model node, in [`Model::nodes`](ornis_assets::Model::nodes) order.
    pub nodes: Vec<Entity>,
}

fn spawn_model_hierarchy<Role: SceneRole>(
    world: &mut GameWorld<Role>,
    model: &ornis_assets::Model,
    spawn: ModelSpawn,
) -> Entity {
    let (root, skeletal, object) = {
        let store = world
            .engine_mut()
            .world_mut()
            .store_mut()
            .expect("engine always carries a store");
        let root = insert_model_root(store, model, spawn.root_transform());
        if let Some(parent) = spawn.parent {
            ornis_core::set_parent(store, root, parent)
                .expect("parent was alive before the model was spawned");
        }
        let nodes = insert_model_nodes(store, root, model);
        let primitives = insert_model_primitives(store, &nodes, model, spawn.material);
        store.insert(
            root,
            ModelInstance {
                model: spawn.model,
                nodes: nodes.clone(),
            },
        );
        let spawn = crate::anim_wiring::GltfSpawn {
            entities: primitives,
            node_to_entity: nodes
                .iter()
                .enumerate()
                .map(|(index, entity)| (ornis_assets::NodeIdx(index as u32), *entity))
                .collect(),
            scene_root: Some(root),
        };
        let wiring = crate::anim_wiring::wire_loaded_animation(store, model, &spawn);
        for entity in wiring
            .roots
            .iter()
            .chain(wiring.skel_playlists.iter())
            .chain(wiring.anim_playlists.iter())
        {
            ornis_core::set_parent(store, *entity, root)
                .expect("animation entity stays in the model subtree");
        }
        let skeletal = !wiring.roots.is_empty() || !wiring.skel_playlists.is_empty();
        let object = !wiring.anim_playlists.is_empty();
        (root, skeletal, object)
    };
    if skeletal {
        crate::install_skeletal_animation(world.engine_mut());
    }
    if object {
        crate::install_object_animation(world.engine_mut());
    }
    root
}

fn insert_model_root(
    store: &mut ornis_core::SmartStore,
    model: &ornis_assets::Model,
    local: ornis_core::Transform,
) -> Entity {
    let root = store.create_entity();
    store.insert(root, local);
    store.insert(root, ornis_core::GlobalTransform::from_local(local));
    store.insert(root, ornis_core::Name(model.name.clone()));
    root
}

fn insert_model_nodes(
    store: &mut ornis_core::SmartStore,
    root: Entity,
    model: &ornis_assets::Model,
) -> Vec<Entity> {
    let mut nodes = Vec::with_capacity(model.nodes.len());
    for node in &model.nodes {
        let entity = store.create_entity();
        store.insert(entity, node.local);
        store.insert(entity, ornis_core::GlobalTransform::from_local(node.local));
        if let Some(name) = &node.name {
            store.insert(entity, ornis_core::Name(name.clone()));
        }
        let parent = node
            .parent
            .map(|index| nodes[index.index()])
            .unwrap_or(root);
        ornis_core::set_parent(store, entity, parent).expect("model node parent");
        nodes.push(entity);
    }
    nodes
}

fn insert_model_primitives(
    store: &mut ornis_core::SmartStore,
    nodes: &[Entity],
    model: &ornis_assets::Model,
    surface: Option<Surface>,
) -> Vec<Entity> {
    let flat = ornis_assets::scene_from_model(model);
    let mut primitives = Vec::with_capacity(model.primitives.len());
    for (primitive, desc) in model.primitives.iter().zip(flat.entities.iter()) {
        let entity = store.create_entity();
        store.insert(entity, ornis_core::Transform::IDENTITY);
        store.insert(entity, ornis_core::GlobalTransform::IDENTITY);
        store.insert(entity, desc.mesh.clone());
        store.insert(entity, desc.material.clone());
        if let Some(attributes) = &desc.mesh_attributes {
            store.insert(entity, attributes.clone());
        }
        if let Some(images) = &desc.material_images {
            store.insert(entity, images.clone());
        }
        if let Some(surface) = surface {
            store.insert(entity, surface);
        }
        let parent = nodes[primitive.node.index()];
        ornis_core::set_parent(store, entity, parent).expect("primitive parent");
        primitives.push(entity);
    }
    primitives
}

/// Mutable access to one entity inside a [`GameWorld`].
///
/// [`AnimatorAccess`](ornis_animation::AnimatorAccess) resolves
/// `world.entity_mut(hero).animator()?.play("Walk_Loop")?` against the
/// character root [`GameWorld::spawn`] of a [`ModelSpawn`] returned.
pub struct EntityMut<'a> {
    store: &'a mut ornis_core::SmartStore,
    entity: Entity,
}

impl EntityMut<'_> {
    /// Parents this entity under `parent` and updates both hierarchy caches.
    ///
    /// Same contract as [`GameWorld::set_parent`]: the link goes through
    /// [`set_parent`](ornis_core::set_parent), not a raw [`ChildOf`](ornis_core::ChildOf)
    /// insert.
    ///
    /// # Errors
    ///
    /// [`HierarchyError`](ornis_core::HierarchyError) when either entity is
    /// dead, they are the same entity, or the link would cycle.
    pub fn set_parent(&mut self, parent: Entity) -> Result<(), ornis_core::HierarchyError> {
        ornis_core::set_parent(self.store, self.entity, parent)
    }

    /// Detaches this entity from its parent and drops the matching cache entry.
    pub fn clear_parent(&mut self) {
        ornis_core::clear_parent(self.store, self.entity);
    }

    /// The [`Skeleton`] joint named exactly `name`, when this entity
    /// carries a skeleton (design §8.8 setup: hosts resolve rig joints
    /// by their glTF names). `None` for no skeleton or no match.
    pub fn joint_named(&self, name: &str) -> Option<JointId> {
        self.store
            .read_lane::<Skeleton>()?
            .get(self.entity)?
            .joint_named(name)
    }

    /// Installs world-space IK goals on this entity's skeleton (design
    /// §8.8, [`set_control_rig`](crate::anim_wiring::set_control_rig)):
    /// `rig`'s targets are world points, mapped through the world matrix
    /// of the skeleton's frame. Same set semantics as
    /// [`set_skel_ik`](crate::anim_wiring::set_skel_ik); model-space
    /// goals go stale as the root moves — call again from your update
    /// loop.
    ///
    /// Returns whether anything is written (see the facade for the
    /// refusal cases).
    pub fn set_control_rig(&mut self, rig: ControlRig) -> bool {
        crate::anim_wiring::set_control_rig(&mut *self.store, self.entity, rig)
    }

    /// Selects the IK execution mode of this skeleton root (issue #381,
    /// [`set_skel_ik_mode`](crate::anim_wiring::set_skel_ik_mode)): CPU
    /// (the reference, default) or a GPU request the render admission may
    /// still reject. Returns whether the root carries a [`Skeleton`].
    pub fn set_ik_mode(&mut self, mode: ornis_animation::IkMode) -> bool {
        crate::anim_wiring::set_skel_ik_mode(&mut *self.store, self.entity, mode)
    }

    /// The [`Skeleton`] of this entity (an `Arc` clone — cheap), when it
    /// carries one (§8.8 setup: joint lookups, mask authoring).
    pub fn skeleton(&self) -> Option<Skeleton> {
        self.store
            .read_lane::<Skeleton>()?
            .get(self.entity)
            .cloned()
    }

    /// Installs the overlay [`SkelLayerStack`] on this skeleton root
    /// (set semantics — replaces; an empty stack clears):
    /// [`set_skel_layers`](crate::anim_wiring::set_skel_layers).
    pub fn set_skel_layers(&mut self, stack: SkelLayerStack) -> bool {
        crate::anim_wiring::set_skel_layers(&mut *self.store, self.entity, stack)
    }

    /// Installs [`SyncMark`]s on this clip playlist — the transition
    /// alignment grid (`set_clip_sync_marks`).
    pub fn set_clip_sync_marks(&mut self, marks: Vec<SyncMark>) -> bool {
        crate::anim_wiring::set_clip_sync_marks(&mut *self.store, ClipId(self.entity), marks)
    }

    /// Installs [`AnimEvent`]s on this clip playlist — the authored
    /// events cursors emit (`set_clip_events`).
    pub fn set_clip_events(&mut self, events: Vec<AnimEvent>) -> bool {
        crate::anim_wiring::set_clip_events(&mut *self.store, ClipId(self.entity), events)
    }

    /// Installs the §8.3 retarget map on this skeleton root (the target):
    /// `joints` names one target [`JointId`] per `source` joint — `None`
    /// holds that joint at rest. Set semantics; one bad entry rejects the
    /// whole map (`set_retarget_map`).
    pub fn set_retarget_map(&mut self, source: Entity, joints: Vec<Option<JointId>>) -> bool {
        crate::anim_wiring::set_retarget_map(&mut *self.store, self.entity, source, joints)
    }

    /// Installs the §8.5 [`SkelTree`] on this skeleton root — set
    /// semantics; a tree-driven root ignores its
    /// [`SkelPlayer`](ornis_animation::SkelPlayer) until
    /// [`clear_skel_tree`](Self::clear_skel_tree) (`set_skel_tree`).
    pub fn set_skel_tree(&mut self, tree: SkelTree) -> bool {
        crate::anim_wiring::set_skel_tree(&mut *self.store, self.entity, tree)
    }

    /// Sets tree parameter `name` to `value` (`set_tree_param`): `false`
    /// for an unknown name or a non-finite value.
    pub fn set_tree_param(&mut self, name: &str, value: f32) -> bool {
        crate::anim_wiring::set_tree_param(&mut *self.store, self.entity, name, value)
    }

    /// Removes the [`SkelTree`] from this root — the way back to
    /// single-player playback (`clear_skel_tree`).
    pub fn clear_skel_tree(&mut self) -> bool {
        crate::anim_wiring::clear_skel_tree(&mut *self.store, self.entity)
    }
}

impl ornis_animation::AnimatorAccess for EntityMut<'_> {
    fn anim_store_mut(&mut self) -> &mut ornis_core::SmartStore {
        self.store
    }

    fn anim_entity(&self) -> Entity {
        self.entity
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;
    use ornis_assets::scene::{
        CameraDesc, LightDesc, MaterialDesc, MeshDesc, ShadowCast, TransformDesc,
    };
    use ornis_core::units::{Clamped01, PositiveF32};
    use ornis_core::{Color, Degrees, Lux, Stage as CoreStage, Time, UnitVec3};
    use ornis_physics::RigidBody;
    use ornis_render::{DirectionalLight, OrbitCamera, StudioLights, read_orbit_camera};

    /// Minimal probe system for staged-plan lookups.
    struct StageProbe(&'static str);

    impl ornis_core::System for StageProbe {
        fn name(&self) -> &'static str {
            self.0
        }
        fn access(&self) -> ornis_core::SystemAccess {
            ornis_core::SystemAccess::new()
        }
        fn run(&self, _: &ornis_core::Resources) {}
    }

    fn two_sphere_scene() -> Scene {
        let entity = |name: &str, x: f32| EntityDesc {
            name: name.into(),
            transform: TransformDesc::from_translation(glam::Vec3::new(x, 0.0, 0.0)),
            mesh: MeshDesc::Sphere {
                radius: PositiveF32::expect_valid(1.0),
                segments: 16,
                rings: 8,
            },
            material: MaterialDesc::Dielectric {
                base_color: [0.8, 0.2, 0.2],
                roughness: Clamped01::new(0.5),
                emission: [0.0, 0.0, 0.0],
                metallic: ornis_core::Metallic::new(0.0),
            },
            mesh_attributes: None,
            material_images: None,
            ..EntityDesc::default()
        };
        Scene {
            name: "runtime-test".into(),
            entities: vec![entity("a", -1.0), entity("b", 1.0)],
            lights: Vec::new(),
            camera: CameraDesc::default(),
            ambient: [0.1, 0.1, 0.1],
            ..Scene::default()
        }
    }

    fn scene() -> Scene {
        Scene {
            name: "test".into(),
            entities: vec![EntityDesc {
                name: "sphere".into(),
                transform: TransformDesc::from_translation(glam::Vec3::new(1.0, 2.0, 3.0)),
                mesh: MeshDesc::Sphere {
                    radius: PositiveF32::expect_valid(2.0),
                    segments: 48,
                    rings: 32,
                },
                material: MaterialDesc::Metal {
                    base_color: [0.9, 0.8, 0.2],
                    roughness: Clamped01::new(0.2),
                    emission: [0.0, 0.0, 0.0],
                    metallic: ornis_core::Metallic::new(1.0),
                },
                mesh_attributes: None,
                material_images: None,
                ..EntityDesc::default()
            }],
            lights: Vec::new(),
            camera: CameraDesc::default(),
            ambient: [0.1, 0.1, 0.1],
            ..Scene::default()
        }
    }

    #[test]
    fn frame_runs_shared_host_and_extracts_scene() {
        let scene = two_sphere_scene();
        let mut world = GameWorld::from_scene(&scene);
        assert_eq!(world.entity_count(), 2);
        assert_eq!(world.entities().len(), 2);

        let upload = world.frame(1.0 / 60.0);
        assert_eq!(upload.instances.len(), 2);
        // Identical materials dedup to one table entry (render extraction canon).
        assert_eq!(upload.materials.len(), 1);
        assert_eq!(upload.instances[0].material_index.as_u32(), 0);
        assert_eq!(upload.instances[1].material_index.as_u32(), 0);
        let time = world
            .engine()
            .world()
            .resources()
            .get::<Time>()
            .expect("engine publishes Time");
        assert_eq!(time.frame(), 1);
    }

    #[test]
    fn empty_frame_advances_clock_without_content() {
        let mut world = GameWorld::new();
        let upload = world.frame(1.0 / 60.0);
        assert!(upload.instances.is_empty());
        assert!(upload.materials.is_empty());
        let time = world
            .engine()
            .world()
            .resources()
            .get::<Time>()
            .expect("engine publishes Time");
        assert_eq!(time.frame(), 1);
    }

    #[test]
    fn hidden_floor_never_enters_frame_upload() {
        let scene = two_sphere_scene();
        let mut world = GameWorld::from_scene(&scene);
        let floor = {
            let store = world.engine_mut().world_mut().store_mut().expect("store");
            let floor = store.create_entity();
            store.insert(
                floor,
                RigidBody::new_box(Vec3::new(0.0, -2.0, 0.0), Vec3::new(20.0, 1.0, 20.0), 0.0),
            );
            floor
        };
        assert!(
            world
                .engine()
                .world()
                .store()
                .expect("store")
                .is_alive(floor)
        );
        assert_eq!(world.entity_count(), 2);

        let upload = world.frame(1.0 / 60.0);
        assert_eq!(upload.instances.len(), 2);
        assert!(upload.custom_meshes.is_empty());
    }

    fn render_lights(world: &GameWorld) -> RenderLights {
        world
            .engine()
            .world()
            .resources()
            .get::<RenderLights>()
            .expect("RenderLights")
            .clone()
    }

    /// Field equality for lights. [`LightDesc`] has no `PartialEq`.
    fn assert_same_lights(actual: &[LightDesc], expected: &[LightDesc]) {
        assert_eq!(actual.len(), expected.len());
        for (actual, expected) in actual.iter().zip(expected) {
            assert_eq!(format!("{actual:?}"), format!("{expected:?}"));
        }
    }

    #[test]
    fn typed_light_ambient_and_camera_publish_one_rig() {
        let mut world = GameWorld::new();
        let ambient = Color::hex("#1A1A26").expect("hex");
        world.set_ambient(ambient);
        world.spawn(DirectionalLight {
            direction: UnitVec3::new(Vec3::new(-1.0, -1.0, -1.0)).expect("direction"),
            illuminance: Lux(0.6),
            color: Color::WHITE,
            ..Default::default()
        });
        world.spawn(
            OrbitCamera::looking_at(Vec3::new(2.5, 1.8, 3.5), Vec3::Y).with_fov(Degrees(45.0)),
        );

        let rig = render_lights(&world);
        assert_eq!(rig.lights.len(), 1);
        assert_eq!(rig.ambient, ambient);
        let camera = read_orbit_camera(world.engine()).expect("camera");
        assert_eq!(camera.view_parameters().fov.get(), 45.0);

        world.spawn(OrbitCamera::looking_at(
            Vec3::new(1.0, 1.0, 1.0),
            Vec3::ZERO,
        ));
        assert_eq!(
            world
                .engine()
                .schedule()
                .mermaid()
                .matches("orbit_camera_input")
                .count(),
            1
        );
    }

    #[test]
    fn replace_scene_replaces_spawned_lights() {
        let mut world = GameWorld::new();
        world.set_ambient(Color::WHITE);
        world.spawn(DirectionalLight {
            direction: UnitVec3::Y,
            illuminance: Lux(0.6),
            color: Color::WHITE,
            ..Default::default()
        });
        world.replace_scene(&scene());
        let rig = render_lights(&world);
        assert!(rig.lights.is_empty());
        assert_eq!(rig.ambient, Color::linear_rgb(0.1, 0.1, 0.1));
    }

    #[test]
    fn spawn_after_replace_appends_one_light_and_keeps_ambient() {
        let mut world = GameWorld::from_scene(&scene());
        world.spawn(DirectionalLight {
            direction: UnitVec3::Y,
            illuminance: Lux(1.0),
            color: Color::WHITE,
            ..Default::default()
        });
        let rig = render_lights(&world);
        assert_eq!(rig.lights.len(), 1);
        assert_eq!(rig.ambient, Color::linear_rgb(0.1, 0.1, 0.1));
    }

    #[test]
    fn set_ambient_after_from_scene_keeps_scene_lights() {
        let mut lit = scene();
        lit.lights.push(LightDesc::Directional {
            direction: UnitVec3::Y,
            intensity: 1.0,
            color: [1.0, 1.0, 1.0],
            shadow: ShadowCast::Disabled,
        });
        let mut world = GameWorld::from_scene(&lit);
        world.set_ambient(Color::WHITE);
        let rig = render_lights(&world);
        assert_eq!(rig.lights.len(), 1);
        assert_eq!(rig.ambient, Color::WHITE);
    }

    #[test]
    fn set_ambient_does_not_add_directional_lights() {
        let mut world = GameWorld::new();
        assert!(
            world
                .engine()
                .world()
                .resources()
                .get::<RenderLights>()
                .is_none(),
            "a fresh world has no lighting"
        );
        let ambient = Color::linear_rgb(0.2, 0.25, 0.3);
        world.set_ambient(ambient);
        let rig = render_lights(&world);
        let defaults = RenderLights::default();
        assert_eq!(rig.ambient, ambient);
        assert!(rig.lights.is_empty());
        assert_eq!(rig.ambient_intensity, defaults.ambient_intensity);
        assert_eq!(rig.exposure, defaults.exposure);
    }

    #[test]
    fn spawn_directional_light_adds_exactly_one() {
        let mut world = GameWorld::new();
        let light = DirectionalLight {
            direction: UnitVec3::Y,
            illuminance: Lux(1.5),
            color: Color::linear_rgb(0.2, 0.4, 0.8),
            ..Default::default()
        };
        world.spawn(light);
        let rig = render_lights(&world);
        assert_eq!(rig.ambient, Color::BLACK);
        assert_eq!(rig.lights.len(), 1);
        assert_same_lights(&rig.lights, &[light.to_light_desc()]);

        world.set_ambient(Color::WHITE);
        world.spawn(DirectionalLight {
            direction: UnitVec3::new(Vec3::new(-1.0, 1.0, 0.0)).expect("direction"),
            illuminance: Lux(0.4),
            color: Color::WHITE,
            ..Default::default()
        });
        let rig = render_lights(&world);
        assert_eq!(rig.ambient, Color::WHITE);
        assert_eq!(rig.lights.len(), 2);
    }

    #[test]
    fn spawn_studio_lights_appends_key_and_fill_without_changing_ambient() {
        let mut world = GameWorld::new();
        let ambient = Color::linear_rgb(0.2, 0.3, 0.4);
        world.set_ambient(ambient);
        let studio = StudioLights::default();
        world.spawn(studio);
        let rig = render_lights(&world);
        assert_eq!(rig.ambient, ambient);
        assert_same_lights(
            &rig.lights,
            &studio.lights().map(DirectionalLight::to_light_desc),
        );
        assert_eq!(studio.key.shadow, ShadowCast::Enabled);
        assert_eq!(studio.fill.shadow, ShadowCast::Disabled);

        world.spawn(DirectionalLight {
            direction: UnitVec3::Y,
            illuminance: Lux(1.0),
            color: Color::WHITE,
            ..Default::default()
        });
        let rig = render_lights(&world);
        assert_eq!(rig.lights.len(), RenderLights::default().lights.len() + 1);
        assert_eq!(rig.ambient, ambient);
    }

    #[test]
    fn replace_scene_swaps_entities() {
        let mut world = GameWorld::from_scene(&two_sphere_scene());
        let empty = Scene {
            entities: Vec::new(),
            ..two_sphere_scene()
        };
        world.replace_scene(&empty);
        assert_eq!(world.entity_count(), 0);
        assert!(world.frame(0.0).instances.is_empty());
    }

    #[test]
    fn replace_scene_rejects_instances_like_the_editor() {
        let mut world = GameWorld::new();
        let scene = Scene {
            entities: vec![EntityDesc {
                instance: Some(ornis_assets::InstanceDesc {
                    scene: "assets/prefabs/guard.ron".into(),
                    overrides: Default::default(),
                }),
                ..EntityDesc::default()
            }],
            ..Scene::default()
        };
        assert!(
            world.try_replace_scene(&scene).is_err(),
            "the runtime must not spawn a stub for an instance"
        );
        assert!(world.frame(0.0).instances.is_empty(), "nothing spawned");
        // Same for a Model reference: the runtime cannot read model files.
        let model_scene = Scene {
            entities: vec![EntityDesc {
                components: [(
                    "Model".to_owned(),
                    serde_json::json!({"path": "assets/models/hero.gltf"}),
                )]
                .into_iter()
                .collect(),
                ..EntityDesc::default()
            }],
            ..Scene::default()
        };
        assert!(world.try_replace_scene(&model_scene).is_err());
        assert!(world.frame(0.0).instances.is_empty(), "nothing spawned");
    }

    #[test]
    fn spawn_scene_invalid_scene_leaves_no_entities() {
        let dir = std::env::temp_dir().join(format!("ornis-spawn-invalid-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let path = dir.join("invalid.ron");
        std::fs::write(
            &path,
            r#"
            Scene(
                format: 1,
                name: "invalid",
                entities: [
                    (id: "a", components: { "Name": "A", "Nope": 1 }),
                ],
                lights: [],
                ambient: (0.1, 0.1, 0.1),
            )
            "#,
        )
        .expect("write scene");
        let mut world = GameWorld::new();
        let handle: ornis_assets::Handle<Scene> =
            world.assets_mut().load(&path).expect("scene loads");
        assert!(world.spawn_scene(&handle).is_err(), "unknown component");
        assert!(
            world.frame(0.0).instances.is_empty(),
            "a rejected spawn leaves no entity behind"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn replace_scene_applies_parent_links_and_world_poses() {
        let mut scene = two_sphere_scene();
        scene.format = ornis_assets::SCENE_FORMAT_CURRENT;
        scene.entities[0].id = Some("parent".into());
        scene.entities[0].transform = TransformDesc::from_translation(Vec3::new(5.0, 0.0, 0.0));
        scene.entities[1].id = Some("child".into());
        scene.entities[1].parent = Some("parent".into());
        scene.entities[1].transform = TransformDesc::from_translation(Vec3::new(1.0, 0.0, 0.0));
        let mut world = GameWorld::from_scene(&scene);
        world.frame(0.0);
        let child = world.entities()[1];
        let store = world.engine().world().store().expect("store");
        let global = store
            .read_lane::<ornis_core::GlobalTransform>()
            .and_then(|lane| lane.get(child).copied())
            .expect("child global pose");
        assert_eq!(
            global.translation,
            Vec3::new(6.0, 0.0, 0.0),
            "the runtime loader composes the parent chain"
        );
        assert!(
            store
                .read_lane::<ornis_core::ChildOf>()
                .is_some_and(|lane| lane.contains(child)),
            "the parent link reached the runtime world"
        );
    }

    #[test]
    fn version_counts_scene_replacements_only() {
        let mut world = GameWorld::new();
        assert_eq!(world.version(), 0);
        world.frame(1.0 / 60.0);
        assert_eq!(world.version(), 0);
        world.replace_scene(&two_sphere_scene());
        assert_eq!(world.version(), 1);
        world.replace_scene(&two_sphere_scene());
        assert_eq!(world.version(), 2);
        let from_scene = GameWorld::from_scene(&two_sphere_scene());
        assert_eq!(from_scene.version(), 1);
    }

    #[test]
    fn replica_role_shares_layout_with_typed_version_and_secs_frame() {
        use ornis_core::{SceneVersion, Seconds};
        // A bare `GameWorld` stays authoritative; the browser replica is
        // the same layout under the `Replica` role.
        let authoritative = GameWorld::from_scene(&two_sphere_scene());
        let mut replica: ReplicaGameWorld =
            ReplicaGameWorld::from_scene_replica(&two_sphere_scene());
        assert_eq!(authoritative.version(), SceneVersion::new(1));
        assert_eq!(replica.version(), 1);
        assert_eq!(replica.scene_entities().len(), 2);
        assert_eq!(replica.entities(), authoritative.entities());
        let upload = replica.frame_secs(Seconds::new(1.0 / 60.0));
        assert_eq!(upload.instances.len(), 2);
        // Frame execution alone never bumps the scene version.
        assert_eq!(replica.version(), SceneVersion::new(1));
    }

    #[test]
    fn core_stage_names_are_stable() {
        assert_eq!(CoreStage::PreUpdate.name(), "pre_update");
        assert_eq!(CoreStage::Input.name(), "input");
        assert_eq!(CoreStage::Gameplay.name(), "gameplay");
        assert_eq!(CoreStage::PostFrame.name(), "post_frame");
    }

    #[test]
    fn each_registered_system_lives_in_its_staged_plan() {
        use crate::install_unified_runtime;
        let mut engine = Engine::new();
        install_unified_runtime(&mut engine);
        // Every system the unified runtime registers must sit in its
        // staged plan (`Gameplay` delegates to the fixed schedule,
        // `PostFrame` to the once-per-frame schedule).
        let gameplay = engine.stage_schedule(CoreStage::Gameplay).mermaid();
        let post_frame = engine.stage_schedule(CoreStage::PostFrame).mermaid();
        for name in ["physics_push", "velocity_to_body"] {
            assert!(
                gameplay.contains(name),
                "{name} should be registered in the Gameplay stage"
            );
        }
        for name in ["player_input", "transform_update", "body_to_transform"] {
            assert!(
                post_frame.contains(name),
                "{name} should be registered in the PostFrame stage"
            );
        }
    }

    #[test]
    fn stage_registration_channels_route_to_real_plans() {
        use ornis_core::Engine;
        let mut engine = Engine::new();
        // Each registrable system goes through the staged channels:
        // `add_stage_system` and `stage_schedule_mut`.
        engine.add_stage_system(CoreStage::Input, StageProbe("player_input"));
        engine
            .stage_schedule_mut(CoreStage::Gameplay)
            .add_system(StageProbe("physics_step"));

        assert_eq!(engine.stage_schedule(CoreStage::Input).len(), 1);
        assert!(
            engine
                .stage_schedule(CoreStage::Input)
                .mermaid()
                .contains("player_input")
        );
        let gameplay = engine.stage_schedule(CoreStage::Gameplay);
        assert_eq!(gameplay.len(), engine.fixed_schedule().len());
        assert!(gameplay.mermaid().contains("physics_step"));
        assert!(engine.stage_schedule(CoreStage::PreUpdate).is_empty());
    }

    #[test]
    fn game_world_extracts_scene_entities_from_lanes() {
        let mut world = GameWorld::from_scene(&scene());
        assert_eq!(world.entity_count(), 1);
        world.frame(0.0);

        let extracted = world.frame_upload();
        assert_eq!(extracted.mesh_params, (48, 32));
        assert_eq!(extracted.materials.len(), 1);
        assert_eq!(extracted.instances.len(), 1);
        assert_eq!(extracted.instances[0].material_index.as_u32(), 0);
        assert_eq!(
            extracted.instances[0].model_matrix.w_axis.truncate(),
            Vec3::new(1.0, 2.0, 3.0)
        );
    }

    #[test]
    fn replacing_scene_destroys_previous_entities_before_extraction() {
        let mut world = GameWorld::from_scene(&scene());
        let empty = Scene {
            entities: Vec::new(),
            ..scene()
        };
        world.replace_scene(&empty);
        world.frame(0.0);

        assert_eq!(world.entity_count(), 0);
        assert!(world.frame_upload().instances.is_empty());
    }

    #[test]
    fn frame_upload_matches_the_direct_lane_canon() {
        // X1/X4 (Extract-free) data gate: `extract_render_data` is the
        // single canon — `GameWorld::frame_upload` and a plain canon
        // call on the same store must agree for a scene mixing all three
        // material kinds and varied tessellation (instances field-wise
        // over the glam matrices, materials by `Debug` bytes).
        let varied = Scene {
            name: "oracle".into(),
            entities: vec![
                EntityDesc {
                    name: "dielectric".into(),
                    transform: TransformDesc::from_translation(glam::Vec3::new(1.0, 2.0, 3.0)),
                    mesh: MeshDesc::Sphere {
                        radius: PositiveF32::expect_valid(2.0),
                        segments: 24,
                        rings: 16,
                    },
                    material: MaterialDesc::Dielectric {
                        base_color: [0.8, 0.2, 0.2],
                        roughness: Clamped01::new(0.4),
                        emission: [0.0, 0.0, 0.0],
                        metallic: ornis_core::Metallic::new(0.0),
                    },
                    mesh_attributes: None,
                    material_images: None,
                    ..EntityDesc::default()
                },
                EntityDesc {
                    name: "metal".into(),
                    transform: TransformDesc::from_arrays(
                        [-1.0, 0.0, 2.0],
                        [0.0, 0.0, 0.0, 1.0],
                        [2.0, 2.0, 2.0],
                    ),
                    mesh: MeshDesc::Sphere {
                        radius: PositiveF32::expect_valid(0.5),
                        segments: 48,
                        rings: 32,
                    },
                    material: MaterialDesc::Metal {
                        base_color: [0.9, 0.8, 0.2],
                        roughness: Clamped01::new(0.2),
                        emission: [0.0, 0.0, 0.0],
                        metallic: ornis_core::Metallic::new(1.0),
                    },
                    mesh_attributes: None,
                    material_images: None,
                    ..EntityDesc::default()
                },
                EntityDesc {
                    name: "coat".into(),
                    transform: TransformDesc::from_arrays(
                        [0.0, 5.0, -3.0],
                        [0.3, 0.2, 0.1, 0.9],
                        [1.0, 1.0, 1.0],
                    ),
                    mesh: MeshDesc::Sphere {
                        radius: PositiveF32::expect_valid(1.0),
                        segments: 32,
                        rings: 24,
                    },
                    material: MaterialDesc::Coat {
                        base_color: [0.2, 0.4, 0.9],
                        coat_weight: Clamped01::new(0.7),
                        coat_roughness: Clamped01::new(0.1),
                        emission: [0.0, 0.0, 0.0],
                        metallic: ornis_core::Metallic::new(0.0),
                    },
                    mesh_attributes: None,
                    material_images: None,
                    ..EntityDesc::default()
                },
            ],
            lights: Vec::new(),
            camera: CameraDesc::default(),
            ambient: [0.1, 0.1, 0.1],
            ..Scene::default()
        };
        let mut world = GameWorld::from_scene(&varied);
        world.frame(0.0);

        // X1/X4 canon: one direct lane read covers all material kinds;
        // `GameWorld::frame_upload` must agree with the plain canon
        // call on the same store.
        let snapshot = world.frame_upload();
        let direct = extract_render_data(world.engine().world().store().expect("store"));
        assert_eq!(snapshot.mesh_params, (48, 32));
        assert_eq!(snapshot.instances.len(), 3);
        assert_eq!(direct.mesh_params, snapshot.mesh_params);
        assert_eq!(direct.instances.len(), snapshot.instances.len());
        for (direct, snapshot) in direct.instances.iter().zip(&snapshot.instances) {
            assert_eq!(direct.model_matrix, snapshot.model_matrix);
            assert_eq!(direct.normal_matrix, snapshot.normal_matrix);
            assert_eq!(direct.material_index, snapshot.material_index);
        }
        assert_eq!(direct.materials.len(), snapshot.materials.len());
        for (direct, snapshot) in direct.materials.iter().zip(&snapshot.materials) {
            assert_eq!(format!("{direct:?}"), format!("{snapshot:?}"));
        }
    }

    #[test]
    fn max_mesh_params_is_the_extraction_mesh_canon() {
        // X2 canon tie: the mesh re-create criterion must be exactly the
        // oracle's `mesh_params` — max tessellation over COMPLETE entities
        // only, floor (32, 24). The incomplete entity (mesh + material,
        // no transform, 96/64) must not push the maximum.
        use ornis_render::{extract_render_data as canon, max_mesh_params};
        let complete = Scene {
            name: "canon".into(),
            entities: vec![
                EntityDesc {
                    name: "fine".into(),
                    transform: TransformDesc::IDENTITY,
                    mesh: MeshDesc::Sphere {
                        radius: PositiveF32::expect_valid(1.0),
                        segments: 48,
                        rings: 32,
                    },
                    material: MaterialDesc::Metal {
                        base_color: [0.9, 0.8, 0.2],
                        roughness: Clamped01::new(0.2),
                        emission: [0.0, 0.0, 0.0],
                        metallic: ornis_core::Metallic::new(1.0),
                    },
                    mesh_attributes: None,
                    material_images: None,
                    ..EntityDesc::default()
                },
                EntityDesc {
                    name: "coarse".into(),
                    transform: TransformDesc::from_translation(glam::Vec3::new(2.0, 0.0, 0.0)),
                    mesh: MeshDesc::Sphere {
                        radius: PositiveF32::expect_valid(1.0),
                        segments: 16,
                        rings: 12,
                    },
                    material: MaterialDesc::Dielectric {
                        base_color: [0.2, 0.8, 0.2],
                        roughness: Clamped01::new(0.5),
                        emission: [0.0, 0.0, 0.0],
                        metallic: ornis_core::Metallic::new(0.0),
                    },
                    mesh_attributes: None,
                    material_images: None,
                    ..EntityDesc::default()
                },
            ],
            lights: Vec::new(),
            camera: CameraDesc::default(),
            ambient: [0.1, 0.1, 0.1],
            ..Scene::default()
        };
        let mut world = GameWorld::from_scene(&complete);
        // Incomplete entity: mesh + material without a transform lane
        // entry — a high tessellation that must NOT move the maximum.
        let store = world.engine_mut().world_mut().store_mut().expect("store");
        let incomplete = store.create_entity();
        store.insert(
            incomplete,
            MeshDesc::Sphere {
                radius: PositiveF32::expect_valid(1.0),
                segments: 96,
                rings: 64,
            },
        );
        store.insert(
            incomplete,
            MaterialDesc::Coat {
                base_color: [0.2, 0.4, 0.9],
                coat_weight: Clamped01::new(0.7),
                coat_roughness: Clamped01::new(0.1),
                emission: [0.0, 0.0, 0.0],
                metallic: ornis_core::Metallic::new(0.0),
            },
        );
        world.frame(0.0);

        let store = world.engine().world().store().expect("store");
        let extracted = canon(store);
        assert_eq!(extracted.mesh_params, (48, 32));
        assert_eq!(max_mesh_params(store), extracted.mesh_params);
    }

    #[test]
    fn replace_scene_publishes_scene_lighting_as_resource() {
        // X3: the scene loader owns lights/ambient — replacing a scene
        // must publish them as the `RenderLights` resource.
        use ornis_assets::scene::LightDesc;
        let world = GameWorld::from_scene(&Scene {
            lights: vec![LightDesc::Directional {
                direction: ornis_core::units::UnitVec3::normalize(glam::Vec3::new(0.0, -1.0, 0.0))
                    .expect("non-zero direction"),
                intensity: 2.0,
                color: [1.0, 0.9, 0.8],
                shadow: ShadowCast::Disabled,
            }],
            ambient: [0.2, 0.2, 0.2],
            ..scene()
        });
        let lights = world
            .engine()
            .world()
            .resources()
            .get::<RenderLights>()
            .expect("scene loader publishes RenderLights");
        assert_eq!(lights.ambient, Color::linear_rgb(0.2, 0.2, 0.2));
        assert_eq!(lights.lights.len(), 1);
        assert!(matches!(
            lights.set_lights_args().as_slice(),
            [LightDesc::Directional {
                direction: d,
                intensity: v,
                color: [1.0, 0.9, 0.8],
                shadow: ShadowCast::Disabled,
            }] if *v == 2.0 && d.as_array() == [0.0, -1.0, 0.0]
        ));
    }

    fn mesh_entities(world: &GameWorld) -> Vec<Entity> {
        let Some(store) = world.engine().world().store() else {
            return Vec::new();
        };
        let Some(lane) = store.read_lane::<MeshDesc>() else {
            return Vec::new();
        };
        lane.entities.clone()
    }

    /// Scene-first facade: empty world, one character root, explicit light
    /// and camera. The world starts dark. `set_ambient` does not add
    /// directional lights; the spawned light is the only one. The animator
    /// sits on the root `spawn` returned.
    #[test]
    fn facade_spawns_asset_with_explicit_light_and_camera() {
        use ornis_animation::{Animator, AnimatorError, try_animator};
        let mut world = GameWorld::new();
        assert!(
            world
                .engine()
                .world()
                .resources()
                .get::<RenderLights>()
                .is_none(),
            "world starts dark"
        );
        let starter = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/starter/ual1_standard.glb");
        let mannequin: ornis_assets::Handle<ornis_assets::Model> =
            world.assets_mut().load(&starter).expect("starter loads");
        let hero = world
            .spawn(ModelSpawn::new(mannequin))
            .expect("starter spawns");
        let meshes = mesh_entities(&world);
        assert!(!meshes.is_empty());
        assert_ne!(hero, meshes[0], "character root is not the first mesh");
        {
            let store = world.engine().world().store().expect("store");
            let anim = store
                .read_lane::<Animator>()
                .expect("animator lane")
                .get(hero)
                .expect("animator on the character root")
                .clone();
            assert!(!anim.targets().is_empty());
            assert!(anim.clip("Walk_Loop").is_some());
        }
        {
            let store = world.engine_mut().world_mut().store_mut().expect("store");
            assert!(matches!(
                try_animator(store, meshes[0]),
                Err(AnimatorError::Missing)
            ));
        }

        world.set_ambient(Color::linear_rgb(0.1, 0.1, 0.15));
        world.spawn(DirectionalLight {
            direction: UnitVec3::new(Vec3::new(1.0, 1.0, 1.0)).expect("direction"),
            illuminance: Lux(0.6),
            color: Color::WHITE,
            ..Default::default()
        });
        let rig = world
            .engine()
            .world()
            .resources()
            .get::<RenderLights>()
            .expect("explicit light");
        assert_eq!(rig.ambient, Color::linear_rgb(0.1, 0.1, 0.15));
        assert_eq!(rig.lights.len(), 1);

        world.spawn(
            OrbitCamera::looking_at(Vec3::new(2.5, 1.8, 3.5), Vec3::new(0.0, 1.0, 0.0))
                .with_fov(Degrees(45.0)),
        );
        assert!(
            world
                .engine()
                .world()
                .resources()
                .get::<std::sync::Mutex<ornis_render::camera::OrbitCamera>>()
                .is_some(),
            "orbit camera installed"
        );

        let missing = world
            .assets_mut()
            .load::<ornis_assets::Model>(std::path::Path::new("nope.glb"));
        assert!(missing.is_err(), "missing file rejects");
    }

    /// The same loaded handle spawns more than once. Each spawn returns
    /// its own character root, and mesh entities accumulate. Another world
    /// loads the same file through its own server.
    #[test]
    fn spawn_scene_same_handle_spawns_another_root() {
        use ornis_animation::AnimatorAccess;
        let starter = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/starter/ual1_standard.glb");
        let mut world = GameWorld::new();
        let mannequin: ornis_assets::Handle<ornis_assets::Model> =
            world.assets_mut().load(&starter).expect("starter loads");
        let hero = world
            .spawn(ModelSpawn::new(mannequin))
            .expect("starter spawns");
        let meshes = mesh_entities(&world);
        assert!(!meshes.is_empty());
        world
            .entity_mut(hero)
            .animator()
            .expect("animator on the root")
            .play("Walk_Loop")
            .expect("Walk_Loop");

        let mut other = GameWorld::new();
        let other_handle: ornis_assets::Handle<ornis_assets::Model> = other
            .assets_mut()
            .load(&starter)
            .expect("other world loads");
        let other_hero = other
            .spawn(ModelSpawn::new(other_handle))
            .expect("starter spawns");
        assert_eq!(mesh_entities(&other).len(), meshes.len());
        other
            .entity_mut(other_hero)
            .animator()
            .expect("animator on the other root")
            .play("Walk_Loop")
            .expect("Walk_Loop");

        let again = world
            .spawn(ModelSpawn::new(mannequin))
            .expect("starter spawns");
        assert_ne!(again, hero);
        assert_eq!(mesh_entities(&world).len(), meshes.len() * 2);
    }

    #[test]
    fn spawn_scene_keeps_the_file_hierarchy_under_root() {
        let dir = std::env::temp_dir().join(format!("ornis-spawn-scene-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let path = dir.join("hierarchy.ron");
        std::fs::write(
            &path,
            r#"
            Scene(
                format: 1,
                name: "hierarchy",
                entities: [
                    (id: "parent", components: {
                        "Name": "Parent",
                        "Transform": (translation: (5.0, 0.0, 0.0), rotation: (0.0, 0.0, 0.0, 1.0), scale: (1.0, 1.0, 1.0)),
                        "Mesh": {"Sphere": (radius: 1.0, segments: 8, rings: 4)},
                        "Material": {"Dielectric": (base_color: (1.0, 1.0, 1.0), roughness: 0.5)},
                    }),
                    (id: "child", parent: "parent", components: {
                        "Name": "Child",
                        "Transform": (translation: (1.0, 0.0, 0.0), rotation: (0.0, 0.0, 0.0, 1.0), scale: (1.0, 1.0, 1.0)),
                        "Mesh": {"Sphere": (radius: 1.0, segments: 8, rings: 4)},
                        "Material": {"Dielectric": (base_color: (1.0, 1.0, 1.0), roughness: 0.5)},
                    }),
                ],
                lights: [],
                ambient: (0.1, 0.1, 0.1),
            )
            "#,
        )
        .expect("write scene");
        let mut world = GameWorld::new();
        let handle: ornis_assets::Handle<Scene> =
            world.assets_mut().load(&path).expect("scene loads");
        let root = world.spawn_scene(&handle).expect("spawn");
        let store = world.engine().world().store().expect("store");
        let pairs: Vec<(Entity, Entity)> = {
            let links = store.read_lane::<ornis_core::ChildOf>().expect("links");
            links
                .entities
                .iter()
                .zip(links.data.iter())
                .map(|(entity, link)| (*entity, link.parent()))
                .collect()
        };
        let scene_parent = pairs
            .iter()
            .find_map(|(entity, parent)| (*parent == root).then_some(*entity))
            .expect("scene root under the synthetic root");
        // The authored root plus the materialized ambient entity (the file
        // has no camera root and a non-default ambient).
        assert_eq!(
            pairs.iter().filter(|(_, parent)| *parent == root).count(),
            2,
            "scene roots are attached to the synthetic root"
        );
        let child = pairs
            .iter()
            .find_map(|(entity, parent)| (*parent == scene_parent).then_some(*entity))
            .expect("child under its scene parent");
        let global = store
            .read_lane::<ornis_core::GlobalTransform>()
            .and_then(|lane| lane.get(child).copied())
            .expect("child global pose");
        assert_eq!(
            global.translation,
            Vec3::new(6.0, 0.0, 0.0),
            "the child keeps its parent's pose, not the root's"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// RON scenes return one empty root plus their mesh entities and no
    /// animator. An unloaded handle rejects without touching the world.
    #[test]
    fn spawn_scene_ron_and_unknown_handle() {
        use ornis_animation::{AnimatorError, try_animator};
        let ron_path =
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/scene.ron");
        let mut world = GameWorld::new();
        let handle: ornis_assets::Handle<Scene> =
            world.assets_mut().load(&ron_path).expect("ron loads");
        let expected = world
            .assets()
            .get(&handle)
            .expect("loaded")
            .scene_entity_count();
        let root = world.spawn_scene(&handle).expect("ron spawns");
        let meshes = mesh_entities(&world);
        assert_eq!(meshes.len(), expected);
        assert!(!meshes.contains(&root));
        assert!(
            world
                .engine()
                .world()
                .store()
                .expect("store")
                .is_alive(root)
        );
        {
            let store = world.engine_mut().world_mut().store_mut().expect("store");
            assert!(matches!(
                try_animator(store, root),
                Err(AnimatorError::Missing)
            ));
        }

        let before = mesh_entities(&world).len();
        assert!(world.assets_mut().unload(&handle));
        assert!(matches!(
            world.spawn_scene(&handle),
            Err(ornis_assets::AssetError::UnknownHandle { .. })
        ));
        assert_eq!(mesh_entities(&world).len(), before);
    }

    /// Builds a component-format scene whose one entity references a
    /// particle effect asset by `path` (the file form the editor saves).
    fn effect_reference_scene(path: &str) -> Scene {
        let mut components = std::collections::BTreeMap::new();
        components.insert(
            ParticleEffectRef::NAME.to_owned(),
            serde_json::json!({ "path": path }),
        );
        Scene {
            name: "particles".into(),
            format: ornis_assets::scene::SCENE_FORMAT_CURRENT,
            entities: vec![EntityDesc {
                id: Some("fire".into()),
                name: "Fire".into(),
                components,
                ..EntityDesc::default()
            }],
            ..Scene::default()
        }
    }

    /// The runtime loader resolves a `ParticleEffectRef` through the same
    /// workspace sandbox and parser as the editor session: the parsed lane
    /// equals the editor's sanitized parse of the same file, the reference
    /// stays beside it, and extraction draws the asset's emitters.
    #[test]
    fn runtime_scene_resolves_particle_effect_refs() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let text = std::fs::read_to_string(root.join("assets/particles/fire.particle.ron"))
            .expect("fire asset");
        let expected = ParticleEffect::from_ron(&text).expect("fire asset parses");

        let world = GameWorld::from_scene(&effect_reference_scene(
            "assets/particles/fire.particle.ron",
        ));
        let store = world.engine().world().store().expect("store");
        let entity = world.entities()[0];
        let loaded = store
            .read_lane::<ParticleEffect>()
            .expect("effect lane")
            .get(entity)
            .expect("effect resolved from the reference")
            .clone();
        assert_eq!(loaded, expected, "the runtime parse equals the asset");
        assert!(
            store
                .read_lane::<ParticleEffectRef>()
                .expect("reference lane")
                .get(entity)
                .is_some(),
            "the reference stays beside the parsed effect"
        );

        let upload = extract_render_data(store);
        assert_eq!(upload.emitters.len(), 1, "the effect's emitters extract");
        assert_eq!(upload.emitters[0].emitter, expected.emitters[0].emitter);
        assert_eq!(
            upload.emitters[0].forces,
            Some(expected.forces),
            "the effect's forces travel with its emitter"
        );
    }

    /// A turbulence asset with a zero centre keeps full field strength around
    /// the referencing entity wherever the scene places it, because the
    /// extracted forces anchor the centre to the emitter's world origin.
    #[test]
    fn effect_turbulence_center_follows_entity_origin() {
        let mut scene = effect_reference_scene("assets/particles/fire.particle.ron");
        scene.entities[0].transform.translation = Vec3::new(3.0, 2.0, -1.0);
        let world = GameWorld::from_scene(&scene);
        let store = world.engine().world().store().expect("store");
        let upload = extract_render_data(store);
        let forces = upload.emitters[0].forces.expect("effect forces");
        assert_eq!(
            forces.field,
            ornis_render::particles::ParticleField::Turbulence {
                center: Vec3::new(3.0, 2.0, -1.0),
                strength: 2.0,
                frequency: 1.4,
                octaves: 3,
                evolution: 0.4,
            },
            "the field centre is anchored to the entity, not the world origin"
        );
    }

    /// A broken reference — outside the sandbox, a `..` escape out of the
    /// workspace, a missing file, or invalid RON — fails with a typed error
    /// naming the entity, leaving an already populated world untouched.
    #[test]
    fn runtime_scene_rejects_broken_effect_refs() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let malformed = root.join("assets/particles/malformed-test-effect.particle.ron");
        std::fs::write(&malformed, "(emitters: [").expect("malformed fixture");
        let cases = [
            ("Cargo.toml", "Cargo.toml", "sandbox"),
            (
                "assets/particles/../../../../etc/passwd",
                "assets/particles/../../../../etc/passwd",
                "escapes the workspace sandbox",
            ),
            (
                "assets/particles/missing.particle.ron",
                "assets/particles/missing.particle.ron",
                "missing.particle.ron",
            ),
            (
                "assets/particles/malformed-test-effect.particle.ron",
                "malformed-test-effect.particle.ron",
                "particle effect",
            ),
        ];
        for (path, needle, reason) in cases {
            let mut world = GameWorld::from_scene(&two_sphere_scene());
            let before = world.entities().to_vec();
            assert_eq!(before.len(), 2, "the world starts populated");
            let error = world
                .try_replace_scene(&effect_reference_scene(path))
                .expect_err("the broken reference rejects the scene");
            let message = error.to_string();
            assert!(
                message.contains("entity 'fire'"),
                "the error names the entity: {message}"
            );
            assert!(message.contains(needle), "{reason}: {message}");
            assert_eq!(
                world.entities().to_vec(),
                before,
                "the existing world stays untouched"
            );
        }
        let _ = std::fs::remove_file(&malformed);
    }

    /// Both the normal showcase scene (`assets/demo_scene.ron`, opened by
    /// `cargo run`) and the editor scene load every `ParticleEffectRef`
    /// through the runtime loader, extract four emitters at their authored
    /// positions with distinct forces, and simulate the rain drop with its
    /// own -9.81 gravity rather than the fire's buoyancy.
    #[test]
    fn demo_scenes_load_and_extract_distinct_effect_forces() {
        use ornis_render::particles::reference::{self, SimParticle, StepEnv};

        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let origins = [
            Vec3::new(0.0, 0.9, 0.0),
            Vec3::new(0.0, 1.3, 0.0),
            Vec3::new(2.8, 1.2, 0.0),
            Vec3::new(0.0, 5.0, 0.0),
        ];
        let expected_forces = ["fire", "smoke", "sparks", "rain"].map(|name| {
            let text =
                std::fs::read_to_string(root.join(format!("assets/particles/{name}.particle.ron")))
                    .expect("asset file");
            ParticleEffect::from_ron(&text)
                .expect("asset parses")
                .forces
                .sanitized()
        });
        for scene_path in ["assets/demo_scene.ron", "editor/scene.ron"] {
            let mut world = GameWorld::new();
            let handle: ornis_assets::Handle<Scene> = world
                .assets_mut()
                .load(root.join(scene_path))
                .expect("scene loads");
            world.spawn_scene(&handle).expect("scene spawns");
            let store = world.engine().world().store().expect("store");
            let effects = store
                .read_lane::<ParticleEffect>()
                .expect("effect lane")
                .iter()
                .cloned()
                .collect::<Vec<_>>();
            assert_eq!(effects.len(), 4, "{scene_path}: one parsed effect per ref");
            for (name, effect) in ["fire", "smoke", "sparks", "rain"].iter().zip(&effects) {
                let text = std::fs::read_to_string(
                    root.join(format!("assets/particles/{name}.particle.ron")),
                )
                .expect("asset file");
                assert_eq!(
                    *effect,
                    ParticleEffect::from_ron(&text).expect("asset parses"),
                    "{scene_path}: {name} resolves to its asset"
                );
            }
            let upload = extract_render_data(store);
            assert_eq!(
                upload.emitters.len(),
                4,
                "{scene_path}: all four effects extract"
            );
            for (index, (emitter, origin)) in upload.emitters.iter().zip(origins).enumerate() {
                assert_eq!(
                    emitter.origin, origin,
                    "{scene_path}: emitter {index} origin"
                );
                let expected = expected_forces[index];
                let mut anchored = expected;
                anchored.field = expected.field.anchored(origin);
                assert_eq!(
                    emitter.forces,
                    Some(anchored),
                    "{scene_path}: emitter {index} forces"
                );
            }
            // A rain drop released downward at y = 5 with speed 8 reaches
            // about -1.39 in 0.6 s under its own -9.81 gravity and 0.1 drag;
            // under the fire forces it would still be above 1.0.
            let rain = &upload.emitters[3];
            let forces = rain.forces.expect("rain forces");
            let settings = forces.settings(1.0 / 60.0);
            let mut env = StepEnv::new(settings, Vec3::ZERO, Vec3::NEG_Z);
            let mut particle = SimParticle::sentinel();
            particle.position = Vec3::new(0.0, 5.0, 0.0);
            particle.velocity = Vec3::new(0.0, -8.0, 0.0);
            particle.lifetime = 1.0;
            for _ in 0..36 {
                reference::integrate(&mut particle, &env);
                env.time += env.dt;
            }
            assert!(
                (-1.6..=-1.2).contains(&particle.position.y),
                "{scene_path}: rain drop y = {}, expected about -1.39",
                particle.position.y
            );
        }
    }

    /// `Walk_Loop` is chosen by name (not the baked TPose, not the first
    /// moving clip) and joints visibly travel: pose snapshots over 90
    /// frames take more than one distinct value. The animator is the
    /// character root, not the first mesh.
    #[test]
    fn walk_loop_moves_joints_over_time() {
        use ornis_animation::{Animator, AnimatorError, JointPose, SkelPlayer};
        let mut world = GameWorld::new();
        let starter = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/starter/ual1_standard.glb");
        let mannequin: ornis_assets::Handle<ornis_assets::Model> =
            world.assets_mut().load(&starter).expect("starter loads");
        let hero = world
            .spawn(ModelSpawn::new(mannequin))
            .expect("starter spawns");
        let meshes = mesh_entities(&world);
        assert_ne!(hero, meshes[0]);

        let walk = {
            let store = world.engine().world().store().expect("store");
            let anim = store
                .read_lane::<Animator>()
                .expect("animator lane")
                .get(hero)
                .expect("animator on the root")
                .clone();
            assert!(anim.clips().len() > 1);
            assert!(!anim.targets().is_empty());
            let names = store.read_lane::<crate::session::Name>().expect("names");
            let first_clip = names.entities.iter().find_map(|entity| {
                let name = &names.get(*entity)?.0;
                anim.clips().get(name).map(|id| id.0)
            });
            let walk = anim.clip("Walk_Loop").expect("Walk_Loop");
            assert_ne!(
                walk.0,
                first_clip.expect("first indexed clip"),
                "Walk_Loop is not the baked first clip"
            );
            walk
        };
        {
            let store = world.engine_mut().world_mut().store_mut().expect("store");
            assert!(
                store
                    .read_lane::<SkelPlayer>()
                    .is_none_or(|lane| lane.is_empty()),
                "no skeletal cursor until play"
            );
            assert!(matches!(
                ornis_animation::try_animator(store, meshes[0]),
                Err(AnimatorError::Missing)
            ));
        }
        world
            .play_animation(hero, "Walk_Loop", ornis_core::Seconds::new(0.25))
            .expect("Walk_Loop");

        let store = world.engine().world().store().expect("store");
        {
            let players = store.read_lane::<SkelPlayer>().expect("players");
            let played: Vec<_> = players
                .entities
                .iter()
                .map(|e| players.get(*e).unwrap().clip)
                .collect();
            assert!(!played.is_empty());
            assert!(
                played.iter().all(|clip| *clip == walk),
                "play must select Walk_Loop, not the static first clip"
            );
        }

        let mut seen = std::collections::HashSet::new();
        for _ in 0..90 {
            world.engine_mut().run_frame(1.0 / 60.0);
            let store = world.engine().world().store().expect("store");
            let poses = store.read_lane::<JointPose>().expect("poses");
            // Whole pose: the no-root-motion export keeps the root joint
            // static, motion lives in the descendants.
            let pose = poses
                .entities
                .iter()
                .find_map(|e| poses.get(*e))
                .expect("pose");
            seen.insert(format!("{:?}", pose.matrices));
        }
        assert!(seen.len() > 1, "joints must travel, TPose would repeat");
    }

    /// Layer authoring runs end to end on the starter mannequin: a
    /// [`JointMask`] created through [`GameWorld::create_skel_mask`]
    /// carries one weight per joint and reaches the lane; the stack,
    /// sync marks and events install through [`EntityMut`] on their
    /// roots and playlists; malformed marks are refused whole.
    #[test]
    fn layer_mask_marks_and_events_author_on_the_starter() {
        use ornis_animation::{
            AnimEvent, Animator, JointMask, SkelLayer, SkelLayerStack, SkelPlayer, SyncMark,
        };
        use ornis_core::{Clamped01, Seconds};
        let mut world = GameWorld::new();
        let starter = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/starter/ual1_standard.glb");
        let mannequin: ornis_assets::Handle<ornis_assets::Model> =
            world.assets_mut().load(&starter).expect("starter loads");
        let hero = world
            .spawn(ModelSpawn::new(mannequin))
            .expect("starter spawns");

        let (walk, skel_root) = {
            let store = world.engine().world().store().expect("store");
            let anim = store
                .read_lane::<Animator>()
                .expect("animator lane")
                .get(hero)
                .expect("animator on the root")
                .clone();
            (
                anim.clip("Walk_Loop").expect("Walk_Loop"),
                *anim.targets().first().expect("one skeleton root"),
            )
        };

        // Mask: one weight per joint of the real skeleton.
        let joint_count = {
            let store = world.engine().world().store().expect("store");
            let skeleton = store
                .read_lane::<ornis_animation::Skeleton>()
                .expect("skeleton lane")
                .get(skel_root)
                .expect("skeleton under the root")
                .clone();
            skeleton.joint_count()
        };
        let mask = world.create_skel_mask(JointMask {
            name: "upper_body".into(),
            weights: vec![Clamped01::ZERO; joint_count],
        });
        {
            let store = world.engine().world().store().expect("store");
            let masks = store
                .read_cold_lane::<JointMask>()
                .expect("cold joint masks");
            assert_eq!(
                masks.get(mask.0).expect("mask stored").weights.len(),
                joint_count
            );
        }

        let stack = SkelLayerStack {
            layers: vec![SkelLayer {
                player: SkelPlayer {
                    clip: walk,
                    time: Seconds::ZERO,
                    speed: Seconds::new(1.0),
                    weight: Clamped01::ONE,
                    playing: false,
                    looping: true,
                },
                mask,
            }],
        };
        assert!(world.entity_mut(skel_root).set_skel_layers(stack));
        assert!(world.entity_mut(walk.0).set_clip_sync_marks(vec![SyncMark {
            name: "contact".into(),
            at: 0.25,
        },]));
        assert!(world.entity_mut(walk.0).set_clip_events(vec![AnimEvent {
            name: "footstep".into(),
            at: 0.5,
        }]));
        // Malformed marks/events: refused whole, nothing written.
        assert!(
            !world.entity_mut(walk.0).set_clip_sync_marks(vec![SyncMark {
                name: String::new(),
                at: 0.25,
            },])
        );
        assert!(!world.entity_mut(walk.0).set_clip_events(vec![AnimEvent {
            name: "footstep".into(),
            at: 1.5,
        }]));
        let store = world.engine().world().store().expect("store");
        assert_eq!(
            store
                .read_cold_lane::<ornis_animation::ClipSyncMarks>()
                .expect("marks lane")
                .get(walk.0)
                .expect("marks kept")
                .marks
                .len(),
            1
        );
        assert_ne!(mask.0, skel_root, "the mask lives on its own entity");
    }

    /// Tree and retarget authoring runs end to end on two starter
    /// mannequins: an identity-by-name §8.3 map from one skeleton to the
    /// other (a bad-length map is refused whole and keeps the installed
    /// one), a [`SkelTree`] blending two catalog clips on a `speed` axis,
    /// live parameter writes with honest refusals, and the way back via
    /// [`EntityMut::clear_skel_tree`].
    #[test]
    fn tree_and_retarget_author_on_the_starter() {
        use ornis_animation::{
            Animator, SkelTree, SkelTreePlayer, TreeChild, TreeNodeDef, TreeParam,
        };
        let mut world = GameWorld::new();
        let starter = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/starter/ual1_standard.glb");
        let mannequin: ornis_assets::Handle<ornis_assets::Model> =
            world.assets_mut().load(&starter).expect("starter loads");
        let hero = world
            .spawn(ModelSpawn::new(mannequin))
            .expect("starter spawns");
        let scout = world
            .spawn(ModelSpawn::new(mannequin))
            .expect("starter spawns");

        let (hero_root, scout_root, idle, walk) = {
            let store = world.engine().world().store().expect("store");
            let catalog = |entity| {
                store
                    .read_lane::<Animator>()
                    .expect("animator lane")
                    .get(entity)
                    .expect("animator on the root")
                    .clone()
            };
            let hero_anim = catalog(hero);
            let scout_anim = catalog(scout);
            (
                *hero_anim.targets().first().expect("one skeleton root"),
                *scout_anim.targets().first().expect("one skeleton root"),
                scout_anim.clip("Idle_Loop").expect("Idle_Loop"),
                scout_anim.clip("Walk_Loop").expect("Walk_Loop"),
            )
        };

        // §8.3: identity-by-name map, hero's joints onto the scout's.
        let joints = {
            let store = world.engine().world().store().expect("store");
            let skeletons = store
                .read_lane::<ornis_animation::Skeleton>()
                .expect("skeleton lane");
            let source = skeletons.get(hero_root).expect("hero skeleton");
            let target = skeletons.get(scout_root).expect("scout skeleton");
            source
                .joint_names
                .iter()
                .map(|name| target.joint_named(name))
                .collect::<Vec<_>>()
        };
        {
            let mut entity = world.entity_mut(scout_root);
            assert!(entity.set_retarget_map(hero_root, joints.clone()));
            assert!(
                !entity.set_retarget_map(hero_root, vec![None]),
                "a wrong-length map refuses whole"
            );
        }

        // §8.5: two leaves on a `speed` axis; the last node is the root.
        let tree = SkelTree {
            nodes: vec![
                TreeNodeDef::Clip { clip: idle },
                TreeNodeDef::Clip { clip: walk },
                TreeNodeDef::Blend1d {
                    axis: 0,
                    children: vec![
                        TreeChild {
                            position: 0.0,
                            node: 0,
                        },
                        TreeChild {
                            position: 1.0,
                            node: 1,
                        },
                    ],
                },
            ],
            params: vec![TreeParam {
                name: "speed".to_string(),
                default: 0.0,
            }],
        };
        {
            let mut entity = world.entity_mut(scout_root);
            assert!(entity.set_skel_tree(tree));
            assert!(entity.set_tree_param("speed", 0.5));
            assert!(!entity.set_tree_param("nope", 0.5));
            assert!(!entity.set_tree_param("speed", f32::NAN));
        }
        {
            let store = world.engine().world().store().expect("store");
            let maps = store
                .read_cold_lane::<ornis_animation::RetargetMap>()
                .expect("retarget lane");
            assert_eq!(
                maps.get(scout_root).expect("map kept").joints,
                joints,
                "the refused map left the installed one in place"
            );
            let trees = store.read_cold_lane::<SkelTree>().expect("tree lane");
            assert!(trees.get(scout_root).is_some());
            let players = store.read_lane::<SkelTreePlayer>().expect("player lane");
            assert!(players.get(scout_root).is_some());
        }
        {
            let mut entity = world.entity_mut(scout_root);
            assert!(entity.clear_skel_tree());
            assert!(!entity.clear_skel_tree());
        }
    }

    /// Playback controls behave like a video player: resume starts a
    /// paused player, pause holds the clock, stop pauses and rewinds.
    /// Named starts go through `play_animation` and need a catalog.
    #[test]
    fn playback_controls_resume_pause_stop() {
        use ornis_animation::{ClipId, SkelPlayer};
        use ornis_core::{Clamped01, Seconds};
        let mut world = GameWorld::new();
        let store = world.engine_mut().world_mut().store_mut().expect("store");
        let entity = store.create_entity();
        store.insert(
            entity,
            SkelPlayer {
                clip: ClipId(entity),
                time: Seconds::new(5.0),
                speed: Seconds::new(1.0),
                weight: Clamped01::ONE,
                playing: false,
                looping: true,
            },
        );
        assert!(world.resume_animation(entity).is_ok());
        assert!(world.pause_animation(Entity::new(999)).is_err());
        assert!(world.pause_animation(entity).is_ok());
        assert!(world.stop_animation(entity).is_ok());
        assert!(world.resume_animation(Entity::new(999)).is_err());

        let store = world.engine().world().store().expect("store");
        let player = *store
            .read_lane::<SkelPlayer>()
            .expect("lane")
            .get(entity)
            .expect("player");
        assert!(!player.playing);
        assert_eq!(player.time, Seconds::ZERO);
    }

    /// `play_animation` is the named crossfade entry: a character-root
    /// catalog starts the clip on every target (with a fade on replay),
    /// unknown names and catalog-less entities fail with typed errors.
    #[test]
    fn play_animation_starts_named_clips_and_reports_typed_errors() {
        use ornis_animation::{Animator, ClipId, SkelFade, SkelPlayer};
        use ornis_core::{Clamped01, Seconds};
        use std::collections::HashMap;

        let mut world = GameWorld::new();
        let store = world.engine_mut().world_mut().store_mut().expect("store");
        let hero = store.create_entity();
        let playlist = store.create_entity();
        let root = store.create_entity();
        let mut clips = HashMap::new();
        clips.insert("Walk_Loop".to_string(), ClipId(playlist));
        store.insert(hero, Animator::new(clips, vec![root]));

        assert_eq!(
            world.play_animation(hero, "Nope", Seconds::new(0.25)),
            Err(crate::anim_wiring::PlaybackError::UnknownClip {
                name: "Nope".into()
            })
        );
        assert!(matches!(
            world.play_animation(Entity::new(999), "Walk_Loop", Seconds::new(0.25)),
            Err(crate::anim_wiring::PlaybackError::Missing)
        ));
        assert!(
            world
                .play_animation(hero, "Walk_Loop", Seconds::new(0.25))
                .is_ok()
        );
        {
            let store = world.engine().world().store().expect("store");
            let player = *store
                .read_lane::<SkelPlayer>()
                .expect("players")
                .get(root)
                .expect("cursor on the target");
            assert!(player.playing);
            assert_eq!(player.clip, ClipId(playlist));
            assert_eq!(player.time, Seconds::ZERO);
            assert_eq!(player.weight, Clamped01::ONE);
            assert!(
                store
                    .read_lane::<SkelFade>()
                    .is_none_or(|fades| fades.get(root).is_none()),
                "a first start has nothing to fade from"
            );
        }

        // A replay of the playing clip fades from the outgoing cursor.
        world
            .play_animation(hero, "Walk_Loop", Seconds::new(0.25))
            .expect("replay");
        let store = world.engine().world().store().expect("store");
        let fade = *store
            .read_lane::<SkelFade>()
            .expect("fades")
            .get(root)
            .expect("fade on replay");
        assert_eq!(fade.from.clip, ClipId(playlist));
        assert_eq!(fade.duration, Seconds::new(0.25));
        assert_eq!(fade.elapsed, Seconds::ZERO);
    }

    /// Every `GameWorld` playback entry answers `TreeDriven` on a root
    /// carrying a `SkelTree` — the tree drives it, not a player.
    #[test]
    fn game_world_entries_error_on_tree_root() {
        use glam::Mat4;
        use ornis_animation::{Animator, ClipId, SkelTree, Skeleton, TreeNodeDef, TreeParam};
        use ornis_core::Seconds;
        use std::collections::HashMap;

        let mut world = GameWorld::new();
        let store = world.engine_mut().world_mut().store_mut().expect("store");
        let hero = store.create_entity();
        let root = store.create_entity();
        store.insert(
            root,
            Skeleton::new(vec![None], vec![Mat4::IDENTITY], vec!["joint".into()]),
        );
        let mut clips = HashMap::new();
        clips.insert("Walk_Loop".to_string(), ClipId(store.create_entity()));
        store.insert(hero, Animator::new(clips, vec![root]));
        assert!(crate::anim_wiring::set_skel_tree(
            store,
            root,
            SkelTree {
                nodes: vec![TreeNodeDef::Blend1d {
                    axis: 0,
                    children: Vec::new(),
                }],
                params: vec![TreeParam {
                    name: "walk".to_string(),
                    default: 0.0,
                }],
            }
        ));
        let driven = Err(crate::anim_wiring::PlaybackError::TreeDriven);
        assert_eq!(
            world.play_animation(hero, "Walk_Loop", Seconds::new(0.25)),
            driven
        );
        assert_eq!(world.resume_animation(root), driven);
        assert_eq!(world.pause_animation(root), driven);
        assert_eq!(world.stop_animation(root), driven);
    }

    /// The §8.8 host seam: `EntityMut::set_control_rig` maps world goals
    /// through the world matrix of the skeleton's frame — the nearest
    /// `GlobalTransform` up the `ChildOf` chain, since a wired skeleton
    /// root carries no local transform — and `joint_named` resolves rig
    /// joints by name.
    #[test]
    fn entity_mut_control_rig_maps_through_the_parent_frame() {
        use glam::Mat4;
        use ornis_animation::{Effector, IkStack, TwoBoneIk};
        let mut world = GameWorld::new();
        let skeleton = {
            let store = world.engine_mut().world_mut().store_mut().expect("store");
            let root = store.create_entity();
            let mut global = ornis_core::GlobalTransform::IDENTITY;
            global.translation = Vec3::new(10.0, 0.0, 0.0);
            store.insert(root, global);
            let skeleton = store.create_entity();
            store.insert(
                skeleton,
                Skeleton::new(
                    vec![None, Some(JointId::from_raw(0)), Some(JointId::from_raw(1))],
                    vec![Mat4::IDENTITY; 3],
                    vec!["hip".into(), "knee".into(), "foot".into()],
                ),
            );
            ornis_core::set_parent(store, skeleton, root).expect("parent");
            skeleton
        };
        assert_eq!(
            world.entity_mut(skeleton).joint_named("knee"),
            Some(JointId::from_raw(1))
        );
        assert_eq!(world.entity_mut(skeleton).joint_named("nope"), None);
        let rig = ControlRig {
            goals: vec![Effector::TwoBone(TwoBoneIk {
                root: JointId::from_raw(0),
                mid: JointId::from_raw(1),
                end: JointId::from_raw(2),
                target: Vec3::new(12.0, 1.0, 0.0),
                weight: Clamped01::ONE,
            })],
            base: None,
        };
        assert!(world.entity_mut(skeleton).set_control_rig(rig));
        let store = world.engine_mut().world_mut().store_mut().expect("store");
        let lane = store.read_lane::<IkStack>().expect("ik lane");
        let stack = lane.get(skeleton).expect("stack");
        match stack.effectors[0] {
            Effector::TwoBone(chain) => {
                assert!(
                    (chain.target - Vec3::new(2.0, 1.0, 0.0)).length() < 1e-4,
                    "target at {:?}",
                    chain.target
                );
            }
            _ => panic!("the goal stays a chain"),
        }
    }

    #[test]
    fn set_parent_keeps_the_children_cache_aligned() {
        use ornis_core::{ChildOf, Children};
        let mut world = GameWorld::from_scene(&two_sphere_scene());
        let entities = world.entities().to_vec();
        world.set_parent(entities[1], entities[0]).expect("parent");
        {
            let store = world.engine().world().store().expect("store");
            assert_eq!(
                store
                    .read_lane::<ChildOf>()
                    .expect("links")
                    .get(entities[1])
                    .copied(),
                Some(ChildOf(entities[0]))
            );
            assert_eq!(
                store
                    .read_lane::<Children>()
                    .expect("cache")
                    .get(entities[0])
                    .expect("list")
                    .as_slice(),
                &[entities[1]]
            );
        }
        world.entity_mut(entities[1]).clear_parent();
        let store = world.engine().world().store().expect("store");
        assert!(
            store
                .read_lane::<ChildOf>()
                .is_none_or(|lane| lane.get(entities[1]).is_none())
        );
        assert!(
            store
                .read_lane::<Children>()
                .expect("cache")
                .get(entities[0])
                .is_none_or(|list| list.as_slice().is_empty())
        );
    }

    #[test]
    fn despawn_recursive_drops_the_scene_subtree() {
        let mut world = GameWorld::from_scene(&two_sphere_scene());
        let entities = world.entities().to_vec();
        assert!(entities.len() >= 2);
        world
            .entity_mut(entities[1])
            .set_parent(entities[0])
            .expect("parent");
        world.despawn_recursive(entities[0]);
        assert_eq!(world.entity_count(), entities.len() - 2);
        let store = world.engine().world().store().expect("store");
        assert!(!store.is_alive(entities[0]));
        assert!(!store.is_alive(entities[1]));
    }

    /// Hierarchical model spawn: one synthetic root, node parents from the
    /// model, primitive children, world pose after propagation, and a
    /// `Walk_Loop` animator on that root. Despawn removes the subtree.
    #[test]
    fn spawned_mannequin_keeps_node_parents_and_world_pose() {
        use ornis_animation::AnimatorAccess;
        use ornis_core::{ChildOf, GlobalTransform, Transform, propagate_transforms};
        let starter = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/starter/ual1_standard.glb");
        let mut world = GameWorld::new();
        let mannequin: ornis_assets::Handle<ornis_assets::Model> =
            world.assets_mut().load(&starter).expect("starter loads");
        let hero = world
            .spawn(ModelSpawn::new(mannequin))
            .expect("starter spawns");
        {
            let store = world.engine_mut().world_mut().store_mut().expect("store");
            propagate_transforms(store);
        }
        let model = world
            .assets()
            .get(&mannequin)
            .expect("model retained")
            .clone();
        let store = world.engine().world().store().expect("store");
        let instance = store
            .read_lane::<ModelInstance>()
            .expect("instance lane")
            .get(hero)
            .expect("instance on the root")
            .clone();
        assert!(
            store
                .read_lane::<ChildOf>()
                .is_none_or(|lane| lane.get(hero).is_none()),
            "synthetic root has no parent"
        );
        assert_eq!(instance.nodes.len(), model.nodes.len());
        let parents = store.read_lane::<ChildOf>().expect("parents");
        for (index, node) in model.nodes.iter().enumerate() {
            let entity = instance.nodes[index];
            let expected = node
                .parent
                .map(|parent| instance.nodes[parent.index()])
                .unwrap_or(hero);
            assert_eq!(parents.get(entity).copied(), Some(ChildOf(expected)));
        }
        let hand = model.node_by_name("hand_r").expect("hand_r");
        let arm = model.node_by_name("lowerarm_r").expect("lowerarm_r");
        assert_eq!(model.nodes[hand.index()].parent, Some(arm));
        assert_eq!(
            parents.get(instance.nodes[hand.index()]).copied(),
            Some(ChildOf(instance.nodes[arm.index()]))
        );
        let globals = store.read_lane::<GlobalTransform>().expect("globals");
        for index in [hand, arm, model.roots[0]] {
            let global = *globals
                .get(instance.nodes[index.index()])
                .expect("node global");
            let expected = model.world_transform(index);
            assert!(
                (global.translation - expected.translation).length() < 1e-3,
                "translation {} vs {}",
                global.translation,
                expected.translation
            );
            assert!(
                (global.scale - expected.scale).length() < 1e-3,
                "scale {:?} vs {:?}",
                global.scale,
                expected.scale
            );
            assert!(global.rotation.get().dot(expected.rotation.get()).abs() > 1.0 - 1e-3);
        }
        let meshes = mesh_entities(&world);
        assert_eq!(meshes.len(), model.primitives.len());
        let locals = store.read_lane::<Transform>().expect("locals");
        for (mesh, primitive) in meshes.iter().zip(model.primitives.iter()) {
            assert_eq!(
                parents.get(*mesh).copied(),
                Some(ChildOf(instance.nodes[primitive.node.index()]))
            );
            assert_eq!(locals.get(*mesh).copied(), Some(Transform::IDENTITY));
        }
        let hand_entity = instance.nodes[hand.index()];
        let arm_entity = instance.nodes[arm.index()];
        let primitive = meshes[0];
        drop(parents);
        drop(globals);
        drop(locals);
        world
            .entity_mut(hero)
            .animator()
            .expect("animator on the root")
            .play("Walk_Loop")
            .expect("Walk_Loop");
        world.despawn_recursive(hero);
        let store = world.engine().world().store().expect("store");
        assert!(!store.is_alive(hero));
        assert!(!store.is_alive(hand_entity));
        assert!(!store.is_alive(arm_entity));
        assert!(!store.is_alive(primitive));
    }

    fn transform_count(world: &GameWorld) -> usize {
        world
            .engine()
            .world()
            .store()
            .and_then(|store| {
                store
                    .read_lane::<ornis_core::Transform>()
                    .map(|lane| lane.len())
            })
            .unwrap_or(0)
    }

    /// An unknown, dangling, or dead-parent spawn is an error. Scene entity
    /// count and the transform lane stay as they were.
    #[test]
    fn spawn_unknown_model_handle_leaves_the_world_untouched() {
        let starter = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/starter/ual1_standard.glb");
        let mut world = GameWorld::from_scene(&two_sphere_scene());
        let before = world.entity_count();
        let transforms_before = transform_count(&world);
        let handle: ornis_assets::Handle<ornis_assets::Model> =
            world.assets_mut().load(&starter).expect("starter loads");
        assert!(world.assets_mut().unload(&handle));
        let err = world
            .spawn(ModelSpawn {
                model: handle,
                ..Default::default()
            })
            .expect_err("unknown handle");
        assert_eq!(
            err,
            SpawnModelError::UnknownHandle {
                index: handle.id().index(),
            }
        );
        let dangling = world.spawn(ModelSpawn::default()).expect_err("dangling");
        assert_eq!(dangling, SpawnModelError::UnknownHandle { index: 0 });
        let loaded = world
            .assets_mut()
            .load::<ornis_assets::Model>(&starter)
            .expect("reload");
        let dead = Entity::new(u32::MAX);
        let parent_err = world
            .spawn(ModelSpawn {
                model: loaded,
                parent: Some(dead),
                ..Default::default()
            })
            .expect_err("dead parent");
        assert_eq!(parent_err, SpawnModelError::InvalidParent { parent: dead });
        assert_eq!(world.entity_count(), before);
        assert_eq!(transform_count(&world), transforms_before);
        assert!(
            world
                .engine()
                .world()
                .store()
                .expect("store")
                .read_lane::<ModelInstance>()
                .is_none_or(|lane| lane.is_empty())
        );
    }

    /// Root local TRS is the spawn placement. After propagation the world
    /// pose is the parent pose composed with that local TRS.
    #[test]
    fn model_spawn_applies_position_rotation_scale_and_parent() {
        use ornis_core::{ChildOf, GlobalTransform, Transform, UnitQuat, propagate_transforms};
        let starter = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/starter/ual1_standard.glb");
        let mut world = GameWorld::new();
        let mannequin: ornis_assets::Handle<ornis_assets::Model> =
            world.assets_mut().load(&starter).expect("starter loads");
        let parent_local = Transform::from_translation(glam::Vec3::new(10.0, 0.0, 0.0));
        let parent = {
            let store = world.engine_mut().world_mut().store_mut().expect("store");
            let parent = store.create_entity();
            store.insert(parent, parent_local);
            store.insert(parent, GlobalTransform::from_local(parent_local));
            parent
        };
        let position = Position::new(1.0, 2.0, 3.0);
        let rotation =
            UnitQuat::normalize(glam::Quat::from_rotation_y(std::f32::consts::FRAC_PI_2))
                .expect("yaw");
        let scale = glam::Vec3::new(2.0, 3.0, 4.0);
        let hero = world
            .spawn(ModelSpawn {
                model: mannequin,
                position,
                rotation,
                scale,
                parent: Some(parent),
                material: None,
            })
            .expect("placed");
        {
            let store = world.engine().world().store().expect("store");
            let local = store
                .read_lane::<Transform>()
                .expect("locals")
                .get(hero)
                .copied()
                .expect("root local");
            assert_eq!(local.translation, position.get());
            assert_eq!(local.rotation, rotation);
            assert_eq!(local.scale, scale);
            assert_eq!(
                store
                    .read_lane::<ChildOf>()
                    .expect("parents")
                    .get(hero)
                    .copied(),
                Some(ChildOf(parent))
            );
        }
        {
            let store = world.engine_mut().world_mut().store_mut().expect("store");
            propagate_transforms(store);
        }
        let global = world
            .engine()
            .world()
            .store()
            .expect("store")
            .read_lane::<GlobalTransform>()
            .expect("globals")
            .get(hero)
            .copied()
            .expect("root global");
        let expected = GlobalTransform::from_local(parent_local).mul_local(Transform {
            translation: position.get(),
            rotation,
            scale,
        });
        assert!((global.translation - expected.translation).length() < 1e-4);
        assert!((global.scale - expected.scale).length() < 1e-4);
        assert!(global.rotation.get().dot(expected.rotation.get()).abs() > 1.0 - 1e-4);
    }

    /// `load` is the world's asset server. A missing file rejects and a
    /// loaded handle resolves.
    #[test]
    fn load_delegates_to_the_asset_server() {
        let starter = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/starter/ual1_standard.glb");
        let mut world = GameWorld::new();
        let handle = world
            .load::<ornis_assets::Model>(&starter)
            .expect("starter loads");
        assert!(world.assets().get(&handle).is_some());
        let missing = world.load::<ornis_assets::Model>(std::path::Path::new("nope.glb"));
        assert!(missing.is_err());
    }

    /// The window title defaults to `Ornis Engine` and `set_title` stores
    /// the replacement on both roles.
    #[test]
    fn set_title_stores_the_window_title() {
        let mut world = GameWorld::new();
        assert_eq!(world.title(), "Ornis Engine");
        world.set_title("Ornis — Animation Demo");
        assert_eq!(world.title(), "Ornis — Animation Demo");
        let replica = ReplicaGameWorld::new_replica();
        assert_eq!(replica.title(), "Ornis Engine");
    }

    /// `set_environment_light` stores a clamped weight and does not invent
    /// directional lights or a cube.
    #[test]
    fn set_environment_light_stores_the_weight() {
        let mut world = GameWorld::new();
        world.set_environment_light(EnvironmentWeight::new(f32::NAN));
        let lights = world
            .engine()
            .world()
            .resources()
            .get::<RenderLights>()
            .expect("lights");
        assert_eq!(
            lights.environment_weight.map(EnvironmentWeight::get),
            Some(0.0)
        );
        assert!(lights.lights.is_empty());
        world.set_environment_light(EnvironmentWeight::new(1.7));
        let lights = world
            .engine()
            .world()
            .resources()
            .get::<RenderLights>()
            .expect("lights");
        assert_eq!(
            lights.environment_weight.map(EnvironmentWeight::get),
            Some(1.0)
        );
    }

    /// `None` keeps each primitive's glTF metalness number. `Some(Surface)`
    /// rewrites roughness, metalness, and specular weight on every primitive
    /// and leaves color, IOR, and emission alone.
    #[test]
    fn model_spawn_surface_overrides_every_primitive() {
        use ornis_core::{Metallic, Roughness, Specular};
        /// Specular weight slot (`specular.params[0]`).
        const SPECULAR_WEIGHT: usize = 0;
        /// Specular roughness slot (`specular.params[1]`).
        const SPECULAR_ROUGHNESS: usize = 1;
        /// Specular IOR slot (`specular.params[2]`).
        const SPECULAR_IOR: usize = 2;
        /// Base metalness slot (`base.params[2]`).
        const BASE_METALNESS: usize = 2;
        /// Dielectric glTF roughness.
        const DIELECTRIC_ROUGHNESS: f32 = 0.7;
        /// Metal glTF roughness.
        const METAL_ROUGHNESS: f32 = 0.2;
        /// Override roughness, distinct from both glTF values.
        const OVERRIDE_ROUGHNESS: f32 = 0.15;
        /// Override metalness, distinct from both glTF factors.
        const OVERRIDE_METALNESS: f32 = 0.3;
        /// Override specular weight (presets write `1`).
        const OVERRIDE_SPECULAR: f32 = 0.4;

        let path =
            std::env::temp_dir().join(format!("ornis-surface-override-{}.glb", std::process::id()));
        std::fs::write(&path, two_material_glb()).expect("write glb");

        let baseline = spawned_materials(&path, None);
        assert_eq!(baseline.len(), 2);
        assert_eq!(
            baseline[0].specular.params[SPECULAR_ROUGHNESS],
            DIELECTRIC_ROUGHNESS
        );
        assert_eq!(baseline[0].base.params[BASE_METALNESS], 0.1);
        assert_eq!(baseline[0].specular.params[SPECULAR_WEIGHT], 1.0);
        assert_eq!(baseline[0].base.color[0], 0.2);
        assert_eq!(baseline[0].base.color[1], 0.4);
        assert_eq!(baseline[0].base.color[2], 0.6);
        assert_eq!(baseline[0].emission.params[0], 0.3);
        assert_eq!(
            baseline[1].specular.params[SPECULAR_ROUGHNESS],
            METAL_ROUGHNESS
        );
        assert_eq!(baseline[1].base.params[BASE_METALNESS], 0.9);
        assert_eq!(baseline[1].specular.params[SPECULAR_WEIGHT], 1.0);
        assert_eq!(baseline[1].base.color[0], 0.8);
        assert_eq!(baseline[1].emission.params[0], 0.4);

        let surface = Surface {
            roughness: Roughness::new(OVERRIDE_ROUGHNESS),
            metallic: Metallic::new(OVERRIDE_METALNESS),
            specular: Specular::new(OVERRIDE_SPECULAR),
        };
        let overridden = spawned_materials(&path, Some(surface));
        assert_eq!(overridden.len(), baseline.len());
        for (index, (over, base)) in overridden.iter().zip(baseline.iter()).enumerate() {
            assert_eq!(over.specular.params[SPECULAR_ROUGHNESS], OVERRIDE_ROUGHNESS);
            assert_eq!(over.base.params[BASE_METALNESS], OVERRIDE_METALNESS);
            assert_eq!(over.specular.params[SPECULAR_WEIGHT], OVERRIDE_SPECULAR);
            assert_eq!(over.base.color, base.base.color, "color {index}");
            assert_eq!(
                over.specular.params[SPECULAR_IOR], base.specular.params[SPECULAR_IOR],
                "ior {index}"
            );
            assert_eq!(
                over.emission.params, base.emission.params,
                "emission {index}"
            );
            assert_eq!(
                over.emission.color, base.emission.color,
                "emission color {index}"
            );
        }
        let _ = std::fs::remove_file(&path);
    }

    fn spawned_materials(
        path: &std::path::Path,
        material: Option<Surface>,
    ) -> Vec<ornis_render::OpenPBRMaterial> {
        let mut world = GameWorld::new();
        let model = world.load::<ornis_assets::Model>(path).expect("glb loads");
        world
            .spawn(ModelSpawn {
                model,
                material,
                ..ModelSpawn::default()
            })
            .expect("spawn");
        let upload = extract_render_data(world.engine().world().store().expect("store"));
        upload
            .custom_meshes
            .iter()
            .map(|entry| upload.materials[entry.instance.material_index.index()])
            .collect()
    }

    /// Two-primitive glTF: metallicFactor 0.1 then 0.9.
    fn two_material_glb() -> Vec<u8> {
        let mut bin = Vec::new();
        for position in [[0.0_f32, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]] {
            for component in position {
                bin.extend_from_slice(&component.to_le_bytes());
            }
        }
        let index_offset = bin.len();
        for index in [0_u16, 1, 2] {
            bin.extend_from_slice(&index.to_le_bytes());
        }
        let json = format!(
            r#"{{
                "asset": {{"version": "2.0"}},
                "scene": 0,
                "scenes": [{{"nodes": [0]}}],
                "nodes": [{{"mesh": 0}}],
                "meshes": [{{"primitives": [
                    {{"attributes": {{"POSITION": 0}}, "indices": 1, "material": 0}},
                    {{"attributes": {{"POSITION": 0}}, "indices": 1, "material": 1}}
                ]}}],
                "materials": [
                    {{
                        "pbrMetallicRoughness": {{
                            "baseColorFactor": [0.2, 0.4, 0.6, 1.0],
                            "metallicFactor": 0.1,
                            "roughnessFactor": 0.7
                        }},
                        "emissiveFactor": [0.3, 0.0, 0.0]
                    }},
                    {{
                        "pbrMetallicRoughness": {{
                            "baseColorFactor": [0.8, 0.1, 0.05, 1.0],
                            "metallicFactor": 0.9,
                            "roughnessFactor": 0.2
                        }},
                        "emissiveFactor": [0.0, 0.4, 0.0]
                    }}
                ],
                "accessors": [
                    {{
                        "bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3",
                        "min": [0.0, 0.0, 0.0], "max": [1.0, 1.0, 0.0]
                    }},
                    {{"bufferView": 1, "componentType": 5123, "count": 3, "type": "SCALAR"}}
                ],
                "bufferViews": [
                    {{"buffer": 0, "byteOffset": 0, "byteLength": {index_offset}}},
                    {{"buffer": 0, "byteOffset": {index_offset}, "byteLength": 6}}
                ],
                "buffers": [{{"byteLength": {}}}]
            }}"#,
            bin.len()
        );
        assemble_glb(&json, &bin)
    }

    fn assemble_glb(json: &str, bin: &[u8]) -> Vec<u8> {
        let json_pad = json.len().next_multiple_of(4) - json.len();
        let bin_pad = bin.len().next_multiple_of(4) - bin.len();
        let total = 12 + 8 + json.len() + json_pad + 8 + bin.len() + bin_pad;
        let mut out = Vec::with_capacity(total);
        out.extend_from_slice(&0x4654_6C67_u32.to_le_bytes());
        out.extend_from_slice(&2_u32.to_le_bytes());
        out.extend_from_slice(&(total as u32).to_le_bytes());
        out.extend_from_slice(&((json.len() + json_pad) as u32).to_le_bytes());
        out.extend_from_slice(b"JSON");
        out.extend_from_slice(json.as_bytes());
        out.extend(std::iter::repeat_n(b' ', json_pad));
        out.extend_from_slice(&((bin.len() + bin_pad) as u32).to_le_bytes());
        out.extend_from_slice(b"BIN\0");
        out.extend_from_slice(bin);
        out.extend(std::iter::repeat_n(0_u8, bin_pad));
        out
    }
}
