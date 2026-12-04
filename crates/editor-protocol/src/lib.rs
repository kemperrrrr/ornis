#![warn(missing_docs)]
//! Shared serde wire types of the editor ↔ engine HTTP protocol.
//!
//! One definition for both sides of the transport: the native backend
//! (`editor-backend`, `POST /api/command` acks, `/api/events` records,
//! `/api/scene` / `/api/status` snapshots) and the wasm frontend
//! (`editor-web`). The crate is transport-free — no sockets, no channels,
//! no engine types — so it compiles unchanged on `wasm32-unknown-unknown`.
//!
//! The JSON shapes here are the contract pinned by
//! `editor-backend/tests/scene_contract.rs` and the `ornis-wasm`
//! `FULL_CONTRACT` golden; field names and tagging must not drift.

mod command;
mod event;
mod files;
mod ids;
mod names;
mod percent;
mod schema;
mod snapshot;

pub use command::{
    CommandAck, CommandEnvelope, EditorCommand, SelectError, SelectPayload, SetComponentError,
    SetComponentPayload, SetFieldError, SetFieldPayload,
};
pub use event::{EventRecord, WireEvent};
pub use files::{FileEntry, FileKind, FileListing};
pub use ids::{EventSeq, RequestId};
pub use names::{CommandName, ComponentName};
pub use percent::{decode_component, encode_component};
pub use schema::{ComponentSchema, EMPTY_SCHEMA, FieldSchema, SchemaSnapshot, VariantSchema};
pub use snapshot::{EditorMarks, EntitySnapshot, SceneSnapshot, StatusSnapshot};
