//! `/api/scene` and `/api/status` snapshot mirrors.
//!
//! Deserialize side of the contract the engine publishes
//! (`ornis_app::session`: `scene_json` / `status_json`) and the backend
//! caches with a transport `sequence`. Component payloads stay generic
//! (`registry name → serde-canonical JSON`): the editor UI renders any
//! component, while the renderer's typed mirror lives in `ornis-wasm`.

use serde_json::{Map, Value};

/// Editor marks projection of an entity (`editor` field): viewport chrome
/// and selection state, not scene content.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct EditorMarks {
    /// Viewport chrome (gizmo handles): replicated, never saved or listed.
    #[serde(default)]
    pub editor_only: bool,
    /// The authoritative world has this entity selected.
    #[serde(default)]
    pub selected: bool,
    /// The replica pointer hovers this entity.
    #[serde(default)]
    pub hovered: bool,
}

/// One entity row of the scene snapshot.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct EntitySnapshot {
    /// Entity id (slot).
    pub id: u32,
    /// Entity generation; pairs with `id` as the stable selection key.
    pub generation: u32,
    /// Registry name → serde-canonical component JSON. A reduced snapshot
    /// (no live world yet) may omit the map entirely.
    #[serde(default)]
    pub components: Map<String, Value>,
    /// Live id of the parent entity, when this entity has a `ChildOf` link.
    /// The UI builds the hierarchy tree from these links; snapshots taken
    /// before hierarchy support (or reduced fixtures) omit the field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<u32>,
    /// True when the entity was expanded from a reference (`Model`, nested
    /// scene) and is not persisted: the inspector keeps it read-only because
    /// edits would be lost on the next save/load.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub instance_member: bool,
    /// Editor marks; absent on reduced snapshots.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub editor: Option<EditorMarks>,
}

impl EntitySnapshot {
    /// Stable selection key (`"id:generation"`), shared by tree and tabs.
    pub fn key(&self) -> String {
        format!("{}:{}", self.id, self.generation)
    }

    /// Display name: the `Name` component when present and non-empty.
    pub fn name(&self) -> Option<&str> {
        self.components
            .get("Name")
            .and_then(Value::as_str)
            .filter(|name| !name.is_empty())
    }

    /// Tree/inspector label: the name or an id/generation fallback.
    pub fn label(&self) -> String {
        match self.name() {
            Some(name) => name.to_owned(),
            None => format!("Entity {} (gen {})", self.id, self.generation),
        }
    }
}

/// Root object of `GET /api/scene`. `version` is the authoritative scene
/// version; `sequence` is independent transport metadata used to reject
/// out-of-order replies.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SceneSnapshot {
    /// Authoritative scene version (bumped on every mutation).
    #[serde(default)]
    pub version: u64,
    /// Number of live entities (including editor chrome).
    #[serde(default)]
    pub entity_count: usize,
    /// Entity rows; empty until the engine publishes a live world.
    #[serde(default)]
    pub entities: Vec<EntitySnapshot>,
    /// Environment lights (serde form of the render light descriptions).
    #[serde(default)]
    pub lights: Value,
    /// Environment camera; `null` is the documented "no live world yet"
    /// placeholder signal.
    #[serde(default)]
    pub camera: Option<Value>,
    /// Ambient light color.
    #[serde(default)]
    pub ambient: Value,
    /// Transport sequence assigned by the backend cache.
    #[serde(default)]
    pub sequence: u64,
    /// Whether the session has a scene mutation that can be undone.
    #[serde(default)]
    pub can_undo: bool,
    /// Whether the session has an undone mutation that can be redone.
    #[serde(default)]
    pub can_redo: bool,
}

impl SceneSnapshot {
    /// Finds an entity by its [`EntitySnapshot::key`].
    pub fn find(&self, key: &str) -> Option<&EntitySnapshot> {
        self.entities.iter().find(|entity| entity.key() == key)
    }

    /// The authoritatively selected entity, if any (first `editor.selected`
    /// row; editor chrome never carries the mark).
    pub fn selected_key(&self) -> Option<String> {
        self.entities
            .iter()
            .find(|entity| entity.editor.is_some_and(|marks| marks.selected))
            .map(EntitySnapshot::key)
    }
}

/// Root object of `GET /api/status`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StatusSnapshot {
    /// Number of live entities.
    #[serde(default)]
    pub entity_count: usize,
    /// Engine display name.
    #[serde(default)]
    pub name: String,
    /// Authoritative scene version.
    #[serde(default)]
    pub version: u64,
    /// Play/edit mode (`edit`, `play`, `paused`); absent on old servers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// File extensions the engine can import, without the leading dot and
    /// sorted; absent on servers that do not publish the list.
    #[serde(default)]
    pub formats: Vec<String>,
    /// Transport sequence assigned by the backend cache.
    #[serde(default)]
    pub sequence: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholder_scene_parses_as_empty() {
        // The backend's pre-world placeholder (see `EMPTY_SCENE`).
        let scene: SceneSnapshot = serde_json::from_str(
            r#"{"version":0,"entity_count":0,"entities":[],"lights":[],"camera":null,"ambient":null,"sequence":0}"#,
        )
        .expect("placeholder parses");
        assert!(scene.entities.is_empty());
        assert_eq!(scene.camera, None);
        assert_eq!(scene.selected_key(), None);
        // Old servers omit the history flags: they read as "nothing to undo".
        assert!(!scene.can_undo);
        assert!(!scene.can_redo);
    }

    #[test]
    fn scene_snapshot_carries_history_availability() {
        let scene: SceneSnapshot = serde_json::from_value(serde_json::json!({
            "version": 3, "entities": [], "sequence": 1,
            "can_undo": true, "can_redo": true
        }))
        .expect("history flags parse");
        assert_eq!(scene.selected_key(), None);
        assert!(scene.can_undo);
        assert!(scene.can_redo);
    }

    #[test]
    fn entity_rows_carry_components_and_marks() {
        let scene: SceneSnapshot = serde_json::from_value(serde_json::json!({
            "version": 5,
            "entity_count": 2,
            "entities": [
                {"id": 1, "generation": 0,
                 "components": {"Name": "hero", "Transform": {"translation": [0.0, 1.0, 0.0]}},
                 "editor": {"editor_only": false, "selected": true, "hovered": false}},
                {"id": 9, "generation": 2, "components": {},
                 "editor": {"editor_only": true, "selected": false, "hovered": false}}
            ],
            "lights": [], "camera": {}, "ambient": [0.1, 0.1, 0.1], "sequence": 12
        }))
        .expect("live snapshot parses");
        let hero = scene.find("1:0").expect("hero row");
        assert_eq!(hero.name(), Some("hero"));
        assert_eq!(hero.label(), "hero");
        assert_eq!(scene.selected_key().as_deref(), Some("1:0"));
        let chrome = scene.find("9:2").expect("chrome row");
        assert!(chrome.editor.is_some_and(|marks| marks.editor_only));
        assert_eq!(chrome.label(), "Entity 9 (gen 2)");
        assert_eq!(scene.sequence, 12);
    }

    #[test]
    fn entity_rows_carry_an_optional_parent() {
        let scene: SceneSnapshot = serde_json::from_value(serde_json::json!({
            "version": 1, "entities": [
                {"id": 1, "generation": 0, "parent": null},
                {"id": 2, "generation": 0, "parent": 1},
                {"id": 3, "generation": 0}
            ], "sequence": 1
        }))
        .expect("parent links parse");
        assert_eq!(scene.entities[0].parent, None);
        assert_eq!(scene.entities[1].parent, Some(1));
        // Old servers omit the field entirely.
        assert_eq!(scene.entities[2].parent, None);
        // Absent links stay off the wire.
        let json = serde_json::to_value(&scene.entities[0]).expect("serialize");
        assert!(json.get("parent").is_none());
    }

    #[test]
    fn reduced_rows_without_components_parse() {
        // No live world yet: rows may lack `components` entirely.
        let scene: SceneSnapshot = serde_json::from_value(serde_json::json!({
            "version": 0, "entities": [{"id": 3, "generation": 1}], "sequence": 1
        }))
        .expect("reduced snapshot parses");
        assert!(scene.entities[0].components.is_empty());
        assert_eq!(scene.entities[0].editor, None);
    }

    #[test]
    fn status_snapshot_parses_with_and_without_mode() {
        let status: StatusSnapshot = serde_json::from_str(
            r#"{"entity_count":5,"name":"Ornis Engine","version":7,"mode":"play","sequence":9}"#,
        )
        .expect("status parses");
        assert_eq!(status.mode.as_deref(), Some("play"));
        let old: StatusSnapshot = serde_json::from_str(
            r#"{"entity_count":0,"name":"Ornis Engine","version":0,"sequence":0}"#,
        )
        .expect("old status parses");
        assert_eq!(old.mode, None);
        // A server without the import list still parses: the formats are optional.
        assert!(old.formats.is_empty());
        let with_formats: StatusSnapshot = serde_json::from_str(
            r#"{"entity_count":1,"name":"Ornis Engine","version":1,"formats":["glb","ron"],"sequence":2}"#,
        )
        .expect("status with formats parses");
        assert_eq!(
            with_formats.formats,
            vec!["glb".to_string(), "ron".to_string()]
        );
    }
}
