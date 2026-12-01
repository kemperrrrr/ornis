//! `/api/events` records: externally-tagged engine events plus the replay
//! sequence the client cursor advances over.

use crate::command::EditorCommand;
use crate::ids::{EventSeq, RequestId};
use crate::names::ComponentName;
use serde_json::Value;

/// One engine event in its canonical externally-tagged wire form
/// (`{"CommandCompleted": {…}}`, …). `json_data` arrives as parsed JSON
/// (the backend parses the engine's string payload, falling back to a
/// plain string when it is not JSON).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum WireEvent {
    /// A new entity was spawned.
    EntityCreated {
        /// Id of the created entity.
        entity_id: u32,
    },
    /// An entity was destroyed.
    EntityDestroyed {
        /// Id of the destroyed entity.
        entity_id: u32,
    },
    /// A `set_component` edit was applied; `json_data` echoes the payload.
    ComponentUpdated {
        /// Id of the edited entity.
        entity_id: u32,
        /// Registry name of the component.
        type_name: ComponentName,
        /// Applied component JSON.
        json_data: Value,
    },
    /// Domain event (`scene_saved`, `scene_loaded`, `scene`, `status`,
    /// `mode_changed`, `error`, …) with a JSON payload.
    CustomEvent {
        /// Event tag mirroring the originating command type.
        cmd_type: EditorCommand,
        /// Event payload.
        json_data: Value,
    },
    /// Completion result correlated with a transport request id.
    CommandCompleted {
        /// Request id from the command envelope.
        request_id: RequestId,
        /// Normalized command name.
        command: EditorCommand,
        /// Whether the engine completed the command successfully.
        success: bool,
        /// Human-readable failure reason, if `success` is false.
        #[serde(default)]
        error: Option<String>,
    },
    /// The bounded event history no longer contains everything after the
    /// client's cursor; the client must resync from snapshots.
    EventGap {
        /// Cursor supplied by the client before the gap was detected.
        after: EventSeq,
        /// Earliest event sequence still retained by the server.
        oldest: EventSeq,
    },
}

/// One `/api/events` array entry: the event object with a `sequence`
/// sibling field (the replay cursor).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct EventRecord {
    /// Server-assigned replay sequence.
    pub sequence: EventSeq,
    /// The event itself, externally tagged on the same object.
    #[serde(flatten)]
    pub event: WireEvent,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_round_trip_with_sequence_sibling() {
        let record = EventRecord {
            sequence: EventSeq::new(7),
            event: WireEvent::CommandCompleted {
                request_id: RequestId::new(3),
                command: EditorCommand::SetComponent,
                success: false,
                error: Some("entity 1 not found".into()),
            },
        };
        let json = serde_json::to_value(&record).unwrap();
        assert_eq!(json["sequence"], 7);
        assert_eq!(json["CommandCompleted"]["request_id"], 3);
        assert_eq!(json["CommandCompleted"]["command"], "set_component");
        assert_eq!(json["CommandCompleted"]["success"], false);
        let back: EventRecord = serde_json::from_value(json).unwrap();
        assert_eq!(back, record);
    }

    #[test]
    fn custom_events_keep_unknown_tags_and_parsed_payloads() {
        let record: EventRecord = serde_json::from_value(serde_json::json!({
            "sequence": 12,
            "CustomEvent": {"cmd_type": "scene_loaded", "json_data": {"path": "assets/x.ron", "entity_count": 5, "version": 2}}
        }))
        .expect("custom event parses");
        let WireEvent::CustomEvent {
            cmd_type,
            json_data,
        } = &record.event
        else {
            panic!("expected CustomEvent");
        };
        assert_eq!(cmd_type.as_str(), "scene_loaded");
        assert_eq!(json_data["entity_count"], 5);
        // Non-JSON engine payloads arrive as plain strings.
        let plain: EventRecord = serde_json::from_value(serde_json::json!({
            "sequence": 13,
            "CustomEvent": {"cmd_type": "error", "json_data": "raw text"}
        }))
        .expect("string payload parses");
        let WireEvent::CustomEvent { json_data, .. } = &plain.event else {
            panic!("expected CustomEvent");
        };
        assert_eq!(json_data, "raw text");
    }

    #[test]
    fn gap_and_entity_events_parse() {
        let gap: EventRecord = serde_json::from_value(serde_json::json!({
            "sequence": 4, "EventGap": {"after": 0, "oldest": 5}
        }))
        .expect("gap parses");
        assert!(matches!(gap.event, WireEvent::EventGap { .. }));
        let created: EventRecord = serde_json::from_value(serde_json::json!({
            "sequence": 5, "EntityCreated": {"entity_id": 9}
        }))
        .expect("created parses");
        assert!(matches!(
            created.event,
            WireEvent::EntityCreated { entity_id: 9 }
        ));
        // Successful completions may omit `error` entirely.
        let done: EventRecord = serde_json::from_value(serde_json::json!({
            "sequence": 6,
            "CommandCompleted": {"request_id": 1, "command": "create_entity", "success": true}
        }))
        .expect("completion without error parses");
        let WireEvent::CommandCompleted { error, .. } = &done.event else {
            panic!("expected CommandCompleted");
        };
        assert_eq!(*error, None);
    }
}
