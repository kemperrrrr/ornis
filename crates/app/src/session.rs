//! Server-side ECS world for `editor-only` mode.
//!
//! In `editor-only` there is no native winit loop to consume `UiCommand`s,
//! so [`run`](crate::session::run) spawns an `editor-world` thread that owns an [`EditorSession`](crate::session::EditorSession)
//! (an `ornis-core::Engine` with its `World`, `SmartStore`, physics systems
//! and component registry), executes commands from `POST /api/command` and
//! publishes `GameEvent`s back to the HTTP server (`status`/`scene`
//! snapshots are cached by `remote.rs` for
//! `GET /api/status` and `GET /api/scene`; the rest reach `GET /api/events`).
//!
//! At startup the world loads `editor/scene.ron` (via
//! `ornis_assets::scene::Scene::from_ron`), so the initial live world matches
//! the scene used by the WASM viewport; subsequent changes arrive through
//! live snapshots. Component payloads reuse the
//! `ornis_render::scene` description types — **serde-canonical** JSON
//! (externally-tagged enums), served generically through the component
//! registry (F0, audit §10 D2). The JSON contract of
//! [`EditorSession::scene_json`](crate::session::EditorSession::scene_json) is:
//!
//! ```json
//! {
//!   "version": 5, "entity_count": 2,
//!   "entities": [{
//!     "id": 0, "generation": 0,
//!     "components": {
//!       "Name": "Red Sphere",
//!       "Transform": {"translation": [-5.6, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1]},
//!       "Mesh": {"Sphere": {"radius": 1.0, "segments": 32, "rings": 24}},
//!       "Material": {"Dielectric": {"base_color": [0.8, 0.2, 0.2], "roughness": 0.5}}
//!     },
//!     "editor": {"editor_only": false, "selected": false, "hovered": false},
//!     "parent": null
//!   }],
//!   "lights": [{"Directional": {"direction": [1, 1, 1], "intensity": 0.6, "color": [1, 1, 1]}}],
//!   "camera": {"position": [0, 2.5, 9], "target": [0, 0, 0], "up": [0, 1, 0], "fov": 60.0, "near": 0.1, "far": 100.0},
//!   "ambient": [0.10, 0.10, 0.15]
//! }
//! ```
//!
//! `parent` is the live id of the `ChildOf` parent (absent or `null` for
//! roots); the hierarchy panel builds its tree from it. The scene file
//! uses stable string ids instead, assigned on load and preserved on save.
//!
//! Commands (`POST /api/command`, body `{"type": …, "request_id"?: u64,
//! "data": …}`) receive a queue-level ACK; the engine emits a correlated
//! `CommandCompleted` event after execution:
//!
//! * `create_entity` — `{"name"?: string, "components"?: {"Transform": {…}, …}}`;
//!   overrides are validated **before** the spawn, an invalid payload
//!   leaves the world untouched;
//! * `destroy_entity` — `{"id": u32, "generation": u32}`;
//! * `set_component` — `{"id": u32, "generation"?: u32, "component": "Transform", "value": {…}}`;
//!   generic upsert through the registry, full replace of the component;
//! * `list_entities` — no payload;
//! * `save_scene` — `{"path"?: string}`; serializes the world to RON and
//!   writes it **atomically** (sibling `*.tmp` file + rename) to `path`
//!   (default `editor/scene.ron`, the file the WASM viewport renders),
//!   emitting `scene_saved {path, version}`. The `path` is sandboxed to
//!   `<workspace>/assets` or `<workspace>/editor` (see [`ScenePath`](editor_backend::remote::ScenePath));
//!   the world is not mutated;
//! * `load_scene` — `{"path"?: string}`; replaces the world with the scene
//!   read back from `path` (same sandbox), emitting `scene_loaded {path,
//!   version, entity_count}` plus fresh `status`/`scene` snapshots. A
//!   missing or malformed file emits `error` and leaves the world untouched.
//!
//! Path validation lives in two places, deliberately: the HTTP backend drops
//! escaping paths fail-fast in `build_command` (never queued), and this
//! session re-resolves every path on execution (defense in depth — direct
//! `UiCommand` senders bypass the HTTP edge). Both sides share the
//! validated [`ScenePath`](editor_backend::remote::ScenePath) newtype, so a raw filesystem path can never
//! reach [`EditorSession::save_scene_file`](crate::session::EditorSession::save_scene_file)/[`load_scene_file`](crate::session::EditorSession::load_scene_file).
//!
//! `version` is incremented on every mutation so clients can cheaply detect
//! changes. Invalid commands never panic: they produce an `error` event and
//! leave the world (and its version) untouched.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime};

use crossbeam_channel::{Receiver, RecvTimeoutError, Sender, TryRecvError};
use glam::Vec3;
use serde_json::Value;

use ornis_animation::{Animator, JointPose, SkelClip, SkelPlayer, Skeleton, SkinnedMesh};
use ornis_core::hierarchy::{ChildOf, Transform, set_parent};
use ornis_core::mutation::{
    AppliedMutation, FixedStructuralQueue, FrameStructuralQueue, Mutation, MutationBus,
    MutationPlugin, apply_mutations,
};
use ornis_core::units::{Clamped01, PositiveF32};
use ornis_core::{
    ComponentMeta, Entity, FieldMeta, FieldPath, FixedTime, InputState, SceneVersion, Seconds,
    SmartStore, Time, VariantMeta, World,
};
use ornis_editor::{
    EditorMarks, EditorMode, EditorOnly, GizmoAxis, GizmoHandle, Selected, install_editor,
    install_gizmo_authoring, is_editor_only, set_selection,
};
use ornis_gameplay::install_gameplay;
use ornis_physics::RigidBody;

use crate::anim_wiring::{GltfSpawn, wire_loaded_animation};
use crate::physics_runtime::{PhysicsRuntime, install_physics};
use crate::{
    GameWorld, install_gameplay_physics_bridge, install_object_animation,
    install_skeletal_animation,
};
use ornis_assets::SceneLoadError;
use ornis_assets::collider::ColliderDesc;
use ornis_assets::scene::{
    BodyDesc, CameraDesc, EntityDesc, LightDesc, MaterialDesc, MeshDesc, Scene, TransformDesc,
};
use ornis_audio::{AudioPlugin, bridge::install_gameplay_audio_bridge};

use editor_backend::ipc::{GameEvent, UiCommand};
use editor_backend::remote::{ScenePath, ScenePathError, SceneRoots};
use editor_protocol::{
    ComponentName, ComponentSchema, EMPTY_SCHEMA, EditorCommand, FieldSchema, RequestId,
    SchemaSnapshot, VariantSchema,
};

/// Editor-side name. The component is [`ornis_core::Name`] so glTF and
/// asset nodes share one type; its JSON form is still a plain string.
pub use ornis_core::Name;

use crate::components::{REGISTRY, build_scene_body, component_from_json};

/// Idle cadence of the editor-world loop: when no command arrives within
/// this window the loop wakes anyway so the simulation and the scene-file
/// watcher advance at ~60 Hz even with no traffic.
const IDLE_POLL_INTERVAL: Duration = Duration::from_millis(16);
/// Midpoint / half-extent scale.
const HALF: f32 = 0.5;

/// Upper bound for a measured wall-clock frame delta fed to the simulation.
///
/// Both host loops (native `render_frame`, editor-world [`run`]) measure the
/// real time between frames and clamp it here: a hitch (debugger stop,
/// backgrounded window) must cost at most ~6 fixed steps, never a
/// catch-up spiral. The bound sits inside the engine's own hitch budget
/// (`FixedTime` drops anything past 8 steps of 1/60 s), so the clamp only
/// trims what the accumulator would discard anyway.
pub const MAX_FRAME_DT: Seconds = Seconds(0.1);

/// Clamps a measured wall-clock delta into a simulation step.
///
/// Non-negative by construction (`Duration`), finite, at most
/// [`MAX_FRAME_DT`]. Shared by the native frame and the editor-world loop
/// so both hosts apply the same anti-spiral policy.
pub fn clamp_frame_dt(elapsed: Duration) -> Seconds {
    Seconds(elapsed.as_secs_f32().clamp(0.0, MAX_FRAME_DT.get()))
}

/// Outcome of one editor frame: whether observers should publish fresh
/// snapshots. Replaces the legacy `bool` on the typed [`Seconds`] path;
/// [`EditorSession::tick`] keeps returning `bool` for the deterministic
/// test pin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TickOutcome {
    /// Physics, queued mutations or asset reloads changed the world (or a
    /// scene replacement did): the caller should publish `status`/`scene`.
    Changed,
    /// The frame advanced the clock only; cached snapshots stay valid.
    Unchanged,
}

impl TickOutcome {
    /// Legacy `bool` view (`true` = changed).
    pub fn changed(self) -> bool {
        matches!(self, Self::Changed)
    }
}

/// Outcome of one watched-scene reload check: whether the live world was
/// replaced. A host save that the `FileWatch` poll observes reports
/// [`ReloadDecision::SkippedSelfSave`] instead of rebuilding the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReloadDecision {
    /// The file differed from the live world and replaced it (fresh
    /// snapshots were published).
    Reloaded,
    /// The observed change is the session's own save (see
    /// [`EditorSession::save_scene_file`]): the world is untouched.
    SkippedSelfSave,
    /// The file could not replace the world (missing or malformed): the
    /// live world is untouched, the cause went to stderr.
    Failed,
}

/// Scene-file I/O failure: reading, writing or (de)serializing the RON
/// scene behind `save_scene`/`load_scene` and the hot-reload watcher.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SceneFileError {
    /// The world did not serialize to RON.
    #[error("scene RON serialization: {0}")]
    Serialize(String),
    /// The sibling `*.tmp` file could not be written.
    #[error("write {path}: {reason}")]
    Write {
        /// Target scene path (not the `*.tmp` sibling).
        path: String,
        /// Underlying I/O cause.
        reason: String,
    },
    /// The atomic rename over the target failed.
    #[error("rename to {path}: {reason}")]
    Rename {
        /// Target scene path.
        path: String,
        /// Underlying I/O cause.
        reason: String,
    },
    /// The scene file could not be read back.
    #[error("read {path}: {reason}")]
    Read {
        /// Scene path that failed to read.
        path: String,
        /// Underlying I/O cause.
        reason: String,
    },
    /// The file content is not a valid scene; the world is untouched.
    #[error("{0}")]
    Parse(String),
    /// A bake target names the source scene: writing it would destroy the
    /// input (the load happens before the write, but the result is still
    /// irreversible).
    #[error("bake target {path} is the source scene; choose another target")]
    SameSource {
        /// Target path that aliases the source.
        path: String,
    },
    /// A bake target already exists and `overwrite` was not requested.
    #[error("bake target {path} exists; pass overwrite: true to replace it")]
    TargetExists {
        /// Existing target path.
        path: String,
    },
}

/// Fingerprint of a scene file at one instant: the `(path, mtime/size)`
/// the watcher compares to tell the session's own save apart from an
/// external edit. `None` metadata means the file was missing when sampled.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SavedFingerprint {
    path: PathBuf,
    mtime: Option<SystemTime>,
    size: Option<u64>,
}

impl SavedFingerprint {
    fn capture(path: &Path) -> Self {
        let meta = fs::metadata(path).ok();
        Self {
            path: path.into(),
            mtime: meta.as_ref().and_then(|m| m.modified().ok()),
            size: meta.map(|m| m.len()),
        }
    }
}

/// World resource: lighting, camera and ambient light of the scene.
#[derive(Debug, Clone)]
pub struct SceneEnvironment {
    /// All scene lights (currently directional only).
    pub lights: Vec<LightDesc>,
    /// The single viewing camera.
    pub camera: CameraDesc,
    /// Ambient light RGB multiplier.
    pub ambient: [f32; 3],
}

impl Default for SceneEnvironment {
    fn default() -> Self {
        Self {
            lights: Vec::new(),
            camera: CameraDesc::default(),
            ambient: [0.10, 0.10, 0.15],
        }
    }
}

/// Authoritative world state captured when Play starts (PLAN §i, E4).
///
/// Stop restores it in place — same engine, same entity handles — so every
/// simulation mutation made during Play is discarded without the lossy
/// `Scene` round-trip: the full [`SmartStore`] clone keeps animation wiring
/// (skeleton roots, clip playlists, players), `RigidBody` configs and the
/// allocator's generations, none of which a `Scene`/`EntityDesc` carries.
/// The frame and simulation clocks are captured too, so Stop rewinds them
/// to their pre-Play readings instead of leaving them at the end of Play.
/// Never written to disk.
struct PlaySnapshot {
    /// Deep copy of every component lane and the entity allocator.
    store: SmartStore,
    /// Protocol entity list at Play start (roots + playlists included).
    alive: Vec<Entity>,
    /// Scene label at Play start.
    scene_name: String,
    /// Lights/camera/ambient at Play start.
    environment: SceneEnvironment,
    /// Whether the environment lights were component-backed at Play start.
    lights_from_components: bool,
    /// Scene resource header at Play start.
    scene_resources: Vec<ornis_assets::ResourceDesc>,
    /// Reference-expanded entities at Play start.
    instance_members: HashSet<Entity>,
    /// Instance references at Play start.
    instance_descs: HashMap<Entity, ornis_assets::InstanceDesc>,
    /// Prefab files of the last load at Play start.
    reference_paths: Vec<PathBuf>,
    /// Stable scene ids at Play start; ids created during Play are dropped on Stop.
    scene_ids: HashMap<Entity, String>,
    /// Reverse id map at Play start.
    id_entities: HashMap<String, Entity>,
    /// Frame clock at Play start. Restoring it rewinds `Time::frame()` too, so
    /// the frame counter is **not monotonic** across Stop: a consumer that
    /// treats it as a change tick (e.g. a replica cache key) must not assume
    /// it only ever grows. Today only `delta_seconds` is read on the hot path.
    time: Time,
    /// Simulation clock at Play start (tick, elapsed and accumulator).
    fixed_time: FixedTime,
}

/// Live renderable scene: the single [`GameWorld`] plus editor-side
/// bookkeeping (protocol entity list, environment resource, SI physics
/// bindings, the scene label and a mutation version counter).
///
/// `world` owns the authoritative engine and its frame host;
/// `alive` is the protocol entity list (every spawn/despawn goes through
/// it, so editor-only components such as names and colliders stay in one
/// place). The world's own scene-entity list is only populated by the
/// `replace_scene` path, which the session never uses — loads go through
/// [`EditorSession::load_scene`] to attach names and physics bodies.
pub struct EditorSession {
    world: GameWorld,
    alive: Vec<Entity>,
    /// Scene label round-tripped through `Scene::name` on save/load.
    scene_name: String,
    /// Format of the scene file last loaded or saved. Drives the `migrated`
    /// flag of `scene_saved`: a legacy file is rewritten as format 1 by its
    /// first save, later saves report no migration.
    loaded_format: u32,
    /// Path of that file (`None` for text loads without a path).
    loaded_path: Option<PathBuf>,
    /// Whether `env.lights` is owned by `Light` components. Once a light
    /// component exists, component writes/despawns own the environment; a
    /// legacy root-list world stays untouched until then.
    lights_from_components: bool,
    /// Monotonic scene-mutation counter: bumped by every entity or scene
    /// mutation, never by frame execution alone. Serializes as the plain
    /// underlying number, so `/api/status` and `/api/scene` payloads keep
    /// their `"version": <n>` shape.
    version: SceneVersion,
    /// Fingerprint of the last host-initiated [`EditorSession::save_scene_file`]
    /// write, sample by sample. The hot-reload gate compares the watched file
    /// against it and swallows exactly the save's own mtime bump instead of
    /// rebuilding the world (fresh physics/audio) from the bytes just written.
    last_saved: Option<SavedFingerprint>,
    /// Scene-file sandbox roots for `save_scene`/`load_scene`: production
    /// code uses the workspace defaults, tests inject a temp dir.
    scene_roots: SceneRoots,
    /// Stable scene id of each live entity, assigned at spawn or load. Editor
    /// chrome has none: it never reaches the scene file.
    scene_ids: HashMap<Entity, String>,
    /// Reverse of [`Self::scene_ids`], used for parent links and overrides.
    id_entities: HashMap<String, Entity>,
    /// Allocator behind [`Self::assign_scene_id`]: O(1) amortized per id,
    /// rebuilt from `id_entities` after a despawn or snapshot restore so it
    /// never carries stale suffixes.
    id_allocator: ornis_assets::IdAllocator,
    /// Errors raised inside a frame (asset reloads): the host loop drains
    /// them after the tick and forwards them to the editor as events.
    pending_errors: Vec<String>,
    /// Warnings of the last save (lost attachment, possible skew), drained
    /// by the command handler that publishes them.
    pending_warnings: Vec<String>,
    /// Named resource header of the loaded scene file (`ext_resource`
    /// analogue). Kept so a save never drops authored references.
    scene_resources: Vec<ornis_assets::ResourceDesc>,
    /// Entities created by expanding a reference (`Model`, nested scenes):
    /// they replicate and render, but the file keeps only their container's
    /// component, so they are never saved themselves.
    instance_members: HashSet<Entity>,
    /// Instance reference of each container entity, written back on save.
    instance_descs: HashMap<Entity, ornis_assets::InstanceDesc>,
    /// Assets loaded by the load in progress: a failed load unloads them
    /// from the asset server before it is handed back.
    loaded_assets: Vec<ornis_assets::AssetId>,
    /// Prefab files read by the last load (canonical paths). The host
    /// watches them so an external edit re-expands the root scene. Only
    /// prefab `.ron` files: `Model` (`.glb`/`.gltf`) references load through
    /// the asset server and are not tracked by this watcher.
    reference_paths: Vec<PathBuf>,
    /// Authoritative world state captured when Play starts (PLAN §i, E4).
    /// Stop restores it in place so simulation mutations never leak back
    /// into Edit. `None` while in Edit; never written to disk.
    play_snapshot: Option<PlaySnapshot>,
}

/// Earth-surface gravity magnitude along −Y (m/s²).
const DEFAULT_GRAVITY_Y: f32 = -9.81;
/// Default procedural sphere sector count for editor placeholders.
const DEFAULT_SPHERE_SEGMENTS: u32 = 32;
/// Default procedural sphere stack count for editor placeholders.
const DEFAULT_SPHERE_RINGS: u32 = 24;

impl Default for EditorSession {
    fn default() -> Self {
        let mut world = GameWorld::new();
        let engine = world.engine_mut();
        let _ = engine.world_mut().insert(SceneEnvironment::default());
        install_physics(engine, Vec3::new(0.0, DEFAULT_GRAVITY_Y, 0.0));
        install_gameplay(engine);
        install_gameplay_physics_bridge(engine);
        // Editor viewport domain (PLAN §i, E0): marker lanes + skeleton
        // systems on the same authoritative world. The single install point
        // for every construction route (`new`/`Default` delegate here, and
        // `load_scene` rebuilds through `new`), so editor entities always
        // have their lanes and filters.
        install_editor(engine);
        // Authoritative gizmo handles: a layout system on the same world;
        // the replica does not install it (it receives handles via the
        // snapshot and positions them locally for its active mode).
        install_gizmo_authoring(engine);
        // Audio mirrors the showcase runtime: real output when a device
        // exists, silent otherwise; the bridge is a no-op without a host.
        if let Some(audio) = AudioPlugin::try_default() {
            audio.install(engine);
        }
        install_gameplay_audio_bridge(engine);
        // The mutation bus is the single write protocol for world
        // content: compute producers (scripting languages, tools)
        // register between frames and drain on `tick`; the built-in
        // editor below applies the same `Mutation` values synchronously.
        // An empty bus is one atomic counter plus an empty loop per frame.
        MutationPlugin::new().install(engine);
        // Object animation in the same DAG (after body poses): no-op
        // until an entity carries animation lanes.
        install_object_animation(engine);
        // Skeletal sampling + CPU skinning, same DAG position contract
        // (`anim_sample → skel_sample → skel_skin_cpu`): no-op until a
        // glTF load wires skeletal lanes.
        install_skeletal_animation(engine);
        // Skeletal lanes ride the same store (samplers read them when
        // present): registered up front like the hot lanes, so glTF wiring
        // only inserts. `AnimPlayer`/`AnimClip` are already covered by
        // `install_object_animation`.
        if let Some(store) = engine.world_mut().store_mut() {
            ensure_anim_lanes(store);
        }
        // Play/edit mode (PLAN §i, E4): simulation systems run only in
        // Play; editor chrome (selection/gizmo) runs only outside Play.
        // Installed last so every registered system exists to be gated.
        crate::mode_gating::install_editor_mode_gating(engine);
        Self {
            world,
            alive: Vec::new(),
            scene_name: "scene".into(),
            // No file behind a fresh session: a save is not a migration.
            loaded_format: ornis_assets::SCENE_FORMAT_V1,
            loaded_path: None,
            lights_from_components: false,
            version: SceneVersion::ZERO,
            last_saved: None,
            scene_roots: SceneRoots::workspace_defaults(),
            scene_ids: HashMap::new(),
            id_entities: HashMap::new(),
            id_allocator: ornis_assets::IdAllocator::new(),
            pending_errors: Vec::new(),
            pending_warnings: Vec::new(),
            scene_resources: Vec::new(),
            instance_members: HashSet::new(),
            instance_descs: HashMap::new(),
            loaded_assets: Vec::new(),
            reference_paths: Vec::new(),
            play_snapshot: None,
        }
    }
}

impl EditorSession {
    /// An empty world with the default environment (default camera,
    /// no lights).
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes the errors raised inside the last tick (asset reloads) so the
    /// host can publish them as editor events.
    pub fn take_pending_errors(&mut self) -> Vec<String> {
        std::mem::take(&mut self.pending_errors)
    }

    /// Takes the warnings of the last save (lost attachment, possible skew).
    pub fn take_pending_warnings(&mut self) -> Vec<String> {
        std::mem::take(&mut self.pending_warnings)
    }

    /// Prefab files read by the last load (canonical paths): the host
    /// watches them so an external edit re-expands the root scene. Only
    /// prefab `.ron` files: `Model` (`.glb`/`.gltf`) references load through
    /// the asset server and are not tracked by this watcher.
    pub fn reference_paths(&self) -> &[PathBuf] {
        &self.reference_paths
    }

    /// Test seam: a session resolving scene paths against `roots` instead
    /// of the workspace defaults, so tests never touch the real
    /// `<workspace>/editor` or `<workspace>/assets` trees.
    #[cfg(test)]
    fn with_roots(roots: SceneRoots) -> Self {
        Self {
            scene_roots: roots,
            ..Self::new()
        }
    }

    /// Returns the shared logical world backing the editor facade.
    ///
    /// The editor keeps protocol metadata (`alive`, scene name and version)
    /// beside the world, but ECS components and singleton domain resources
    /// live in this single `ornis_core::World`.
    pub fn world(&self) -> &World {
        self.world.engine().world()
    }

    /// Returns the shared logical world for setup and command processing.
    pub fn world_mut(&mut self) -> &mut World {
        self.world.engine_mut().world_mut()
    }

    /// Monotonic scene-mutation counter: bumped by every entity or scene
    /// mutation, never by frame execution alone. Clients polling the
    /// `version` field of `/api/status` or `/api/scene` observe it as a
    /// plain JSON number.
    pub fn version(&self) -> SceneVersion {
        self.version
    }

    /// Current play/edit mode (PLAN §i, E4). The session starts in Edit:
    /// simulation is frozen and editor chrome (selection/gizmo/grid) runs.
    /// The schedule run-conditions installed at construction read this
    /// resource each frame, so flipping it gates whole system sets.
    #[must_use]
    pub fn mode(&self) -> EditorMode {
        self.world()
            .resources()
            .get::<EditorMode>()
            .copied()
            .unwrap_or_default()
    }

    /// Writes the mode resource the run-conditions read.
    fn set_mode_resource(&mut self, mode: EditorMode) {
        self.world_mut().resources_mut().insert(mode);
    }

    /// Enter Play, or resume from Paused. On the Edit→Play edge the
    /// authoritative world is captured in memory (never on disk) so
    /// [`Self::stop`] can restore it; simulation systems start ticking.
    /// A no-op in Play (no version bump, no spurious snapshot publish).
    pub fn play(&mut self) {
        if self.mode().is_play() {
            return;
        }
        if self.mode().is_edit() {
            // The snapshot carries the world poses the save path re-anchors
            // children with; refresh them once so an edit without a following
            // tick is not captured stale.
            if let Some(store) = self.store_mut() {
                ornis_core::hierarchy::propagate_transforms(store);
            }
            if let Some(store) = self.store() {
                let resources = self.world().resources();
                self.play_snapshot = Some(PlaySnapshot {
                    store: store.clone(),
                    alive: self.alive.clone(),
                    scene_name: self.scene_name.clone(),
                    environment: self.environment().cloned().unwrap_or_default(),
                    lights_from_components: self.lights_from_components,
                    scene_resources: self.scene_resources.clone(),
                    instance_members: self.instance_members.clone(),
                    instance_descs: self.instance_descs.clone(),
                    reference_paths: self.reference_paths.clone(),
                    scene_ids: self.scene_ids.clone(),
                    id_entities: self.id_entities.clone(),
                    time: resources.get::<Time>().copied().unwrap_or_default(),
                    fixed_time: resources.get::<FixedTime>().copied().unwrap_or_default(),
                });
            }
        }
        self.set_mode_resource(EditorMode::Play);
        self.version.bump();
    }

    /// Freeze simulation while keeping selection/inspector live
    /// (Play→Paused). A no-op outside Play.
    pub fn pause(&mut self) {
        if self.mode().is_play() {
            self.set_mode_resource(EditorMode::Paused);
            self.version.bump();
        }
    }

    /// Stop: restore the world captured at Play start and return to Edit,
    /// discarding every simulation mutation made during Play. A no-op in
    /// Edit. The restore swaps the snapshot back in place — entity handles
    /// survive and no file is touched. `Time` and `FixedTime` rewind to their
    /// Play-start readings, so the next Play starts on the same clocks as
    /// the first one.
    pub fn stop(&mut self) {
        if self.mode().is_edit() {
            return;
        }
        if let Some(snapshot) = self.play_snapshot.take() {
            restore_play_snapshot(self, snapshot);
        }
        self.set_mode_resource(EditorMode::Edit);
        self.version.bump();
    }

    /// Advances the editor's domain schedule by one deterministic step.
    ///
    /// Legacy `f32` pin for tests: delegates to [`EditorSession::tick_secs`].
    /// Test call sites keep passing the constant `1.0 / 60.0` step so frame
    /// counts stay reproducible; production loops pass a measured
    /// [`clamp_frame_dt`] delta through `tick_secs` instead.
    pub fn tick(&mut self, delta_seconds: f32) -> bool {
        self.tick_secs(Seconds::new(delta_seconds)).changed()
    }

    /// Advances the editor's domain schedule by one frame.
    ///
    /// Asset reloads queued via `request_reload` replace the world first;
    /// physics is intentionally opt-in per component: only entities with a
    /// `RigidBody` lane entry participate. The delta is forwarded as-is to
    /// `GameWorld::frame_secs`, whose engine runs a bounded fixed
    /// accumulator (1/60 s steps, at most 8 per frame, excess hitch time
    /// dropped) followed by the once-per-frame schedule — so a measured
    /// wall-clock delta stays stable and a constant test delta stays
    /// deterministic. Returns [`TickOutcome::Changed`] when anything changed
    /// and the caller should publish a fresh scene snapshot.
    pub fn tick_secs(&mut self, delta: Seconds) -> TickOutcome {
        // Asset reloads replace the whole world (fresh engine included),
        // so they run before the frame — never on a discarded world.
        let assets_changed = self.drain_assets();
        let _ = self.world.frame_secs(delta);
        let changed = self
            .world
            .engine_mut()
            .world_mut()
            .resources_mut()
            .get_mut::<Mutex<PhysicsRuntime>>()
            .map(|runtime| {
                runtime
                    .get_mut()
                    .unwrap_or_else(|e| e.into_inner())
                    .take_changed()
            })
            .unwrap_or(false);
        let applied = self.drain_mutations();
        if changed || applied > 0 {
            self.version.bump();
        }
        if changed || applied > 0 || assets_changed {
            TickOutcome::Changed
        } else {
            TickOutcome::Unchanged
        }
    }

    /// Applies asset-server reloads queued via `request_reload`, in id
    /// order through the normal replace path ([`EditorSession::load_scene`]).
    /// Second input channel next to [`EditorSession::drain_mutations`]:
    /// file changes arrive here after the watcher re-reads them, and
    /// programmatic hosts mark dirty assets directly. Returns true when
    /// the world was replaced.
    fn drain_assets(&mut self) -> bool {
        let dirty = self.world.assets_mut().take_dirty();
        if dirty.is_empty() {
            return false;
        }
        // A reload re-reads the same file: its identity (and therefore the
        // Save-As migration bookkeeping) does not change.
        let loaded_path = self.loaded_path.clone();
        let mut changed = false;
        for id in dirty {
            let scene = self.world.assets().get_scene(id).cloned();
            if let Some(scene) = scene {
                match self.load_scene_checked(scene) {
                    Ok(_) => changed = true,
                    Err(error) => {
                        // No event channel on the tick path: queue the cause
                        // for the host loop to publish.
                        eprintln!("asset reload: {error}");
                        self.pending_errors.push(format!("asset reload: {error}"));
                    }
                }
            }
        }
        if changed {
            self.loaded_path = loaded_path;
        }
        changed
    }

    /// Drains producer mutations queued by `mutation_tick` and writes them
    /// into the store through [`REGISTRY`]; returns writes performed.
    /// Sequential borrows (drain, then write) keep the bus lock clear of
    /// the store borrow.
    fn drain_mutations(&mut self) -> usize {
        let pending: Vec<Mutation> = self
            .mutation_bus()
            .map(|bus| bus.drain())
            .unwrap_or_default();
        if pending.is_empty() {
            return 0;
        }
        let Some(store) = self.world.engine_mut().world_mut().store_mut() else {
            return 0;
        };
        apply_mutations(store, &REGISTRY, &pending).applied()
    }

    /// The single write protocol for world content: compute producers
    /// attach here between frames, and custom editors drive the same bus
    /// the frame tick drains.
    fn mutation_bus(&self) -> Option<&MutationBus> {
        self.world.engine().world().resources().get::<MutationBus>()
    }

    fn store(&self) -> Option<&SmartStore> {
        self.world.engine().world().store()
    }

    fn store_mut(&mut self) -> Option<&mut SmartStore> {
        self.world.engine_mut().world_mut().store_mut()
    }

    fn environment(&self) -> Option<&SceneEnvironment> {
        self.world
            .engine()
            .world()
            .resources()
            .get::<SceneEnvironment>()
    }

    fn environment_mut(&mut self) -> Option<&mut SceneEnvironment> {
        self.world
            .engine_mut()
            .world_mut()
            .resources_mut()
            .get_mut::<SceneEnvironment>()
    }

    /// Number of currently alive entities.
    pub fn entity_count(&self) -> usize {
        self.alive.len()
    }

    /// Spawn with default components: gray dielectric sphere (r=1) at origin.
    pub fn spawn(&mut self, name: Option<String>) -> Entity {
        self.spawn_with(
            name,
            default_transform(),
            default_mesh(),
            default_material(),
        )
    }

    /// Spawn an entity with explicit components and an optional name
    /// (defaults to "Entity \<id\>"); bumps the version counter.
    pub fn spawn_with(
        &mut self,
        name: Option<String>,
        transform: TransformDesc,
        mesh: MeshDesc,
        material: MaterialDesc,
    ) -> Entity {
        let physics_body = ornis_physics::colliders::body_for(&transform, &mesh, None, 0.0);
        let Some(store) = self.store() else {
            return Entity::new(0);
        };
        let entity = store.create_entity();
        self.alive.push(entity);
        let name = name.unwrap_or_else(|| default_entity_name(entity));
        // The id follows the name at spawn and then stays put across renames.
        let id = ornis_assets::scene_id_from_name(&name);
        self.assign_scene_id(entity, Some(&id));
        let Some(store) = self.store_mut() else {
            return entity;
        };
        store.insert(entity, Name(name));
        store.insert(entity, transform.clone());
        crate::insert_flat_pose(store, entity, &transform);
        store.insert(entity, mesh);
        store.insert(entity, material);
        // A broken collider (`Err`) spawns without a body, like the
        // no-recipe (`Ok(None)`) case — transport never invents colliders.
        if let Ok(Some(body)) = physics_body {
            store.insert(entity, body);
        }
        self.version.bump();
        entity
    }

    /// Give an entity a stable scene id, using the authored id when the
    /// loader supplies one. Collisions get a numeric suffix; the reverse map
    /// is what makes parent links and instance overrides survive a save.
    fn assign_scene_id(&mut self, entity: Entity, requested: Option<&str>) -> String {
        // Keep the requested id verbatim (member ids are prefixed with `/`):
        // only a collision gets a numeric suffix. No persistent counter, so
        // the same world state always yields the same ids.
        let base = match requested.filter(|id| !id.is_empty()) {
            Some(requested) => requested.to_owned(),
            None => "entity".to_owned(),
        };
        let id = self.id_allocator.claim(&base);
        self.id_entities.insert(id.clone(), entity);
        self.scene_ids.insert(entity, id.clone());
        id
    }

    /// Creates the full gizmo handle set (both spaces, all modes) around
    /// the current selection. Returns whether anything was created.
    ///
    /// Handles are ordinary [`EditorOnly`] entities: they replicate through
    /// `/api/scene`, never save (`to_scene` filters chrome) and have no
    /// physics body. The layout system positions them each frame.
    fn ensure_gizmo_handles(&mut self) -> bool {
        let present = self.store().is_some_and(|store| {
            store
                .read_lane::<GizmoHandle>()
                .is_some_and(|lane| !lane.entities.is_empty())
        });
        if present {
            return false;
        }
        let Some(store) = self.store_mut() else {
            return false;
        };
        let mut created = Vec::new();
        for handle in GizmoHandle::all() {
            let entity = store.create_entity();
            store.insert(entity, Name(gizmo_name(handle)));
            store.insert(entity, gizmo_hidden_transform());
            // The replica draws one shared sphere for every instance and
            // folds the radius into the model scale; a sphere desc keeps the
            // pick volume identical to what the user sees (a box desc would
            // pick at half the rendered extents).
            store.insert(
                entity,
                MeshDesc::Sphere {
                    radius: PositiveF32::expect_valid(1.0),
                    segments: GIZMO_SEGMENTS,
                    rings: GIZMO_RINGS,
                },
            );
            store.insert(entity, gizmo_material(handle.axis));
            store.insert(entity, EditorOnly);
            store.insert(entity, handle);
            created.push(entity);
        }
        self.alive.extend(created);
        true
    }

    /// Removes every gizmo handle. Returns whether anything was removed.
    fn clear_gizmo_handles(&mut self) -> bool {
        let Some(store) = self.store() else {
            return false;
        };
        let handles: Vec<Entity> = store
            .read_lane::<GizmoHandle>()
            .map(|lane| lane.entities.clone())
            .unwrap_or_default();
        if handles.is_empty() {
            return false;
        }
        if let Some(store) = self.store_mut() {
            for entity in &handles {
                if store.is_alive(*entity) {
                    store.destroy_entity(*entity);
                }
            }
        }
        self.alive.retain(|entity| !handles.contains(entity));
        true
    }

    /// Despawn by id/generation. Returns the entity if it was alive.
    pub fn despawn(&mut self, id: u32, generation: u32) -> Option<Entity> {
        let entity = Entity::new_with_gen(id, generation);
        let was_selected = self.store().is_some_and(|store| {
            store
                .read_lane::<Selected>()
                .is_some_and(|lane| lane.contains(entity))
        });
        {
            let store = self.store()?;
            if !store.is_alive(entity) {
                return None;
            }
            ornis_core::despawn_recursive(store, entity);
        }
        if was_selected {
            self.clear_gizmo_handles();
        }
        let still_alive: Vec<Entity> = {
            let store = self.store();
            self.alive
                .iter()
                .copied()
                .filter(|entity| store.is_some_and(|store| store.is_alive(*entity)))
                .collect()
        };
        self.alive = still_alive;
        let alive: HashSet<Entity> = self.alive.iter().copied().collect();
        self.scene_ids.retain(|entity, _| alive.contains(entity));
        self.id_entities.retain(|_, entity| alive.contains(entity));
        self.instance_members
            .retain(|entity| alive.contains(entity));
        self.instance_descs
            .retain(|entity, _| alive.contains(entity));
        // The allocator mirrors `id_entities`: rebuild after removals so it
        // hands out the smallest free suffix again.
        self.id_allocator =
            ornis_assets::IdAllocator::with_existing(self.id_entities.keys().cloned());
        // A despawned light/camera must leave the environment too, or the
        // next load resurrects it from the root list.
        refresh_environment_from_components(self);
        self.version.bump();
        Some(entity)
    }

    /// Display name of `entity`, if alive and named.
    pub fn name_of(&self, entity: Entity) -> Option<String> {
        self.store()
            .and_then(|store| store.read_lane::<Name>())
            .and_then(|lane| lane.get(entity).map(|name| name.0.clone()))
    }

    /// Snapshot the world as a [`Scene`]: every alive entity becomes an
    /// [`EntityDesc`] (missing components fall back to the spawn defaults),
    /// lights/camera/ambient come from the environment resource.
    /// Refreshes the hierarchy poses first: a caller may have edited a
    /// transform without a following tick, and the save path re-anchors
    /// children from `GlobalTransform`. In Play the world is not touched
    /// (the save uses the Play snapshot).
    pub fn to_scene(&mut self) -> Scene {
        if self.mode().is_edit()
            && let Some(store) = self.store_mut()
        {
            ornis_core::hierarchy::propagate_transforms(store);
        }
        let (scene, warnings) = to_scene_report(self);
        // Every caller sees the projection warnings, not only the save command.
        self.pending_warnings.extend(warnings);
        scene
    }

    /// Replace the world with `scene`: each `EntityDesc` becomes an entity,
    /// lights/camera/ambient replace the environment resource. The version
    /// stays monotonic (`max(loaded entity count, old version + 1)`) so
    /// clients polling `version` always observe the replacement.
    ///
    /// Infallible convenience wrapper: an invalid scene leaves the world
    /// untouched and returns 0. Callers that must report the cause (file
    /// loads, hot-reload) use [`Self::load_scene_checked`].
    pub fn load_scene(&mut self, scene: Scene) -> usize {
        match self.load_scene_checked(scene) {
            Ok(count) => count,
            Err(error) => {
                eprintln!("scene load failed: {error}");
                0
            }
        }
    }

    /// Parses every component of `scene` into its type-erased payload after
    /// validating instances, resources, ids, hierarchy and registry names.
    /// Nothing is written to the world here.
    fn prepare_scene(&self, scene: &Scene) -> Result<PreparedScene, SceneLoadError> {
        // Resource paths are workspace-relative and obey the same sandbox
        // as the scene itself on every load path (file, hot-reload, RON).
        for resource in &scene.resources {
            ScenePath::resolve(&self.scene_roots, &resource.path).map_err(|error| {
                SceneLoadError::new(format!("resource '{}': {error}", resource.id))
            })?;
        }
        // Instances, ids, hierarchy and component payloads are shared with
        // the runtime loader (`GameWorld`).
        let (ids, components) = crate::components::prepare_scene_components(
            scene,
            crate::components::ReferencePolicy::Expand,
        )?;
        // Model and instance references are file reads at apply time: same
        // sandbox for every referenced path. Parsed once here, so the apply
        // path never re-reads the JSON.
        let mut models = Vec::new();
        let mut instances = Vec::new();
        for (entity, id) in scene.entities.iter().zip(&ids) {
            if let Some(model) = component_from_json::<ornis_assets::ModelRef>(
                &entity.components,
                ornis_assets::ModelRef::NAME,
            ) {
                check_reference_path(&self.scene_roots, "model", &model.path)?;
                models.push((id.clone(), model));
            }
            if let Some(instance) = &entity.instance {
                check_reference_path(&self.scene_roots, "instance", &instance.scene)?;
                instances.push((id.clone(), instance.clone()));
            }
        }
        Ok(PreparedScene {
            ids,
            components,
            models,
            instances,
        })
    }

    /// Fallible scene replacement: every component payload and parent link is
    /// validated before the live world is touched. This is the path used by
    /// file loads and hot-reload; an unknown component name or malformed value
    /// is an error naming the entity and leaves the world unchanged.
    ///
    /// Returns the number of top-level entities of the scene; expanded
    /// instance/model members live in the world (`alive`) but are not
    /// counted.
    ///
    /// # Errors
    ///
    /// [`SceneLoadError`] for a cycle, a dangling parent, an unknown
    /// component or a value that does not match the registered schema.
    pub fn load_scene_checked(&mut self, scene: Scene) -> Result<usize, SceneLoadError> {
        let prepared = self.prepare_scene(&scene)?;
        self.apply_scene(scene, prepared, None)
    }

    /// Writes an already prepared scene into a fresh world and swaps it in
    /// (atomic: the live world is only replaced at the end). `source` is the
    /// file the scene came from, when the load was a file load: a failed
    /// reload of the current source keeps the prefabs it touched watched.
    fn apply_scene(
        &mut self,
        scene: Scene,
        prepared: PreparedScene,
        source: Option<&Path>,
    ) -> Result<usize, SceneLoadError> {
        let mut fresh = EditorSession::new();
        fresh.scene_roots = self.scene_roots.clone();
        // Model references load assets while expanding, so the surviving
        // AssetServer (the session's registry) moves into the fresh world
        // *before* the expansion; a failure moves it back untouched.
        *fresh.world.assets_mut() = std::mem::take(self.world.assets_mut());
        match apply_scene_into(&mut fresh, scene, prepared, self.version.bumped()) {
            Ok(count) => {
                fresh.loaded_assets.clear();
                fresh.last_saved = self.last_saved.take();
                // Swap in the fresh session. Carried over explicitly: the
                // asset registry and the self-save fingerprint (they describe
                // files, not entities). Reset on purpose: play mode and the
                // Play snapshot, selection and gizmo chrome, queued reload
                // errors, the loaded-format bookkeeping (re-derived from the
                // scene; the source path is set by the file caller) and the
                // whole store/schedule state of the old world.
                *self = fresh;
                Ok(count)
            }
            Err(error) => {
                // Hand the registry back without what this attempt loaded:
                // retrying a broken scene must not pile assets up. Deduped:
                // one asset can be referenced several times.
                let loaded: HashSet<_> = fresh.loaded_assets.drain(..).collect();
                for id in loaded {
                    fresh.world.assets_mut().unload_id(id);
                }
                // A failed reload of the *current* source keeps the prefabs
                // it touched watched: fixing the broken file must trigger
                // another reload. A failed load of another scene must not
                // steal the watchers of the live world (its prefabs would
                // reload the wrong file), so the old set stays.
                let same_source = source.is_some_and(|source| {
                    self.loaded_path
                        .as_deref()
                        .is_some_and(|loaded| same_file(loaded, source))
                });
                if same_source {
                    self.reference_paths = fresh.reference_paths;
                }
                *self.world.assets_mut() = std::mem::take(fresh.world.assets_mut());
                Err(error)
            }
        }
    }
}

/// Builds the replacement world for `scene` (everything but the final swap
/// and the asset-server hand-over, see [`EditorSession::apply_scene`]).
fn apply_scene_into(
    fresh: &mut EditorSession,
    scene: Scene,
    prepared: PreparedScene,
    version: SceneVersion,
) -> Result<usize, SceneLoadError> {
    let PreparedScene {
        ids,
        components,
        models,
        instances,
    } = prepared;
    let count = scene.entities.len();
    let by_id = spawn_top_level_entities(fresh, &scene, &ids, components)?;
    link_top_level_parents(fresh, &scene, &ids, &by_id)?;
    // Scene instances and model references expand into the world: the
    // container keeps its component/reference on disk, the spawned
    // entities become members (they are never saved).
    let expanded_members = expand_scene_references(fresh, &ids, &by_id, models, instances)?;
    // Attachments recorded at save time are restored once the members exist:
    // the file's `parent` is only the nearest saved ancestor.
    restore_attachments(fresh, &scene, &ids, &by_id)?;
    build_scene_bodies(fresh, &ids, &by_id, &expanded_members);
    let lights_from_components = scene
        .entities
        .iter()
        .any(|entity| entity.components.contains_key("Light"));
    if let Some(env) = fresh.environment_mut() {
        *env = SceneEnvironment {
            lights: scene.lights,
            camera: scene.camera,
            ambient: scene.ambient,
        };
    }
    fresh.loaded_format = scene.format;
    fresh.loaded_path = None;
    fresh.lights_from_components = lights_from_components;
    fresh.scene_resources = scene.resources.clone();
    fresh.scene_name = scene.name;
    fresh.version = fresh.version.max(version);
    Ok(count)
}

/// Spawns the scene's own entities in file order.
fn spawn_top_level_entities(
    fresh: &mut EditorSession,
    scene: &Scene,
    ids: &[String],
    components: Vec<crate::components::ParsedComponents>,
) -> Result<HashMap<String, Entity>, SceneLoadError> {
    let legacy = scene.format == ornis_assets::SCENE_FORMAT_LEGACY;
    let mut by_id = HashMap::with_capacity(ids.len());
    for ((desc, id), components) in scene.entities.iter().zip(ids).zip(components) {
        let entity = spawn_scene_entity(fresh, desc, id, components, legacy)?;
        by_id.insert(id.clone(), entity);
    }
    Ok(by_id)
}

/// Spawn handle of a resolved scene id (every id was spawned before linking).
fn spawn_handle<'a>(
    by_id: &'a HashMap<String, Entity>,
    id: &str,
) -> Result<&'a Entity, SceneLoadError> {
    by_id
        .get(id)
        .ok_or_else(|| SceneLoadError::new(format!("entity '{id}': missing spawn handle")))
}

/// Links the scene's own parent ids through the shared hierarchy helper
/// (raw `ChildOf` inserts would leave `Children` stale).
fn link_top_level_parents(
    fresh: &mut EditorSession,
    scene: &Scene,
    ids: &[String],
    by_id: &HashMap<String, Entity>,
) -> Result<(), SceneLoadError> {
    for (desc, id) in scene.entities.iter().zip(ids) {
        let Some(parent_id) = desc.parent_id() else {
            continue;
        };
        let child = *spawn_handle(by_id, id)?;
        let Some(&parent) = by_id.get(parent_id) else {
            return Err(SceneLoadError::new(format!(
                "entity '{id}': dangling parent '{parent_id}'"
            )));
        };
        if let Some(store) = fresh.store_mut() {
            set_parent(store, child, parent)
                .map_err(|error| SceneLoadError::new(format!("entity '{id}': {error}")))?;
        }
    }
    Ok(())
}

/// Re-parents entities whose file entry carries `attach` to the expanded
/// member they were attached to (the `parent` field only names the nearest
/// saved ancestor). A missing target is an error: the file promises a link
/// that cannot be restored.
fn restore_attachments(
    fresh: &mut EditorSession,
    scene: &Scene,
    ids: &[String],
    by_id: &HashMap<String, Entity>,
) -> Result<(), SceneLoadError> {
    for (desc, id) in scene.entities.iter().zip(ids) {
        let Some(attach) = desc.attach.as_deref() else {
            continue;
        };
        let child = *spawn_handle(by_id, id)?;
        let Some(&target) = fresh.id_entities.get(attach) else {
            return Err(SceneLoadError::new(format!(
                "entity '{}': attached to unknown member '{attach}'",
                desc.id.as_deref().unwrap_or(&desc.name)
            )));
        };
        if let Some(store) = fresh.store_mut() {
            set_parent(store, child, target).map_err(|error| {
                SceneLoadError::new(format!(
                    "entity '{}': {error}",
                    desc.id.as_deref().unwrap_or(&desc.name)
                ))
            })?;
        }
    }
    Ok(())
}

/// Expands the `instance` and `Model` references of the loaded scene and
/// returns the member entities (instance members are recorded on the
/// session, so a save keeps their container's reference only).
fn expand_scene_references(
    fresh: &mut EditorSession,
    ids: &[String],
    by_id: &HashMap<String, Entity>,
    models: Vec<(String, ornis_assets::ModelRef)>,
    instances: Vec<(String, ornis_assets::InstanceDesc)>,
) -> Result<Vec<Entity>, SceneLoadError> {
    let mut expander = Expander::new();
    let mut models: HashMap<String, ornis_assets::ModelRef> = models.into_iter().collect();
    let mut instances: HashMap<String, ornis_assets::InstanceDesc> =
        instances.into_iter().collect();
    let round = ReferenceRound {
        fresh,
        ids,
        by_id,
        models: &mut models,
        instances: &mut instances,
        expander: &mut expander,
        members: Vec::new(),
    };
    let expanded = round.expand();
    // Every prefab touched by this load (parsed or not): the host watches
    // them, so an edit re-expands the root scene. Written even on the error
    // path (the caller keeps it for a reload of the current source) so fixing
    // a broken prefab triggers reload.
    fresh.reference_paths = expander.visited.into_iter().collect();
    expanded
}

/// Mutable state of one expansion pass over the scene's reference containers.
struct ReferenceRound<'a> {
    /// World under construction; instances record their members here.
    fresh: &'a mut EditorSession,
    /// Container ids in file order.
    ids: &'a [String],
    /// Entity of each authored id.
    by_id: &'a HashMap<String, Entity>,
    /// Model references left to expand, keyed by container id.
    models: &'a mut HashMap<String, ornis_assets::ModelRef>,
    /// Instance references left to expand, keyed by container id.
    instances: &'a mut HashMap<String, ornis_assets::InstanceDesc>,
    /// Shared prefab cache, budget and visited set.
    expander: &'a mut Expander,
    /// Member entities spawned so far.
    members: Vec<Entity>,
}

impl ReferenceRound<'_> {
    /// Expands every reference container of the round, in file order (not
    /// "all instances, then all models"): spawn order, budget consumption and
    /// which reference hits the limit first must not depend on the kind.
    fn expand(mut self) -> Result<Vec<Entity>, SceneLoadError> {
        for id in self.ids {
            let container = *spawn_handle(self.by_id, id)?;
            if let Some(instance) = self.instances.remove(id) {
                let spawned = expand_instance(
                    &mut *self.fresh,
                    container,
                    &instance,
                    &mut *self.expander,
                    0,
                )?;
                self.members.extend(spawned.iter().copied());
                self.fresh.instance_members.extend(spawned);
                self.fresh.instance_descs.insert(container, instance);
            }
            if let Some(model) = self.models.remove(id) {
                let spawned = spawn_model_reference(
                    &mut *self.fresh,
                    container,
                    &model.path,
                    &mut self.expander.budget,
                )?;
                self.fresh.instance_members.extend(spawned.iter().copied());
                // glTF members carry no authored colliders today (the
                // container does), but they follow the same member rules as
                // instances.
                self.members.extend(spawned);
            }
        }
        Ok(self.members)
    }
}

/// Propagates the loaded poses once, then builds the solver bodies: file
/// order first (the solver's iteration order must not depend on a hash
/// seed), then explicit collider/body authored on instance members.
fn build_scene_bodies(
    fresh: &mut EditorSession,
    ids: &[String],
    by_id: &HashMap<String, Entity>,
    members: &[Entity],
) {
    let Some(store) = fresh.store_mut() else {
        return;
    };
    ornis_core::hierarchy::propagate_transforms(store);
    for id in ids {
        if let Some(&entity) = by_id.get(id) {
            build_scene_body(store, entity);
        }
    }
    for entity in members {
        let authored = store
            .read_lane::<ColliderDesc>()
            .is_some_and(|lane| lane.contains(*entity))
            || store
                .read_lane::<BodyDesc>()
                .is_some_and(|lane| lane.contains(*entity));
        if authored {
            build_scene_body(store, *entity);
        }
    }
}

impl EditorSession {
    /// Parse a RON scene and load it (replacing the world, see
    /// [`EditorSession::load_scene`]). An invalid RON string leaves the world
    /// untouched. Parsing goes through the asset server so the source is
    /// retained for round-trips.
    ///
    /// # Errors
    ///
    /// [`SceneLoadError`] when the text is not a valid scene; the world is
    /// untouched.
    pub fn load_scene_ron(&mut self, ron_str: &str) -> Result<usize, ornis_assets::SceneLoadError> {
        let id = self.world.assets_mut().load_scene_ron(ron_str)?;
        let Some(scene) = self.world.assets().get_scene(id).cloned() else {
            return Ok(0);
        };
        match self.load_scene_checked(scene) {
            Ok(count) => Ok(count),
            // A scene that passed the RON parse but not the semantic check
            // leaves no registration behind.
            Err(error) => {
                self.world.assets_mut().unload_id(id);
                Err(error)
            }
        }
    }

    /// Serialize the world to RON and write it to `path` **atomically**
    /// (sibling `*.tmp` file + rename): a crash or I/O error mid-write can
    /// never leave a truncated scene file behind. The world is not mutated.
    ///
    /// In Play/Paused the live world is simulating, so this persists the
    /// authoritative scene captured at Play start (the same snapshot Stop
    /// restores), never the fallen simulation state. In Edit it saves the
    /// live world.
    ///
    /// On success the file's `(mtime, size)` fingerprint is remembered in
    /// `last_saved`: the next hot-reload poll compares the watched file
    /// against it and swallows the save's own mtime bump instead of
    /// rebuilding the world from the bytes just written. Invariant: only an
    /// actually different file (external edit) may trigger a reload — a
    /// matching fingerprint is consumed one-shot by the reload gate (see
    /// `reload_watched_scene`), so a later external edit still reloads.
    ///
    /// # Errors
    ///
    /// [`SceneFileError`] when the world does not serialize or the atomic
    /// write fails; the previous scene file (if any) stays intact.
    ///
    /// The `path` is a validated [`ScenePath`]: only files inside
    /// `<workspace>/assets` or `<workspace>/editor` can be named — the type,
    /// not a runtime check at the call site, enforces the sandbox (the HTTP
    /// backend and `EditorSession::scene_path` resolve user input into it).
    pub fn save_scene_file(&mut self, path: &ScenePath) -> Result<(), SceneFileError> {
        let resolved = path.as_path();
        let source = self.loaded_path.clone();
        // The save reads `GlobalTransform` when re-anchoring children of
        // skipped parents: refresh it first so an edit without a following
        // tick still saves consistent poses. In Play the scene comes from the
        // Play-start snapshot (already propagated there), and a save must not
        // touch the simulating world.
        if self.mode().is_edit()
            && let Some(store) = self.store_mut()
        {
            ornis_core::hierarchy::propagate_transforms(store);
        }
        let (mut scene, warnings) = match self.play_snapshot.as_ref() {
            Some(snapshot) if !self.mode().is_edit() => snapshot_to_scene(snapshot),
            _ => to_scene_report(self),
        };
        // The command handler publishes these as `warning` events.
        self.pending_warnings.extend(warnings);
        // Saves always write the current format, even if the source file was
        // legacy; ids and component payloads were assigned on load.
        scene.promote_to_v1();
        // Last line of defense for the active-camera invariant: several
        // cameras are fine, several *active* ones are not (the loader would
        // reject the file). Whatever path set them, it must not reach disk.
        let active = scene
            .entities
            .iter()
            .filter(|entity| {
                entity
                    .components
                    .get("Camera")
                    .and_then(|value| serde_json::from_value::<CameraDesc>(value.clone()).ok())
                    .is_some_and(|camera| camera.active)
            })
            .count();
        if active > 1 {
            return Err(SceneFileError::Serialize(format!(
                "{active} Camera components are marked active; only one can be"
            )));
        }
        let ron = scene
            .to_ron()
            .map_err(|e| SceneFileError::Serialize(e.to_string()))?;
        // A legacy file is rewritten in place and the old format is not
        // readable by older binaries: keep the original as `.bak` (rewritten
        // on every migration, e.g. after a `git checkout` of the old file).
        if self.would_migrate(resolved) && resolved.exists() {
            let backup = backup_path(resolved);
            let original = fs::read_to_string(resolved).map_err(|e| SceneFileError::Read {
                path: resolved.display().to_string(),
                reason: e.to_string(),
            })?;
            atomic_write(&backup, &original)?;
        }
        atomic_write(resolved, &ron)?;
        // Rewriting the source (or the first save of a text-loaded scene)
        // makes format 1 the new on-disk state. A "Save As" elsewhere leaves
        // the still-legacy source flagged for its own next save.
        if source.as_deref().is_none_or(|source| source == resolved) {
            self.loaded_format = ornis_assets::SCENE_FORMAT_V1;
            self.loaded_path = Some(resolved.to_path_buf());
        }
        self.last_saved = Some(SavedFingerprint::capture(resolved));
        Ok(())
    }

    /// Writes a self-contained copy of `source` to `target`: instance and
    /// `Model` references are expanded, their entities written as ordinary
    /// ones and the references dropped, so the runtime loader accepts the
    /// result. The live world is untouched; returns the entity count.
    ///
    /// `target` must differ from `source` (canonical paths) and, unless
    /// `overwrite` is set, must not exist yet: a bake is a generated file and
    /// silently replacing an input or an unrelated scene is not recoverable.
    ///
    /// The source is read back from disk: unsaved editor edits are not part
    /// of a bake (save them first). [`Self::baked_scene`] projects the live
    /// world instead.
    ///
    /// # Errors
    ///
    /// [`SceneFileError`] when `source` cannot be loaded, `target` aliases
    /// the source or already exists without `overwrite`, or `target` cannot
    /// be written.
    pub fn bake_scene_file(
        &self,
        source: &ScenePath,
        target: &ScenePath,
        overwrite: bool,
    ) -> Result<usize, SceneFileError> {
        let source_path = source.as_path();
        let target_path = target.as_path();
        if same_file(source_path, target_path) {
            return Err(SceneFileError::SameSource {
                path: target_path.display().to_string(),
            });
        }
        if !overwrite && target_path.exists() {
            return Err(SceneFileError::TargetExists {
                path: target_path.display().to_string(),
            });
        }
        // A scratch session keeps the bake out of the live world. It is a
        // full editor session (the expansion path is the editor's), so the
        // install cost is paid once per bake; there is no lighter production
        // constructor (`with_roots` is a test seam).
        let mut scratch = EditorSession::new();
        scratch.scene_roots = self.scene_roots.clone();
        scratch.load_scene_file(source)?;
        let mut scene = scratch.baked_scene();
        scene.promote_to_v1();
        let ron = scene
            .to_ron()
            .map_err(|e| SceneFileError::Serialize(e.to_string()))?;
        atomic_write(target_path, &ron)?;
        Ok(scene.entities.len())
    }

    /// The world as a self-contained scene: reference-expanded entities are
    /// included as ordinary entities and their containers keep neither the
    /// `instance` nor the `Model` reference.
    pub fn baked_scene(&self) -> Scene {
        let (mut scene, _) = project_scene(self, Projection::Bake);
        for entity in &mut scene.entities {
            entity.instance = None;
            entity.components.remove(ornis_assets::ModelRef::NAME);
        }
        legalize_member_ids(&mut scene);
        mirror_environment(&mut scene);
        scene
    }

    /// Whether saving to `path` would rewrite a legacy file as format 1
    /// (same source file, or a text-loaded scene with no path).
    pub fn would_migrate(&self, path: &Path) -> bool {
        self.loaded_format == ornis_assets::SCENE_FORMAT_LEGACY
            && self
                .loaded_path
                .as_deref()
                .is_none_or(|source| source == path)
    }

    /// Read `path` and replace the world with its scene. `.ron` files go
    /// through the asset server (retained as sources); `.glb`/`.gltf`
    /// files load geometry + scalar materials through the same replace
    /// path, then wire skeletal/object animation clips (named skeletal
    /// playback, see `EditorSession::wire_gltf_animation`).
    /// Any error (missing file, invalid content) leaves the world untouched.
    ///
    /// # Errors
    ///
    /// [`SceneFileError`] when the file cannot be read or parsed; the
    /// world is untouched.
    ///
    /// Like [`EditorSession::save_scene_file`], the `path` is a validated
    /// [`ScenePath`] confined to `<workspace>/assets` or `<workspace>/editor`.
    pub fn load_scene_file(&mut self, path: &ScenePath) -> Result<usize, SceneFileError> {
        let resolved = path.as_path();
        let is_gltf = resolved
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("glb") || ext.eq_ignore_ascii_case("gltf"));
        if is_gltf {
            let id = self
                .world
                .assets_mut()
                .load_gltf_file(resolved)
                .map_err(|e| SceneFileError::Parse(e.to_string()))?;
            let Some(model) = self.world.assets().model(id).cloned() else {
                return Ok(0);
            };
            // The editor instantiates a flat scene (world TRS per primitive).
            // The retained model keeps the node tree for animation wiring.
            let scene = ornis_assets::scene_from_model(&model);
            let count = self.load_scene(scene);
            // `load_scene` moves the asset server onto the fresh world. The
            // cloned model is the node tree animation wiring reads.
            let added = self.wire_gltf_animation(&model);
            return Ok(count + added);
        }
        let ron = fs::read_to_string(resolved).map_err(|e| SceneFileError::Read {
            path: resolved.display().to_string(),
            reason: e.to_string(),
        })?;
        // Parse and validate once, before registering: a rejected file must
        // leave neither a world nor an asset-server entry behind. `apply_scene`
        // cannot fail after `prepare_scene` (same checks), so no rollback path
        // is needed.
        let scene = Scene::from_ron(&ron).map_err(|e| SceneFileError::Parse(e.to_string()))?;
        let prepared = self
            .prepare_scene(&scene)
            .map_err(|e| SceneFileError::Parse(e.to_string()))?;
        let count = self
            .apply_scene(scene.clone(), prepared, Some(resolved))
            .map_err(|e| SceneFileError::Parse(e.to_string()))?;
        // The swap at the end of `apply_scene` is what keeps the old world
        // intact on failure; this path only runs after it succeeded.
        self.loaded_path = Some(resolved.to_path_buf());
        // Register only after the world accepted the scene: a failed apply
        // never leaves a stale asset-server entry behind.
        self.world.assets_mut().load_scene(scene, Some(ron));
        Ok(count)
    }

    /// Wires animation from a retained glTF [`Model`](ornis_gltf::Model) into
    /// the live world (thin wrapper over
    /// [`wire_loaded_animation`](crate::anim_wiring::wire_loaded_animation)).
    ///
    /// Mesh entities are already spawned in primitive order (see
    /// [`scene_from_model`](ornis_assets::scene_from_model)), so
    /// `loaded.primitives` zips with the pre-wire [`EditorSession::alive`]
    /// prefix. The first primitive of a node wins in the node map.
    /// Skeletal clips land on an [`Animator`] on the first mesh
    /// entity (stand-in until a scene root is supplied). No skeletal
    /// cursor exists until `Animator::play`. Object players are inserted
    /// paused on the entities their tracks name. Created roots and
    /// playlists join `alive`.
    ///
    /// Returns the number of spawned animation entities (roots + playlists).
    fn wire_gltf_animation(&mut self, loaded: &ornis_gltf::Model) -> usize {
        if loaded.skins.is_empty() && loaded.skel_clips.is_empty() && loaded.anim_clips.is_empty() {
            return 0;
        }
        // Mesh-entity snapshot: `alive` grows below (roots + playlists), so
        // the primitive-order zip must pin the pre-wire prefix.
        let mesh_entities: Vec<Entity> = self.alive.clone();
        // First mesh entity of a node wins (flat spawn has no mesh-less nodes).
        let mut node_to_entity: HashMap<ornis_gltf::NodeIdx, Entity> = HashMap::new();
        for (primitive, entity) in loaded.primitives.iter().zip(mesh_entities.iter()) {
            node_to_entity.entry(primitive.node).or_insert(*entity);
        }
        let spawn = GltfSpawn {
            entities: mesh_entities,
            node_to_entity,
            scene_root: None,
        };
        let Some(store) = self.store_mut() else {
            return 0;
        };
        let wiring = wire_loaded_animation(store, loaded, &spawn);
        let added = wiring.added();
        for entity in wiring
            .roots
            .iter()
            .chain(wiring.skel_playlists.iter())
            .chain(wiring.anim_playlists.iter())
        {
            self.alive.push(*entity);
        }
        if added > 0 {
            self.version.bump();
        }
        added
    }

    /// Resolve a user-supplied scene `path` against this session's sandbox
    /// roots: the defense-in-depth check behind `save_scene`/`load_scene`
    /// (the HTTP backend already drops escaping paths fail-fast in
    /// `build_command`). `..` and absolute paths escaping
    /// `<workspace>/assets` or `<workspace>/editor` are a typed
    /// [`ScenePathError`], never a panic.
    ///
    /// Test-only shorthand: production paths flow through [`command_path`].
    #[cfg(test)]
    fn scene_path(&self, raw: &str) -> Result<ScenePath, ScenePathError> {
        ScenePath::resolve(&self.scene_roots, raw)
    }

    /// JSON snapshot for `GET /api/scene` (see the module docs for the contract).
    pub fn scene_json(&self) -> String {
        scene_json(self)
    }

    /// JSON payload for `GET /api/status` (cached by the HTTP server).
    pub fn status_json(&self) -> String {
        status_json(self)
    }

    /// Execute one command, emitting state and completion events through `ev_tx`.
    pub fn handle_command(&mut self, cmd: &UiCommand, ev_tx: &Sender<GameEvent>) {
        handle_command(self, cmd, ev_tx);
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// Snapshots and command handling — free functions over [`EditorSession`]
// ═══════════════════════════════════════════════════════════════════════════
// The bulk of the snapshot/command logic lives here, not in
// `impl EditorSession`, to keep the type's method count within the structural
// gate's thresholds; the public methods above are thin delegates.

/// Snapshot `world` as a [`Scene`]: every alive entity becomes an
/// [`EntityDesc`] with its stable id, parent link and a component map built
/// from the registry (missing render components fall back to the spawn
/// defaults), lights/camera/ambient come from the environment resource.
/// Entities are written roots-first, then subtrees in child order, so an
/// unchanged world saves byte-identically.
///
/// Editor chrome ([`EditorOnly`](ornis_editor::EditorOnly)) is excluded:
/// gizmos and selection proxies replicate through [`scene_json`] but must
/// never persist into the scene file. The check is the shared
/// [`is_editor_only`](ornis_editor::is_editor_only) predicate — the same
/// one physics sync-in uses.
/// [`to_scene`] plus the warnings of the projection: a child re-anchored
/// under a saved ancestor (its attachment is lost) or a possibly skewed pose.
fn to_scene_report(world: &EditorSession) -> (Scene, Vec<String>) {
    let (mut scene, warnings) = project_scene(world, Projection::Save);
    mirror_environment(&mut scene);
    (scene, warnings)
}

/// How [`project_scene`] treats reference-expanded entities.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Projection {
    /// A normal save: expanded members are left out and a child links to its
    /// nearest saved ancestor (the precise link travels as `attach`).
    Save,
    /// A **bake**: expanded members are written as ordinary entities and
    /// every entity keeps its direct parent (nothing is left to re-anchor).
    Bake,
}

impl Projection {
    /// Whether reference-expanded entities are part of the output.
    fn writes_members(self) -> bool {
        self == Self::Bake
    }
}

/// Projects the world into a scene file.
///
/// [`Projection::Bake`] writes reference-expanded entities too (the
/// reference is replaced by the entities it expanded into) and keeps direct
/// parent links instead of the nearest saved ancestor.
fn project_scene(world: &EditorSession, projection: Projection) -> (Scene, Vec<String>) {
    let mut warnings = Vec::new();
    let ids = scene_id_table(&world.scene_ids, &world.alive, |entity| {
        world.name_of(entity)
    });
    let entities = ordered_scene_entities(world)
        .into_iter()
        .filter(|entity| {
            (projection.writes_members() || !world.instance_members.contains(entity))
                && !world
                    .store()
                    .is_some_and(|store| is_editor_only(store, *entity))
        })
        .map(|e| entity_desc(world, e, &ids, &mut warnings, projection))
        .collect();
    let env = world.environment().cloned().unwrap_or_default();
    let scene = Scene {
        name: world.scene_name.clone(),
        entities,
        lights: env.lights,
        camera: env.camera,
        ambient: env.ambient,
        resources: world.scene_resources.clone(),
        ..Scene::default()
    };
    (scene, warnings)
}

/// Renames expanded member ids (`container/node`, `/` is reserved in files)
/// into a legal unique id and keeps every id reference consistent.
///
/// The reference-bearing fields of a scene are `EntityDesc::id`, `parent`,
/// `attach` and the `InstanceDesc::overrides` keys (`node_id.Component`).
/// Component payloads carry no entity ids: the registered components are
/// render/physics data, so a new id-bearing component must extend this
/// function. `Scene::resources` ids are a separate namespace (resource
/// references, not entity references) and are copied unchanged.
fn legalize_member_ids(scene: &mut Scene) {
    let mut allocator = ornis_assets::IdAllocator::new();
    // Plain ids first: a member's renamed id must not steal one of them.
    for entity in &scene.entities {
        if let Some(id) = &entity.id
            && !id.contains('/')
        {
            let _ = allocator.reserve(id);
        }
    }
    let mut rename: HashMap<String, String> = HashMap::new();
    for entity in &scene.entities {
        if let Some(id) = &entity.id
            && id.contains('/')
        {
            let renamed = allocator.claim(&id.replace('/', "-"));
            rename.insert(id.clone(), renamed);
        }
    }
    if rename.is_empty() {
        return;
    }
    for entity in &mut scene.entities {
        if let Some(id) = &mut entity.id
            && let Some(renamed) = rename.get(id)
        {
            *id = renamed.clone();
        }
        if let Some(parent) = &mut entity.parent
            && let Some(renamed) = rename.get(parent)
        {
            *parent = renamed.clone();
        }
        if let Some(attach) = &mut entity.attach
            && let Some(renamed) = rename.get(attach)
        {
            *attach = renamed.clone();
        }
        if let Some(instance) = &mut entity.instance {
            let overrides = std::mem::take(&mut instance.overrides);
            instance.overrides = overrides
                .into_iter()
                .map(|(key, value)| {
                    // `Component` (instance root) or `node_id.Component`; the
                    // node id itself may contain dots, so split at the last.
                    let renamed = key
                        .rsplit_once('.')
                        .and_then(|(node, component)| {
                            rename
                                .get(node)
                                .map(|renamed| format!("{renamed}.{component}"))
                        })
                        .unwrap_or(key);
                    (renamed, value)
                })
                .collect();
        }
    }
}

/// Mirrors `Light`/`Camera` components into the root lists so the next load
/// derives the same environment instead of resurrecting a stale one (root
/// lists are the compatibility fallback).
fn mirror_environment(scene: &mut Scene) {
    let component_lights: Vec<LightDesc> = scene
        .entities
        .iter()
        .filter_map(|entity| entity.components.get("Light").cloned())
        .filter_map(|value| match serde_json::from_value(value) {
            Ok(light) => Some(light),
            Err(error) => {
                // Never drop a light silently: the map stays on disk, the
                // root list keeps the previous environment, and the cause
                // is visible in the log.
                eprintln!("scene: Light component has no typed form: {error}");
                None
            }
        })
        .collect();
    if !component_lights.is_empty() {
        scene.lights = component_lights;
    }
    // The active camera mirrors the environment; with several cameras the
    // marked one wins, otherwise the first (same rule as the loader).
    let cameras: Vec<CameraDesc> = scene
        .entities
        .iter()
        .filter_map(|entity| entity.components.get("Camera").cloned())
        .filter_map(|value| match serde_json::from_value::<CameraDesc>(value) {
            Ok(camera) => Some(camera),
            Err(error) => {
                eprintln!("scene: Camera component has no typed form: {error}");
                None
            }
        })
        .collect();
    if let Some(camera) = cameras
        .iter()
        .find(|camera| camera.active)
        .or(cameras.first())
    {
        scene.camera = camera.clone();
    }
}

/// Entities in deterministic file order: roots first in `alive` order, then
/// each subtree in `Children` order. Chrome is still here; `to_scene` drops
/// it afterwards. Unknown/dangling links never drop an entity from the file.
fn ordered_scene_entities(world: &EditorSession) -> Vec<Entity> {
    let Some(store) = world.store() else {
        return world.alive.clone();
    };
    let children = store.read_lane::<ornis_core::hierarchy::Children>();
    let parents = store.read_lane::<ChildOf>();
    let mut visited = HashSet::new();
    let mut ordered = Vec::with_capacity(world.alive.len());
    let mut stack: Vec<Entity> = world
        .alive
        .iter()
        .copied()
        .filter(|entity| {
            parents
                .as_ref()
                .and_then(|lane| lane.get(*entity))
                .is_none()
        })
        .rev()
        .collect();
    while let Some(entity) = stack.pop() {
        if !visited.insert(entity) {
            continue;
        }
        ordered.push(entity);
        if let Some(kids) = children.as_ref().and_then(|lane| lane.get(entity)) {
            for kid in kids.0.iter().rev() {
                stack.push(*kid);
            }
        }
    }
    for &entity in &world.alive {
        if visited.insert(entity) {
            ordered.push(entity);
        }
    }
    ordered
}

/// A scene that passed every load check: resolved ids in file order and one
/// parsed component list per entity.
struct PreparedScene {
    ids: Vec<String>,
    components: Vec<crate::components::ParsedComponents>,
    /// Entities referencing a model, by scene id.
    models: Vec<(String, ornis_assets::ModelRef)>,
    /// Entities instancing another scene, by scene id.
    instances: Vec<(String, ornis_assets::InstanceDesc)>,
}

/// Spawn one entity from a normalized scene description. Components are
/// inserted through the registry (the same seam as `set_component`), so the
/// file and `/api/scene` cannot disagree about what an entity owns. The
/// solver body is *not* created here: it needs the propagated world pose
/// and is built by `build_scene_body` after parent links are applied.
fn spawn_scene_entity(
    session: &mut EditorSession,
    desc: &EntityDesc,
    id: &str,
    components: crate::components::ParsedComponents,
    legacy: bool,
) -> Result<Entity, SceneLoadError> {
    let Some(store) = session.store() else {
        return Err(SceneLoadError::new("editor world has no component store"));
    };
    let entity = store.create_entity();
    session.alive.push(entity);
    session.assign_scene_id(entity, Some(id));
    let Some(store) = session.store_mut() else {
        return Err(SceneLoadError::new("editor world has no component store"));
    };
    // The normalized render view is inserted directly only when the
    // component map does not carry the same value (no double insert).
    if !components.iter().any(|(component, _)| component == "Name") {
        store.insert(entity, Name(desc.name.clone()));
    }
    crate::insert_flat_pose(store, entity, &desc.transform);
    crate::components::insert_render_view(store, entity, desc, legacy);
    crate::components::insert_parsed_components(store, entity, components)?;
    session.version.bump();
    Ok(entity)
}

/// Fallback display name for an entity with no [`Name`] component.
fn default_entity_name(entity: Entity) -> String {
    format!("Entity {}", entity.id())
}

/// Stable id per alive entity for a save: assigned ids first, then
/// deterministic name-derived ids for helper entities created outside
/// `spawn_with` (animation roots, joint proxies). Parents are in the table
/// too, so a parent link is never silently dropped.
fn scene_id_table(
    assigned: &HashMap<Entity, String>,
    alive: &[Entity],
    name_of: impl Fn(Entity) -> Option<String>,
) -> HashMap<Entity, String> {
    let mut ids = ornis_assets::IdAllocator::with_existing(assigned.values().cloned());
    let mut table = assigned.clone();
    for &entity in alive {
        if table.contains_key(&entity) {
            continue;
        }
        // Unnamed helpers get a plain `entity` base: the ECS handle must not
        // leak into the file (ids become permanent after the first save).
        let id = match name_of(entity) {
            Some(name) => ids.derive(&name),
            None => ids.derive("entity"),
        };
        table.insert(entity, id);
    }
    table
}

/// Nearest ancestor that is actually written to the file.
///
/// Editor chrome and instance members are filtered out of the scene, so a
/// child of one must link to the closest saved ancestor: writing their id
/// would produce a dangling parent the loader rejects. `limit` bounds the
/// walk on broken (cyclic) links. The caller re-expresses the child's local
/// pose in this ancestor's space (`reanchor_transform`).
fn persisted_ancestor(
    store: &SmartStore,
    entity: Entity,
    limit: usize,
    members: &HashSet<Entity>,
) -> Option<Entity> {
    let links = store.read_lane::<ChildOf>()?;
    let mut current = links.get(entity).copied().map(ChildOf::parent);
    let mut steps = 0;
    while let Some(parent) = current {
        steps += 1;
        if steps > limit {
            return None;
        }
        if !is_editor_only(store, parent) && !members.contains(&parent) {
            return Some(parent);
        }
        current = links.get(parent).copied().map(ChildOf::parent);
    }
    None
}

/// Re-expresses `desc`'s local pose under `ancestor` when the direct parent
/// was skipped: `inverse(ancestor_global) * child_global`.
///
/// Without this a child of a skipped parent keeps a pose relative to that
/// parent, and the next load (where the parent does not exist) shifts it.
fn reanchor_transform(
    store: &SmartStore,
    child: Entity,
    ancestor: Option<Entity>,
    ancestor_id: Option<&str>,
    skipped: &str,
    desc: &mut EntityDesc,
    warnings: &mut Vec<String>,
) {
    let globals = store.read_lane::<ornis_core::GlobalTransform>();
    let Some(child_global) = globals.as_ref().and_then(|lane| lane.get(child).copied()) else {
        // The parent was already replaced: a stale local pose would shift on
        // reload, so say it instead of doing nothing silently.
        warnings.push(format!(
            "entity '{}': no GlobalTransform, pose not re-anchored after skipping its {skipped} parent",
            desc.name
        ));
        return;
    };
    warnings.push(format!(
        "entity '{}': parent is not saved ({skipped}); linked to '{}' instead",
        desc.name,
        ancestor_id.unwrap_or("<scene root>")
    ));
    // No saved ancestor: the entity is written as a root, so its local pose
    // must be its world pose.
    let ancestor_global = match ancestor {
        Some(ancestor) => globals
            .as_ref()
            .and_then(|lane| lane.get(ancestor).copied()),
        None => Some(ornis_core::GlobalTransform::IDENTITY),
    };
    let Some(ancestor_global) = ancestor_global else {
        return;
    };
    let previous = Transform {
        translation: desc.transform.translation,
        rotation: desc.transform.rotation,
        scale: desc.transform.scale,
    };
    let local = ancestor_global.to_local(child_global.translation, child_global.rotation, previous);
    // `to_local` copies scale from `previous`, which is relative to the
    // *skipped* parent. The world scale is `child_global.scale`: divide the
    // ancestor's scale out per axis (a singular axis keeps the world value).
    let scale = Vec3::new(
        axis_scale(child_global.scale.x, ancestor_global.scale.x),
        axis_scale(child_global.scale.y, ancestor_global.scale.y),
        axis_scale(child_global.scale.z, ancestor_global.scale.z),
    );
    desc.transform = TransformDesc {
        translation: local.translation,
        rotation: local.rotation,
        scale,
    };
    // TRS cannot represent shear: a rotated child under a non-uniformly
    // scaled ancestor loads with a slightly different pose.
    let non_uniform = (ancestor_global.scale.x - ancestor_global.scale.y).abs() > SINGULAR_SCALE
        || (ancestor_global.scale.y - ancestor_global.scale.z).abs() > SINGULAR_SCALE;
    if non_uniform && ancestor_global.rotation.get() != glam::Quat::IDENTITY {
        warnings.push(format!(
            "entity '{}': re-anchored under a rotated, non-uniformly scaled ancestor; the pose may be skewed",
            desc.name
        ));
    }
    // The map is authoritative on reload: keep it in sync with the pose.
    if desc.components.contains_key("Transform")
        && let Ok(json) = serde_json::to_value(&desc.transform)
    {
        desc.components.insert("Transform".to_owned(), json);
    }
}

/// Scale axis below which the parent is treated as singular.
const SINGULAR_SCALE: f32 = 1e-8;

/// Local scale of one axis: `world / parent`, or the world value when the
/// parent axis is (near) zero (a singular scale has no inverse).
fn axis_scale(world: f32, parent: f32) -> f32 {
    if parent.abs() < SINGULAR_SCALE {
        world
    } else {
        world / parent
    }
}

/// One alive entity as an [`EntityDesc`] for [`to_scene`]. `ids` is the full
/// save-time table (see [`scene_id_table`]).
fn entity_desc(
    world: &EditorSession,
    entity: Entity,
    ids: &HashMap<Entity, String>,
    warnings: &mut Vec<String>,
    projection: Projection,
) -> EntityDesc {
    let store = world.store();
    let id = ids.get(&entity).cloned();
    // A bake writes the expanded entities too, so the real parent is saved
    // directly (no attach, no re-anchor). Otherwise the nearest *saved*
    // ancestor is used and the precise link is kept in `attach`.
    let direct_parent = projection == Projection::Bake;
    let ancestor = store.and_then(|store| {
        if direct_parent {
            store
                .read_lane::<ChildOf>()
                .and_then(|lane| lane.get(entity).copied())
                .map(ChildOf::parent)
                .filter(|parent| ids.contains_key(parent))
        } else {
            persisted_ancestor(store, entity, world.alive.len(), &world.instance_members)
        }
    });
    let parent = ancestor.and_then(|ancestor| ids.get(&ancestor).cloned());
    let instance = world.instance_descs.get(&entity).cloned();
    let mut desc = match store {
        Some(store) => EntityDesc {
            instance,
            ..entity_desc_from(store, entity, id, parent)
        },
        None => EntityDesc {
            name: default_entity_name(entity),
            transform: default_transform(),
            mesh: default_mesh(),
            material: default_material(),
            id,
            parent,
            instance,
            ..EntityDesc::default()
        },
    };
    // A skipped parent means the saved link is not the direct one. A member
    // has a stable id, so the precise link is recorded as `attach` and
    // restored on load (the local pose stays member-relative). Chrome and
    // unsaved parents do not survive a load: re-anchor the pose instead.
    // A bake saves the real parent, so there is nothing to re-anchor.
    if direct_parent {
        return desc;
    }
    if let Some(store) = store
        && let Some(direct) = store
            .read_lane::<ChildOf>()
            .and_then(|lane| lane.get(entity).copied())
            .map(ChildOf::parent)
        && Some(direct) != ancestor
    {
        if world.instance_members.contains(&direct)
            && let Some(member_id) = ids.get(&direct)
        {
            desc.attach = Some(member_id.clone());
        } else {
            let skipped = if is_editor_only(store, direct) {
                "editor chrome"
            } else {
                "unsaved parent"
            };
            reanchor_transform(
                store,
                entity,
                ancestor,
                ancestor.and_then(|ancestor| ids.get(&ancestor).map(String::as_str)),
                skipped,
                &mut desc,
                warnings,
            );
        }
    }
    desc
}

/// One alive entity as an [`EntityDesc`], read straight from `store` (the
/// live world or the Play-start snapshot). Every registered, serializable
/// component becomes a JSON payload keyed by its canonical name; the render
/// fields stay as a normalized view for consumers that only draw the scene.
fn entity_desc_from(
    store: &SmartStore,
    entity: Entity,
    id: Option<String>,
    parent: Option<String>,
) -> EntityDesc {
    let mut components = BTreeMap::new();
    for meta in REGISTRY.iter() {
        // Runtime-only components (editor chrome) never reach the file;
        // `to_scene` additionally filters chrome entities entirely.
        if !REGISTRY.persists(meta.name()) {
            continue;
        }
        if let Ok(Some(value)) = meta.get_json(store, entity) {
            components.insert(meta.name().to_owned(), value);
        }
    }
    let transform = component_from_json(&components, "Transform").unwrap_or_else(default_transform);
    let mesh = component_from_json(&components, "Mesh").unwrap_or_else(default_mesh);
    let material = component_from_json(&components, "Material").unwrap_or_else(default_material);
    let mesh_attributes = components
        .get("MeshAttributes")
        .cloned()
        .and_then(|value| serde_json::from_value(value).ok())
        .or_else(|| {
            store
                .read_lane::<ornis_assets::scene::MeshAttributes>()
                .and_then(|lane| lane.get(entity).cloned())
        });
    let material_images = components
        .get("MaterialImages")
        .cloned()
        .and_then(|value| serde_json::from_value(value).ok())
        .or_else(|| {
            store
                .read_lane::<ornis_assets::material_images::MaterialImages>()
                .and_then(|lane| lane.get(entity).cloned())
        });
    EntityDesc {
        name: store
            .read_lane::<Name>()
            .and_then(|lane| lane.get(entity).map(|name| name.0.clone()))
            .unwrap_or_else(|| default_entity_name(entity)),
        transform,
        mesh,
        material,
        mesh_attributes,
        material_images,
        id,
        parent,
        components,
        instance: None,
        attach: None,
    }
}

/// The authoritative scene captured at Play start (E4 review): saving while
/// the live world simulates (Play/Paused) persists this pre-Play scene, not
/// the fallen simulation state — the same invariant [`restore_play_snapshot`]
/// restores on Stop.
fn snapshot_to_scene(snapshot: &PlaySnapshot) -> (Scene, Vec<String>) {
    let mut warnings = Vec::new();
    let store = &snapshot.store;
    let ids = scene_id_table(&snapshot.scene_ids, &snapshot.alive, |entity| {
        store
            .read_lane::<Name>()
            .and_then(|lane| lane.get(entity).map(|name| name.0.clone()))
    });
    let entities = snapshot
        .alive
        .iter()
        .filter(|entity| {
            !snapshot.instance_members.contains(entity) && !is_editor_only(store, **entity)
        })
        .map(|&e| {
            let ancestor =
                persisted_ancestor(store, e, snapshot.alive.len(), &snapshot.instance_members);
            let parent = ancestor.and_then(|ancestor| ids.get(&ancestor).cloned());
            let mut desc = EntityDesc {
                instance: snapshot.instance_descs.get(&e).cloned(),
                ..entity_desc_from(store, e, ids.get(&e).cloned(), parent)
            };
            if let Some(direct) = store
                .read_lane::<ChildOf>()
                .and_then(|lane| lane.get(e).copied())
                .map(ChildOf::parent)
                && Some(direct) != ancestor
            {
                let skipped = if snapshot.instance_members.contains(&direct) {
                    "instance member"
                } else if is_editor_only(store, direct) {
                    "editor chrome"
                } else {
                    "unsaved parent"
                };
                reanchor_transform(
                    store,
                    e,
                    ancestor,
                    ancestor.and_then(|ancestor| ids.get(&ancestor).map(String::as_str)),
                    skipped,
                    &mut desc,
                    &mut warnings,
                );
            }
            desc
        })
        .collect();
    let env = snapshot.environment.clone();
    (
        Scene {
            name: snapshot.scene_name.clone(),
            entities,
            lights: env.lights,
            camera: env.camera,
            ambient: env.ambient,
            resources: snapshot.scene_resources.clone(),
            ..Scene::default()
        },
        warnings,
    )
}

/// Restores the Play-start snapshot in place (E4 Stop): swaps the cloned
/// [`SmartStore`] back over the live one (entity handles and generations
/// survive), puts back the protocol list, label and environment, and resets
/// the domain state that accumulated during Play — the physics solver (so
/// the next Play re-binds bodies from the restored `RigidBody` lane instead
/// of resuming fallen poses) and the pending mutation/structural queues (so
/// Play-era writes never land on the restored world). The frame and
/// simulation clocks go back to their Play-start readings, so gameplay does
/// not see the time Play burned. The restored allocator is first advanced
/// past every handle Play issued, so a recycled id can never name a
/// different entity than it did during Play. The engine
/// and its schedule are untouched; no file is read or written.
fn restore_play_snapshot(world: &mut EditorSession, snapshot: PlaySnapshot) {
    let gravity = world
        .world()
        .resources()
        .get::<Mutex<PhysicsRuntime>>()
        .map(|runtime| runtime.lock().unwrap_or_else(|e| e.into_inner()).gravity())
        .unwrap_or(Vec3::new(0.0, DEFAULT_GRAVITY_Y, 0.0));
    if let Some(bus) = world.world().resources().get::<MutationBus>() {
        let _ = bus.drain();
    }
    let restored = snapshot.store;
    if let Some(live) = world.store() {
        restored.advance_generations_past(live);
    }
    let resources = world.world_mut().resources_mut();
    let _ = resources.insert(restored);
    let _ = resources.insert(snapshot.environment);
    let _ = resources.insert(Mutex::new(PhysicsRuntime::new(gravity)));
    let _ = resources.insert(FixedStructuralQueue::new());
    let _ = resources.insert(FrameStructuralQueue::new());
    let _ = resources.insert(snapshot.time);
    let _ = resources.insert(snapshot.fixed_time);
    world.alive = snapshot.alive;
    world.scene_name = snapshot.scene_name;
    world.scene_ids = snapshot.scene_ids;
    world.id_entities = snapshot.id_entities;
    world.id_allocator =
        ornis_assets::IdAllocator::with_existing(world.id_entities.keys().cloned());
    world.lights_from_components = snapshot.lights_from_components;
    world.scene_resources = snapshot.scene_resources;
    world.instance_members = snapshot.instance_members;
    world.instance_descs = snapshot.instance_descs;
    world.reference_paths = snapshot.reference_paths;
}

/// JSON snapshot for `GET /api/scene` (see the module docs for the contract).
fn scene_json(world: &EditorSession) -> String {
    let entities: Vec<Value> = world
        .alive
        .iter()
        .filter_map(|&e| {
            world.store().map(|store| {
                let parent = store
                    .read_lane::<ChildOf>()
                    .and_then(|lane| lane.get(e).copied())
                    .map(|link| link.parent().id());
                entity_json(store, e, parent, world.instance_members.contains(&e))
            })
        })
        .collect();
    let env = world.environment().cloned().unwrap_or_default();
    let lights = serde_json::to_value(&env.lights).unwrap_or(Value::Null);
    let camera = serde_json::to_value(&env.camera).unwrap_or(Value::Null);
    serde_json::json!({
        "version": world.version(),
        "entity_count": world.entity_count(),
        "entities": entities,
        "lights": lights,
        "camera": camera,
        "ambient": env.ambient,
    })
    .to_string()
}

/// JSON payload for `GET /api/status` (cached by the HTTP server).
fn status_json(world: &EditorSession) -> String {
    serde_json::json!({
        "entity_count": world.entity_count(),
        "name": "Ornis Engine",
        "version": world.version(),
        "mode": world.mode(),
        // The extensions the engine can import: the frontend needs them to
        // tell an openable asset from an unknown file.
        "formats": world.world.assets().importers().extensions(),
    })
    .to_string()
}

/// Publish `status` + `scene` snapshots so the HTTP server's caches
/// (`GET /api/status`, `GET /api/scene`) reflect the current world.
fn publish_state(world: &EditorSession, ev_tx: &Sender<GameEvent>) {
    emit(ev_tx, "status", world.status_json());
    emit(ev_tx, "scene", world.scene_json());
}

/// JSON payload for `GET /api/schema`: the component schema of the live
/// registry.
///
/// The schema is static (the registry is built once), so it is published
/// once at startup and cached by the HTTP server like the other snapshots.
fn schema_json() -> String {
    let components: Vec<ComponentSchema> = REGISTRY.iter().map(component_schema).collect();
    let snapshot = SchemaSnapshot::new(components);
    serde_json::to_string(&snapshot).unwrap_or_else(|_| EMPTY_SCHEMA.to_string())
}

/// Wire schema of one registered component.
fn component_schema(meta: &ComponentMeta) -> ComponentSchema {
    ComponentSchema {
        name: meta.name().to_string(),
        type_name: short_type_name(meta.type_name()).to_string(),
        fields: meta.fields().iter().map(field_schema).collect(),
        variants: meta.variants().iter().map(variant_schema).collect(),
        default: meta.default_json(),
    }
}

/// Wire schema of one addressable field.
fn field_schema(field: &FieldMeta) -> FieldSchema {
    FieldSchema {
        name: field.name.to_string(),
        path: field.path.to_string(),
        type_name: field.type_name.to_string(),
        writable: field.writable,
    }
}

/// Wire schema of one enum variant.
fn variant_schema(variant: &VariantMeta) -> VariantSchema {
    VariantSchema {
        name: variant.name.to_string(),
        path: variant.path.to_string(),
        fields: variant.fields.iter().map(field_schema).collect(),
    }
}

/// Last path segment of a Rust type path (`ornis_assets::scene::MeshDesc`
/// → `MeshDesc`): the schema shows type names, not module paths.
fn short_type_name(type_name: &str) -> &str {
    type_name.rsplit("::").next().unwrap_or(type_name)
}

/// Announces a play/edit mode transition (E4): a dedicated `mode_changed`
/// event for instant UI feedback plus fresh `status`/`scene` snapshots.
fn publish_mode(world: &EditorSession, ev_tx: &Sender<GameEvent>) {
    emit(
        ev_tx,
        "mode_changed",
        serde_json::json!({ "mode": world.mode() }).to_string(),
    );
    publish_state(world, ev_tx);
}

/// Publishes after a frame tick: an asset reload that interrupted
/// Play/Paused resets the mode to Edit, so announce that transition;
/// otherwise the mode is unchanged and only fresh state is published.
fn publish_after_tick(world: &EditorSession, mode_before: EditorMode, ev_tx: &Sender<GameEvent>) {
    if world.mode() == mode_before {
        publish_state(world, ev_tx);
    } else {
        publish_mode(world, ev_tx);
    }
}

fn emit(ev_tx: &Sender<GameEvent>, cmd_type: &str, payload: String) {
    ev_tx
        .send(GameEvent::CustomEvent {
            cmd_type: cmd_type.into(),
            json_data: payload,
        })
        .ok();
}

/// Invalid commands become `error` events instead of panics.
fn emit_error(ev_tx: &Sender<GameEvent>, command: &str, message: &str) {
    emit(
        ev_tx,
        "error",
        serde_json::json!({"command": command, "message": message}).to_string(),
    );
}

/// Result of executing a command on the authoritative editor world.
struct CommandOutcome {
    success: bool,
    error: Option<String>,
}

impl CommandOutcome {
    fn success() -> Self {
        Self {
            success: true,
            error: None,
        }
    }

    fn failure(error: impl Into<String>) -> Self {
        Self {
            success: false,
            error: Some(error.into()),
        }
    }
}

/// Execute one command from the HTTP server, emitting the corresponding
/// events (`entity_created`/`entity_destroyed`/`entity_list`,
/// `ComponentUpdated`, `status`/`scene` snapshots or `error`). A transport
/// wrapped command additionally receives a correlated completion event.
fn handle_command(world: &mut EditorSession, cmd: &UiCommand, ev_tx: &Sender<GameEvent>) {
    // Browser input channel (WS + POST /api/input): replace authoritative
    // InputState in the unified World. No polling / scene.ron fallback.
    // Handles both bare Input and wrapped WithRequestId(Input).
    if let Some(input) = match cmd {
        UiCommand::Input { input } => Some(input),
        UiCommand::WithRequestId { command, .. } => match &**command {
            UiCommand::Input { input } => Some(input),
            _ => None,
        },
        _ => None,
    } {
        apply_browser_input(world, input);
        return;
    }
    if let UiCommand::WithRequestId {
        request_id,
        command,
    } = cmd
    {
        let outcome = execute_command(world, command, ev_tx);
        emit_command_completed(ev_tx, *request_id, command_name(command), outcome);
    } else {
        let _ = execute_command(world, cmd, ev_tx);
    }
}

fn apply_browser_input(world: &mut EditorSession, input: &editor_backend::ipc::BrowserInput) {
    let world_mut = world.world.engine_mut().world_mut();
    let state = world_mut.resources_mut().get_mut::<InputState>();
    let state = if let Some(s) = state {
        s
    } else {
        world_mut.resources_mut().insert(InputState::default());
        let Some(s) = world_mut.resources_mut().get_mut::<InputState>() else {
            return;
        };
        s
    };
    state.apply_snapshot(
        &input.pressed_keys,
        &input.pressed_mouse_buttons,
        input.pointer_position,
        input.pointer_delta,
        input.wheel_delta,
    );
}

fn execute_command(
    world: &mut EditorSession,
    cmd: &UiCommand,
    ev_tx: &Sender<GameEvent>,
) -> CommandOutcome {
    match cmd {
        UiCommand::CreateEntity => {
            world.spawn(None);
            publish_state(world, ev_tx);
            CommandOutcome::success()
        }
        UiCommand::DestroyEntity { entity_id } => {
            // The typed variant carries no generation; match any alive
            // entity with this id.
            match resolve_alive(&world.alive, *entity_id, None) {
                Ok(entity) => {
                    // Same member contract as the custom `destroy_entity`
                    // path: one guard for every client.
                    if let Err(message) = reject_member_mutation(world, entity) {
                        emit_error(ev_tx, "destroy_entity", &message);
                        CommandOutcome::failure(message)
                    } else {
                        world.despawn(entity.id(), entity.generation());
                        publish_state(world, ev_tx);
                        CommandOutcome::success()
                    }
                }
                Err(message) => CommandOutcome::failure(message),
            }
        }
        UiCommand::Custom {
            cmd_type,
            json_data,
        } => handle_custom(world, cmd_type, json_data, ev_tx),
        UiCommand::SetComponent {
            entity_id,
            generation,
            type_name,
            json_data,
        } => handle_set_component(world, *entity_id, *generation, type_name, json_data, ev_tx),
        UiCommand::SetField {
            entity_id,
            generation,
            type_name,
            path,
            value,
        } => handle_set_field(
            world,
            &FieldWrite {
                entity_id: *entity_id,
                generation: *generation,
                component: type_name.as_str(),
                path,
                value,
            },
            ev_tx,
        ),
        UiCommand::Select {
            entity_id,
            generation,
        } => handle_select(world, *entity_id, *generation, ev_tx),
        UiCommand::WithRequestId { .. } => {
            CommandOutcome::failure("nested request-id command is not supported")
        }
        UiCommand::Input { .. } => {
            // Already handled in handle_command; direct calls are no-ops.
            CommandOutcome::success()
        }
    }
}

fn command_name(cmd: &UiCommand) -> EditorCommand {
    match cmd {
        UiCommand::CreateEntity => EditorCommand::CreateEntity,
        UiCommand::DestroyEntity { .. } => EditorCommand::DestroyEntity,
        UiCommand::SetComponent { .. } => EditorCommand::SetComponent,
        UiCommand::SetField { .. } => EditorCommand::SetField,
        UiCommand::Select { .. } => EditorCommand::Select,
        UiCommand::Custom { cmd_type, .. } => cmd_type.clone(),
        UiCommand::Input { .. } => EditorCommand::Input,
        UiCommand::WithRequestId { command, .. } => command_name(command),
    }
}

fn emit_command_completed(
    ev_tx: &Sender<GameEvent>,
    request_id: RequestId,
    command: EditorCommand,
    outcome: CommandOutcome,
) {
    ev_tx
        .send(GameEvent::CommandCompleted {
            request_id,
            command,
            success: outcome.success,
            error: outcome.error,
        })
        .ok();
}

/// Typed `SetComponent` (remote maps the `set_component` POST here):
/// generic upsert through the component registry. Success emits the
/// typed `ComponentUpdated` event and publishes fresh snapshots; any
/// error (unknown entity/component, malformed JSON) is an `error`
/// event with the world left untouched.
fn handle_set_component(
    world: &mut EditorSession,
    entity_id: u32,
    generation: Option<u32>,
    type_name: &ComponentName,
    json_data: &str,
    ev_tx: &Sender<GameEvent>,
) -> CommandOutcome {
    match set_component(world, entity_id, generation, type_name.as_str(), json_data) {
        Ok(value) => {
            ev_tx
                .send(GameEvent::ComponentUpdated {
                    entity_id,
                    type_name: type_name.clone(),
                    json_data: value.to_string(),
                })
                .ok();
            publish_state(world, ev_tx);
            CommandOutcome::success()
        }
        Err(e) => {
            emit_error(ev_tx, "set_component", &e);
            CommandOutcome::failure(e)
        }
    }
}

/// One field write request: the target, the field and its new value.
///
/// The write travels as one value so the handler and the applier keep a
/// single signature instead of a list of parallel parameters.
struct FieldWrite<'a> {
    /// Id of the entity to edit.
    entity_id: u32,
    /// `None` matches any alive generation.
    generation: Option<u32>,
    /// Registry name of the component.
    component: &'a str,
    /// Dotted path of the value inside the component's canonical JSON.
    path: &'a str,
    /// New value of the field.
    value: &'a Value,
}

/// Typed `SetField` (remote maps the `set_field` POST here): writes one
/// addressable value inside a component. The path is parsed and validated
/// against the live registry, the write goes through
/// [`Mutation::SetField`] like every other producer. Success emits the
/// typed `ComponentUpdated` event with the component's new JSON and
/// publishes fresh snapshots; any error (unknown entity/component, invalid
/// path, missing component) is an `error` event with the world untouched.
fn handle_set_field(
    world: &mut EditorSession,
    write: &FieldWrite<'_>,
    ev_tx: &Sender<GameEvent>,
) -> CommandOutcome {
    match set_field(world, write) {
        Ok(updated) => {
            ev_tx
                .send(GameEvent::ComponentUpdated {
                    entity_id: write.entity_id,
                    type_name: write.component.into(),
                    json_data: updated.to_string(),
                })
                .ok();
            publish_state(world, ev_tx);
            CommandOutcome::success()
        }
        Err(e) => {
            emit_error(ev_tx, "set_field", &e);
            CommandOutcome::failure(e)
        }
    }
}

/// Typed `Select` (remote maps the `select` POST/WS frame here): sets the
/// exclusive [`Selected`](ornis_editor::Selected) mark (or clears it for
/// `entity_id: None`). A dead id fails without touching the world; an
/// unchanged selection succeeds without a version bump (nothing to
/// replicate), a real change bumps the version and republishes snapshots.
fn handle_select(
    world: &mut EditorSession,
    entity_id: Option<u32>,
    generation: Option<u32>,
    ev_tx: &Sender<GameEvent>,
) -> CommandOutcome {
    let wanted = match entity_id {
        Some(id) => {
            let entity = match resolve_alive(&world.alive, id, generation) {
                Ok(entity) => entity,
                Err(e) => return CommandOutcome::failure(e),
            };
            if !world.store().is_some_and(|store| store.is_alive(entity)) {
                return CommandOutcome::failure(format!("entity {id} not found"));
            }
            Some(entity)
        }
        None => None,
    };
    let changed = world
        .store()
        .is_some_and(|store| set_selection(store, wanted));
    // Handles follow the authoritative selection: create the full set on a
    // first selection, drop it on clear. Both count as snapshot changes.
    let handles_changed = match wanted {
        Some(_) => world.ensure_gizmo_handles(),
        None => world.clear_gizmo_handles(),
    };
    if changed || handles_changed {
        world.version.bump();
        publish_state(world, ev_tx);
    }
    CommandOutcome::success()
}

/// Validate and apply the upsert through the shared [`Mutation`] path;
/// returns the applied payload. Protocol errors (unknown entity /
/// component, malformed JSON) keep the exact legacy messages; the write
/// itself goes through [`apply_mutations`] like every other producer.
fn set_component(
    world: &mut EditorSession,
    entity_id: u32,
    generation: Option<u32>,
    type_name: &str,
    json_data: &str,
) -> Result<Value, String> {
    let entity = resolve_alive(&world.alive, entity_id, generation)?;
    reject_member_mutation(world, entity)?;
    known_component(type_name)?;
    if type_name == ornis_assets::ModelRef::NAME {
        // Members are only expanded while loading a file.
        return Err(
            "Model references are expanded on load: edit the scene file and reload".to_owned(),
        );
    }
    let value: Value = serde_json::from_str(json_data).map_err(|e| format!("invalid JSON: {e}"))?;
    let Some(store) = world.store_mut() else {
        return Err("SmartStore not registered".into());
    };
    let report = apply_mutations(
        store,
        &REGISTRY,
        &[Mutation::Set {
            entity,
            component: ornis_core::ComponentName::from(type_name),
            value: value.clone(),
        }],
    );
    if let Some(entry) = report.entries.first()
        && !entry.errors.is_empty()
    {
        return Err(entry.error_messages().join("; "));
    }
    after_component_write(world, entity, type_name);
    world.version.bump();
    Ok(value)
}

/// Apply one field write through the shared [`Mutation`] path and return
/// the component's new JSON.
///
/// The path grammar belongs to the engine ([`FieldPath`]), so the wire
/// string is parsed here — one rule decides what a path means. Protocol
/// errors (unknown entity/component, invalid path, missing component) keep
/// the world untouched.
fn set_field(world: &mut EditorSession, write: &FieldWrite<'_>) -> Result<Value, String> {
    let entity = resolve_alive(&world.alive, write.entity_id, write.generation)?;
    reject_member_mutation(world, entity)?;
    known_component(write.component)?;
    let path = FieldPath::parse(write.path).map_err(|e| e.to_string())?;
    let Some(store) = world.store_mut() else {
        return Err("SmartStore not registered".into());
    };
    let report = apply_mutations(
        store,
        &REGISTRY,
        &[Mutation::SetField {
            entity,
            component: ornis_core::ComponentName::from(write.component),
            path,
            value: write.value.clone(),
        }],
    );
    if let Some(entry) = report.entries.first() {
        field_write_verdict(entry, write.component, write.path)?;
    }
    after_component_write(world, entity, write.component);
    world.version.bump();
    // The value the event reports: the component's new JSON. A component
    // without a JSON form (a custom field surface) has none to report —
    // the write itself happened, so the event carries `null`.
    let updated = world
        .store()
        .and_then(|store| {
            REGISTRY
                .by_name(write.component)
                .and_then(|meta| meta.get_json(store, entity).ok().flatten())
        })
        .unwrap_or(Value::Null);
    Ok(updated)
}

/// The verdict of one field write.
///
/// A surface may refuse the write: `set_field` then reports `Ok(false)` —
/// a read-only field, a static body. The mutation report says "nothing
/// applied" without an error, and reporting that as a success would bump
/// the version and announce a value that was never written.
///
/// # Errors
///
/// The rejection messages of the write, or a refusal message when the
/// component declined the write without giving a reason.
fn field_write_verdict(entry: &AppliedMutation, component: &str, path: &str) -> Result<(), String> {
    if !entry.errors.is_empty() {
        return Err(entry.error_messages().join("; "));
    }
    if entry.applied == 0 {
        return Err(format!(
            "field '{path}' of '{component}' was not written: the component refused the write"
        ));
    }
    Ok(())
}

/// Instance members are regenerated from their reference: a direct mutation
/// would be lost on the next save/load. The UI shows them read-only; this is
/// the contract for every client (API, agent, script).
fn reject_member_mutation(world: &EditorSession, entity: Entity) -> Result<(), String> {
    if world.instance_members.contains(&entity) {
        return Err("entity is an instance member: edit the prefab or its overrides".to_owned());
    }
    Ok(())
}

/// Registry guard shared by the component writes: an unknown component
/// name never reaches the world.
fn known_component(type_name: &str) -> Result<(), String> {
    if REGISTRY.by_name(type_name).is_none() {
        return Err(format!("unknown component '{type_name}'"));
    }
    Ok(())
}

/// Side effects of a component write, shared by the whole-component and
/// the field path: an edited collider redefines collision, an edited
/// transform is a teleport.
fn after_component_write(world: &mut EditorSession, entity: Entity, type_name: &str) {
    if matches!(type_name, "Collider" | "Body")
        && let Some(store) = world.store_mut()
    {
        resync_collider_body(store, entity);
    }
    if type_name == "Transform" {
        teleport_edited_body(world, entity);
    }
    if matches!(type_name, "Light" | "Camera") {
        refresh_environment_from_components(world);
    }
}

/// Re-derives the environment from `Light`/`Camera` components.
///
/// Once a light component exists it is the editable source of truth; the
/// root `lights` list is only a compatibility mirror. Called after a
/// component write or a despawn.
///
/// A legacy root-list world stays untouched until then
/// ([`EditorSession::lights_from_components`] is false and no component
/// exists): adding a `Camera` or despawning an unrelated entity must not
/// erase the root lights. After the first light component the components own
/// the list, so deleting the last one clears the environment instead of
/// resurrecting the old root list. The camera is only overwritten when a
/// component supplies one.
fn refresh_environment_from_components(world: &mut EditorSession) {
    let Some(store) = world.store() else {
        return;
    };
    let lights_lane = store.read_lane::<LightDesc>();
    let camera_lane = store.read_lane::<CameraDesc>();
    let mut lights = Vec::new();
    let mut cameras: Vec<CameraDesc> = Vec::new();
    for entity in &world.alive {
        if let Some(light) = lights_lane.as_ref().and_then(|lane| lane.get(*entity)) {
            lights.push(light.clone());
        }
        if let Some(camera) = camera_lane.as_ref().and_then(|lane| lane.get(*entity)) {
            cameras.push(camera.clone());
        }
    }
    drop(lights_lane);
    drop(camera_lane);
    // Same rule as the file loader: the marked camera wins, several marks
    // are ambiguous (keep the previous camera), none keeps the first.
    let active = cameras.iter().filter(|camera| camera.active).count();
    let camera = match active {
        0 => cameras.first().cloned(),
        1 => cameras.into_iter().find(|camera| camera.active),
        _ => {
            eprintln!("scene: {active} active cameras; keeping the previous one");
            None
        }
    };
    let component_backed = world.lights_from_components || !lights.is_empty();
    world.lights_from_components = component_backed;
    if let Some(env) = world.environment_mut() {
        if component_backed {
            env.lights = lights;
        }
        if let Some(camera) = camera {
            env.camera = camera;
        }
    }
}

/// Carries an explicit transform edit into the solver (E4 review).
///
/// `sync_in` treats a dynamic body as solver-authoritative, so a transform
/// written from the inspector would be overwritten by the solver: the edit
/// reaches the [`TransformDesc`] lane but never the body. Teleporting the
/// bound body makes the edit stick.
///
/// The velocity is zeroed in **every** mode, not only in Paused: an explicit
/// Transform write is a teleport from rest. Keeping the accumulated speed
/// would carry the body off the pose the user just typed on the very next
/// tick — the same "the edit does not stick" failure the Paused case was
/// reported for, so Play and Edit follow the same contract rather than
/// silently preserving momentum. The zeroing happens in the [`RigidBody`]
/// lane, not in the solver: `sync_external_pose` forwards the lane velocity
/// into a dynamic body every tick, so that is the side that survives the
/// resume. Unbound bodies (the usual case in Edit) need nothing — `sync_in`
/// binds them at the edited pose.
fn teleport_edited_body(world: &mut EditorSession, entity: Entity) {
    let Some(desc) = world
        .store()
        .and_then(|store| store.read_lane::<TransformDesc>())
        .and_then(|lane| lane.get(entity).cloned())
    else {
        return;
    };
    // The edit moves the whole subtree: keep the local hierarchy lane in
    // step, propagate, then carry every moved body to its new world pose
    // (the solver would otherwise snap children back).
    let mut moved: Vec<(Entity, ornis_core::GlobalTransform)> = Vec::new();
    if let Some(store) = world.store_mut() {
        if let Some(mut locals) = store.write_lane::<Transform>() {
            locals.insert(
                entity,
                Transform {
                    translation: desc.translation,
                    rotation: desc.rotation,
                    scale: desc.scale,
                },
            );
        }
        ornis_core::hierarchy::propagate_transforms(store);
        let subtree = subtree_entities(store, entity);
        if let Some(globals) = store.read_lane::<ornis_core::GlobalTransform>() {
            for descendant in subtree {
                if let Some(global) = globals.get(descendant) {
                    moved.push((descendant, *global));
                }
            }
        }
        for (descendant, global) in &moved {
            let body = store
                .read_lane::<RigidBody>()
                .and_then(|lane| lane.get(*descendant).cloned());
            if let Some(mut body) = body {
                body.position = global.translation;
                body.orientation = global.rotation.get();
                body.velocity = Vec3::ZERO;
                body.angular_velocity = Vec3::ZERO;
                store.insert(*descendant, body);
            }
        }
    }
    let Some(runtime) = world.world().resources().get::<Mutex<PhysicsRuntime>>() else {
        return;
    };
    let mut runtime = runtime.lock().unwrap_or_else(|e| e.into_inner());
    for (descendant, global) in moved {
        if let Some(handle) = runtime.handle_of(descendant) {
            runtime.drive_pose(handle, global.translation, global.rotation.get());
        }
    }
}

/// Sandbox-checks one path referenced by a scene entity (`model`, `instance`
/// or `resource`), naming the reference in the error.
fn check_reference_path(roots: &SceneRoots, kind: &str, path: &str) -> Result<(), SceneLoadError> {
    ScenePath::resolve(roots, path)
        .map_err(|error| SceneLoadError::new(format!("{kind} '{path}': {error}")))?;
    Ok(())
}

/// Re-checks containment on the canonical path before it is read.
///
/// [`ScenePath::resolve`] is the lexical verdict and canonicalizes the
/// nearest existing ancestor; a symlink may still appear between this
/// check and the read (the window is narrowed, **not closed**). The threat
/// model is a local editor, and the sandbox allows symlinks inside the
/// workspace. A missing file keeps the lexical verdict (the read then fails
/// with its own error).
fn ensure_inside_sandbox(roots: &SceneRoots, path: &Path) -> Result<(), SceneLoadError> {
    // A root that cannot be canonicalized means the check cannot run: that is
    // an error, not a pass (fail closed).
    let root = roots
        .root()
        .canonicalize()
        .map_err(|error| SceneLoadError::new(format!("workspace sandbox root: {error}")))?;
    let canonical = match path.canonicalize() {
        Ok(canonical) => canonical,
        // Missing file: `ScenePath::resolve` was the lexical verdict and the
        // read reports its own error.
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(SceneLoadError::new(format!(
                "path '{}': {error}",
                path.display()
            )));
        }
    };
    if canonical.starts_with(&root) {
        Ok(())
    } else {
        Err(SceneLoadError::new(format!(
            "path '{}' escapes the workspace sandbox",
            path.display()
        )))
    }
}

/// Spawns the node hierarchy of the model referenced by `container` and
/// returns every created entity (the container excluded): they are instance
/// members and never saved.
///
/// The path goes through the scene sandbox and the model loads through this
/// world's [`AssetServer`](ornis_assets::AssetServer) — the scene stores the
/// reference, not the vertex soup.
fn spawn_model_reference(
    session: &mut EditorSession,
    container: Entity,
    path: &str,
    budget: &mut InstanceBudget,
) -> Result<Vec<Entity>, SceneLoadError> {
    // One place builds the prefixed error, so every failure names the model.
    let fail =
        |error: &dyn std::fmt::Display| SceneLoadError::new(format!("model '{path}': {error}"));
    let resolved = ScenePath::resolve(&session.scene_roots, path)
        .map_err(|error| fail(&error))?
        .as_path()
        .to_path_buf();
    // Load the real path after re-checking it: narrows the TOCTOU window
    // (check and read stay separate operations).
    let canonical = resolved.canonicalize().unwrap_or_else(|_| resolved.clone());
    ensure_inside_sandbox(&session.scene_roots, &canonical)?;
    // A model is external input: cap the bytes before the importer reads
    // them. A failed stat is an error, not a size of zero.
    let size = fs::metadata(&canonical)
        .map_err(|error| fail(&error))?
        .len();
    if size > MAX_MODEL_BYTES {
        return Err(fail(&"model file is too large"));
    }
    // The importer itself rejects remote/absolute/`..` URIs inside the glTF
    // (buffers and textures: `ornis_gltf` `resolve_local_uri`), so external
    // dependencies stay next to the model.
    // Only an asset this attempt actually loaded may be unloaded on failure:
    // a dedup hit belongs to the live scene.
    let already_loaded = session.world.assets().contains_path(&canonical);
    let handle: ornis_assets::Handle<ornis_assets::Model> = session
        .world
        .assets_mut()
        .load(&canonical)
        .map_err(|error| fail(&error))?;
    if !already_loaded {
        session.loaded_assets.push(handle.id());
    }
    // Charge before spawning: a glTF may hold thousands of nodes and the
    // budget must stop it *before* the work is done, not after. A handle that
    // does not resolve is an error, never a silent zero charge.
    let expected = {
        let model = session
            .world
            .assets()
            .get(&handle)
            .ok_or_else(|| fail(&"model handle vanished after load"))?;
        model.nodes.len() + model.primitives.len()
    };
    budget.charge(expected)?;
    let spawn = crate::ModelSpawn {
        parent: Some(container),
        ..crate::ModelSpawn::new(handle)
    };
    let root = session.world.spawn(spawn).map_err(|error| fail(&error))?;
    let members = session
        .store()
        .map(|store| subtree_entities(store, root))
        .unwrap_or_default();
    // The estimate was charged before the spawn; reconcile if the real
    // hierarchy is larger (an over-budget result is discarded by the caller).
    if members.len() > expected {
        budget.charge(members.len() - expected)?;
    }
    // Stable ids for the model's nodes, so a child attached to one can be
    // recorded (`attach`) and restored on load.
    let container_id = session.scene_ids.get(&container).cloned();
    let nodes: Vec<Entity> = session
        .store()
        .and_then(|store| store.read_lane::<crate::ModelInstance>())
        .and_then(|lane| lane.get(root).map(|instance| instance.nodes.clone()))
        .unwrap_or_default();
    if let Some(container_id) = container_id {
        for (index, node) in nodes.iter().enumerate() {
            session.assign_scene_id(*node, Some(&format!("{container_id}/node-{index}")));
        }
    }
    session.alive.extend(members.iter().copied());
    Ok(members)
}

/// Maximum scene-instance nesting: a scene file is external input.
const MAX_INSTANCE_DEPTH: usize = 16;

/// Expands `instance` under `container`: reads the prefab (sandboxed),
/// applies overrides, spawns its entities as members and recurses into the
/// prefab's own instances.
///
/// `stack` holds the canonical prefab paths of the current chain (cycle
/// detection) and `depth` bounds the nesting. Prefab ids are prefixed with
/// the container's scene id, so two instances of one prefab stay
/// independent and their internal parent links remain resolvable.
fn expand_instance(
    session: &mut EditorSession,
    container: Entity,
    instance: &ornis_assets::InstanceDesc,
    expander: &mut Expander,
    depth: usize,
) -> Result<Vec<Entity>, SceneLoadError> {
    let prepared = prepare_instance(session, container, instance, expander, depth)?;
    expander.stack.push(prepared.key.clone());
    let result = spawn_instance(session, container, prepared, expander, depth);
    expander.stack.pop();
    result
}

/// Upper bound of entities one scene load may create by expanding instances:
/// a prefab with two instances per level is exponential, and the file is
/// external input.
const MAX_INSTANCE_ENTITIES: usize = 4096;
/// Largest prefab file read from disk (bytes): a scene file is external
/// input and is parsed before the entity budget can reject it.
const MAX_PREFAB_BYTES: u64 = 8 * 1024 * 1024;
/// Largest model file handed to the AssetServer (bytes). A model is external
/// input too; the expansion budget bounds its entities, this bounds the read.
const MAX_MODEL_BYTES: u64 = 64 * 1024 * 1024;

/// Scene-load error naming the referenced prefab/model file.
fn instance_error(source: &str, error: impl std::fmt::Display) -> SceneLoadError {
    SceneLoadError::new(format!("instance '{source}': {error}"))
}

/// State of one load's instance expansion: the current prefab chain (cycle
/// detection), the entity budget and the parsed-prefab cache.
struct Expander {
    stack: Vec<PathBuf>,
    budget: InstanceBudget,
    /// Parsed prefabs of this load, keyed by canonical path.
    prefabs: HashMap<PathBuf, std::sync::Arc<Scene>>,
    /// Every prefab path touched (including unreadable ones), for the watch.
    /// Ordered and deduplicated by construction. `Model` (`.glb`/`.gltf`)
    /// references are not recorded: they load through the asset server, not
    /// this prefab cache.
    visited: BTreeSet<PathBuf>,
}

impl Expander {
    fn new() -> Self {
        Self {
            stack: Vec::new(),
            budget: InstanceBudget {
                remaining: MAX_INSTANCE_ENTITIES,
            },
            prefabs: HashMap::new(),
            visited: BTreeSet::new(),
        }
    }

    /// Reads `key` once (canonical) and returns the shared prefab. `source`
    /// is the path as written in the scene: errors never leak the host
    /// layout.
    fn prefab(
        &mut self,
        key: &Path,
        source: &str,
    ) -> Result<std::sync::Arc<Scene>, SceneLoadError> {
        // Recorded before the read: a broken prefab must still be watched,
        // otherwise fixing it would not trigger a reload. The set does not
        // consult the cache, so a cached file stays recorded too.
        self.visited.insert(key.to_path_buf());
        if let Some(cached) = self.prefabs.get(key) {
            return Ok(std::sync::Arc::clone(cached));
        }
        let fail = |error: &dyn std::fmt::Display| instance_error(source, error);
        // TODO(#340): prefabs are read with `fs`, not through AssetServer, so
        // editing a prefab does not hot-reload its instances; reloading the
        // root scene re-expands them. The canonical key is read to shrink the
        // TOCTOU window (narrowed, not closed; the threat model is a local
        // editor, and the sandbox allows symlinks inside the workspace).
        // Bounded read: one descriptor for the size check and the read, so a
        // file that grows (or a special file with len 0) cannot hang the load.
        let mut file = fs::File::open(key).map_err(|error| fail(&error))?;
        let mut text = String::new();
        (&mut file)
            .take(MAX_PREFAB_BYTES + 1)
            .read_to_string(&mut text)
            .map_err(|error| fail(&error))?;
        if text.len() as u64 > MAX_PREFAB_BYTES {
            return Err(instance_error(source, "prefab file is too large"));
        }
        let scene = std::sync::Arc::new(Scene::from_ron(&text).map_err(|error| fail(&error))?);
        self.prefabs
            .insert(key.to_path_buf(), std::sync::Arc::clone(&scene));
        Ok(scene)
    }
}

/// Entity budget of one expansion.
struct InstanceBudget {
    remaining: usize,
}

impl InstanceBudget {
    /// Rejects `count` entities that could never fit, without charging them
    /// (used before the expensive component parsing).
    fn ensure(&self, count: usize) -> Result<(), SceneLoadError> {
        if count > self.remaining {
            return Err(SceneLoadError::new(format!(
                "instance expansion exceeds {MAX_INSTANCE_ENTITIES} entities"
            )));
        }
        Ok(())
    }

    /// Charges `count` entities against the budget.
    fn charge(&mut self, count: usize) -> Result<(), SceneLoadError> {
        self.remaining = self.remaining.checked_sub(count).ok_or_else(|| {
            SceneLoadError::new(format!(
                "instance expansion exceeds {MAX_INSTANCE_ENTITIES} entities"
            ))
        })?;
        Ok(())
    }
}

/// One prefab read and prepared for a container: prefixed ids, remapped
/// parent links, parsed components and the canonical path (cycle key).
struct PreparedInstance {
    key: PathBuf,
    /// Path as written in the instance, for error messages.
    source: String,
    /// Shared with the cache: overrides alone force a private copy.
    prefab: std::sync::Arc<Scene>,
    ids: Vec<String>,
    remap: HashMap<String, String>,
    components: Vec<crate::components::ParsedComponents>,
}

/// Resolves, reads, overrides and prefixes one prefab; nothing is spawned.
fn prepare_instance(
    session: &EditorSession,
    container: Entity,
    instance: &ornis_assets::InstanceDesc,
    expander: &mut Expander,
    depth: usize,
) -> Result<PreparedInstance, SceneLoadError> {
    let (key, prefab) = load_prefab(session, instance, expander, depth)?;
    // Reject an oversized prefab before parsing its components (the charge
    // itself happens at spawn, once all limits passed).
    expander.budget.ensure(prefab.entities.len())?;
    // Containers always have a scene id; the fallback stays handle-free.
    let container_id = match session.scene_ids.get(&container) {
        Some(id) => id.clone(),
        None => ornis_assets::IdAllocator::with_existing(session.scene_ids.values().cloned())
            .derive("instance"),
    };
    let source_ids = prefab
        .resolved_ids()
        .map_err(|error| SceneLoadError::new(format!("instance '{}': {error}", instance.scene)))?;
    let remap: HashMap<String, String> = source_ids
        .iter()
        .map(|id| (id.clone(), format!("{container_id}/{id}")))
        .collect();
    let ids: Vec<String> = source_ids
        .iter()
        .map(|id| remap.get(id).cloned().unwrap_or_else(|| id.clone()))
        .collect();
    // Prefixed ids must be free: a silent rename would break `remap`.
    for id in &ids {
        if session.id_entities.contains_key(id) {
            return Err(SceneLoadError::new(format!(
                "instance '{}': member id '{id}' already exists",
                instance.scene
            )));
        }
    }
    // A Model referenced by the prefab reads a file too: same sandbox.
    for desc in &prefab.entities {
        if let Some(model) = component_from_json::<ornis_assets::ModelRef>(
            &desc.components,
            ornis_assets::ModelRef::NAME,
        ) {
            check_reference_path(&session.scene_roots, "model", &model.path)?;
        }
    }
    let mut components = Vec::with_capacity(ids.len());
    for (desc, id) in prefab.entities.iter().zip(&ids) {
        components.push(crate::components::parse_scene_components(
            id,
            &desc.components,
        )?);
    }
    Ok(PreparedInstance {
        key,
        source: instance.scene.clone(),
        prefab,
        ids,
        remap,
        components,
    })
}

/// Resolves, sandboxes, cycle-checks and reads one prefab, applies its
/// overrides and validates that it carries no environment components.
/// Returns the canonical key (for the cycle stack) and the prefab.
fn load_prefab(
    session: &EditorSession,
    instance: &ornis_assets::InstanceDesc,
    expander: &mut Expander,
    depth: usize,
) -> Result<(PathBuf, std::sync::Arc<Scene>), SceneLoadError> {
    // One place builds the prefixed error, so every failure names the prefab.
    let fail = |error: &dyn std::fmt::Display| instance_error(&instance.scene, error);
    if depth >= MAX_INSTANCE_DEPTH {
        return Err(SceneLoadError::new(format!(
            "instance '{}': nested deeper than {MAX_INSTANCE_DEPTH}",
            instance.scene
        )));
    }
    let resolved = ScenePath::resolve(&session.scene_roots, &instance.scene)
        .map_err(|error| fail(&error))?
        .as_path()
        .to_path_buf();
    // Canonical when the file exists, so `A -> ./A` is still a cycle.
    let key = resolved.canonicalize().unwrap_or_else(|_| resolved.clone());
    // The sandbox verdict above was lexical-ish; re-check the real path.
    ensure_inside_sandbox(&session.scene_roots, &key)?;
    if expander.stack.contains(&key) {
        return Err(SceneLoadError::new(format!(
            "instance '{}': cyclic scene instance",
            instance.scene
        )));
    }
    // Parsed once per file even when several instances share it;
    // overrides alone need a private copy.
    let mut prefab = expander.prefab(&key, &instance.scene)?;
    if !instance.overrides.is_empty() {
        let mut owned = (*prefab).clone();
        apply_instance_overrides(&mut owned, &instance.overrides, &instance.scene)?;
        prefab = std::sync::Arc::new(owned);
    }
    // Pre-S5 the environment is root-scene state: a prefab light or camera
    // would bypass the single-camera rule and the environment derivation.
    // The instance+Model rule applies to prefabs exactly as to the root
    // scene (an override may have introduced either).
    for entity in &prefab.entities {
        crate::components::reject_instance_and_model(entity)?;
        for name in ["Light", "Camera"] {
            if entity.components.contains_key(name) {
                return Err(SceneLoadError::new(format!(
                    "instance '{}': `{name}` inside a prefab is not supported yet",
                    instance.scene
                )));
            }
        }
    }
    Ok((key, prefab))
}

/// Spawns a prepared prefab under `container`, links its own parents and
/// recurses into its nested instances.
fn spawn_instance(
    session: &mut EditorSession,
    container: Entity,
    mut prepared: PreparedInstance,
    expander: &mut Expander,
    depth: usize,
) -> Result<Vec<Entity>, SceneLoadError> {
    expander.budget.charge(prepared.prefab.entities.len())?;
    let components = std::mem::take(&mut prepared.components);
    let legacy = prepared.prefab.format == ornis_assets::SCENE_FORMAT_LEGACY;
    let mut by_id = HashMap::new();
    let mut created = Vec::new();
    for ((desc, id), parsed) in prepared
        .prefab
        .entities
        .iter()
        .zip(&prepared.ids)
        .zip(components)
    {
        let entity = spawn_scene_entity(session, desc, id, parsed, legacy)?;
        by_id.insert(id.clone(), entity);
        created.push(entity);
    }
    link_instance_parents(session, container, &prepared, &by_id)?;
    created.extend(expand_instance_children(
        session, &prepared, &by_id, expander, depth,
    )?);
    Ok(created)
}

/// Links the prefab's own parent ids; its roots hang under `container`.
fn link_instance_parents(
    session: &mut EditorSession,
    container: Entity,
    prepared: &PreparedInstance,
    by_id: &HashMap<String, Entity>,
) -> Result<(), SceneLoadError> {
    let store = session
        .store_mut()
        .ok_or_else(|| SceneLoadError::new("editor world has no component store"))?;
    for (desc, id) in prepared.prefab.entities.iter().zip(&prepared.ids) {
        let Some(&entity) = by_id.get(id) else {
            return Err(SceneLoadError::new(format!(
                "instance '{}': missing spawn handle for '{id}'",
                prepared.source
            )));
        };
        let parent = match desc.parent_id() {
            Some(parent_id) => {
                let target = prepared.remap.get(parent_id).ok_or_else(|| {
                    SceneLoadError::new(format!(
                        "instance '{}': dangling parent '{parent_id}'",
                        prepared.source
                    ))
                })?;
                *by_id.get(target).ok_or_else(|| {
                    SceneLoadError::new(format!(
                        "instance '{}': dangling parent '{parent_id}'",
                        prepared.source
                    ))
                })?
            }
            None => container,
        };
        set_parent(store, entity, parent)
            .map_err(|error| SceneLoadError::new(format!("entity '{id}': {error}")))?;
    }
    Ok(())
}

/// Recurses into the prefab's nested instances and Model references (their
/// paths are workspace-relative and were sandboxed in `prepare_instance`).
fn expand_instance_children(
    session: &mut EditorSession,
    prepared: &PreparedInstance,
    by_id: &HashMap<String, Entity>,
    expander: &mut Expander,
    depth: usize,
) -> Result<Vec<Entity>, SceneLoadError> {
    let mut created = Vec::new();
    for (desc, id) in prepared.prefab.entities.iter().zip(&prepared.ids) {
        let Some(&node_entity) = by_id.get(id) else {
            return Err(SceneLoadError::new(format!(
                "instance '{}': missing spawn handle for '{id}'",
                prepared.source
            )));
        };
        let mut members = Vec::new();
        if let Some(nested) = desc.instance.clone() {
            members.extend(expand_instance(
                session,
                node_entity,
                &nested,
                expander,
                depth + 1,
            )?);
            session.instance_descs.insert(node_entity, nested);
        }
        if let Some(model) = component_from_json::<ornis_assets::ModelRef>(
            &desc.components,
            ornis_assets::ModelRef::NAME,
        ) {
            members.extend(spawn_model_reference(
                session,
                node_entity,
                &model.path,
                &mut expander.budget,
            )?);
        }
        // One registration path for every member, of either kind.
        session.instance_members.extend(members.iter().copied());
        created.extend(members);
    }
    Ok(created)
}

/// Applies an instance's point overrides to the prefab: `Component` targets
/// the prefab root, `node.Component` the node with that prefab-local id.
fn apply_instance_overrides(
    prefab: &mut Scene,
    overrides: &BTreeMap<String, Value>,
    source: &str,
) -> Result<(), SceneLoadError> {
    if overrides.is_empty() {
        return Ok(());
    }
    let ids = prefab
        .resolved_ids()
        .map_err(|error| instance_error(source, error))?;
    // A `Component` override targets "the" root, so the exactly-one-root
    // requirement only applies when such a key exists: a multi-root prefab is
    // otherwise valid (a forest), and node overrides address it by id.
    let root = if overrides.keys().any(|key| !key.contains('.')) {
        let roots: Vec<usize> = prefab
            .entities
            .iter()
            .enumerate()
            .filter(|(_, entity)| entity.parent_id().is_none())
            .map(|(index, _)| index)
            .collect();
        match roots.as_slice() {
            [root] => Some(*root),
            _ => {
                return Err(SceneLoadError::new(format!(
                    "instance '{source}': a root override needs exactly one root entity, found {}",
                    roots.len()
                )));
            }
        }
    } else {
        None
    };
    for (key, value) in overrides {
        // Last dot: node ids may contain dots (`arm.left`), component names
        // never do.
        let (target, component) = match key.rsplit_once('.') {
            Some((node, component)) => {
                let index = ids.iter().position(|id| id == node).ok_or_else(|| {
                    SceneLoadError::new(format!(
                        "instance '{source}': override names unknown node '{node}'"
                    ))
                })?;
                (index, component)
            }
            None => (
                root.ok_or_else(|| {
                    SceneLoadError::new(format!(
                        "instance '{source}': root override without a single root entity"
                    ))
                })?,
                key.as_str(),
            ),
        };
        prefab.entities[target]
            .components
            .insert(component.to_owned(), value.clone());
        prefab.entities[target]
            .sync_view_from_components()
            .map_err(|error| instance_error(source, error))?;
    }
    Ok(())
}

/// `root` and every descendant, cycle-safe, in `Children` order.
fn subtree_entities(store: &SmartStore, root: Entity) -> Vec<Entity> {
    let Some(children) = store.read_lane::<ornis_core::hierarchy::Children>() else {
        return vec![root];
    };
    let mut out = vec![root];
    let mut seen: HashSet<Entity> = [root].into_iter().collect();
    let mut index = 0;
    while index < out.len() {
        let entity = out[index];
        index += 1;
        if let Some(kids) = children.get(entity) {
            for kid in &kids.0 {
                if seen.insert(*kid) {
                    out.push(*kid);
                }
            }
        }
    }
    out
}

fn handle_custom(
    world: &mut EditorSession,
    cmd_type: &EditorCommand,
    json_data: &str,
    ev_tx: &Sender<GameEvent>,
) -> CommandOutcome {
    let data = match parse_data(json_data) {
        Ok(data) => data,
        Err(e) => {
            emit_error(ev_tx, cmd_type.as_str(), &e);
            return CommandOutcome::failure(e);
        }
    };
    match cmd_type.as_str() {
        "create_entity" => match cmd_create_entity(world, &data) {
            Ok(payload) => {
                emit(ev_tx, "entity_created", payload);
                publish_state(world, ev_tx);
                CommandOutcome::success()
            }
            Err(e) => {
                emit_error(ev_tx, cmd_type.as_str(), &e);
                CommandOutcome::failure(e)
            }
        },
        "destroy_entity" => match cmd_destroy_entity(world, &data) {
            Ok(payload) => {
                emit(ev_tx, "entity_destroyed", payload);
                publish_state(world, ev_tx);
                CommandOutcome::success()
            }
            Err(e) => {
                emit_error(ev_tx, cmd_type.as_str(), &e);
                CommandOutcome::failure(e)
            }
        },
        "list_entities" => {
            let payload = list_entities_json(world);
            emit(ev_tx, "entity_list", payload);
            CommandOutcome::success()
        }
        "save_scene" => {
            let path = match command_path(&world.scene_roots, &data) {
                Ok(path) => path,
                Err(e) => {
                    let message = e.to_string();
                    emit_error(ev_tx, cmd_type.as_str(), &message);
                    return CommandOutcome::failure(message);
                }
            };
            // The first save of a legacy scene rewrites the whole file in
            // format 1; announce that instead of leaving it a silent diff.
            // "Save As" to another path is not a migration of the source.
            let migrated = world.would_migrate(path.as_path());
            match world.save_scene_file(&path) {
                Ok(()) => {
                    emit(
                        ev_tx,
                        "scene_saved",
                        serde_json::json!({
                            "path": path.as_path().display().to_string(),
                            "version": world.version,
                            "migrated": migrated,
                        })
                        .to_string(),
                    );
                    // Projection warnings of the save (lost attachment,
                    // possible skew) reach the editor console too.
                    for warning in world.take_pending_warnings() {
                        emit(
                            ev_tx,
                            "warning",
                            serde_json::json!({"message": warning}).to_string(),
                        );
                    }
                    CommandOutcome::success()
                }
                Err(e) => {
                    world.take_pending_warnings();
                    emit_error(ev_tx, cmd_type.as_str(), &e.to_string());
                    CommandOutcome::failure(e.to_string())
                }
            }
        }
        "bake_scene" => bake_scene_command(world, &data, ev_tx),
        "load_scene" => {
            let path = match command_path(&world.scene_roots, &data) {
                Ok(path) => path,
                Err(e) => {
                    let message = e.to_string();
                    emit_error(ev_tx, cmd_type.as_str(), &message);
                    return CommandOutcome::failure(message);
                }
            };
            // A load rebuilds the world in Edit; when it interrupts
            // Play/Paused the mode reset must be announced, not left for
            // the UI to discover by polling `/api/status`.
            let was_active = !world.mode().is_edit();
            match world.load_scene_file(&path) {
                Ok(count) => {
                    emit(
                        ev_tx,
                        "scene_loaded",
                        serde_json::json!({
                            "path": path.as_path().display().to_string(),
                            "version": world.version,
                            "entity_count": count,
                        })
                        .to_string(),
                    );
                    if was_active {
                        publish_mode(world, ev_tx);
                    } else {
                        publish_state(world, ev_tx);
                    }
                    CommandOutcome::success()
                }
                Err(e) => {
                    emit_error(ev_tx, cmd_type.as_str(), &e.to_string());
                    CommandOutcome::failure(e.to_string())
                }
            }
        }
        "play" => {
            world.play();
            publish_mode(world, ev_tx);
            CommandOutcome::success()
        }
        "pause" => {
            world.pause();
            publish_mode(world, ev_tx);
            CommandOutcome::success()
        }
        "stop" => {
            world.stop();
            publish_mode(world, ev_tx);
            CommandOutcome::success()
        }
        other => {
            emit_error(ev_tx, other, "unknown command");
            CommandOutcome::failure("unknown command")
        }
    }
}

/// `bake_scene` command: `path` is the source scene, `target` the
/// self-contained output written by [`EditorSession::bake_scene_file`],
/// `overwrite` (default `false`) allows replacing an existing target.
///
/// The source is read from disk (unsaved edits are not baked) and the bake
/// runs synchronously on the command thread: a large scene delays the
/// commands queued behind it (the live world is untouched, but the editor
/// loop is not).
fn bake_scene_command(
    world: &mut EditorSession,
    data: &Value,
    ev_tx: &Sender<GameEvent>,
) -> CommandOutcome {
    let fail = |ev_tx: &Sender<GameEvent>, message: String| {
        emit_error(ev_tx, "bake_scene", &message);
        CommandOutcome::failure(message)
    };
    // The event reports the paths as the client sent them, not host absolute
    // paths (the sandbox roots are an implementation detail).
    let source_raw = data
        .get("path")
        .and_then(Value::as_str)
        .unwrap_or("editor/scene.ron")
        .to_owned();
    let path = match command_path(&world.scene_roots, data) {
        Ok(path) => path,
        Err(e) => return fail(ev_tx, e.to_string()),
    };
    let target_raw = match opt_string(data, "target") {
        Ok(Some(target)) => target,
        Ok(None) => return fail(ev_tx, "'target': required".to_owned()),
        Err(e) => return fail(ev_tx, e),
    };
    let target = match ScenePath::resolve(&world.scene_roots, &target_raw) {
        Ok(target) => target,
        Err(e) => return fail(ev_tx, e.to_string()),
    };
    let overwrite = match data.get("overwrite") {
        None | Some(Value::Null) => false,
        Some(Value::Bool(overwrite)) => *overwrite,
        Some(_) => return fail(ev_tx, "'overwrite': expected a boolean".to_owned()),
    };
    match world.bake_scene_file(&path, &target, overwrite) {
        Ok(entity_count) => {
            emit(
                ev_tx,
                "scene_baked",
                serde_json::json!({
                    "path": source_raw,
                    "target": target_raw,
                    "entity_count": entity_count,
                })
                .to_string(),
            );
            CommandOutcome::success()
        }
        Err(e) => {
            emit_error(ev_tx, "bake_scene", &e.to_string());
            CommandOutcome::failure(e.to_string())
        }
    }
}

fn cmd_create_entity(world: &mut EditorSession, data: &Value) -> Result<String, String> {
    let name = opt_string(data, "name")?;
    // Optional component overrides by registry name. Everything is
    // parsed BEFORE the spawn so a bad payload leaves the world (and
    // its version) untouched.
    let overrides = match data.get("components") {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Object(map)) => parse_overrides(map)?,
        Some(_) => return Err("'components': expected an object".into()),
    };
    if overrides
        .iter()
        .any(|(meta, _)| meta.name() == ornis_assets::ModelRef::NAME)
    {
        return Err(
            "Model references are expanded on load: edit the scene file and reload".to_owned(),
        );
    }
    let entity = world.spawn(name);
    {
        let Some(store) = world.store_mut() else {
            return Err("SmartStore not registered".into());
        };
        for (meta, boxed) in overrides {
            // Parsed from the same meta — the box type always matches.
            meta.insert_any(store, entity, boxed);
        }
        // Overrides may have replaced the mesh or set an explicit collider:
        // rebuild the body from the final lanes (velocity is fresh here).
        resync_collider_body(store, entity);
    }
    Ok(serde_json::json!({
        "id": entity.id(),
        "generation": entity.generation(),
        "name": world.name_of(entity),
    })
    .to_string())
}

fn cmd_destroy_entity(world: &mut EditorSession, data: &Value) -> Result<String, String> {
    let entity = resolve_entity(world, data)?;
    reject_member_mutation(world, entity)?;
    world.despawn(entity.id(), entity.generation());
    Ok(serde_json::json!({"id": entity.id(), "generation": entity.generation()}).to_string())
}

/// Validate `id` + `generation` against the store's allocator.
fn resolve_entity(world: &EditorSession, data: &Value) -> Result<Entity, String> {
    let id = data
        .get("id")
        .and_then(Value::as_u64)
        .ok_or("missing or invalid 'id'")? as u32;
    let generation = data
        .get("generation")
        .and_then(Value::as_u64)
        .ok_or("missing or invalid 'generation'")? as u32;
    let entity = Entity::new_with_gen(id, generation);
    let alive = world.store().is_some_and(|store| store.is_alive(entity));
    if !alive {
        return Err(format!("entity {id}:{generation} not found"));
    }
    Ok(entity)
}

/// One entity entry: `id`/`generation` plus a map
/// «registry name → serde-canonical component JSON» — generic over the
/// registered component set (registry ops, no per-type code) — plus the
/// `editor` marks object ([`EditorMarks`]: `{"editor_only": …,
/// `"selected": …, `"hovered": …}`, always present). Editor chrome
/// ([`EditorOnly`](ornis_editor::EditorOnly)) is listed here like any
/// entity — the replica draws gizmos and selection from these labels —
/// while [`to_scene`] filters it out of the saved scene.
fn entity_json(
    store: &SmartStore,
    entity: Entity,
    parent: Option<u32>,
    instance_member: bool,
) -> Value {
    let mut components = serde_json::Map::new();
    for meta in REGISTRY.iter() {
        // A serialization error is unreachable for plain data structs.
        if let Ok(Some(value)) = meta.get_json(store, entity) {
            components.insert(meta.name().to_string(), value);
        }
    }
    let editor = serde_json::to_value(EditorMarks::of(store, entity)).unwrap_or(Value::Null);
    let mut object = serde_json::Map::new();
    object.insert("id".to_owned(), entity.id().into());
    object.insert("generation".to_owned(), entity.generation().into());
    object.insert("components".to_owned(), Value::Object(components));
    object.insert("editor".to_owned(), editor);
    object.insert(
        "parent".to_owned(),
        serde_json::to_value(parent).unwrap_or(Value::Null),
    );
    // Same shape as `EntitySnapshot` (the field is skipped when false).
    if instance_member {
        object.insert("instance_member".to_owned(), Value::Bool(true));
    }
    Value::Object(object)
}

/// Read a typed component of `entity` from the store (test helper: the
/// production paths go through the registry).
#[cfg(test)]
fn read_component<T: 'static + Clone + Send + Sync>(
    store: &SmartStore,
    entity: Entity,
) -> Option<T> {
    store
        .read_lane::<T>()
        .and_then(|lane| lane.get(entity).cloned())
}

/// Typed commands resolve an entity by id among the alive ones;
/// a supplied generation must match (id-only matches any generation).
fn resolve_alive(alive: &[Entity], id: u32, generation: Option<u32>) -> Result<Entity, String> {
    alive
        .iter()
        .find(|e| e.id() == id && generation.is_none_or(|g| e.generation() == g))
        .copied()
        .ok_or_else(|| format!("entity {id} not found"))
}

/// `list_entities` payload: entity count plus `{id, generation, name}` rows.
fn list_entities_json(world: &EditorSession) -> String {
    let entities: Vec<Value> = world
        .alive
        .iter()
        .map(|&e| {
            serde_json::json!({
                "id": e.id(),
                "generation": e.generation(),
                "name": world.name_of(e),
            })
        })
        .collect();
    serde_json::json!({"count": entities.len(), "entities": entities}).to_string()
}

// ═══════════════════════════════════════════════════════════════════════════
// Component defaults / JSON (de)serialization helpers
// ═══════════════════════════════════════════════════════════════════════════

/// (Re)builds the entity's solver body from its current lanes through
/// the shared projection ([`ornis_physics::colliders::body_for`]):
/// an explicit [`ColliderDesc`] lane entry wins, else the exact auto
/// recipe applies, and [`BodyDesc`] supplies the authored mass. The lane
/// body's velocity state survives the rebuild. `Collider::None` removes
/// the body; a broken collider or no recipe leaves the lane as-is.
///
/// The pose is the world pose: a child uses its propagated
/// [`ornis_core::GlobalTransform`], a root its own [`TransformDesc`]
/// (the two coincide for roots). `build_scene_body` at load follows the
/// same rule.
fn resync_collider_body(store: &mut SmartStore, entity: Entity) {
    let has_parent = store
        .read_lane::<ChildOf>()
        .is_some_and(|lane| lane.contains(entity));
    let world_pose = if has_parent {
        store
            .read_lane::<ornis_core::GlobalTransform>()
            .and_then(|lane| lane.get(entity).copied())
            .map(|global| TransformDesc {
                translation: global.translation,
                rotation: global.rotation,
                scale: global.scale,
            })
    } else {
        None
    };
    let Some(transform) = world_pose.or_else(|| {
        store
            .read_lane::<TransformDesc>()
            .and_then(|lane| lane.get(entity).cloned())
    }) else {
        return;
    };
    let Some(mesh) = store
        .read_lane::<MeshDesc>()
        .and_then(|lane| lane.get(entity).cloned())
    else {
        return;
    };
    let collider = store
        .read_lane::<ColliderDesc>()
        .and_then(|lane| lane.get(entity).cloned());
    let mass = match store
        .read_lane::<BodyDesc>()
        .and_then(|lane| lane.get(entity).copied())
    {
        Some(BodyDesc::Dynamic { mass }) => mass.get(),
        _ => 0.0,
    };
    let previous = store
        .read_lane::<RigidBody>()
        .and_then(|lane| lane.get(entity).cloned());
    // An explicit `None` means "no body": drop the solver entry instead of
    // keeping a stale auto-recipe body.
    if matches!(collider, Some(ColliderDesc::None)) {
        if let Some(mut lane) = store.write_lane::<RigidBody>() {
            lane.remove(entity);
        }
        return;
    }
    // A broken collider (`Err`) leaves the lane as-is, like the
    // no-recipe (`Ok(None)`) case — failed edits never clear physics.
    if let Ok(Some(mut body)) =
        ornis_physics::colliders::body_for(&transform, &mesh, collider.as_ref(), mass)
    {
        if let Some(prev) = previous {
            body.velocity = prev.velocity;
            body.angular_velocity = prev.angular_velocity;
        }
        store.insert(entity, body);
    }
}

fn default_transform() -> TransformDesc {
    TransformDesc::IDENTITY
}

fn default_mesh() -> MeshDesc {
    MeshDesc::Sphere {
        radius: PositiveF32::expect_valid(1.0),
        segments: DEFAULT_SPHERE_SEGMENTS,
        rings: DEFAULT_SPHERE_RINGS,
    }
}

/// Tessellation of the gizmo handle spheres (the shared batch takes the max).
const GIZMO_SEGMENTS: u32 = 8;
const GIZMO_RINGS: u32 = 6;
/// Axis colours: X red, Y green, Z blue; plane handles use their normal.
const GIZMO_X_COLOR: [f32; 3] = [0.85, 0.2, 0.2];
const GIZMO_Y_COLOR: [f32; 3] = [0.25, 0.8, 0.3];
const GIZMO_Z_COLOR: [f32; 3] = [0.25, 0.45, 0.95];
/// Handle roughness and the fraction of the axis colour emitted.
const GIZMO_ROUGHNESS: f32 = 0.35;
const GIZMO_EMISSION: f32 = 0.25;

/// Display name of a gizmo handle (session tree filters chrome, but names
/// keep snapshots readable in tests and logs).
fn gizmo_name(handle: GizmoHandle) -> String {
    format!(
        "Gizmo {:?} {:?} {:?}",
        handle.mode, handle.space, handle.axis
    )
}

/// Handles start collapsed; the layout system places them each frame.
fn gizmo_hidden_transform() -> TransformDesc {
    TransformDesc {
        scale: Vec3::ZERO,
        ..TransformDesc::IDENTITY
    }
}

/// Axis colour of a handle (X/red, Y/green, Z/blue; planes by normal).
fn gizmo_material(axis: GizmoAxis) -> MaterialDesc {
    let color = match axis {
        GizmoAxis::X | GizmoAxis::Yz => GIZMO_X_COLOR,
        GizmoAxis::Y | GizmoAxis::Xz => GIZMO_Y_COLOR,
        GizmoAxis::Z | GizmoAxis::Xy => GIZMO_Z_COLOR,
    };
    MaterialDesc::Dielectric {
        base_color: color,
        roughness: Clamped01::new(GIZMO_ROUGHNESS),
        emission: color.map(|channel| channel * GIZMO_EMISSION),
        metallic: ornis_core::Metallic::new(0.0),
    }
}

fn default_material() -> MaterialDesc {
    MaterialDesc::Dielectric {
        base_color: [HALF, HALF, HALF],
        roughness: Clamped01::new(HALF),
        emission: [0.0, 0.0, 0.0],
        metallic: ornis_core::Metallic::new(0.0),
    }
}

/// Registers the skeletal animation lanes up front (hot
/// [`Skeleton`]/[`JointPose`]/[`SkinnedMesh`]/[`SkelPlayer`]/[`Animator`],
/// cold [`SkelClip`]): mirrors the
/// [`install_object_animation`](crate::install_object_animation) pattern
/// (`register` for hot lanes, `register_cold` for cold ones), so glTF
/// wiring only inserts. `AnimPlayer`/`AnimClip` stay with
/// `install_object_animation`.
fn ensure_anim_lanes(store: &mut SmartStore) {
    store.register::<Skeleton>();
    store.register::<JointPose>();
    store.register::<SkinnedMesh>();
    store.register::<ornis_animation::MorphWeights>();
    store.register::<SkelPlayer>();
    store.register::<Animator>();
    store.register_cold::<SkelClip>();
}

/// Scene path override from a `save_scene`/`load_scene` payload
/// (`{"path": "…"}`); defaults to `editor/scene.ron` — the file the WASM
/// viewport renders. A non-string `path` is ignored (falls back to the
/// default) like any other soft payload flaw.
///
/// Resolution is the session-side (defense-in-depth) sandbox check: `..`
/// and absolute paths escaping `<workspace>/assets` or
/// `<workspace>/editor` are a typed [`ScenePathError`], never a panic.
/// The HTTP backend already drops escaping paths fail-fast in
/// `build_command`, so a rejection here only triggers for direct
/// `UiCommand` senders.
fn command_path(roots: &SceneRoots, data: &Value) -> Result<ScenePath, ScenePathError> {
    match data.get("path").and_then(Value::as_str) {
        Some(raw) => ScenePath::resolve(roots, raw),
        None => ScenePath::resolve(roots, "editor/scene.ron"),
    }
}

/// Parse the command payload; an empty body means `{}`.
fn parse_data(json_data: &str) -> Result<Value, String> {
    if json_data.trim().is_empty() {
        return Ok(Value::Object(Default::default()));
    }
    let v: Value = serde_json::from_str(json_data).map_err(|e| format!("invalid JSON: {e}"))?;
    if !v.is_object() {
        return Err("command data must be a JSON object".into());
    }
    Ok(v)
}

fn opt_string(data: &Value, key: &str) -> Result<Option<String>, String> {
    match data.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v
            .as_str()
            .map(|s| Some(s.to_string()))
            .ok_or_else(|| format!("'{key}': expected a string")),
    }
}

/// A validated `create_entity` override: registry entry + boxed component.
type ParsedOverrides = Vec<(&'static ComponentMeta, Box<dyn std::any::Any>)>;

/// Deserialize component overrides of `create_entity`, registry-keyed.
/// Everything is validated here — before the entity is spawned — so a
/// bad payload leaves the world untouched (module-doc invariant).
fn parse_overrides(map: &serde_json::Map<String, Value>) -> Result<ParsedOverrides, String> {
    let mut parsed = Vec::with_capacity(map.len());
    for (type_name, payload) in map {
        let meta = REGISTRY
            .by_name(type_name)
            .ok_or_else(|| format!("unknown component '{type_name}'"))?;
        let boxed = meta.parse_json(payload).map_err(|e| e.to_string())?;
        parsed.push((meta, boxed));
    }
    Ok(parsed)
}

// ═══════════════════════════════════════════════════════════════════════════
// Startup
// ═══════════════════════════════════════════════════════════════════════════

/// Workspace root anchor for scene files: this crate lives at
/// `crates/app`, so its manifest dir is two levels below the root (the
/// same `../../` convention as `editor-backend`'s asset root). Ancestor
/// indexing keeps the path free of `..` segments, so default
/// `scene_saved`/`scene_loaded` payloads report clean paths.
fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")))
}

/// Default scene file for the `save_scene`/`load_scene` commands:
/// `editor/scene.ron` — the scene the WASM viewport renders at startup.
/// Test-only: production resolution goes through the sandboxed
/// [`ScenePath`](editor_backend::remote::ScenePath).
#[cfg(test)]
fn scene_file_path() -> PathBuf {
    workspace_root().join("editor/scene.ron")
}

/// Backup file of a scene: `<name>.bak` next to it (written once before a
/// legacy → format 1 migration).
fn backup_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".bak");
    PathBuf::from(name)
}

/// Whether `a` and `b` name the same file.
///
/// Canonicalized when both exist (symlinks and `..` collapse), lexical
/// equality otherwise: a not-yet-existing target can only alias a source
/// that also does not exist, and a bake source is always readable.
fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

/// Write `contents` to `path` atomically: a sibling `<name>.tmp` file is
/// written first and renamed over the target, so a failed write leaves the
/// previous scene file intact (or no file at all).
fn atomic_write(path: &Path, contents: &str) -> Result<(), SceneFileError> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    fs::write(&tmp, contents).map_err(|e| SceneFileError::Write {
        path: path.display().to_string(),
        reason: e.to_string(),
    })?;
    fs::rename(&tmp, path).map_err(|e| SceneFileError::Rename {
        path: path.display().to_string(),
        reason: e.to_string(),
    })
}

/// Startup scene RON: `editor/scene.ron` (the initial scene for the live
/// editor/WASM snapshot), falling back to `assets/scene.ron`.
fn startup_scene_ron() -> Option<String> {
    let root = workspace_root();
    ["editor/scene.ron", "assets/scene.ron"]
        .iter()
        .find_map(|rel| fs::read_to_string(root.join(rel)).ok())
}

/// Watches one file for external edits (phase 7, minimal): the
/// editor-world loop already wakes every 16 ms, so a cheap mtime poll
/// needs no `notify` dependency. Serves the scene file (frontend clients
/// pick the reload up through the normal versioned `/api/scene`
/// snapshots).
struct FileWatch {
    path: PathBuf,
    last_mtime: Option<SystemTime>,
}

impl FileWatch {
    /// Starts watching `path`, baselining the current mtime so the
    /// already-loaded content does not trigger an instant reload.
    fn new(path: PathBuf) -> Self {
        Self {
            last_mtime: fs::metadata(&path).and_then(|m| m.modified()).ok(),
            path,
        }
    }

    /// Returns `true` once when the file changed since the last poll: a
    /// newer mtime, or a file that appeared after being missing.
    fn poll(&mut self) -> bool {
        let current = fs::metadata(&self.path).and_then(|m| m.modified()).ok();
        if current != self.last_mtime {
            self.last_mtime = current;
            return current.is_some();
        }
        false
    }
}

/// Reloads the root scene when it or one of its prefabs changed on disk.
///
/// The root file goes through the self-save gate and always applies: it is the
/// source of truth of the whole scene, so an external edit wins even during
/// Play/Paused (the reload resets the mode). A prefab edit bypasses the gate
/// (the root file itself did not change, so a pending save fingerprint must
/// not swallow the reload) and is deferred while Play/Paused is active: the
/// prefab watchers are left unpolled, so the pending change fires after Stop
/// instead of silently resetting the mode and dropping the Play snapshot
/// mid-simulation.
///
/// Every prefab watcher is polled, without short-circuit: an unpolled watcher
/// keeps its stale mtime baseline and fires again on the next tick, a second
/// reload and a duplicate error for a broken prefab.
///
/// Both reloads replace the whole Edit world, so unsaved edits are lost,
/// exactly like an external edit of the root file. The session tracks no dirty
/// flag, so a prefab reload cannot ask first and only announces the loss with
/// a `warning` event after it succeeded.
fn poll_scene_watches(
    world: &mut EditorSession,
    scene_watch: &mut Option<FileWatch>,
    prefab_watches: &mut [FileWatch],
    ev_tx: &Sender<GameEvent>,
) {
    let mut root_reloaded = false;
    if scene_watch.as_mut().is_some_and(FileWatch::poll)
        && let Some(watch) = scene_watch.as_ref()
    {
        // The watcher only observes workspace scene files, so this resolve
        // is a fail-closed formality (defense in depth).
        match ScenePath::resolve(&world.scene_roots, &watch.path.to_string_lossy()) {
            Ok(path) => {
                root_reloaded =
                    reload_watched_scene(world, &path, ev_tx) == ReloadDecision::Reloaded;
            }
            Err(e) => eprintln!("ornis: scene hot-reload skipped: {e}"),
        }
    }
    if !world.mode().is_edit() {
        return;
    }
    // Poll every watcher: a short-circuit leaves the rest on a stale baseline.
    let changed_prefabs: Vec<PathBuf> = prefab_watches
        .iter_mut()
        .filter_map(|watch| watch.poll().then(|| watch.path.clone()))
        .collect();
    if changed_prefabs.is_empty() || root_reloaded {
        return;
    }
    // A skipped self-save (or a failed root reload) leaves the world as it
    // was, so a prefab edit in the same tick still has to apply.
    let Some(source) = watched_source_path(world) else {
        return;
    };
    match ScenePath::resolve(&world.scene_roots, &source.to_string_lossy()) {
        Ok(path) => {
            if reload_scene_file(world, &path, ev_tx) == ReloadDecision::Reloaded {
                emit_prefab_reload_warning(ev_tx, &changed_prefabs);
            }
        }
        Err(e) => eprintln!("ornis: prefab hot-reload skipped: {e}"),
    }
}

/// Announces a prefab-triggered reload after the fact: it already replaced the
/// Edit world, so the user must know their unsaved edits are gone (there is no
/// dirty flag to confirm against).
fn emit_prefab_reload_warning(ev_tx: &Sender<GameEvent>, prefabs: &[PathBuf]) {
    let names = prefabs
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>()
        .join(", ");
    emit(
        ev_tx,
        "warning",
        serde_json::json!({
            "message": format!(
                "scene reloaded after a prefab edit ({names}): unsaved edits were discarded"
            ),
        })
        .to_string(),
    );
}

/// The file the current world was loaded from: the session's source path
/// when known, the default scene file otherwise. A prefab edit must reload
/// *that* scene, not whatever `editor/scene.ron` happens to be.
fn watched_source_path(world: &EditorSession) -> Option<PathBuf> {
    world.loaded_path.clone().or_else(watched_scene_path)
}

/// Keeps the prefab watchers in step with the world: a `load_scene`, an asset
/// reload or a Stop changes `reference_paths`, and the watchers must follow
/// on the next tick (not only after a hot-reload).
fn sync_prefab_watches(world: &EditorSession, prefab_watches: &mut Vec<FileWatch>) {
    let same = prefab_watches
        .iter()
        .map(|watch| watch.path.as_path())
        .eq(world.reference_paths().iter().map(PathBuf::as_path));
    if !same {
        *prefab_watches = reference_watches(world);
    }
}

/// One watcher per prefab file read by the last load of `world`.
fn reference_watches(world: &EditorSession) -> Vec<FileWatch> {
    world
        .reference_paths()
        .iter()
        .cloned()
        .map(FileWatch::new)
        .collect()
}

/// Resolves the scene file the world loads from: `editor/scene.ron`
/// preferred, `assets/scene.ron` fallback — mirrors `startup_scene_ron`.
fn watched_scene_path() -> Option<PathBuf> {
    let root = workspace_root();
    ["editor/scene.ron", "assets/scene.ron"]
        .iter()
        .map(|rel| root.join(rel))
        .find(|path| path.is_file())
}

/// Reloads the watched file into the world and publishes fresh snapshots.
/// A missing or malformed file keeps the live world untouched.
///
/// Self-save suppression: when the file's current `(mtime, size)` matches
/// the fingerprint [`EditorSession::save_scene_file`] remembered, the
/// observed change is the session's own save — the fingerprint is consumed
/// one-shot and the world (version, entity handles, physics/audio state)
/// is left untouched. Any actually different file reloads as before.
fn reload_watched_scene(
    world: &mut EditorSession,
    path: &ScenePath,
    ev_tx: &Sender<GameEvent>,
) -> ReloadDecision {
    let resolved = path.as_path();
    let current = SavedFingerprint::capture(resolved);
    if world.last_saved.as_ref() == Some(&current) {
        world.last_saved = None;
        return ReloadDecision::SkippedSelfSave;
    }
    reload_scene_file(world, path, ev_tx)
}

/// Reloads `path` without the self-save gate: a prefab edit must re-expand the
/// root scene even when the root file's own fingerprint is still pending.
fn reload_scene_file(
    world: &mut EditorSession,
    path: &ScenePath,
    ev_tx: &Sender<GameEvent>,
) -> ReloadDecision {
    let resolved = path.as_path();
    let was_active = !world.mode().is_edit();
    match world.load_scene_file(path) {
        Ok(count) => {
            // Hot-reload rebuilds the world in Edit; announce the mode reset
            // when it interrupts Play/Paused so the UI does not stay stale.
            if was_active {
                publish_mode(world, ev_tx);
            } else {
                publish_state(world, ev_tx);
            }
            eprintln!(
                "ornis: hot-reloaded {} ({} entities)",
                resolved.display(),
                count
            );
            ReloadDecision::Reloaded
        }
        Err(e) => {
            // The UI shows events, not stderr: surface the rejected reload
            // there so the user knows why the file edit did not apply.
            emit_error(ev_tx, "reload_scene", &e.to_string());
            eprintln!("ornis: scene hot-reload skipped: {e}");
            ReloadDecision::Failed
        }
    }
}

/// Spawn the `editor-world` thread: owns the world, loads the startup scene,
/// executes commands from `cmd_rx`, and advances the fixed-rate domain frame
/// host between commands until the HTTP server side drops its sender.
///
/// Loop shape (one iteration):
///
/// ```text
/// recv first command (up to ~16 ms idle wait) -> drain ready burst ->
/// poll scene watcher -> tick with measured dt -> publish when changed
/// ```
///
/// Every wake — command or idle timeout — falls through to the watcher poll
/// and the tick, so a dense command burst can delay but never starve the
/// simulation or the file watcher. The tick delta is the real wall-clock
/// time since the previous tick clamped by [`clamp_frame_dt`]; an idle loop
/// keeps its historical ~16 ms cadence.
pub fn run(cmd_rx: Receiver<UiCommand>, ev_tx: Sender<GameEvent>) -> JoinHandle<()> {
    // Prefer a named thread; fall back to an anonymous one if the OS rejects
    // the name (values move into at most one closure).
    let named = thread::Builder::new().name("editor-world".into());
    match named.spawn({
        let cmd_rx = cmd_rx.clone();
        let ev_tx = ev_tx.clone();
        move || editor_world_loop(cmd_rx, ev_tx)
    }) {
        Ok(handle) => handle,
        Err(_) => thread::spawn(move || editor_world_loop(cmd_rx, ev_tx)),
    }
}

/// Editor-world tick loop: commands, scene hot-reload, and wall-clock frames.
fn editor_world_loop(cmd_rx: Receiver<UiCommand>, ev_tx: Sender<GameEvent>) {
    let mut world = EditorSession::new();
    match startup_scene_ron() {
        Some(ron) => {
            if let Err(e) = world.load_scene_ron(&ron) {
                eprintln!("ornis: failed to load startup scene: {e}");
            }
        }
        None => eprintln!("ornis: no startup scene found, starting with an empty world"),
    }
    // Publish the initial state so the HTTP caches are live
    // before the first command arrives.
    publish_state(&world, &ev_tx);
    // The component schema is static (the registry is built once), so it
    // is published once instead of on every snapshot.
    emit(&ev_tx, "schema", schema_json());
    let mut scene_watch = watched_scene_path().map(FileWatch::new);
    // Prefabs read by the last load: an external edit re-expands the root
    // scene (the watcher above reloads it on its own file change).
    let mut prefab_watches = reference_watches(&world);
    // Wall clock for the measured tick delta (see [`clamp_frame_dt`]).
    let mut last_tick = Instant::now();
    loop {
        match cmd_rx.recv_timeout(IDLE_POLL_INTERVAL) {
            Ok(first) => world.handle_command(&first, &ev_tx),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
        // Drain the burst that queued while handling, without
        // blocking: the tick below still runs this iteration.
        let mut disconnected = false;
        loop {
            match cmd_rx.try_recv() {
                Ok(cmd) => world.handle_command(&cmd, &ev_tx),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    disconnected = true;
                    break;
                }
            }
        }
        poll_scene_watches(&mut world, &mut scene_watch, &mut prefab_watches, &ev_tx);
        sync_prefab_watches(&world, &mut prefab_watches);
        // An asset reload drained inside the tick rebuilds the world in
        // Edit; if it interrupted Play/Paused, announce the mode reset too.
        let mode_before = world.mode();
        if world
            .tick_secs(clamp_frame_dt(last_tick.elapsed()))
            .changed()
        {
            publish_after_tick(&world, mode_before, &ev_tx);
        }
        // Reload errors happen inside the tick (no event channel there):
        // forward them to the editor after it.
        for error in world.take_pending_errors() {
            emit_error(&ev_tx, "asset_reload", &error);
        }
        last_tick = Instant::now();
        if disconnected {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossbeam_channel::unbounded;
    use ornis_gameplay::{Position, Velocity};

    fn world_and_events() -> (EditorSession, Sender<GameEvent>, Receiver<GameEvent>) {
        let (ev_tx, ev_rx) = unbounded();
        (EditorSession::new(), ev_tx, ev_rx)
    }

    fn custom(cmd_type: &str, json_data: &str) -> UiCommand {
        UiCommand::Custom {
            cmd_type: cmd_type.into(),
            json_data: json_data.into(),
        }
    }

    /// Typed generic upsert (remote maps `set_component` POSTs here).
    fn set_component(
        entity_id: u32,
        generation: Option<u32>,
        type_name: &str,
        json: &str,
    ) -> UiCommand {
        UiCommand::SetComponent {
            entity_id,
            generation,
            type_name: type_name.into(),
            json_data: json.into(),
        }
    }

    /// Typed granular field write (remote maps `set_field` POSTs here).
    fn set_field(
        entity_id: u32,
        generation: Option<u32>,
        type_name: &str,
        path: &str,
        value: Value,
    ) -> UiCommand {
        UiCommand::SetField {
            entity_id,
            generation,
            type_name: type_name.into(),
            path: path.into(),
            value,
        }
    }

    /// Typed viewport selection (remote maps `select` POSTs here).
    fn select(entity_id: Option<u32>, generation: Option<u32>) -> UiCommand {
        UiCommand::Select {
            entity_id,
            generation,
        }
    }

    /// Drain all pending events from the channel.
    /// The scene snapshot of the world under test.
    fn scene_of(world: &EditorSession) -> Value {
        serde_json::from_str(&world.scene_json()).expect("scene JSON")
    }

    /// The `Transform` component of the first entity in the world's scene.
    fn transform_of(world: &EditorSession) -> Value {
        let scene = scene_of(world);
        scene["entities"][0]["components"]["Transform"].clone()
    }

    /// Asserts the transform of the first entity: position, rotation, scale.
    fn assert_transform(world: &EditorSession, translation: [f32; 3], scale: [f32; 3]) {
        let transform = transform_of(world);
        assert_f32_seq(&transform["translation"], &translation);
        assert_f32_seq(&transform["rotation"], &[0.0, 0.0, 0.0, 1.0]);
        assert_f32_seq(&transform["scale"], &scale);
    }

    /// A world with one spawned entity and the channels to talk to it.
    fn world_with_entity() -> (EditorSession, Sender<GameEvent>, Receiver<GameEvent>) {
        let (mut world, ev_tx, ev_rx) = world_and_events();
        world.handle_command(&custom("create_entity", ""), &ev_tx);
        (world, ev_tx, ev_rx)
    }

    fn drain_all(rx: &Receiver<GameEvent>) -> Vec<GameEvent> {
        std::iter::from_fn(|| rx.try_recv().ok()).collect()
    }

    /// Extract `json_data` payloads of `CustomEvent`s with the given type.
    fn custom_events(events: &[GameEvent], cmd_type: &str) -> Vec<String> {
        events
            .iter()
            .filter_map(|ev| match ev {
                GameEvent::CustomEvent {
                    cmd_type: t,
                    json_data,
                } if t.as_str() == cmd_type => Some(json_data.clone()),
                _ => None,
            })
            .collect()
    }

    /// Typed `ComponentUpdated` events as (entity_id, type_name, json_data).
    fn component_updates(events: &[GameEvent]) -> Vec<(u32, ComponentName, String)> {
        events
            .iter()
            .filter_map(|ev| match ev {
                GameEvent::ComponentUpdated {
                    entity_id,
                    type_name,
                    json_data,
                } => Some((*entity_id, type_name.clone(), json_data.clone())),
                _ => None,
            })
            .collect()
    }

    /// Float comparison: scene values are f32, JSON literals are f64.
    fn assert_f32_seq(v: &Value, expected: &[f32]) {
        let arr = v.as_array().expect("expected an array");
        assert_eq!(arr.len(), expected.len());
        for (a, b) in arr.iter().zip(expected) {
            let a = a.as_f64().expect("expected a number");
            assert!((a - f64::from(*b)).abs() < 1e-6, "{a} != {b}");
        }
    }

    fn assert_f32(v: &Value, expected: f32) {
        let a = v.as_f64().expect("expected a number");
        assert!((a - f64::from(expected)).abs() < 1e-6, "{a} != {expected}");
    }

    const FULL_TRANSFORM: &str = r#"{"translation":[1,2,3],"rotation":[0,0,0,1],"scale":[1,1,1]}"#;

    #[test]
    fn editor_session_uses_core_world_for_components_and_environment() {
        let mut world = EditorSession::new();
        let entity = world.spawn(Some("Hero".into()));

        assert!(world.world().store().is_some());
        assert!(
            world
                .world()
                .resources()
                .get::<SceneEnvironment>()
                .is_some()
        );
        assert!(
            world
                .world()
                .store()
                .expect("core World store")
                .read_lane::<TransformDesc>()
                .expect("Transform lane")
                .get(entity)
                .is_some()
        );
    }

    #[test]
    fn editor_tick_synchronizes_dynamic_physics_pose() {
        let mut world = EditorSession::new();
        let entity = world.spawn(None);
        world
            .world_mut()
            .store_mut()
            .expect("world store")
            .insert(entity, RigidBody::new_sphere(Vec3::ZERO, 1.0, 1.0));
        world.play();

        assert!(world.tick(1.0 / 60.0));

        assert!(world.to_scene().entities[0].transform.translation[1] < 0.0);
    }

    #[test]
    fn browser_wasd_input_drives_player_through_gameplay() {
        use editor_backend::ipc::BrowserInput;
        use ornis_gameplay::{Player, Position};

        let (ev_tx, _ev_rx) = unbounded();
        let mut world = EditorSession::new();
        let entity = world.spawn(None);
        world
            .world_mut()
            .store_mut()
            .expect("world store")
            .insert(entity, Player);
        world
            .world_mut()
            .store_mut()
            .expect("world store")
            .insert(entity, Position(Vec3::ZERO));
        // `spawn` attaches a static body (mass 0): the bridge skips static
        // bodies and `body_to_transform` would pin `Position` back. Gameplay
        // intent needs a dynamic body to reach the solver.
        world
            .world_mut()
            .store_mut()
            .expect("world store")
            .insert(entity, RigidBody::new_sphere(Vec3::ZERO, 1.0, 1.0));
        world.play();

        // Same channel as `POST /api/input` and the WS input frames.
        handle_command(
            &mut world,
            &UiCommand::Input {
                input: BrowserInput {
                    pressed_keys: vec![87],
                    ..BrowserInput::default()
                },
            },
            &ev_tx,
        );
        world.tick(1.0 / 60.0);
        // The fixed schedule runs before the variable one: tick 1 writes
        // gameplay intent (`player_input` → `Velocity`), tick 2 carries it
        // through the bridge (`velocity_to_body` → physics → `body_to_transform`).
        world.tick(1.0 / 60.0);

        let z = world
            .world()
            .store()
            .expect("world store")
            .read_lane::<Position>()
            .expect("Position lane")
            .get(entity)
            .expect("player position")
            .0
            .z;
        assert!(z < 0.0, "W must move the player forward (-z)");
    }

    fn temp_scene_path(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ornis-watch-{}-{}", std::process::id(), tag));
        fs::create_dir_all(&dir).expect("temp dir");
        dir.join("scene.ron")
    }

    /// Temp sandbox workspace (`<dir>/editor`, `<dir>/assets`) plus a
    /// session rooted at it: scene I/O tests never touch the real
    /// workspace trees. Returns the session and the dir (for cleanup).
    fn sandboxed_session(tag: &str) -> (EditorSession, PathBuf) {
        let dir = std::env::temp_dir().join(format!("ornis-sandbox-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("editor")).expect("sandbox editor");
        fs::create_dir_all(dir.join("assets")).expect("sandbox assets");
        let world = EditorSession::with_roots(SceneRoots::new(&dir));
        (world, dir)
    }

    #[test]
    fn scene_watch_fires_once_on_external_change() {
        let path = temp_scene_path("once");
        // Missing file: no fire, but appearance fires exactly once.
        let mut watch = FileWatch::new(path.clone());
        assert!(!watch.poll());
        fs::write(&path, "v: 1").expect("write temp scene");
        assert!(watch.poll());
        assert!(!watch.poll());
        // A watch created over existing content is baselined: no fire.
        let mut watch = FileWatch::new(path.clone());
        assert!(!watch.poll());
        let _ = fs::remove_file(&path);
    }

    /// End-to-end mutation bus: a producer emits `Mutation::Set` patches,
    /// `tick` drains them into the world and bumps the version — the same
    /// path `set_component` takes, without a scripting language involved.
    #[test]
    fn producer_tick_applies_mutations_to_world() {
        use ornis_core::mutation::{Mutation, MutationProducer};
        struct Rename {
            entity: Entity,
        }
        impl MutationProducer for Rename {
            fn produce(&mut self, _dt: f32, _tick: u64) -> Vec<Mutation> {
                vec![Mutation::Set {
                    entity: self.entity,
                    component: "Name".into(),
                    value: serde_json::json!("renamed"),
                }]
            }
        }
        let mut world = EditorSession::new();
        let entity = world.spawn(Some("ticked".into()));
        let version_before = world.version;
        world
            .mutation_bus()
            .expect("bus installed")
            .add_producer(Box::new(Rename { entity }));
        assert!(
            world.tick(1.0 / 60.0),
            "producer mutation must mark the world changed"
        );
        assert!(
            world.version > version_before,
            "apply must bump the version"
        );
        let name: Option<Name> = world
            .store()
            .and_then(|store| read_component(store, entity));
        assert_eq!(name.expect("Name lane").0, "renamed");
    }

    #[test]
    fn clamp_frame_dt_bounds_hitches_but_keeps_idle_steps() {
        let idle = clamp_frame_dt(Duration::from_millis(16)).get();
        assert!(
            (idle - 0.016).abs() < 1e-6,
            "idle step passes through: {idle}"
        );
        assert_eq!(clamp_frame_dt(Duration::from_secs(10)), MAX_FRAME_DT);
        assert_eq!(clamp_frame_dt(Duration::ZERO), Seconds::ZERO);
    }

    #[test]
    fn tick_secs_reports_typed_outcome() {
        let mut world = EditorSession::new();
        assert_eq!(
            world.tick_secs(Seconds::new(1.0 / 60.0)),
            TickOutcome::Unchanged
        );
        let entity = world.spawn(None);
        world
            .world_mut()
            .store_mut()
            .expect("world store")
            .insert(entity, RigidBody::new_sphere(Vec3::ZERO, 1.0, 1.0));
        world.play();
        assert_eq!(
            world.tick_secs(Seconds::new(1.0 / 60.0)),
            TickOutcome::Changed
        );
    }

    /// The session's own save must not hot-reload the world back onto
    /// itself (that path rebuilds physics/audio from scratch), while a
    /// genuine external edit still replaces it. Mirrors the production
    /// order in [`run`]: save -> tick -> watcher poll -> reload gate.
    #[test]
    fn save_suppresses_self_reload_but_external_edit_reloads() {
        let (ev_tx, _ev_rx) = unbounded();
        let (mut world, dir) = sandboxed_session("self-save");
        world.spawn(Some("Hero".into()));
        let version = world.version;
        // The watcher is born before the save, like the loop's startup watch.
        let path = world.scene_path("editor/self-save.ron").expect("sandboxed");
        let _ = fs::remove_file(path.as_path());
        let mut watch = FileWatch::new(path.as_path().to_path_buf());

        world.save_scene_file(&path).expect("save");
        world.tick(1.0 / 60.0);
        assert!(watch.poll(), "the save bumps mtime, the poll observes it");
        assert_eq!(
            reload_watched_scene(&mut world, &path, &ev_tx),
            ReloadDecision::SkippedSelfSave
        );
        assert_eq!(world.version, version, "skipped reload bumps nothing");
        assert_eq!(world.entity_count(), 1);
        assert_eq!(
            world.name_of(world.alive[0]).as_deref(),
            Some("Hero"),
            "handles stay stable"
        );

        // External edit (removal first, so even coarse-mtime filesystems
        // observe a change): the gate must reload now.
        // The name appears both as the entity label and as its `Name`
        // component; an external rename edits both, or the loader rejects
        // the disagreement.
        let edited = fs::read_to_string(path.as_path())
            .expect("saved ron")
            .replace("Hero", "Outsider");
        let _ = fs::remove_file(path.as_path());
        assert!(!watch.poll(), "disappearance alone never reloads");
        fs::write(path.as_path(), edited).expect("external edit");
        assert!(watch.poll(), "external edit fires the watcher");
        assert_eq!(
            reload_watched_scene(&mut world, &path, &ev_tx),
            ReloadDecision::Reloaded
        );
        assert!(world.version > version, "reload bumps the version");
        assert_eq!(
            world.name_of(world.alive[0]).as_deref(),
            Some("Outsider"),
            "external content replaced the world"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn hot_reload_replaces_world_and_survives_garbage() {
        let (ev_tx, _ev_rx) = unbounded();
        let (mut world, dir) = sandboxed_session("reload");
        let ron = fs::read_to_string(scene_file_path()).expect("editor/scene.ron readable");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(path.as_path(), &ron).expect("write temp scene");

        reload_watched_scene(&mut world, &path, &ev_tx);
        assert_eq!(world.entity_count(), 5);

        fs::write(path.as_path(), "not ron {{{").expect("write garbage");
        reload_watched_scene(&mut world, &path, &ev_tx);
        assert_eq!(world.entity_count(), 5);
        let _ = fs::remove_dir_all(&dir);
    }

    /// `.glb` dispatch rejects garbage without touching the world; the
    /// positive bytes→`Scene` path is pinned in `ornis-assets`.
    #[test]
    fn load_scene_file_rejects_gltf_garbage() {
        let (mut world, dir) = sandboxed_session("garbage");
        let version = world.version;
        let path = world.scene_path("editor/garbage.glb").expect("sandboxed");
        fs::write(path.as_path(), "not a glb at all").expect("write garbage");
        assert!(world.load_scene_file(&path).is_err());
        assert_eq!(world.version, version);
        assert_eq!(world.entity_count(), 0);
        let _ = fs::remove_dir_all(&dir);
    }

    /// Queued asset reloads replace the world on the next tick, in id
    /// order, with a version bump — the dirty-set is a live input
    /// channel, not a dead API.
    #[test]
    fn drain_assets_replaces_world_on_tick() {
        let mut world = EditorSession::new();
        assert_eq!(world.entity_count(), 0);
        let a = world
            .world
            .assets_mut()
            .load_scene_ron("Scene(name: \"a\", entities: [], lights: [], camera: (position: (0.0, 2.5, 9.0), target: (0.0, 0.0, 0.0), up: (0.0, 1.0, 0.0), fov: 60.0, near: 0.1, far: 100.0), ambient: (0.1, 0.1, 0.1))")
            .expect("scene a loads");
        let version_before = world.version;
        assert!(world.world.assets_mut().request_reload(a));
        assert!(world.tick(1.0 / 60.0), "asset reload must mark changed");
        assert!(world.version > version_before);
        assert_eq!(world.scene_name, "a");
        assert!(world.world.assets_mut().take_dirty().is_empty());
    }

    /// Invalid RON is a typed [`SceneLoadError`](ornis_assets::SceneLoadError),
    /// not a `String`: the world is untouched and the message survives.
    #[test]
    fn load_scene_ron_reports_typed_errors() {
        let mut world = EditorSession::new();
        let error = world
            .load_scene_ron("Scene(name: 42)")
            .expect_err("malformed RON fails");
        assert!(!error.message().is_empty());
        assert_eq!(world.entity_count(), 0);
    }

    /// The published schema must describe the JSON the engine sends.
    ///
    /// The schema paths follow the Rust field names, the wire JSON comes
    /// from serde. `#[derive(RegisterComponent)]` rejects serde options
    /// that would change the JSON shape, so the two agree by construction;
    /// this test pins that agreement on the wire: every path the schema
    /// promises must resolve in the JSON of a live scene snapshot.
    ///
    /// The check is generic — it walks whatever components the snapshot
    /// carries and looks their schema up in the registry, so a new
    /// component is covered without touching the test.
    #[test]
    fn schema_paths_resolve_in_the_published_scene_json() {
        let mut world = EditorSession::new();
        world.spawn(None);
        let scene: Value =
            serde_json::from_str(&world.scene_json()).expect("the scene snapshot parses");
        let entities = scene["entities"].as_array().expect("entities");
        let mut checked = 0usize;
        for entity in entities {
            let Some(components) = entity["components"].as_object() else {
                continue;
            };
            for (name, value) in components {
                let Some(meta) = REGISTRY.by_name(name) else {
                    continue;
                };
                let schema = component_schema(meta);
                assert_schema_matches_json(name, &schema, value);
                checked += 1;
            }
        }
        assert!(checked >= 3, "the scene must carry components to check");
    }

    /// Checks that one component's schema describes its wire JSON.
    fn assert_schema_matches_json(name: &str, schema: &ComponentSchema, value: &Value) {
        if schema.variants.is_empty() {
            for field in &schema.fields {
                assert!(
                    path_resolves(value, &field.path),
                    "{name}: the schema path `{}` is not in the JSON",
                    field.path
                );
            }
            return;
        }
        // An enum component carries exactly one variant tag on the wire.
        let Some(tag) = value
            .as_object()
            .and_then(|map| map.keys().next())
            .map(String::as_str)
        else {
            return;
        };
        let Some(variant) = schema.variants.iter().find(|variant| variant.name == tag) else {
            panic!("{name}: the wire variant `{tag}` is missing from the schema");
        };
        for field in &variant.fields {
            assert!(
                path_resolves(value, &field.path),
                "{name}: the schema path `{}` is not in the JSON",
                field.path
            );
        }
    }

    /// Whether the dotted `path` addresses a value inside `value`.
    fn path_resolves(value: &Value, path: &str) -> bool {
        let mut current = value;
        for segment in path.split('.') {
            match current.get(segment) {
                Some(next) => current = next,
                None => return false,
            }
        }
        true
    }

    /// The session installs object animation into the frame schedule
    /// (physics bodies skipped by the sampler itself).
    #[test]
    fn session_installs_object_animation() {
        let world = EditorSession::new();
        let mermaid = world.world.engine().schedule().mermaid();
        assert!(mermaid.contains("anim_sample"), "anim wired:\n{mermaid}");
    }

    #[test]
    fn spawn_assigns_names_and_counts() {
        let mut world = EditorSession::new();
        let a = world.spawn(None);
        let b = world.spawn(Some("Hero".into()));
        assert_eq!(world.entity_count(), 2);
        assert_eq!(world.name_of(a).as_deref(), Some("Entity 0"));
        assert_eq!(world.name_of(b).as_deref(), Some("Hero"));
        assert_ne!(a.id(), b.id());
    }

    /// Auto recipes build exact bodies at spawn: box meshes get box
    /// bodies (the old helper only knew spheres), planes get none.
    #[test]
    fn spawn_builds_exact_bodies_from_auto_recipes() {
        use ornis_physics::Shape;
        let mut world = EditorSession::new();
        let sphere = world.spawn(None);
        let lane = world
            .store()
            .and_then(|store| store.read_lane::<RigidBody>())
            .expect("body lane");
        assert!(matches!(
            lane.get(sphere).expect("sphere body").shape,
            Shape::Sphere { .. }
        ));
        drop(lane);
        world.spawn_with(
            Some("box".into()),
            TransformDesc::IDENTITY,
            MeshDesc::Box {
                size: [
                    PositiveF32::expect_valid(2.0),
                    PositiveF32::expect_valid(4.0),
                    PositiveF32::expect_valid(6.0),
                ],
            },
            default_material(),
        );
        let lane = world
            .store()
            .and_then(|store| store.read_lane::<RigidBody>())
            .expect("body lane");
        let boxed = world
            .alive
            .iter()
            .find(|e| world.name_of(**e).as_deref() == Some("box"))
            .expect("box entity");
        assert!(matches!(
            lane.get(*boxed).expect("box body").shape,
            Shape::Box { .. }
        ));
    }

    #[test]
    fn despawn_recycles_ids_with_new_generation() {
        let mut world = EditorSession::new();
        let a = world.spawn(None);
        let b = world.spawn(None);
        // Stale generation must not despawn.
        assert!(world.despawn(a.id(), a.generation() + 1).is_none());
        assert_eq!(world.entity_count(), 2);
        assert_eq!(world.despawn(a.id(), a.generation()), Some(a));
        assert_eq!(world.entity_count(), 1);
        let c = world.spawn(None);
        assert_eq!(c.id(), a.id());
        assert_ne!(c.generation(), a.generation());
        assert_eq!(world.name_of(b).as_deref(), Some("Entity 1"));
    }

    #[test]
    fn scene_ron_round_trip() {
        let ron = fs::read_to_string(scene_file_path()).expect("editor/scene.ron readable");
        let mut world = EditorSession::new();
        let loaded = world.load_scene_ron(&ron).expect("scene loads");
        assert_eq!(loaded, 5);
        assert_eq!(world.entity_count(), 5);
        assert_eq!(world.version, 5);

        let scene: Value = serde_json::from_str(&world.scene_json()).unwrap();
        assert_eq!(scene["version"], 5);
        assert_eq!(scene["entity_count"], 5);
        let entities = scene["entities"].as_array().unwrap();
        assert_eq!(entities.len(), 5);

        // Canonical serde shapes: components keyed by registry name,
        // enums externally tagged.
        let red = &entities[0];
        assert_eq!(red["id"], 0);
        assert_eq!(red["generation"], 0);
        let red_components = &red["components"];
        assert_eq!(red_components.as_object().unwrap().len(), 4);
        assert_eq!(red_components["Name"], "Red Sphere");
        assert_f32_seq(
            &red_components["Transform"]["translation"],
            &[-5.6, 0.0, 0.0],
        );
        assert_f32_seq(
            &red_components["Transform"]["rotation"],
            &[0.0, 0.0, 0.0, 1.0],
        );
        assert_f32_seq(&red_components["Transform"]["scale"], &[1.0, 1.0, 1.0]);
        assert_f32(&red_components["Mesh"]["Sphere"]["radius"], 1.0);
        assert_eq!(red_components["Mesh"]["Sphere"]["segments"], 32);
        assert_eq!(red_components["Mesh"]["Sphere"]["rings"], 24);
        assert_f32_seq(
            &red_components["Material"]["Dielectric"]["base_color"],
            &[0.8, 0.2, 0.2],
        );
        assert_f32(&red_components["Material"]["Dielectric"]["roughness"], HALF);

        // Material variants survive the round trip.
        let gold = &entities[3]["components"];
        assert_eq!(gold["Name"], "Gold Sphere");
        assert_f32_seq(&gold["Material"]["Metal"]["base_color"], &[0.9, 0.7, 0.1]);
        let ceramic = &entities[4]["components"];
        assert_eq!(ceramic["Name"], "Ceramic Sphere");
        assert_f32(&ceramic["Material"]["Coat"]["coat_weight"], 1.0);
        assert_f32(&ceramic["Material"]["Coat"]["coat_roughness"], 0.1);

        // Environment resource: serde-canonical enum tagging here too.
        let lights = scene["lights"].as_array().unwrap();
        assert_eq!(lights.len(), 2);
        // Directions are unit vectors once loaded: `(1, 1, 1)` in the file
        // reads back normalized (same light, the renderer normalized anyway).
        assert_f32_seq(
            &lights[0]["Directional"]["direction"],
            &[0.577_350_26, 0.577_350_26, 0.577_350_26],
        );
        assert_f32(&lights[0]["Directional"]["intensity"], 0.6);
        assert_f32_seq(&lights[1]["Directional"]["color"], &[0.8, 0.8, 1.0]);
        assert_f32_seq(&scene["camera"]["position"], &[0.0, 2.5, 9.0]);
        assert_f32(&scene["camera"]["fov"], 60.0);
        assert_f32(&scene["camera"]["near"], 0.1);
        assert_f32(&scene["camera"]["far"], 100.0);
        assert_f32_seq(&scene["ambient"], &[0.10, 0.10, 0.15]);
    }

    #[test]
    fn scene_json_lists_entities_with_full_components() {
        let mut world = EditorSession::new();
        world.spawn(None);
        world.spawn(Some("Hero".into()));
        let scene: Value = serde_json::from_str(&world.scene_json()).unwrap();
        assert_eq!(scene["entity_count"], 2);
        assert_eq!(scene["version"], 2);
        let entities = scene["entities"].as_array().unwrap();
        assert_eq!(entities.len(), 2);
        assert_eq!(entities[0]["id"], 0);
        assert_eq!(entities[0]["generation"], 0);

        let components = &entities[0]["components"];
        assert_eq!(components.as_object().unwrap().len(), 4);
        assert_eq!(components["Name"], "Entity 0");
        // Default components: unit sphere at the origin, gray dielectric.
        assert_f32_seq(&components["Transform"]["translation"], &[0.0, 0.0, 0.0]);
        assert_f32_seq(&components["Transform"]["rotation"], &[0.0, 0.0, 0.0, 1.0]);
        assert!(components["Mesh"]["Sphere"].is_object());
        assert_f32_seq(
            &components["Material"]["Dielectric"]["base_color"],
            &[HALF, HALF, HALF],
        );
        assert_eq!(entities[1]["components"]["Name"], "Hero");
    }

    #[test]
    fn scene_json_empty_world() {
        let world = EditorSession::new();
        let scene: Value = serde_json::from_str(&world.scene_json()).unwrap();
        assert_eq!(scene["version"], 0);
        assert_eq!(scene["entity_count"], 0);
        assert_eq!(scene["entities"], serde_json::json!([]));
        assert_eq!(scene["lights"], serde_json::json!([]));
        assert!(scene["camera"].is_object());
        assert!(scene["ambient"].is_array());
    }

    #[test]
    fn published_schema_describes_the_editor_components() {
        let schema: SchemaSnapshot =
            serde_json::from_str(&schema_json()).expect("published schema parses");
        assert!(schema.version > 0, "the schema carries a content version");

        // A struct component lists its addressable fields.
        let transform = schema.component("Transform").expect("transform schema");
        assert_eq!(transform.type_name, "TransformDesc");
        assert!(transform.variants.is_empty());
        let paths: Vec<&str> = transform.fields.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(paths, ["translation", "rotation", "scale"]);
        assert!(transform.fields.iter().all(|field| field.writable));

        // An enum component lists its variants; their fields are addressed
        // from the component root.
        let material = schema.component("Material").expect("material schema");
        assert!(!material.variants.is_empty());
        let dielectric = material
            .variants
            .iter()
            .find(|variant| variant.name == "Dielectric")
            .expect("dielectric variant");
        let variant_paths: Vec<&str> = dielectric.fields.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(
            variant_paths,
            [
                "Dielectric.base_color",
                "Dielectric.roughness",
                "Dielectric.emission",
                "Dielectric.metallic",
            ]
        );
        assert!(material.variant("Unlit").is_some());

        // The editor adds a component with the default the engine
        // publishes; components without a default carry none.
        let transform = schema.component("Transform").expect("transform schema");
        assert_eq!(
            transform.default,
            Some(serde_json::json!({
                "translation": [0.0, 0.0, 0.0],
                "rotation": [0.0, 0.0, 0.0, 1.0],
                "scale": [1.0, 1.0, 1.0],
            }))
        );
        let material = schema.component("Material").expect("material schema");
        let default = material.default.as_ref().expect("material default");
        assert_eq!(
            default["Dielectric"]["base_color"],
            serde_json::json!([1.0, 1.0, 1.0])
        );
        assert_eq!(default["Dielectric"]["roughness"], 0.5);
        // The plain components have no default instance.
        assert!(
            schema
                .component("Velocity")
                .expect("velocity")
                .default
                .is_none()
        );
    }

    #[test]
    fn version_increments_only_on_mutations() {
        let (mut world, ev_tx, _ev_rx) = world_and_events();
        assert_eq!(world.version, 0);
        world.handle_command(&custom("create_entity", ""), &ev_tx);
        assert_eq!(world.version, 1);
        world.handle_command(
            &set_component(0, Some(0), "Transform", FULL_TRANSFORM),
            &ev_tx,
        );
        assert_eq!(world.version, 2);
        // Failed command (no such entity): no bump.
        world.handle_command(
            &set_component(9, Some(0), "Transform", FULL_TRANSFORM),
            &ev_tx,
        );
        assert_eq!(world.version, 2);
        world.handle_command(&set_component(0, Some(0), "Name", r#""X""#), &ev_tx);
        assert_eq!(world.version, 3);
        world.handle_command(
            &set_component(
                0,
                Some(0),
                "Material",
                r#"{"Metal":{"base_color":[0.9,0.7,0.1],"roughness":0.2}}"#,
            ),
            &ev_tx,
        );
        assert_eq!(world.version, 4);
        world.handle_command(
            &custom("destroy_entity", r#"{"id":0,"generation":0}"#),
            &ev_tx,
        );
        assert_eq!(world.version, 5);
        let scene: Value = serde_json::from_str(&world.scene_json()).unwrap();
        assert_eq!(scene["version"], 5);
    }

    /// Authoritative `select` is exclusive, reflected in `/api/scene`,
    /// idempotent (no version bump on a repeat) and rejects dead ids
    /// without touching the world.
    #[test]
    fn select_is_exclusive_and_reflected_in_snapshot() {
        let (mut world, ev_tx, _ev_rx) = world_and_events();
        world.handle_command(&UiCommand::CreateEntity, &ev_tx);
        world.handle_command(&UiCommand::CreateEntity, &ev_tx);

        let before = world.version;
        world.handle_command(&select(Some(1), Some(0)), &ev_tx);
        assert_eq!(world.version, before.bumped());
        let selected: Vec<u64> =
            serde_json::from_str::<Value>(&world.scene_json()).unwrap()["entities"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|entity| entity["editor"]["selected"] == true)
                .map(|entity| entity["id"].as_u64().unwrap())
                .collect();
        assert_eq!(selected, vec![1]);

        // Repeat: already selected, nothing to replicate.
        let stable = world.version;
        world.handle_command(&select(Some(1), Some(0)), &ev_tx);
        assert_eq!(world.version, stable);

        // Selecting another entity drops the previous mark.
        world.handle_command(&select(Some(0), Some(0)), &ev_tx);
        let scene: Value = serde_json::from_str(&world.scene_json()).unwrap();
        assert_eq!(scene["entities"][0]["editor"]["selected"], true);
        assert_eq!(scene["entities"][1]["editor"]["selected"], false);

        // Dead id: rejected, state and version untouched.
        let stable = world.version;
        world.handle_command(&select(Some(99), Some(0)), &ev_tx);
        assert_eq!(world.version, stable);
        let scene: Value = serde_json::from_str(&world.scene_json()).unwrap();
        assert_eq!(scene["entities"][0]["editor"]["selected"], true);

        // Empty payload clears the selection.
        world.handle_command(&select(None, None), &ev_tx);
        assert_eq!(world.version, stable.bumped());
        let scene: Value = serde_json::from_str(&world.scene_json()).unwrap();
        assert_eq!(scene["entities"][0]["editor"]["selected"], false);
        assert_eq!(scene["entities"][1]["editor"]["selected"], false);
    }

    /// Selecting authors the gizmo handle set as editor chrome: handles
    /// replicate through the snapshot with their `GizmoHandle` marker, carry
    /// no physics body, never save into the scene, and clearing the selection
    /// despawns them.
    #[test]
    fn select_authors_editor_only_gizmo_handles() {
        let (mut world, ev_tx, _ev_rx) = world_and_events();
        world.handle_command(&UiCommand::CreateEntity, &ev_tx);
        world.handle_command(&select(Some(0), Some(0)), &ev_tx);

        let handle_count = GizmoHandle::all().len();
        let store = world.store().expect("store");
        let handles: Vec<Entity> = store
            .read_lane::<GizmoHandle>()
            .expect("handle lane")
            .entities
            .clone();
        assert_eq!(handles.len(), handle_count);
        for entity in &handles {
            assert!(is_editor_only(store, *entity));
            assert!(read_component::<RigidBody>(store, *entity).is_none());
        }

        let scene: Value = serde_json::from_str(&world.scene_json()).unwrap();
        let entities = scene["entities"].as_array().expect("entities");
        let chrome = entities
            .iter()
            .filter(|entity| entity["editor"]["editor_only"] == true)
            .count();
        assert_eq!(chrome, handle_count);
        assert!(
            entities
                .iter()
                .any(|entity| entity["components"]["GizmoHandle"].is_object())
        );
        // Chrome never persists.
        assert_eq!(world.to_scene().entities.len(), 1);

        world.handle_command(&select(None, None), &ev_tx);
        let store = world.store().expect("store");
        assert!(
            store
                .read_lane::<GizmoHandle>()
                .is_none_or(|lane| lane.entities.is_empty())
        );
        assert_eq!(world.to_scene().entities.len(), 1);
    }

    /// A gizmo drag commits exactly like a manual `set_component`: the same
    /// `Transform` value lands in the store with one version bump and one
    /// `ComponentUpdated` event.
    #[test]
    fn gizmo_drag_commit_matches_manual_set_component() {
        use ornis_editor::{GizmoDrag, GizmoMode, GizmoSpace, PickRay};

        let (mut world, ev_tx, ev_rx) = world_and_events();
        world.handle_command(&UiCommand::CreateEntity, &ev_tx);
        world.handle_command(&select(Some(0), Some(0)), &ev_tx);
        let entity = world.alive[0];
        let start = world
            .store()
            .and_then(|store| read_component::<TransformDesc>(store, entity))
            .expect("transform");
        let drag = GizmoDrag::begin(
            &start,
            GizmoHandle {
                mode: GizmoMode::Move,
                space: GizmoSpace::World,
                axis: GizmoAxis::X,
            },
            &PickRay::try_new(Vec3::new(0.0, 0.0, 5.0), Vec3::new(0.0, 0.0, -1.0)).unwrap(),
        )
        .expect("drag starts");
        let moved = drag
            .update(&PickRay::try_new(Vec3::new(2.0, 0.0, 5.0), Vec3::new(0.0, 0.0, -1.0)).unwrap())
            .expect("drag updates");
        assert!((moved.translation - Vec3::new(2.0, 0.0, 0.0)).length() < 1e-5);

        drain_all(&ev_rx);
        let before = world.version;
        world.handle_command(
            &set_component(
                0,
                Some(0),
                "Transform",
                &serde_json::to_string(&moved).expect("transform json"),
            ),
            &ev_tx,
        );
        assert_eq!(world.version, before.bumped());
        let stored = world
            .store()
            .and_then(|store| read_component::<TransformDesc>(store, entity))
            .expect("transform");
        assert!((stored.translation - moved.translation).length() < 1e-6);
        assert!(
            drain_all(&ev_rx)
                .iter()
                .any(|event| matches!(event, GameEvent::ComponentUpdated { entity_id: 0, .. }))
        );
    }

    #[test]
    fn request_id_command_emits_correlated_completion() {
        let (mut world, ev_tx, ev_rx) = world_and_events();
        world.handle_command(
            &UiCommand::WithRequestId {
                request_id: RequestId::new(77),
                command: Box::new(custom("create_entity", r#"{"name":"Hero"}"#)),
            },
            &ev_tx,
        );

        let events = drain_all(&ev_rx);
        let completion = events.iter().find_map(|event| match event {
            GameEvent::CommandCompleted {
                request_id,
                command,
                success,
                error,
            } => Some((*request_id, command.clone(), *success, error.clone())),
            _ => None,
        });
        assert_eq!(
            completion,
            Some((RequestId::new(77), EditorCommand::CreateEntity, true, None))
        );
    }

    #[test]
    fn create_entity_command_emits_events_and_updates_state() {
        let (mut world, ev_tx, ev_rx) = world_and_events();
        world.handle_command(&custom("create_entity", r#"{"name":"Hero"}"#), &ev_tx);
        assert_eq!(world.entity_count(), 1);

        let events = drain_all(&ev_rx);

        let created = custom_events(&events, "entity_created");
        assert_eq!(created.len(), 1);
        let created: Value = serde_json::from_str(&created[0]).unwrap();
        assert_eq!(created["id"], 0);
        assert_eq!(created["generation"], 0);
        assert_eq!(created["name"], "Hero");

        let statuses = custom_events(&events, "status");
        assert_eq!(statuses.len(), 1);
        let status: Value = serde_json::from_str(&statuses[0]).unwrap();
        assert_eq!(status["entity_count"], 1);
        assert_eq!(status["version"], 1);

        let scenes = custom_events(&events, "scene");
        assert_eq!(scenes.len(), 1);
        let scene: Value = serde_json::from_str(&scenes[0]).unwrap();
        assert_eq!(scene["entity_count"], 1);
        assert_eq!(scene["entities"][0]["components"]["Name"], "Hero");

        assert!(ev_rx.try_recv().is_err(), "no leftover events");
    }

    #[test]
    fn create_entity_with_component_overrides() {
        let (mut world, ev_tx, ev_rx) = world_and_events();
        world.handle_command(
            &custom(
                "create_entity",
                r#"{
                    "name": "Metal Ball",
                    "components": {
                        "Transform": {"translation":[1,2,3],"rotation":[0,0,0,1],"scale":[2,2,2]},
                        "Mesh": {"Sphere":{"radius":2.0,"segments":16,"rings":8}},
                        "Material": {"Metal":{"base_color":[0.9,0.7,0.1],"roughness":0.2}}
                    }
                }"#,
            ),
            &ev_tx,
        );
        assert_eq!(world.entity_count(), 1);

        let scene: Value = serde_json::from_str(&world.scene_json()).unwrap();
        let components = &scene["entities"][0]["components"];
        assert_eq!(components["Name"], "Metal Ball");
        assert_f32_seq(&components["Transform"]["translation"], &[1.0, 2.0, 3.0]);
        assert_f32_seq(&components["Transform"]["scale"], &[2.0, 2.0, 2.0]);
        assert_f32(&components["Mesh"]["Sphere"]["radius"], 2.0);
        assert_eq!(components["Mesh"]["Sphere"]["segments"], 16);
        assert_f32_seq(
            &components["Material"]["Metal"]["base_color"],
            &[0.9, 0.7, 0.1],
        );
        assert_f32(&components["Material"]["Metal"]["roughness"], 0.2);

        let created = custom_events(&drain_all(&ev_rx), "entity_created");
        assert_eq!(created.len(), 1);
        let created: Value = serde_json::from_str(&created[0]).unwrap();
        assert_eq!(created["id"], 0);
        assert_eq!(created["name"], "Metal Ball");
    }

    #[test]
    fn create_entity_without_name_uses_default() {
        let (mut world, ev_tx, _ev_rx) = world_and_events();
        world.handle_command(&custom("create_entity", ""), &ev_tx);
        let scene: Value = serde_json::from_str(&world.scene_json()).unwrap();
        assert_eq!(scene["entities"][0]["components"]["Name"], "Entity 0");
    }

    #[test]
    fn set_component_replaces_component_generically() {
        let (mut world, ev_tx, ev_rx) = world_and_events();
        world.handle_command(&custom("create_entity", ""), &ev_tx);
        // Full replace: the payload is the whole component, field-level
        // merging is the client's job (editor.js keeps the snapshot).
        world.handle_command(
            &set_component(0, Some(0), "Transform", FULL_TRANSFORM),
            &ev_tx,
        );

        assert_transform(&world, [1.0, 2.0, 3.0], [1.0, 1.0, 1.0]);

        let events = drain_all(&ev_rx);
        let updated = component_updates(&events);
        assert_eq!(updated.len(), 1);
        assert_eq!(updated[0].0, 0);
        assert_eq!(updated[0].1, "Transform");
        assert!(updated[0].2.contains("translation"));
    }

    #[test]
    fn set_component_material_and_name() {
        let (mut world, ev_tx, _ev_rx) = world_and_events();
        world.handle_command(&custom("create_entity", ""), &ev_tx);
        world.handle_command(
            &set_component(
                0,
                Some(0),
                "Material",
                r#"{"Coat":{"base_color":[1,1,1],"coat_weight":1.0,"coat_roughness":0.1}}"#,
            ),
            &ev_tx,
        );
        world.handle_command(&set_component(0, Some(0), "Name", r#""Warden""#), &ev_tx);

        let scene: Value = serde_json::from_str(&world.scene_json()).unwrap();
        let components = &scene["entities"][0]["components"];
        assert_f32(&components["Material"]["Coat"]["coat_weight"], 1.0);
        assert_f32(&components["Material"]["Coat"]["coat_roughness"], 0.1);
        assert_eq!(components["Name"], "Warden");
    }

    #[test]
    fn set_component_errors_leave_world_untouched() {
        let (mut world, ev_tx, ev_rx) = world_and_events();
        world.handle_command(&custom("create_entity", ""), &ev_tx);
        let version = world.version;

        // Unknown component type.
        world.handle_command(&set_component(0, Some(0), "NoSuchComponent", "{}"), &ev_tx);
        // Malformed component JSON.
        world.handle_command(&set_component(0, Some(0), "Transform", "{broken"), &ev_tx);
        // Schema mismatch (rotation is missing).
        world.handle_command(
            &set_component(0, Some(0), "Transform", r#"{"translation":[1,2,3]}"#),
            &ev_tx,
        );
        // Stale generation does not match the alive entity.
        world.handle_command(&set_component(0, Some(7), "Name", r#""Ghost""#), &ev_tx);
        // Generation omitted: matches any alive entity with the id —
        // this one SUCCEEDS, hence the separate version check below.
        world.handle_command(&set_component(0, None, "Name", r#""Real""#), &ev_tx);

        let events = drain_all(&ev_rx);
        assert_eq!(custom_events(&events, "error").len(), 4);
        assert_eq!(component_updates(&events).len(), 1);
        assert_eq!(world.version, version.bumped());

        let scene: Value = serde_json::from_str(&world.scene_json()).unwrap();
        let components = &scene["entities"][0]["components"];
        assert_eq!(components["Name"], "Real");
        // The failed Transform write must not have landed.
        assert_f32_seq(&components["Transform"]["translation"], &[0.0, 0.0, 0.0]);
    }

    #[test]
    fn set_field_writes_one_value_and_keeps_the_rest() {
        let (mut world, ev_tx, ev_rx) = world_with_entity();
        world.handle_command(
            &set_field(
                0,
                Some(0),
                "Transform",
                "translation",
                serde_json::json!([1.0, 2.0, 3.0]),
            ),
            &ev_tx,
        );

        // The rest of the component is untouched by a field write.
        assert_transform(&world, [1.0, 2.0, 3.0], [1.0, 1.0, 1.0]);

        let events = drain_all(&ev_rx);
        let updated = component_updates(&events);
        assert_eq!(updated.len(), 1);
        assert_eq!(updated[0].1, "Transform");
        // The event carries the component's new JSON, so the client can
        // re-render without a round trip.
        assert!(updated[0].2.contains("translation"));
    }

    #[test]
    fn a_refused_field_write_is_not_a_success() {
        // A surface may refuse the write (a read-only field, a static
        // body): the report then says "nothing applied" without an
        // error, and that must not pass as a success.
        let refused = AppliedMutation {
            index: 0,
            applied: 0,
            errors: Vec::new(),
        };
        let error = field_write_verdict(&refused, "RigidBody", "velocity.x")
            .expect_err("a refused write is an error");
        assert!(error.contains("was not written"), "{error}");

        let written = AppliedMutation {
            index: 0,
            applied: 1,
            errors: Vec::new(),
        };
        assert!(field_write_verdict(&written, "Transform", "translation").is_ok());
    }

    #[test]
    fn set_field_writes_inside_an_enum_variant() {
        let (mut world, ev_tx, _ev_rx) = world_with_entity();
        world.handle_command(
            &set_field(
                0,
                Some(0),
                "Material",
                "Dielectric.roughness",
                serde_json::json!(0.25),
            ),
            &ev_tx,
        );

        let scene = scene_of(&world);
        let material = &scene["entities"][0]["components"]["Material"];
        assert_f32(&material["Dielectric"]["roughness"], 0.25);
        // The other fields of the variant keep their values.
        assert_f32_seq(&material["Dielectric"]["base_color"], &[HALF, HALF, HALF]);
    }

    #[test]
    fn set_field_errors_leave_world_untouched() {
        let (mut world, ev_tx, ev_rx) = world_with_entity();
        let version = world.version;

        // Every rejected write leaves the world untouched: an unknown
        // component, an unknown field path, invalid path syntax, a
        // component the entity does not have (a field write never
        // constructs it) and a stale generation.
        let rejected = [
            ("NoSuchComponent", "x", serde_json::json!(1), Some(0)),
            ("Transform", "no_such_field", serde_json::json!(1), Some(0)),
            ("Transform", "bad path!", serde_json::json!(1), Some(0)),
            ("GizmoHandle", "mode", serde_json::json!("move"), Some(0)),
            (
                "Transform",
                "translation",
                serde_json::json!([9.0, 9.0, 9.0]),
                Some(7),
            ),
        ];
        for (component, path, value, generation) in rejected {
            world.handle_command(&set_field(0, generation, component, path, value), &ev_tx);
        }

        let events = drain_all(&ev_rx);
        assert_eq!(custom_events(&events, "error").len(), 5);
        assert_eq!(component_updates(&events).len(), 0);
        assert_eq!(world.version, version);

        let scene = scene_of(&world);
        assert_f32_seq(
            &scene["entities"][0]["components"]["Transform"]["translation"],
            &[0.0, 0.0, 0.0],
        );
    }

    #[test]
    fn destroy_entity_command_removes_entity() {
        let (mut world, ev_tx, ev_rx) = world_and_events();
        world.handle_command(&custom("create_entity", ""), &ev_tx);
        world.handle_command(&custom("create_entity", ""), &ev_tx);
        while ev_rx.try_recv().is_ok() {}

        world.handle_command(
            &custom("destroy_entity", r#"{"id":0,"generation":0}"#),
            &ev_tx,
        );
        assert_eq!(world.entity_count(), 1);
        let events = drain_all(&ev_rx);
        let destroyed = custom_events(&events, "entity_destroyed");
        assert_eq!(destroyed.len(), 1);
        let destroyed: Value = serde_json::from_str(&destroyed[0]).unwrap();
        assert_eq!(destroyed["id"], 0);
        assert_eq!(destroyed["generation"], 0);

        // Wrong generation: error event, world untouched.
        let version = world.version;
        world.handle_command(
            &custom("destroy_entity", r#"{"id":1,"generation":9}"#),
            &ev_tx,
        );
        assert_eq!(world.entity_count(), 1);
        assert_eq!(world.version, version);
        let events = drain_all(&ev_rx);
        assert_eq!(custom_events(&events, "entity_destroyed").len(), 0);
        assert_eq!(custom_events(&events, "error").len(), 1);
    }

    #[test]
    fn invalid_commands_emit_error_events_without_mutating() {
        let (mut world, ev_tx, ev_rx) = world_and_events();

        // Broken JSON body.
        world.handle_command(&custom("create_entity", "{not json"), &ev_tx);
        // Unknown command type.
        world.handle_command(&custom("nonsense", ""), &ev_tx);
        // set_component on a non-existent entity.
        world.handle_command(
            &set_component(
                3,
                None,
                "Material",
                r#"{"Metal":{"base_color":[1,1,1],"roughness":0.2}}"#,
            ),
            &ev_tx,
        );
        // Unknown component in create overrides: no entity must appear.
        world.handle_command(
            &custom(
                "create_entity",
                r#"{"components":{"Unobtainium":{"density":1}}}"#,
            ),
            &ev_tx,
        );
        // Payload that is valid JSON but not an object.
        world.handle_command(&custom("create_entity", r#""oops""#), &ev_tx);

        assert_eq!(world.entity_count(), 0);
        assert_eq!(world.version, 0);

        let errors = custom_events(&drain_all(&ev_rx), "error");
        assert_eq!(errors.len(), 5);
        for e in &errors {
            let e: Value = serde_json::from_str(e).unwrap();
            assert!(e["command"].is_string());
            assert!(e["message"].is_string());
        }
    }

    #[test]
    fn list_entities_command_reports_entities() {
        let (mut world, ev_tx, ev_rx) = world_and_events();
        world.handle_command(&custom("create_entity", r#"{"name":"A"}"#), &ev_tx);
        world.handle_command(&custom("create_entity", r#"{"name":"B"}"#), &ev_tx);
        while ev_rx.try_recv().is_ok() {}

        world.handle_command(&custom("list_entities", ""), &ev_tx);
        let lists = custom_events(&drain_all(&ev_rx), "entity_list");
        assert_eq!(lists.len(), 1);
        let list: Value = serde_json::from_str(&lists[0]).unwrap();
        assert_eq!(list["count"], 2);
        assert_eq!(list["entities"][0]["id"], 0);
        assert_eq!(list["entities"][0]["name"], "A");
        assert_eq!(list["entities"][1]["id"], 1);
        assert_eq!(list["entities"][1]["name"], "B");
    }

    #[test]
    fn typed_create_and_destroy_variants() {
        let (mut world, ev_tx, _ev_rx) = world_and_events();
        world.handle_command(&UiCommand::CreateEntity, &ev_tx);
        assert_eq!(world.entity_count(), 1);
        world.handle_command(&UiCommand::DestroyEntity { entity_id: 0 }, &ev_tx);
        assert_eq!(world.entity_count(), 0);
        // Destroying an unknown entity is a no-op.
        world.handle_command(&UiCommand::DestroyEntity { entity_id: 42 }, &ev_tx);
        assert_eq!(world.entity_count(), 0);
    }

    #[test]
    fn run_thread_loads_startup_scene_and_processes_commands() {
        let (cmd_tx, cmd_rx) = unbounded();
        let (ev_tx, ev_rx) = unbounded();
        let handle = run(cmd_rx, ev_tx);

        cmd_tx
            .send(custom("create_entity", r#"{"name":"Hero"}"#))
            .unwrap();
        // Wait for the scene snapshot reflecting the new entity.
        let mut seen_scene = None;
        for _ in 0..100 {
            while let Ok(ev) = ev_rx.try_recv() {
                if let GameEvent::CustomEvent {
                    cmd_type,
                    json_data,
                } = ev
                    && cmd_type == "scene"
                {
                    seen_scene = Some(json_data);
                }
            }
            if let Some(scene) = &seen_scene
                && scene.contains("Hero")
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let scene = seen_scene.expect("scene snapshot expected");
        assert!(scene.contains("Hero"));
        // The startup scene (5 spheres from editor/scene.ron) was loaded too.
        assert!(scene.contains("Red Sphere"));

        drop(cmd_tx);
        handle.join().expect("editor-world thread must finish");
    }

    // ── save/load scene ────────────────────────────────────────────────────

    /// Snapshot JSON with `version` stripped: two worlds compare by content.
    fn scene_value(world: &EditorSession) -> Value {
        let mut v: Value = serde_json::from_str(&world.scene_json()).unwrap();
        v.as_object_mut().unwrap().remove("version");
        v
    }

    #[test]
    fn to_scene_round_trip_through_ron_preserves_world() {
        let ron = fs::read_to_string(scene_file_path()).expect("editor/scene.ron readable");
        let mut world = EditorSession::new();
        world.load_scene_ron(&ron).expect("scene loads");
        // A runtime-created entity must round-trip too.
        world.spawn_with(
            Some("Extra".into()),
            TransformDesc::from_arrays([9.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0], [2.0, 2.0, 2.0]),
            MeshDesc::Sphere {
                radius: PositiveF32::expect_valid(HALF),
                segments: 8,
                rings: 4,
            },
            MaterialDesc::Metal {
                base_color: [1.0, 0.0, 0.0],
                roughness: Clamped01::new(0.3),
                emission: [0.0, 0.0, 0.0],
                metallic: ornis_core::Metallic::new(1.0),
            },
        );

        let serialized = world.to_scene().to_ron().expect("serialize");
        let reparsed = Scene::from_ron(&serialized).expect("re-parse");

        let mut restored = EditorSession::new();
        let loaded = restored.load_scene(reparsed);
        assert_eq!(loaded, 6);
        assert_eq!(scene_value(&restored), scene_value(&world));
        // Version: max(loaded entity count, old version + 1) — here the
        // 6 spawns dominate over the fresh world's `0 + 1`.
        assert_eq!(restored.version, world.version);
    }

    #[test]
    fn save_and_load_file_round_trip() {
        let (mut world, dir) = sandboxed_session("save-load");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");

        world.spawn(Some("Hero".into()));
        world.save_scene_file(&path).expect("save");

        // The file on disk is a valid scene with the world's content.
        let on_disk =
            Scene::from_ron(&fs::read_to_string(path.as_path()).unwrap()).expect("valid RON");
        assert_eq!(on_disk.entities.len(), 1);
        assert_eq!(on_disk.entities[0].name, "Hero");

        let mut restored = EditorSession::with_roots(SceneRoots::new(&dir));
        let loaded = restored.load_scene_file(&path).expect("load");
        assert_eq!(loaded, 1);
        assert_eq!(scene_value(&restored), scene_value(&world));
        // The temp file was renamed away — no litter.
        assert!(
            !dir.join("editor/scene.ron.tmp").exists(),
            "no temp file left"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn component_payloads_survive_save_load() {
        let (mut world, dir) = sandboxed_session("components");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        let entity = world.spawn(Some("Hero".into()));
        let (id, generation) = (entity.id(), entity.generation());
        let (ev_tx, _ev_rx) = unbounded();
        // Component values are JSON (the same shape `/api/scene` publishes).
        for (component, value) in [
            ("Collider", r#"{"Sphere": {"radius": 0.5}}"#),
            ("Body", r#"{"Dynamic": {"mass": 2.0}}"#),
            ("Velocity", "[1.0, 2.0, 3.0]"),
        ] {
            world.handle_command(
                &set_component(id, Some(generation), component, value),
                &ev_tx,
            );
        }
        world.save_scene_file(&path).expect("save");

        let on_disk =
            Scene::from_ron(&fs::read_to_string(path.as_path()).unwrap()).expect("valid RON");
        assert_eq!(on_disk.format, ornis_assets::SCENE_FORMAT_V1);
        for component in ["Collider", "Body", "Velocity"] {
            assert!(
                on_disk.entities[0].components.contains_key(component),
                "{component} on disk"
            );
        }

        let mut restored = EditorSession::with_roots(SceneRoots::new(&dir));
        restored.load_scene_file(&path).expect("load");
        let store = restored.store().expect("store");
        let reloaded = restored.alive[0];
        assert!(matches!(
            store
                .read_lane::<ColliderDesc>()
                .and_then(|l| l.get(reloaded).cloned()),
            Some(ColliderDesc::Sphere { .. })
        ));
        assert_eq!(
            store
                .read_lane::<BodyDesc>()
                .and_then(|l| l.get(reloaded).copied()),
            Some(BodyDesc::Dynamic {
                mass: PositiveF32::expect_valid(2.0)
            })
        );
        assert_eq!(
            store
                .read_lane::<Velocity>()
                .and_then(|l| l.get(reloaded).copied()),
            Some(Velocity(Vec3::new(1.0, 2.0, 3.0)))
        );
        let _ = fs::remove_dir_all(&dir);
    }

    /// Sandboxed world with one spawned entity plus its scene path and an
    /// event channel: the shared setup of the component round-trip tests.
    struct SandboxedEntity {
        world: EditorSession,
        dir: PathBuf,
        path: ScenePath,
        entity: Entity,
        ev_tx: Sender<GameEvent>,
        ev_rx: Receiver<GameEvent>,
    }

    impl SandboxedEntity {
        fn set_component(&mut self, component: &str, value: &str) {
            let (id, generation) = (self.entity.id(), self.entity.generation());
            self.world.handle_command(
                &set_component(id, Some(generation), component, value),
                &self.ev_tx,
            );
        }
    }

    fn spawn_in_sandbox(tag: &str, name: &str) -> SandboxedEntity {
        let (mut world, dir) = sandboxed_session(tag);
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        let entity = world.spawn(Some(name.into()));
        let (ev_tx, ev_rx) = unbounded();
        SandboxedEntity {
            world,
            dir,
            path,
            entity,
            ev_tx,
            ev_rx,
        }
    }

    #[test]
    fn collider_none_survives_save_load_and_still_disables_physics() {
        let mut sandbox = spawn_in_sandbox("collider-none", "Ghost");
        sandbox.set_component("Collider", "\"None\"");
        let errors: Vec<String> = sandbox
            .ev_rx
            .try_iter()
            .filter_map(|event| match event {
                GameEvent::CustomEvent {
                    cmd_type,
                    json_data,
                } if cmd_type.as_str() == "error" => Some(json_data),
                _ => None,
            })
            .collect();
        assert!(errors.is_empty(), "set_component failed: {errors:?}");
        assert!(
            sandbox
                .world
                .store()
                .and_then(|s| s.read_lane::<RigidBody>())
                .is_none_or(|l| l.get(sandbox.world.alive[0]).is_none()),
            "an explicit `None` removes the auto body"
        );
        sandbox.world.save_scene_file(&sandbox.path).expect("save");

        let mut restored = EditorSession::with_roots(SceneRoots::new(&sandbox.dir));
        restored.load_scene_file(&sandbox.path).expect("load");
        let store = restored.store().expect("store");
        let reloaded = restored.alive[0];
        assert_eq!(
            store
                .read_lane::<ColliderDesc>()
                .and_then(|l| l.get(reloaded).cloned()),
            Some(ColliderDesc::None)
        );
        assert!(
            store
                .read_lane::<RigidBody>()
                .is_none_or(|l| l.get(reloaded).is_none()),
            "`Collider::None` still means no body after reload"
        );
        let _ = fs::remove_dir_all(&sandbox.dir);
    }

    #[test]
    fn parent_link_survives_save_load_and_world_pose_matches_chain() {
        let (mut world, dir) = sandboxed_session("hierarchy");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        let parent = world.spawn(Some("Parent".into()));
        let child = world.spawn(Some("Child".into()));
        world.world_mut().store_mut().expect("store").insert(
            child,
            TransformDesc::from_arrays([1.0, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0], [1.0, 1.0, 1.0]),
        );
        ornis_core::set_parent(world.world_mut().store_mut().expect("store"), child, parent)
            .expect("parent");
        world.save_scene_file(&path).expect("save");

        let on_disk =
            Scene::from_ron(&fs::read_to_string(path.as_path()).unwrap()).expect("valid RON");
        let child_id = &on_disk.entities[1].id;
        assert_eq!(
            on_disk.entities[1].parent.as_deref(),
            on_disk.entities[0].id.as_deref(),
            "child saved under its parent"
        );
        assert!(child_id.is_some());

        let mut restored = EditorSession::with_roots(SceneRoots::new(&dir));
        restored.load_scene_file(&path).expect("load");
        restored.tick(1.0 / 60.0);
        let store = restored.store().expect("store");
        let mut found = Vec::new();
        if let Some(links) = store.read_lane::<ChildOf>() {
            for entity in &restored.alive {
                if let Some(link) = links.get(*entity) {
                    found.push((*entity, link.parent()));
                }
            }
        }
        assert_eq!(found.len(), 1, "exactly one parent link after reload");
        let (child, parent) = found[0];
        assert_eq!(restored.scene_ids[&child], "child");
        assert_eq!(restored.scene_ids[&parent], "parent");
        let global = store
            .read_lane::<ornis_core::GlobalTransform>()
            .and_then(|l| l.get(child).copied())
            .expect("propagated world pose");
        assert_eq!(
            global.translation,
            glam::Vec3::new(1.0, 0.0, 0.0),
            "child pose is the chain of local transforms"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn invalid_hierarchy_file_keeps_the_world() {
        let (mut world, dir) = sandboxed_session("bad-hierarchy");
        world.spawn(Some("Keep".into()));
        let version = world.version;
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        // `parent` is a bare id in the file (`present` helper), not `Some(...)`.
        let ron = r#"
        Scene(
            format: 1,
            name: "broken",
            entities: [
                (id: "a", name: "A", parent: "missing", components: { "Name": "A" }),
            ],
            lights: [],
            camera: (position: (0.0, 2.5, 9.0), target: (0.0, 0.0, 0.0), up: (0.0, 1.0, 0.0), fov: 60.0, near: 0.1, far: 100.0),
            ambient: (0.1, 0.1, 0.15),
        )
        "#;
        fs::write(path.as_path(), ron).expect("write broken scene");
        let error = world.load_scene_file(&path).expect_err("dangling parent");
        assert!(error.to_string().contains("dangling parent"), "{error}");
        assert_eq!(world.version, version, "failed load bumps nothing");
        assert_eq!(world.entity_count(), 1);
        assert_eq!(world.name_of(world.alive[0]).as_deref(), Some("Keep"));

        let cycle = ron.replace("parent: \"missing\"", "parent: \"a\"");
        fs::write(path.as_path(), cycle).expect("write cycle");
        let error = world
            .load_scene_file(&path)
            .expect_err("self-parent rejected");
        assert!(error.to_string().contains("own parent"), "{error}");
        assert_eq!(world.entity_count(), 1);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn repeated_save_is_byte_stable() {
        let (mut world, dir) = sandboxed_session("stable-save");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        world.spawn(Some("A".into()));
        world.spawn(Some("B".into()));
        world.save_scene_file(&path).expect("first save");
        let first = fs::read_to_string(path.as_path()).unwrap();
        world.save_scene_file(&path).expect("second save");
        let second = fs::read_to_string(path.as_path()).unwrap();
        assert_eq!(first, second, "re-saving an unchanged world is byte-stable");
        let mut restored = EditorSession::with_roots(SceneRoots::new(&dir));
        restored.load_scene_file(&path).expect("load");
        restored.save_scene_file(&path).expect("save after load");
        assert_eq!(
            fs::read_to_string(path.as_path()).unwrap(),
            first,
            "load -> save reproduces the file"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn scene_saved_reports_the_legacy_migration_once() {
        let (ev_tx, ev_rx) = unbounded();
        let (mut world, dir) = sandboxed_session("migration");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        let legacy = fs::read_to_string(scene_file_path()).expect("editor/scene.ron readable");
        fs::write(path.as_path(), legacy).expect("write legacy scene");
        world.load_scene_file(&path).expect("legacy loads");
        while ev_rx.try_recv().is_ok() {}

        world.handle_command(
            &custom("save_scene", r#"{"path":"editor/scene.ron"}"#),
            &ev_tx,
        );
        let events = drain_all(&ev_rx);
        let saved: Value =
            serde_json::from_str(&custom_events(&events, "scene_saved")[0]).expect("payload");
        assert_eq!(
            saved["migrated"], true,
            "first save rewrites the legacy file"
        );
        let on_disk =
            Scene::from_ron(&fs::read_to_string(path.as_path()).unwrap()).expect("valid RON");
        assert_eq!(on_disk.format, ornis_assets::SCENE_FORMAT_V1);

        world.handle_command(
            &custom("save_scene", r#"{"path":"editor/scene.ron"}"#),
            &ev_tx,
        );
        let events = drain_all(&ev_rx);
        let saved: Value =
            serde_json::from_str(&custom_events(&events, "scene_saved")[0]).expect("payload");
        assert_eq!(saved["migrated"], false, "the file is format 1 now");
        let _ = fs::remove_dir_all(&dir);
    }

    /// Drains the pending `error` event payloads.
    fn error_events(ev_rx: &Receiver<GameEvent>) -> Vec<String> {
        ev_rx
            .try_iter()
            .filter_map(|event| match event {
                GameEvent::CustomEvent {
                    cmd_type,
                    json_data,
                } if cmd_type.as_str() == "error" => Some(json_data),
                _ => None,
            })
            .collect()
    }

    /// Typed component of `entity` in a session's store (test convenience).
    fn component_of<T: 'static + Clone + Send + Sync>(
        world: &EditorSession,
        entity: Entity,
    ) -> Option<T> {
        world
            .store()
            .and_then(|store| read_component(store, entity))
    }

    /// `Root` and `Child` descriptions of a saved scene.
    fn root_and_child(scene: &Scene) -> (&EntityDesc, &EntityDesc) {
        let root = scene
            .entities
            .iter()
            .find(|entity| entity.name == "Root")
            .expect("root saved");
        let child = scene
            .entities
            .iter()
            .find(|entity| entity.name == "Child")
            .expect("child saved");
        (root, child)
    }

    /// Links `member` under `root` and `child` under `member`.
    fn link_member_child(world: &mut EditorSession, root: Entity, member: Entity, child: Entity) {
        let store = world.world_mut().store_mut().expect("store");
        set_parent(store, member, root).expect("member under root");
        set_parent(store, child, member).expect("child under member");
    }

    /// Sandboxed world with a `Root`, a member entity and a `Child` entity.
    fn root_member_child(
        tag: &str,
        member_name: &str,
    ) -> (EditorSession, PathBuf, Entity, Entity, Entity) {
        let (mut world, dir) = sandboxed_session(tag);
        let root = world.spawn(Some("Root".into()));
        let member = world.spawn(Some(member_name.into()));
        let child = world.spawn(Some("Child".into()));
        (world, dir, root, member, child)
    }

    #[test]
    fn child_of_chrome_saves_under_its_saved_ancestor() {
        let (mut world, dir, root, chrome, child) = root_member_child("chrome-parent", "Chrome");
        world
            .world_mut()
            .store_mut()
            .expect("store")
            .insert(chrome, EditorOnly);
        link_member_child(&mut world, root, chrome, child);
        let scene = world.to_scene();
        let (root_desc, child_desc) = root_and_child(&scene);
        assert!(
            scene.entities.iter().all(|entity| entity.name != "Chrome"),
            "chrome is not written"
        );
        assert_eq!(
            child_desc.parent.as_deref(),
            root_desc.id.as_deref(),
            "the child links to the nearest saved ancestor, not the chrome"
        );
        // And the resulting scene loads (no dangling parent).
        let mut restored = EditorSession::new();
        assert!(restored.load_scene(scene) > 0, "the saved scene reloads");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn component_lights_round_trip_without_resurrection() {
        let mut sandbox = spawn_in_sandbox("light-roundtrip", "Lamp");
        sandbox.set_component(
            "Light",
            r#"{"Directional": {"direction": [0.0, 1.0, 0.0], "intensity": 2.0, "color": [1.0, 0.0, 0.0]}}"#,
        );
        sandbox.world.save_scene_file(&sandbox.path).expect("save");
        let mut restored = EditorSession::with_roots(SceneRoots::new(&sandbox.dir));
        restored.load_scene_file(&sandbox.path).expect("load");
        let lights = &restored.environment().expect("environment").lights;
        assert_eq!(lights.len(), 1, "the component's light is the environment");
        assert!(
            matches!(&lights[0], LightDesc::Directional { intensity, .. } if *intensity == 2.0)
        );
        // Saving again keeps exactly one light (no duplicate from the root list).
        restored.save_scene_file(&sandbox.path).expect("save again");
        let on_disk = Scene::from_ron(&fs::read_to_string(sandbox.path.as_path()).unwrap())
            .expect("valid RON");
        assert_eq!(on_disk.lights.len(), 1);
        let _ = fs::remove_dir_all(&sandbox.dir);
    }

    #[test]
    fn second_camera_write_is_allowed() {
        const CAMERA: &str = r#"{"position": [1.0, 2.0, 3.0], "target": [0.0, 0.0, 0.0], "up": [0.0, 1.0, 0.0], "fov": 60.0, "near": 0.1, "far": 100.0}"#;
        let mut world = EditorSession::new();
        let first = world.spawn(Some("Main".into()));
        let second = world.spawn(Some("Alt".into()));
        let (ev_tx, ev_rx) = unbounded();
        for entity in [first, second] {
            world.handle_command(
                &set_component(entity.id(), Some(entity.generation()), "Camera", CAMERA),
                &ev_tx,
            );
        }
        assert!(
            error_events(&ev_rx).is_empty(),
            "several cameras are allowed; only several *active* ones are not"
        );
        let store = world.store().expect("store");
        assert!(
            store
                .read_lane::<CameraDesc>()
                .is_some_and(|lane| lane.contains(first) && lane.contains(second))
        );
    }

    #[test]
    fn camera_write_keeps_legacy_root_lights() {
        const CAMERA: &str = r#"{"position": [1.0, 2.0, 3.0], "target": [0.0, 0.0, 0.0], "up": [0.0, 1.0, 0.0], "fov": 60.0, "near": 0.1, "far": 100.0}"#;
        let mut world = EditorSession::new();
        let ron = fs::read_to_string(scene_file_path()).expect("editor/scene.ron readable");
        world.load_scene_ron(&ron).expect("legacy scene loads");
        let before = world.environment().expect("env").lights.clone();
        assert!(!before.is_empty());
        let entity = world.spawn(Some("Alt".into()));
        let (ev_tx, _ev_rx) = unbounded();
        world.handle_command(
            &set_component(entity.id(), Some(entity.generation()), "Camera", CAMERA),
            &ev_tx,
        );
        assert_eq!(
            world.environment().expect("env").lights,
            before,
            "a Camera component must not erase the legacy root lights"
        );
    }

    #[test]
    fn legacy_lights_survive_an_unrelated_despawn() {
        let mut world = EditorSession::new();
        let ron = fs::read_to_string(scene_file_path()).expect("editor/scene.ron readable");
        world.load_scene_ron(&ron).expect("legacy scene loads");
        let before = world.environment().expect("env").lights.clone();
        assert!(!before.is_empty());
        let victim = world.alive[0];
        world
            .despawn(victim.id(), victim.generation())
            .expect("victim alive");
        assert_eq!(
            world.environment().expect("env").lights,
            before,
            "an entity without Light must not clear the legacy root lights"
        );
    }

    #[test]
    fn light_component_edit_updates_the_wire_environment() {
        let mut world = EditorSession::new();
        let entity = world.spawn(Some("Lamp".into()));
        let (id, generation) = (entity.id(), entity.generation());
        let (ev_tx, _ev_rx) = unbounded();
        world.handle_command(
            &set_component(
                id,
                Some(generation),
                "Light",
                r#"{"Directional": {"direction": [0.0, 1.0, 0.0], "intensity": 2.0, "color": [1.0, 0.0, 0.0]}}"#,
            ),
            &ev_tx,
        );
        // One source of truth: the component write refreshes the environment
        // that `/api/scene` and the renderer read.
        assert_eq!(world.environment().expect("env").lights.len(), 1);
        let scene = scene_of(&world);
        assert_eq!(scene["lights"].as_array().expect("lights").len(), 1);
    }

    #[test]
    fn despawned_light_does_not_resurrect_after_reload() {
        let mut sandbox = spawn_in_sandbox("light-despawn", "Lamp");
        sandbox.set_component(
            "Light",
            r#"{"Directional": {"direction": [0.0, 1.0, 0.0], "intensity": 2.0, "color": [1.0, 0.0, 0.0]}}"#,
        );
        let entity = sandbox.entity;
        sandbox
            .world
            .despawn(entity.id(), entity.generation())
            .expect("light entity alive");
        assert!(
            sandbox.world.environment().expect("env").lights.is_empty(),
            "the despawn clears the environment"
        );
        sandbox.world.save_scene_file(&sandbox.path).expect("save");
        let mut restored = EditorSession::with_roots(SceneRoots::new(&sandbox.dir));
        restored.load_scene_file(&sandbox.path).expect("load");
        assert!(
            restored.environment().expect("env").lights.is_empty(),
            "the old root list must not resurrect the light"
        );
        let _ = fs::remove_dir_all(&sandbox.dir);
    }

    #[test]
    fn child_collider_edit_uses_the_world_pose() {
        let mut world = EditorSession::new();
        let parent = world.spawn_with(
            Some("Parent".into()),
            TransformDesc::from_arrays([5.0, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0], [1.0, 1.0, 1.0]),
            default_mesh(),
            default_material(),
        );
        let child = world.spawn_with(
            Some("Child".into()),
            TransformDesc::from_arrays([1.0, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0], [1.0, 1.0, 1.0]),
            default_mesh(),
            default_material(),
        );
        ornis_core::set_parent(world.world_mut().store_mut().expect("store"), child, parent)
            .expect("parent");
        // One frame propagates the parent pose into `GlobalTransform`.
        world.tick(1.0 / 60.0);

        let (ev_tx, _ev_rx) = unbounded();
        world.handle_command(
            &set_component(
                child.id(),
                Some(child.generation()),
                "Collider",
                r#"{"Sphere": {"radius": 0.5}}"#,
            ),
            &ev_tx,
        );
        let body = world
            .store()
            .and_then(|store| store.read_lane::<RigidBody>())
            .and_then(|lane| lane.get(child).cloned())
            .expect("child body");
        assert_eq!(
            body.position,
            glam::Vec3::new(6.0, 0.0, 0.0),
            "live edit uses the propagated world pose for children"
        );
    }

    #[test]
    fn v1_entity_without_mesh_is_not_a_default_sphere() {
        let ron = r#"
        Scene(
            format: 1,
            name: "group",
            entities: [(id: "group", components: {"Name": "Group"})],
            lights: [],
            ambient: (0.1, 0.1, 0.1),
        )
        "#;
        let mut world = EditorSession::new();
        world.load_scene_ron(ron).expect("loads");
        let entity = world.alive[0];
        assert!(
            world
                .store()
                .expect("store")
                .read_lane::<MeshDesc>()
                .is_none_or(|lane| !lane.contains(entity)),
            "a v1 entity without Mesh must not become a unit sphere"
        );
        let saved = world.to_scene();
        assert!(!saved.entities[0].components.contains_key("Mesh"));
        assert!(!saved.entities[0].components.contains_key("Material"));
    }

    #[test]
    fn legacy_migration_keeps_a_backup() {
        let (mut world, dir) = sandboxed_session("migration-backup");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        let legacy = fs::read_to_string(scene_file_path()).expect("editor/scene.ron readable");
        fs::write(path.as_path(), &legacy).expect("write legacy");
        world.load_scene_file(&path).expect("loads");
        world.save_scene_file(&path).expect("save");
        let backup = dir.join("editor/scene.ron.bak");
        assert_eq!(
            fs::read_to_string(&backup).expect("backup written"),
            legacy,
            "the original legacy bytes are kept"
        );
        world.save_scene_file(&path).expect("save again");
        assert_eq!(
            fs::read_to_string(&backup).expect("backup kept"),
            legacy,
            "the backup is written once"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    /// A `Model` component references a glTF by path: the editor loads it
    /// through the AssetServer, spawns its hierarchy and saves the reference
    /// back, not the expanded entities.
    #[test]
    fn model_reference_expands_and_saves_as_a_reference() {
        let (mut world, dir) = sandboxed_session("model-ref");
        let starter = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/starter/ual1_standard.glb");
        fs::copy(&starter, dir.join("assets/hero.glb")).expect("copy model");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(
            path.as_path(),
            r#"
            Scene(
                format: 1,
                name: "models",
                entities: [
                    (id: "hero", components: {"Name": "Hero", "Model": {"path": "assets/hero.glb"}}),
                ],
                lights: [],
                ambient: (0.1, 0.1, 0.1),
            )
            "#,
        )
        .expect("write scene");
        world.load_scene_file(&path).expect("loads the model");
        assert!(
            !world.instance_members.is_empty(),
            "model hierarchy spawned"
        );
        assert!(world.alive.len() > 1, "members join the protocol list");
        // The model handle lives in the surviving AssetServer (it was loaded
        // while building the replacement world).
        let handle = world
            .store()
            .and_then(|store| store.read_lane::<crate::ModelInstance>())
            .and_then(|lane| lane.data.first().map(|instance| instance.model))
            .expect("model instance");
        assert!(
            world.world.assets().get(&handle).is_some(),
            "the loaded model survives the session swap"
        );

        world.save_scene_file(&path).expect("save");
        let on_disk =
            Scene::from_ron(&fs::read_to_string(path.as_path()).unwrap()).expect("valid RON");
        assert_eq!(on_disk.entities.len(), 1, "only the container is saved");
        assert!(
            on_disk.entities[0]
                .components
                .contains_key(ornis_assets::ModelRef::NAME),
            "the reference survives"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn model_reference_is_sandboxed_and_missing_files_are_typed() {
        let (mut world, dir) = sandboxed_session("model-errors");
        world.spawn(Some("Keep".into()));
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        let scene = |model: &str| {
            format!(
                r#"
                Scene(
                    format: 1,
                    name: "models",
                    entities: [
                        (id: "hero", components: {{"Name": "Hero", "Model": {{"path": "{model}"}}}}),
                    ],
                    lights: [],
                    ambient: (0.1, 0.1, 0.1),
                )
                "#
            )
        };
        fs::write(path.as_path(), scene("../outside.glb")).expect("write escaping");
        let error = world.load_scene_file(&path).expect_err("sandbox");
        assert!(error.to_string().contains("model"), "{error}");

        fs::write(path.as_path(), scene("assets/nope.glb")).expect("write missing");
        let error = world.load_scene_file(&path).expect_err("missing model");
        assert!(error.to_string().contains("nope.glb"), "{error}");
        assert_eq!(world.entity_count(), 1, "the world is untouched");
        assert_eq!(world.name_of(world.alive[0]).as_deref(), Some("Keep"));
        let _ = fs::remove_dir_all(&dir);
    }

    /// Writes a two-entity prefab (`guard` root + `hat` child) and returns a
    /// scene text instantiating it under `container`.
    fn write_prefab(dir: &Path) -> String {
        fs::create_dir_all(dir.join("assets/prefabs")).expect("prefab dir");
        fs::write(
            dir.join("assets/prefabs/guard.ron"),
            r#"
            Scene(
                format: 1,
                name: "guard",
                entities: [
                    (id: "guard", components: {
                        "Name": "Guard",
                        "Transform": (translation: (0.0, 0.0, 0.0), rotation: (0.0, 0.0, 0.0, 1.0), scale: (1.0, 1.0, 1.0)),
                        "Mesh": {"Sphere": (radius: 0.5, segments: 8, rings: 4)},
                        "Material": {"Dielectric": (base_color: (1.0, 1.0, 1.0), roughness: 0.5)},
                    }),
                    (id: "hat", parent: "guard", components: {
                        "Name": "Hat",
                        "Transform": (translation: (0.0, 1.0, 0.0), rotation: (0.0, 0.0, 0.0, 1.0), scale: (1.0, 1.0, 1.0)),
                        "Mesh": {"Sphere": (radius: 0.2, segments: 8, rings: 4)},
                        "Material": {"Dielectric": (base_color: (1.0, 1.0, 1.0), roughness: 0.5)},
                    }),
                ],
                lights: [],
                ambient: (0.1, 0.1, 0.1),
            )
            "#,
        )
        .expect("write prefab");
        r#"
        Scene(
            format: 1,
            name: "level",
            entities: [
                (id: "npc", components: {"Name": "Npc"}, instance: (
                    scene: "assets/prefabs/guard.ron",
                    overrides: {
                        "Transform": (translation: (4.0, 0.0, 0.0), rotation: (0.0, 0.0, 0.0, 1.0), scale: (1.0, 1.0, 1.0)),
                        "hat.Transform": (translation: (0.0, 2.0, 0.0), rotation: (0.0, 0.0, 0.0, 1.0), scale: (1.0, 1.0, 1.0)),
                    },
                )),
            ],
            lights: [],
            ambient: (0.1, 0.1, 0.1),
        )
        "#
        .to_owned()
    }

    /// Current text of the `guard` prefab written by [`write_prefab`].
    fn guard_text(dir: &Path) -> String {
        fs::read_to_string(dir.join("assets/prefabs/guard.ron")).expect("guard prefab")
    }

    /// Scene text instantiating `prefab` under one container.
    fn scene_with_instance(prefab: &str) -> String {
        format!(
            r#"
            Scene(
                format: 1,
                name: "level",
                entities: [
                    (id: "npc", components: {{"Name": "Npc"}}, instance: (scene: "{prefab}", overrides: {{}})),
                ],
                lights: [],
                ambient: (0.1, 0.1, 0.1),
            )
            "#
        )
    }

    /// Whether an alive entity carries `name`.
    fn has_name(world: &EditorSession, name: &str) -> bool {
        world
            .alive
            .iter()
            .any(|entity| world.name_of(*entity).as_deref() == Some(name))
    }

    /// Clears the prefab watchers' mtime baselines: the poll logic is what is
    /// under test, not the filesystem's timestamp granularity
    /// ([`prefab_watch_fires_on_a_real_mtime_change`] covers the real mtime).
    fn reset_prefabs(prefab_watches: &mut [FileWatch]) {
        for watch in prefab_watches.iter_mut() {
            watch.last_mtime = None;
        }
    }

    /// Polls the watchers once with cleared prefab baselines. The root scene
    /// watcher keeps its baseline unless the test clears it on purpose.
    fn poll_watches(
        world: &mut EditorSession,
        scene_watch: &mut Option<FileWatch>,
        prefab_watches: &mut [FileWatch],
        ev_tx: &Sender<GameEvent>,
    ) {
        reset_prefabs(prefab_watches);
        poll_scene_watches(world, scene_watch, prefab_watches, ev_tx);
    }

    /// [`poll_watches`] for the common case without a root scene watcher.
    fn poll_prefabs(
        world: &mut EditorSession,
        prefab_watches: &mut [FileWatch],
        ev_tx: &Sender<GameEvent>,
    ) {
        poll_watches(world, &mut None, prefab_watches, ev_tx);
    }

    #[test]
    fn instance_expands_with_overrides_and_saves_as_reference() {
        let (mut world, dir) = sandboxed_session("instance");
        let scene = write_prefab(&dir);
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(path.as_path(), scene).expect("write scene");
        world.load_scene_file(&path).expect("instance expands");
        assert_eq!(world.instance_members.len(), 2, "guard + hat are members");
        let container = world.id_entities["npc"];
        assert!(
            world.instance_descs.contains_key(&container),
            "reference kept"
        );

        // The override targets the prefab root, the child composes under it.
        let root = world.id_entities["npc/guard"];
        let hat = world.id_entities["npc/hat"];
        let store = world.store().expect("store");
        let root_pose = store
            .read_lane::<TransformDesc>()
            .and_then(|lane| lane.get(root).cloned())
            .expect("root pose");
        assert_eq!(root_pose.translation, Vec3::new(4.0, 0.0, 0.0));
        let hat_global = store
            .read_lane::<ornis_core::GlobalTransform>()
            .and_then(|lane| lane.get(hat).copied())
            .expect("hat global");
        assert_eq!(
            hat_global.translation,
            Vec3::new(4.0, 2.0, 0.0),
            "a `node.Component` override reaches that node"
        );

        world.save_scene_file(&path).expect("save");
        let first = fs::read_to_string(path.as_path()).unwrap();
        let on_disk = Scene::from_ron(&first).expect("valid RON");
        assert_eq!(on_disk.entities.len(), 1, "only the container is saved");
        let instance = on_disk.entities[0].instance.as_ref().expect("reference");
        assert_eq!(instance.scene, "assets/prefabs/guard.ron");
        assert!(instance.overrides.contains_key("Transform"));
        world.save_scene_file(&path).expect("save again");
        assert_eq!(
            fs::read_to_string(path.as_path()).unwrap(),
            first,
            "instance save is stable"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn prefab_edit_reloads_the_loaded_source_not_the_default() {
        let (ev_tx, _ev_rx) = unbounded();
        let (mut world, dir) = sandboxed_session("prefab-source");
        let scene = write_prefab(&dir);
        // The default file holds a different world: reloading it by mistake
        // would show up as its scene name.
        let default = dir.join("editor/scene.ron");
        fs::write(
            &default,
            r#"Scene(format: 1, name: "default", entities: [], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write default");
        let custom_path = world.scene_path("editor/custom.ron").expect("sandboxed");
        fs::write(custom_path.as_path(), scene).expect("write custom");
        world.load_scene_file(&custom_path).expect("loads custom");
        let prefab = world.reference_paths()[0].clone();
        let text = fs::read_to_string(&prefab).expect("prefab");
        fs::write(&prefab, text.replace("Hat", "Cap")).expect("edit prefab");

        // The scene watcher points at the default file (it never changed).
        let mut scene_watch = Some(FileWatch::new(default));
        let mut prefab_watches = reference_watches(&world);
        poll_watches(&mut world, &mut scene_watch, &mut prefab_watches, &ev_tx);
        assert_eq!(world.scene_name, "level", "the custom source was reloaded");
        assert!(
            world
                .alive
                .iter()
                .any(|entity| world.name_of(*entity).as_deref() == Some("Cap")),
            "the prefab edit is visible"
        );
        // The watchers follow the world (a load changes the reference set).
        world
            .load_scene_file(&custom_path)
            .expect("reloads the custom source");
        sync_prefab_watches(&world, &mut prefab_watches);
        assert_eq!(prefab_watches.len(), world.reference_paths().len());
        let _ = fs::remove_dir_all(&dir);
    }

    /// The full watcher cycle on the root scene: edit the prefab, poll,
    /// break it, poll (world kept, error reported, broken file still
    /// watched), fix it, poll again and see the repaired world.
    #[test]
    fn prefab_edit_reloads_the_root_scene() {
        let (ev_tx, ev_rx) = unbounded();
        let (mut world, dir) = sandboxed_session("prefab-reload");
        let scene = write_prefab(&dir);
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(path.as_path(), scene).expect("write scene");
        world.load_scene_file(&path).expect("loads");
        let prefab = world
            .reference_paths()
            .first()
            .expect("the prefab is a tracked reference")
            .clone();
        assert!(prefab.ends_with("assets/prefabs/guard.ron"), "{prefab:?}");

        // Rename an entity inside the prefab: the poll reloads the root.
        fs::write(&prefab, guard_text(&dir).replace("Hat", "Cap")).expect("edit prefab");
        let mut watches = reference_watches(&world);
        poll_prefabs(&mut world, &mut watches, &ev_tx);
        assert!(has_name(&world, "Cap"), "the prefab edit is visible");

        // A broken prefab keeps the world and reports the error to the UI.
        let entities_before = world.entity_count();
        fs::write(&prefab, "not ron {{{").expect("break prefab");
        let mut watches = reference_watches(&world);
        poll_prefabs(&mut world, &mut watches, &ev_tx);
        assert_eq!(
            world.entity_count(),
            entities_before,
            "the world is untouched"
        );
        assert!(
            world.reference_paths().contains(&prefab),
            "the broken prefab stays watched"
        );
        let events = drain_all(&ev_rx);
        assert_eq!(custom_events(&events, "error").len(), 1, "the UI sees it");

        // Fixing it reloads on the next poll: the watch survived the error.
        fs::write(&prefab, guard_text(&dir).replace("Hat", "Cap")).expect("fix prefab");
        let mut watches = reference_watches(&world);
        poll_prefabs(&mut world, &mut watches, &ev_tx);
        assert!(has_name(&world, "Cap"), "the fixed prefab reloads");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn nested_prefab_is_watched() {
        let (ev_tx, _ev_rx) = unbounded();
        let (mut world, dir) = sandboxed_session("prefab-nested");
        let _ = write_prefab(&dir);
        fs::write(
            dir.join("assets/prefabs/outer.ron"),
            r#"
            Scene(
                format: 1,
                name: "outer",
                entities: [
                    (id: "inner", components: {"Name": "Inner"}, instance: (
                        scene: "assets/prefabs/guard.ron",
                        overrides: {},
                    )),
                ],
                lights: [],
                ambient: (0.1, 0.1, 0.1),
            )
            "#,
        )
        .expect("write outer");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(
            path.as_path(),
            scene_with_instance("assets/prefabs/outer.ron"),
        )
        .expect("write scene");
        world.load_scene_file(&path).expect("nested expands");
        assert!(
            world
                .reference_paths()
                .iter()
                .any(|path| path.ends_with("assets/prefabs/outer.ron")),
            "the referenced prefab is tracked"
        );
        assert!(
            world
                .reference_paths()
                .iter()
                .any(|path| path.ends_with("assets/prefabs/guard.ron")),
            "the nested prefab is tracked too"
        );

        // Editing the nested prefab reloads the root scene.
        let guard = dir
            .join("assets/prefabs/guard.ron")
            .canonicalize()
            .expect("canonical guard");
        fs::write(&guard, guard_text(&dir).replace("Hat", "Cap")).expect("edit nested");
        let mut watches = reference_watches(&world);
        poll_prefabs(&mut world, &mut watches, &ev_tx);
        assert!(has_name(&world, "Cap"), "the nested edit is visible");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn deleted_prefab_stays_watched_and_reloads_when_recreated() {
        let (ev_tx, _ev_rx) = unbounded();
        let (mut world, dir) = sandboxed_session("prefab-deleted");
        let scene = write_prefab(&dir);
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(path.as_path(), scene).expect("write scene");
        world.load_scene_file(&path).expect("loads");
        let prefab = world.reference_paths()[0].clone();
        let text = guard_text(&dir);
        let mut watches = reference_watches(&world);

        // A deleted prefab cannot reload the world, but the watcher stays.
        fs::remove_file(&prefab).expect("delete prefab");
        poll_prefabs(&mut world, &mut watches, &ev_tx);
        assert!(has_name(&world, "Hat"), "the world is untouched");

        // Recreating it fires the same watcher and the world reloads.
        fs::write(&prefab, text.replace("Hat", "Cap")).expect("recreate prefab");
        poll_prefabs(&mut world, &mut watches, &ev_tx);
        assert!(has_name(&world, "Cap"), "the recreated prefab reloads");
        let _ = fs::remove_dir_all(&dir);
    }

    /// A failed load of another scene keeps the live world's watchers: its
    /// prefabs must not reload the file that is still open.
    #[test]
    fn failed_load_of_another_scene_keeps_the_current_watchers() {
        let (ev_tx, _ev_rx) = unbounded();
        let (mut world, dir) = sandboxed_session("prefab-failed-load");
        let scene = write_prefab(&dir);
        let a_path = world.scene_path("editor/a.ron").expect("sandboxed");
        fs::write(a_path.as_path(), scene).expect("write a");
        world.load_scene_file(&a_path).expect("a loads");
        let a_references = world.reference_paths().to_vec();
        assert!(!a_references.is_empty());

        // B references a broken prefab: its load fails and A stays live.
        let broken = dir.join("assets/prefabs/broken.ron");
        fs::write(&broken, "not ron {{{").expect("write broken");
        let b_path = world.scene_path("editor/b.ron").expect("sandboxed");
        fs::write(
            b_path.as_path(),
            scene_with_instance("assets/prefabs/broken.ron"),
        )
        .expect("write b");
        world.load_scene_file(&b_path).expect_err("broken prefab");
        assert_eq!(world.loaded_path.as_deref(), Some(a_path.as_path()));
        assert_eq!(
            world.reference_paths(),
            a_references.as_slice(),
            "B's prefabs do not steal A's watchers"
        );

        // Editing B's prefab must not reload A: no watcher fires.
        let mut watches = reference_watches(&world);
        fs::write(&broken, guard_text(&dir)).expect("edit broken");
        let version = world.version();
        let mut scene_watch = None;
        poll_scene_watches(&mut world, &mut scene_watch, &mut watches, &ev_tx);
        assert_eq!(world.version(), version, "A was not reloaded");
        assert!(has_name(&world, "Hat"));
        let _ = fs::remove_dir_all(&dir);
    }

    /// A prefab edit during Play is deferred: the watcher is not polled, so
    /// the change fires after Stop instead of silently dropping the Play
    /// snapshot mid-simulation.
    #[test]
    fn prefab_reload_is_deferred_until_stop() {
        let (ev_tx, _ev_rx) = unbounded();
        let (mut world, dir) = sandboxed_session("prefab-play");
        let scene = write_prefab(&dir);
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(path.as_path(), scene).expect("write scene");
        world.load_scene_file(&path).expect("loads");
        let prefab = world.reference_paths()[0].clone();
        let mut watches = reference_watches(&world);

        world.play();
        fs::write(&prefab, guard_text(&dir).replace("Hat", "Cap")).expect("edit prefab");
        poll_prefabs(&mut world, &mut watches, &ev_tx);
        assert_eq!(world.mode(), EditorMode::Play, "Play is not interrupted");
        assert!(has_name(&world, "Hat"), "the reload waits for Stop");

        world.stop();
        poll_prefabs(&mut world, &mut watches, &ev_tx);
        assert_eq!(world.mode(), EditorMode::Edit);
        assert!(
            has_name(&world, "Cap"),
            "the deferred edit applies after Stop"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    /// A root watcher that only sees the session's own save must not swallow
    /// a prefab edit from the same tick.
    #[test]
    fn prefab_edit_applies_when_the_root_self_save_is_pending() {
        let (ev_tx, _ev_rx) = unbounded();
        let (mut world, dir) = sandboxed_session("prefab-self-save");
        let scene = write_prefab(&dir);
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(path.as_path(), scene).expect("write scene");
        world.load_scene_file(&path).expect("loads");
        // The session's own save leaves the fingerprint the root poll matches.
        world.save_scene_file(&path).expect("save");

        let mut scene_watch = Some(FileWatch::new(path.as_path().to_path_buf()));
        let mut watches = reference_watches(&world);
        let prefab = world.reference_paths()[0].clone();
        fs::write(&prefab, guard_text(&dir).replace("Hat", "Cap")).expect("edit prefab");
        // The root watcher must fire for the self-save gate to be exercised.
        scene_watch.as_mut().expect("watch").last_mtime = None;
        poll_watches(&mut world, &mut scene_watch, &mut watches, &ev_tx);
        assert!(
            has_name(&world, "Cap"),
            "the prefab edit is not swallowed by the self-save gate"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    /// Two prefabs edited together (a `git checkout`) must reload once: every
    /// watcher is polled, so none keeps a stale baseline for the next tick.
    #[test]
    fn two_changed_prefabs_reload_once() {
        let (ev_tx, ev_rx) = unbounded();
        let (mut world, dir) = sandboxed_session("prefab-two-changed");
        let _ = write_prefab(&dir);
        let guard = dir.join("assets/prefabs/guard.ron");
        let shield = dir.join("assets/prefabs/shield.ron");
        fs::copy(&guard, &shield).expect("copy prefab");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        let instance = |id: &str, prefab: &str| {
            format!(
                r#"(id: "{id}", components: {{"Name": "{id}"}}, instance: (scene: "assets/prefabs/{prefab}", overrides: {{}}))"#
            )
        };
        fs::write(
            path.as_path(),
            format!(
                "Scene(format: 1, name: \"level\", entities: [{}, {}], lights: [], ambient: (0.1, 0.1, 0.1))",
                instance("a", "guard.ron"),
                instance("b", "shield.ron")
            ),
        )
        .expect("write scene");
        world.load_scene_file(&path).expect("loads");
        let mut watches = reference_watches(&world);
        assert_eq!(watches.len(), 2, "both prefabs are watched");

        // Both change at once; the baselines are cleared once, together.
        fs::write(&guard, guard_text(&dir).replace("Hat", "Cap")).expect("edit guard");
        fs::write(&shield, guard_text(&dir).replace("Hat", "Cap")).expect("edit shield");
        reset_prefabs(&mut watches);
        let mut scene_watch = None;
        poll_scene_watches(&mut world, &mut scene_watch, &mut watches, &ev_tx);
        let events = drain_all(&ev_rx);
        assert_eq!(
            custom_events(&events, "warning").len(),
            1,
            "one reload for two edits"
        );

        // No reset before the second poll: a short-circuited watcher would
        // still hold its stale baseline and reload again.
        let version = world.version();
        poll_scene_watches(&mut world, &mut scene_watch, &mut watches, &ev_tx);
        assert_eq!(world.version(), version, "no redundant second reload");
        assert!(drain_all(&ev_rx).is_empty(), "and no duplicate events");
        let _ = fs::remove_dir_all(&dir);
    }

    /// The watcher sees a real filesystem mtime change: no baseline reset, and
    /// the timestamp is moved forward explicitly so even a coarse (1 s) mtime
    /// granularity cannot hide the edit.
    #[test]
    fn prefab_watch_fires_on_a_real_mtime_change() {
        let (ev_tx, _ev_rx) = unbounded();
        let (mut world, dir) = sandboxed_session("prefab-mtime");
        let scene = write_prefab(&dir);
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(path.as_path(), scene).expect("write scene");
        world.load_scene_file(&path).expect("loads");
        let prefab = world.reference_paths()[0].clone();
        let mut watches = reference_watches(&world);

        fs::write(&prefab, guard_text(&dir).replace("Hat", "Cap")).expect("edit prefab");
        fs::OpenOptions::new()
            .write(true)
            .open(&prefab)
            .expect("open prefab")
            .set_modified(SystemTime::now() + Duration::from_secs(2))
            .expect("set mtime");

        let mut scene_watch = None;
        poll_scene_watches(&mut world, &mut scene_watch, &mut watches, &ev_tx);
        assert!(has_name(&world, "Cap"), "a real mtime change reloads");
        let _ = fs::remove_dir_all(&dir);
    }

    /// A failed reload of the current scene keeps its watchers even when the
    /// second path reaches the same file through a symlink: the source
    /// comparison is canonical, not lexical.
    #[cfg(unix)]
    #[test]
    fn symlinked_source_keeps_the_watchers_of_a_failed_reload() {
        use std::os::unix::fs::symlink;
        let (ev_tx, _ev_rx) = unbounded();
        let (mut world, dir) = sandboxed_session("prefab-symlink-source");
        let _ = write_prefab(&dir);
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(
            path.as_path(),
            scene_with_instance("assets/prefabs/guard.ron"),
        )
        .expect("write scene");
        world.load_scene_file(&path).expect("loads");
        assert!(
            world
                .reference_paths()
                .iter()
                .any(|reference| reference.ends_with("assets/prefabs/guard.ron")),
        );

        // The same scene file reached through a symlink now references a
        // broken prefab: the reload fails but must keep watching it.
        let broken = dir.join("assets/prefabs/broken.ron");
        fs::write(&broken, "not ron {{{").expect("write broken");
        fs::write(
            path.as_path(),
            scene_with_instance("assets/prefabs/broken.ron"),
        )
        .expect("rewrite scene");
        symlink(path.as_path(), dir.join("editor/alias.ron")).expect("symlink");
        let alias = world.scene_path("editor/alias.ron").expect("sandboxed");
        world.load_scene_file(&alias).expect_err("broken prefab");
        assert!(
            world
                .reference_paths()
                .iter()
                .any(|reference| reference.ends_with("assets/prefabs/broken.ron")),
            "the failed reload keeps its own prefabs watched, not the stale ones"
        );

        // Fixing the broken prefab reloads through that watcher.
        fs::write(&broken, guard_text(&dir)).expect("fix broken");
        let mut watches = reference_watches(&world);
        poll_prefabs(&mut world, &mut watches, &ev_tx);
        assert!(has_name(&world, "Hat"), "the fixed prefab reloads");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn two_instances_are_independent() {
        let (mut world, dir) = sandboxed_session("two-instances");
        let _ = write_prefab(&dir);
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        let instance = |id: &str| {
            format!(
                r#"(id: "{id}", components: {{"Name": "{id}"}}, instance: (scene: "assets/prefabs/guard.ron", overrides: {{}}))"#
            )
        };
        fs::write(
            path.as_path(),
            format!(
                "Scene(format: 1, name: \"level\", entities: [{}, {}], lights: [], ambient: (0.1, 0.1, 0.1))",
                instance("a"),
                instance("b")
            ),
        )
        .expect("write scene");
        world.load_scene_file(&path).expect("both expand");
        assert_eq!(world.instance_members.len(), 4);
        let a_hat = world.id_entities["a/hat"];
        let b_hat = world.id_entities["b/hat"];
        assert_ne!(a_hat, b_hat, "each instance gets its own entities");
        {
            let store = world.world_mut().store_mut().expect("store");
            let mut lane = store.write_lane::<TransformDesc>().expect("lane");
            lane.get_mut(a_hat).expect("a hat").translation = Vec3::new(9.0, 9.0, 9.0);
        }
        let store = world.store().expect("store");
        assert_eq!(
            store
                .read_lane::<TransformDesc>()
                .and_then(|lane| lane.get(b_hat).cloned())
                .expect("b hat")
                .translation,
            Vec3::new(0.0, 1.0, 0.0),
            "the other instance is untouched"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn cyclic_and_too_deep_instances_are_rejected() {
        let (mut world, dir) = sandboxed_session("instance-errors");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::create_dir_all(dir.join("assets/prefabs")).expect("prefab dir");
        for (from, to) in [("a", "b"), ("b", "a")] {
            fs::write(
                dir.join(format!("assets/prefabs/{from}.ron")),
                format!(
                    r#"Scene(format: 1, name: "{from}", entities: [(id: "root", components: {{"Name": "Root"}}, instance: (scene: "assets/prefabs/{to}.ron", overrides: {{}}))], lights: [], ambient: (0.1, 0.1, 0.1))"#
                ),
            )
            .expect("write prefab");
        }
        fs::write(
            path.as_path(),
            r#"Scene(format: 1, name: "level", entities: [(id: "npc", components: {"Name": "Npc"}, instance: (scene: "assets/prefabs/a.ron", overrides: {}))], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write scene");
        let error = world.load_scene_file(&path).expect_err("cycle");
        assert!(error.to_string().contains("cyclic"), "{error}");

        // A 17-deep chain exceeds the nesting limit (16).
        for level in 0..17 {
            let next = if level == 16 {
                String::new()
            } else {
                format!(
                    r#", (id: "next", components: {{"Name": "Next"}}, instance: (scene: "assets/prefabs/deep{}.ron", overrides: {{}}))"#,
                    level + 1
                )
            };
            fs::write(
                dir.join(format!("assets/prefabs/deep{level}.ron")),
                format!(
                    r#"Scene(format: 1, name: "deep{level}", entities: [(id: "root", components: {{"Name": "Level"}}){next}], lights: [], ambient: (0.1, 0.1, 0.1))"#
                ),
            )
            .expect("write prefab");
        }
        fs::write(
            path.as_path(),
            r#"Scene(format: 1, name: "level", entities: [(id: "deep", components: {"Name": "Deep"}, instance: (scene: "assets/prefabs/deep0.ron", overrides: {}))], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write scene");
        let error = world.load_scene_file(&path).expect_err("too deep");
        assert!(error.to_string().contains("nested deeper"), "{error}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn child_of_an_instance_member_keeps_its_attachment() {
        let (mut world, dir) = sandboxed_session("member-attach");
        let _ = write_prefab(&dir);
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(
            path.as_path(),
            r#"Scene(format: 1, name: "level", entities: [(id: "npc", components: {"Name": "Npc"}, instance: (scene: "assets/prefabs/guard.ron", overrides: {}))], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write scene");
        world.load_scene_file(&path).expect("loads");
        let member = world.id_entities["npc/guard"];
        let child = world.spawn(Some("Child".into()));
        {
            let store = world.world_mut().store_mut().expect("store");
            let pose = TransformDesc::from_translation(Vec3::new(1.0, 0.0, 0.0));
            store.insert(
                child,
                ornis_core::Transform {
                    translation: pose.translation,
                    rotation: pose.rotation,
                    scale: pose.scale,
                },
            );
            store.insert(child, pose);
            ornis_core::set_parent(store, child, member).expect("child under member");
        }
        ornis_core::hierarchy::propagate_transforms(world.world_mut().store_mut().expect("store"));
        let before = world
            .store()
            .and_then(|store| store.read_lane::<ornis_core::GlobalTransform>())
            .and_then(|lane| lane.get(child).copied())
            .expect("child global");

        world.save_scene_file(&path).expect("save");
        let on_disk =
            Scene::from_ron(&fs::read_to_string(path.as_path()).unwrap()).expect("valid RON");
        let child_desc = on_disk
            .entities
            .iter()
            .find(|entity| entity.name == "Child")
            .expect("child saved");
        assert_eq!(
            child_desc.attach.as_deref(),
            Some("npc/guard"),
            "the precise member link is recorded"
        );
        assert_eq!(
            child_desc.parent.as_deref(),
            Some("npc"),
            "`parent` stays the nearest saved ancestor (the file must load)"
        );

        let mut restored = EditorSession::with_roots(SceneRoots::new(&dir));
        restored
            .load_scene_file(&path)
            .expect("the saved file loads");
        let restored_member = restored.id_entities["npc/guard"];
        let restored_child = restored
            .alive
            .iter()
            .copied()
            .find(|entity| restored.name_of(*entity).as_deref() == Some("Child"))
            .expect("child reloaded");
        let link = restored
            .store()
            .and_then(|store| store.read_lane::<ChildOf>())
            .and_then(|lane| lane.get(restored_child).copied())
            .map(ChildOf::parent);
        assert_eq!(
            link,
            Some(restored_member),
            "the attachment is restored after expansion"
        );
        let after = restored
            .store()
            .and_then(|store| store.read_lane::<ornis_core::GlobalTransform>())
            .and_then(|lane| lane.get(restored_child).copied())
            .expect("restored child global");
        assert!(
            (after.translation - before.translation).length() < 1e-5,
            "the world position survives save -> load: {before:?} vs {after:?}"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn attachment_to_an_unknown_member_is_an_error() {
        let (mut world, dir) = sandboxed_session("attach-dangling");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(
            path.as_path(),
            r#"Scene(format: 1, name: "level", entities: [(id: "child", components: {"Name": "Child"}, attach: "ghost/node")], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write scene");
        let error = world.load_scene_file(&path).expect_err("dangling attach");
        assert!(error.to_string().contains("ghost/node"), "{error}");
        let _ = fs::remove_dir_all(&dir);
    }

    /// Writes `scene` to the sandbox scene path and returns the load error.
    fn load_error_of(world: &mut EditorSession, scene: &str) -> String {
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(path.as_path(), scene).expect("write scene");
        world
            .load_scene_file(&path)
            .expect_err("scene must be rejected")
            .to_string()
    }

    #[test]
    fn instance_expansion_budget_is_enforced() {
        let (mut world, dir) = sandboxed_session("instance-budget");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::create_dir_all(dir.join("assets/prefabs")).expect("prefab dir");
        // 13 levels with two instances each: 2^12 spawned prefabs > budget.
        const LEVELS: usize = 13;
        for level in 0..LEVELS {
            let children = if level + 1 < LEVELS {
                format!(
                    r#", (id: "a", components: {{"Name": "A"}}, instance: (scene: "assets/prefabs/bomb{next}.ron", overrides: {{}})), (id: "b", components: {{"Name": "B"}}, instance: (scene: "assets/prefabs/bomb{next}.ron", overrides: {{}}))"#,
                    next = level + 1
                )
            } else {
                String::new()
            };
            fs::write(
                dir.join(format!("assets/prefabs/bomb{level}.ron")),
                format!(
                    r#"Scene(format: 1, name: "bomb{level}", entities: [(id: "root", components: {{"Name": "Root"}}){children}], lights: [], ambient: (0.1, 0.1, 0.1))"#
                ),
            )
            .expect("write prefab");
        }
        fs::write(
            path.as_path(),
            r#"Scene(format: 1, name: "level", entities: [(id: "bomb", components: {"Name": "Bomb"}, instance: (scene: "assets/prefabs/bomb0.ron", overrides: {}))], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write scene");
        let error = world.load_scene_file(&path).expect_err("budget exceeded");
        assert!(error.to_string().contains("4096"), "{error}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn malformed_overrides_are_rejected() {
        let (mut world, dir) = sandboxed_session("overrides");
        let _ = write_prefab(&dir);
        let error = load_error_of(
            &mut world,
            r#"Scene(format: 1, name: "level", entities: [(id: "npc", components: {"Name": "Npc"}, instance: (scene: "assets/prefabs/guard.ron", overrides: {"ghost.Transform": (translation: (0.0, 0.0, 0.0), rotation: (0.0, 0.0, 0.0, 1.0), scale: (1.0, 1.0, 1.0))}))], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        );
        assert!(error.contains("ghost"), "unknown override node: {error}");
        let error = load_error_of(
            &mut world,
            r#"Scene(format: 1, name: "level", entities: [
                (id: "npc/guard", components: {"Name": "Taken"}),
                (id: "npc", components: {"Name": "Npc"}, instance: (scene: "assets/prefabs/guard.ron", overrides: {})),
            ], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        );
        assert!(
            error.contains("reserved"),
            "the '/' namespace is reserved for members: {error}"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn entity_json_matches_the_protocol_shape() {
        let mut world = EditorSession::new();
        world.spawn(Some("Hero".into()));
        let scene = scene_of(&world);
        let row: editor_protocol::EntitySnapshot =
            serde_json::from_value(scene["entities"][0].clone()).expect("protocol shape");
        assert_eq!(row.label(), "Hero");
        assert!(!row.instance_member, "a spawned entity is not a member");
    }

    #[test]
    fn invalid_prefabs_are_rejected() {
        let (mut world, dir) = sandboxed_session("prefab-errors");
        fs::create_dir_all(dir.join("assets/prefabs")).expect("prefab dir");
        fs::write(
            dir.join("assets/prefabs/tworoots.ron"),
            r#"Scene(format: 1, name: "two", entities: [
                (id: "a", components: {"Name": "A"}),
                (id: "b", components: {"Name": "B"}),
            ], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write prefab");
        fs::write(
            dir.join("assets/prefabs/both.ron"),
            r#"Scene(format: 1, name: "both", entities: [
                (id: "root", components: {"Name": "Root", "Model": {"path": "assets/models/x.gltf"}},
                 instance: (scene: "assets/prefabs/tworoots.ron", overrides: {})),
            ], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write prefab");
        fs::write(
            dir.join("assets/prefabs/lamp.ron"),
            r#"Scene(format: 1, name: "lamp", entities: [(id: "lamp", components: {"Name": "Lamp", "Camera": {"position": [0.0, 2.5, 9.0], "target": [0.0, 0.0, 0.0], "up": [0.0, 1.0, 0.0], "fov": 60.0, "near": 0.1, "far": 100.0}})], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write prefab");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        let instance = |prefab: &str, overrides: &str| {
            format!(
                r#"Scene(format: 1, name: "level", entities: [(id: "npc", components: {{"Name": "Npc"}}, instance: (scene: "assets/prefabs/{prefab}.ron", overrides: {{{overrides}}}))], lights: [], ambient: (0.1, 0.1, 0.1))"#
            )
        };
        fs::write(
            path.as_path(),
            instance(
                "tworoots",
                r#""Transform": (translation: (0.0, 0.0, 0.0), rotation: (0.0, 0.0, 0.0, 1.0), scale: (1.0, 1.0, 1.0))"#,
            ),
        )
        .expect("write scene");
        let error = world.load_scene_file(&path).expect_err("ambiguous root");
        assert!(error.to_string().contains("exactly one root"), "{error}");
        fs::write(path.as_path(), instance("lamp", "")).expect("write scene");
        let error = world.load_scene_file(&path).expect_err("prefab camera");
        assert!(error.to_string().contains("Camera"), "{error}");
        fs::write(path.as_path(), instance("both", "")).expect("write scene");
        let error = world.load_scene_file(&path).expect_err("instance + Model");
        assert!(error.to_string().contains("both an instance"), "{error}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn override_keys_split_at_the_last_dot() {
        let (mut world, dir) = sandboxed_session("override-dot");
        fs::create_dir_all(dir.join("assets/prefabs")).expect("prefab dir");
        fs::write(
            dir.join("assets/prefabs/rig.ron"),
            r#"Scene(format: 1, name: "rig", entities: [(id: "arm.left", components: {"Name": "Arm", "Transform": (translation: (0.0, 0.0, 0.0), rotation: (0.0, 0.0, 0.0, 1.0), scale: (1.0, 1.0, 1.0))})], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write prefab");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(
            path.as_path(),
            r#"Scene(format: 1, name: "level", entities: [(id: "rig", components: {"Name": "Rig"}, instance: (scene: "assets/prefabs/rig.ron", overrides: {"arm.left.Transform": (translation: (5.0, 0.0, 0.0), rotation: (0.0, 0.0, 0.0, 1.0), scale: (1.0, 1.0, 1.0))}))], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write scene");
        world
            .load_scene_file(&path)
            .expect("the last dot separates node from component");
        let arm = world.id_entities["rig/arm.left"];
        let pose: TransformDesc = component_of(&world, arm).expect("arm pose");
        assert_eq!(pose.translation, Vec3::new(5.0, 0.0, 0.0));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn instance_member_mutations_are_rejected() {
        let (mut world, dir) = sandboxed_session("member-mutation");
        let scene = write_prefab(&dir);
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(path.as_path(), scene).expect("write scene");
        world.load_scene_file(&path).expect("loads");
        let member = *world.instance_members.iter().next().expect("member");
        let (ev_tx, ev_rx) = unbounded();
        world.handle_command(
            &set_component(
                member.id(),
                Some(member.generation()),
                "Transform",
                r#"{"translation":[1.0,0.0,0.0],"rotation":[0.0,0.0,0.0,1.0],"scale":[1.0,1.0,1.0]}"#,
            ),
            &ev_tx,
        );
        world.handle_command(
            &custom(
                "destroy_entity",
                &format!(
                    r#"{{"id":{},"generation":{}}}"#,
                    member.id(),
                    member.generation()
                ),
            ),
            &ev_tx,
        );
        // The typed variant must apply the same guard as the custom one.
        world.handle_command(
            &UiCommand::DestroyEntity {
                entity_id: member.id(),
            },
            &ev_tx,
        );
        let errors = error_events(&ev_rx);
        assert_eq!(errors.len(), 3, "every command is refused: {errors:?}");
        assert!(
            world.store().expect("store").is_alive(member),
            "the member is untouched"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    /// A symlink inside the workspace that points outside is rejected before
    /// the file is read (the sandbox re-checks the canonical path).
    #[cfg(unix)]
    #[test]
    fn symlinks_outside_the_sandbox_are_rejected() {
        use std::os::unix::fs::symlink;
        let (mut world, dir) = sandboxed_session("symlink");
        let outside =
            std::env::temp_dir().join(format!("ornis-outside-{}.ron", std::process::id()));
        fs::write(
            &outside,
            r#"Scene(format: 1, name: "outside", entities: [], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write outside");
        fs::create_dir_all(dir.join("assets/prefabs")).expect("prefab dir");
        symlink(&outside, dir.join("assets/prefabs/escape.ron")).expect("symlink");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(
            path.as_path(),
            r#"Scene(format: 1, name: "level", entities: [(id: "npc", components: {"Name": "Npc"}, instance: (scene: "assets/prefabs/escape.ron", overrides: {}))], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write scene");
        let error = world.load_scene_file(&path).expect_err("symlink escape");
        assert!(
            error.to_string().contains("outside sandbox") || error.to_string().contains("escapes"),
            "{error}"
        );
        // The same symlink through a Model reference.
        fs::write(
            path.as_path(),
            r#"Scene(format: 1, name: "level", entities: [(id: "hero", components: {"Name": "Hero", "Model": {"path": "assets/prefabs/escape.ron"}})], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write scene");
        let error = world
            .load_scene_file(&path)
            .expect_err("model symlink escape");
        assert!(
            error.to_string().contains("outside sandbox") || error.to_string().contains("escapes"),
            "{error}"
        );
        let _ = fs::remove_file(&outside);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn play_stop_keeps_instance_members_and_references() {
        let (mut world, dir) = sandboxed_session("instance-play");
        let _ = write_prefab(&dir);
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(
            path.as_path(),
            r#"Scene(format: 1, name: "level", entities: [(id: "npc", components: {"Name": "Npc"}, instance: (scene: "assets/prefabs/guard.ron", overrides: {}))], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write scene");
        world.load_scene_file(&path).expect("loads");
        let members = world.instance_members.len();
        assert_eq!(members, 2);
        world.play();
        world.tick(1.0 / 60.0);
        world.stop();
        assert_eq!(
            world.instance_members.len(),
            members,
            "members survive Play"
        );
        assert!(
            world
                .instance_descs
                .values()
                .any(|desc| desc.scene == "assets/prefabs/guard.ron"),
            "the reference survives Play"
        );
        world.save_scene_file(&path).expect("save after play");
        let on_disk =
            Scene::from_ron(&fs::read_to_string(path.as_path()).unwrap()).expect("valid RON");
        assert_eq!(
            on_disk.entities.len(),
            1,
            "still one instance entity on disk"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn failed_expansion_keeps_models_of_the_live_scene() {
        let (mut world, dir) = sandboxed_session("shared-model");
        let starter = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/starter/ual1_standard.glb");
        fs::copy(&starter, dir.join("assets/hero.glb")).expect("copy model");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(
            path.as_path(),
            r#"Scene(format: 1, name: "ok", entities: [(id: "hero", components: {"Name": "Hero", "Model": {"path": "assets/hero.glb"}})], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write scene");
        world.load_scene_file(&path).expect("first load");
        let handle = world
            .store()
            .and_then(|store| store.read_lane::<crate::ModelInstance>())
            .and_then(|lane| lane.data.first().map(|instance| instance.model))
            .expect("model instance");
        // The second load reuses the same model and then fails: the model
        // belongs to the live scene and must not be unloaded.
        fs::write(
            path.as_path(),
            r#"Scene(format: 1, name: "bad", entities: [
                (id: "hero", components: {"Name": "Hero", "Model": {"path": "assets/hero.glb"}}),
                (id: "missing", components: {"Name": "M", "Model": {"path": "assets/missing.glb"}}),
            ], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write scene");
        assert!(world.load_scene_file(&path).is_err());
        assert!(
            world.world.assets().get(&handle).is_some(),
            "a failed load keeps the models of the live scene"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn failed_expansion_unloads_the_models_it_loaded() {
        let (mut world, dir) = sandboxed_session("orphan-assets");
        let starter = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/starter/ual1_standard.glb");
        fs::copy(&starter, dir.join("assets/hero.glb")).expect("copy model");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        // The first model loads, the second one is missing: the load fails
        // after the first model reached the asset server.
        fs::write(
            path.as_path(),
            r#"Scene(format: 1, name: "models", entities: [
                (id: "a", components: {"Name": "A", "Model": {"path": "assets/hero.glb"}}),
                (id: "b", components: {"Name": "B", "Model": {"path": "assets/missing.glb"}}),
            ], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write scene");
        assert!(world.load_scene_file(&path).is_err());
        assert!(
            world.world.assets().is_empty(),
            "a failed load leaves no loaded model behind"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn bake_flattens_instances_for_the_runtime() {
        let (mut world, dir) = sandboxed_session("bake");
        let scene = write_prefab(&dir);
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(path.as_path(), scene).expect("write scene");
        world.load_scene_file(&path).expect("loads");
        // The live-world projection is the same scene the file bake writes.
        let live = world.baked_scene();
        assert_baked_scene(&live);
        assert_eq!(live.entities.len(), 3, "container + guard + hat");
        let target = world.scene_path("editor/baked.ron").expect("sandboxed");
        let count = world.bake_scene_file(&path, &target, false).expect("bake");
        assert_eq!(count, 3, "container + guard + hat");

        let baked =
            Scene::from_ron(&fs::read_to_string(target.as_path()).unwrap()).expect("valid RON");
        assert_baked_scene(&baked);
        assert!(
            baked
                .entities
                .iter()
                .all(|entity| entity.instance.is_none()),
            "no instance reference survives the bake"
        );
        assert!(
            baked
                .entities
                .iter()
                .all(|entity| !entity.components.contains_key("Model")),
            "no Model reference survives the bake"
        );
        // The runtime loader (which rejects references) accepts the result.
        let mut runtime = GameWorld::new();
        let handle: ornis_assets::Handle<Scene> =
            runtime.assets_mut().load(target.as_path()).expect("loads");
        runtime.spawn_scene(&handle).expect("the baked scene runs");
        let _ = fs::remove_dir_all(&dir);
    }

    /// A baked scene must be loadable as-is: every id unique and legal, and
    /// every reference (`parent`, `attach`) resolving to a written entity.
    fn assert_baked_scene(scene: &Scene) {
        scene
            .validate_hierarchy()
            .expect("baked hierarchy is valid");
        let ids = scene.resolved_ids().expect("baked ids resolve");
        let unique: HashSet<&str> = ids.iter().map(String::as_str).collect();
        assert_eq!(unique.len(), ids.len(), "baked ids are unique");
        for (entity, id) in scene.entities.iter().zip(&ids) {
            if let Some(explicit) = &entity.id {
                assert_eq!(explicit, id, "explicit id is the resolved one");
                assert!(
                    !explicit.contains('/'),
                    "member id was legalized: {explicit}"
                );
            }
            if let Some(parent) = &entity.parent {
                assert!(unique.contains(parent.as_str()), "dangling parent {parent}");
            }
            if let Some(attach) = &entity.attach {
                assert!(unique.contains(attach.as_str()), "dangling attach {attach}");
            }
        }
    }

    #[test]
    fn bake_flattens_models_with_geometry_for_the_runtime() {
        let (mut world, dir) = sandboxed_session("bake-model");
        let starter = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/starter/ual1_standard.glb");
        fs::copy(&starter, dir.join("assets/hero.glb")).expect("copy model");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(
            path.as_path(),
            r#"Scene(format: 1, name: "models", entities: [(id: "hero", components: {"Name": "Hero", "Model": {"path": "assets/hero.glb"}})], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write scene");
        world.load_scene_file(&path).expect("loads the model");
        // The live projection already carries the model geometry: members
        // are ordinary entities in the world, not runtime handles.
        let live = world.baked_scene();
        assert_baked_scene(&live);
        assert!(
            live.entities
                .iter()
                .any(|entity| entity.components.contains_key("Mesh")),
            "the live projection keeps the model primitives"
        );
        let target = world
            .scene_path("editor/baked-model.ron")
            .expect("sandboxed");
        let count = world
            .bake_scene_file(&path, &target, false)
            .expect("bake model");
        assert!(count > 1, "container plus expanded members: {count}");

        let baked =
            Scene::from_ron(&fs::read_to_string(target.as_path()).unwrap()).expect("valid RON");
        assert_baked_scene(&baked);
        assert!(
            baked
                .entities
                .iter()
                .all(|entity| !entity.components.contains_key("Model")),
            "no Model reference survives the bake"
        );
        assert!(
            baked
                .entities
                .iter()
                .any(|entity| entity.components.contains_key("Mesh")),
            "the model primitives keep their serialized geometry"
        );
        // The runtime loader accepts the flattened model and spawns meshes.
        let mut runtime = GameWorld::new();
        let handle: ornis_assets::Handle<Scene> =
            runtime.assets_mut().load(target.as_path()).expect("loads");
        runtime.spawn_scene(&handle).expect("the baked model runs");
        let meshes = runtime
            .engine()
            .world()
            .store()
            .expect("store")
            .read_lane::<MeshDesc>()
            .map(|lane| lane.data.len())
            .unwrap_or(0);
        assert!(meshes > 0, "the runtime spawned mesh entities");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn bake_refuses_the_source_and_an_existing_target() {
        let (mut world, dir) = sandboxed_session("bake-policy");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(
            path.as_path(),
            r#"Scene(format: 1, name: "level", entities: [(id: "a", components: {"Name": "A"})], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write scene");
        world.load_scene_file(&path).expect("loads");
        assert!(
            matches!(
                world.bake_scene_file(&path, &path, true),
                Err(SceneFileError::SameSource { .. })
            ),
            "the source is never a bake target, even with overwrite"
        );
        let target = world.scene_path("editor/baked.ron").expect("sandboxed");
        fs::write(target.as_path(), "sentinel").expect("seed target");
        assert!(
            matches!(
                world.bake_scene_file(&path, &target, false),
                Err(SceneFileError::TargetExists { .. })
            ),
            "an existing target needs overwrite"
        );
        assert_eq!(
            fs::read_to_string(target.as_path()).expect("target kept"),
            "sentinel",
            "a refused bake writes nothing"
        );
        world
            .bake_scene_file(&path, &target, true)
            .expect("overwrite is allowed");
        assert!(
            Scene::from_ron(&fs::read_to_string(target.as_path()).unwrap()).is_ok(),
            "the overwritten target is a scene"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn bake_command_errors_and_reports_the_client_paths() {
        let (mut world, dir) = sandboxed_session("bake-command");
        let (ev_tx, ev_rx) = unbounded();
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(
            path.as_path(),
            r#"Scene(format: 1, name: "level", entities: [(id: "a", components: {"Name": "A"})], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write scene");
        world.load_scene_file(&path).expect("loads");
        // Missing target.
        world.handle_command(
            &custom("bake_scene", r#"{"path":"editor/scene.ron"}"#),
            &ev_tx,
        );
        // Target escaping the sandbox.
        world.handle_command(
            &custom(
                "bake_scene",
                r#"{"path":"editor/scene.ron","target":"../escape.ron"}"#,
            ),
            &ev_tx,
        );
        // Source that cannot be read.
        world.handle_command(
            &custom(
                "bake_scene",
                r#"{"path":"editor/missing.ron","target":"editor/baked.ron"}"#,
            ),
            &ev_tx,
        );
        let errors = error_events(&ev_rx);
        assert_eq!(errors.len(), 3, "{errors:?}");
        assert!(errors[0].contains("'target'"), "{}", errors[0]);
        assert!(errors[1].contains("sandbox"), "{}", errors[1]);
        assert!(errors[2].contains("missing.ron"), "{}", errors[2]);

        // A successful bake reports the paths as the client sent them.
        world.handle_command(
            &custom(
                "bake_scene",
                r#"{"path":"editor/scene.ron","target":"editor/baked.ron"}"#,
            ),
            &ev_tx,
        );
        let events = drain_all(&ev_rx);
        let baked: Value =
            serde_json::from_str(&custom_events(&events, "scene_baked")[0]).expect("payload");
        assert_eq!(baked["path"], "editor/scene.ron");
        assert_eq!(baked["target"], "editor/baked.ron");
        assert_eq!(baked["entity_count"], 1);

        // A malformed overwrite flag is refused before baking.
        world.handle_command(
            &custom(
                "bake_scene",
                r#"{"path":"editor/scene.ron","target":"editor/other.ron","overwrite":"yes"}"#,
            ),
            &ev_tx,
        );
        let errors = error_events(&ev_rx);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("boolean"), "{}", errors[0]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn legalize_member_ids_renames_every_reference() {
        use ornis_assets::{InstanceDesc, ResourceDesc};

        let entity = |id: &str, parent: Option<&str>, attach: Option<&str>| EntityDesc {
            id: Some(id.to_owned()),
            parent: parent.map(str::to_owned),
            attach: attach.map(str::to_owned),
            ..EntityDesc::default()
        };
        let mut container = entity("root", None, None);
        container.instance = Some(InstanceDesc {
            scene: "assets/prefab.ron".into(),
            overrides: BTreeMap::from([
                ("a/b.Transform".to_owned(), Value::Null),
                ("Mesh".to_owned(), Value::Null),
            ]),
        });
        let mut scene = Scene {
            entities: vec![
                entity("a", None, None),
                entity("a-b", None, None),
                entity("a/b", Some("a"), None),
                entity("a/b/c", Some("a/b"), Some("a/b")),
                container,
            ],
            resources: vec![ResourceDesc {
                id: "a-b".into(),
                path: "assets/hero.glb".into(),
            }],
            ..Scene::default()
        };
        legalize_member_ids(&mut scene);
        let ids: Vec<&str> = scene
            .entities
            .iter()
            .map(|entity| entity.id.as_deref().expect("id"))
            .collect();
        assert_eq!(ids, ["a", "a-b", "a-b-2", "a-b-c", "root"]);
        assert_eq!(
            scene.entities[3].parent.as_deref(),
            Some("a-b-2"),
            "parent follows the rename"
        );
        assert_eq!(
            scene.entities[3].attach.as_deref(),
            Some("a-b-2"),
            "attach follows the rename"
        );
        let overrides = &scene.entities[4]
            .instance
            .as_ref()
            .expect("instance")
            .overrides;
        assert!(overrides.contains_key("a-b-2.Transform"));
        assert!(overrides.contains_key("Mesh"));
        assert_eq!(
            scene.resources[0].id, "a-b",
            "resource ids are a separate namespace"
        );
    }

    #[test]
    fn resources_survive_load_save_load() {
        let (mut world, dir) = sandboxed_session("resources");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        let ron = r#"
        Scene(
            format: 1,
            name: "res",
            resources: [(id: "hero", path: "assets/models/hero.gltf")],
            entities: [],
            lights: [],
            ambient: (0.1, 0.1, 0.1),
        )
        "#;
        fs::write(path.as_path(), ron).expect("write");
        world.load_scene_file(&path).expect("load");
        world.save_scene_file(&path).expect("save");
        let on_disk =
            Scene::from_ron(&fs::read_to_string(path.as_path()).unwrap()).expect("valid RON");
        assert_eq!(on_disk.resources.len(), 1, "the resource header is kept");
        assert_eq!(on_disk.resources[0].id, "hero");
        assert_eq!(on_disk.resources[0].path, "assets/models/hero.gltf");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn disk_and_wire_agree_on_component_names() {
        let (mut world, dir) = sandboxed_session("disk-wire");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        let entity = world.spawn(Some("Hero".into()));
        let (id, generation) = (entity.id(), entity.generation());
        let (ev_tx, _ev_rx) = unbounded();
        for (component, value) in [
            ("Collider", r#"{"Sphere": {"radius": 0.5}}"#),
            ("Velocity", "[1.0, 2.0, 3.0]"),
        ] {
            world.handle_command(
                &set_component(id, Some(generation), component, value),
                &ev_tx,
            );
        }
        world.save_scene_file(&path).expect("save");
        let on_disk =
            Scene::from_ron(&fs::read_to_string(path.as_path()).unwrap()).expect("valid RON");
        let wire = scene_of(&world);
        let wire_components = wire["entities"][0]["components"]
            .as_object()
            .expect("wire components")
            .keys()
            .cloned()
            .collect::<std::collections::BTreeSet<_>>();
        let disk_components = on_disk.entities[0]
            .components
            .keys()
            .cloned()
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(
            disk_components, wire_components,
            "the file and /api/scene show one component set"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn child_body_is_built_at_the_world_pose() {
        let mut world = EditorSession::new();
        let parent = world.spawn(Some("Parent".into()));
        let child = world.spawn(Some("Child".into()));
        {
            let store = world.world_mut().store_mut().expect("store");
            store.insert(
                parent,
                TransformDesc::from_arrays([5.0, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0], [1.0, 1.0, 1.0]),
            );
            store.insert(
                child,
                TransformDesc::from_arrays([2.0, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0], [1.0, 1.0, 1.0]),
            );
        }
        ornis_core::set_parent(world.world_mut().store_mut().expect("store"), child, parent)
            .expect("parent");
        let scene = world.to_scene();
        let mut restored = EditorSession::new();
        restored.load_scene(scene);
        let reloaded = restored.id_entities["child"];
        let body: RigidBody = component_of(&restored, reloaded).expect("child body");
        assert_eq!(
            body.position,
            glam::Vec3::new(7.0, 0.0, 0.0),
            "the solver body uses the world pose, not the local transform"
        );
    }

    #[test]
    fn parent_without_scene_id_still_round_trips() {
        let (mut world, dir) = sandboxed_session("helper-parent");
        // Animation roots and joint proxies are created outside `spawn_with`
        // and only join `alive`; the save path must still give them an id.
        let helper = world.store().expect("store").create_entity();
        world.alive.push(helper);
        let child = world.spawn(Some("Child".into()));
        ornis_core::set_parent(world.world_mut().store_mut().expect("store"), child, helper)
            .expect("parent");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        world.save_scene_file(&path).expect("save");
        let on_disk =
            Scene::from_ron(&fs::read_to_string(path.as_path()).unwrap()).expect("valid RON");
        let helper_desc = on_disk
            .entities
            .iter()
            .find(|entity| entity.name.starts_with("Entity "))
            .expect("helper saved");
        let child_desc = on_disk
            .entities
            .iter()
            .find(|entity| entity.name == "Child")
            .expect("child saved");
        assert_eq!(
            child_desc.parent.as_deref(),
            helper_desc.id.as_deref(),
            "a parent without a stored id must not drop its children to the root"
        );
        let mut restored = EditorSession::with_roots(SceneRoots::new(&dir));
        restored.load_scene_file(&path).expect("load");
        let links = restored
            .store()
            .and_then(|s| s.read_lane::<ChildOf>())
            .expect("parent lane");
        assert_eq!(links.entities.len(), 1, "the link survives the round trip");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn resource_paths_are_sandboxed_on_every_load_path() {
        let (ev_tx, ev_rx) = unbounded();
        let (mut world, dir) = sandboxed_session("resource-sandbox");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        let escaping = r#"
        Scene(
            format: 1,
            name: "escape",
            resources: [(id: "x", path: "../outside.gltf")],
            entities: [],
            lights: [],
            ambient: (0.1, 0.1, 0.15),
        )
        "#;
        fs::write(path.as_path(), escaping).expect("write escaping scene");
        let error = world.load_scene_file(&path).expect_err("sandbox");
        assert!(error.to_string().contains("resource 'x'"), "{error}");
        // Hot-reload reads the same file through the same validation.
        assert_eq!(
            reload_watched_scene(&mut world, &path, &ev_tx),
            ReloadDecision::Failed
        );
        let events = drain_all(&ev_rx);
        assert_eq!(
            custom_events(&events, "error").len(),
            1,
            "reload reports it"
        );
        // A path inside the sandbox passes (existence is not required yet).
        fs::write(
            path.as_path(),
            escaping.replace("../outside.gltf", "assets/models/hero.gltf"),
        )
        .expect("write in-sandbox scene");
        world.load_scene_file(&path).expect("inside sandbox");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn unknown_component_file_is_rejected_without_partial_load() {
        let (mut world, dir) = sandboxed_session("unknown-component");
        world.spawn(Some("Keep".into()));
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(
            path.as_path(),
            r#"
            Scene(
                format: 1,
                name: "broken",
                entities: [
                    (id: "a", name: "A", components: { "Name": "A", "Nope": 1 }),
                ],
                lights: [],
                ambient: (0.1, 0.1, 0.15),
            )
            "#,
        )
        .expect("write broken scene");
        let error = world.load_scene_file(&path).expect_err("unknown component");
        assert!(error.to_string().contains("Nope"), "{error}");
        assert_eq!(world.entity_count(), 1);
        assert_eq!(world.name_of(world.alive[0]).as_deref(), Some("Keep"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn despawn_parent_removes_children_and_their_ids() {
        let mut world = EditorSession::new();
        let parent = world.spawn(Some("Parent".into()));
        let child = world.spawn(Some("Child".into()));
        ornis_core::set_parent(world.world_mut().store_mut().expect("store"), child, parent)
            .expect("parent");
        let child_id = world.scene_ids[&child].clone();
        world
            .despawn(parent.id(), parent.generation())
            .expect("parent alive");
        assert_eq!(world.entity_count(), 0, "despawn is recursive");
        assert!(!world.scene_ids.contains_key(&child));
        assert!(!world.id_entities.contains_key(&child_id));
    }

    #[test]
    fn scene_bodies_follow_file_order() {
        let scene = Scene {
            name: "ordered".into(),
            entities: ["a", "b", "c"]
                .iter()
                .map(|name| EntityDesc {
                    name: (*name).into(),
                    ..EntityDesc::default()
                })
                .collect(),
            ..Scene::default()
        };
        let mut world = EditorSession::new();
        world.load_scene(scene);
        let store = world.store().expect("store");
        let body_order: Vec<Entity> = store
            .read_lane::<RigidBody>()
            .expect("bodies")
            .entities
            .clone();
        assert_eq!(
            body_order, world.alive,
            "bodies are inserted in file order, not HashMap order"
        );
    }

    #[test]
    fn save_rejects_two_active_cameras() {
        let (mut world, dir) = sandboxed_session("two-cameras-save");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        let first = world.spawn(Some("Main".into()));
        let second = world.spawn(Some("Alt".into()));
        {
            let store = world.world_mut().store_mut().expect("store");
            store.insert(first, CameraDesc::default());
            store.insert(second, CameraDesc::default());
        }
        // Two inactive cameras save fine (the loader picks the first).
        world.save_scene_file(&path).expect("two inactive cameras");
        {
            let store = world.world_mut().store_mut().expect("store");
            let mut lane = store.write_lane::<CameraDesc>().expect("lane");
            if let Some(camera) = lane.get_mut(first) {
                camera.active = true;
            }
            if let Some(camera) = lane.get_mut(second) {
                camera.active = true;
            }
        }
        let error = world
            .save_scene_file(&path)
            .expect_err("two active cameras");
        assert!(error.to_string().contains("active"), "{error}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn parent_transform_edit_moves_descendant_bodies() {
        let mut world = EditorSession::new();
        let parent = world.spawn_with(
            Some("Parent".into()),
            TransformDesc::IDENTITY,
            default_mesh(),
            default_material(),
        );
        let child = world.spawn_with(
            Some("Child".into()),
            TransformDesc::from_translation(Vec3::new(1.0, 0.0, 0.0)),
            default_mesh(),
            default_material(),
        );
        ornis_core::set_parent(world.world_mut().store_mut().expect("store"), child, parent)
            .expect("parent");
        let before = world
            .store()
            .and_then(|store| store.read_lane::<RigidBody>())
            .and_then(|lane| lane.get(child).cloned())
            .expect("child body")
            .position;
        let (ev_tx, _ev_rx) = unbounded();
        world.handle_command(
            &set_component(
                parent.id(),
                Some(parent.generation()),
                "Transform",
                r#"{"translation":[5.0,0.0,0.0],"rotation":[0.0,0.0,0.0,1.0],"scale":[1.0,1.0,1.0]}"#,
            ),
            &ev_tx,
        );
        let after = world
            .store()
            .and_then(|store| store.read_lane::<RigidBody>())
            .and_then(|lane| lane.get(child).cloned())
            .expect("child body")
            .position;
        assert!(
            (after - (before + Vec3::new(5.0, 0.0, 0.0))).length() < 1e-3,
            "the descendant body follows the edited parent: {before:?} -> {after:?}"
        );
    }

    #[test]
    fn reanchor_without_global_pose_is_reported() {
        let (mut world, dir, _root, chrome, _child) = root_member_child("no-global", "Chrome");
        // Editor chrome does not survive a load, so its child is re-anchored.
        world
            .world_mut()
            .store_mut()
            .expect("store")
            .insert(chrome, EditorOnly);
        // An entity with only a parent link: no Transform/GlobalTransform.
        let bare = world.store().expect("store").create_entity();
        world.alive.push(bare);
        ornis_core::set_parent(world.world_mut().store_mut().expect("store"), bare, chrome)
            .expect("chrome");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        world.save_scene_file(&path).expect("save");
        let warnings = world.take_pending_warnings();
        assert!(
            warnings
                .iter()
                .any(|warning| warning.contains("not re-anchored")),
            "the skipped re-anchor is reported: {warnings:?}"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn despawn_child_updates_parent_and_prunes_ids() {
        let mut world = EditorSession::new();
        let parent = world.spawn(Some("Parent".into()));
        let child = world.spawn(Some("Child".into()));
        ornis_core::set_parent(world.world_mut().store_mut().expect("store"), child, parent)
            .expect("parent");
        let child_id = world.scene_ids[&child].clone();
        world
            .despawn(child.id(), child.generation())
            .expect("child alive");
        let store = world.store().expect("store");
        let children = store
            .read_lane::<ornis_core::hierarchy::Children>()
            .and_then(|lane| lane.get(parent).cloned())
            .expect("parent cache");
        assert!(children.0.is_empty(), "the parent cache drops the child");
        assert!(store.is_alive(parent), "the parent survives");
        assert!(!world.scene_ids.contains_key(&child));
        assert!(!world.id_entities.contains_key(&child_id));
    }

    #[test]
    fn save_failure_never_leaves_partial_files() {
        // The sandboxed target directory does not exist: the lexical resolve
        // still passes (nothing to canonicalize), but the write fails cleanly.
        let dir = std::env::temp_dir().join(format!("ornis-save-fail-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let mut world = EditorSession::with_roots(SceneRoots::new(&dir));
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");

        assert!(world.save_scene_file(&path).is_err());
        assert!(!path.as_path().exists(), "no partial scene file");
        assert!(
            !dir.join("editor/scene.ron.tmp").exists(),
            "no temp file left"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn load_broken_or_missing_file_keeps_world() {
        let (ev_tx, ev_rx) = unbounded();
        let (mut world, dir) = sandboxed_session("load-broken");
        world.handle_command(&custom("create_entity", r#"{"name":"Keep"}"#), &ev_tx);
        while ev_rx.try_recv().is_ok() {}
        let before = scene_value(&world);
        let version = world.version;

        fs::write(dir.join("editor/broken.ron"), "Scene(name: 42)").unwrap();

        world.handle_command(
            &custom("load_scene", r#"{"path":"editor/broken.ron"}"#),
            &ev_tx,
        );
        world.handle_command(
            &custom("load_scene", r#"{"path":"editor/nope.ron"}"#),
            &ev_tx,
        );

        let events = drain_all(&ev_rx);
        assert_eq!(custom_events(&events, "error").len(), 2);
        assert_eq!(custom_events(&events, "scene_loaded").len(), 0);
        assert_eq!(scene_value(&world), before, "world untouched");
        assert_eq!(world.version, version, "version untouched");
        let _ = fs::remove_dir_all(&dir);
    }

    /// Escaping `save_scene`/`load_scene` paths are rejected with `error`
    /// events: `..` traversal, absolute paths outside the sandbox, and the
    /// sibling-prefix trap (`editor-evil/`). The world and the version stay
    /// untouched, and no file is created outside the sandbox.
    #[test]
    fn scene_commands_reject_paths_outside_sandbox() {
        let (ev_tx, ev_rx) = unbounded();
        let (mut world, dir) = sandboxed_session("sandbox-cmds");
        world.handle_command(&custom("create_entity", r#"{"name":"Keep"}"#), &ev_tx);
        while ev_rx.try_recv().is_ok() {}
        let before = scene_value(&world);
        let version = world.version;

        // Legit sandboxed paths resolve: default, `editor/`, `assets/`.
        let defaults =
            command_path(&world.scene_roots, &serde_json::json!({})).expect("default resolves");
        assert!(defaults.as_path().ends_with("editor/scene.ron"));
        for raw in ["editor/scene.ron", "assets/custom.ron"] {
            let resolved = world.scene_path(raw).expect("legit path resolves");
            assert!(resolved.as_path().starts_with(&dir), "{raw}");
        }

        let evil = dir.join("editor-evil/x.ron").to_string_lossy().into_owned();
        for raw in [
            "../../evil.ron",
            "editor/../../evil.ron",
            "/etc/passwd",
            evil.as_str(),
        ] {
            assert!(world.scene_path(raw).is_err(), "{raw} must not resolve");
            world.handle_command(
                &custom("save_scene", &format!(r#"{{"path":"{raw}"}}"#)),
                &ev_tx,
            );
            world.handle_command(
                &custom("load_scene", &format!(r#"{{"path":"{raw}"}}"#)),
                &ev_tx,
            );
        }

        let events = drain_all(&ev_rx);
        assert_eq!(custom_events(&events, "error").len(), 8);
        assert_eq!(custom_events(&events, "scene_saved").len(), 0);
        assert_eq!(custom_events(&events, "scene_loaded").len(), 0);
        assert_eq!(scene_value(&world), before, "world untouched");
        assert_eq!(world.version, version, "version untouched");
        assert!(!dir.join("evil.ron").exists(), "no escape write");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn save_load_commands_emit_events_and_restore_state() {
        let (ev_tx, ev_rx) = unbounded();
        let (mut world, dir) = sandboxed_session("cmds");
        let arg = r#"{"path":"editor/scene.ron"}"#;
        let path = dir.join("editor/scene.ron");

        world.handle_command(&custom("create_entity", r#"{"name":"Hero"}"#), &ev_tx);
        world.handle_command(&custom("save_scene", arg), &ev_tx);

        let events = drain_all(&ev_rx);
        let saved = custom_events(&events, "scene_saved");
        assert_eq!(saved.len(), 1);
        let saved: Value = serde_json::from_str(&saved[0]).unwrap();
        assert!(saved["path"].as_str().unwrap().ends_with("scene.ron"));
        assert_eq!(saved["version"], 1);
        assert!(path.exists());

        // Mutate: create + destroy; then load brings the saved state back.
        world.handle_command(&custom("create_entity", r#"{"name":"Temp"}"#), &ev_tx);
        let hero = world.alive[0];
        world.handle_command(
            &custom(
                "destroy_entity",
                &format!(
                    r#"{{"id":{},"generation":{}}}"#,
                    hero.id(),
                    hero.generation()
                ),
            ),
            &ev_tx,
        );
        assert_eq!(world.entity_count(), 1);
        assert_eq!(world.name_of(world.alive[0]).as_deref(), Some("Temp"));
        while ev_rx.try_recv().is_ok() {}

        world.handle_command(&custom("load_scene", arg), &ev_tx);
        assert_eq!(world.entity_count(), 1);

        let events = drain_all(&ev_rx);
        let loaded = custom_events(&events, "scene_loaded");
        assert_eq!(loaded.len(), 1);
        let loaded: Value = serde_json::from_str(&loaded[0]).unwrap();
        assert_eq!(loaded["entity_count"], 1);
        // Fresh snapshots were published after the load.
        let scenes = custom_events(&events, "scene");
        assert_eq!(scenes.len(), 1);
        let scene: Value = serde_json::from_str(&scenes[0]).unwrap();
        assert_eq!(scene["entities"][0]["components"]["Name"], "Hero");
        let _ = fs::remove_dir_all(&dir);
    }

    // ── E0 editor domain (PLAN §i) ───────────────────────────────────────

    /// Every construction route installs the editor domain (marker lanes +
    /// skeleton system); `load_scene` rebuilds through `new`, so the
    /// install survives world replacement. An empty tick never fails.
    #[test]
    fn editor_domain_installed_on_every_construction_route() {
        for mut world in [EditorSession::new(), EditorSession::default()] {
            let store = world.world().store().expect("world store");
            assert!(store.read_lane::<ornis_editor::EditorOnly>().is_some());
            assert!(store.read_lane::<ornis_editor::Selected>().is_some());
            assert!(store.read_lane::<ornis_editor::Hovered>().is_some());
            assert!(
                world
                    .world
                    .engine()
                    .schedule()
                    .mermaid()
                    .contains("editor_maintain"),
                "skeleton system wired"
            );
            world.tick(1.0 / 60.0);
        }

        let mut world = EditorSession::new();
        world.spawn(Some("Hero".into()));
        let scene = world.to_scene();
        world.load_scene(scene);
        assert_eq!(world.entity_count(), 1);
        assert!(
            world
                .world()
                .store()
                .expect("world store")
                .read_lane::<ornis_editor::EditorOnly>()
                .is_some(),
            "install survives load_scene replacement"
        );
    }

    /// Every gated system name resolves in the editor schedule (E4 review):
    /// `install_editor_mode_gating` swallows `set_run_condition`'s `Err`, so a
    /// renamed system would silently never gate. Only the optional `audio_*`
    /// members may be absent (a host without an audio device skips them).
    #[test]
    fn every_gated_system_name_resolves() {
        use crate::mode_gating::{CHROME_SYSTEMS, SIMULATION_SYSTEMS};
        let world = EditorSession::new();
        let schedule = world.world.engine().schedule();
        for name in SIMULATION_SYSTEMS.iter().chain(CHROME_SYSTEMS.iter()) {
            let resolves = schedule
                .system_index(&ornis_core::SystemName::from(*name))
                .is_some();
            assert!(
                resolves || name.starts_with("audio_"),
                "gated system `{name}` must resolve, or it never gates"
            );
        }
    }

    /// Editor chrome is gated off in Play (E4 review): `gizmo_maintain` lays
    /// handles around the selection in Edit, but a Play tick must not
    /// re-layout them when the selection moves — the chrome run condition is
    /// false in Play.
    #[test]
    fn chrome_does_not_run_in_play() {
        let (mut world, ev_tx, _ev_rx) = world_and_events();
        world.handle_command(&UiCommand::CreateEntity, &ev_tx);
        world.handle_command(&select(Some(0), Some(0)), &ev_tx);

        // The first gizmo handle's laid-out translation tracks the selection.
        let handle_pose = |world: &EditorSession| -> Vec3 {
            let store = world.store().expect("store");
            let handle = store.read_lane::<GizmoHandle>().expect("handles").entities[0];
            read_component::<TransformDesc>(store, handle)
                .expect("handle transform")
                .translation
        };
        let move_hero = |world: &mut EditorSession, x: f32| {
            let mut transform = default_transform();
            transform.translation = Vec3::new(x, 0.0, 0.0);
            world.handle_command(
                &set_component(
                    0,
                    Some(0),
                    "Transform",
                    &serde_json::to_string(&transform).unwrap(),
                ),
                &ev_tx,
            );
        };

        // Edit: chrome runs — moving the selection re-lays the handles.
        world.tick(1.0 / 60.0);
        let at_origin = handle_pose(&world);
        move_hero(&mut world, 5.0);
        world.tick(1.0 / 60.0);
        let followed = handle_pose(&world);
        assert!(
            (followed - at_origin).length() > 1.0,
            "Edit chrome must follow the selection"
        );

        // Play: chrome is gated off — the same move must NOT re-layout them.
        world.play();
        move_hero(&mut world, 10.0);
        world.tick(1.0 / 60.0);
        assert_eq!(
            handle_pose(&world),
            followed,
            "Play must not run gizmo chrome"
        );
    }

    /// Editor chrome replicates through the snapshot (with marks) but never
    /// persists: save/load round-trips contain only scene entities, while
    /// `scene_json` labels both. Handles stay stable throughout.
    #[test]
    fn editor_entities_excluded_from_save_but_visible_in_snapshot() {
        let (mut world, dir) = sandboxed_session("editor-filter");
        let hero = world.spawn(Some("Hero".into()));
        let gizmo = world
            .world_mut()
            .store_mut()
            .expect("store")
            .create_entity();
        {
            let store = world.world_mut().store_mut().expect("store");
            store.insert(gizmo, Name("Gizmo".into()));
            store.insert(gizmo, default_transform());
            store.insert(gizmo, default_mesh());
            store.insert(gizmo, default_material());
            store.insert(gizmo, ornis_editor::EditorOnly);
            store.insert(gizmo, ornis_editor::Selected);
        }
        world.alive.push(gizmo);
        assert_eq!(world.entity_count(), 2);

        // Snapshot: both entities, editor labels always present.
        let scene: Value = serde_json::from_str(&world.scene_json()).unwrap();
        assert_eq!(scene["entity_count"], 2);
        let entities = scene["entities"].as_array().unwrap();
        assert_eq!(entities.len(), 2);
        let by_id = |id: u32| {
            entities
                .iter()
                .find(|e| e["id"] == id)
                .expect("entity in snapshot")
        };
        assert_eq!(
            by_id(hero.id())["editor"],
            serde_json::json!({
                "editor_only": false, "selected": false, "hovered": false,
            })
        );
        assert_eq!(
            by_id(gizmo.id())["editor"],
            serde_json::json!({
                "editor_only": true, "selected": true, "hovered": false,
            })
        );
        assert_eq!(by_id(gizmo.id())["components"]["Name"], "Gizmo");

        // Save path: chrome filtered out.
        assert_eq!(world.to_scene().entities.len(), 1);
        assert_eq!(world.to_scene().entities[0].name, "Hero");
        let path = world.scene_path("editor/filter.ron").expect("sandboxed");
        world.save_scene_file(&path).expect("save");
        let on_disk =
            Scene::from_ron(&fs::read_to_string(path.as_path()).unwrap()).expect("valid RON");
        assert_eq!(on_disk.entities.len(), 1);
        assert_eq!(on_disk.entities[0].name, "Hero");

        // Load path: only scene entities come back; handles restart at zero.
        let mut restored = EditorSession::with_roots(SceneRoots::new(&dir));
        assert_eq!(restored.load_scene_file(&path).expect("load"), 1);
        assert_eq!(restored.entity_count(), 1);
        assert_eq!(restored.name_of(restored.alive[0]).as_deref(), Some("Hero"));
        // The live world (and its handles) is untouched by save/load.
        assert_eq!(world.entity_count(), 2);
        assert_eq!(world.name_of(hero).as_deref(), Some("Hero"));
        assert_eq!(world.name_of(gizmo).as_deref(), Some("Gizmo"));
        let _ = fs::remove_dir_all(&dir);
    }

    /// `EditorOnly` bodies never reach the solver — neither at bind time
    /// nor when marked after binding (the binding is evicted on next sync,
    /// the pose freezes instead of simulating once more).
    #[test]
    fn editor_only_bodies_never_reach_solver() {
        let mut world = EditorSession::new();
        let plain = world.spawn(None);
        world
            .world_mut()
            .store_mut()
            .expect("store")
            .insert(plain, RigidBody::new_sphere(Vec3::ZERO, 1.0, 1.0));
        let gizmo = world
            .world_mut()
            .store_mut()
            .expect("store")
            .create_entity();
        {
            let store = world.world_mut().store_mut().expect("store");
            store.insert(gizmo, Name("Gizmo".into()));
            store.insert(gizmo, default_transform());
            store.insert(gizmo, ornis_editor::EditorOnly);
            store.insert(gizmo, RigidBody::new_sphere(Vec3::ZERO, 1.0, 1.0));
        }
        world.alive.push(gizmo);
        world.play();

        world.tick(1.0 / 60.0);
        let lane = |world: &EditorSession| {
            world
                .store()
                .and_then(|store| read_component::<TransformDesc>(store, plain))
                .expect("plain transform")
        };
        assert!(
            lane(&world).translation[1] < 0.0,
            "scene body falls under gravity"
        );
        let gizmo_pose: TransformDesc = world
            .store()
            .and_then(|store| read_component(store, gizmo))
            .expect("gizmo transform");
        assert_eq!(
            gizmo_pose.translation.to_array(),
            [0.0, 0.0, 0.0],
            "chrome body never bound, pose untouched"
        );

        // Late marking evicts the live binding: the pose freezes.
        world
            .world_mut()
            .store_mut()
            .expect("store")
            .insert(plain, ornis_editor::EditorOnly);
        let frozen = lane(&world).translation[1];
        world.tick(1.0 / 60.0);
        assert_eq!(
            lane(&world).translation[1],
            frozen,
            "evicted body no longer simulates"
        );
    }

    // ── E4 play/edit modes (PLAN §i) ─────────────────────────────────────

    /// Y of an entity's [`TransformDesc`] — the pose the editor snapshots.
    fn pose_y(world: &EditorSession, entity: Entity) -> f32 {
        world
            .store()
            .and_then(|store| read_component::<TransformDesc>(store, entity))
            .expect("transform")
            .translation[1]
    }

    /// The published frame and simulation clocks.
    fn clocks(world: &EditorSession) -> (Time, FixedTime) {
        let resources = world.world().resources();
        (
            *resources.get::<Time>().expect("frame clock"),
            *resources.get::<FixedTime>().expect("simulation clock"),
        )
    }

    /// Edit freezes simulation; Play runs it. A dynamic body holds its pose
    /// across Edit ticks and falls once Play starts.
    #[test]
    fn edit_freezes_simulation_play_runs_it() {
        let mut world = EditorSession::new();
        let entity = world.spawn(None);
        world
            .world_mut()
            .store_mut()
            .expect("store")
            .insert(entity, RigidBody::new_sphere(Vec3::ZERO, 1.0, 1.0));

        assert_eq!(world.mode(), EditorMode::Edit);
        for _ in 0..10 {
            world.tick(1.0 / 60.0);
        }
        assert_eq!(pose_y(&world, entity), 0.0, "Edit must not simulate");

        world.play();
        assert_eq!(world.mode(), EditorMode::Play);
        for _ in 0..10 {
            world.tick(1.0 / 60.0);
        }
        assert!(pose_y(&world, entity) < 0.0, "Play must simulate gravity");
    }

    /// Paused freezes the simulation mid-Play; resuming continues it.
    #[test]
    fn pause_freezes_and_resume_continues() {
        let mut world = EditorSession::new();
        let entity = world.spawn(None);
        world
            .world_mut()
            .store_mut()
            .expect("store")
            .insert(entity, RigidBody::new_sphere(Vec3::ZERO, 1.0, 1.0));

        world.play();
        for _ in 0..5 {
            world.tick(1.0 / 60.0);
        }
        let falling = pose_y(&world, entity);
        assert!(falling < 0.0);

        world.pause();
        assert_eq!(world.mode(), EditorMode::Paused);
        for _ in 0..5 {
            world.tick(1.0 / 60.0);
        }
        assert_eq!(pose_y(&world, entity), falling, "Paused freezes the pose");

        world.play();
        assert_eq!(world.mode(), EditorMode::Play);
        for _ in 0..5 {
            world.tick(1.0 / 60.0);
        }
        assert!(
            pose_y(&world, entity) < falling,
            "resume continues the fall"
        );
    }

    /// Stop restores the in-memory scene captured at Play start: simulation
    /// motion and edits made during Play never leak back into Edit.
    #[test]
    fn stop_restores_scene_captured_at_play() {
        let mut world = EditorSession::new();
        let entity = world.spawn(Some("Hero".into()));
        world
            .world_mut()
            .store_mut()
            .expect("store")
            .insert(entity, RigidBody::new_sphere(Vec3::ZERO, 1.0, 1.0));
        let original = world.to_scene().to_ron().expect("serialize original");

        world.play();
        for _ in 0..30 {
            world.tick(1.0 / 60.0);
        }
        world.spawn(Some("Temporary".into()));
        assert_ne!(
            world.to_scene().to_ron().expect("serialize during play"),
            original,
            "Play must diverge from the captured scene"
        );

        world.stop();
        assert_eq!(world.mode(), EditorMode::Edit);
        assert_eq!(
            world.to_scene().to_ron().expect("serialize restored"),
            original,
            "Stop restores the pre-Play scene exactly"
        );
    }

    /// Stop restores the components authored in Edit through `set_component`
    /// (Collider/Velocity/Position), not just the lossy `Scene` fields, and
    /// does not renumber entities: the full `SmartStore` snapshot swaps back
    /// in place, so a Play-era stray entity and overwritten intent vanish
    /// while the Edit overrides and the original handle survive (E4 review).
    #[test]
    fn stop_restores_components_set_in_edit() {
        let (mut world, ev_tx, ev_rx) = world_and_events();
        let hero = world.spawn(Some("Hero".into()));
        let (id, generation) = (hero.id(), hero.generation());
        world.handle_command(
            &set_component(id, Some(generation), "Velocity", "[3,0,4]"),
            &ev_tx,
        );
        world.handle_command(
            &set_component(id, Some(generation), "Position", "[1,2,3]"),
            &ev_tx,
        );
        world.handle_command(
            &set_component(
                id,
                Some(generation),
                "Collider",
                r#"{"Sphere":{"radius":0.75}}"#,
            ),
            &ev_tx,
        );
        drain_all(&ev_rx);

        let alive_before = world.alive.clone();
        let (velocity_before, position_before, collider_before) = {
            let store = world.store().expect("store");
            (
                read_component::<Velocity>(store, hero).expect("Velocity set"),
                read_component::<Position>(store, hero).expect("Position set"),
                read_component::<ColliderDesc>(store, hero).expect("Collider set"),
            )
        };

        world.play();
        // A dynamic body falls, a stray entity perturbs numbering, and
        // gameplay overwrites the Edit intent during Play.
        world
            .world_mut()
            .store_mut()
            .expect("store")
            .insert(hero, RigidBody::new_sphere(Vec3::ZERO, 1.0, 1.0));
        for _ in 0..30 {
            world.tick(1.0 / 60.0);
        }
        world.spawn(Some("Temporary".into()));
        {
            let store = world.world_mut().store_mut().expect("store");
            store.insert(hero, Velocity(Vec3::new(9.0, 9.0, 9.0)));
            store.insert(hero, Position(Vec3::new(9.0, 9.0, 9.0)));
        }
        drain_all(&ev_rx);

        world.stop();
        assert_eq!(world.mode(), EditorMode::Edit);
        assert_eq!(world.alive, alive_before, "Stop must not renumber entities");
        assert_eq!(world.entity_count(), 1, "the Play-era entity is gone");
        let store = world.store().expect("store");
        assert_eq!(
            read_component::<Velocity>(store, hero).expect("Velocity restored"),
            velocity_before,
            "the Edit Velocity override survives Stop"
        );
        assert_eq!(
            read_component::<Position>(store, hero).expect("Position restored"),
            position_before,
            "the Edit Position override survives Stop"
        );
        assert_eq!(
            read_component::<ColliderDesc>(store, hero).expect("Collider restored"),
            collider_before,
            "the Edit Collider override survives Stop"
        );
    }

    /// Stop must not re-issue an entity handle Play already handed out (E4
    /// review): the restored allocator predates the live one, so a recycled
    /// id — or an id first created during Play — would otherwise come back
    /// with the same generation and alias a stale browser handle.
    #[test]
    fn stop_never_reissues_a_play_era_entity_handle() {
        let mut world = EditorSession::new();
        let hero = world.spawn(Some("Hero".into()));
        let doomed = world.spawn(Some("Doomed".into()));
        world
            .despawn(doomed.id(), doomed.generation())
            .expect("despawned before Play");

        world.play();
        // Play recycles the freed id twice and creates an entity the
        // snapshot never saw, then frees it again.
        let mut issued = vec![hero, doomed];
        let recycled = world.spawn(Some("Recycled".into()));
        issued.push(recycled);
        world
            .despawn(recycled.id(), recycled.generation())
            .expect("despawned during Play");
        issued.push(world.spawn(Some("RecycledAgain".into())));
        let created = world.spawn(Some("Created".into()));
        issued.push(created);
        world
            .despawn(created.id(), created.generation())
            .expect("despawned during Play");

        world.stop();
        assert!(
            world.store().expect("store").is_alive(hero),
            "Stop keeps the restored handles alive"
        );
        for _ in 0..4 {
            let next = world.spawn(None);
            assert!(
                !issued.contains(&next),
                "{next:?} already named a different entity during Play"
            );
            issued.push(next);
        }
    }

    /// Stop rewinds both clocks to their Play-start readings (E4 review):
    /// gameplay must not see the time Play burned, so the next Play starts
    /// on the same frame and tick as the first one.
    #[test]
    fn stop_rewinds_the_clocks_to_the_play_start() {
        let mut world = EditorSession::new();
        world.spawn(Some("Hero".into()));
        for _ in 0..5 {
            world.tick(1.0 / 60.0);
        }
        let (time_before, fixed_before) = clocks(&world);
        assert!(time_before.frame() > 0, "Edit frames advance the clock");

        world.play();
        for _ in 0..30 {
            world.tick(1.0 / 60.0);
        }
        let (time_during, fixed_during) = clocks(&world);
        assert!(time_during.frame() > time_before.frame());
        assert!(
            fixed_during.tick() > fixed_before.tick(),
            "Play must advance the simulation clock"
        );

        world.stop();
        assert_eq!(clocks(&world), (time_before, fixed_before));
    }

    /// Play pressed before the first frame captures the untouched clocks, so
    /// Stop returns them to zero rather than to the end of Play.
    #[test]
    fn stop_after_a_play_before_the_first_frame_rewinds_to_zero() {
        let mut world = EditorSession::new();
        world.spawn(None);
        let before = clocks(&world);
        assert_eq!(before.0.frame(), 0);
        assert_eq!(before.1.tick(), 0);

        world.play();
        for _ in 0..3 {
            world.tick(1.0 / 60.0);
        }
        assert!(clocks(&world).1.tick() > 0);

        world.stop();
        assert_eq!(clocks(&world), before);
    }

    /// A transform edit committed in Paused survives the resume (E4 review):
    /// `sync_in` is solver-authoritative for a dynamic body, so the edit must
    /// teleport the bound body — writing only the lane let the solver snap
    /// the pose back to where it had fallen.
    #[test]
    fn a_transform_edit_in_paused_survives_the_resume() {
        let (mut world, ev_tx, ev_rx) = world_and_events();
        let hero = world.spawn(Some("Hero".into()));
        world
            .world_mut()
            .store_mut()
            .expect("store")
            .insert(hero, RigidBody::new_sphere(Vec3::ZERO, 1.0, 1.0));

        world.play();
        for _ in 0..10 {
            world.tick(1.0 / 60.0);
        }
        world.pause();
        let fallen = pose_y(&world, hero);
        assert!(fallen < 0.0, "Play must have simulated gravity");

        world.handle_command(
            &set_component(
                hero.id(),
                Some(hero.generation()),
                "Transform",
                r#"{"translation":[5,3,-2],"rotation":[0,0,0,1],"scale":[1,1,1]}"#,
            ),
            &ev_tx,
        );
        drain_all(&ev_rx);
        assert_eq!(pose_y(&world, hero), 3.0, "the edit reaches the lane");

        world.play();
        world.tick(1.0 / 60.0);
        let resumed = world
            .store()
            .and_then(|store| read_component::<TransformDesc>(store, hero))
            .expect("transform")
            .translation;
        assert!(
            (resumed - Vec3::new(5.0, 3.0, -2.0)).length() < 0.05,
            "resume must continue from the edited pose ({resumed:?}), not the fallen one ({fallen})"
        );
    }

    /// Ten ticks of free fall from rest, as a positive distance.
    fn fall_from_rest() -> f32 {
        let (mut world, _ev_tx, _ev_rx) = world_and_events();
        let body = world.spawn(Some("Rest".into()));
        world
            .world_mut()
            .store_mut()
            .expect("store")
            .insert(body, RigidBody::new_sphere(Vec3::ZERO, 1.0, 1.0));
        world.play();
        for _ in 0..10 {
            world.tick(1.0 / 60.0);
        }
        -pose_y(&world, body)
    }

    /// A dynamic body falls ten ticks, gets an explicit Transform edit to
    /// `[5, 3, -2]` while the session is in `mode`, then falls ten more ticks.
    /// Returns that second fall next to the control world's fall from rest:
    /// comparing displacements rather than absolute heights keeps the check
    /// independent of the integrator's formula and of `GlobalTransform` not
    /// being refreshed in Paused.
    fn fall_after_a_transform_edit(mode: EditorMode) -> (f32, f32) {
        let (mut world, ev_tx, ev_rx) = world_and_events();
        let hero = world.spawn(Some("Hero".into()));
        world
            .world_mut()
            .store_mut()
            .expect("store")
            .insert(hero, RigidBody::new_sphere(Vec3::ZERO, 1.0, 1.0));

        world.play();
        for _ in 0..10 {
            world.tick(1.0 / 60.0);
        }
        if mode == EditorMode::Paused {
            world.pause();
        }
        assert_eq!(world.mode(), mode, "the edit lands in {mode:?}");
        assert!(
            pose_y(&world, hero) < 0.0,
            "Play must have simulated gravity"
        );

        world.handle_command(
            &set_component(
                hero.id(),
                Some(hero.generation()),
                "Transform",
                r#"{"translation":[5,3,-2],"rotation":[0,0,0,1],"scale":[1,1,1]}"#,
            ),
            &ev_tx,
        );
        drain_all(&ev_rx);
        assert_eq!(pose_y(&world, hero), 3.0, "the edit reaches the lane");
        let body = read_component::<RigidBody>(world.store().expect("store"), hero)
            .expect("body survives the edit");
        assert_eq!(
            body.velocity,
            Vec3::ZERO,
            "the edit zeroes the lane velocity"
        );
        assert_eq!(body.angular_velocity, Vec3::ZERO);

        // Idempotent in Play, resumes from Paused.
        world.play();
        for _ in 0..10 {
            world.tick(1.0 / 60.0);
        }
        (3.0 - pose_y(&world, hero), fall_from_rest())
    }

    /// The edit zeroes the body's velocity, not just its pose (E4 review,
    /// Grok Bot 2): a body dragged in Paused must resume from rest. Ten ticks
    /// make the retained speed visible — the one-tick 0.05 tolerance above
    /// passed the ~1.6 m/s the body had accumulated before the pause.
    #[test]
    fn a_transform_edit_in_paused_zeroes_the_body_velocity() {
        let (edited_fall, rest_fall) = fall_after_a_transform_edit(EditorMode::Paused);
        assert!(rest_fall > 0.0, "the control must have fallen");
        assert!(
            (edited_fall - rest_fall).abs() < 1e-4,
            "the edited body must fall from rest ({rest_fall}), it fell {edited_fall}"
        );
    }

    /// The same contract holds in Play (E4 review, Editor 1): the reset is
    /// not Paused-only. An explicit Transform write is a teleport from rest
    /// in every mode, so a body edited mid-simulation does not carry the
    /// speed it had before the edit off the pose the user typed.
    #[test]
    fn a_transform_edit_in_play_zeroes_the_body_velocity() {
        let (edited_fall, rest_fall) = fall_after_a_transform_edit(EditorMode::Play);
        assert!(rest_fall > 0.0, "the control must have fallen");
        assert!(
            (edited_fall - rest_fall).abs() < 1e-4,
            "the edited body must fall from rest ({rest_fall}), it fell {edited_fall}"
        );
    }

    /// Stop restores the body config and resets the solver, so a second
    /// Play falls exactly like the first (the lossy `Scene` round-trip used
    /// to replace the dynamic body with a zero-mass default and resume the
    /// fallen pose).
    #[test]
    fn stop_then_play_resimulates_identically() {
        let mut world = EditorSession::new();
        let entity = world.spawn(Some("Hero".into()));
        world
            .world_mut()
            .store_mut()
            .expect("store")
            .insert(entity, RigidBody::new_sphere(Vec3::ZERO, 1.0, 1.0));

        world.play();
        for _ in 0..10 {
            world.tick(1.0 / 60.0);
        }
        let first_fall = pose_y(&world, entity);
        assert!(first_fall < 0.0, "first Play must simulate gravity");

        world.stop();
        assert_eq!(world.mode(), EditorMode::Edit);
        assert_eq!(pose_y(&world, entity), 0.0, "Stop restores the rest pose");
        assert_eq!(world.entity_count(), 1, "no extra entities after Stop");
        let mass = world
            .store()
            .and_then(|store| read_component::<RigidBody>(store, entity))
            .expect("body preserved")
            .mass;
        assert_eq!(mass, 1.0, "Stop keeps the dynamic mass, not a default body");

        world.play();
        for _ in 0..10 {
            world.tick(1.0 / 60.0);
        }
        let second_fall = pose_y(&world, entity);
        assert!(second_fall < 0.0, "second Play must fall again");
        assert!(
            (second_fall - first_fall).abs() < 1e-3,
            "second Play ({second_fall}) must match the first ({first_fall})"
        );
    }

    /// Stop preserves glTF animation wiring in place: the starter pack keeps
    /// its entity count, handles, animator catalog and skeletal cursors, and
    /// gains no stray meshes (the `Scene` round-trip used to turn skeleton
    /// roots and clip playlists into default spheres and drop the wiring).
    #[test]
    fn stop_preserves_gltf_wiring() {
        let mut session = EditorSession::new();
        let path = session
            .scene_path("assets/starter/ual1_standard.glb")
            .unwrap();
        session.load_scene_file(&path).unwrap();

        let hero = session.alive[0];
        let alive_before = session.alive.clone();
        let count_before = session.entity_count();
        {
            let store = session.store_mut().expect("store");
            try_animator(store, hero)
                .expect("animator on the first mesh")
                .play("Walk_Loop")
                .expect("Walk_Loop");
        }
        let (players_before, animators_before, meshes_before) = {
            let store = session.store().expect("store");
            (
                store.read_lane::<SkelPlayer>().unwrap().entities.clone(),
                store.read_lane::<Animator>().unwrap().entities.clone(),
                store.read_lane::<MeshDesc>().unwrap().entities.clone(),
            )
        };

        session.play();
        for _ in 0..30 {
            session.tick_secs(Seconds::new(1.0 / 60.0));
        }
        session.stop();

        assert_eq!(session.mode(), EditorMode::Edit);
        assert_eq!(
            session.entity_count(),
            count_before,
            "entity count survives"
        );
        assert_eq!(session.alive, alive_before, "entity handles survive");
        {
            let store = session.store().expect("store");
            assert_eq!(
                store.read_lane::<Animator>().unwrap().entities,
                animators_before,
                "animator catalog survives"
            );
            assert_eq!(
                store.read_lane::<SkelPlayer>().unwrap().entities,
                players_before,
                "skeletal cursors survive"
            );
            assert_eq!(
                store.read_lane::<MeshDesc>().unwrap().entities,
                meshes_before,
                "no stray meshes on roots/playlists"
            );
        }
        try_animator(session.store_mut().expect("store"), hero)
            .expect("animator still wired")
            .play("Walk_Loop")
            .expect("Walk_Loop still plays after Stop");
    }

    /// Ctrl+S in Play/Paused persists the authoritative scene captured at
    /// Play start, not the simulated state (E4 review): a body that fell
    /// during Play is saved at its rest pose, in both Play and Paused.
    #[test]
    fn save_in_play_persists_the_pre_play_snapshot() {
        let (mut world, dir) = sandboxed_session("save-play");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        let entity = world.spawn(Some("Hero".into()));
        world
            .world_mut()
            .store_mut()
            .expect("store")
            .insert(entity, RigidBody::new_sphere(Vec3::ZERO, 1.0, 1.0));
        let original = world.to_scene();

        world.play();
        for _ in 0..30 {
            world.tick(1.0 / 60.0);
        }
        assert!(pose_y(&world, entity) < 0.0, "Play must simulate gravity");
        assert_ne!(
            world.to_scene().entities[0].transform,
            original.entities[0].transform,
            "the live world diverged during Play"
        );

        // Saving in Play writes the pre-Play scene, not the fallen one.
        world.save_scene_file(&path).expect("save in Play");
        let on_disk =
            Scene::from_ron(&fs::read_to_string(path.as_path()).unwrap()).expect("valid RON");
        assert_eq!(on_disk.entities.len(), 1);
        assert_eq!(
            on_disk.entities[0].transform, original.entities[0].transform,
            "Play save must persist the snapshot, not the live world"
        );
        assert!(
            on_disk.entities[0].transform.translation[1].abs() < 1e-6,
            "saved at the rest pose, not fallen"
        );

        // Paused saves the same authoritative snapshot.
        world.pause();
        assert_eq!(world.mode(), EditorMode::Paused);
        world.save_scene_file(&path).expect("save in Paused");
        let paused =
            Scene::from_ron(&fs::read_to_string(path.as_path()).unwrap()).expect("valid RON");
        assert_eq!(
            paused.entities[0].transform, original.entities[0].transform,
            "Paused save must persist the snapshot too"
        );

        let _ = fs::remove_dir_all(&dir);
    }

    /// Mode transitions are guarded: pause/stop only act outside Edit, play
    /// is idempotent, and the Edit→Play edge captures exactly one snapshot.
    #[test]
    fn mode_transitions_are_guarded() {
        let mut world = EditorSession::new();
        assert_eq!(world.mode(), EditorMode::Edit);
        world.pause();
        assert_eq!(world.mode(), EditorMode::Edit, "pause is a no-op in Edit");
        world.stop();
        assert_eq!(world.mode(), EditorMode::Edit, "stop is a no-op in Edit");
        assert_eq!(world.version, 0, "no-op transitions must not bump");
        world.play();
        assert_eq!(world.mode(), EditorMode::Play);
        let play_version = world.version;
        world.play();
        assert_eq!(world.mode(), EditorMode::Play, "play is idempotent");
        assert_eq!(world.version, play_version, "play in Play must not bump");
        world.pause();
        assert_eq!(world.mode(), EditorMode::Paused);
        let pause_version = world.version;
        world.pause();
        assert_eq!(world.mode(), EditorMode::Paused, "pause is idempotent");
        assert_eq!(
            world.version, pause_version,
            "pause in Paused must not bump"
        );
        world.stop();
        assert_eq!(world.mode(), EditorMode::Edit);
    }

    /// The transport `play`/`pause`/`stop` commands drive the session and
    /// emit a `mode_changed` event the UI can react to without polling.
    #[test]
    fn transport_mode_commands_drive_the_session() {
        let (mut world, ev_tx, ev_rx) = world_and_events();
        world.spawn(Some("Hero".into()));
        drain_all(&ev_rx);

        world.handle_command(&custom("play", ""), &ev_tx);
        assert_eq!(world.mode(), EditorMode::Play);
        let events = drain_all(&ev_rx);
        assert!(
            custom_events(&events, "mode_changed")
                .iter()
                .any(|payload| payload.contains("\"play\"")),
            "play must announce the new mode"
        );

        world.handle_command(&custom("pause", ""), &ev_tx);
        assert_eq!(world.mode(), EditorMode::Paused);
        drain_all(&ev_rx);

        world.handle_command(&custom("stop", ""), &ev_tx);
        assert_eq!(world.mode(), EditorMode::Edit);
        let events = drain_all(&ev_rx);
        assert!(
            custom_events(&events, "mode_changed")
                .iter()
                .any(|payload| payload.contains("\"edit\"")),
            "stop must announce the return to Edit"
        );
    }

    /// A `load_scene` command during Play rebuilds the world in Edit and
    /// announces the reset (E4 review): the UI learns Play ended from the
    /// `mode_changed` event rather than by polling, and the play snapshot
    /// is dropped (there is nothing to Stop back to).
    #[test]
    fn load_command_in_play_announces_mode_reset() {
        let (mut world, dir) = sandboxed_session("load-play");
        let (ev_tx, ev_rx) = unbounded();
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        world.spawn(Some("Hero".into()));
        fs::write(
            path.as_path(),
            world.to_scene().to_ron().expect("serialize scene"),
        )
        .expect("write scene");
        world.play();
        assert_eq!(world.mode(), EditorMode::Play);
        drain_all(&ev_rx);

        world.handle_command(&custom("load_scene", ""), &ev_tx);
        assert_eq!(world.mode(), EditorMode::Edit, "load returns to Edit");
        assert!(
            world.play_snapshot.is_none(),
            "load drops the play snapshot"
        );
        let events = drain_all(&ev_rx);
        assert!(
            custom_events(&events, "mode_changed")
                .iter()
                .any(|payload| payload.contains("\"edit\"")),
            "load in Play must announce the return to Edit"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    /// File-watcher hot-reload during Play likewise rebuilds in Edit and
    /// announces the reset (E4 review): `reload_watched_scene` emits
    /// `mode_changed` so the UI does not stay stuck showing Play.
    #[test]
    fn hot_reload_in_play_announces_mode_reset() {
        let (mut world, dir) = sandboxed_session("reload-play");
        let (ev_tx, ev_rx) = unbounded();
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        world.spawn(Some("Hero".into()));
        fs::write(
            path.as_path(),
            world.to_scene().to_ron().expect("serialize scene"),
        )
        .expect("write scene");
        world.play();
        assert_eq!(world.mode(), EditorMode::Play);
        drain_all(&ev_rx);

        let decision = reload_watched_scene(&mut world, &path, &ev_tx);
        assert_eq!(decision, ReloadDecision::Reloaded);
        assert_eq!(world.mode(), EditorMode::Edit, "hot-reload returns to Edit");
        assert!(
            world.play_snapshot.is_none(),
            "hot-reload drops the snapshot"
        );
        let events = drain_all(&ev_rx);
        assert!(
            custom_events(&events, "mode_changed")
                .iter()
                .any(|payload| payload.contains("\"edit\"")),
            "hot-reload in Play must announce the return to Edit"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    /// An asset reload drained inside the tick during Play rebuilds the
    /// world in Edit and the loop announces the reset (E4 review):
    /// `drain_assets` itself only rebuilds, so `publish_after_tick` compares
    /// the mode against the pre-tick value and emits `mode_changed`.
    #[test]
    fn drain_assets_in_play_announces_mode_reset() {
        let (mut world, ev_tx, ev_rx) = world_and_events();
        let a = world
            .world
            .assets_mut()
            .load_scene_ron("Scene(name: \"a\", entities: [], lights: [], camera: (position: (0.0, 2.5, 9.0), target: (0.0, 0.0, 0.0), up: (0.0, 1.0, 0.0), fov: 60.0, near: 0.1, far: 100.0), ambient: (0.1, 0.1, 0.1))")
            .expect("scene a loads");
        world.play();
        assert_eq!(world.mode(), EditorMode::Play);
        assert!(world.world.assets_mut().request_reload(a));
        drain_all(&ev_rx);

        let mode_before = world.mode();
        assert!(world.tick_secs(Seconds::new(1.0 / 60.0)).changed());
        assert_eq!(
            world.mode(),
            EditorMode::Edit,
            "drain_assets returns to Edit"
        );
        assert!(
            world.play_snapshot.is_none(),
            "drain_assets drops the snapshot"
        );

        publish_after_tick(&world, mode_before, &ev_tx);
        let events = drain_all(&ev_rx);
        assert!(
            custom_events(&events, "mode_changed")
                .iter()
                .any(|payload| payload.contains("\"edit\"")),
            "drain_assets in Play must announce the return to Edit"
        );
    }

    // ── glTF animation wiring ────────────────────────────────────────────

    /// Cold object clips live here in tests (the lib import omits the name:
    /// only the cold lane — registered by `install_object_animation` — holds
    /// it at runtime).
    use ornis_animation::{AnimClip, AnimPlayer, try_animator};

    fn authored_triangle_glb() -> Vec<u8> {
        let json = r#"{"asset":{"version":"2.0"},"buffers":[{"byteLength":150}],"bufferViews":[{"buffer":0,"byteOffset":0,"byteLength":36},{"buffer":0,"byteOffset":36,"byteLength":36},{"buffer":0,"byteOffset":72,"byteLength":24},{"buffer":0,"byteOffset":96,"byteLength":48},{"buffer":0,"byteOffset":144,"byteLength":6}],"accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0]},{"bufferView":1,"componentType":5126,"count":3,"type":"VEC3"},{"bufferView":2,"componentType":5126,"count":3,"type":"VEC2"},{"bufferView":3,"componentType":5126,"count":3,"type":"VEC4"},{"bufferView":4,"componentType":5123,"count":3,"type":"SCALAR"}],"meshes":[{"primitives":[{"attributes":{"POSITION":0,"NORMAL":1,"TEXCOORD_0":2,"TANGENT":3},"indices":4}]}],"nodes":[{"mesh":0}],"scenes":[{"nodes":[0]}],"scene":0}"#;
        let mut bin = Vec::new();
        for value in [
            0.0_f32, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, // positions
            0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, // normals
            0.2, 0.7, 0.8, 0.7, 0.2, 0.1, // UVs
            1.0, 0.0, 0.0, -1.0, 1.0, 0.0, 0.0, -1.0, 1.0, 0.0, 0.0, -1.0,
        ] {
            bin.extend_from_slice(&value.to_le_bytes());
        }
        for index in [0_u16, 1, 2] {
            bin.extend_from_slice(&index.to_le_bytes());
        }
        while !bin.len().is_multiple_of(4) {
            bin.push(0);
        }
        let mut json = json.as_bytes().to_vec();
        // qual:allow(dry, fragment) reason: "the glTF chunk pad matches the extraction fixture; both build a minimal GLB the importer can open"
        while !json.len().is_multiple_of(4) {
            json.push(b' ');
        }
        let mut glb = Vec::new();
        for value in [
            0x4654_6c67_u32,
            2,
            (12 + 8 + json.len() + 8 + bin.len()) as u32,
            json.len() as u32,
            0x4e4f_534a,
        ] {
            glb.extend_from_slice(&value.to_le_bytes());
        }
        glb.extend_from_slice(&json);
        glb.extend_from_slice(&(bin.len() as u32).to_le_bytes());
        glb.extend_from_slice(&0x004e_4942_u32.to_le_bytes());
        glb.extend_from_slice(&bin);
        glb
    }

    #[test]
    fn imported_static_attributes_survive_scene_and_editor_snapshot() {
        let model = ornis_gltf::load_slice(&authored_triangle_glb()).unwrap();
        let mesh = &model.primitives[0].mesh;
        let expected = ornis_assets::scene::MeshAttributes {
            normals: mesh.normals.clone(),
            uvs: mesh.uvs.clone(),
            tangents: mesh.tangents.clone(),
            mesh_views: Some(mesh.into()),
            lods: None,
        };
        let mut spawned = SmartStore::new();
        crate::anim_wiring::spawn_gltf_world(&mut spawned, &model);
        let baseline = ornis_render::mesh_upload::custom_vertices(&mesh.positions, &mesh.indices)
            .unwrap()
            .0;
        assert_eq!(
            ornis_render::extract_render_data(&spawned).custom_meshes[0].vertices[0].handedness,
            baseline[0].handedness
        );
        let scene = ornis_assets::scene_from_model(&model);
        assert_eq!(scene.entities[0].mesh_attributes.as_ref(), Some(&expected));

        let mut session = EditorSession::new();
        session.load_scene(scene);
        let saved = session.to_scene();
        let serialized = saved.to_ron().unwrap();
        let decoded = ornis_assets::parse_scene_ron(&serialized).unwrap();
        assert_eq!(
            decoded.entities[0].mesh_attributes.as_ref(),
            Some(&expected)
        );
        let snapshot = crate::scene_snapshot::parse_scene_json(&session.scene_json()).unwrap();
        assert_eq!(
            snapshot.scene.entities[0].mesh_attributes.as_ref(),
            Some(&expected)
        );
        let replica = ornis_render::RenderWorld::from_scene(&snapshot.scene);
        assert_eq!(
            replica.frame_upload().custom_meshes[0].vertices[0].handedness,
            baseline[0].handedness
        );
        let store = session.store().unwrap();
        let upload = ornis_render::extract_render_data(store);
        let vertices = &upload.custom_meshes[0].vertices;
        assert_eq!(vertices[0].normal, baseline[0].normal);
        assert_eq!(vertices[0].uv, baseline[0].uv);
        assert_eq!(vertices[0].tangent, baseline[0].tangent);
        assert_eq!(vertices[0].handedness, baseline[0].handedness);
    }

    #[test]
    fn split_mesh_view_survives_editor_scene_and_snapshot() {
        let mut model = ornis_gltf::load_slice(&authored_triangle_glb()).unwrap();
        let source = &mut model.primitives[0].mesh;
        let mut split = source.clone();
        split.positions.push(split.positions[0]);
        let normal = split.normals.as_ref().unwrap()[0];
        let uv = split.uvs.as_ref().unwrap()[0];
        let tangent = split.tangents.as_ref().unwrap()[0];
        split.normals.as_mut().unwrap().push(normal);
        split.uvs.as_mut().unwrap().push(uv);
        split.tangents.as_mut().unwrap().push(tangent);
        split.indices[0] = 3;
        source.textured_view = ornis_gltf::TexturedView::Ready(Box::new(split));
        let scene = ornis_assets::scene_from_model(&model);
        let expected = scene.entities[0].mesh_attributes.clone();
        let mut session = EditorSession::new();
        session.load_scene(scene);
        let saved = session.to_scene();
        let decoded = ornis_assets::parse_scene_ron(&saved.to_ron().unwrap()).unwrap();
        assert_eq!(decoded.entities[0].mesh_attributes, expected);
        let snapshot = crate::scene_snapshot::parse_scene_json(&session.scene_json()).unwrap();
        assert_eq!(snapshot.scene.entities[0].mesh_attributes, expected);
    }

    #[test]
    fn imported_material_images_survive_scene_snapshot_and_extraction() {
        use ornis_assets::material_images::MaterialImages;
        use ornis_render::{CpuImage, Ktx2Image, TextureEncoding, TextureImage};

        let mut model = ornis_gltf::load_slice(&authored_triangle_glb()).unwrap();
        let rgba = |value| {
            Some(TextureImage::Rgba8(CpuImage::new(
                1,
                1,
                vec![value, value + 1, value + 2, 255],
            )))
        };
        let bytes = include_bytes!("../../texture/tests/data/uastc.ktx2");
        let ktx = Ktx2Image::from_bytes(bytes.as_slice()).unwrap();
        let levels = ktx.transcode(TextureEncoding::Rgba8).unwrap();
        assert_eq!(levels.levels().len(), 6);
        let material = &mut model.primitives[0].material;
        material.textures.base_color_texture = rgba(10);
        material.textures.metallic_roughness_texture = Some(TextureImage::Ktx2(ktx));
        material.textures.emissive_texture = rgba(30);
        material.textures.normal_texture = rgba(40);
        material.textures.occlusion_texture = rgba(50);
        material.normal_scale = 0.35;
        material.occlusion_strength = 0.6;
        let expected = MaterialImages::from(&*material);
        let mut different = model.primitives[0].clone();
        different.material.textures.normal_texture = rgba(60);
        let different_expected = MaterialImages::from(&different.material);
        model.primitives.push(different);
        model.primitives.push(model.primitives[0].clone());

        let assert_upload = |upload: &ornis_render::FrameUpload| {
            assert_eq!(upload.custom_meshes.len(), 3);
            assert_eq!(upload.materials.len(), 2);
            assert_eq!(upload.material_images.len(), upload.materials.len());
            let index = |i: usize| upload.custom_meshes[i].instance.material_index.index();
            assert_eq!(index(0), index(2));
            assert_ne!(index(0), index(1));
            assert_eq!(upload.material_images[index(0)].as_ref(), Some(&expected));
            assert_eq!(
                upload.material_images[index(1)].as_ref(),
                Some(&different_expected)
            );
            let Some(TextureImage::Ktx2(actual)) = &upload.material_images[index(0)]
                .as_ref()
                .unwrap()
                .metallic_roughness
            else {
                panic!("KTX2 must remain encoded");
            };
            assert_eq!(actual.bytes(), bytes);
            assert_eq!(
                actual.transcode(TextureEncoding::Rgba8).unwrap().levels(),
                levels.levels()
            );
        };

        let scene = ornis_assets::scene_from_model(&model);
        let ron = scene.to_ron().unwrap();
        let decoded = ornis_assets::parse_scene_ron(&ron).unwrap();
        assert_eq!(
            decoded.entities[0].material_images.as_ref(),
            Some(&expected)
        );
        let mut spawned = SmartStore::new();
        crate::anim_wiring::spawn_gltf_world(&mut spawned, &model);
        assert_upload(&ornis_render::extract_render_data(&spawned));

        let mut session = EditorSession::new();
        session.load_scene(decoded);
        assert_eq!(
            session.to_scene().entities[0].material_images.as_ref(),
            Some(&expected)
        );
        let snapshot = crate::scene_snapshot::parse_scene_json(&session.scene_json()).unwrap();
        assert_eq!(
            snapshot.scene.entities[0].material_images.as_ref(),
            Some(&expected)
        );
        assert_upload(&ornis_render::RenderWorld::from_scene(&snapshot.scene).frame_upload());
        assert_upload(
            &crate::game_world::ReplicaGameWorld::from_scene_replica(&snapshot.scene)
                .frame_upload(),
        );
        assert_upload(&ornis_render::extract_render_data(session.store().unwrap()));
    }

    /// Render scene matching [`animated_loaded`] 1:1 (two mesh entities).
    fn animated_scene() -> Scene {
        fn desc(name: &str) -> EntityDesc {
            EntityDesc {
                name: name.into(),
                transform: default_transform(),
                mesh: MeshDesc::Custom {
                    positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
                    indices: vec![0, 1, 2],
                },
                material: default_material(),
                mesh_attributes: None,
                material_images: None,
                ..EntityDesc::default()
            }
        }
        Scene {
            name: "anim-fixture".into(),
            entities: vec![desc("skinned"), desc("plain")],
            lights: Vec::new(),
            camera: CameraDesc::default(),
            ambient: [0.1, 0.1, 0.1],
            ..Scene::default()
        }
    }

    /// Hand-built animated source: node 0 skinned (single-joint skin), node
    /// 1 plain; one skeletal clip plus one object clip carrying an extra
    /// unmapped track (node 99) that the converter must drop.
    fn animated_loaded() -> ornis_gltf::Model {
        use ornis_core::Transform;
        use ornis_gltf::{
            LoadedAnimClip, LoadedAnimTrack, LoadedJointTrack, LoadedKey, LoadedKeyTrack,
            LoadedMaterial, LoadedMesh, LoadedSkelClip, LoadedSkin, ModelNode, ModelPrimitive,
            NodeIdx,
        };
        fn mesh(skinned: bool) -> LoadedMesh {
            LoadedMesh {
                positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
                indices: vec![0, 1, 2],
                normals: None,
                uvs: None,
                joints: skinned.then(|| vec![[0, 0, 0, 0]; 3]),
                weights: skinned.then(|| vec![[1.0, 0.0, 0.0, 0.0]; 3]),
                morph_targets: vec![],
                morph_weights: vec![],
                target_names: vec![],
                tangents: None,
                textured_view: Default::default(),
            }
        }
        fn material() -> LoadedMaterial {
            LoadedMaterial {
                base_color: [0.8, 0.2, 0.2],
                metallic: 0.0,
                roughness: 0.5,
                emission: [0.0, 0.0, 0.0],
                normal_scale: 1.0,
                occlusion_strength: 1.0,
                textures: Default::default(),
            }
        }
        fn node(name: &str, primitives: Vec<usize>, skin: Option<usize>) -> ModelNode {
            ModelNode {
                name: Some(name.into()),
                parent: None,
                local: Transform::IDENTITY,
                primitives,
                skin,
            }
        }
        ornis_gltf::Model {
            name: "anim-fixture".into(),
            nodes: vec![
                node("skinned", vec![0], Some(0)),
                node("plain", vec![1], None),
            ],
            roots: vec![NodeIdx(0), NodeIdx(1)],
            primitives: vec![
                ModelPrimitive {
                    node: NodeIdx(0),
                    mesh: mesh(true),
                    material: material(),
                    lods: Vec::new(),
                },
                ModelPrimitive {
                    node: NodeIdx(1),
                    mesh: mesh(false),
                    material: material(),
                    lods: Vec::new(),
                },
            ],
            skins: vec![LoadedSkin {
                parents: vec![-1],
                inverse_bind: vec![[
                    [1.0, 0.0, 0.0, 0.0],
                    [0.0, 1.0, 0.0, 0.0],
                    [0.0, 0.0, 1.0, 0.0],
                    [0.0, 0.0, 0.0, 1.0],
                ]],
                joint_names: vec!["j0".into()],
                rest: vec![ornis_gltf::LoadedJointRest::default()],
            }],
            skel_clips: vec![LoadedSkelClip {
                name: String::new(),
                duration: 1.0,
                tracks: vec![LoadedJointTrack {
                    joint: 0,
                    node: NodeIdx(0),
                    translation: LoadedKeyTrack::linear(vec![
                        LoadedKey {
                            time: 0.0,
                            value: [0.0, 0.0, 0.0],
                        },
                        LoadedKey {
                            time: 1.0,
                            value: [1.0, 0.0, 0.0],
                        },
                    ]),
                    rotation: LoadedKeyTrack::linear(Vec::new()),
                    scale: LoadedKeyTrack::linear(Vec::new()),
                }],
            }],
            anim_clips: vec![LoadedAnimClip {
                name: "walk".into(),
                duration: 2.0,
                looping: true,
                tracks: vec![
                    LoadedAnimTrack {
                        node: NodeIdx(1),
                        rest: ornis_gltf::LoadedJointRest::default(),
                        translation: LoadedKeyTrack::linear(vec![LoadedKey {
                            time: 0.0,
                            value: [0.0, 0.0, 0.0],
                        }]),
                        rotation: LoadedKeyTrack::linear(Vec::new()),
                        scale: LoadedKeyTrack::linear(Vec::new()),
                        morph_weights: LoadedKeyTrack::linear(Vec::new()),
                        rest_morph_weights: Vec::new(),
                    },
                    LoadedAnimTrack {
                        node: NodeIdx(99),
                        rest: ornis_gltf::LoadedJointRest::default(),
                        translation: LoadedKeyTrack::linear(vec![LoadedKey {
                            time: 0.0,
                            value: [5.0, 5.0, 5.0],
                        }]),
                        rotation: LoadedKeyTrack::linear(Vec::new()),
                        scale: LoadedKeyTrack::linear(Vec::new()),
                        morph_weights: LoadedKeyTrack::linear(Vec::new()),
                        rest_morph_weights: Vec::new(),
                    },
                ],
            }],
            stats: ornis_gltf::ImportStats::default(),
        }
    }

    /// Skeletal wiring indexes the empty-name clip as `skel_clip_0` on the
    /// first mesh and leaves the skeleton root without a cursor. Object
    /// players are inserted paused on the mapped entity (the unmapped
    /// track drops), and a `SkinnedMesh` points at the root.
    #[test]
    fn gltf_animation_wiring_indexes_clips_without_a_skeletal_player() {
        let mut world = EditorSession::new();
        let loaded = animated_loaded();
        assert_eq!(world.load_scene(animated_scene()), 2);
        let version_before = world.version;
        assert_eq!(world.wire_gltf_animation(&loaded), 3);
        assert!(world.version > version_before);
        assert_eq!(world.entity_count(), 5);

        let store = world.world().store().expect("world store");
        let skeletons = store.read_lane::<Skeleton>().expect("skeleton lane");
        assert_eq!(skeletons.len(), 1);
        let root = skeletons.entities[0];
        drop(skeletons);

        let poses = store.read_lane::<JointPose>().expect("pose lane");
        assert_eq!(
            poses.get(root).expect("root pose").matrices.len(),
            1,
            "pose length == joint count"
        );
        drop(poses);

        let skel_clips = store.read_cold_lane::<SkelClip>().expect("skel cold lane");
        assert_eq!(skel_clips.len(), 1);
        let anim_clips = store.read_cold_lane::<AnimClip>().expect("anim cold lane");
        assert_eq!(anim_clips.len(), 1);

        let hero = world.alive[0];
        let playlist = store
            .read_lane::<Animator>()
            .expect("animator lane")
            .get(hero)
            .expect("animator on the first mesh")
            .clip("skel_clip_0")
            .expect("empty glTF name");
        assert!(
            skel_clips.get(playlist.0).is_some(),
            "animator points at the skeletal playlist"
        );
        assert!(
            store
                .read_lane::<SkelPlayer>()
                .is_none_or(|lane| lane.get(root).is_none()),
            "skeletal cursors stay empty until play"
        );

        let skinned = store.read_lane::<SkinnedMesh>().expect("skinned lane");
        assert_eq!(
            skinned.get(world.alive[0]).expect("skinned mesh").skeleton,
            root
        );
        assert!(skinned.get(world.alive[1]).is_none());
        drop(skinned);

        let animated = world.alive[1];
        let object_players = store.read_lane::<AnimPlayer>().expect("anim players");
        let object = object_players.get(animated).expect("object player");
        assert!(!object.playing, "object players stay paused");
        let playlist = anim_clips.get(object.clip.0).expect("object playlist");
        assert_eq!(playlist.tracks.len(), 1, "unmapped track dropped");
        assert_eq!(playlist.tracks[0].entity, animated);
    }

    /// A source without skins or clips wires nothing: the `.ron` shape is
    /// untouched and no animation lanes are populated.
    #[test]
    fn gltf_wiring_without_animation_adds_nothing() {
        let mut world = EditorSession::new();
        assert_eq!(world.load_scene(animated_scene()), 2);
        let mut bare = animated_loaded();
        bare.skins.clear();
        bare.skel_clips.clear();
        bare.anim_clips.clear();
        for node in &mut bare.nodes {
            node.skin = None;
        }
        assert_eq!(world.wire_gltf_animation(&bare), 0);
        assert_eq!(world.entity_count(), 2);

        let store = world.world().store().expect("world store");
        assert!(
            store
                .read_cold_lane::<SkelClip>()
                .is_none_or(|lane| lane.is_empty())
        );
        assert!(
            store
                .read_cold_lane::<AnimClip>()
                .is_none_or(|lane| lane.is_empty())
        );
        assert!(
            store
                .read_lane::<SkelPlayer>()
                .is_none_or(|lane| lane.is_empty())
        );
        assert!(
            store
                .read_lane::<AnimPlayer>()
                .is_none_or(|lane| lane.is_empty())
        );
        assert!(
            store
                .read_lane::<SkinnedMesh>()
                .is_none_or(|lane| lane.is_empty())
        );
    }

    // Starter-content playback: the vendored no-root-motion UAL pack
    // plays `Walk_Loop` by name (load → named play → joints move).
    // Read-only over the committed fixture; nothing is written back.
    #[test]
    fn starter_pack_playback_moves_joints() {
        let mut session = EditorSession::new();
        let path = session
            .scene_path("assets/starter/ual1_standard.glb")
            .unwrap();
        let count = session.load_scene_file(&path).unwrap();
        assert!(count > 0, "nothing spawned");

        let hero = session.alive[0];
        {
            let store = session.store_mut().expect("store");
            try_animator(store, hero)
                .expect("animator on the first mesh")
                .play("Walk_Loop")
                .expect("Walk_Loop");
        }

        let store = session.world().store().unwrap();
        let players = store.read_lane::<SkelPlayer>().unwrap();
        assert!(!players.entities.is_empty(), "play inserts cursors");
        assert!(
            players
                .entities
                .iter()
                .all(|e| players.get(*e).is_some_and(|p| p.playing)),
            "Walk_Loop is playing"
        );
        let clip = players.get(players.entities[0]).expect("cursor").clip;
        assert_eq!(
            store
                .read_cold_lane::<SkelClip>()
                .unwrap()
                .get(clip.0)
                .expect("playlist")
                .name,
            "Walk_Loop"
        );
        let before = store
            .read_lane::<JointPose>()
            .unwrap()
            .entities
            .first()
            .and_then(|e| {
                store
                    .read_lane::<JointPose>()
                    .unwrap()
                    .get(*e)
                    .map(|p| p.matrices.clone())
            })
            .expect("joint pose");
        drop(players);
        session.play();

        for _ in 0..30 {
            session.tick_secs(Seconds::new(1.0 / 60.0));
        }
        let store = session.world().store().unwrap();
        let after = store
            .read_lane::<JointPose>()
            .unwrap()
            .entities
            .first()
            .and_then(|e| {
                store
                    .read_lane::<JointPose>()
                    .unwrap()
                    .get(*e)
                    .map(|p| p.matrices.clone())
            })
            .expect("joint pose");
        assert_eq!(before.len(), after.len());
        assert!(before != after, "30 frames ran but no joint moved");
    }
}
