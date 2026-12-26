//! Editor state: snapshots, selection, tabs, console and the command queue.
//!
//! One [`EditorState`] behind a Dioxus signal is the single source of truth
//! for the panels; async transport tasks write into it from
//! `spawn_local` futures (no Dioxus runtime needed inside WS callbacks).
//! Behaviour mirrors the legacy `live.js` bridge: sequence guards reject
//! out-of-order replies, `editor.selected` is authoritative, and every
//! mutation refreshes the snapshots.

use dioxus::prelude::*;
use editor_protocol::{
    EditorCommand, EntitySnapshot, EventRecord, EventSeq, RequestId, SceneSnapshot, SchemaSnapshot,
    StatusSnapshot, WireEvent,
};
use serde_json::{Value, json};
use wasm_bindgen_futures::spawn_local;

use crate::transport;

/// Poll interval of the snapshot/event fallback (legacy `POLL_MS`).
pub const POLL_MS: u32 = 1500;
/// WebSocket reconnect delay (legacy behaviour).
pub const RECONNECT_MS: u32 = 2000;
/// Console history cap (legacy behaviour).
pub const CONSOLE_CAP: usize = 200;
/// How many times the editor fetches the component schema before it gives
/// up.
///
/// The schema is published once per engine build, so one fetch after the
/// page load usually suffices; the budget covers an engine that publishes
/// it later, and stops the poll loop from asking an engine without the
/// endpoint once a second forever.
pub const SCHEMA_FETCH_ATTEMPTS: u32 = 10;
/// `HH:MM:SS` prefix length of the browser wall-clock stamp.
const TIME_CHARS: usize = 8;
/// Recent-projects list cap (legacy behaviour).
const MAX_RECENTS: usize = 8;
/// localStorage key of the recent-projects list, shared with the launcher.
pub const RECENT_KEY: &str = "ornis.recentProjects";
/// Wire tag of the backend bake custom command and its error events.
pub const BAKE_SCENE_COMMAND: &str = "bake_scene";

/// Authoritative play/edit mode (E4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EditorMode {
    /// Editing: picking and gizmos active.
    #[default]
    Edit,
    /// Running the game.
    Play,
    /// Running, suspended.
    Paused,
}

impl EditorMode {
    /// Wire tag (`edit`/`play`/`paused`); unknown tags fall back to edit.
    pub fn from_wire(tag: &str) -> Self {
        match tag {
            "play" => Self::Play,
            "paused" => Self::Paused,
            _ => Self::Edit,
        }
    }

    /// Wire tag.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Edit => "edit",
            Self::Play => "play",
            Self::Paused => "paused",
        }
    }
}

/// One console line.
#[derive(Debug, Clone, PartialEq)]
pub struct LogLine {
    /// `HH:MM:SS` wall-clock stamp.
    pub time: String,
    /// Message text.
    pub message: String,
    /// Error lines render with the `[error]` tag.
    pub error: bool,
}

/// An open scene/entity tab. The root tab is the project itself.
#[derive(Debug, Clone, PartialEq)]
pub struct Tab {
    /// Entity key, or `"root"` for the project tab.
    pub key: String,
    /// Whether this is the project root tab.
    pub root: bool,
}

/// A recent project entry persisted in localStorage.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RecentProject {
    /// Stable id (the display name, as in the legacy bridge).
    pub id: String,
    /// Display name.
    pub name: String,
    /// Scene asset path, when known.
    #[serde(default)]
    pub path: Option<String>,
    /// Human-readable last-opened stamp.
    #[serde(default)]
    pub date: String,
}

/// The whole editor state behind one signal.
#[derive(Debug, Clone)]
pub struct EditorState {
    /// Last accepted scene snapshot.
    pub scene: Option<SceneSnapshot>,
    /// Last accepted status snapshot.
    pub status: Option<StatusSnapshot>,
    /// Last accepted component schema (the editor's field vocabulary).
    pub schema: Option<SchemaSnapshot>,
    /// How many commands the engine refused.
    ///
    /// The counter grows with every failed `CommandCompleted`: the
    /// inspector watches it to drop a draft the engine did not take.
    pub command_failures: u64,
    scene_seq: u64,
    status_seq: u64,
    /// Replay cursor of the event stream.
    pub event_cursor: EventSeq,
    /// Selected entity key; the snapshot's `editor.selected` confirms it.
    pub selected: Option<String>,
    /// Open tabs, root first.
    pub tabs: Vec<Tab>,
    /// Console history, oldest first.
    pub console: Vec<LogLine>,
    /// Mirrored play/edit mode.
    pub mode: EditorMode,
    /// Display name of the open project.
    pub project_name: String,
    /// Scene asset the world was last loaded from/saved to.
    pub scene_path: Option<String>,
    /// Whether the component picker is open.
    ///
    /// The state lives here, not in the picker widget: Escape is a
    /// document-level shortcut, and the shortcut handler only has the
    /// store.
    pub picker_open: bool,
    /// Whether the bake-scene dialog is open.
    pub bake_open: bool,
    /// Whether a `bake_scene` command was queued and is still awaiting its event.
    pub bake_busy: bool,
    /// Normalized `target` of the in-flight bake, used to ignore `scene_baked`
    /// events for files produced by other clients.
    pub bake_target: Option<String>,
    /// Latest bake outcome (`Ok` summary or `Err` reason) for the dialog.
    pub bake_outcome: Option<Result<String, String>>,
    /// Collapsed hierarchy rows by entity key.
    pub collapsed: Vec<String>,
    /// Hierarchy filter text.
    pub filter: String,
    /// Left panel collapsed (the toggle docks in the top row).
    pub hide_left: bool,
    /// Right panel collapsed.
    pub hide_right: bool,
    next_request_id: u64,
    last_entity_count: Option<usize>,
    ws_connected: bool,
    /// How many schema fetches were started (the retry budget).
    schema_attempts: u32,
    /// Whether the editor already complained about the missing schema.
    schema_gave_up: bool,
}

impl Default for EditorState {
    fn default() -> Self {
        Self {
            scene: None,
            status: None,
            schema: None,
            command_failures: 0,
            scene_seq: 0,
            status_seq: 0,
            event_cursor: EventSeq::new(0),
            selected: None,
            tabs: vec![Tab {
                key: "root".into(),
                root: true,
            }],
            console: Vec::new(),
            mode: EditorMode::Edit,
            project_name: "demo".into(),
            scene_path: Some("editor/scene.ron".into()),
            picker_open: false,
            bake_open: false,
            bake_busy: false,
            bake_target: None,
            bake_outcome: None,
            collapsed: Vec::new(),
            filter: String::new(),
            hide_left: false,
            hide_right: false,
            next_request_id: 1,
            last_entity_count: None,
            ws_connected: false,
            schema_attempts: 0,
            schema_gave_up: false,
        }
    }
}

/// The shared store handle (Copy, capturable by async tasks and closures).
pub type Store = Signal<EditorState>;

impl EditorState {
    /// Opens or closes the component picker.
    pub fn toggle_picker(&mut self) {
        self.picker_open = !self.picker_open;
    }

    /// Closes the component picker (Escape, a click outside, a choice).
    pub fn close_picker(&mut self) {
        self.picker_open = false;
    }

    /// Opens the bake-scene dialog and clears its previous result.
    pub fn open_bake(&mut self) {
        self.bake_open = true;
        self.bake_outcome = None;
    }

    /// Marks a validated `target` as queued and resets the previous outcome.
    pub fn begin_bake(&mut self, target: String) {
        self.bake_busy = true;
        self.bake_target = Some(target);
        self.bake_outcome = None;
    }

    /// Closes the bake-scene dialog. A running bake is not cancelled; its
    /// completion or error still reaches the console and updates the outcome.
    pub fn close_bake(&mut self) {
        self.bake_open = false;
    }

    /// Appends a console line, capped at [`CONSOLE_CAP`].
    pub fn log(&mut self, message: impl Into<String>, error: bool) {
        // The wall clock only exists in the browser; native tests keep the
        // pure state logic and leave the stamp empty.
        #[cfg(target_arch = "wasm32")]
        let time: String = String::from(js_sys::Date::new_0().to_time_string())
            .chars()
            .take(TIME_CHARS)
            .collect();
        #[cfg(not(target_arch = "wasm32"))]
        let time = String::new();
        self.console.push(LogLine {
            time,
            message: message.into(),
            error,
        });
        if self.console.len() > CONSOLE_CAP {
            self.console.remove(0);
        }
    }

    /// Whether the last accepted scene snapshot reports an undoable step.
    ///
    /// Undo is authoring chrome: Play/Paused report `false` regardless of
    /// the snapshot flags, matching the authoritative session.
    pub fn can_undo(&self) -> bool {
        self.mode == EditorMode::Edit && self.scene.as_ref().is_some_and(|scene| scene.can_undo)
    }

    /// Whether the last accepted scene snapshot reports a redoable step.
    ///
    /// Edit-only for the same reason as [`Self::can_undo`].
    pub fn can_redo(&self) -> bool {
        self.mode == EditorMode::Edit && self.scene.as_ref().is_some_and(|scene| scene.can_redo)
    }

    /// Allocates the next client request id.
    pub fn next_request_id(&mut self) -> RequestId {
        let id = RequestId::new(self.next_request_id);
        self.next_request_id = self.next_request_id.saturating_add(1);
        id
    }

    /// Applies a scene snapshot with the sequence guard; the authoritative
    /// `editor.selected` mark wins over the local selection.
    pub fn apply_scene(&mut self, scene: SceneSnapshot) {
        if scene.sequence < self.scene_seq {
            return;
        }
        self.scene_seq = scene.sequence;
        self.selected = scene.selected_key();
        self.scene = Some(scene);
    }

    /// Applies a status snapshot; logs entity-count changes and mirrors the
    /// play/edit mode into the viewport replica.
    pub fn apply_status(&mut self, status: StatusSnapshot) {
        if status.sequence < self.status_seq {
            return;
        }
        self.status_seq = status.sequence;
        if self.last_entity_count != Some(status.entity_count) {
            self.last_entity_count = Some(status.entity_count);
            self.log(
                format!("entities: {} (v{})", status.entity_count, status.version),
                false,
            );
        }
        if let Some(mode) = &status.mode {
            self.set_mode(EditorMode::from_wire(mode));
        }
        self.status = Some(status);
    }

    /// Mirrors the mode and relays it to the viewport replica (E4 gate).
    pub fn set_mode(&mut self, mode: EditorMode) {
        self.mode = mode;
        crate::viewport::set_editor_mode(mode.as_str());
    }

    /// Applies a component schema: the snapshot received last wins.
    ///
    /// The schema version is a content hash, not a counter: it changes
    /// exactly when the engine's registered components or their fields
    /// change, but it carries no order — "newer" and "older" are the same
    /// thing for a hash. So any snapshot whose version differs from the
    /// accepted one replaces it, and an equal version is a no-op. The
    /// empty placeholder (the backend before the engine published one) is
    /// ignored: it carries no vocabulary to render.
    pub fn apply_schema(&mut self, schema: SchemaSnapshot) {
        if schema.is_empty() {
            return;
        }
        if let Some(current) = &self.schema
            && current.version == schema.version
        {
            return;
        }
        self.schema = Some(schema);
    }

    /// Whether another schema fetch may be started.
    ///
    /// The engine publishes the schema once (the registry is built at
    /// startup), so the editor fetches it until it arrives and never
    /// again. The retry budget stops the poll loop from asking an older
    /// engine — one without the endpoint — once a second forever; when
    /// the budget is spent, the editor says so in the console once.
    pub fn should_fetch_schema(&mut self) -> bool {
        if self.schema.is_some() {
            return false;
        }
        if self.schema_attempts < SCHEMA_FETCH_ATTEMPTS {
            self.schema_attempts += 1;
            return true;
        }
        if !self.schema_gave_up {
            self.schema_gave_up = true;
            self.log(
                "the engine published no component schema — the inspector stays empty",
                true,
            );
        }
        false
    }

    /// Applies one batch of event records. Returns `true` when the caller
    /// should refresh the snapshots (gap, scene/mode events).
    pub fn apply_events(&mut self, events: Vec<EventRecord>) -> bool {
        let mut refresh = false;
        for record in events {
            if record.sequence > self.event_cursor {
                self.event_cursor = record.sequence;
            }
            match record.event {
                WireEvent::EventGap { oldest, .. } => {
                    self.event_cursor = EventSeq::new(oldest.get().saturating_sub(1));
                    refresh = true;
                }
                WireEvent::CommandCompleted {
                    command,
                    success: false,
                    error,
                    ..
                } => self.apply_command_failed(&command, error),
                WireEvent::CustomEvent {
                    cmd_type,
                    json_data,
                } => {
                    let tag = cmd_type.as_str();
                    let data = &json_data;
                    match tag {
                        "scene_saved" => {
                            let migrated = data["migrated"].as_bool().unwrap_or(false);
                            let note = if migrated {
                                " — migrated to scene format 1"
                            } else {
                                ""
                            };
                            self.log(
                                format!(
                                    "saved {} (v{}){note}",
                                    data["path"].as_str().unwrap_or("scene"),
                                    data["version"]
                                ),
                                false,
                            );
                        }
                        "scene_loaded" => {
                            self.log(
                                format!(
                                    "loaded {} — {} entities (v{})",
                                    data["path"].as_str().unwrap_or("scene"),
                                    data["entity_count"],
                                    data["version"]
                                ),
                                false,
                            );
                            refresh = true;
                        }
                        "scene" => refresh = true,
                        "history_applied" => refresh = true,
                        "mode_changed" => {
                            if let Some(mode) = data["mode"].as_str() {
                                self.set_mode(EditorMode::from_wire(mode));
                            }
                            refresh = true;
                        }
                        "scene_baked" => self.apply_scene_baked(data),
                        "error" => self.apply_command_error(data),
                        "warning" => self.log(
                            format!("warning: {}", data["message"].as_str().unwrap_or("")),
                            false,
                        ),
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        refresh
    }

    /// Counts and logs a failed `CommandCompleted`. For `bake_scene` it only
    /// logs when the preceding `error` custom event was not seen, so one
    /// failed bake never writes the same error line twice.
    fn apply_command_failed(&mut self, command: &EditorCommand, error: Option<String>) {
        self.command_failures += 1;
        if command.as_str() == BAKE_SCENE_COMMAND {
            if self.bake_busy {
                let reason = error.unwrap_or_else(|| "failed".into());
                self.bake_busy = false;
                self.bake_target = None;
                self.bake_outcome = Some(Err(reason.clone()));
                self.log(format!("{command}: {reason}"), true);
            }
            return;
        }
        self.log(
            format!("{command}: {}", error.unwrap_or_else(|| "failed".into())),
            true,
        );
    }

    /// Records a `scene_baked` custom event in the console, and in the
    /// dialog only when this client is waiting for a bake. The live world
    /// is untouched, so no snapshot refresh is requested.
    fn apply_scene_baked(&mut self, data: &Value) {
        let target = data["target"].as_str().unwrap_or("scene");
        let count = data["entity_count"].as_u64().unwrap_or(0);
        let message = format!("baked {target} — {count} entities");
        let matches_pending = self
            .bake_target
            .as_deref()
            .is_none_or(|want| want == target);
        if self.bake_busy && matches_pending {
            self.bake_busy = false;
            self.bake_target = None;
            self.bake_outcome = Some(Ok(message.clone()));
        }
        self.log(message, false);
    }

    /// Logs an `error` custom event; bake errors also clear the busy state
    /// and populate the dialog's inline error message.
    fn apply_command_error(&mut self, data: &Value) {
        let command = data["command"].as_str().unwrap_or("command");
        let message = data["message"].as_str().unwrap_or("error");
        if command == BAKE_SCENE_COMMAND {
            self.bake_busy = false;
            self.bake_target = None;
            self.bake_outcome = Some(Err(message.to_owned()));
        }
        self.log(format!("{command}: {message}"), true);
    }

    /// Marks the event stream connected/disconnected (console line once).
    pub fn set_ws_connected(&mut self, connected: bool) {
        if connected && !self.ws_connected {
            self.log("event stream connected", false);
        }
        self.ws_connected = connected;
    }

    /// Whether the event WebSocket is live (polling falls back when not).
    pub fn ws_connected(&self) -> bool {
        self.ws_connected
    }

    /// The selected entity row, if the snapshot still contains it.
    pub fn selected_entity(&self) -> Option<&EntitySnapshot> {
        let key = self.selected.as_deref()?;
        self.scene.as_ref()?.find(key)
    }

    /// Selects an entity locally and sends the authoritative `select`.
    pub fn select(&mut self, key: Option<String>) {
        self.selected = key.clone();
        // The network half only exists in the browser; native builds run
        // the pure state logic in tests.
        #[cfg(target_arch = "wasm32")]
        {
            let data = match (&key, &self.scene) {
                (Some(key), Some(scene)) => scene
                    .find(key)
                    .map(|entity| json!({"id": entity.id, "generation": entity.generation}))
                    .unwrap_or_else(|| json!({})),
                _ => json!({}),
            };
            let id = self.next_request_id();
            spawn_local(async move {
                let _ = transport::send_command(EditorCommand::Select, id, data).await;
            });
        }
    }

    /// Opens (or focuses) an entity tab.
    pub fn open_tab(&mut self, key: &str) {
        if !self.tabs.iter().any(|tab| tab.key == key) {
            self.tabs.push(Tab {
                key: key.into(),
                root: false,
            });
        }
        self.select(Some(key.into()));
    }

    /// Closes a tab; selection belongs to the engine and stays.
    pub fn close_tab(&mut self, key: &str) {
        self.tabs.retain(|tab| tab.key != key);
    }

    /// Toggles a hierarchy row's collapsed state.
    pub fn toggle_collapsed(&mut self, key: &str) {
        if let Some(pos) = self.collapsed.iter().position(|k| k == key) {
            self.collapsed.remove(pos);
        } else {
            self.collapsed.push(key.into());
        }
    }

    /// Sets the project name and remembers it with the current scene path.
    pub fn set_project(&mut self, name: &str, path: Option<String>) {
        if name.is_empty() {
            return;
        }
        if let Some(path) = path {
            self.scene_path = Some(path);
        }
        self.project_name = name.into();
        remember_project(name, self.scene_path.as_deref());
    }
}

/// Icon name of an entity row (legacy `entityIcon`).
pub fn entity_icon(entity: &EntitySnapshot) -> &'static str {
    let c = &entity.components;
    if c.contains_key("Light") {
        "lightbulb"
    } else if c.contains_key("Camera") {
        "camera-wide"
    } else if c.contains_key("Mesh") {
        "cube-outline"
    } else if c.contains_key("SkelPlayer") || c.contains_key("Animator") {
        "sphere-toon"
    } else {
        "circle"
    }
}

/// Icon name of a component row (legacy `componentIcon`).
pub fn component_icon(name: &str) -> &'static str {
    match name {
        "Transform" => "transform-gizmo",
        "Material" => "material-toon",
        "Mesh" => "cube-outline",
        "Collider" => "weight",
        "Skeleton" | "SkinnedMesh" => "sphere-toon",
        _ => "circle",
    }
}

/// Reads the recent-projects list; corrupted storage reads as empty.
pub fn load_recents() -> Vec<RecentProject> {
    let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) else {
        return Vec::new();
    };
    let Ok(Some(raw)) = storage.get_item(RECENT_KEY) else {
        return Vec::new();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

/// Prepends a project to the recents list (max 8, best-effort).
pub fn remember_project(name: &str, path: Option<&str>) {
    let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) else {
        return;
    };
    let mut recents = load_recents();
    recents.retain(|p| p.name != name);
    recents.insert(
        0,
        RecentProject {
            id: name.into(),
            name: name.into(),
            path: path.map(str::to_owned),
            date: "just now".into(),
        },
    );
    recents.truncate(MAX_RECENTS);
    if let Ok(raw) = serde_json::to_string(&recents) {
        let _ = storage.set_item(RECENT_KEY, &raw);
    }
}

/// Fetches and applies the scene snapshot (errors keep the last state).
pub fn refresh_scene(mut store: Store) {
    spawn_local(async move {
        if let Ok(scene) = transport::fetch_scene().await {
            store.write().apply_scene(scene);
        }
    });
}

/// Fetches and applies the status snapshot.
pub fn refresh_status(mut store: Store) {
    spawn_local(async move {
        if let Ok(status) = transport::fetch_status().await {
            store.write().apply_status(status);
        }
    });
}

/// Fetches and applies the component schema.
///
/// The fetch only starts while the retry budget lasts
/// ([`SCHEMA_FETCH_ATTEMPTS`]): the schema is published once per engine
/// build, so a server that never answers must not be polled forever.
pub fn refresh_schema(mut store: Store) {
    if !store.write().should_fetch_schema() {
        return;
    }
    spawn_local(async move {
        if let Ok(schema) = transport::fetch_schema().await {
            store.write().apply_schema(schema);
        }
    });
}

/// Refreshes both snapshots (after a mutation or an event gap).
pub fn refresh_all(store: Store) {
    refresh_scene(store);
    refresh_status(store);
}

/// Queues one command; failures land in the console. `refresh` re-fetches
/// the snapshots after a successful ack (the legacy `afterMutation`).
pub fn send_command(mut store: Store, command: EditorCommand, data: Value, refresh: bool) {
    spawn_local(async move {
        let id = store.write().next_request_id();
        let tag = command.as_str().to_owned();
        match transport::send_command(command, id, data).await {
            Ok(_) => {
                if refresh {
                    refresh_all(store);
                }
            }
            Err(e) => store.write().log(format!("{tag} failed: {e}"), true),
        }
    });
}

/// `set_component` for one entity, then refresh (legacy `setComponent`).
pub fn set_component(store: Store, id: u32, generation: u32, component: &str, value: Value) {
    send_command(
        store,
        EditorCommand::SetComponent,
        json!({
            "id": id,
            "generation": generation,
            "component": component,
            "value": value,
        }),
        true,
    );
}

/// `set_field` for one addressable value of a component, then refresh.
///
/// The granular write: `path` is the dotted address of the value inside
/// the component's canonical JSON (`translation`, `Dielectric.base_color`).
pub fn set_field(store: Store, entity: &EntitySnapshot, component: &str, path: &str, value: Value) {
    send_command(
        store,
        EditorCommand::SetField,
        json!({
            "id": entity.id,
            "generation": entity.generation,
            "component": component,
            "path": path,
            "value": value,
        }),
        true,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state_with_scene() -> EditorState {
        let mut state = EditorState::default();
        state.apply_scene(
            serde_json::from_value(json!({
                "version": 1, "sequence": 5,
                "entities": [
                    {"id": 1, "generation": 0, "components": {"Name": "hero"},
                     "editor": {"selected": true}},
                    {"id": 2, "generation": 0, "components": {}}
                ]
            }))
            .unwrap(),
        );
        state
    }

    #[test]
    fn scene_sequence_guard_and_authoritative_selection() {
        let mut state = state_with_scene();
        assert_eq!(state.selected.as_deref(), Some("1:0"));
        // An older reply never overwrites a newer snapshot.
        let stale: SceneSnapshot =
            serde_json::from_value(json!({"version": 0, "sequence": 3, "entities": []})).unwrap();
        state.apply_scene(stale);
        assert_eq!(state.scene.as_ref().unwrap().version, 1);
        // A newer snapshot without marks clears the selection.
        let clear: SceneSnapshot =
            serde_json::from_value(json!({"version": 2, "sequence": 6, "entities": []})).unwrap();
        state.apply_scene(clear);
        assert_eq!(state.selected, None);
    }

    #[test]
    fn scene_snapshot_history_flags_drive_undo_redo_state() {
        let mut state = EditorState::default();
        assert!(!state.can_undo());
        assert!(!state.can_redo());
        state.apply_scene(
            serde_json::from_value(json!({
                "version": 2, "sequence": 1, "entities": [],
                "can_undo": true, "can_redo": false
            }))
            .unwrap(),
        );
        assert!(state.can_undo());
        assert!(!state.can_redo());
        // Play/Paused hide history even when the snapshot still carries flags.
        for mode in [EditorMode::Play, EditorMode::Paused] {
            state.mode = mode;
            assert!(!state.can_undo(), "{mode:?}");
            assert!(!state.can_redo(), "{mode:?}");
        }
        state.mode = EditorMode::Edit;
        assert!(state.can_undo());
        state.apply_scene(
            serde_json::from_value(json!({
                "version": 3, "sequence": 2, "entities": [],
                "can_undo": false, "can_redo": true
            }))
            .unwrap(),
        );
        assert!(!state.can_undo());
        assert!(state.can_redo());
        state.mode = EditorMode::Play;
        assert!(!state.can_redo());
        state.mode = EditorMode::Edit;
        assert!(state.can_redo());
    }

    /// `history_applied` from the engine triggers a snapshot refresh so the
    /// inspector, hierarchy and buttons update without waiting for polling.
    #[test]
    fn history_applied_event_requests_refresh() {
        let mut state = EditorState::default();
        let events: Vec<EventRecord> = serde_json::from_value(json!([
            {"sequence": 1, "CustomEvent":
                {"cmd_type": "history_applied", "json_data": {"action": "undo", "version": 4}}}
        ]))
        .unwrap();
        assert!(state.apply_events(events));
    }

    #[test]
    fn events_advance_cursor_and_flag_refreshes() {
        let mut state = EditorState::default();
        let events: Vec<EventRecord> = serde_json::from_value(json!([
            {"sequence": 4, "CustomEvent": {"cmd_type": "scene", "json_data": {}}},
            {"sequence": 5, "CommandCompleted": {"request_id": 1, "command": "ping", "success": true}}
        ]))
        .unwrap();
        assert!(state.apply_events(events));
        assert_eq!(state.event_cursor, 5u64);
        // A gap rewinds the cursor to just before the oldest retained event.
        let gap: Vec<EventRecord> = serde_json::from_value(json!([
            {"sequence": 9, "EventGap": {"after": 5, "oldest": 7}}
        ]))
        .unwrap();
        assert!(state.apply_events(gap));
        assert_eq!(state.event_cursor, 6u64);
    }

    #[test]
    fn failed_completion_logs_the_error() {
        let mut state = EditorState::default();
        let events: Vec<EventRecord> = serde_json::from_value(json!([
            {"sequence": 1, "CommandCompleted":
                {"request_id": 2, "command": "set_component", "success": false, "error": "no entity"}}
        ]))
        .unwrap();
        assert!(!state.apply_events(events));
        assert_eq!(state.console.len(), 1);
        assert!(state.console[0].error);
        assert!(state.console[0].message.contains("no entity"));
        // The counter tells the inspector that a draft was not confirmed.
        assert_eq!(state.command_failures, 1);
    }

    #[test]
    fn tabs_open_once_and_close_without_deselect() {
        let mut state = state_with_scene();
        state.open_tab("1:0");
        state.open_tab("1:0");
        assert_eq!(state.tabs.len(), 2);
        state.close_tab("1:0");
        assert_eq!(state.tabs.len(), 1);
        assert!(state.tabs[0].root);
    }

    #[test]
    fn mode_wire_tags_round_trip() {
        assert_eq!(EditorMode::from_wire("play"), EditorMode::Play);
        assert_eq!(EditorMode::from_wire("paused"), EditorMode::Paused);
        assert_eq!(EditorMode::from_wire("bogus"), EditorMode::Edit);
        assert_eq!(EditorMode::Play.as_str(), "play");
    }

    /// The schema fetch is bounded: an engine without the endpoint must not
    /// be polled once a second forever, and the complaint is logged once.
    #[test]
    fn schema_retries_are_bounded() {
        let mut state = EditorState::default();
        for _ in 0..SCHEMA_FETCH_ATTEMPTS {
            assert!(state.should_fetch_schema());
        }
        assert!(!state.should_fetch_schema());
        assert_eq!(state.console.len(), 1);
        assert!(state.console[0].error);
        // The complaint is not repeated on every poll.
        assert!(!state.should_fetch_schema());
        assert_eq!(state.console.len(), 1);
    }

    /// A schema that arrived stops the retries for good.
    #[test]
    fn a_received_schema_stops_the_retries() {
        let mut state = EditorState::default();
        assert!(state.should_fetch_schema());
        let schema: SchemaSnapshot = serde_json::from_value(json!({
            "version": 7,
            "components": [{"name": "Transform", "type_name": "TransformDesc",
                            "fields": [], "variants": []}],
            "sequence": 1
        }))
        .unwrap();
        state.apply_schema(schema);
        assert!(!state.should_fetch_schema());
        assert!(state.console.is_empty());
    }

    #[test]
    fn schema_is_kept_per_content_version() {
        let mut state = EditorState::default();
        // The backend placeholder carries no vocabulary to render.
        let placeholder: SchemaSnapshot =
            serde_json::from_value(json!({"version": 0, "components": [], "sequence": 0})).unwrap();
        state.apply_schema(placeholder);
        assert!(state.schema.is_none());

        let schema: SchemaSnapshot = serde_json::from_value(json!({
            "version": 7,
            "components": [{"name": "Transform", "type_name": "TransformDesc",
                            "fields": [], "variants": []}],
            "sequence": 1
        }))
        .unwrap();
        state.apply_schema(schema.clone());
        assert_eq!(state.schema.as_ref().map(|s| s.version), Some(7));
        let transform = state
            .schema
            .as_ref()
            .unwrap()
            .component("Transform")
            .expect("transform row");
        assert!(transform.variants.is_empty());
        assert!(!transform.variants.iter().any(|v| v.name == "Dielectric"));

        // A new content version replaces the old schema.
        let mut newer = schema.clone();
        newer.version = 8;
        state.apply_schema(newer);
        assert_eq!(state.schema.as_ref().map(|s| s.version), Some(8));
    }

    #[test]
    fn bake_dialog_closes_during_flight_without_cancelling_tracking() {
        let mut state = EditorState::default();
        assert!(!state.bake_open);
        assert!(!state.bake_busy);
        assert!(state.bake_outcome.is_none());

        state.open_bake();
        assert!(state.bake_open);
        state.bake_outcome = Some(Err("old".into()));
        state.open_bake();
        assert_eq!(state.bake_outcome, None);

        state.bake_busy = true;
        state.close_bake();
        assert!(!state.bake_open, "user can always close the dialog");
        assert!(
            state.bake_busy,
            "closing the dialog does not cancel tracking"
        );

        // Completion arriving after close finishes the request and is logged.
        let baked: Vec<EventRecord> = serde_json::from_value(json!([{
            "sequence": 1,
            "CustomEvent": {
                "cmd_type": "scene_baked",
                "json_data": {"target": "editor/a.baked.ron", "entity_count": 3}
            }
        }]))
        .unwrap();
        state.apply_events(baked);
        assert!(!state.bake_busy);
        assert!(state.bake_outcome.is_some());
    }

    #[test]
    fn bake_completion_never_double_logs_and_ignores_unrelated_events() {
        let mut state = EditorState::default();
        state.open_bake();
        state.bake_busy = true;

        // Both events the backend emits for one failed bake: custom `error` first,
        // then `CommandCompleted { success: false }`.
        let failed: Vec<EventRecord> = serde_json::from_value(json!([
            {
                "sequence": 1,
                "CustomEvent": {
                    "cmd_type": "error",
                    "json_data": {"command": BAKE_SCENE_COMMAND, "message": "target exists"}
                }
            },
            {
                "sequence": 2,
                "CommandCompleted": {
                    "request_id": 7,
                    "command": BAKE_SCENE_COMMAND,
                    "success": false,
                    "error": "target exists"
                }
            }
        ]))
        .unwrap();
        state.apply_events(failed);
        let bake_errors = state
            .console
            .iter()
            .filter(|line| line.error && line.message.contains("target exists"))
            .count();
        assert_eq!(
            bake_errors, 1,
            "bake failure logged once: {:?}",
            state.console
        );
        assert!(!state.bake_busy);

        // An external bake result from another client does not overwrite outcome.
        state.begin_bake("editor/mine.baked.ron".into());
        let before = state.bake_outcome.clone();
        let external: Vec<EventRecord> = serde_json::from_value(json!([{
            "sequence": 3,
            "CustomEvent": {
                "cmd_type": "scene_baked",
                "json_data": {"target": "editor/external.baked.ron", "entity_count": 1}
            }
        }]))
        .unwrap();
        state.apply_events(external);
        assert!(
            state.bake_busy,
            "unrelated scene_baked must not finish an active bake"
        );
        assert_eq!(state.bake_outcome, before);

        // Completion for the exact pending target finishes the request.
        let own: Vec<EventRecord> = serde_json::from_value(json!([{
            "sequence": 4,
            "CustomEvent": {
                "cmd_type": "scene_baked",
                "json_data": {"target": "editor/mine.baked.ron", "entity_count": 2}
            }
        }]))
        .unwrap();
        state.apply_events(own);
        assert!(!state.bake_busy);
        assert!(state.bake_outcome.as_ref().is_some_and(Result::is_ok));
    }

    #[test]
    fn bake_busy_is_released_when_completion_arrives_without_custom_error() {
        let mut state = EditorState {
            bake_open: true,
            ..EditorState::default()
        };
        state.begin_bake("editor/mine.baked.ron".into());
        let completed: Vec<EventRecord> = serde_json::from_value(json!([{
            "sequence": 10,
            "CommandCompleted": {
                "request_id": 8,
                "command": BAKE_SCENE_COMMAND,
                "success": false,
                "error": "validation failed before custom event"
            }
        }]))
        .unwrap();
        assert!(!state.apply_events(completed));
        assert!(!state.bake_busy);
        assert!(state.bake_outcome.as_ref().is_some_and(Result::is_err));
    }

    #[test]
    fn bake_events_report_success_and_error_in_console_and_dialog() {
        let mut state = EditorState::default();
        state.open_bake();
        state.bake_busy = true;
        let baked: Vec<EventRecord> = serde_json::from_value(json!([{
            "sequence": 1,
            "CustomEvent": {
                "cmd_type": "scene_baked",
                "json_data": {
                    "path": "editor/scene.ron",
                    "target": "editor/scene.baked.ron",
                    "entity_count": 7
                }
            }
        }]))
        .unwrap();
        assert!(!state.apply_events(baked));
        assert!(!state.bake_busy);
        let ok = state.bake_outcome.clone().expect("success outcome");
        let ok = ok.expect("bake succeeded");
        assert!(
            ok.contains("editor/scene.baked.ron") && ok.contains('7'),
            "{ok}"
        );
        assert_eq!(state.console.last().map(|l| &l.message), Some(&ok));
        assert!(!state.console.last().unwrap().error);

        state.bake_busy = true;
        let unrelated: Vec<EventRecord> = serde_json::from_value(json!([{
            "sequence": 2,
            "CustomEvent": {
                "cmd_type": "error",
                "json_data": {"command": "save_scene", "message": "denied"}
            }
        }]))
        .unwrap();
        assert!(!state.apply_events(unrelated));
        assert!(
            state.bake_busy,
            "unrelated command errors do not finish a bake"
        );

        let failed: Vec<EventRecord> = serde_json::from_value(json!([{
            "sequence": 3,
            "CustomEvent": {
                "cmd_type": "error",
                "json_data": {
                    "command": BAKE_SCENE_COMMAND,
                    "message": "bake target editor/scene.baked.ron exists; pass overwrite: true to replace it"
                }
            }
        }]))
        .unwrap();
        assert!(!state.apply_events(failed));
        assert!(!state.bake_busy);
        let err = state
            .bake_outcome
            .clone()
            .expect("error outcome")
            .unwrap_err();
        assert!(err.contains("exists") && err.contains("overwrite"), "{err}");
        let last = state.console.last().unwrap();
        assert!(last.error && last.message.contains("bake_scene"));
    }
}
