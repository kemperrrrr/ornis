//! Scene and project actions shared by the toolbar, palette and shortcuts.
//!
//! Async halves of the legacy `openScene`/`saveScene`/`newEmptyProject`
//! flows: await the command ack, then update the project identity and
//! refresh the snapshots. Failures land in the console.

use dioxus::prelude::*;
use editor_protocol::EditorCommand;
use serde_json::{Value, json};
use wasm_bindgen_futures::spawn_local;

use crate::state::{Store, refresh_all, remember_project};
use crate::transport;

/// Awaits one command ack; failures are logged (legacy `sendCommand.catch`).
async fn command(mut store: Store, command: EditorCommand, data: Value) -> Result<(), String> {
    let id = store.write().next_request_id();
    let tag = command.as_str().to_owned();
    match transport::send_command(command, id, data).await {
        Ok(_) => Ok(()),
        Err(error) => {
            store.write().log(format!("{tag} failed: {error}"), true);
            Err(error)
        }
    }
}

/// Loads a scene asset and adopts its project identity.
pub async fn open_scene(mut store: Store, path: &str, name: Option<String>) {
    if path.is_empty() {
        return;
    }
    if command(store, EditorCommand::LoadScene, json!({ "path": path }))
        .await
        .is_err()
    {
        return;
    }
    let base = path.rsplit('/').next().unwrap_or(path);
    let fallback = match base.rsplit_once('.') {
        Some((stem, ext))
            if matches!(ext.to_ascii_lowercase().as_str(), "ron" | "glb" | "gltf") =>
        {
            stem
        }
        _ => base,
    }
    .to_owned();
    store
        .write()
        .set_project(&name.unwrap_or(fallback), Some(path.to_owned()));
    refresh_all(store);
}

/// `⌘O`: asks for an asset path, then loads it.
pub fn prompt_open_scene(store: Store) {
    let Some(path) = prompt("Scene asset path (.ron, .glb, .gltf):", "editor/scene.ron") else {
        return;
    };
    let path = path.trim().to_owned();
    if path.is_empty() {
        return;
    }
    spawn_local(async move { open_scene(store, &path, None).await });
}

/// Saves to the current scene path; a fresh project asks where to write.
pub async fn save_scene(mut store: Store) {
    let path = match store.read().scene_path.clone() {
        Some(path) => path,
        None => {
            let Some(path) = prompt(
                "Save scene as (under assets/ or editor/):",
                "assets/untitled.ron",
            ) else {
                return;
            };
            let path = path.trim().to_owned();
            if path.is_empty() {
                return;
            }
            path
        }
    };
    if command(store, EditorCommand::SaveScene, json!({ "path": path }))
        .await
        .is_err()
    {
        return;
    }
    let version = store
        .read()
        .scene
        .as_ref()
        .map(|scene| scene.version.to_string())
        .unwrap_or_else(|| "?".into());
    let mut state = store.write();
    state.scene_path = Some(path.clone());
    let name = state.project_name.clone();
    drop(state);
    remember_project(&name, Some(&path));
    store
        .write()
        .log(format!("scene saved to {path} (v{version})"), false);
}

/// `⌘S`.
pub fn save_scene_spawn(store: Store) {
    spawn_local(async move { save_scene(store).await });
}

/// Loads the empty template as a new untitled project; the first save asks
/// for a path instead of overwriting the template.
pub fn new_empty_project(mut store: Store) {
    spawn_local(async move {
        open_scene(store, "assets/templates/empty.ron", Some("untitled".into())).await;
        let mut state = store.write();
        state.scene_path = None;
        let name = state.project_name.clone();
        drop(state);
        remember_project(&name, None);
        store.write().log("new empty project — ⌘S to save", false);
    });
}

/// Deletes the selected entity (inspector button / palette `delete`).
pub fn delete_selected(mut store: Store) {
    let entity = store.read().selected_entity().cloned();
    let Some(entity) = entity else { return };
    store.write().select(None);
    spawn_local(async move {
        if command(
            store,
            EditorCommand::DestroyEntity,
            json!({"id": entity.id, "generation": entity.generation}),
        )
        .await
        .is_ok()
        {
            refresh_all(store);
        }
    });
}

/// Undoes the last recorded scene mutation (`Ctrl/⌘+Z`).
///
/// Silent no-op outside Edit or with an empty undo stack: a shortcut must
/// not send a command the engine would ignore and trigger a refresh.
pub fn undo(store: Store) {
    {
        let state = store.read();
        if state.mode != crate::state::EditorMode::Edit || !state.can_undo() {
            return;
        }
    }
    // The refresh is driven by the engine's `history_applied` event once the
    // step is actually applied; refreshing right after the HTTP ACK would
    // race the command thread and read the pre-undo snapshot.
    crate::state::send_command(store, EditorCommand::Undo, json!({}), false);
}

/// Redoes the last undone scene mutation (`Ctrl/⌘+Shift+Z` / `Ctrl+Y`).
///
/// Silent no-op outside Edit or with an empty redo stack.
pub fn redo(store: Store) {
    {
        let state = store.read();
        if state.mode != crate::state::EditorMode::Edit || !state.can_redo() {
            return;
        }
    }
    crate::state::send_command(store, EditorCommand::Redo, json!({}), false);
}

/// F5: play from edit, stop otherwise.
pub fn toggle_play(store: Store) {
    let playing = store.read().mode != crate::state::EditorMode::Edit;
    let tag = if playing { "stop" } else { "play" };
    crate::state::send_command(store, EditorCommand::Custom(tag.into()), json!({}), true);
}

/// Shift+F5: pause while playing, resume while paused.
pub fn toggle_pause(store: Store) {
    let tag = match store.read().mode {
        crate::state::EditorMode::Play => "pause",
        crate::state::EditorMode::Paused => "play",
        crate::state::EditorMode::Edit => return,
    };
    crate::state::send_command(store, EditorCommand::Custom(tag.into()), json!({}), true);
}

/// `window.prompt`, trimmed of the cancel case (`None`).
fn prompt(message: &str, default: &str) -> Option<String> {
    web_sys::window()?
        .prompt_with_message_and_default(message, default)
        .ok()
        .flatten()
}
