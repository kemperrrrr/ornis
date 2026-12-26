//! Top row (project, play transport, command palette) and viewport chrome
//! (mode buttons, gizmo tools, snap controls) around the embedded canvas.

use dioxus::prelude::*;
use editor_protocol::EditorCommand;
use serde_json::json;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use wasm_bindgen_futures::spawn_local;

use crate::editor::actions::{
    delete_selected, open_scene, redo, save_scene_spawn, toggle_pause, toggle_play, undo,
};
use crate::editor::icon::Icon;
use crate::state::{EditorMode, Store, send_command};
use crate::viewport;

/// Project identity, play/pause transport and the command palette.
#[component]
pub fn TopRow() -> Element {
    let mut store = use_context::<Store>();
    let state = store.read();
    let mode = state.mode;
    let project_name = state.project_name.clone();
    let hide_left = state.hide_left;
    drop(state);

    let playing = mode != EditorMode::Edit;
    let play_class = if playing { "playing" } else { "" };
    let pause_class = if mode == EditorMode::Paused {
        "active"
    } else {
        ""
    };
    let play_title = if playing { "Stop (F5)" } else { "Play (F5)" };
    let pause_title = if mode == EditorMode::Paused {
        "Resume (Shift+F5)"
    } else {
        "Pause (Shift+F5)"
    };
    let play_icon = if playing { "stop" } else { "play" };
    let mode_tag = mode.as_str();
    let mode_text = mode_tag.to_uppercase();

    rsx! {
        div { class: "top-row",
            if hide_left {
                button {
                    class: "ghost docked",
                    id: "toggle-left",
                    title: "Expand panel",
                    onclick: move |_| store.write().hide_left = false,
                    Icon { name: "dock-left" }
                }
            }
            div {
                class: "project",
                title: "Open the launcher",
                onclick: move |_| {
                    if let Some(window) = web_sys::window() {
                        let _ = window.location().set_href("/");
                    }
                },
                strong { "{project_name}" }
            }
            div { class: "palette-wrap",
                div { class: "transport", role: "toolbar", aria_label: "Play controls",
                    button {
                        id: "btn-play",
                        class: "{play_class}",
                        title: "{play_title}",
                        onclick: move |_| toggle_play(store),
                        Icon { name: play_icon }
                    }
                    button {
                        id: "btn-pause",
                        class: "{pause_class}",
                        title: "{pause_title}",
                        disabled: !playing,
                        onclick: move |_| toggle_pause(store),
                        Icon { name: "pause" }
                    }
                    span {
                        id: "mode-indicator",
                        class: "mode-indicator",
                        "data-mode": "{mode_tag}",
                        title: "Editor mode (F5 play/stop, Shift+F5 pause)",
                        "{mode_text}"
                    }
                }
                CommandPalette {}
            }
            TopRowActions {}
        }
    }
}

/// Right-side top-row actions: scene history, bake and the right-panel dock.
#[component]
fn TopRowActions() -> Element {
    let mut store = use_context::<Store>();
    let state = store.read();
    let hide_right = state.hide_right;
    let can_undo = state.can_undo();
    let can_redo = state.can_redo();
    drop(state);

    rsx! {
        div { class: "top-right-actions",
            button {
                class: "history-button",
                id: "btn-undo",
                title: "Undo (Ctrl/⌘+Z)",
                disabled: !can_undo,
                onclick: move |_| undo(store),
                "Undo"
            }
            button {
                class: "history-button",
                id: "btn-redo",
                title: "Redo (Ctrl/⌘+Shift+Z or Ctrl+Y)",
                disabled: !can_redo,
                onclick: move |_| redo(store),
                "Redo"
            }
            button {
                class: "bake-button",
                id: "btn-bake-scene",
                title: "Bake scene to a standalone .ron (bake_scene)",
                onclick: move |_| store.write().open_bake(),
                "Bake"
            }
            if hide_right {
                button {
                    class: "ghost docked",
                    id: "toggle-right",
                    title: "Expand panel",
                    onclick: move |_| store.write().hide_right = false,
                    Icon { name: "dock-right" }
                }
            }
        }
    }
}

/// The palette input; Enter runs one of the legacy text commands.
#[component]
fn CommandPalette() -> Element {
    let mut store = use_context::<Store>();
    let mut text = use_signal(String::new);

    rsx! {
        label { class: "search palette", title: "Command Palette (Ctrl/⌘+K) — save, reload, load <path>, bake, add, delete",
            Icon { name: "search" }
            input {
                id: "command-palette",
                r#type: "text",
                placeholder: "Command Palette",
                aria_label: "Command Palette",
                value: "{text}",
                oninput: move |event| text.set(event.value()),
                onkeydown: move |event| {
                    if event.key() != Key::Enter {
                        return;
                    }
                    let command = text().trim().to_owned();
                    text.set(String::new());
                    blur_palette();
                    if command.is_empty() {
                        return;
                    }
                    match command.as_str() {
                        "save" => save_scene_spawn(store),
                        "reload" => {
                            spawn_local(async move {
                                open_scene(store, "editor/scene.ron", None).await;
                            });
                        }
                        _ if command.starts_with("load ") => {
                            let path = command[5..].trim().to_owned();
                            spawn_local(async move { open_scene(store, &path, None).await });
                        }
                        "add" => {
                            send_command(store, EditorCommand::CreateEntity, json!({"name": "Entity"}), true);
                        }
                        "delete" => delete_selected(store),
                        "undo" => undo(store),
                        "redo" => redo(store),
                        "bake" | "bake_scene" => store.write().open_bake(),
                        _ => store.write().log(format!("unknown command: {command}"), true),
                    }
                },
            }
            kbd { "⌘K" }
        }
    }
}

/// Drops the palette focus after a command (legacy `blur()`).
fn blur_palette() {
    #[cfg(target_arch = "wasm32")]
    if let Some(input) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id("command-palette"))
        .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let _ = input.blur();
    }
}

/// The viewport panel: canvas plus the overlays `viewport.js` writes into,
/// and the Dioxus-owned mode/gizmo/snap toolbars.
///
/// The WebGPU notice is not created here. It is a static node in
/// `editor-v2/index.html` (the shell reads those ids from the file) and
/// `viewport.js` reparents it into `#viewport` once this chrome has mounted.
#[component]
pub fn ViewportChrome() -> Element {
    let mut store = use_context::<Store>();
    let mut mode_2d = use_signal(|| false);
    let mut tool = use_signal(|| "move".to_owned());
    let mut local_space = use_signal(|| false);
    let mut snap_on = use_signal(|| false);
    let mut snap_translate = use_signal(|| "0.5".to_owned());
    let mut snap_rotate = use_signal(|| "15".to_owned());
    let mut snap_scale = use_signal(|| "0.25".to_owned());
    let mut effective = use_signal(String::new);

    let mut push_snap = move || {
        let translate = snap_translate().parse::<f64>().unwrap_or(0.5);
        let rotate = snap_rotate().parse::<f64>().unwrap_or(15.0);
        let scale = snap_scale().parse::<f64>().unwrap_or(0.25);
        viewport::set_snap(snap_on(), translate, rotate, scale);
        effective.set(effective_rotate_label(&snap_rotate()));
    };

    // Boot re-applies the snap mirror; repaint the effective step and sync
    // the mode buttons from the applied replica state then. The subscriber
    // lives as long as the page (one editor root per load).
    use_hook(move || {
        let callback = Closure::new(move || {
            effective.set(effective_rotate_label(&snap_rotate()));
            mode_2d.set(viewport::mode() == "plane2d");
        });
        viewport::on_ready(&callback);
        callback.forget();
    });

    let active_tool = tool();
    let gizmo_class = |name: &str| {
        if active_tool == name {
            "gizmo active"
        } else {
            "gizmo"
        }
    };

    rsx! {
        div { class: "panel viewport-panel",
            div { class: "viewport", id: "viewport",
                canvas { id: "canvas", class: "viewport-canvas" }
                div { class: "plane-grid", id: "plane-grid", hidden: true }
                p { class: "viewport-native-hint", id: "viewport-native-hint", hidden: true }
                button {
                    class: "viewport-settings",
                    id: "btn-settings",
                    title: "Settings",
                    onclick: move |_| store.write().log("settings panel not wired yet", false),
                    Icon { name: "settings" }
                }
                div { class: "viewport-mode", role: "group", aria_label: "Viewport mode",
                    button {
                        id: "mode-3d",
                        class: if mode_2d() { "" } else { "active" },
                        aria_pressed: if mode_2d() { "false" } else { "true" },
                        onclick: move |_| {
                            mode_2d.set(false);
                            viewport::set_mode("perspective3d");
                        },
                        "3D"
                    }
                    button {
                        id: "mode-2d",
                        class: if mode_2d() { "active" } else { "" },
                        aria_pressed: if mode_2d() { "true" } else { "false" },
                        onclick: move |_| {
                            mode_2d.set(true);
                            viewport::set_mode("plane2d");
                        },
                        "2D"
                    }
                }
                div { class: "viewport-gizmos", role: "toolbar", aria_label: "Transform tools",
                    for (name, icon_name, title) in [
                        ("select", "hand-pointer", "Select"),
                        ("move", "transform-gizmo", "Move"),
                        ("rotate", "rotate-orbit", "Rotate"),
                        ("scale", "scale-gizmo", "Scale"),
                    ] {
                        button {
                            class: "{gizmo_class(name)}",
                            "data-tool": "{name}",
                            title: "{title}",
                            onclick: move |_| {
                                tool.set(name.to_owned());
                                viewport::set_gizmo_mode(name);
                                store.write().log(format!("gizmo: {name}"), false);
                            },
                            Icon { name: icon_name }
                        }
                    }
                    button {
                        class: if local_space() { "gizmo space active" } else { "gizmo space" },
                        id: "gizmo-space",
                        "data-space": if local_space() { "local" } else { "world" },
                        title: if local_space() { "Local space (click to switch)" } else { "World space (click to switch)" },
                        onclick: move |_| {
                            let local = !local_space();
                            local_space.set(local);
                            let space = if local { "local" } else { "world" };
                            viewport::set_gizmo_space(space);
                            store.write().log(format!("gizmo space: {space}"), false);
                        },
                        if local_space() { "L" } else { "W" }
                    }
                    span { class: "snap-controls", role: "group", aria_label: "Snap settings",
                        button {
                            class: if snap_on() { "gizmo snap-toggle active" } else { "gizmo snap-toggle" },
                            id: "snap-toggle",
                            aria_pressed: if snap_on() { "true" } else { "false" },
                            title: "Snap to step (click to enable)",
                            onclick: move |_| {
                                let enabled = !snap_on();
                                snap_on.set(enabled);
                                push_snap();
                                store.write().log(format!("snap: {}", if enabled { "on" } else { "off" }), false);
                            },
                            "⌗"
                        }
                        input {
                            id: "snap-translate",
                            class: "snap-step",
                            r#type: "number",
                            min: "0",
                            step: "0.1",
                            value: "{snap_translate}",
                            title: "Translate step (world units)",
                            aria_label: "Translate snap step",
                            oninput: move |event| snap_translate.set(event.value()),
                            onchange: move |_| push_snap(),
                        }
                        input {
                            id: "snap-rotate",
                            class: "snap-step",
                            r#type: "number",
                            min: "0",
                            step: "1",
                            value: "{snap_rotate}",
                            title: "Rotate step (degrees)",
                            aria_label: "Rotate snap step",
                            oninput: move |event| snap_rotate.set(event.value()),
                            onchange: move |_| push_snap(),
                        }
                        span {
                            id: "snap-rotate-effective",
                            class: "snap-effective",
                            role: "status",
                            aria_live: "polite",
                            title: "Rotate step the grid actually uses",
                            "{effective}"
                        }
                        input {
                            id: "snap-scale",
                            class: "snap-step",
                            r#type: "number",
                            min: "0",
                            step: "0.05",
                            value: "{snap_scale}",
                            title: "Scale step (factor)",
                            aria_label: "Scale snap step",
                            oninput: move |event| snap_scale.set(event.value()),
                            onchange: move |_| push_snap(),
                        }
                    }
                }
            }
        }
    }
}

/// The effective rotate step label; `≈` marks a coerced grid step.
fn effective_rotate_label(requested: &str) -> String {
    format_effective_label(requested, viewport::effective_rotate_step())
}

/// Pure half of [`effective_rotate_label`]: `None`/non-finite step (module not
/// booted, channel unquantized) renders empty; a step that differs from the
/// requested one is prefixed with `≈`.
fn format_effective_label(requested: &str, step: Option<f64>) -> String {
    const STEP_EPSILON: f64 = 1e-3;
    let Some(step) = step else {
        return String::new();
    };
    if !step.is_finite() {
        return String::new();
    }
    let requested = requested.parse::<f64>().unwrap_or(f64::NAN);
    let coerced = !requested.is_finite() || (step - requested).abs() > STEP_EPSILON;
    let number = format!("{step:.3}");
    let number = number.trim_end_matches('0').trim_end_matches('.');
    format!("{}{number}°", if coerced { "≈" } else { "" })
}

#[cfg(test)]
mod tests {
    use super::format_effective_label;

    #[test]
    fn effective_label_empty_until_the_grid_reports_a_step() {
        assert_eq!(format_effective_label("15", None), "");
        assert_eq!(format_effective_label("15", Some(f64::NAN)), "");
    }

    #[test]
    fn effective_label_marks_coerced_steps_and_trims_zeros() {
        assert_eq!(format_effective_label("15", Some(15.0)), "15°");
        assert_eq!(format_effective_label("15", Some(12.0)), "≈12°");
        assert_eq!(format_effective_label("7", Some(7.5)), "≈7.5°");
        assert_eq!(format_effective_label("abc", Some(15.0)), "≈15°");
    }
}
