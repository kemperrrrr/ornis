//! Bake-scene dialog and `bake_scene` command request helpers.
//!
//! Both the top-row button and the palette `bake` command open the same
//! Dioxus dialog (no `window.prompt`). `POST /api/command` only acknowledges
//! queueing, so the dialog stays busy until the engine's `scene_baked` or
//! `error` custom event arrives (`EditorState::apply_events` records both).

use dioxus::prelude::*;
use editor_protocol::EditorCommand;
use serde_json::{Value, json};
use wasm_bindgen_futures::spawn_local;

use crate::state::{BAKE_SCENE_COMMAND, Store};

/// Source path the backend assumes when `path` is omitted or empty.
const DEFAULT_SOURCE: &str = "editor/scene.ron";
/// Sandbox subdirectory for fallback bake targets (`editor/` is sandboxed).
const FALLBACK_DIR: &str = "editor";
/// Output stem when the scene filename has no usable stem.
const FALLBACK_STEM: &str = "scene";

/// Default bake output next to the current scene (`foo.ron` → `foo.baked.ron`).
///
/// Any file extension (`ron` in any case, `glb`, `gltf`, …) is replaced with
/// `.baked.ron`. A missing or bare filename uses `editor/` so the default
/// always lands inside the backend scene sandbox (`assets/` or `editor/`).
fn default_bake_target(scene_path: Option<&str>) -> String {
    let normalized = scene_path.unwrap_or("").trim().replace('\\', "/");
    let (dir, name) = match normalized.rsplit_once('/') {
        Some((dir, name)) if !dir.is_empty() && !name.is_empty() => (dir, name),
        _ => (
            FALLBACK_DIR,
            normalized.rsplit('/').next().unwrap_or(&normalized),
        ),
    };
    let stem = match name.rsplit_once('.') {
        Some((stem, _)) => stem,
        None => name,
    };
    let stem = if stem.is_empty() { FALLBACK_STEM } else { stem };
    format!("{dir}/{stem}.baked.ron")
}

/// Validates user input and builds the `bake_scene` data (`path`, `target`, `overwrite`).
fn bake_payload(scene_path: Option<&str>, target: &str, overwrite: bool) -> Result<Value, String> {
    let target = target.trim();
    if target.is_empty() {
        return Err("'target': bake target path must not be empty".to_owned());
    }
    let source = scene_path
        .map(str::trim)
        .filter(|path| !path.is_empty())
        .unwrap_or(DEFAULT_SOURCE);
    if target == source {
        return Err(format!(
            "bake target {target} is the source scene; choose another target"
        ));
    }
    Ok(json!({ "path": source, "target": target, "overwrite": overwrite }))
}

/// Typed command tag of the bake request (`EditorCommand::Custom("bake_scene")`).
fn bake_command() -> EditorCommand {
    EditorCommand::from(BAKE_SCENE_COMMAND)
}

/// Validates `target` and posts `bake_scene` from the dialog.
///
/// Invalid input never leaves the browser and is shown inline in the dialog.
/// Once queued, `bake_busy` stays set until the completion event arrives; a
/// failed HTTP post/queue resets it immediately.
pub fn bake_scene_spawn(mut store: Store, target: String, overwrite: bool) {
    let source = store.read().scene_path.clone();
    let payload = match bake_payload(source.as_deref(), &target, overwrite) {
        Ok(payload) => payload,
        Err(error) => {
            store.write().bake_outcome = Some(Err(error));
            return;
        }
    };
    let target = payload["target"].as_str().unwrap_or_default().to_owned();
    store.write().begin_bake(target);
    spawn_local(async move {
        let id = store.write().next_request_id();
        if let Err(error) = crate::transport::send_command(bake_command(), id, payload).await {
            let mut state = store.write();
            state.bake_busy = false;
            state.bake_target = None;
            state.bake_outcome = Some(Err(error.clone()));
            state.log(format!("bake_scene failed: {error}"), true);
        }
    });
}

/// Modal form for the bake output path and the `overwrite` flag.
#[component]
pub fn BakeDialog() -> Element {
    let mut store = use_context::<Store>();
    let mut target = use_signal(|| default_bake_target(store.read().scene_path.as_deref()));
    let mut overwrite = use_signal(|| false);

    let state = store.read();
    let busy = state.bake_busy;
    let source = state
        .scene_path
        .clone()
        .unwrap_or_else(|| DEFAULT_SOURCE.to_owned());
    let status = match &state.bake_outcome {
        Some(Ok(message)) => Some(("bake-status ok", message.clone())),
        Some(Err(message)) => Some(("bake-status error", message.clone())),
        None => None,
    };
    drop(state);

    rsx! {
        div {
            class: "bake-backdrop",
            onclick: move |_| store.write().close_bake(),
        }
        div {
            class: "bake-dialog",
            role: "dialog",
            aria_modal: "true",
            aria_label: "Bake scene",
            h3 { "Bake Scene" }
            p { class: "bake-hint",
                "Writes a self-contained .ron of {source} read from disk (save unsaved edits first). Prefabs and Model references are expanded."
            }
            label { class: "bake-field",
                span { "Target path (under assets/ or editor/)" }
                input {
                    id: "bake-target",
                    r#type: "text",
                    value: "{target}",
                    disabled: busy,
                    aria_label: "Bake target path",
                    oninput: move |event| target.set(event.value()),
                    onkeydown: move |event| {
                        if event.key() == Key::Enter && !busy {
                            bake_scene_spawn(store, target(), overwrite());
                        }
                    },
                }
            }
            label { class: "bake-check",
                input {
                    id: "bake-overwrite",
                    r#type: "checkbox",
                    checked: overwrite(),
                    disabled: busy,
                    onchange: move |event| overwrite.set(event.checked()),
                }
                span { "Overwrite existing file (overwrite)" }
            }
            if let Some((class, message)) = status {
                p { class: "{class}", role: "status", "{message}" }
            }
            div { class: "bake-actions",
                button {
                    id: "bake-cancel",
                    r#type: "button",
                    title: if busy { "Close dialog; the queued bake keeps running and reports to the console" } else { "Close dialog" },
                    onclick: move |_| store.write().close_bake(),
                    if busy { "Close (runs in background)" } else { "Cancel" }
                }
                button {
                    id: "bake-confirm",
                    class: "primary",
                    r#type: "button",
                    disabled: busy,
                    onclick: move |_| bake_scene_spawn(store, target(), overwrite()),
                    if busy { "Baking…" } else { "Bake" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use editor_protocol::{CommandEnvelope, RequestId};
    use serde_json::json;

    use super::{bake_command, bake_payload, default_bake_target};

    #[test]
    fn default_target_follows_scene_path_and_stays_in_sandbox() {
        assert_eq!(
            default_bake_target(Some("assets/levels/main.ron")),
            "assets/levels/main.baked.ron"
        );
        assert_eq!(
            default_bake_target(Some("editor/scene.ron")),
            "editor/scene.baked.ron"
        );
        assert_eq!(
            default_bake_target(Some("assets/level.v2.RON")),
            "assets/level.v2.baked.ron"
        );
        // Bare filenames would resolve outside assets//editor without a prefix.
        assert_eq!(default_bake_target(Some("foo.ron")), "editor/foo.baked.ron");
        assert_eq!(default_bake_target(None), "editor/scene.baked.ron");
        assert_eq!(default_bake_target(Some("  ")), "editor/scene.baked.ron");
        assert_eq!(
            default_bake_target(Some("assets/.ron")),
            "assets/scene.baked.ron"
        );
        assert_eq!(
            default_bake_target(Some("assets/models/robot.glb")),
            "assets/models/robot.baked.ron"
        );
        assert_eq!(
            default_bake_target(Some("assets/models/robot.gltf")),
            "assets/models/robot.baked.ron"
        );
        assert_eq!(
            default_bake_target(Some("assets/a.b/mix.Ron")),
            "assets/a.b/mix.baked.ron"
        );
        assert_eq!(
            default_bake_target(Some("assets/noext")),
            "assets/noext.baked.ron"
        );
        assert_eq!(
            default_bake_target(Some("assets\\levels\\win.ron")),
            "assets/levels/win.baked.ron"
        );
    }

    #[test]
    fn payload_validates_target_and_builds_expected_keys() {
        assert_eq!(
            bake_payload(Some("editor/scene.ron"), "   ", true).unwrap_err(),
            "'target': bake target path must not be empty"
        );
        let same = bake_payload(Some("editor/scene.ron"), "editor/scene.ron", true)
            .expect_err("source cannot be overwritten by bake");
        assert!(same.contains("source"), "{same}");

        assert_eq!(
            bake_payload(Some("assets/level.ron"), "  assets/level.baked.ron  ", true).unwrap(),
            json!({
                "path": "assets/level.ron",
                "target": "assets/level.baked.ron",
                "overwrite": true
            })
        );
        assert_eq!(
            bake_payload(None, "editor/out.ron", false).unwrap(),
            json!({
                "path": "editor/scene.ron",
                "target": "editor/out.ron",
                "overwrite": false
            })
        );
    }

    #[test]
    fn bake_request_serializes_to_bake_scene_command_envelope() {
        let payload = bake_payload(Some("assets/level.ron"), "assets/level.baked.ron", false)
            .expect("valid payload");
        // Same envelope construction as `transport::send_command`.
        let envelope = CommandEnvelope {
            command: bake_command(),
            request_id: Some(RequestId::new(9)),
            data: payload,
        };
        let wire = serde_json::to_value(&envelope).expect("serialize envelope");
        assert_eq!(wire["type"], "bake_scene");
        assert_eq!(wire["data"]["path"], "assets/level.ron");
        assert_eq!(wire["data"]["target"], "assets/level.baked.ron");
        assert_eq!(wire["data"]["overwrite"], false);

        // Backend `post_command` reads `type` through `EditorCommand::from`
        // and dispatches custom commands by `as_str()`.
        let back: CommandEnvelope = serde_json::from_value(wire).expect("round-trip wire envelope");
        assert_eq!(back.command.as_str(), "bake_scene");
        assert_eq!(back.command, bake_command());
    }
}
