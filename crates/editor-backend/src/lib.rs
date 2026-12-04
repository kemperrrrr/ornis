#![warn(missing_docs)]
//! Editor backend for Ornis: the HTTP server that bridges the browser
//! editor (`editor/`) and the engine's ECS world.
//!
//! This crate holds the editor↔engine IPC channels (`ipc`) and the remote
//! HTTP/WebSocket server (`remote`) so both can be unit- and
//! integration-tested as a normal library (the `ornis` binary depends on it).
//! The serde wire types shared with the wasm frontend live in
//! `editor-protocol` and are re-exported through `ipc`.

pub mod files;
pub mod ipc;
/// HTTP server bridging the browser editor and the engine world.
pub mod remote;

// Re-export the common protocol types at the crate root for convenience.
pub use ipc::{
    BrowserInput, CommandName, ComponentName, EditorCommand, EventSeq, GameConnection, GameEvent,
    IpcChannel, RequestId, SetComponentError, SetComponentPayload, UiCommand,
};
pub use remote::RemoteEditor;
