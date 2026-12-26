//! `/api/command` envelope, typed command tags and the synchronous ack.

use crate::ids::RequestId;
use crate::names::{CommandName, ComponentName};

/// Typed `type`-tag vocabulary of the `/api/command` envelope
/// (`{"type": …, "data": …}`).
///
/// This is the `tag = "type"` side of the protocol: known commands are
/// first-class variants, anything else arrives as [`EditorCommand::Custom`]
/// so old and future JSON payloads keep parsing instead of rejecting the
/// whole post. Serializes as the plain tag string.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EditorCommand {
    /// Spawn a new entity with default components.
    CreateEntity,
    /// Despawn the entity with this id (any generation).
    DestroyEntity,
    /// List entities (`entity_list` event).
    ListEntities,
    /// Generic component upsert by registry name.
    SetComponent,
    /// Write one field of a component by its dotted path.
    SetField,
    /// Set or clear the authoritative viewport selection.
    Select,
    /// Persist the scene to disk.
    SaveScene,
    /// Load the scene from disk.
    LoadScene,
    /// Undo the last recorded scene mutation.
    Undo,
    /// Redo the last undone scene mutation.
    Redo,
    /// Browser input snapshot (WS / `POST /api/input`).
    Input,
    /// Connectivity probe.
    Ping,
    /// Forward-compat command/event tag.
    Custom(CommandName),
}

impl EditorCommand {
    /// Canonical tag string (`"create_entity"`, …, or the custom tag).
    pub fn as_str(&self) -> &str {
        match self {
            EditorCommand::CreateEntity => "create_entity",
            EditorCommand::DestroyEntity => "destroy_entity",
            EditorCommand::ListEntities => "list_entities",
            EditorCommand::SetComponent => "set_component",
            EditorCommand::SetField => "set_field",
            EditorCommand::Select => "select",
            EditorCommand::SaveScene => "save_scene",
            EditorCommand::LoadScene => "load_scene",
            EditorCommand::Undo => "undo",
            EditorCommand::Redo => "redo",
            EditorCommand::Input => "input",
            EditorCommand::Ping => "ping",
            EditorCommand::Custom(name) => name.as_str(),
        }
    }
}

impl std::fmt::Display for EditorCommand {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<&str> for EditorCommand {
    /// Maps known tags to variants; anything else becomes `Custom`
    /// (never fails, so unknown wire tags keep parsing).
    fn from(tag: &str) -> Self {
        match tag {
            "create_entity" => EditorCommand::CreateEntity,
            "destroy_entity" => EditorCommand::DestroyEntity,
            "list_entities" => EditorCommand::ListEntities,
            "set_component" => EditorCommand::SetComponent,
            "set_field" => EditorCommand::SetField,
            "select" => EditorCommand::Select,
            "save_scene" => EditorCommand::SaveScene,
            "load_scene" => EditorCommand::LoadScene,
            "undo" => EditorCommand::Undo,
            "redo" => EditorCommand::Redo,
            "input" => EditorCommand::Input,
            "ping" => EditorCommand::Ping,
            other => EditorCommand::Custom(CommandName::from(other)),
        }
    }
}

impl From<String> for EditorCommand {
    fn from(tag: String) -> Self {
        Self::from(tag.as_str())
    }
}

impl From<&String> for EditorCommand {
    fn from(tag: &String) -> Self {
        Self::from(tag.as_str())
    }
}

impl PartialEq<&str> for EditorCommand {
    /// Compares against a plain tag (handler shorthand).
    fn eq(&self, other: &&str) -> bool {
        self.as_str() == *other
    }
}

impl serde::Serialize for EditorCommand {
    /// Encodes as the plain tag string.
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> serde::Deserialize<'de> for EditorCommand {
    /// Decodes from the plain tag string (unknown tags → `Custom`).
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(Self::from)
    }
}

/// Typed `set_component` wire payload
/// (`{"id": u32, "generation"?: u32, "component": name, "value": {…}}`).
///
/// Deserializes `id`/`generation` directly as `u32` (serde rejects
/// out-of-range numbers instead of truncating them). Field aliases accept
/// the in-process names (`entity_id`/`type_name`/`json_data`); old
/// `{"id","component","value"}` posts parse unchanged.
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
pub struct SetComponentPayload {
    /// Id of the entity to edit.
    #[serde(alias = "entity_id")]
    pub id: u32,
    /// `None` matches any alive generation.
    #[serde(default)]
    pub generation: Option<u32>,
    /// Registry name of the component.
    #[serde(alias = "type_name")]
    pub component: ComponentName,
    /// serde-canonical JSON of the whole component (full replace).
    #[serde(alias = "json_data")]
    pub value: serde_json::Value,
}

/// Rejection of a [`SetComponentPayload`] validation.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SetComponentError {
    /// The component name is empty (no registry entry can match it).
    #[error("component name is empty")]
    EmptyComponent,
}

/// Typed `set_field` wire payload
/// (`{"id": u32, "generation"?: u32, "component": name, "path": "…", "value": …}`).
///
/// The granular counterpart of [`SetComponentPayload`]: it writes one
/// addressable value inside a component instead of replacing the whole
/// component. `path` is the dotted address of the value in the
/// serde-canonical JSON form (`translation`, `Dielectric.base_color`); the
/// engine validates it against the live registry.
///
/// Deserializes `id`/`generation` directly as `u32` (serde rejects
/// out-of-range numbers instead of truncating them).
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
pub struct SetFieldPayload {
    /// Id of the entity to edit.
    #[serde(alias = "entity_id")]
    pub id: u32,
    /// `None` matches any alive generation.
    #[serde(default)]
    pub generation: Option<u32>,
    /// Registry name of the component.
    #[serde(alias = "type_name")]
    pub component: ComponentName,
    /// Dotted path of the value inside the component's canonical JSON.
    pub path: String,
    /// New value of the field.
    pub value: serde_json::Value,
}

/// Rejection of a [`SetFieldPayload`] validation.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SetFieldError {
    /// The component name is empty (no registry entry can match it).
    #[error("component name is empty")]
    EmptyComponent,
    /// The field path is empty (it addresses the component root, not a
    /// field).
    #[error("field path is empty")]
    EmptyPath,
}

/// Typed `select` wire payload (`{"id"?: u32, "generation"?: u32}`).
///
/// An absent `id` clears the selection; `generation` is only meaningful
/// together with an id and is rejected on its own. Deserializes `id` as
/// `u32` so out-of-range numbers are rejected instead of truncated.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct SelectPayload {
    /// Id to select; `None` clears the selection.
    #[serde(default, alias = "entity_id")]
    pub id: Option<u32>,
    /// `None` matches any alive generation.
    #[serde(default)]
    pub generation: Option<u32>,
}

/// Rejection of a [`SelectPayload`] validation.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SelectError {
    /// A generation without an id cannot resolve to an entity.
    #[error("generation requires an id")]
    GenerationWithoutId,
}

/// Request envelope posted to `/api/command`:
/// `{"type": tag, "request_id"?: number, "data": {…}}`.
///
/// The frontend builds it with serde instead of hand-assembled JSON; the
/// backend keeps its own finer-grained parser for ack errors, and this
/// type pins the shared shape for tests and clients.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CommandEnvelope {
    /// Command tag (`type` on the wire).
    #[serde(rename = "type")]
    pub command: EditorCommand,
    /// Client-assigned correlation id; the server allocates one when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<RequestId>,
    /// Command payload object.
    #[serde(default)]
    pub data: serde_json::Value,
}

/// Synchronous acknowledgement for one accepted or rejected HTTP command.
/// The engine may complete the command later; `accepted` only means that the
/// message was validated and queued successfully.
///
/// Serializes with the backend's historical field order
/// (`accepted`, `request_id`, optional `error`); a missing `error` is
/// omitted, never `null`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CommandAck {
    /// Whether the command was validated and queued.
    pub accepted: bool,
    /// Correlation id echoed from the request (or server-allocated).
    pub request_id: RequestId,
    /// Rejection reason; absent on success.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editor_command_tags_round_trip_and_keep_unknown_tags() {
        for (tag, command) in [
            ("create_entity", EditorCommand::CreateEntity),
            ("set_component", EditorCommand::SetComponent),
            ("undo", EditorCommand::Undo),
            ("redo", EditorCommand::Redo),
            ("ping", EditorCommand::Ping),
        ] {
            assert_eq!(EditorCommand::from(tag), command);
            assert_eq!(command.as_str(), tag);
            assert_eq!(serde_json::to_string(&command).unwrap(), format!("{tag:?}"));
        }
        let custom = EditorCommand::from("frobnicate");
        assert!(matches!(custom, EditorCommand::Custom(_)));
        assert_eq!(custom.as_str(), "frobnicate");
        assert_eq!(
            EditorCommand::from("status".to_string()),
            EditorCommand::Custom(CommandName::from("status"))
        );
    }

    #[test]
    fn set_component_payload_parses_without_truncation() {
        let payload: SetComponentPayload = serde_json::from_value(serde_json::json!({
            "id": 7u64,
            "generation": 3u64,
            "component": "Transform",
            "value": {"x": 1.0}
        }))
        .expect("valid payload parses");
        assert_eq!(payload.id, 7);
        assert_eq!(payload.generation, Some(3));
        // Out-of-range integers are rejected at parse time, never wrapped.
        let overflow = serde_json::from_value::<SetComponentPayload>(serde_json::json!({
            "id": 4_294_967_296u64,
            "component": "T",
            "value": {}
        }));
        assert!(overflow.is_err(), "u32 overflow must not truncate");
        // In-process field aliases parse unchanged.
        let aliased: SetComponentPayload = serde_json::from_value(serde_json::json!({
            "entity_id": 1,
            "type_name": "Health",
            "json_data": {"hp": 100}
        }))
        .expect("aliases parse");
        assert_eq!(aliased.component, "Health");
    }

    #[test]
    fn select_payload_parses_clear_and_alias_forms() {
        let clear: SelectPayload = serde_json::from_str("{}").unwrap();
        assert_eq!(clear.id, None);
        assert_eq!(clear.generation, None);
        let aliased: SelectPayload =
            serde_json::from_str(r#"{"entity_id":5,"generation":2}"#).unwrap();
        assert_eq!(aliased.id, Some(5));
        assert_eq!(aliased.generation, Some(2));
        assert!(
            serde_json::from_value::<SelectPayload>(serde_json::json!({"id": 4_294_967_296u64}))
                .is_err()
        );
        assert_eq!(EditorCommand::from("select"), EditorCommand::Select);
        assert_eq!(EditorCommand::Select.as_str(), "select");
    }

    #[test]
    fn command_envelope_matches_the_wire_shape() {
        let envelope = CommandEnvelope {
            command: EditorCommand::SetComponent,
            request_id: Some(RequestId::new(4)),
            data: serde_json::json!({"id": 1, "component": "Name", "value": "x"}),
        };
        let json = serde_json::to_value(&envelope).unwrap();
        assert_eq!(json["type"], "set_component");
        assert_eq!(json["request_id"], 4);
        assert!(json["data"].is_object());
        let back: CommandEnvelope = serde_json::from_value(json).unwrap();
        assert_eq!(back, envelope);
        // Absent request_id / data stay optional on the wire.
        let minimal: CommandEnvelope = serde_json::from_str(r#"{"type":"ping"}"#).unwrap();
        assert_eq!(minimal.command, EditorCommand::Ping);
        assert_eq!(minimal.request_id, None);
        assert!(
            !serde_json::to_string(&minimal)
                .unwrap()
                .contains("request_id")
        );
    }

    #[test]
    fn set_field_payload_parses_without_truncation() {
        let payload: SetFieldPayload = serde_json::from_value(serde_json::json!({
            "id": 7u64,
            "generation": 3u64,
            "component": "Transform",
            "path": "translation",
            "value": [1.0, 2.0, 3.0]
        }))
        .expect("valid payload parses");
        assert_eq!(payload.id, 7);
        assert_eq!(payload.generation, Some(3));
        assert_eq!(payload.component.as_str(), "Transform");
        assert_eq!(payload.path, "translation");
        assert_eq!(payload.value, serde_json::json!([1.0, 2.0, 3.0]));

        // Out-of-range integers are rejected at parse time, never wrapped.
        let overflow = serde_json::from_value::<SetFieldPayload>(serde_json::json!({
            "id": 4_294_967_296u64, "component": "T", "path": "x", "value": 1
        }));
        assert!(overflow.is_err(), "u32 overflow must not truncate");

        // The tag round-trips as a plain string.
        assert_eq!(EditorCommand::SetField.as_str(), "set_field");
        assert_eq!(EditorCommand::from("set_field"), EditorCommand::SetField);
    }

    #[test]
    fn command_ack_omits_absent_error() {
        let ok = CommandAck {
            accepted: true,
            request_id: RequestId::new(9),
            error: None,
        };
        assert_eq!(
            serde_json::to_string(&ok).unwrap(),
            r#"{"accepted":true,"request_id":9}"#
        );
        let rejected = CommandAck {
            accepted: false,
            request_id: RequestId::new(9),
            error: Some("bad".into()),
        };
        let json = serde_json::to_value(&rejected).unwrap();
        assert_eq!(json["error"], "bad");
        let back: CommandAck = serde_json::from_value(json).unwrap();
        assert_eq!(back, rejected);
    }
}
