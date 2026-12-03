//! Bindings to the `viewport.js` glue (`window.OrnisViewport`).
//!
//! The viewport stays a separate wasm module with a thin JS host (three
//! render hosts, grid overlay, native-shell input); Dioxus drives it through
//! the same global API the legacy toolbar used, so the glue keeps its
//! mirrors, ready-subscribers and notice wording unchanged.

use js_sys::{Function, Object, Reflect};
use wasm_bindgen::prelude::*;

fn api() -> Option<Object> {
    let window = web_sys::window()?;
    let value = Reflect::get(&window, &JsValue::from_str("OrnisViewport")).ok()?;
    value.dyn_into().ok()
}

fn method(api: &Object, name: &str) -> Option<Function> {
    Reflect::get(api, &JsValue::from_str(name))
        .ok()?
        .dyn_into()
        .ok()
}

fn call(name: &str, args: &js_sys::Array) -> Option<JsValue> {
    let api = api()?;
    let function = method(&api, name)?;
    function.apply(&api, args).ok()
}

fn call_str(name: &str, arg: &str) -> Option<JsValue> {
    let args = js_sys::Array::new();
    args.push(&JsValue::from_str(arg));
    call(name, &args)
}

/// Switches the viewport camera (`perspective3d` / `plane2d`).
pub fn set_mode(mode: &str) {
    call_str("setMode", mode);
}

/// The applied viewport mode (`perspective3d` before boot).
pub fn mode() -> String {
    call("mode", &js_sys::Array::new())
        .and_then(|v| v.as_string())
        .unwrap_or_else(|| "perspective3d".to_string())
}

/// Selects the active gizmo tool (`select`/`move`/`rotate`/`scale`).
pub fn set_gizmo_mode(mode: &str) {
    call_str("setGizmoMode", mode);
}

/// Switches gizmo space (`world` / `local`).
pub fn set_gizmo_space(space: &str) {
    call_str("setGizmoSpace", space);
}

/// Mirrors the authoritative play/edit mode into the replica (E4).
pub fn set_editor_mode(mode: &str) {
    call_str("setEditorMode", mode);
}

/// Pushes the whole snap settings object; steps pass through verbatim
/// (0 leaves a channel unquantized).
pub fn set_snap(enabled: bool, translate: f64, rotate_deg: f64, scale: f64) {
    let settings = Object::new();
    let _ = Reflect::set(
        &settings,
        &JsValue::from_str("enabled"),
        &JsValue::from_bool(enabled),
    );
    let _ = Reflect::set(
        &settings,
        &JsValue::from_str("translate"),
        &JsValue::from_f64(translate),
    );
    let _ = Reflect::set(
        &settings,
        &JsValue::from_str("rotateDeg"),
        &JsValue::from_f64(rotate_deg),
    );
    let _ = Reflect::set(
        &settings,
        &JsValue::from_str("scale"),
        &JsValue::from_f64(scale),
    );
    let args = js_sys::Array::new();
    args.push(&settings);
    call("setSnap", &args);
}

/// The rotate step the grid actually uses after coercion, or `None` when
/// the channel is unquantized (or the module has not booted).
pub fn effective_rotate_step() -> Option<f64> {
    call("effectiveRotateStep", &js_sys::Array::new()).and_then(|v| v.as_f64())
}

/// Runs `callback` once boot re-applied the toolbar mirrors (immediately if
/// it already has). The caller keeps the closure alive.
pub fn on_ready(callback: &Closure<dyn FnMut()>) {
    let args = js_sys::Array::new();
    args.push(callback.as_ref());
    call("onReady", &args);
}

/// Undoes the last gizmo drag (viewport-side undo, ⌘Z).
pub fn undo_gizmo() {
    call("undoGizmo", &js_sys::Array::new());
}
