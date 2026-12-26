//! The editor root: layout, snapshot/event boot loops and global shortcuts.
//!
//! Mirrors the legacy `live.js` init: poll the snapshots, keep one event
//! WebSocket alive (polling fallback while it is down), and load the
//! `viewport.js` glue only after the canvas exists in the DOM.

use std::cell::Cell;
use std::rc::Rc;

use dioxus::prelude::*;
use editor_protocol::decode_component;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{KeyboardEvent, MessageEvent, WebSocket};

use crate::editor::actions::{
    new_empty_project, open_scene, prompt_open_scene, redo, save_scene_spawn, toggle_pause,
    toggle_play, undo,
};
use crate::editor::bake::BakeDialog;
use crate::editor::browser::BrowserPanel;
use crate::editor::hierarchy::Hierarchy;
use crate::editor::inspector::Inspector;
use crate::editor::tabs::SceneTabs;
use crate::editor::toolbar::{TopRow, ViewportChrome};
use crate::state::{
    EditorState, POLL_MS, RECONNECT_MS, Store, refresh_all, refresh_scene, refresh_schema,
    refresh_status,
};
use crate::transport;

mod actions;
mod bake;
mod browser;
pub(crate) mod game;
mod hierarchy;
mod hierarchy_tree;
mod icon;
mod inspector;
mod tabs;
mod toolbar;

/// Loads the viewport glue module once the editor DOM is mounted.
///
/// `viewport.js` boots on load and needs `#canvas`/`#viewport` to exist;
/// the root-relative specifier keeps working under the native shell's
/// custom protocol as well.
#[wasm_bindgen::prelude::wasm_bindgen(
    inline_js = "export function load_viewport() { return import('/viewport.js'); }"
)]
extern "C" {
    fn load_viewport() -> js_sys::Promise;
}

/// Loads the viewport glue module once the page DOM is mounted.
///
/// `viewport.js` boots on load and needs `#canvas`/`#viewport` to exist; the
/// root-relative specifier keeps working under the native shell's custom
/// protocol as well. Shared by the editor and game roots.
fn boot_viewport(mut store: Store) {
    spawn_local(async move {
        if let Err(error) = JsFuture::from(load_viewport()).await {
            store
                .write()
                .log(format!("viewport module failed to load: {error:?}"), true);
        }
    });
}

/// The full editor layout for one open project.
#[component]
pub fn Editor() -> Element {
    let store = use_context_provider(|| Signal::new(EditorState::default()));
    let state = store.read();
    let hide_left = state.hide_left;
    let hide_right = state.hide_right;
    let bake_open = state.bake_open;
    drop(state);

    let mut layout_class = String::from("layout");
    if hide_left {
        layout_class.push_str(" hide-left");
    }
    if hide_right {
        layout_class.push_str(" hide-right");
    }

    use_hook(move || boot(store));
    use_effect(move || boot_viewport(store));
    use_hook(move || install_shortcuts(store));

    rsx! {
        main { class: "{layout_class}",
            Hierarchy {}
            div { class: "center-top",
                TopRow {}
                SceneTabs {}
            }
            ViewportChrome {}
            BrowserPanel {}
            Inspector {}
            if bake_open {
                BakeDialog {}
            }
        }
    }
}

/// Owns the live event socket and its keep-alive closures.
struct WsHolder {
    /// Dropping the socket closes the stream; the field is a keep-alive.
    _socket: WebSocket,
    _on_message: Closure<dyn FnMut(MessageEvent)>,
    _on_open: Closure<dyn FnMut()>,
    _on_close: Closure<dyn FnMut()>,
}

/// Starts the poll loops and the event stream (legacy `init`).
fn boot(mut store: Store) {
    apply_url_params(store);
    store.write().log("connecting to the engine…", false);
    refresh_all(store);
    // The component schema is static per engine build: one fetch is enough.
    refresh_schema(store);
    spawn_local(async move {
        loop {
            gloo_timers::future::TimeoutFuture::new(POLL_MS).await;
            refresh_scene(store);
            refresh_status(store);
            // The schema is static per engine build, but the engine may
            // publish it after the page loaded: keep retrying until it
            // arrives — bounded by the retry budget in the state.
            refresh_schema(store);
            if !store.read().ws_connected() {
                let cursor = store.read().event_cursor;
                if let Ok(events) = transport::fetch_events(cursor).await
                    && store.write().apply_events(events)
                {
                    refresh_all(store);
                }
            }
        }
    });
    connect_ws(
        store,
        Rc::new(Cell::new(0u64)),
        Rc::new(std::cell::RefCell::new(None)),
    );
}

/// Opens one event socket; `generation` guards stale `onclose` callbacks
/// from scheduling duplicate reconnects.
fn connect_ws(
    mut store: Store,
    generation: Rc<Cell<u64>>,
    holder: Rc<std::cell::RefCell<Option<WsHolder>>>,
) {
    generation.set(generation.get() + 1);
    let mine = generation.get();
    let cursor = store.read().event_cursor;

    let on_message = Closure::new(move |event: MessageEvent| {
        match transport::parse_event_frame(&event.data()) {
            Ok(records) => {
                if store.write().apply_events(records) {
                    refresh_all(store);
                }
            }
            Err(error) => {
                web_sys::console::warn_1(&format!("invalid event payload: {error}").into())
            }
        }
    });
    let socket = match transport::open_event_socket(cursor, &on_message) {
        Ok(socket) => socket,
        Err(error) => {
            store.write().log(format!("event stream: {error}"), true);
            return;
        }
    };

    let on_open = {
        let generation = generation.clone();
        Closure::new(move || {
            if generation.get() == mine {
                store.write().set_ws_connected(true);
            }
        })
    };
    let on_close = {
        let generation = generation.clone();
        let holder = holder.clone();
        Closure::new(move || {
            if generation.get() != mine {
                return;
            }
            store.write().set_ws_connected(false);
            *holder.borrow_mut() = None;
            let generation = generation.clone();
            let holder = holder.clone();
            spawn_local(async move {
                gloo_timers::future::TimeoutFuture::new(RECONNECT_MS).await;
                if generation.get() == mine {
                    connect_ws(store, generation, holder);
                }
            });
        })
    };
    socket.set_onopen(Some(on_open.as_ref().unchecked_ref()));
    socket.set_onclose(Some(on_close.as_ref().unchecked_ref()));
    *holder.borrow_mut() = Some(WsHolder {
        _socket: socket,
        _on_message: on_message,
        _on_open: on_open,
        _on_close: on_close,
    });
}

/// Document-level shortcuts (legacy `live.js` keydown handler). The closure
/// is leaked into a hook-owned box so the listener stays for the page life.
fn install_shortcuts(mut store: Store) {
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    let handler: Closure<dyn FnMut(KeyboardEvent)> = Closure::new(move |event: KeyboardEvent| {
        let key = event.key();
        if key == "F5" {
            // Ctrl/Cmd+F5 is the browser's hard refresh.
            if event.ctrl_key() || event.meta_key() {
                return;
            }
            event.prevent_default();
            // Held F5 auto-repeats; toggle only on the first press.
            if event.repeat() {
                return;
            }
            if event.shift_key() {
                toggle_pause(store);
            } else {
                toggle_play(store);
            }
            return;
        }
        if key == "Escape" {
            // Escape closes open overlays (component picker, bake dialog).
            store.write().close_picker();
            store.write().close_bake();
            return;
        }
        if !(event.meta_key() || event.ctrl_key()) {
            return;
        }
        if let Some(action) = history_shortcut(&key, event.shift_key(), is_editing_target(&event)) {
            event.prevent_default();
            match action {
                HistoryShortcut::Undo => undo(store),
                HistoryShortcut::Redo => redo(store),
            }
            return;
        }
        match key.to_lowercase().as_str() {
            "k" => {
                event.prevent_default();
                focus_palette();
            }
            "s" => {
                event.prevent_default();
                save_scene_spawn(store);
            }
            "o" => {
                event.prevent_default();
                prompt_open_scene(store);
            }
            _ => {}
        }
    });
    let _ = document.add_event_listener_with_callback("keydown", handler.as_ref().unchecked_ref());
    // One editor root per page load; the listener lives as long as the page.
    handler.forget();
}

/// Focuses and selects the palette input (⌘K).
fn focus_palette() {
    let Some(input) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id("command-palette"))
        .and_then(|element| element.dyn_into::<web_sys::HtmlInputElement>().ok())
    else {
        return;
    };
    let _ = input.focus();
    input.select();
}

/// Scene-history action of a `Ctrl/⌘` shortcut key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HistoryShortcut {
    /// `Ctrl/⌘+Z`.
    Undo,
    /// `Ctrl/⌘+Shift+Z` or `Ctrl+Y`.
    Redo,
}

/// Maps a `Ctrl/⌘`-modified key to Undo / Redo.
///
/// Text-editing controls keep their native undo/redo, so an editing target
/// maps to `None` and the browser handles the key.
fn history_shortcut(key: &str, shift: bool, editing: bool) -> Option<HistoryShortcut> {
    if editing {
        return None;
    }
    match key.to_lowercase().as_str() {
        "z" if shift => Some(HistoryShortcut::Redo),
        "z" => Some(HistoryShortcut::Undo),
        "y" => Some(HistoryShortcut::Redo),
        _ => None,
    }
}

/// Whether the shortcut target is a text-editing control.
fn is_editing_target(event: &KeyboardEvent) -> bool {
    let Some(target) = event.target() else {
        return false;
    };
    let Ok(element) = target.dyn_into::<web_sys::HtmlElement>() else {
        return false;
    };
    let tag = element.tag_name();
    tag == "INPUT" || tag == "TEXTAREA" || tag == "SELECT" || element.is_content_editable()
}

/// The launcher hands the project over through the URL: `?new=empty`,
/// `?path=…&name=…` or a bare `?name=…`. One project per page load —
/// switching projects means navigating here again, never an in-place reset.
fn apply_url_params(mut store: Store) {
    let Some(search) = web_sys::window().and_then(|window| window.location().search().ok()) else {
        return;
    };
    if url_param(&search, "new").as_deref() == Some("empty") {
        new_empty_project(store);
        return;
    }
    if let Some(path) = url_param(&search, "path") {
        let name = url_param(&search, "name");
        spawn_local(async move { open_scene(store, &path, name).await });
        return;
    }
    if let Some(name) = url_param(&search, "name") {
        store.write().set_project(&name, None);
    }
}

/// One decoded query parameter (`?a=1&b=2`); `+` is not a space here —
/// the launcher encodes with `encodeURIComponent`.
fn url_param(search: &str, key: &str) -> Option<String> {
    search.trim_start_matches('?').split('&').find_map(|pair| {
        let (k, v) = pair.split_once('=')?;
        (k == key).then(|| decode_component(v))
    })
}

#[cfg(test)]
mod tests {
    use super::{HistoryShortcut, history_shortcut, url_param};

    #[test]
    fn history_shortcuts_map_undo_redo_and_skip_text_fields() {
        assert_eq!(
            history_shortcut("z", false, false),
            Some(HistoryShortcut::Undo)
        );
        assert_eq!(
            history_shortcut("Z", true, false),
            Some(HistoryShortcut::Redo)
        );
        assert_eq!(
            history_shortcut("y", false, false),
            Some(HistoryShortcut::Redo)
        );
        // Text-editing controls keep their native undo/redo.
        assert_eq!(history_shortcut("z", false, true), None);
        assert_eq!(history_shortcut("z", true, true), None);
        assert_eq!(history_shortcut("y", false, true), None);
        assert_eq!(history_shortcut("k", false, false), None);
    }

    #[test]
    fn params_decode_and_missing_keys_are_none() {
        assert_eq!(
            url_param("?path=editor%2Fscene.ron&name=demo", "path").as_deref(),
            Some("editor/scene.ron")
        );
        assert_eq!(url_param("?name=demo", "name").as_deref(), Some("demo"));
        assert_eq!(url_param("", "name"), None);
        assert_eq!(url_param("?other=1", "name"), None);
    }
}
