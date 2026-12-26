//! Bounded Undo / Redo history of editor scene mutations.
//!
//! The history lives in the authoritative [`EditorSession`](super::EditorSession),
//! so commands that arrive outside the UI (`POST /api/command`) are undoable
//! too. Each recorded mutation captures a [`SceneState`] snapshot of the whole
//! authored scene *before* it runs: the component store, the protocol entity
//! list, stable scene ids, resources, prefab instance metadata and the
//! environment. Undo swaps the current state with the top snapshot and pushes
//! the current one onto the redo stack; Redo does the reverse.
//!
//! A whole-state snapshot is deliberate: it preserves entity ids and
//! generations, selection, editor chrome, hierarchy links, resources and
//! prefab metadata exactly, and any future scene command that bumps the
//! version is undoable without inventing an inverse operation. The stack is
//! capped at [`HISTORY_DEPTH`] steps to bound the memory of the cloned store.
//!
//! Only authoring (`Edit`) mutations are recorded: Play/Paused mutations are
//! simulation state that `Stop` discards, so recording them would let Undo
//! restore a simulated world after returning to Edit. A successful scene load
//! replaces the session with a fresh one and therefore clears the history.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use crossbeam_channel::Sender;

use editor_backend::ipc::GameEvent;
use ornis_assets::{InstanceDesc, ResourceDesc};
use ornis_core::{Entity, SmartStore};

use super::{EditorSession, SceneEnvironment, emit, publish_state};

/// Maximum number of undo steps kept by the session.
///
/// Each step owns a cloned scene store; 100 steps matches the depth of
/// mainstream editors while keeping the worst-case memory bounded.
pub(super) const HISTORY_DEPTH: usize = 100;

/// Complete authored scene state captured for one history step.
///
/// Mirrors the fields the scene projection, hierarchy, resources and prefab
/// expansion read (see [`EditorSession`]); transport and file bookkeeping
/// (`version`, `loaded_path`, watch fingerprints) stays live and is never
/// rewound.
struct SceneState {
    /// Deep copy of every component lane and the entity allocator.
    store: SmartStore,
    /// Protocol entity list (authored entities plus editor chrome).
    alive: Vec<Entity>,
    /// Scene label round-tripped through `Scene::name`.
    scene_name: String,
    /// Named resource header of the scene file.
    scene_resources: Vec<ResourceDesc>,
    /// Stable scene id of each live entity.
    scene_ids: HashMap<Entity, String>,
    /// Reverse of `scene_ids`.
    id_entities: HashMap<String, Entity>,
    /// Reference-expanded member entities.
    instance_members: HashSet<Entity>,
    /// Prefab instance references of container entities.
    instance_descs: HashMap<Entity, InstanceDesc>,
    /// Loader-owned environment entities.
    environment_entities: HashSet<Entity>,
    /// Prefab files read by the last load.
    reference_paths: Vec<PathBuf>,
    /// Lights/camera/ambient resource derived from the components.
    environment: SceneEnvironment,
}

impl SceneState {
    /// Clones the authored scene state of `world`; `None` when the world has
    /// no live store to snapshot.
    fn capture(world: &EditorSession) -> Option<Self> {
        Some(Self {
            store: world.store()?.clone(),
            alive: world.alive.clone(),
            scene_name: world.scene_name.clone(),
            scene_resources: world.scene_resources.clone(),
            scene_ids: world.scene_ids.clone(),
            id_entities: world.id_entities.clone(),
            instance_members: world.instance_members.clone(),
            instance_descs: world.instance_descs.clone(),
            environment_entities: world.environment_entities.clone(),
            reference_paths: world.reference_paths.clone(),
            environment: world.environment().cloned().unwrap_or_default(),
        })
    }
}

/// Undo and redo stacks of [`SceneState`] snapshots.
pub(super) struct SceneHistory {
    /// Snapshots taken before recorded mutations, oldest first.
    undo: Vec<SceneState>,
    /// Snapshots of undone states, oldest first.
    redo: Vec<SceneState>,
}

/// Redo stack removed by a mutation in flight, restored if it fails.
///
/// The snapshot is pushed onto the undo stack before the command runs so the
/// snapshots published by the handler already report the new `can_undo` /
/// `can_redo`; a failed command hands the saved redo stack back.
pub(super) struct PendingHistory {
    /// Redo entries that the in-flight mutation cleared.
    redo: Vec<SceneState>,
}

impl SceneHistory {
    /// Creates an empty history.
    pub(super) fn new() -> Self {
        Self {
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }

    /// Whether at least one mutation can be undone.
    pub(super) fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    /// Whether at least one undone mutation can be redone.
    pub(super) fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Starts recording a mutation: pushes `before` and clears the redo
    /// branch, returning the cleared entries so a failure can restore them.
    fn begin(&mut self, before: SceneState) -> PendingHistory {
        let redo = std::mem::take(&mut self.redo);
        self.undo.push(before);
        PendingHistory { redo }
    }

    /// Commits an in-flight mutation: drops the cleared redo branch and
    /// trims the undo stack to [`HISTORY_DEPTH`].
    pub(super) fn commit(&mut self, pending: PendingHistory) {
        drop(pending);
        self.trim();
    }

    /// Rolls back the history bookkeeping of a failed or no-op mutation.
    pub(super) fn cancel(&mut self, pending: PendingHistory) {
        self.undo.pop();
        self.redo = pending.redo;
    }

    /// Pops the most recent undo snapshot.
    fn pop_undo(&mut self) -> Option<SceneState> {
        self.undo.pop()
    }

    /// Pushes a snapshot onto the undo stack (redo path).
    fn push_undo(&mut self, state: SceneState) {
        self.undo.push(state);
        self.trim();
    }

    /// Drops the oldest undo steps past [`HISTORY_DEPTH`].
    fn trim(&mut self) {
        let excess = self.undo.len().saturating_sub(HISTORY_DEPTH);
        self.undo.drain(..excess);
    }

    /// Pops the most recent redo snapshot.
    fn pop_redo(&mut self) -> Option<SceneState> {
        self.redo.pop()
    }

    /// Pushes a snapshot onto the redo stack (undo path).
    fn push_redo(&mut self, state: SceneState) {
        self.redo.push(state);
    }
}

/// Restores `state` into `world` in place, keeping the live engine and
/// schedule. Entity handles and generations of the snapshot survive; the
/// store swap and the physics/queue reset are shared with the Play restore
/// (see [`super::install_store_state`]), and the version bumps so replicas
/// observe the new snapshot.
fn restore(world: &mut EditorSession, state: SceneState) {
    super::install_store_state(world, state.store, state.environment);
    world.alive = state.alive;
    world.scene_name = state.scene_name;
    world.scene_resources = state.scene_resources;
    world.scene_ids = state.scene_ids;
    world.id_entities = state.id_entities;
    world.id_allocator =
        ornis_assets::IdAllocator::with_existing(world.id_entities.keys().cloned());
    world.instance_members = state.instance_members;
    world.instance_descs = state.instance_descs;
    world.environment_entities = state.environment_entities;
    world.reference_paths = state.reference_paths;
    world.version.bump();
}

/// Undoes the most recent recorded scene mutation.
///
/// Only available in `Edit`: Play/Paused states are simulation snapshots that
/// `Stop` discards. Returns whether a step was applied; an empty stack (or a
/// non-edit mode) is a silent no-op.
pub(super) fn undo(world: &mut EditorSession, ev_tx: &Sender<GameEvent>) -> bool {
    if !world.mode().is_edit() {
        return false;
    }
    let Some(previous) = world.history.pop_undo() else {
        return false;
    };
    if let Some(current) = SceneState::capture(world) {
        world.history.push_redo(current);
    }
    restore(world, previous);
    publish_state(world, ev_tx);
    emit(
        ev_tx,
        "history_applied",
        serde_json::json!({ "action": "undo", "version": world.version() }).to_string(),
    );
    true
}

/// Redoes the most recently undone scene mutation; the exact mirror of
/// [`undo`] (Edit only, silent no-op when the redo stack is empty).
pub(super) fn redo(world: &mut EditorSession, ev_tx: &Sender<GameEvent>) -> bool {
    if !world.mode().is_edit() {
        return false;
    }
    let Some(next) = world.history.pop_redo() else {
        return false;
    };
    if let Some(current) = SceneState::capture(world) {
        world.history.push_undo(current);
    }
    restore(world, next);
    publish_state(world, ev_tx);
    emit(
        ev_tx,
        "history_applied",
        serde_json::json!({ "action": "redo", "version": world.version() }).to_string(),
    );
    true
}

/// Starts recording a scene mutation of `world` when `records` is set and
/// the session is in `Edit`; `None` for service commands and non-edit modes.
///
/// The pre-mutation snapshot is captured and pushed here, before the handler
/// runs, so the state the handler publishes already reflects the new
/// `can_undo` / `can_redo`; the caller commits or cancels the returned token.
pub(super) fn begin_mutation(world: &mut EditorSession, records: bool) -> Option<PendingHistory> {
    if !(records && world.mode().is_edit()) {
        return None;
    }
    let before = SceneState::capture(world)?;
    Some(world.history.begin(before))
}
