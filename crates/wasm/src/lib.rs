//! Ornis WASM — WebGPU entry point for the browser editor.

#![warn(missing_docs)]
//!
//! Renders the live scene from `/api/scene` (polled ~1/s) through
//! the shared [`ReplicaGameWorld`], [`FrameUpload`], and
//! [`RenderFrame3D`] frame contract. There is no static fallback: without
//! the remote server [`start_renderer`] fails instead of rendering a stale
//! scene — the browser is a view over the editor's live world. The orbit
//! camera is client-side only.
//!
//! Build: `wasm-pack build crates/wasm --target web`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use ornis_core::{Entity, InputState, MouseButton, SmartStore};
use wasm_bindgen::prelude::*;
use web_sys::console;

use ornis_app::ReplicaGameWorld;
use ornis_assets::scene::{Scene, TransformDesc};
#[cfg(test)]
use ornis_editor::EditorMarks;
#[cfg(test)]
use ornis_editor::GizmoAxis;
use ornis_editor::{
    EditorMode, EditorOnly, GizmoDrag, GizmoGrab, GizmoHandle, GizmoMode, GizmoRuntime, GizmoSpace,
    Hovered, PlaneCamera, PressEdge, Selected, ViewportCamera, apply_gizmo_visibility,
    install_editor, install_plane_camera, pick_gizmo, pick_ray, read_plane_camera, set_selection,
};
use ornis_render::{
    AntiAliasMode, CameraView, DetailCulling, FrameCulling, FrameUpload, OrbitCamera, PointerDpr,
    RenderContext, RenderFrame3D, RenderLights, Renderer3D, SkySource, Technique,
    camera_view_projection, detail_culling_for, frame_culling_for, hdri_from_bytes,
    read_orbit_camera,
};

// Public so the `qual:api` marker on the `calibrate_loading` wasm-bindgen
// export is nameable from outside the crate (a private module makes it an
// ORPHAN_SUPPRESSION finding).
pub mod calibration;
// Public so the `qual:api` marker on the `set_editor_mode` wasm-bindgen
// export is nameable from outside the crate (a private module makes it an
// ORPHAN_SUPPRESSION finding).
pub mod mode;
// Public so the `qual:api` marker on the `set_snap` wasm-bindgen export is
// nameable from outside the crate (a private module makes it an
// ORPHAN_SUPPRESSION finding).
pub mod snap;
// Public so the `qual:api` markers on the wasm-bindgen exports
// (`set_viewport_mode`, `viewport_state_json`) are nameable from outside
// the crate — a private module makes them ORPHAN_SUPPRESSION findings.
pub mod viewport;

use mode::{editor_mode, install_replica_chrome_gate, sync_editor_mode};
use ornis_app::{SceneSnapshot, SnapshotEntityMeta};
use snap::snap_settings;
use viewport::{
    PENDING_MODE, VIEWPORT_MODE, apply_mode_request, apply_pending_gizmo, gizmo_mode, gizmo_space,
    refresh_viewport_state_json, sync_picking_camera, visible_gizmo_mode,
};

/// Shared handle to the requestAnimationFrame closure (self-rescheduling
/// render loop needs to reference itself).
type FrameCallback = Rc<RefCell<Option<Closure<dyn FnMut()>>>>;

/// Poll `/api/scene` about once per second (~60 animation frames).
const LIVE_POLL_INTERVAL_FRAMES: u64 = 60;
/// Heartbeat log every N rendered frames (~10 s at 60 Hz).
const FRAME_HEARTBEAT_INTERVAL: u64 = 600;
/// Fixed simulation timestep (s) for the WASM frame loop.
const DT: f32 = 1.0 / 60.0;

#[wasm_bindgen(start)]
/// wasm-bindgen entry point: installs the panic hook and logs module load.
pub fn start() {
    console_error_panic_hook::set_once();
    console::log_1(&"[ornis-wasm] module loaded".into());
}

/// Wrapper to give HtmlCanvasElement a raw window handle for wgpu.
struct CanvasWindow(web_sys::HtmlCanvasElement);

impl raw_window_handle::HasWindowHandle for CanvasWindow {
    fn window_handle(
        &self,
    ) -> Result<raw_window_handle::WindowHandle<'_>, raw_window_handle::HandleError> {
        use core::ptr::NonNull;
        use raw_window_handle::{RawWindowHandle, WebCanvasWindowHandle, WindowHandle};

        let js_value: &wasm_bindgen::JsValue = &self.0;
        let obj = NonNull::from(js_value).cast();
        let web_handle = WebCanvasWindowHandle::new(obj);
        let raw = RawWindowHandle::WebCanvas(web_handle);
        // SAFETY: `obj` points at the live canvas `JsValue` borrowed from
        // `self`; the borrowed handle never outlives that borrow.
        Ok(unsafe { WindowHandle::borrow_raw(raw) })
    }
}

/// Fetch and parse `/api/scene`. Returns `None` on any failure — network
/// error, non-OK status, malformed JSON or the reduced server variant
/// without per-entity transform/mesh/material — so the caller reports the
/// error instead of rendering (no static scene fallback in unified runtime).
async fn fetch_live_scene() -> Option<SceneSnapshot> {
    let text = fetch_api_text("/api/scene").await?;
    match ornis_app::parse_scene_json(&text) {
        Ok(live) => Some(live),
        Err(e) => {
            console::warn_1(&format!("[ornis-wasm] /api/scene parse failed: {e}").into());
            None
        }
    }
}

/// GPU-side scene built from the ECS direct-read payload
/// ([`FrameUpload`], no scheduled snapshot — X4 Extract-free). The scene
/// description remains the serialization boundary; renderable components
/// are inserted into [`ReplicaGameWorld`] and extracted by its
/// `Engine` frame before this GPU adapter runs.
struct GpuScene {
    mesh: ornis_render::Mesh,
    /// (segments, rings) of the shared unit sphere — recreate the mesh only
    /// when these change.
    mesh_params: (u32, u32),
    extracted: FrameUpload,
    lights: Vec<ornis_assets::scene::LightDesc>,
    ambient: [f32; 3],
}

fn build_gpu_scene(
    device: &wgpu::Device,
    render_world: &ReplicaGameWorld,
    scene: &Scene,
) -> GpuScene {
    let extracted = render_world.frame_upload();
    // RenderFrame3D draws one shared mesh instanced. Each sphere's radius is
    // already folded into its extracted model scale, so the maximum
    // tessellation is sufficient for every entity.
    let mesh_params = extracted.mesh_params;
    let mesh = ornis_render::create_sphere(device, 1.0, mesh_params.0, mesh_params.1);
    // X3: scene lighting flows through the shared `RenderLights` canon
    // (`set_lights_args`) — the same conversion the native runtime uses.
    let lights = RenderLights::from_scene(scene);

    GpuScene {
        mesh,
        mesh_params,
        extracted,
        lights: lights.set_lights_args(),
        ambient: lights.ambient.to_linear_rgb().as_array(),
    }
}

/// DOM `buttons` bitmask bit for the primary (left) button.
const DOM_BUTTON_LEFT: u16 = 1 << 0;
/// DOM `buttons` bitmask bit for the secondary (right) button.
const DOM_BUTTON_RIGHT: u16 = 1 << 1;
/// DOM `buttons` bitmask bit for the middle button.
const DOM_BUTTON_MIDDLE: u16 = 1 << 2;

/// Engine mouse-button states decoded from a DOM `buttons` bitmask:
/// `[left, right, middle]`. DOM bits are `1<<0` left, `1<<1` right, `1<<2`
/// middle — the same order as the engine codes (`0` left, `1` right,
/// `2` middle). Pure so a host test pins the chord decoding.
fn dom_buttons_down(buttons: u16) -> [bool; 3] {
    [
        buttons & DOM_BUTTON_LEFT != 0,
        buttons & DOM_BUTTON_RIGHT != 0,
        buttons & DOM_BUTTON_MIDDLE != 0,
    ]
}

/// Syncs all three engine mouse buttons from one DOM `buttons` bitmask.
///
/// The bitmask is the authoritative pressed set on every pointer event, so
/// chords and missed `pointerup`s cannot leave a button stuck down: each
/// event overwrites all three states instead of toggling one.
fn sync_dom_buttons(input: &mut InputState, buttons: u16) {
    for (code, down) in [0u8, 1, 2].into_iter().zip(dom_buttons_down(buttons)) {
        input.set_mouse_button(code, down);
    }
}

/// Attach orbit-camera pointer/wheel listeners to the canvas. The closures
/// are leaked intentionally — they live as long as the page.
///
/// Buttons come from the `buttons` bitmask on every event (a left drag
/// orbits in 3D; middle/right drags pan in 2D and never rotate; chords stay
/// consistent because the full pressed set is re-synced per event), positions
/// are canvas-relative (`offset_x/offset_y`, scaled per axis by the measured
/// device-pixels-per-CSS-pixel ratio into the backing-store pixels the
/// camera viewport uses — the canvas fills its parent, see
/// `resize_canvas_to_parent`). A `contextmenu`
/// guard keeps right-drags from opening the browser menu, and middle-button
/// downs suppress autoscroll.
///
/// Button-state safety: `pointerdown` and `pointerup`/`pointercancel`
/// always sync from the bitmask (cancel carries `button = -1`, which the
/// bitmask correctly reports as no buttons held). `pointermove` only syncs
/// when the canvas has pointer capture — otherwise a drag that started
/// outside the canvas (no capture) would report a fresh front edge and
/// trigger a spurious pick. `lostpointercapture` releases every button so a
/// lost capture never leaves a button stuck; window blur releases every
/// button the same way — a tab switch or window deactivation delivers no
/// `pointerup`, so without it a stuck button would orbit/pan forever.
fn attach_orbit_controls(canvas: &web_sys::HtmlCanvasElement, input: &Rc<RefCell<InputState>>) {
    let on_pointerdown: Closure<dyn FnMut(web_sys::PointerEvent)> = {
        let input = input.clone();
        let canvas = canvas.clone();
        Closure::new(move |e: web_sys::PointerEvent| {
            if e.button() == 1 {
                e.prevent_default();
            }
            let mut input = input.borrow_mut();
            sync_dom_buttons(&mut input, e.buttons());
            let (sx, sy) = canvas_display_scale(&canvas);
            input.set_pointer_anchor([e.offset_x() as f32 * sx, e.offset_y() as f32 * sy]);
            // Capture so the drag continues when the pointer leaves the canvas.
            let _ = canvas.set_pointer_capture(e.pointer_id());
        })
    };
    let on_pointermove: Closure<dyn FnMut(web_sys::PointerEvent)> = {
        let input = input.clone();
        let canvas = canvas.clone();
        Closure::new(move |e: web_sys::PointerEvent| {
            let mut input = input.borrow_mut();
            // Only sync the bitmask while the canvas holds capture: a
            // pointermove from a drag that started elsewhere (no capture)
            // must not report a fresh front edge that would trigger a pick.
            if canvas.has_pointer_capture(e.pointer_id()) {
                sync_dom_buttons(&mut input, e.buttons());
            }
            let (sx, sy) = canvas_display_scale(&canvas);
            input.set_pointer_position([e.offset_x() as f32 * sx, e.offset_y() as f32 * sy]);
        })
    };
    let on_pointerup: Closure<dyn FnMut(web_sys::PointerEvent)> = {
        let input = input.clone();
        Closure::new(move |e: web_sys::PointerEvent| {
            sync_dom_buttons(&mut input.borrow_mut(), e.buttons());
        })
    };
    let on_lost_capture: Closure<dyn FnMut(web_sys::PointerEvent)> = {
        let input = input.clone();
        Closure::new(move |_e: web_sys::PointerEvent| {
            // Capture lost (element removed, pointer stolen): release all.
            sync_dom_buttons(&mut input.borrow_mut(), 0);
        })
    };
    let on_wheel: Closure<dyn FnMut(web_sys::WheelEvent)> = {
        let input = input.clone();
        Closure::new(move |e: web_sys::WheelEvent| {
            e.prevent_default();
            input.borrow_mut().add_wheel_delta(e.delta_y() as f32);
        })
    };
    let on_contextmenu: Closure<dyn FnMut(web_sys::MouseEvent)> =
        Closure::new(move |e: web_sys::MouseEvent| e.prevent_default());

    for (kind, cb) in [
        ("pointerdown", on_pointerdown.as_ref().unchecked_ref()),
        ("pointermove", on_pointermove.as_ref().unchecked_ref()),
        ("pointerup", on_pointerup.as_ref().unchecked_ref()),
        ("pointercancel", on_pointerup.as_ref().unchecked_ref()),
        (
            "lostpointercapture",
            on_lost_capture.as_ref().unchecked_ref(),
        ),
        ("wheel", on_wheel.as_ref().unchecked_ref()),
        ("contextmenu", on_contextmenu.as_ref().unchecked_ref()),
    ] {
        if let Err(e) = canvas.add_event_listener_with_callback(kind, cb) {
            console::warn_1(&format!("[ornis-wasm] failed to attach {kind}: {e:?}").into());
        }
    }

    on_pointerdown.forget();
    on_pointermove.forget();
    on_pointerup.forget();
    on_lost_capture.forget();
    on_wheel.forget();
    on_contextmenu.forget();
}

/// Maps a browser `KeyboardEvent.code` to the platform-neutral key codes
/// read by the server gameplay consumer (`player_input`).
/// Each key sets its winit-physical alias and its ASCII alias so both the
/// native and the browser fallback paths in `player_input` fire.
pub fn game_key_codes(code: &str) -> Option<&'static [u32]> {
    match code {
        // W/A/S/D: winit physical + ASCII.
        "KeyW" => Some(&[17, 87]),
        "KeyA" => Some(&[30, 65]),
        "KeyS" => Some(&[31, 83]),
        "KeyD" => Some(&[32, 68]),
        // Arrows: legacy DOM key codes shared by both paths.
        "ArrowUp" => Some(&[38]),
        "ArrowDown" => Some(&[40]),
        "ArrowLeft" => Some(&[37]),
        "ArrowRight" => Some(&[39]),
        _ => None,
    }
}

/// Builds the shared backend-neutral input and attaches all DOM listeners:
/// orbit pointer/wheel on the canvas, gameplay keys and the blur-button
/// release on the window. DOM events first enter [`InputState`]; the camera
/// and future browser systems share one input path.
fn setup_input(canvas: &web_sys::HtmlCanvasElement) -> Rc<RefCell<InputState>> {
    let input = Rc::new(RefCell::new(InputState::new()));
    attach_orbit_controls(canvas, &input);
    if let Some(window) = web_sys::window() {
        attach_gameplay_keys(&window, &input);
        // Window blur (tab switch): without a pointerup the bitmask would
        // stick, so release all buttons when focus leaves the page.
        let on_blur: Closure<dyn FnMut(web_sys::Event)> = {
            let input = input.clone();
            Closure::new(move |_e: web_sys::Event| {
                sync_dom_buttons(&mut input.borrow_mut(), 0);
            })
        };
        if let Err(e) =
            window.add_event_listener_with_callback("blur", on_blur.as_ref().unchecked_ref())
        {
            console::warn_1(&format!("[ornis-wasm] failed to attach blur: {e:?}").into());
        }
        on_blur.forget();
    }
    input
}

/// Attaches WASD/arrow key listeners to the window. Pressed keys land in
/// the same backend-neutral [`InputState`] as the orbit pointer input, so
/// the per-frame `/api/input` snapshot carries gameplay intent to the
/// authoritative server world. The closures are leaked intentionally —
/// they live as long as the page.
fn attach_gameplay_keys(window: &web_sys::Window, input: &Rc<RefCell<InputState>>) {
    let on_keydown: Closure<dyn FnMut(web_sys::KeyboardEvent)> = {
        let input = input.clone();
        Closure::new(move |e: web_sys::KeyboardEvent| {
            if let Some(codes) = game_key_codes(e.code().as_str()) {
                e.prevent_default();
                let mut input = input.borrow_mut();
                for &code in codes {
                    input.set_key(code, true);
                }
            }
        })
    };
    let on_keyup: Closure<dyn FnMut(web_sys::KeyboardEvent)> = {
        let input = input.clone();
        Closure::new(move |e: web_sys::KeyboardEvent| {
            if let Some(codes) = game_key_codes(e.code().as_str()) {
                let mut input = input.borrow_mut();
                for &code in codes {
                    input.set_key(code, false);
                }
            }
        })
    };

    for (kind, cb) in [("keydown", &on_keydown), ("keyup", &on_keyup)] {
        if let Err(e) = window.add_event_listener_with_callback(kind, cb.as_ref().unchecked_ref()) {
            console::warn_1(&format!("[ornis-wasm] failed to attach {kind}: {e:?}").into());
        }
    }

    on_keydown.forget();
    on_keyup.forget();
}

/// Serializes an [`InputState`] into the `POST /api/input` JSON shape
/// accepted by `parse_browser_input` (server replaces its authoritative
/// snapshot wholesale, deltas included).
pub fn input_snapshot_json(input: &InputState) -> String {
    serde_json::json!({
        "pressed_keys": input.pressed_keys(),
        "pressed_mouse_buttons": input.pressed_mouse_buttons(),
        "pointer_position": input.pointer_position(),
        "pointer_delta": input.pointer_delta(),
        "wheel_delta": input.wheel_delta(),
    })
    .to_string()
}

/// Builds the `/api/events` WebSocket URL from the page location, mirroring
/// the editor's event-stream client (`editor/editor.js`): same origin,
/// `ws:`/`wss:` by page scheme.
pub fn ws_events_url(page_protocol: &str, host: &str) -> String {
    let scheme = if page_protocol == "https:" {
        "wss:"
    } else {
        "ws:"
    };
    format!("{scheme}//{host}/api/events")
}

/// Page query key selecting the browser renderer's CPU frame culling
/// (#337; auto by default, #233), the counterpart of the native
/// `ORNIS_FRAME_CULLING` variable.
pub const FRAME_CULLING_QUERY: &str = "frame_culling";

/// Frame culling selected by a page query string such as
/// `?frame_culling=bvh`: the last [`FRAME_CULLING_QUERY`] value through
/// [`frame_culling_for`], the default [`FrameCulling::Auto`] (#233) when
/// absent or unknown; `?frame_culling=off` turns culling off.
pub fn frame_culling_from_query(search: &str) -> FrameCulling {
    frame_culling_for(query_value(search, FRAME_CULLING_QUERY))
}

/// Page query key selecting the distance and screen-size culling of the
/// camera view (#233), the counterpart of the native
/// `ORNIS_DETAIL_CULLING` variable: `off`, `DIST`, or `DIST,SIZE`.
pub const DETAIL_CULLING_QUERY: &str = "detail_culling";

/// Detail culling selected by a page query string such as
/// `?detail_culling=300,0.004`: the last [`DETAIL_CULLING_QUERY`] value
/// through [`detail_culling_for`], [`DetailCulling::OFF`] when absent or
/// unknown.
pub fn detail_culling_from_query(search: &str) -> DetailCulling {
    detail_culling_for(query_value(search, DETAIL_CULLING_QUERY))
}

/// The last value of `key` in the page query string `search`.
fn query_value<'a>(search: &'a str, key: &str) -> Option<&'a str> {
    search
        .trim_start_matches('?')
        .split('&')
        .filter_map(|pair| pair.strip_prefix(key)?.strip_prefix('='))
        .next_back()
}

/// `/api/events` socket for outbound gameplay input and editor commands.
///
/// The server forwards client WS text frames as command envelopes or
/// `BrowserInput` snapshots (tungstenite transport); this is the browser
/// half. When the socket is missing or not open callers fall back to the
/// matching POST endpoint, so older proxies keep working.
pub struct InputSocket {
    socket: Option<web_sys::WebSocket>,
}

impl InputSocket {
    /// Opens the socket; stays empty without a window or when the
    /// connection fails — the caller then uses the POST fallback.
    pub fn connect() -> Self {
        let socket = web_sys::window().and_then(|window| {
            let location = window.location();
            let host = location.host().ok()?;
            let protocol = location.protocol().unwrap_or_else(|_| "http:".into());
            web_sys::WebSocket::new(&ws_events_url(&protocol, &host)).ok()
        });
        Self { socket }
    }

    /// Sends one snapshot; returns `false` when the socket is missing or
    /// not open so the caller can fall back to POST.
    pub fn send(&self, body: &str) -> bool {
        match &self.socket {
            Some(ws) if ws.ready_state() == web_sys::WebSocket::OPEN => {
                ws.send_with_str(body).is_ok()
            }
            _ => false,
        }
    }
}

/// Fire-and-forget `POST /api/input` of one snapshot.
///
/// Fallback when the WS socket is not open; see [`post_json`].
fn post_input_snapshot(body: String) {
    post_json("/api/input", "POST /api/input", body, |_| {});
}

/// `POST /api/command` (select fallback when the WS socket is not open).
/// The outcome settles the selection send `ticket`, so a failed post is
/// retried instead of being taken as delivered.
// qual:allow(test_quality, untested) reason: "browser fetch edge; the command body it posts is host-tested by select_command_is_exclusive_or_explicit_clear, the settle bookkeeping by selection_sync_acks_only_after_delivery"
fn post_select_command(body: String, ticket: u64) {
    post_json("/api/command", "POST /api/command", body, move |ok| {
        settle_selection(ticket, ok);
    });
}

/// JSON POST to `endpoint`; `on_done` receives whether the server answered
/// with a success status.
///
/// The body is JSON and the header is `Content-Type: application/json`,
/// matching `editor/editor.js`. Without that header the browser sends
/// `text/plain` and the server answers 415. Network errors and non-success
/// statuses are logged and reported as `false`.
// qual:allow(test_quality, untested) reason: "browser fetch edge; callers' JSON bodies are host-tested, the transport itself needs a window"
fn post_json(
    endpoint: &'static str,
    label: &'static str,
    body: String,
    on_done: impl FnOnce(bool) + 'static,
) {
    let Some(window) = web_sys::window() else {
        on_done(false);
        return;
    };
    let request = match json_post_request(endpoint, &body) {
        Ok(request) => request,
        Err(e) => {
            console::warn_1(&format!("[ornis-wasm] {label} failed to build request: {e:?}").into());
            on_done(false);
            return;
        }
    };
    let promise = window.fetch_with_request(&request);
    wasm_bindgen_futures::spawn_local(async move {
        let delivered = match wasm_bindgen_futures::JsFuture::from(promise).await {
            Ok(value) => match value.dyn_into::<web_sys::Response>() {
                Ok(resp) if !resp.ok() => {
                    console::warn_1(
                        &format!("[ornis-wasm] {label} failed: HTTP {}", resp.status()).into(),
                    );
                    false
                }
                Ok(_) => true,
                Err(value) => {
                    console::warn_1(
                        &format!("[ornis-wasm] {label} returned a non-response: {value:?}").into(),
                    );
                    false
                }
            },
            Err(e) => {
                console::warn_1(&format!("[ornis-wasm] {label} failed: {e:?}").into());
                false
            }
        };
        on_done(delivered);
    });
}

/// `POST` request for `endpoint` with a JSON `body` and the
/// `Content-Type: application/json` header.
// qual:allow(test_quality, untested) reason: "browser request construction edge; needs web_sys Request/Headers"
fn json_post_request(endpoint: &str, body: &str) -> Result<web_sys::Request, JsValue> {
    let headers = web_sys::Headers::new()?;
    headers.set("Content-Type", "application/json")?;
    let init = web_sys::RequestInit::new();
    init.set_method("POST");
    init.set_headers(&headers);
    init.set_body(&JsValue::from_str(body));
    web_sys::Request::new_with_str_and_init(endpoint, &init)
}

/// Throttled dirty-driven `/api/input` poster state.
///
/// The server replaces its snapshot wholesale, so a dropped frame is
/// harmless — but a key *release* must still arrive, hence the poster
/// sends once more after the last held key/button clears.
#[derive(Debug, Default)]
pub struct InputPoster {
    last_send_frame: u64,
    last_had_held: bool,
}

/// Minimum frames between input posts (~15 Hz at 60 fps).
pub const INPUT_POST_INTERVAL_FRAMES: u64 = 4;

impl InputPoster {
    /// Creates an idle poster.
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether the current frame should POST. Pure decision for tests;
    /// call [`InputPoster::mark_sent`] after posting.
    pub fn should_post(&self, input: &InputState, frame: u64) -> bool {
        let held = !input.pressed_keys().is_empty() || !input.pressed_mouse_buttons().is_empty();
        let transient = input.pointer_delta() != [0.0, 0.0] || input.wheel_delta() != 0.0;
        (held || transient || self.last_had_held)
            && frame.saturating_sub(self.last_send_frame) >= INPUT_POST_INTERVAL_FRAMES
    }

    /// Records a post at `frame` with the held state that was sent.
    pub fn mark_sent(&mut self, input: &InputState, frame: u64) {
        self.last_send_frame = frame;
        self.last_had_held =
            !input.pressed_keys().is_empty() || !input.pressed_mouse_buttons().is_empty();
    }
}

thread_local! {
    /// Upstream delivery state of the replica selection (see
    /// [`SelectionSync`]).
    static LAST_SELECTED: RefCell<SelectionSync> = const { RefCell::new(SelectionSync::new()) };
}

/// Delivery bookkeeping for the replica's `Selected` set.
///
/// `acked` is the selection the server is known to hold: either mirrored
/// from a snapshot or confirmed by a successful send. It moves only after
/// delivery succeeds, so a failed WS send *and* failed `POST /api/command`
/// leave it untouched and the next frame retries. At most one send is in
/// flight; its ticket lets a late completion that a newer send or a fresh
/// snapshot superseded be ignored.
#[derive(Debug, Default, PartialEq, Eq)]
struct SelectionSync {
    acked: Vec<u32>,
    in_flight: Option<(u64, Vec<u32>)>,
    next_ticket: u64,
}

impl SelectionSync {
    const fn new() -> Self {
        Self {
            acked: Vec::new(),
            in_flight: None,
            next_ticket: 0,
        }
    }

    /// A snapshot was applied: the server holds `selected`, nothing local
    /// is pending any more (the echo guard), and late completions of
    /// earlier sends are stale.
    fn mirror(&mut self, selected: Vec<u32>) {
        self.acked = selected;
        self.in_flight = None;
    }

    /// Starts delivering `current` when it differs from the acknowledged
    /// selection and is not already in flight; returns the ticket to
    /// [`settle`](Self::settle) with.
    fn begin(&mut self, current: &[u32]) -> Option<u64> {
        if self.acked == current {
            return None;
        }
        if self
            .in_flight
            .as_ref()
            .is_some_and(|(_, sent)| sent == current)
        {
            return None;
        }
        let ticket = self.next_ticket;
        self.next_ticket = self.next_ticket.wrapping_add(1);
        self.in_flight = Some((ticket, current.to_vec()));
        Some(ticket)
    }

    /// Completes the send `ticket`: success acknowledges the sent
    /// selection, failure keeps the previous one so the next frame
    /// retries. Superseded tickets are ignored.
    fn settle(&mut self, ticket: u64, delivered: bool) {
        let Some((pending, _)) = &self.in_flight else {
            return;
        };
        if *pending != ticket {
            return;
        }
        if let Some((_, sent)) = self.in_flight.take()
            && delivered
        {
            self.acked = sent;
        }
    }
}

/// Settles the selection send `ticket` in the thread-local tracker.
fn settle_selection(ticket: u64, delivered: bool) {
    LAST_SELECTED.with(|cell| cell.borrow_mut().settle(ticket, delivered));
}

/// Removes every entry of the hot lane `T` (bounded by its length).
fn clear_lane<T: 'static + Send + Sync>(store: &SmartStore) {
    let Some(mut lane) = store.write_lane::<T>() else {
        return;
    };
    for _ in 0..lane.entities.len() {
        let Some(entity) = lane.entities.last().copied() else {
            break;
        };
        let before = lane.entities.len();
        lane.remove(entity);
        debug_assert!(
            lane.entities.len() < before,
            "remove must drop the lane entry"
        );
    }
}

/// Sorted `Selected` entity ids for the change-triggered selection log.
/// Pure store read (no console edge), so host tests pin the shape; the
/// browser-only log edge lives in [`FrameState::sync_selection`].
fn selected_snapshot(store: &SmartStore) -> Vec<u32> {
    let mut ids: Vec<u32> = store
        .read_lane::<Selected>()
        .map(|lane| lane.entities.iter().map(|e| e.id()).collect())
        .unwrap_or_default();
    ids.sort_unstable();
    ids
}

/// Per-instance outline flags (`0` none, `1` hover, `2` selected) in
/// instance order.
///
/// Pure store read: the host tests pin the mapping, while the browser edge
/// is [`FrameState::refresh_outline`].
fn outline_flags(store: &SmartStore, entities: &[Entity]) -> Vec<u32> {
    let selected = store.read_lane::<Selected>();
    let hovered = store.read_lane::<Hovered>();
    entities
        .iter()
        .map(|entity| {
            if selected.as_ref().is_some_and(|lane| lane.contains(*entity)) {
                2
            } else if hovered.as_ref().is_some_and(|lane| lane.contains(*entity)) {
                1
            } else {
                0
            }
        })
        .collect()
}

/// Replica-side bridge from a local entity handle to the authoritative id.
///
/// `/api/scene` recreates local entities on every snapshot, so local ids
/// are not server ids. Each replicated entity carries this component and
/// the replica uses it to address `select` upstream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ServerEntityId {
    id: u32,
    generation: u32,
}

/// Applies one snapshot's editor marks to the freshly rebuilt replica:
/// attaches [`ServerEntityId`] and the chrome's [`GizmoHandle`]/[`EditorOnly`],
/// mirrors `Selected`/`Hovered`, and returns the sorted selected local ids
/// (for the echo guard in `LAST_SELECTED`).
///
/// The authoritative world owns the selection: the replica takes the first
/// `selected` mark as the exclusive choice, so a malformed multi-selected
/// snapshot still resolves to one entity.
fn apply_live_marks(world: &mut ReplicaGameWorld, meta: &[SnapshotEntityMeta]) -> Vec<u32> {
    let handles: Vec<Entity> = world.scene_entities().iter().copied().collect();
    let Some(store) = world.engine_mut().world_mut().store_mut() else {
        return Vec::new();
    };
    // Marks are positional: a length mismatch means the snapshot and the
    // rebuilt replica disagree, so no id/mark can be trusted. Clear instead
    // of silently attaching them to the wrong entity.
    if handles.len() != meta.len() {
        #[cfg(target_arch = "wasm32")]
        console::warn_1(
            &format!(
                "[ornis-wasm] snapshot marks/handles mismatch: {} marks, {} entities",
                meta.len(),
                handles.len()
            )
            .into(),
        );
        set_selection(store, None);
        clear_lane::<Hovered>(store);
        // Ids from an earlier snapshot are just as untrustworthy: drop them
        // so a local click cannot address a stale server entity until a
        // consistent snapshot arrives.
        clear_lane::<ServerEntityId>(store);
        // The chrome markers are untrustworthy for the same reason: a stale
        // `GizmoHandle` keeps a handle of a previous snapshot pickable, and
        // the gizmo-first pick would grab a chrome the snapshot no longer
        // describes.
        clear_lane::<GizmoHandle>(store);
        clear_lane::<EditorOnly>(store);
        return Vec::new();
    }
    mirror_server_ids(store, &handles, meta);
    mirror_chrome(store, &handles, meta);
    let selected = handles
        .iter()
        .zip(meta)
        .find(|(_, meta)| meta.editor.selected)
        .map(|(entity, _)| *entity);
    set_selection(store, selected);
    mirror_hover(store, &handles, meta);
    selected_snapshot(store)
}

/// Attaches [`ServerEntityId`] to every replicated entity the snapshot can
/// address; an entity without an authoritative handle loses the id of an
/// earlier snapshot (never invent server entity 0).
fn mirror_server_ids(store: &mut SmartStore, handles: &[Entity], meta: &[SnapshotEntityMeta]) {
    for (entity, meta) in handles.iter().zip(meta) {
        match meta.server_handle() {
            Some((id, generation)) => store.insert(*entity, ServerEntityId { id, generation }),
            None => {
                if let Some(mut lane) = store.write_lane::<ServerEntityId>() {
                    lane.remove(*entity);
                }
            }
        }
    }
}

/// Mirrors the snapshot's chrome markers: the [`GizmoHandle`] identity and
/// [`EditorOnly`].
///
/// The chrome marker is what makes a handle pickable as a gizmo and keeps
/// it out of the scene click. Without it a handle is ordinary scene
/// content: the gizmo-first pick misses it and a click selects the handle
/// itself instead of starting a drag.
fn mirror_chrome(store: &mut SmartStore, handles: &[Entity], meta: &[SnapshotEntityMeta]) {
    for (entity, meta) in handles.iter().zip(meta) {
        match meta.gizmo {
            Some(handle) => store.insert(*entity, handle),
            None => {
                if let Some(mut lane) = store.write_lane::<GizmoHandle>() {
                    lane.remove(*entity);
                }
            }
        }
        if meta.editor.editor_only {
            store.insert(*entity, EditorOnly);
        } else if let Some(mut lane) = store.write_lane::<EditorOnly>() {
            lane.remove(*entity);
        }
    }
}

/// Rebuilds the [`Hovered`] lane from the snapshot's hover marks.
fn mirror_hover(store: &SmartStore, handles: &[Entity], meta: &[SnapshotEntityMeta]) {
    clear_lane::<Hovered>(store);
    let Some(mut lane) = store.write_lane::<Hovered>() else {
        return;
    };
    for (entity, meta) in handles.iter().zip(meta) {
        if meta.editor.hovered {
            lane.insert(*entity, Hovered);
        }
    }
}

/// Server target of the replica's current selection: `None` when the store
/// has no selection, `Some(None)` when the selection is empty (clear), and
/// `None` (outer) when a selected entity has no authoritative id yet —
/// such a frame must not invent a command.
fn server_selection(store: &SmartStore) -> Option<Option<(u32, u32)>> {
    let selected: Vec<Entity> = store
        .read_lane::<Selected>()
        .map(|lane| lane.entities.to_vec())
        .unwrap_or_default();
    if selected.is_empty() {
        return Some(None);
    }
    let lane = store.read_lane::<ServerEntityId>()?;
    selected
        .iter()
        .find_map(|entity| lane.get(*entity).map(|id| (id.id, id.generation)))
        .map(Some)
}

/// `select` command envelope for a server target (`None` clears).
fn select_command_json(target: Option<(u32, u32)>) -> String {
    match target {
        Some((id, generation)) => serde_json::json!({
            "type": "select",
            "data": {"id": id, "generation": generation},
        })
        .to_string(),
        None => serde_json::json!({"type": "select", "data": {}}).to_string(),
    }
}

/// `set_component` envelope for a gizmo drag commit / undo.
///
/// Same wire shape as the editor protocol's typed `set_component` command;
/// the authoritative side applies it through the shared `Mutation` path, so
/// a drag and a manual inspector edit cannot diverge.
///
/// `None` when the transform is not serializable (a non-finite component):
/// the command is dropped instead of sending a `null` value the server
/// could not interpret.
fn transform_command_json(id: u32, generation: u32, transform: &TransformDesc) -> Option<String> {
    let value = serde_json::to_value(transform).ok()?;
    Some(
        serde_json::json!({
            "type": "set_component",
            "data": {
                "id": id,
                "generation": generation,
                "component": "Transform",
                "value": value,
            },
        })
        .to_string(),
    )
}

/// Look up the canvas element by id and cast it to `HtmlCanvasElement`.
fn get_canvas(canvas_id: &str) -> Result<web_sys::HtmlCanvasElement, JsValue> {
    let window = web_sys::window().ok_or("no window")?;
    let document = window.document().ok_or("no document")?;
    document
        .get_element_by_id(canvas_id)
        .ok_or_else(|| JsValue::from_str("canvas not found"))?
        .dyn_into()
        .map_err(Into::into)
}

/// Device pixel ratio of the current display (1.0 off-browser or without
/// a window): the canvas backing store and the pointer coordinates share
/// this scale so HiDPI displays render 1:1 instead of upscaling CSS
/// pixels.
fn device_pixel_ratio() -> f32 {
    // `web_sys::window()` panics on non-wasm targets (imported statics), so
    // host tests and any native build feed the documented off-browser
    // fallback (`None`) instead of touching the DOM.
    #[cfg(target_arch = "wasm32")]
    {
        effective_dpr(web_sys::window().map(|w| w.device_pixel_ratio()))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        effective_dpr(None)
    }
}

/// Clamp a raw `devicePixelRatio` reading into the engine scale: a missing
/// window (`None`), a non-finite or non-positive value becomes `1.0`, and
/// fractional ratios below one clamp up (CSS-pixel backends are the floor).
fn effective_dpr(raw: Option<f64>) -> f32 {
    raw.map(|r| r as f32)
        .filter(|r| r.is_finite() && *r > 0.0)
        .unwrap_or(1.0)
        .max(1.0)
}

#[wasm_bindgen]
extern "C" {
    /// Structural view of a DOM element carrying only the method this
    /// crate needs: `web-sys` gates `Element::get_bounding_client_rect`
    /// behind the disabled `DomRect` feature and Cargo.toml is frozen for
    /// this slice, so the binding is declared by hand.
    type JsElement;

    /// `Element.prototype.getBoundingClientRect`.
    #[wasm_bindgen(js_name = getBoundingClientRect, method)]
    fn get_bounding_client_rect(this: &JsElement) -> JsDomRect;

    /// Minimal `DOMRect` view: the border-box members layout reads.
    type JsDomRect;

    /// Border-box width in CSS pixels.
    #[wasm_bindgen(method, getter)]
    fn width(this: &JsDomRect) -> f64;

    /// Border-box height in CSS pixels.
    #[wasm_bindgen(method, getter)]
    fn height(this: &JsDomRect) -> f64;
}

/// Fractional border-box size of `element` in CSS pixels from
/// `getBoundingClientRect()`. `clientWidth`/`clientHeight` are integers
/// and drift by up to ~1 CSS px on fractional layouts (odd zoom steps,
/// dpr 1.25), which skewed both the backing store and the overlay grid.
// qual:allow(test_quality, untested) reason: "DOM geometry read through a wasm-bindgen extern import; unreachable from host tests — covered by the wasm32 check and the manual fractional-layout verification"
fn element_border_px(element: &web_sys::Element) -> (f32, f32) {
    let rect = element
        .unchecked_ref::<JsElement>()
        .get_bounding_client_rect();
    (rect.width() as f32, rect.height() as f32)
}

/// Device pixels per CSS pixel actually in effect for a canvas whose
/// backing store is `canvas_px` wide while its CSS box is `css_px` wide.
///
/// The nominal `devicePixelRatio` and this measured scale differ on
/// fractional layouts: the backing store is truncated to whole device
/// pixels, so `canvas_px / css_px` sits slightly below the nominal ratio
/// (`1392.9` CSS px at dpr `1.25` give a `1741` px backing store, so the
/// measured scale is `≈ 1.24991`). Pointer coordinates and the overlay
/// grid both live in device pixels, so both must use this scale to stay
/// aligned on such boxes. `fallback` covers a canvas without a laid-out
/// box yet.
fn measured_display_scale(canvas_px: u32, css_px: f32, fallback: f32) -> f32 {
    if css_px.is_finite() && css_px > 0.0 && canvas_px > 0 {
        canvas_px as f32 / css_px
    } else {
        fallback
    }
}

/// Measured device pixels per CSS pixel for `canvas`: its backing store
/// over its measured CSS box, per axis, so a pointer position lands on the
/// same device pixel the overlay grid paints.
///
/// The two axes are measured separately: the backing store is truncated to
/// whole device pixels per axis, so a fractional CSS box yields a
/// slightly different ratio on X and Y. One shared scale would push the
/// pointer off the grid line on the axis with the larger rounding error.
// qual:allow(test_quality, untested) reason: "DOM geometry read through a wasm-bindgen extern import; unreachable from host tests — covered by the wasm32 check and the manual fractional-layout verification"
fn canvas_display_scale(canvas: &web_sys::HtmlCanvasElement) -> (f32, f32) {
    let (css_width, css_height) = element_border_px(canvas);
    let fallback = device_pixel_ratio();
    (
        measured_display_scale(canvas.width(), css_width, fallback),
        measured_display_scale(canvas.height(), css_height, fallback),
    )
}

/// Backing-store size for the canvas: the parent element's CSS box scaled
/// by the device pixel ratio, or the current size when the canvas has no
/// parent element.
///
/// The fallback branch keeps the current backing store unchanged: it is
/// already in device pixels, so scaling it by `dpr` again would grow the
/// store by `dpr` on every frame (800 px → 1000 → 1250 → …) until the
/// surface limit is hit or the `u32` conversion overflows.
fn backing_size(parent_css: Option<(f32, f32)>, current: (u32, u32), dpr: f32) -> (u32, u32) {
    match parent_css {
        Some((width, height)) => (
            (width * dpr).max(1.0) as u32,
            (height * dpr).max(1.0) as u32,
        ),
        None => current,
    }
}

/// Resize the canvas backing store to fill its parent element, scaled by
/// [`device_pixel_ratio`].
fn resize_canvas_to_parent(canvas: &web_sys::HtmlCanvasElement) {
    if let Some(parent) = canvas.parent_element() {
        let dpr = device_pixel_ratio();
        let (width, height) = element_border_px(&parent);
        canvas.set_width((width * dpr) as u32);
        canvas.set_height((height * dpr) as u32);
    }
}

fn make_instance() -> wgpu::Instance {
    wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::BROWSER_WEBGPU,
        flags: wgpu::InstanceFlags::empty(),
        backend_options: wgpu::BackendOptions::default(),
        memory_budget_thresholds: wgpu::MemoryBudgetThresholds::default(),
        display: None,
    })
}

/// Why initialization failed when no adapter could be obtained.
///
/// This is a **contract with the page**: `editor-v2/viewport.js` treats exactly
/// this message (and nothing else) as "this environment has no WebGPU", showing
/// the written fallback instead of a red failure canvas. Any other error — a
/// lost device, a validation failure, an unsupported format — must stay a loud
/// defect, which is why the page compares the string with `===` rather than a
/// substring or regex.
///
/// `the_page_recognises_exactly_this_adapter_message` pins the JS constant
/// against this one, so the two cannot drift apart silently.
pub const ADAPTER_NOT_FOUND: &str = "adapter not found";

/// The adapter this crate renders on, and the one the page's pre-flight probe
/// must ask for.
///
/// A pre-flight check is only meaningful if it selects the *same* adapter the
/// renderer will use: asking for a different preference could validate the
/// integrated GPU and then render on the discrete one (or fail on the latter).
/// `editor-v2/viewport.js` keeps its own copy of the value (it is JS, not a
/// wasm-bindgen export), and
/// `the_page_requests_the_high_performance_adapter` compares the two so a
/// change here cannot leave the page probing a different adapter.
pub const POWER_PREFERENCE: wgpu::PowerPreference = wgpu::PowerPreference::HighPerformance;

/// Everything the render loop needs from WebGPU initialization.
struct GpuContext {
    // SAFETY invariant: the phantom window lifetime is pinned to `'static`;
    // the canvas handle is owned (`CanvasWindow(canvas.clone())`) and lives
    // as long as the page.
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
}

async fn init_webgpu(
    instance: &wgpu::Instance,
    canvas: &web_sys::HtmlCanvasElement,
) -> Result<GpuContext, JsValue> {
    // SAFETY: the canvas outlives the surface — both are kept alive for the
    // lifetime of the page (the loop closure is mem::forget'ed).
    let surface: wgpu::Surface<'static> = unsafe {
        instance
            .create_surface_unsafe(
                wgpu::SurfaceTargetUnsafe::from_window(&CanvasWindow(canvas.clone()))
                    .map_err(|e| format!("surface target: {:?}", e))?,
            )
            .map_err(|e| format!("surface: {:?}", e))?
    };

    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: POWER_PREFERENCE,
            compatible_surface: Some(&surface),
            ..Default::default()
        })
        .await
        .map_err(|_| JsValue::from_str(ADAPTER_NOT_FOUND))?;

    // WebGPU spec defaults: max_storage_buffers_per_shader_stage = 8, which is
    // what Renderer3D's bind groups need (camera + per-object + materials +
    // lighting). Downlevel (WebGL2) defaults would zero out storage buffers.
    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor {
            label: Some("ornis-wasm"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::default(),
            memory_hints: wgpu::MemoryHints::Performance,
            ..Default::default()
        })
        .await
        .map_err(|e| format!("device: {:?}", e))?;

    // Route uncaptured WebGPU validation errors into console.error explicitly.
    // (The browser also prints them, but this makes them greppable and keeps
    // them visible if the page's console filtering hides GPU messages.)
    device.on_uncaptured_error(std::sync::Arc::new(|e: wgpu::Error| {
        console::error_1(&format!("[ornis-wasm] wgpu error: {:?}", e).into());
    }));

    console::log_1(
        &format!(
            "[ornis-wasm] adapter='{}' backend={:?}, limits: storage_buffers/stage={}",
            adapter.get_info().name,
            adapter.get_info().backend,
            device.limits().max_storage_buffers_per_shader_stage
        )
        .into(),
    );

    let caps = surface.get_capabilities(&adapter);
    let config = wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format: pick_surface_format(&caps),
        width: canvas.width().max(1),
        height: canvas.height().max(1),
        present_mode: wgpu::PresentMode::AutoNoVsync,
        alpha_mode: wgpu::CompositeAlphaMode::Auto,
        view_formats: vec![],
        desired_maximum_frame_latency: 2,
        color_space: wgpu::SurfaceColorSpace::Auto,
    };
    surface.configure(&device, &config);

    console::log_1(
        &format!(
            "[ornis-wasm] WebGPU ready, format={:?}, surface={}x{}",
            config.format, config.width, config.height
        )
        .into(),
    );

    Ok(GpuContext {
        surface,
        device,
        queue,
        config,
    })
}

/// Pick an sRGB swap-chain format when available, else the first supported.
fn pick_surface_format(caps: &wgpu::SurfaceCapabilities) -> wgpu::TextureFormat {
    caps.formats
        .iter()
        .copied()
        .find(|f| {
            matches!(
                f,
                wgpu::TextureFormat::Rgba8UnormSrgb | wgpu::TextureFormat::Bgra8UnormSrgb
            )
        })
        .unwrap_or_else(|| {
            caps.formats
                .first()
                .copied()
                .unwrap_or(wgpu::TextureFormat::Rgba8UnormSrgb)
        })
}

/// Load the initial scene: live `/api/scene` is the authoritative source (unified runtime).
/// No `scene.ron` fallback is used — the browser is a view over the editor's live world.
/// When the remote server is unavailable the renderer returns an error instead of
/// falling back to a static scene, ensuring the single `Engine/Schedule/World` host
/// is the sole source of truth.
async fn load_initial_scene() -> Result<SceneSnapshot, JsValue> {
    if let Some(live) = fetch_live_scene().await {
        console::log_1(
            &format!(
                "[ornis-wasm] live scene from /api/scene: version={}, sequence={}, {} entities, {} lights",
                live.version,
                live.sequence,
                live.scene.entities.len(),
                live.scene.environment().lights.len()
            )
            .into(),
        );
        return Ok(live);
    }

    console::log_1(
        &"[ornis-wasm] /api/scene unavailable — no fallback scene (unified runtime)".into(),
    );
    Err(JsValue::from_str(
        "/api/scene unavailable: start the editor server (cargo run --features editor-only) or use native showcase",
    ))
}

/// Mutable state carried across animation frames by the render loop.
struct FrameState<'a> {
    surface: wgpu::Surface<'a>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    renderer: Renderer3D,
    frame3d: RenderFrame3D,
    render_world: ReplicaGameWorld,
    mesh: ornis_render::Mesh,
    mesh_params: (u32, u32),
    instance_count: u32,
    /// Entity behind each uploaded instance (parallel to the GPU record
    /// order) — the outline flags map selection onto instance indices.
    instance_entities: Vec<Entity>,
    /// Flags last pushed to the render plan (idle frames skip the update).
    last_outline_flags: Vec<u32>,
    /// Browser sky binding: authored desc, sun, and the HDRI fetch.
    sky: WasmSky,
    /// Placed fog volumes of the active scene, blended per camera position.
    fog_volumes: Vec<ornis_assets::PlacedFogVolume>,
    /// `(priority, stable_id)` order of `fog_volumes`, sorted once per scene change.
    fog_order: Vec<usize>,
    /// Scene lights of the active scene for fog sun inscattering.
    fog_lights: Vec<ornis_assets::scene::LightDesc>,
    /// Gizmo tool state, drag and one-step undo.
    gizmo: GizmoRuntime,
    /// Authoritative mode observed on the previous frame; the gizmo undo is
    /// reset when the mode returns to Edit (Stop) so a Paused drag cannot
    /// write a simulated pose into the restored Edit world.
    last_mode: EditorMode,
    /// Pointer press edge (only a fresh press may start a gizmo drag).
    press: PressEdge,
    input: Rc<RefCell<InputState>>,
    poster: InputPoster,
    socket: InputSocket,
}

impl<'a> FrameState<'a> {
    /// Match the canvas (and surface) size to its parent element, scaled
    /// by the device pixel ratio so the backing store is HiDPI-sharp.
    fn handle_resize(&mut self, canvas: &web_sys::HtmlCanvasElement) {
        let dpr = device_pixel_ratio();
        // Publish the pointer scale for the orbit input system only when it
        // actually changes: browser pointer deltas are device pixels, and
        // rotation is CSS-anchored. Steady-state frames skip the write.
        let scale_changed = self
            .render_world
            .engine()
            .world()
            .resources()
            .get::<PointerDpr>()
            .is_none_or(|p| p.0 != dpr);
        if scale_changed {
            let _ = self
                .render_world
                .engine_mut()
                .world_mut()
                .resources_mut()
                .insert(PointerDpr(dpr));
        }
        // Only the parent box is scaled by the device pixel ratio: without a
        // parent the current backing store is already in device pixels and
        // scaling it again would grow it by `dpr` on every frame.
        let (pw, ph) = backing_size(
            canvas.parent_element().map(|p| element_border_px(&p)),
            (canvas.width(), canvas.height()),
            dpr,
        );
        if canvas.width() != pw || canvas.height() != ph {
            canvas.set_width(pw);
            canvas.set_height(ph);
            self.config.width = pw;
            self.config.height = ph;
            self.surface.configure(&self.device, &self.config);
            self.renderer.resize(&self.device, pw, ph);
            self.frame3d.set_surface_size(pw, ph);
            console::log_1(&format!("[ornis-wasm] resized surface to {}x{}", pw, ph).into());
        }
    }

    /// Rebuild the client ECS scene through the shared `Engine` schedule,
    /// extract its components and re-upload the resulting GPU snapshot. No
    /// device/surface recreation is needed for a live scene update.
    fn apply_live_scene(&mut self, live: &SceneSnapshot, applied_version: &Cell<u64>) {
        self.render_world.replace_scene(&live.scene);
        // The server owns the selection: mirror its marks on the fresh
        // handles and remember them, so `sync_selection` does not echo the
        // snapshot back as a `select` command.
        let selected = apply_live_marks(&mut self.render_world, &live.meta);
        LAST_SELECTED.with(|cell| cell.borrow_mut().mirror(selected));
        // Handles are rebuilt with the scene, so an in-flight drag refers to
        // dead entities; cancel it and re-apply the active tool's layout.
        self.gizmo.cancel();
        self.set_gizmo_grab(false);
        if let Some(store) = self.render_world.engine_mut().world_mut().store_mut() {
            apply_gizmo_visibility(store, visible_gizmo_mode(), gizmo_space());
        }
        self.render_world.frame(0.0);
        let gpu = build_gpu_scene(&self.device, &self.render_world, &live.scene);
        if gpu.mesh_params != self.mesh_params {
            self.mesh = gpu.mesh;
            self.mesh_params = gpu.mesh_params;
        }
        self.renderer
            .upload_materials(&self.device, &self.queue, &gpu.extracted.materials);
        self.renderer
            .upload_instances(&self.device, &self.queue, &gpu.extracted.instances);
        self.renderer
            .set_lights(&self.queue, live.scene.ambient, &gpu.lights);
        ornis_assets::collect_scene_fog_volumes_into(&live.scene, &mut self.fog_volumes);
        ornis_assets::sort_fog_volume_order(&self.fog_volumes, &mut self.fog_order);
        self.fog_lights.clone_from(&gpu.lights);
        sync_scene_sky(
            &mut self.renderer,
            &self.device,
            &self.queue,
            &mut self.sky,
            &live.scene,
        );
        sync_scene_fog_at(
            &self.renderer,
            &self.fog_volumes,
            &self.fog_order,
            &self.fog_lights,
            live.scene.view_camera().position,
        );
        self.instance_count = gpu.extracted.instances.len() as u32;
        self.instance_entities = gpu.extracted.instance_entities.clone();
        applied_version.set(live.version);
        console::log_1(
            &format!(
                "[ornis-wasm] live scene v{} applied through Engine/RenderFrame3D ({} instances)",
                live.version, self.instance_count
            )
            .into(),
        );
    }

    /// Forwards dirty gameplay input to the authoritative server world.
    ///
    /// Snapshots are taken *before* [`FrameState::sync_input`] clears the
    /// frame transients, so pointer/wheel deltas arrive intact.
    fn maybe_post_input(&mut self, frame_count: u64) {
        let should = self.poster.should_post(&self.input.borrow(), frame_count);
        if should {
            let body = input_snapshot_json(&self.input.borrow());
            if !self.socket.send(&body) {
                post_input_snapshot(body);
            }
            self.poster.mark_sent(&self.input.borrow(), frame_count);
        }
    }

    /// Move platform input into the browser-side Engine resource. The
    /// scheduled orbit-camera consumer and future browser systems then read
    /// the same snapshot without taking ownership of DOM events.
    fn sync_input(&mut self) {
        let snapshot = self.input.borrow().clone();
        if let Some(input) = self
            .render_world
            .engine_mut()
            .world_mut()
            .resources_mut()
            .get_mut::<InputState>()
        {
            *input = snapshot;
        }
        self.input.borrow_mut().clear_frame_transients();
    }

    /// Upload the orbit-derived camera for the current surface size.
    ///
    /// In `plane2d` the plane camera drives the frame through the same
    /// `camera_view_projection` seam (the K0a orthographic box from
    /// [`PlaneCamera::camera_view_params`]); in `perspective3d` the orbit
    /// camera renders exactly as before.
    fn update_camera(&mut self) {
        let size = (self.config.width, self.config.height);
        if VIEWPORT_MODE.with(|cell| cell.get()).is_plane() {
            let Some(plane) = read_plane_camera(self.render_world.engine()) else {
                return;
            };
            let (eye, target, up, projection, fov, near, far) = plane.camera_view_params();
            let view = CameraView {
                eye,
                target,
                up,
                projection,
                fov,
                near,
                far,
            };
            let (view_proj, cam_pos) = camera_view_projection(&view, size);
            self.renderer.set_camera(
                &self.queue,
                &view_proj.to_cols_array_2d(),
                cam_pos.to_array(),
            );
            sync_scene_fog_at(
                &self.renderer,
                &self.fog_volumes,
                &self.fog_order,
                &self.fog_lights,
                cam_pos,
            );
            return;
        }
        let Some(orbit) = read_orbit_camera(self.render_world.engine()) else {
            return;
        };
        let (view_proj, cam_pos) = camera_view_projection(&orbit.view_parameters(), size);
        self.renderer.set_camera(
            &self.queue,
            &view_proj.to_cols_array_2d(),
            cam_pos.to_array(),
        );
        sync_scene_fog_at(
            &self.renderer,
            &self.fog_volumes,
            &self.fog_order,
            &self.fog_lights,
            cam_pos,
        );
    }

    /// Mirrors a local `Selected` change upstream as one `select` command
    /// and logs it (`[ornis-wasm] selected …`).
    ///
    /// The change is sent on the frame that observes it (not per frame):
    /// snapshots mirror into `LAST_SELECTED` when applied, so server-driven
    /// selection never echoes back. Commands go over the WS socket with a
    /// `POST /api/command` fallback, like the input poster; the
    /// acknowledged selection moves only once one of them delivered, so a
    /// failed delivery is retried on a later frame.
    // qual:allow(test_quality, untested) reason: "browser send/console edge over a thread-local; SelectionSync, the command shape and server target are pinned by host tests"
    fn sync_selection(&mut self) {
        let store = self.render_world.engine().world().store();
        let current = store.map_or_else(Vec::new, selected_snapshot);
        let Some(ticket) = LAST_SELECTED.with(|cell| cell.borrow_mut().begin(&current)) else {
            return;
        };
        console::log_1(&format!("[ornis-wasm] selected {current:?}").into());
        let Some(target) = store.and_then(server_selection) else {
            // The selected entity has no authoritative id: there is no
            // command to deliver. Settle so the frame loop does not spin;
            // the next consistent snapshot resynchronizes the selection.
            settle_selection(ticket, true);
            return;
        };
        let body = select_command_json(target);
        if self.socket.send(&body) {
            settle_selection(ticket, true);
        } else {
            post_select_command(body, ticket);
        }
    }

    /// Applies queued toolbar requests (tool/space changes).
    // qual:allow(test_quality, untested) reason: "toolbar queue wiring; the drag machine and the command body are host-tested"
    fn apply_gizmo_requests(&mut self) {
        if apply_pending_gizmo(self.render_world.engine_mut()) {
            // A tool switch ends an in-flight drag instead of committing a
            // preview the user no longer sees — and the preview goes back
            // to the pre-drag transform: the server never saw it, so
            // leaving it on the replica would strand the object in an
            // intermediate pose.
            if self.gizmo.is_dragging() {
                self.rollback_gizmo_preview();
                self.gizmo.cancel();
                self.set_gizmo_grab(false);
            }
            // Handle visibility moved: show it in the same frame instead of
            // waiting for the next snapshot.
            self.upload_replica_instances();
        }
    }

    /// Turns press/move/release of the pointer into a gizmo drag preview and
    /// one `set_component` commit on release.
    // qual:allow(test_quality, untested) reason: "press/move/release edge wiring; the math it calls is host-tested"
    fn update_gizmo(&mut self) {
        // Play gates chrome off (E4): no drag begins, previews or commits.
        // An in-flight drag is rolled back — its preview was never committed,
        // so leaving it would strand the object in a pose the server discards
        // on Stop.
        if !editor_mode().chrome_runs() {
            if self.gizmo.is_dragging() {
                self.rollback_gizmo_preview();
                self.gizmo.cancel();
                self.set_gizmo_grab(false);
            }
            return;
        }
        let (pressed, pointer) = {
            let engine = self.render_world.engine();
            let input = engine.world().resources().get::<InputState>();
            (
                input.is_some_and(|input| input.button_down(MouseButton::Left)),
                input.map_or([0.0, 0.0], |input| input.pointer_position()),
            )
        };
        let edge = self.press.edge(pressed);
        let mode = gizmo_mode();
        let space = gizmo_space();
        if edge && mode != GizmoMode::Off && !self.gizmo.is_dragging() {
            let _ = self.begin_gizmo_drag(pointer, mode, space);
        }
        if !self.gizmo.is_dragging() {
            return;
        }
        if pressed {
            self.preview_gizmo_drag(pointer);
        } else {
            self.commit_gizmo_drag();
        }
    }

    /// Picks a matching handle and arms a drag (also suppresses the scene
    /// click for this press).
    // qual:allow(test_quality, untested) reason: "browser frame edge: picks through host-tested pick_gizmo and GizmoDrag"
    fn begin_gizmo_drag(&mut self, pointer: [f32; 2], mode: GizmoMode, space: GizmoSpace) -> bool {
        let prepared = {
            let engine = self.render_world.engine();
            let Some(store) = engine.world().store() else {
                return false;
            };
            let Some(camera) = engine.world().resources().get::<ViewportCamera>() else {
                return false;
            };
            let Ok(ray) = pick_ray(camera, pointer) else {
                return false;
            };
            let Ok(Some(hit)) = pick_gizmo(store, &ray, mode, space) else {
                return false;
            };
            let Some(handle) = store
                .read_lane::<GizmoHandle>()
                .and_then(|lane| lane.get(hit.entity()).copied())
            else {
                return false;
            };
            let Some(selected) = store
                .read_lane::<Selected>()
                .and_then(|lane| lane.entities.first().copied())
            else {
                return false;
            };
            let Some(transform) = store
                .read_lane::<TransformDesc>()
                .and_then(|lane| lane.get(selected).cloned())
            else {
                return false;
            };
            let Some(drag) = GizmoDrag::begin(&transform, handle, &ray) else {
                return false;
            };
            Some((drag, selected))
        };
        let Some((drag, selected)) = prepared else {
            return false;
        };
        self.gizmo.begin(drag, selected);
        self.set_gizmo_grab(true);
        true
    }

    /// Writes the drag preview onto the replica and moves the handles.
    // qual:allow(test_quality, untested) reason: "browser frame edge: writes the host-tested GizmoDrag preview"
    fn preview_gizmo_drag(&mut self, pointer: [f32; 2]) {
        let Some(selected) = self.gizmo.selected() else {
            return;
        };
        let Some(ray) = self.gizmo_ray(pointer) else {
            return;
        };
        self.gizmo.set_snap(snap_settings());
        let Some(transform) = self.gizmo.preview_transform(&ray) else {
            return;
        };
        let Some(store) = self.render_world.engine_mut().world_mut().store_mut() else {
            return;
        };
        if let Some(mut lane) = store.write_lane::<TransformDesc>() {
            lane.insert(selected, transform);
        }
        apply_gizmo_visibility(store, visible_gizmo_mode(), gizmo_space());
        self.upload_replica_instances();
    }

    /// Rolls the local preview back to the transform the drag started from.
    ///
    /// The preview was written to the replica lane but never committed, so
    /// abandoning the drag must restore the pre-drag transform (and re-lay
    /// the handles out) — otherwise the object stays in a pose the server
    /// never saw.
    fn rollback_gizmo_preview(&mut self) {
        let Some((selected, transform)) = self.gizmo.rollback() else {
            return;
        };
        if let Some(store) = self.render_world.engine_mut().world_mut().store_mut() {
            if let Some(mut lane) = store.write_lane::<TransformDesc>() {
                lane.insert(selected, transform);
            }
            apply_gizmo_visibility(store, visible_gizmo_mode(), gizmo_space());
        }
    }

    /// Re-extracts the replica and uploads instance transforms.
    ///
    /// Drag previews and tool switches write the local store directly; the
    /// shared renderer only re-uploads on a snapshot by default, so without
    /// this the viewport would show the drag one poll later.
    // qual:allow(test_quality, untested) reason: "browser GPU edge: reuses the host-tested extraction canon"
    fn upload_replica_instances(&mut self) {
        let extracted = self.render_world.frame_upload();
        self.renderer
            .upload_instances(&self.device, &self.queue, &extracted.instances);
        self.instance_count = extracted.instances.len() as u32;
        self.instance_entities = extracted.instance_entities;
    }

    /// Sends the released transform through `set_component` and clears the
    /// grab state.
    // qual:allow(test_quality, untested) reason: "browser frame edge: sends the host-tested set_component envelope"
    fn commit_gizmo_drag(&mut self) {
        let selected = self.gizmo.selected();
        // A click on a handle without motion commits nothing.
        let moved = self.gizmo.commit();
        let Some(selected) = selected else {
            self.set_gizmo_grab(false);
            return;
        };
        if !moved {
            self.set_gizmo_grab(false);
            return;
        }
        let committed = {
            let engine = self.render_world.engine();
            let store = engine.world().store();
            store.and_then(|store| {
                let transform = store.read_lane::<TransformDesc>()?.get(selected).cloned()?;
                let server = store
                    .read_lane::<ServerEntityId>()?
                    .get(selected)
                    .copied()?;
                Some((server, transform))
            })
        };
        if let Some((server, transform)) = committed {
            self.send_transform_command(server.id, server.generation, &transform);
        }
        self.set_gizmo_grab(false);
    }

    /// Ray through `pointer` from the replica picking camera.
    // qual:allow(test_quality, untested) reason: "browser frame edge: thin wrapper over host-tested pick_ray"
    fn gizmo_ray(&self, pointer: [f32; 2]) -> Option<ornis_editor::PickRay> {
        let engine = self.render_world.engine();
        let camera = engine.world().resources().get::<ViewportCamera>()?;
        pick_ray(camera, pointer).ok()
    }

    /// Sets the click-pipeline suppression flag.
    // qual:allow(test_quality, untested) reason: "browser frame edge: one resource flag write"
    fn set_gizmo_grab(&mut self, grabbed: bool) {
        if let Some(grab) = self
            .render_world
            .engine_mut()
            .world_mut()
            .resources_mut()
            .get_mut::<GizmoGrab>()
        {
            grab.0 = grabbed;
        }
    }

    /// Fire-and-forget `set_component` of one Transform (drag commit/undo).
    // qual:allow(test_quality, untested) reason: "browser transport edge: the envelope itself is host-tested"
    fn send_transform_command(&self, id: u32, generation: u32, transform: &TransformDesc) {
        let Some(body) = transform_command_json(id, generation, transform) else {
            console::log_1(&"[ornis-wasm] transform is not serializable — command dropped".into());
            return;
        };
        if !self.socket.send(&body) {
            post_json("/api/command", "POST /api/command", body, |_| {});
        }
    }

    /// Maps the authoritative selection marks onto per-instance outline
    /// flags (`0` none, `1` hover, `2` selected).
    ///
    /// Runs after each schedule frame, so local picking/hover changes show
    /// up in the same presented frame; the plan uploads the flags to the
    /// GPU. Selection and hover are exclusive lanes, so two lane reads
    /// answer every instance.
    // qual:allow(test_quality, untested) reason: "browser frame edge; the flag mapping it delegates to is pinned by outline_flags_map_selection_and_hover_to_instances"
    fn refresh_outline(&mut self) {
        let Some(store) = self.render_world.engine().world().store() else {
            return;
        };
        let flags = outline_flags(store, &self.instance_entities);
        if flags != self.last_outline_flags {
            self.frame3d.set_outline_flags(&flags);
            self.last_outline_flags = flags;
        }
    }

    /// Draw one frame into the given swap-chain view through the shared
    /// [`RenderFrame3D`] plan, not the legacy `render_scene` shortcut.
    fn draw(&mut self, target_view: &wgpu::TextureView) {
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("render_encoder"),
            });
        self.frame3d.render(
            RenderContext {
                device: &self.device,
                queue: &self.queue,
                encoder: &mut encoder,
                target: target_view,
            },
            &self.renderer,
            &self.mesh,
            self.instance_count,
        );
        self.queue.submit(std::iter::once(encoder.finish()));
    }

    /// Reconfigure a surface whose configuration was lost or outdated.
    fn reconfigure(&mut self) {
        self.surface.configure(&self.device, &self.config);
    }
}

/// Reconciles the gizmo with an authoritative mode change. Returning to
/// Edit (Stop) abandons an in-flight drag (its preview is rolled back
/// first). Any mode change also re-lays the handles in the same frame —
/// Play collapses them (chrome off), Edit/Paused shows the active tool
/// again.
// qual:allow(test_quality, untested) reason: "browser mode-edge wiring; the cancel invariant is host-tested on GizmoRuntime"
fn sync_gizmo_mode(frame: &mut FrameState<'_>) {
    let mode = editor_mode();
    if mode == frame.last_mode {
        return;
    }
    frame.last_mode = mode;
    if mode.is_edit() {
        if frame.gizmo.is_dragging() {
            frame.rollback_gizmo_preview();
        }
        frame.gizmo.cancel();
        frame.set_gizmo_grab(false);
    }
    if let Some(store) = frame.render_world.engine_mut().world_mut().store_mut() {
        apply_gizmo_visibility(store, visible_gizmo_mode(), gizmo_space());
    }
    frame.upload_replica_instances();
}

/// Log milestone frame counts: the very first frame and periodic heartbeats.
fn log_frame_milestone(frame_count: u64, config: &wgpu::SurfaceConfiguration, instances: u32) {
    if frame_count == 1 {
        console::log_1(
            &format!(
                "[ornis-wasm] first frame rendered ({}x{}, {} instances)",
                config.width, config.height, instances
            )
            .into(),
        );
    } else if frame_count.is_multiple_of(FRAME_HEARTBEAT_INTERVAL) {
        console::log_1(&format!("[ornis-wasm] frame {frame_count} rendered").into());
    }
}

/// Whether a candidate snapshot is newer than both the applied and queued
/// versions. The server's version is monotonic; rejecting older responses
/// prevents an out-of-order fetch from rolling the viewport back.
fn accept_live_scene_version(
    applied_version: u64,
    pending_version: Option<u64>,
    candidate_version: u64,
) -> bool {
    candidate_version > applied_version
        && pending_version.is_none_or(|pending| candidate_version > pending)
}

/// Kick off a `/api/scene` poll unless one is already in flight. Deposits a
/// newer parsed scene into `pending_scene`; cleared on completion.
fn poll_live_scene(
    pending_scene: &Rc<RefCell<Option<SceneSnapshot>>>,
    fetch_in_flight: &Rc<Cell<bool>>,
    applied_version: &Rc<Cell<u64>>,
) {
    fetch_in_flight.set(true);
    let pending_scene = pending_scene.clone();
    let fetch_in_flight = fetch_in_flight.clone();
    let applied_version = applied_version.clone();
    wasm_bindgen_futures::spawn_local(async move {
        if let Some(live) = fetch_live_scene().await {
            let applied = applied_version.get();
            let pending = pending_scene.borrow().as_ref().map(|scene| scene.version);
            if accept_live_scene_version(applied, pending, live.version) {
                console::log_1(
                    &format!(
                        "[ornis-wasm] /api/scene changed: v{} -> v{} (sequence {})",
                        applied, live.version, live.sequence
                    )
                    .into(),
                );
                *pending_scene.borrow_mut() = Some(live);
            }
        }
        fetch_in_flight.set(false);
    });
}

/// Non-GPU handles shared with the render-loop closure.
struct LoopHandles {
    window: web_sys::Window,
    canvas: web_sys::HtmlCanvasElement,
    pending_scene: Rc<RefCell<Option<SceneSnapshot>>>,
    fetch_in_flight: Rc<Cell<bool>>,
    live_mode: bool,
    input: Rc<RefCell<InputState>>,
    socket: InputSocket,
    sky: WasmSky,
    fog_volumes: Vec<ornis_assets::PlacedFogVolume>,
    fog_order: Vec<usize>,
    fog_lights: Vec<ornis_assets::scene::LightDesc>,
}

/// One finished HDRI fetch, kept with the path that was requested.
enum HdriFetch {
    /// The response body.
    Bytes { path: String, bytes: Vec<u8> },
    /// The request failed. The path is kept so a later scene can start its own fetch.
    Failed { path: String },
}

/// Browser sky state: the authored description, the sun, and the HDRI fetch.
struct WasmSky {
    desc: ornis_assets::scene::SkyDesc,
    sun: ornis_core::units::UnitVec3,
    pending: Rc<RefCell<Option<HdriFetch>>>,
    fetch: Rc<Cell<bool>>,
    /// Path of the fetch that was started most recently.
    requested: Rc<RefCell<Option<String>>>,
    /// Path whose fetch failed while it was still the current sky.
    failed: Option<String>,
}

impl WasmSky {
    fn new(desc: ornis_assets::scene::SkyDesc, sun: ornis_core::units::UnitVec3) -> Self {
        Self {
            desc,
            sun,
            pending: Rc::new(RefCell::new(None)),
            fetch: Rc::new(Cell::new(false)),
            requested: Rc::new(RefCell::new(None)),
            failed: None,
        }
    }
}

/// Installs the editor domain on the replica, the plane camera and the
/// initial snapshot marks (selection/hover) before the first frame.
///
/// Browser-only construction edge; the pieces it wires (`apply_live_marks`,
/// `install_plane_camera`, `install_editor`) are host-tested individually.
// qual:allow(test_quality, untested) reason: "browser construction edge; delegates to host-tested installers and mark mirroring"
fn init_editor_replica(
    render_world: &mut ReplicaGameWorld,
    meta: &[SnapshotEntityMeta],
    canvas: &web_sys::HtmlCanvasElement,
) {
    // Editor domain on the replica: click/hover picking plus the plane
    // camera. `Perspective3d` stays the active mode, so orbit input works
    // exactly as before until `set_viewport_mode("plane2d")`.
    install_editor(render_world.engine_mut());
    // Gate picking off in Play (E4): the replica mirrors the authoritative
    // mode, so chrome stops when the server starts simulating.
    install_replica_chrome_gate(render_world.engine_mut());
    {
        let engine = render_world.engine_mut();
        if let Some(orbit) = read_orbit_camera(engine) {
            let view = orbit.view_parameters();
            if let Some(plane) = PlaneCamera::from_camera_view(
                view.eye,
                view.target,
                view.projection,
                view.fov,
                view.near,
                view.far,
                [canvas.width() as f32, canvas.height() as f32],
            ) {
                install_plane_camera(engine, plane);
            }
        }
    }
    // The initial snapshot carries the authoritative selection too: mirror
    // it before the first frame so the replica and tree agree immediately.
    let selected = apply_live_marks(render_world, meta);
    LAST_SELECTED.with(|cell| cell.borrow_mut().mirror(selected));
    // Show only the active tool's handle set from the first frame.
    if let Some(store) = render_world.engine_mut().world_mut().store_mut() {
        apply_gizmo_visibility(store, visible_gizmo_mode(), gizmo_space());
    }
    render_world.frame(0.0);
}

/// Browser entry point: initializes WebGPU on the canvas with `canvas_id`,
/// loads the initial scene (`/api/scene` or the compiled-in fallback), and
/// spawns the render loop with orbit controls and live scene polling.
///
/// # Errors
///
/// Returns a `JsValue` error if the canvas is missing, WebGPU initialization
/// or scene loading fails, or no `window` object is available.
// The wasm-bindgen export is called from JS, not from Rust.
#[allow(dead_code)]
#[wasm_bindgen]
pub async fn start_renderer(canvas_id: String) -> Result<(), JsValue> {
    console::log_1(&format!("[ornis-wasm] init canvas={}", canvas_id).into());

    let canvas = get_canvas(&canvas_id)?;
    resize_canvas_to_parent(&canvas);

    let instance = make_instance();
    let ctx = init_webgpu(&instance, &canvas).await?;

    let SceneSnapshot {
        scene,
        version: initial_version,
        meta,
        ..
    } = load_initial_scene().await?;
    let live_mode = true;
    // Keep the browser-side ECS explicitly separate from the server's
    // authoritative world: the serialized scene crosses the boundary once,
    // then the same `GameWorld` frame contract as native is used locally
    // through the `Replica` role.
    let initial_env = scene.environment();
    let initial_sky = WasmSky::new(initial_env.sky, sky_sun(&scene));
    let initial_fog_volumes = scene.fog_volumes();
    let mut initial_fog_order = Vec::new();
    ornis_assets::sort_fog_volume_order(&initial_fog_volumes, &mut initial_fog_order);
    let initial_fog_lights = initial_env.lights;
    let mut render_world = ReplicaGameWorld::from_scene_replica(&scene);
    // The active `Camera` component wins over the legacy root camera.
    render_world.spawn(OrbitCamera::from_desc(&scene.view_camera()));
    init_editor_replica(&mut render_world, &meta, &canvas);
    let gpu_scene = build_gpu_scene(&ctx.device, &render_world, &scene);
    let renderer = Renderer3D::new(&ctx.device, &ctx.config, 1);
    renderer.set_anti_alias(AntiAliasMode::Fxaa); // WASM has no hardware MSAA.
    sync_scene_fog_at(
        &renderer,
        &initial_fog_volumes,
        &initial_fog_order,
        &initial_fog_lights,
        scene.view_camera().position,
    );
    let location = web_sys::window().map(|window| window.location());
    let search = location.and_then(|location| location.search().ok());
    let search = search.unwrap_or_default();
    renderer.set_frame_culling(frame_culling_from_query(&search));
    renderer.set_detail_culling(detail_culling_from_query(&search));
    let frame3d = RenderFrame3D::new_with_aa_outline(
        ctx.config.format,
        (ctx.config.width, ctx.config.height),
        Technique::Hybrid,
        ornis_render::Bloom::Off,
        ornis_render::AaWiring::new(AntiAliasMode::Fxaa),
    );

    // Client-side input: orbit pointer/wheel plus gameplay keys share one
    // backend-neutral InputState; the camera and future browser systems
    // read it through the Engine schedule.
    let input = setup_input(&canvas);

    // Live-update plumbing (single-threaded): the render loop spawns a
    // fetch every LIVE_POLL_INTERVAL_FRAMES; the fetch task deposits the
    // parsed scene into `pending_scene` and the loop applies it on the next
    // frame, so the renderer/device are only ever touched by the loop.
    let handles = LoopHandles {
        window: web_sys::window().ok_or("no window")?,
        canvas,
        pending_scene: Rc::new(RefCell::new(None)),
        fetch_in_flight: Rc::new(Cell::new(false)),
        live_mode,
        input,
        socket: InputSocket::connect(),
        sky: initial_sky,
        fog_volumes: initial_fog_volumes,
        fog_order: initial_fog_order,
        fog_lights: initial_fog_lights,
    };

    spawn_render_loop(
        handles,
        ctx,
        renderer,
        frame3d,
        render_world,
        gpu_scene,
        initial_version,
    )?;
    Ok(())
}

/// Build and leak the requestAnimationFrame closure driving the render loop.
/// The closures are leaked intentionally so the JS callback stays valid.
#[allow(clippy::too_many_arguments)]
fn spawn_render_loop(
    handles: LoopHandles,
    ctx: GpuContext,
    renderer: Renderer3D,
    frame3d: RenderFrame3D,
    render_world: ReplicaGameWorld,
    gpu_scene: GpuScene,
    initial_version: u64,
) -> Result<(), JsValue> {
    renderer.upload_materials(&ctx.device, &ctx.queue, &gpu_scene.extracted.materials);
    renderer.upload_instances(&ctx.device, &ctx.queue, &gpu_scene.extracted.instances);
    renderer.set_lights(&ctx.queue, gpu_scene.ambient, &gpu_scene.lights);

    let applied_version = Rc::new(Cell::new(initial_version));

    let LoopHandles {
        window,
        canvas,
        pending_scene,
        fetch_in_flight,
        live_mode,
        input,
        socket,
        sky,
        fog_volumes,
        fog_order,
        fog_lights,
    } = handles;

    let mut frame = FrameState {
        surface: ctx.surface,
        device: ctx.device,
        queue: ctx.queue,
        config: ctx.config,
        renderer,
        frame3d,
        render_world,
        mesh: gpu_scene.mesh,
        mesh_params: gpu_scene.mesh_params,
        instance_count: gpu_scene.extracted.instances.len() as u32,
        instance_entities: gpu_scene.extracted.instance_entities.clone(),
        last_outline_flags: Vec::new(),
        sky,
        fog_volumes,
        fog_order,
        fog_lights,
        gizmo: GizmoRuntime::default(),
        last_mode: EditorMode::Edit,
        press: PressEdge::default(),
        input,
        poster: InputPoster::new(),
        socket,
    };
    // The initial scene is already on the replica; bind its sky before the
    // first frame. HDRI bytes arrive asynchronously and bind on a later frame.
    bind_current_sky(
        &mut frame.renderer,
        &frame.device,
        &frame.queue,
        &mut frame.sky,
    );

    let f: FrameCallback = Rc::new(RefCell::new(None));
    let f_clone = f.clone();

    let window_for_loop = window.clone();
    let mut frame_count: u64 = 0;
    let f_inner = f.clone();

    *f_clone.borrow_mut() = Some(Closure::new(move || {
        frame.handle_resize(&canvas);
        frame.maybe_post_input(frame_count);
        frame.sync_input();
        // Mode switches run before the schedule so the frame sees the
        // switched camera. The closure body is not statically analyzed;
        // the switch itself is host-tested via `apply_mode_request`.
        if let Some(request) = PENDING_MODE.with(|cell| cell.take()) {
            let size = (frame.config.width, frame.config.height);
            if apply_mode_request(frame.render_world.engine_mut(), request, size) {
                console::log_1(
                    &format!("[ornis-wasm] viewport mode -> {}", request.as_str()).into(),
                );
            }
        }
        // Publish the picking camera before the schedule so the frame's
        // pick systems see the current mode. The seams are resource I/O
        // over the bare engine — host-tested; only the selection log
        // stays a browser-only console edge.
        let size = (frame.config.width, frame.config.height);
        sync_picking_camera(frame.render_world.engine_mut(), size);
        sync_gizmo_mode(&mut frame);
        frame.apply_gizmo_requests();
        frame.update_gizmo();
        frame.sync_selection();
        // Refresh the mode resource the picking gate reads before the frame.
        sync_editor_mode(frame.render_world.engine_mut());
        frame.render_world.frame(DT);

        // ── Live scene polling (~1/s) ────────────────────────────────
        if live_mode
            && frame_count.is_multiple_of(LIVE_POLL_INTERVAL_FRAMES)
            && !fetch_in_flight.get()
        {
            poll_live_scene(&pending_scene, &fetch_in_flight, &applied_version);
        }

        // Apply a freshly polled scene, if any.
        if let Some(live) = pending_scene.borrow_mut().take() {
            frame.apply_live_scene(&live, &applied_version);
        }

        apply_pending_hdri(
            &mut frame.renderer,
            &frame.device,
            &frame.queue,
            &mut frame.sky,
        );
        frame.update_camera();
        // Refresh the overlay JSON now that `frame(DT)` has applied this
        // frame's pan/zoom — publishing it earlier left the grid one
        // frame behind the camera.
        refresh_viewport_state_json(frame.render_world.engine_mut(), size);

        match frame.surface.get_current_texture() {
            // Surface lost its configuration — reconfigure and retry next frame.
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                frame.reconfigure();
            }
            // Skip frame, will retry next animation frame.
            wgpu::CurrentSurfaceTexture::Timeout
            | wgpu::CurrentSurfaceTexture::Occluded
            | wgpu::CurrentSurfaceTexture::Validation => {}
            wgpu::CurrentSurfaceTexture::Success(presentable)
            | wgpu::CurrentSurfaceTexture::Suboptimal(presentable) => {
                let view = presentable
                    .texture
                    .create_view(&wgpu::TextureViewDescriptor::default());

                frame.refresh_outline();
                frame.draw(&view);
                frame.queue.present(presentable);

                frame_count += 1;
                log_frame_milestone(frame_count, &frame.config, frame.instance_count);
            }
        }

        // Schedule next frame
        let borrow = f_inner.borrow();
        if let Some(cb) = borrow.as_ref() {
            let _ = window_for_loop.request_animation_frame(cb.as_ref().unchecked_ref());
        }
    }));

    {
        let borrow = f_clone.borrow();
        let Some(cb) = borrow.as_ref() else {
            return Err(JsValue::from_str("render loop callback missing"));
        };
        window.request_animation_frame(cb.as_ref().unchecked_ref())?;
    }

    std::mem::forget(f);
    std::mem::forget(f_clone);

    Ok(())
}

/// Fetch a URL and return its response body as a string, or `None` on any
/// network / status / decoding failure.
/// Binds the current sky description. HDRI mode starts a byte fetch.
fn sync_scene_sky(
    renderer: &mut Renderer3D,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    sky: &mut WasmSky,
    scene: &Scene,
) {
    let next = scene.environment().sky;
    if sky.desc.mode != next.mode || sky.desc.hdri != next.hdri {
        sky.failed = None;
    }
    sky.desc = next;
    sky.sun = sky_sun(scene);
    bind_current_sky(renderer, device, queue, sky);
}

/// Blends the scene's fog volumes at `camera_pos` and pushes the resulting
/// [`ornis_render::frame_passes::FogState`] to the renderer (#165).
fn sync_scene_fog_at(
    renderer: &Renderer3D,
    volumes: &[ornis_assets::PlacedFogVolume],
    order: &[usize],
    lights: &[ornis_assets::scene::LightDesc],
    camera_pos: glam::Vec3,
) {
    if volumes.is_empty() {
        if renderer.is_fog_enabled() {
            renderer.set_fog(ornis_render::frame_passes::FogState::Disabled);
        }
        return;
    }
    let desc = ornis_assets::blend_fog_volumes_in_order(volumes, order, camera_pos);
    renderer.set_fog(ornis_render::fog::fog_state_from_desc(&desc, lights));
}

/// Applies the current sky. Missing HDRI bytes leave the previous sky until
/// the fetch completes.
fn bind_current_sky(
    renderer: &mut Renderer3D,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    sky: &mut WasmSky,
) {
    renderer.set_sky_face_size(sky.desc.face_size);
    match sky.desc.mode.as_str() {
        "procedural" => {
            let source = SkySource::Procedural {
                turbidity: sky.desc.turbidity,
                intensity: sky.desc.intensity,
            };
            if let Err(error) = renderer.set_sky(device, queue, source, sky.sun) {
                console::warn_1(&format!("[ornis-wasm] sky bake failed: {error}").into());
            }
        }
        "hdri" => bind_hdri_sky(renderer, device, queue, sky),
        _ => {
            if let Err(error) = renderer.set_sky(device, queue, SkySource::Off, sky.sun) {
                console::warn_1(&format!("[ornis-wasm] sky off failed: {error}").into());
            }
        }
    }
}

fn bind_hdri_sky(
    renderer: &mut Renderer3D,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    sky: &mut WasmSky,
) {
    let decoded = renderer.sky_hdri_bytes(&sky.desc.hdri).map(hdri_from_bytes);
    if let Some(decoded) = decoded {
        match decoded {
            Ok(source) => {
                if let Err(error) = renderer.set_sky(device, queue, source, sky.sun) {
                    console::warn_1(&format!("[ornis-wasm] sky bake failed: {error}").into());
                }
            }
            Err(error) => {
                console::warn_1(&format!("[ornis-wasm] HDRI decode failed: {error}").into());
            }
        }
        return;
    }
    if sky.fetch.get() {
        return;
    }
    // The same path already failed. Retrying it every bind would spin.
    if sky.failed.as_deref() == Some(sky.desc.hdri.as_str()) {
        return;
    }
    let path = sky.desc.hdri.clone();
    *sky.requested.borrow_mut() = Some(path.clone());
    // Host tests compile this crate for the native target, where
    // `spawn_local` panics. The browser build starts the fetch below.
    if !cfg!(target_arch = "wasm32") {
        return;
    }
    sky.fetch.set(true);
    let pending = sky.pending.clone();
    let in_flight = sky.fetch.clone();
    wasm_bindgen_futures::spawn_local(async move {
        let url = format!("/api/asset?path={}", js_sys::encode_uri_component(&path));
        let done = match fetch_api_bytes(&url).await {
            Some(bytes) => HdriFetch::Bytes { path, bytes },
            None => {
                console::warn_1(&format!("[ornis-wasm] HDRI fetch failed: {path}").into());
                HdriFetch::Failed { path }
            }
        };
        *pending.borrow_mut() = Some(done);
        in_flight.set(false);
    });
}

/// Registers fetched HDRI bytes and binds the sky.
fn apply_pending_hdri(
    renderer: &mut Renderer3D,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    sky: &mut WasmSky,
) {
    let Some(fetched) = sky.pending.borrow_mut().take() else {
        return;
    };
    match fetched {
        HdriFetch::Bytes { path, bytes } if sky.desc.mode == "hdri" && path == sky.desc.hdri => {
            sky.failed = None;
            renderer.set_sky_hdri_bytes(path, bytes);
            bind_current_sky(renderer, device, queue, sky);
        }
        HdriFetch::Failed { path } if sky.desc.mode == "hdri" && path == sky.desc.hdri => {
            // Remember the failure so the next frame does not fetch it again.
            sky.failed = Some(path);
        }
        HdriFetch::Bytes { .. } | HdriFetch::Failed { .. } => {
            // The scene moved on. Drop this result and bind what it asks for now.
            sky.failed = None;
            bind_current_sky(renderer, device, queue, sky);
        }
    }
}

fn sky_sun(scene: &Scene) -> ornis_core::units::UnitVec3 {
    scene
        .environment()
        .lights
        .iter()
        .find_map(|light| match light {
            ornis_assets::scene::LightDesc::Directional { direction, .. } => Some(*direction),
            _ => None,
        })
        .unwrap_or(ornis_core::units::UnitVec3::Y)
}

/// Fetch a URL and return its response body as bytes, or `None` on failure.
async fn fetch_api_bytes(url: &str) -> Option<Vec<u8>> {
    // Host tests compile this crate for the native target, where `web_sys`
    // statics panic. The browser build continues into the fetch below.
    if !cfg!(target_arch = "wasm32") {
        let _ = url;
        return None;
    }
    let window = web_sys::window()?;
    let resp_value = wasm_bindgen_futures::JsFuture::from(window.fetch_with_str(url))
        .await
        .ok()?;
    let resp: web_sys::Response = resp_value.dyn_into().ok()?;
    if !resp.ok() {
        return None;
    }
    let buffer = wasm_bindgen_futures::JsFuture::from(resp.array_buffer().ok()?)
        .await
        .ok()?;
    Some(js_sys::Uint8Array::new(&buffer).to_vec())
}

async fn fetch_api_text(url: &str) -> Option<String> {
    let window = web_sys::window()?;
    let resp_value = wasm_bindgen_futures::JsFuture::from(window.fetch_with_str(url))
        .await
        .ok()?;
    let resp: web_sys::Response = resp_value.dyn_into().ok()?;
    if !resp.ok() {
        return None;
    }
    let text = wasm_bindgen_futures::JsFuture::from(resp.text().ok()?)
        .await
        .ok()?;
    text.as_string()
}

#[cfg(test)]
mod integration_tests {
    use super::*;
    use ornis_render::MaterialIdx;

    /// The `/api/scene` contract payload, shared with the parser's own tests
    /// through one data file (`crates/app/tests/fixtures/api_scene.json`): the
    /// JSON → lanes → `frame_upload` chain is pinned against the same bytes
    /// both crates assert on.
    const FULL_CONTRACT: &str = include_str!("../../app/tests/fixtures/api_scene.json");

    /// `editor-v2/viewport.js`, embedded at compile time.
    ///
    /// `include_str!` rather than a runtime `read_to_string`: the path is
    /// resolved relative to this file, so the test works under `cargo test`
    /// from any working directory *and* when the test binary runs on wasm32
    /// (where `std::fs` has no real filesystem). It is also what keeps the
    /// assertions below honest — see the adapter test.
    const VIEWPORT_JS: &str = include_str!("../../../editor-v2/viewport.js");

    /// The adapter-failure message is a contract with the page, and the page
    /// keeps its own copy of the string. This asserts `viewport.js` declares
    /// exactly the Rust constant — so a rename on either side breaks a test
    /// instead of silently turning every "no adapter" into a red canvas (or,
    /// worse, every adapter mention into a help blurb).
    #[test]
    fn the_page_recognises_exactly_this_adapter_message() {
        let declaration = format!("const ADAPTER_NOT_FOUND = '{}';", ADAPTER_NOT_FOUND);
        assert!(
            VIEWPORT_JS.contains(&declaration),
            "viewport.js must declare {declaration:?} — the page matches this exact \
             string to detect an environment without WebGPU"
        );
        // And it must compare exactly, not by substring: `includes`/regex would
        // swallow real defects that merely mention an adapter.
        assert!(
            VIEWPORT_JS.contains("=== ADAPTER_NOT_FOUND"),
            "viewport.js must compare the adapter message with === (not includes/regex)"
        );
        assert!(
            !VIEWPORT_JS.contains(".includes(ADAPTER_NOT_FOUND)")
                && !VIEWPORT_JS.contains("test(ADAPTER_NOT_FOUND)"),
            "a substring or regex match would classify real defects as environment limits"
        );
    }

    /// The adapter request the page makes before loading the module must ask
    /// for the same adapter this crate renders on, or the pre-flight check
    /// could validate one GPU while the renderer uses another.
    ///
    /// The comparison is against [`POWER_PREFERENCE`] itself, not against a
    /// string copied into this test: a literal check would match its own text
    /// through `include_str!` and could never fail. Changing
    /// `POWER_PREFERENCE` to `LowPower` therefore breaks this test until the
    /// page is updated with it.
    #[test]
    fn the_page_requests_the_high_performance_adapter() {
        // `wgpu::PowerPreference` is `#[non_exhaustive]` on native but
        // exhaustive on wasm32, so the wildcard arm is only needed (and only
        // warned about) on the host. `allow` keeps both targets warning-free
        // while a future variant still fails loudly on the host that has one.
        #[allow(unreachable_patterns)]
        let expected = match POWER_PREFERENCE {
            wgpu::PowerPreference::HighPerformance => "high-performance",
            wgpu::PowerPreference::LowPower => "low-power",
            // `None` means "no preference", which is not a value the page can
            // meaningfully mirror; a future variant must extend this match.
            wgpu::PowerPreference::None => "none",
            _ => panic!("new PowerPreference variant: teach the page about it"),
        };
        let probe = format!("powerPreference: '{expected}'");
        assert!(
            VIEWPORT_JS.contains(&probe),
            "the pre-flight adapter query must use {{ {probe} }}, matching POWER_PREFERENCE"
        );
    }

    /// The off-browser fallback of `device_pixel_ratio`: host builds never
    /// touch `web_sys::window()` (it panics on non-wasm targets), so the
    /// wire and the surface math see the documented `1.0`.
    #[test]
    fn native_device_pixel_ratio_falls_back_to_one() {
        assert_eq!(device_pixel_ratio(), 1.0);
    }

    /// The pure scale clamp shared by the wasm and host paths: missing
    /// window, NaN, negatives and sub-1 fractional ratios all resolve to
    /// the CSS-pixel floor, real HiDPI ratios pass through.
    #[test]
    fn effective_dpr_clamps_and_falls_back() {
        assert_eq!(effective_dpr(None), 1.0);
        assert_eq!(effective_dpr(Some(2.0)), 2.0);
        assert_eq!(effective_dpr(Some(1.5)), 1.5);
        assert_eq!(effective_dpr(Some(0.5)), 1.0);
        assert_eq!(effective_dpr(Some(-3.0)), 1.0);
        assert_eq!(effective_dpr(Some(f64::NAN)), 1.0);
    }

    /// The scale the wasm adapter applies to CSS-pixel pointer offsets
    /// must be the *measured* backing-store ratio, not the nominal
    /// `devicePixelRatio`: the backing store is truncated to whole device
    /// pixels, so on fractional layouts the nominal ratio overshoots and
    /// the pointer drifts off the grid line it should hit (`1392.9` CSS
    /// px at dpr `1.25` give a `1741` px backing store, so the measured
    /// scale is `≈ 1.24991`). A canvas without a laid-out box keeps the
    /// nominal ratio, and an empty backing store must never divide by
    /// zero.
    #[test]
    fn measured_display_scale_uses_the_backing_store_ratio() {
        let measured = measured_display_scale(1741, 1392.9, 1.0);
        assert!(
            (measured - 1.24991).abs() < 1e-4,
            "measured scale {measured} must follow the backing store"
        );
        assert!(
            measured < 1.25,
            "the truncated backing store must scale below the nominal dpr"
        );
        // Integer CSS boxes keep the nominal ratio exactly.
        assert_eq!(measured_display_scale(2784, 1392.0, 1.0), 2.0);
        // No laid-out box yet, empty backing store, non-finite width.
        assert_eq!(measured_display_scale(0, 0.0, 1.25), 1.25);
        assert_eq!(measured_display_scale(1741, 0.0, 1.25), 1.25);
        assert_eq!(measured_display_scale(1741, f32::NAN, 1.25), 1.25);
        // An empty backing store and a non-finite CSS box both fall back to
        // the nominal ratio instead of dividing by zero or by infinity.
        assert_eq!(measured_display_scale(0, 100.0, 1.25), 1.25);
        assert_eq!(measured_display_scale(1741, f32::INFINITY, 1.25), 1.25);
    }

    /// The backing store follows the parent element's CSS box scaled by the
    /// device pixel ratio. A canvas detached from the DOM has no parent
    /// box, and its current backing store is already in device pixels —
    /// scaling it again would grow the store by `dpr` on every frame.
    #[test]
    fn backing_size_scales_the_parent_box_and_keeps_a_detached_canvas() {
        // Parent present: the CSS box becomes device pixels.
        assert_eq!(
            backing_size(Some((800.0, 600.0)), (0, 0), 1.25),
            (1000, 750)
        );
        // A collapsed parent box still yields a usable one-pixel store.
        assert_eq!(backing_size(Some((0.0, 0.0)), (0, 0), 2.0), (1, 1));
        // Detached canvas: the current backing store is kept as is.
        let current = (800, 600);
        assert_eq!(backing_size(None, current, 1.25), current);
        // Idempotent: a repeated call on the previous result is stable.
        let once = backing_size(None, current, 1.25);
        assert_eq!(backing_size(None, once, 1.25), once);
    }

    #[test]
    fn live_snapshot_crosses_serialization_boundary_into_shared_game_world() {
        let live =
            ornis_app::parse_scene_json(FULL_CONTRACT).expect("the shared API contract must parse");
        let mut render_world = ReplicaGameWorld::from_scene_replica(&live.scene);

        assert_eq!(render_world.entity_count(), live.scene.entities.len());
        // X4: no scheduled extraction system — the lanes are read directly.
        assert_eq!(render_world.engine().schedule().len(), 0);

        render_world.frame(0.0);
        let extracted = render_world.frame_upload();

        assert_eq!(extracted.mesh_params, (32, 24));
        assert_eq!(extracted.materials.len(), live.scene.entities.len());
        assert_eq!(extracted.instances.len(), live.scene.entities.len());
        assert_eq!(
            extracted.instances[0].material_index,
            MaterialIdx::from_raw(0)
        );
        assert_eq!(
            extracted.instances[0].model_matrix.w_axis.truncate(),
            glam::Vec3::new(-5.6, 0.0, 0.0)
        );
    }

    #[test]
    fn live_marks_mirror_selection_and_map_server_ids() {
        let live =
            ornis_app::parse_scene_json(FULL_CONTRACT).expect("the shared API contract must parse");
        let mut render_world = ReplicaGameWorld::new_replica();
        install_editor(render_world.engine_mut());
        render_world.replace_scene(&live.scene);

        let selected = apply_live_marks(&mut render_world, &live.meta);
        let store = render_world.engine().world().store().expect("store");
        assert_eq!(selected, selected_snapshot(store));
        assert_eq!(
            server_selection(store),
            Some(Some((4, 2))),
            "the replica maps its local handle back to the server id"
        );

        // A snapshot without selected marks clears the replica selection;
        // the outbound command is then an explicit clear.
        let cleared = vec![SnapshotEntityMeta::default()];
        assert!(apply_live_marks(&mut render_world, &cleared).is_empty());
        let store = render_world.engine().world().store().expect("store");
        assert_eq!(server_selection(store), Some(None));
    }

    /// Gizmo chrome from the snapshot reaches the replica: the
    /// `GizmoHandle` lane is attached positionally and the active
    /// mode/space set is laid out while the rest collapses.
    #[test]
    fn live_marks_attach_gizmo_handles_and_apply_active_visibility() {
        let json = r#"{
            "version": 1,
            "entities": [
                {
                    "id": 0, "generation": 0,
                    "editor": {"editor_only": false, "selected": true, "hovered": false},
                    "components": {
                        "Transform": {"translation":[0,0,0],"rotation":[0,0,0,1],"scale":[1,1,1]},
                        "Mesh": {"Sphere": {"radius":1.0,"segments":8,"rings":6}},
                        "Material": {"Dielectric": {"base_color":[1,1,1],"roughness":0.5}}
                    }
                },
                {
                    "id": 1, "generation": 0,
                    "editor": {"editor_only": true, "selected": false, "hovered": false},
                    "components": {
                        "Transform": {"translation":[0,0,0],"rotation":[0,0,0,1],"scale":[0,0,0]},
                        "Mesh": {"Box": {"size": [1.0, 1.0, 1.0]}},
                        "Material": {"Dielectric": {"base_color":[0.85,0.2,0.2],"roughness":0.5}},
                        "GizmoHandle": {"mode": "move", "space": "world", "axis": "x"}
                    }
                },
                {
                    "id": 2, "generation": 0,
                    "editor": {"editor_only": true, "selected": false, "hovered": false},
                    "components": {
                        "Transform": {"translation":[0,0,0],"rotation":[0,0,0,1],"scale":[0,0,0]},
                        "Mesh": {"Box": {"size": [1.0, 1.0, 1.0]}},
                        "Material": {"Dielectric": {"base_color":[0.25,0.8,0.3],"roughness":0.5}},
                        "GizmoHandle": {"mode": "rotate", "space": "world", "axis": "y"}
                    }
                }
            ],
            "lights": [],
            "camera": {"position":[0,0,5],"target":[0,0,0],"up":[0,1,0],"fov":60.0,"near":0.1,"far":100.0}
        }"#;
        let live = ornis_app::parse_scene_json(json).expect("gizmo snapshot must parse");
        let mut world = ReplicaGameWorld::new_replica();
        install_editor(world.engine_mut());
        world.replace_scene(&live.scene);
        let entities: Vec<Entity> = world.scene_entities().iter().copied().collect();
        apply_live_marks(&mut world, &live.meta);
        let store = world.engine_mut().world_mut().store_mut().expect("store");

        {
            let handles = store.read_lane::<GizmoHandle>().expect("handle lane");
            assert_eq!(
                handles.get(entities[1]).copied(),
                Some(GizmoHandle {
                    mode: GizmoMode::Move,
                    space: GizmoSpace::World,
                    axis: GizmoAxis::X,
                })
            );
            assert_eq!(
                handles.get(entities[2]).map(|handle| handle.mode),
                Some(GizmoMode::Rotate)
            );
        }

        apply_gizmo_visibility(store, GizmoMode::Move, GizmoSpace::World);
        let transforms = store.read_lane::<TransformDesc>().expect("transform lane");
        let active = transforms.get(entities[1]).expect("active handle");
        assert!((active.translation - glam::Vec3::new(0.55, 0.0, 0.0)).length() < 1e-5);
        let hidden = transforms.get(entities[2]).expect("hidden handle");
        assert_eq!(hidden.scale, glam::Vec3::ZERO);
    }

    /// A replica with one entity pre-selected and pre-hovered.
    fn selected_replica() -> (ReplicaGameWorld, Entity) {
        let live =
            ornis_app::parse_scene_json(FULL_CONTRACT).expect("the shared API contract must parse");
        let mut render_world = ReplicaGameWorld::new_replica();
        install_editor(render_world.engine_mut());
        render_world.replace_scene(&live.scene);
        let entity = render_world.entities()[0];
        let store = render_world.engine().world().store().expect("store");
        set_selection(store, Some(entity));
        store
            .write_lane::<Hovered>()
            .expect("hover lane")
            .insert(entity, Hovered);
        (render_world, entity)
    }

    /// `(selected, hovered)` marks of `entity` in `world`.
    fn marks_of(world: &ReplicaGameWorld, entity: Entity) -> (bool, bool) {
        let store = world.engine().world().store().expect("store");
        (
            store
                .read_lane::<Selected>()
                .is_some_and(|lane| lane.contains(entity)),
            store
                .read_lane::<Hovered>()
                .is_some_and(|lane| lane.contains(entity)),
        )
    }

    /// A snapshot whose mark list length differs from the replica's entity
    /// list cannot be mapped positionally; the replica clears the existing
    /// selection/hover instead of attaching marks to the wrong entity.
    #[test]
    fn live_marks_reject_positional_mismatch_without_marking() {
        // More marks than handles: the zipped first mark is selected+hovered,
        // so without the length guard this would (wrongly) keep the entity
        // selected.
        let (mut world, entity) = selected_replica();
        assert_eq!(marks_of(&world, entity), (true, true), "precondition");
        let longer = vec![
            SnapshotEntityMeta {
                editor: EditorMarks {
                    editor_only: false,
                    selected: true,
                    hovered: true,
                },
                ..SnapshotEntityMeta::default()
            },
            SnapshotEntityMeta::default(),
        ];
        assert!(apply_live_marks(&mut world, &longer).is_empty());
        assert_eq!(
            marks_of(&world, entity),
            (false, false),
            "a mismatched snapshot must clear selection and hover"
        );

        // Fewer marks than handles: also no positional mapping.
        let (mut world, entity) = selected_replica();
        assert!(apply_live_marks(&mut world, &[]).is_empty());
        assert_eq!(marks_of(&world, entity), (false, false));
    }

    /// A snapshot entity without `id`/`generation` gets no
    /// `ServerEntityId` (and loses one from an earlier snapshot): a local
    /// click on it must not invent a `select` for server entity `0`.
    #[test]
    fn live_marks_without_server_id_never_address_entity_zero() {
        let (mut world, entity) = selected_replica();
        let with_id = vec![SnapshotEntityMeta {
            id: Some(4),
            generation: Some(2),
            ..SnapshotEntityMeta::default()
        }];
        apply_live_marks(&mut world, &with_id);
        let store = world.engine().world().store().expect("store");
        set_selection(store, Some(entity));
        assert_eq!(server_selection(store), Some(Some((4, 2))), "precondition");

        // Same handles, but the snapshot omits the identity.
        apply_live_marks(&mut world, &[SnapshotEntityMeta::default()]);
        let store = world.engine().world().store().expect("store");
        set_selection(store, Some(entity));
        assert!(
            store
                .read_lane::<ServerEntityId>()
                .is_none_or(|lane| !lane.contains(entity)),
            "an entity without an id must not keep a server id"
        );
        assert_eq!(
            server_selection(store),
            None,
            "no authoritative id: no command, never select(0, 0)"
        );
    }

    /// A length mismatch also drops `ServerEntityId`s from the previous
    /// snapshot, so the next local click cannot address a stale entity.
    #[test]
    fn live_marks_mismatch_drops_stale_server_ids() {
        let (mut world, entity) = selected_replica();
        let with_id = vec![SnapshotEntityMeta {
            id: Some(4),
            generation: Some(2),
            ..SnapshotEntityMeta::default()
        }];
        apply_live_marks(&mut world, &with_id);

        let mismatched = vec![SnapshotEntityMeta::default(), SnapshotEntityMeta::default()];
        assert!(apply_live_marks(&mut world, &mismatched).is_empty());
        let store = world.engine().world().store().expect("store");
        assert!(
            store
                .read_lane::<ServerEntityId>()
                .is_none_or(|lane| lane.entities.is_empty()),
            "a mismatched snapshot must clear every server id"
        );
        // A local click before the next consistent snapshot sends nothing.
        set_selection(store, Some(entity));
        assert_eq!(server_selection(store), None);
    }

    /// A length mismatch also drops the chrome markers of the previous
    /// snapshot: a stale `GizmoHandle` would keep a vanished handle pickable
    /// until the next consistent snapshot arrives.
    #[test]
    fn live_marks_mismatch_drops_stale_gizmo_handles() {
        let (mut world, entity) = selected_replica();
        let store = world.engine_mut().world_mut().store_mut().expect("store");
        store.insert(
            entity,
            GizmoHandle {
                mode: GizmoMode::Move,
                space: GizmoSpace::World,
                axis: GizmoAxis::X,
            },
        );
        store.insert(entity, EditorOnly);
        assert!(
            store
                .read_lane::<GizmoHandle>()
                .is_some_and(|lane| lane.contains(entity)),
            "precondition: the handle is marked"
        );

        // No marks at all for a replica that holds entities: the snapshot and
        // the replica disagree.
        assert!(apply_live_marks(&mut world, &[]).is_empty());
        let store = world.engine().world().store().expect("store");
        assert!(
            store
                .read_lane::<GizmoHandle>()
                .is_none_or(|lane| lane.entities.is_empty()),
            "a mismatched snapshot must clear every gizmo handle"
        );
        assert!(
            store
                .read_lane::<EditorOnly>()
                .is_none_or(|lane| lane.entities.is_empty()),
            "a mismatched snapshot must clear every chrome marker"
        );
    }

    /// The acknowledged selection moves only after a successful delivery:
    /// a failed send is retried, a pending send is not duplicated, and a
    /// late completion superseded by a snapshot is ignored.
    #[test]
    fn selection_sync_acks_only_after_delivery() {
        let mut sync = SelectionSync::new();
        assert_eq!(sync.begin(&[]), None, "nothing changed");

        // WS and POST both failed: still unacknowledged, next frame retries.
        let first = sync.begin(&[3]).expect("change starts a send");
        assert_eq!(sync.begin(&[3]), None, "one send in flight at a time");
        sync.settle(first, false);
        assert!(sync.acked.is_empty(), "failure must not acknowledge");
        let retry = sync.begin(&[3]).expect("failed delivery is retried");
        assert_ne!(retry, first);

        // Success acknowledges; the same selection is not resent.
        sync.settle(retry, true);
        assert_eq!(sync.acked, vec![3]);
        assert_eq!(sync.begin(&[3]), None);

        // A newer selection supersedes an older pending send.
        let older = sync.begin(&[5]).expect("send 5");
        let newer = sync.begin(&[6]).expect("send 6");
        sync.settle(older, true);
        assert_eq!(sync.acked, vec![3], "superseded ticket is ignored");
        sync.settle(newer, true);
        assert_eq!(sync.acked, vec![6]);

        // A snapshot mirrors the server state and drops the pending send.
        let pending = sync.begin(&[8]).expect("send 8");
        sync.mirror(vec![9]);
        sync.settle(pending, true);
        assert_eq!(sync.acked, vec![9], "late completion after a snapshot");
        assert_eq!(sync.begin(&[9]), None, "no echo of the snapshot");
    }

    #[test]
    fn outline_flags_map_selection_and_hover_to_instances() {
        let live =
            ornis_app::parse_scene_json(FULL_CONTRACT).expect("the shared API contract must parse");
        let mut render_world = ReplicaGameWorld::new_replica();
        install_editor(render_world.engine_mut());
        render_world.replace_scene(&live.scene);
        let entity = render_world.entities()[0];
        let store = render_world.engine().world().store().expect("store");

        assert_eq!(outline_flags(store, &[entity]), vec![0]);
        set_selection(store, Some(entity));
        assert_eq!(outline_flags(store, &[entity]), vec![2]);
        set_selection(store, None);
        store
            .write_lane::<Hovered>()
            .expect("hover lane")
            .insert(entity, Hovered);
        assert_eq!(outline_flags(store, &[entity]), vec![1]);
    }

    #[test]
    fn select_command_is_exclusive_or_explicit_clear() {
        let select: serde_json::Value =
            serde_json::from_str(&select_command_json(Some((4, 2)))).expect("valid JSON");
        assert_eq!(select["type"], "select");
        assert_eq!(select["data"]["id"], 4);
        assert_eq!(select["data"]["generation"], 2);

        let clear: serde_json::Value =
            serde_json::from_str(&select_command_json(None)).expect("valid JSON");
        assert_eq!(clear["type"], "select");
        assert_eq!(clear["data"], serde_json::json!({}));
    }

    /// The gizmo commit body is the same typed `set_component` an inspector
    /// edit sends: id, generation, `Transform` and the full value.
    #[test]
    fn transform_command_uses_the_set_component_envelope() {
        let transform = TransformDesc {
            translation: glam::Vec3::new(1.0, 2.0, 3.0),
            ..TransformDesc::IDENTITY
        };
        let body: serde_json::Value = serde_json::from_str(
            &transform_command_json(7, 3, &transform).expect("serializable transform"),
        )
        .expect("valid JSON");
        assert_eq!(body["type"], "set_component");
        assert_eq!(body["data"]["id"], 7);
        assert_eq!(body["data"]["generation"], 3);
        assert_eq!(body["data"]["component"], "Transform");
        assert_eq!(
            body["data"]["value"],
            serde_json::to_value(&transform).expect("transform JSON")
        );
    }

    /// A transform command never carries a `null` value: a serializable
    /// transform is sent as the full object — the command is dropped
    /// instead of being sent half-empty.
    #[test]
    fn a_transform_command_never_carries_a_null_value() {
        let transform = TransformDesc {
            translation: glam::Vec3::new(1.0, 2.0, 3.0),
            ..TransformDesc::IDENTITY
        };
        let body: serde_json::Value = serde_json::from_str(
            &transform_command_json(7, 3, &transform).expect("serializable transform"),
        )
        .expect("valid JSON");
        assert!(
            body["data"]["value"].is_object(),
            "the value must be the transform, not null"
        );
    }

    #[test]
    fn scene_snapshot_replace_scene_extracts_without_browser() {
        // Contract fallback for the browser visual e2e (snapshot → WASM):
        // a live pixel run needs a browser + WebGPU, which CI has not.
        // This pins the same chain headlessly instead — `/api/scene` JSON
        // → `ReplicaGameWorld::replace_scene` → `frame` → `frame_upload`
        // (`frame_upload`), with lights published as the shared resource.
        let live =
            ornis_app::parse_scene_json(FULL_CONTRACT).expect("the shared API contract must parse");
        let mut render_world = ReplicaGameWorld::new_replica();
        render_world.replace_scene(&live.scene);
        assert_eq!(render_world.entity_count(), live.scene.entities.len());
        render_world.frame(0.0);

        let snapshot = render_world.frame_upload();
        let direct = ornis_render::extract_render_data(
            render_world.engine().world().store().expect("store"),
        );
        // One renderable authored entity: the materialized environment
        // entities carry no mesh/material.
        assert_eq!(snapshot.mesh_params, (32, 24));
        assert_eq!(snapshot.instances.len(), 1);
        assert_eq!(snapshot.materials.len(), 1);
        assert_eq!(direct.instances.len(), snapshot.instances.len());
        assert_eq!(
            direct.instances[0].model_matrix,
            snapshot.instances[0].model_matrix
        );
        let lights = render_world
            .engine()
            .world()
            .resources()
            .get::<RenderLights>()
            .expect("replace_scene publishes scene lighting");
        assert_eq!(lights.lights.len(), live.scene.environment().lights.len());

        // Replacing with an empty scene destroys the previous entities
        // before the next extraction — no stale instances survive. The
        // environment view is cleared too, or the compatibility
        // materialization would turn it back into components.
        let mut empty = live.scene.clone();
        empty.entities.clear();
        empty.lights.clear();
        empty.camera = ornis_assets::scene::CameraDesc::default();
        empty.ambient = ornis_assets::scene::DEFAULT_AMBIENT;
        render_world.replace_scene(&empty);
        render_world.frame(0.0);
        assert_eq!(render_world.entity_count(), 0);
        assert!(render_world.frame_upload().instances.is_empty());
    }

    #[test]
    fn stale_live_snapshot_versions_are_rejected() {
        assert!(!accept_live_scene_version(5, None, 4));
        assert!(!accept_live_scene_version(5, Some(7), 6));
        assert!(!accept_live_scene_version(5, Some(7), 7));
        assert!(accept_live_scene_version(5, Some(7), 8));
        assert!(accept_live_scene_version(0, None, 1));
    }

    #[test]
    fn detail_culling_query_reads_a_spec_and_defaults_off() {
        assert_eq!(detail_culling_from_query(""), DetailCulling::OFF);
        assert_eq!(
            detail_culling_from_query("?detail_culling=far"),
            DetailCulling::OFF
        );
        let both = detail_culling_from_query("?scene=a&detail_culling=300,0.004");
        assert_eq!((both.max_distance, both.min_screen_size), (300.0, 0.004));
        let last = detail_culling_from_query("?detail_culling=300&detail_culling=off");
        assert_eq!(last, DetailCulling::OFF);
    }

    #[test]
    fn frame_culling_query_selects_and_defaults_auto() {
        let cases = [
            ("", FrameCulling::Auto),
            ("?frame_culling=off", FrameCulling::Off),
            ("?frame_culling=bvh", FrameCulling::Bvh),
            ("?scene=a&frame_culling=linear", FrameCulling::Linear),
            ("?frame_culling=off&frame_culling=auto", FrameCulling::Auto),
            ("?frame_culling=nope", FrameCulling::Auto),
            ("?culling=bvh", FrameCulling::Auto),
        ];
        for (search, mode) in cases {
            assert_eq!(frame_culling_from_query(search), mode, "{search}");
        }
    }

    #[test]
    fn ws_events_url_mirrors_editor_scheme() {
        assert_eq!(
            ws_events_url("http:", "127.0.0.1:3420"),
            "ws://127.0.0.1:3420/api/events"
        );
        assert_eq!(
            ws_events_url("https:", "example.com"),
            "wss://example.com/api/events"
        );
    }

    #[test]
    fn game_keys_map_to_server_gameplay_codes() {
        // Aliases match `player_input` (winit physical + ASCII + arrows).
        assert_eq!(game_key_codes("KeyW"), Some(&[17, 87][..]));
        assert_eq!(game_key_codes("KeyA"), Some(&[30, 65][..]));
        assert_eq!(game_key_codes("KeyS"), Some(&[31, 83][..]));
        assert_eq!(game_key_codes("KeyD"), Some(&[32, 68][..]));
        assert_eq!(game_key_codes("ArrowUp"), Some(&[38][..]));
        assert_eq!(game_key_codes("KeyQ"), None);
    }

    #[test]
    fn dom_button_bitmask_decodes_chords() {
        // No buttons: nothing down.
        assert_eq!(dom_buttons_down(0), [false, false, false]);
        // Single buttons: DOM left/middle/right bits → engine left/right/middle.
        assert_eq!(dom_buttons_down(0b001), [true, false, false]);
        assert_eq!(dom_buttons_down(0b010), [false, true, false]);
        assert_eq!(dom_buttons_down(0b100), [false, false, true]);
        // Chords decode every held button, and a bitmask never sticks a
        // button the way per-event toggles did: the released set drops out.
        assert_eq!(dom_buttons_down(0b011), [true, true, false]);
        assert_eq!(dom_buttons_down(0b101), [true, false, true]);
        assert_eq!(dom_buttons_down(0b111), [true, true, true]);
    }

    #[test]
    fn dom_button_bitmask_syncs_input_state() {
        let mut input = InputState::new();
        // Left+right chord lands both engine buttons.
        sync_dom_buttons(&mut input, 0b011);
        assert!(input.mouse_button_down(0));
        assert!(input.mouse_button_down(1));
        assert!(!input.mouse_button_down(2));
        // Releasing left (bitmask now right-only) clears left and keeps right.
        sync_dom_buttons(&mut input, 0b010);
        assert!(!input.mouse_button_down(0));
        assert!(input.mouse_button_down(1));
        // Middle joins the chord; empty bitmask releases everything.
        sync_dom_buttons(&mut input, 0b110);
        assert!(input.mouse_button_down(1));
        assert!(input.mouse_button_down(2));
        sync_dom_buttons(&mut input, 0);
        assert!(!input.mouse_button_down(0));
        assert!(!input.mouse_button_down(1));
        assert!(!input.mouse_button_down(2));
    }

    #[test]
    fn selection_snapshot_sorts_and_handles_missing_lanes() {
        use ornis_core::Engine;
        // No store lanes at all: empty snapshot, no panic.
        let engine = Engine::new();
        let empty = selected_snapshot(engine.world().store().expect("world store"));
        assert!(empty.is_empty());
        // Lane present but empty: still empty.
        let mut installed = Engine::new();
        ornis_editor::install_editor(&mut installed);
        let store = installed.world().store().expect("world store");
        assert!(selected_snapshot(store).is_empty());
    }

    #[test]
    fn input_snapshot_matches_server_parser_shape() {
        let mut input = InputState::new();
        input.set_key(87, true);
        input.set_pointer_position([10.0, 20.0]);
        input.add_wheel_delta(1.5);
        let v: serde_json::Value =
            serde_json::from_str(&input_snapshot_json(&input)).expect("snapshot is JSON");
        assert_eq!(v["pressed_keys"], serde_json::json!([87]));
        assert_eq!(v["pressed_mouse_buttons"], serde_json::json!([]));
        assert_eq!(v["pointer_position"], serde_json::json!([10.0, 20.0]));
        assert_eq!(v["pointer_delta"], serde_json::json!([10.0, 20.0]));
        assert_eq!(v["wheel_delta"], serde_json::json!(1.5));
    }

    #[test]
    fn input_poster_throttles_but_flushes_releases() {
        let mut poster = InputPoster::new();
        let idle = InputState::new();
        assert!(!poster.should_post(&idle, 100));

        let mut held = InputState::new();
        held.set_key(87, true);
        assert!(!poster.should_post(&held, 2));
        assert!(poster.should_post(&held, INPUT_POST_INTERVAL_FRAMES));
        poster.mark_sent(&held, INPUT_POST_INTERVAL_FRAMES);
        assert!(!poster.should_post(&held, INPUT_POST_INTERVAL_FRAMES + 1));

        // Release must still arrive once even though nothing is dirty.
        let released = InputState::new();
        assert!(poster.should_post(&released, INPUT_POST_INTERVAL_FRAMES * 2));
        poster.mark_sent(&released, INPUT_POST_INTERVAL_FRAMES * 2);
        assert!(!poster.should_post(&released, INPUT_POST_INTERVAL_FRAMES * 3 - 1));
    }

    #[test]
    fn full_contract_extract_golden_bytes_pinned() {
        // Headless half of the pixel e2e: pins the exact extraction bytes
        // for `FULL_CONTRACT` (JSON → lanes → `frame_upload`), so any drift
        // in the scene→ECS→GPU chain fails here without a browser.
        let live =
            ornis_app::parse_scene_json(FULL_CONTRACT).expect("the shared API contract must parse");
        assert_eq!(live.version, 5);
        assert_eq!(live.sequence, 12);

        let mut render_world = ReplicaGameWorld::from_scene_replica(&live.scene);
        render_world.frame(0.0);
        let extracted = render_world.frame_upload();

        // Shared-mesh tessellation criterion.
        assert_eq!(extracted.mesh_params, (32, 24));
        assert_eq!(extracted.instances.len(), 1);
        assert_eq!(extracted.materials.len(), 1);
        assert_eq!(
            extracted.instances[0].material_index,
            MaterialIdx::from_raw(0)
        );

        // Model-matrix golden bits: identity rotation, unit scale folded
        // with radius 1.0, translation (-5.6, 0, 0).
        let model = extracted.instances[0].model_matrix;
        assert_eq!(model.x_axis.x.to_bits(), 1f32.to_bits());
        assert_eq!(model.x_axis.y.to_bits(), 0f32.to_bits());
        assert_eq!(model.y_axis.y.to_bits(), 1f32.to_bits());
        assert_eq!(model.z_axis.z.to_bits(), 1f32.to_bits());
        assert_eq!(model.w_axis.x.to_bits(), (-5.6f32).to_bits());
        assert_eq!(model.w_axis.y.to_bits(), 0f32.to_bits());
        assert_eq!(model.w_axis.z.to_bits(), 0f32.to_bits());
        assert_eq!(model.w_axis.w.to_bits(), 1f32.to_bits());

        // Material golden: red Dielectric, roughness 0.5.
        let material = &extracted.materials[0];
        assert_eq!(material.base.color[0].to_bits(), 0.8f32.to_bits());
        assert_eq!(material.base.color[1].to_bits(), 0.2f32.to_bits());
        assert_eq!(material.base.color[2].to_bits(), 0.2f32.to_bits());
        assert_eq!(material.base.params[2].to_bits(), 0f32.to_bits());
        assert_eq!(material.specular.params[0].to_bits(), 1f32.to_bits());
        assert_eq!(material.specular.params[1].to_bits(), 0.5f32.to_bits());

        // Lighting, ambient and camera ride the same contract.
        let lights = RenderLights::from_scene(&live.scene);
        assert_eq!(
            lights.ambient,
            ornis_core::Color::linear_rgb(0.10, 0.10, 0.15)
        );
        assert_eq!(lights.lights.len(), 1);
        assert!(matches!(
            &lights.lights[0],
            ornis_assets::scene::LightDesc::Directional { intensity, .. }
                if (*intensity - 0.6).abs() < f32::EPSILON
        ));
        assert_eq!(live.scene.camera.position.to_array(), [0.0, 2.5, 9.0]);
        assert!((live.scene.camera.fov.0 - 60.0).abs() < f32::EPSILON);
        assert_eq!(
            (live.scene.camera.near.0, live.scene.camera.far.0),
            (0.1, 100.0)
        );
    }

    #[test]
    fn snapshot_versioning_replaces_without_stale_instances() {
        // v5 → v6 moves the extraction; downgrades are rejected; an empty
        // scene clears instances so no stale upload survives.
        let live =
            ornis_app::parse_scene_json(FULL_CONTRACT).expect("the shared API contract must parse");
        assert_eq!(live.version, 5);
        let mut render_world = ReplicaGameWorld::new_replica();
        render_world.replace_scene(&live.scene);
        render_world.frame(0.0);
        assert_eq!(render_world.frame_upload().instances.len(), 1);

        // v6: moved entity — the extraction must follow the replacement.
        let mut moved = live.scene.clone();
        moved.entities[0].transform.translation = glam::Vec3::new(1.0, 2.0, 3.0);
        render_world.replace_scene(&moved);
        render_world.frame(0.0);
        let extracted = render_world.frame_upload();
        assert_eq!(extracted.instances.len(), 1);
        assert_eq!(
            extracted.instances[0].model_matrix.w_axis.truncate(),
            glam::Vec3::new(1.0, 2.0, 3.0)
        );

        // Downgrade guard: an older poll must not roll the viewport back.
        assert!(!accept_live_scene_version(6, None, 5));
        assert!(!accept_live_scene_version(6, Some(6), 6));
        assert!(accept_live_scene_version(6, None, 7));

        // Empty scene destroys previous entities before next extraction.
        let mut empty = moved.clone();
        empty.entities.clear();
        render_world.replace_scene(&empty);
        render_world.frame(0.0);
        assert_eq!(render_world.entity_count(), 0);
        assert!(render_world.frame_upload().instances.is_empty());
    }

    #[test]
    fn malformed_scene_json_is_rejected_without_panic() {
        // The parser returns `Err` (never panics) for every malformed leg:
        // truncation at any point, empty/foreign shapes, NUL bytes, wrong
        // types, the `camera: null` placeholder, and trailing garbage.
        let full = FULL_CONTRACT;
        for pct in [10, 25, 50, 75, 90, 95] {
            let cut = full.len() * pct / 100;
            assert!(
                ornis_app::parse_scene_json(&full[..cut]).is_err(),
                "truncation at {pct}% must be rejected"
            );
        }
        for bad in ["", "null", "[]", "{}", "not json"] {
            assert!(
                ornis_app::parse_scene_json(bad).is_err(),
                "payload {bad:?} must be rejected"
            );
        }

        // NUL bytes: prefix, suffix, and injected mid-payload.
        assert!(ornis_app::parse_scene_json(&format!("\0{full}")).is_err());
        assert!(ornis_app::parse_scene_json(&format!("{full}\0")).is_err());
        let mut nul_mid = full.to_string();
        nul_mid.insert(full.len() / 2, '\0');
        assert!(ornis_app::parse_scene_json(&nul_mid).is_err());

        // Foreign types where the contract expects shaped values.
        let version_string = full.replace("\"version\": 5", "\"version\": \"5\"");
        assert!(ornis_app::parse_scene_json(&version_string).is_err());
        let entities_number = full.replace("\"entities\": [{", "\"entities\": 42, \"dropped\": [{");
        assert!(ornis_app::parse_scene_json(&entities_number).is_err());
        let camera_null = r#"{"version": 5, "sequence": 12,
            "entities": [], "lights": [],
            "camera": null, "ambient": [0.10, 0.10, 0.15]}"#;
        assert!(ornis_app::parse_scene_json(camera_null).is_err());

        // Trailing garbage after an otherwise valid payload.
        assert!(ornis_app::parse_scene_json(&format!("{full} trailing garbage")).is_err());
        assert!(ornis_app::parse_scene_json(&format!("{full}{{\"extra\": 1}}")).is_err());
    }

    /// Probes `PATH` for a browser binary the pixel harness could drive.
    /// Returns the first hit; `None` means the pixel leg cannot run here.
    fn probe_browser_binary() -> Option<String> {
        const CANDIDATES: &[&str] = &[
            "chromium",
            "chromium-browser",
            "google-chrome",
            "google-chrome-stable",
            "firefox",
        ];
        let path = std::env::var_os("PATH")?;
        for dir in std::env::split_paths(&path) {
            for candidate in CANDIDATES {
                #[cfg(windows)]
                let file = dir.join(format!("{candidate}.exe"));
                #[cfg(not(windows))]
                let file = dir.join(candidate);
                if file.is_file() {
                    return Some((*candidate).to_string());
                }
            }
        }
        None
    }

    /// Snapshot JSON for the gizmo tests: a selected sphere at the origin,
    /// a second sphere at -2.8 and two move/world handles whose stored poses
    /// still sit around the second sphere (the stale snapshot the replica
    /// must override).
    fn gizmo_snapshot_json() -> String {
        use serde_json::json;
        let sphere = |x: f32| {
            json!({
                "Transform": {"translation":[x,0,0],"rotation":[0,0,0,1],"scale":[1,1,1]},
                "Mesh": {"Sphere": {"radius":1.0,"segments":8,"rings":6}},
                "Material": {"Dielectric": {"base_color":[1,1,1],"roughness":0.5}}
            })
        };
        let handle = |axis: &str, t: [f32; 3]| {
            json!({
                "Transform": {"translation":t,"rotation":[0,0,0,1],"scale":[0.7,0.045,0.045]},
                "Mesh": {"Sphere": {"radius":1.0,"segments":8,"rings":6}},
                "Material": {"Dielectric": {"base_color":[1,1,1],"roughness":0.5}},
                "GizmoHandle": {"mode":"move","space":"world","axis":axis}
            })
        };
        json!({
            "version": 1,
            "entities": [
                {"id":0,"generation":0,"editor":{"editor_only":false,"selected":true,"hovered":false},
                 "components": sphere(0.0)},
                {"id":1,"generation":0,"editor":{"editor_only":false,"selected":false,"hovered":false},
                 "components": sphere(-2.8)},
                {"id":2,"generation":0,"editor":{"editor_only":true,"selected":false,"hovered":false},
                 "components": handle("x", [-2.25, 0.0, 0.0])},
                {"id":3,"generation":0,"editor":{"editor_only":true,"selected":false,"hovered":false},
                 "components": handle("y", [-2.8, 0.55, 0.0])},
            ],
            "lights": [],
            "camera": {"position":[0,2.5,9],"target":[0,0,0],"up":[0,1,0],"fov":60.0,"near":0.1,"far":100.0},
            "ambient": [0.1, 0.1, 0.1]
        })
        .to_string()
    }

    /// Screen position of `point` for the perspective camera the gizmo tests
    /// aim rays with: eye `(0, 2.5, 9)`, looking at the origin, 60° fov.
    fn screen_of(point: glam::Vec3, viewport: [f32; 2]) -> [f32; 2] {
        let view = glam::camera::rh::view::look_at_mat4(
            glam::Vec3::new(0.0, 2.5, 9.0),
            glam::Vec3::ZERO,
            glam::Vec3::Y,
        );
        let projection = glam::camera::rh::proj::directx::perspective(
            60.0_f32.to_radians(),
            viewport[0] / viewport[1],
            0.1,
            100.0,
        );
        let clip = projection * view * point.extend(1.0);
        let ndc = clip.truncate() / clip.w;
        [
            (ndc.x * 0.5 + 0.5) * viewport[0],
            (0.5 - ndc.y * 0.5) * viewport[1],
        ]
    }

    /// A handle is chrome on the replica: `pick_gizmo` hits it, the scene
    /// click skips it, and a press on it starts a drag that moves the
    /// selection. Regression: `editor_only` was not mirrored, so the handle
    /// was ordinary scene content — no drag began and a click selected the
    /// handle itself.
    #[test]
    fn a_handle_press_starts_a_drag_that_moves_the_selection() {
        use glam::Vec3;
        let live =
            ornis_app::parse_scene_json(&gizmo_snapshot_json()).expect("gizmo snapshot parses");
        let mut world = ReplicaGameWorld::from_scene_replica(&live.scene);
        install_editor(world.engine_mut());
        let entities: Vec<Entity> = world.scene_entities().iter().copied().collect();
        apply_live_marks(&mut world, &live.meta);
        let store = world.engine_mut().world_mut().store_mut().expect("store");
        apply_gizmo_visibility(store, GizmoMode::Move, GizmoSpace::World);
        let lane = store.read_lane::<TransformDesc>().expect("transforms");
        let x_pose = lane.get(entities[2]).expect("x handle").translation;
        assert!(
            (x_pose - Vec3::new(0.55, 0.0, 0.0)).length() < 1e-5,
            "handle must follow the selection, got {x_pose:?}"
        );
        let selection = lane.get(entities[0]).expect("selection transform").clone();
        drop(lane);
        let chrome = store.read_lane::<EditorOnly>().expect("chrome lane");
        assert!(chrome.contains(entities[2]), "a handle is editor chrome");
        assert!(
            !chrome.contains(entities[0]),
            "the selected scene entity is not chrome"
        );
        drop(chrome);

        let viewport = [800.0_f32, 600.0_f32];
        let camera = ViewportCamera::new(
            Vec3::new(0.0, 2.5, 9.0),
            Vec3::ZERO,
            Vec3::Y,
            60.0,
            0.1,
            100.0,
            viewport,
        )
        .expect("valid gizmo camera");
        let press_pointer = screen_of(x_pose, viewport);
        let press_ray = pick_ray(&camera, press_pointer).expect("press ray");
        let hit = pick_gizmo(store, &press_ray, GizmoMode::Move, GizmoSpace::World)
            .expect("gizmo pick")
            .expect("a handle under the press");
        let scene_hit =
            ornis_editor::pick_closest(store, &press_ray, ornis_editor::ChromePolicy::SkipChrome)
                .expect("scene pick")
                .expect("the selected sphere under the same ray");
        assert_eq!(scene_hit.entity(), entities[0], "chrome is skipped");
        let handle = store
            .read_lane::<GizmoHandle>()
            .and_then(|lane| lane.get(hit.entity()).copied())
            .expect("hit carries a handle");
        assert_eq!(handle.axis, GizmoAxis::X);

        let drag = GizmoDrag::begin(&selection, handle, &press_ray).expect("drag begins");
        let release_pointer = [press_pointer[0] + 100.0, press_pointer[1]];
        let release_ray = pick_ray(&camera, release_pointer).expect("release ray");
        let moved = drag.update(&release_ray).expect("drag updates");
        assert!(
            (moved.translation - selection.translation).length() > 1e-3,
            "100 px along X must move the selection, got {:?}",
            moved.translation
        );
    }

    /// The chrome mark is mirrored, not just added: a later snapshot that no
    /// longer calls the entity chrome drops the marker again.
    #[test]
    fn live_marks_drop_editor_only_when_the_snapshot_stops_marking_chrome() {
        let live =
            ornis_app::parse_scene_json(&gizmo_snapshot_json()).expect("gizmo snapshot parses");
        let mut world = ReplicaGameWorld::from_scene_replica(&live.scene);
        install_editor(world.engine_mut());
        let entities: Vec<Entity> = world.scene_entities().iter().copied().collect();
        apply_live_marks(&mut world, &live.meta);
        assert!(
            world
                .engine()
                .world()
                .store()
                .expect("store")
                .read_lane::<EditorOnly>()
                .is_some_and(|lane| lane.contains(entities[2])),
            "precondition: the handle is chrome"
        );
        let not_chrome = vec![
            SnapshotEntityMeta {
                editor: EditorMarks {
                    selected: true,
                    ..EditorMarks::default()
                },
                ..SnapshotEntityMeta::default()
            },
            SnapshotEntityMeta::default(),
            SnapshotEntityMeta::default(),
            SnapshotEntityMeta::default(),
        ];
        apply_live_marks(&mut world, &not_chrome);
        let store = world.engine().world().store().expect("store");
        assert!(
            store
                .read_lane::<EditorOnly>()
                .is_none_or(|lane| !lane.contains(entities[2])),
            "a non-chrome snapshot entry must drop the stale marker"
        );
    }

    #[test]
    fn browser_pixel_e2e_gated_on_browser_and_webgpu() {
        // Live pixel run needs a real browser + WebGPU adapter, which CI
        // has not — run it only by hand via `cargo xtask e2e`
        // (see `docs/WASM_PIXEL_E2E.md`). Without `ORNIS_E2E_BROWSER=1`
        // or without a browser binary on PATH this is an honest SKIP.
        if std::env::var("ORNIS_E2E_BROWSER").ok().as_deref() != Some("1") {
            eprintln!("SKIP browser_pixel_e2e: set ORNIS_E2E_BROWSER=1 to enable");
            return;
        }
        let Some(browser) = probe_browser_binary() else {
            eprintln!("SKIP browser_pixel_e2e: no browser binary on PATH");
            return;
        };
        // Enabled path pins the contract input the harness renders, so
        // contract drift still fails the test even before any pixels.
        let live =
            ornis_app::parse_scene_json(FULL_CONTRACT).expect("the shared API contract must parse");
        assert_eq!(live.version, 5);
        assert_eq!(live.scene.entities.len(), 1);
        eprintln!("browser_pixel_e2e enabled with browser={browser}");
    }

    #[test]
    fn sky_sun_reads_the_directional_light() {
        let live = ornis_app::parse_scene_json(FULL_CONTRACT).expect("contract");
        let sun = sky_sun(&live.scene);
        let expect = glam::Vec3::new(1.0, 1.0, 1.0).normalize();
        let got = sun.get();
        assert!((got.x - expect.x).abs() < 1.0e-5);
        assert!((got.y - expect.y).abs() < 1.0e-5);
        assert!((got.z - expect.z).abs() < 1.0e-5);
    }

    #[test]
    fn hdri_fetch_without_a_window_returns_no_bytes() {
        let bytes = block_on(fetch_api_bytes("/api/asset?path=studio.hdr"));
        assert!(bytes.is_none());
    }

    #[test]
    fn browser_sky_bind_accepts_off_procedural_and_registered_hdri() {
        let Some((device, queue, mut renderer)) = wasm_sky_renderer() else {
            return;
        };
        let live = ornis_app::parse_scene_json(FULL_CONTRACT).expect("contract");
        let mut sky = WasmSky::new(live.scene.environment().sky, sky_sun(&live.scene));
        sync_scene_sky(&mut renderer, &device, &queue, &mut sky, &live.scene);
        sky.desc.mode = "procedural".to_owned();
        bind_current_sky(&mut renderer, &device, &queue, &mut sky);
        sky.desc.mode = "hdri".to_owned();
        sky.desc.hdri = "studio.hdr".to_owned();
        sky.desc.face_size = 8;
        let image = ornis_texture::EquirectHdr::from_rgb(4, 2, vec![0.4; 4 * 2 * 3]).expect("hdri");
        let bytes = ornis_texture::encode_radiance(&image);
        *sky.pending.borrow_mut() = Some(HdriFetch::Bytes {
            path: "studio.hdr".to_owned(),
            bytes: bytes.clone(),
        });
        apply_pending_hdri(&mut renderer, &device, &queue, &mut sky);
        assert_eq!(
            renderer.sky_hdri_bytes("studio.hdr"),
            Some(bytes.as_slice())
        );
        assert!(renderer.sky_environment().is_some());
        assert_eq!(
            renderer.sky_environment().map(|sky| sky.cube.face_size()),
            Some(8)
        );
        sky.desc.mode = "off".to_owned();
        bind_current_sky(&mut renderer, &device, &queue, &mut sky);
        *sky.pending.borrow_mut() = Some(HdriFetch::Bytes {
            path: "studio.hdr".to_owned(),
            bytes: bytes.clone(),
        });
        apply_pending_hdri(&mut renderer, &device, &queue, &mut sky);
        assert!(renderer.sky_environment().is_none());
        sky.desc.mode = "hdri".to_owned();
        sky.desc.hdri = "other.hdr".to_owned();
        *sky.pending.borrow_mut() = Some(HdriFetch::Bytes {
            path: "studio.hdr".to_owned(),
            bytes,
        });
        apply_pending_hdri(&mut renderer, &device, &queue, &mut sky);
        assert!(renderer.sky_hdri_bytes("other.hdr").is_none());
        assert!(renderer.sky_environment().is_none());
        sky.desc.hdri = "a.hdr".to_owned();
        sky.fetch.set(true);
        sky.desc.hdri = "b.hdr".to_owned();
        bind_hdri_sky(&mut renderer, &device, &queue, &mut sky);
        assert_ne!(sky.requested.borrow().as_deref(), Some("b.hdr"));
        sky.fetch.set(false);
        *sky.pending.borrow_mut() = Some(HdriFetch::Failed {
            path: "a.hdr".to_owned(),
        });
        apply_pending_hdri(&mut renderer, &device, &queue, &mut sky);
        assert_eq!(sky.requested.borrow().as_deref(), Some("b.hdr"));
        *sky.pending.borrow_mut() = Some(HdriFetch::Failed {
            path: "b.hdr".to_owned(),
        });
        apply_pending_hdri(&mut renderer, &device, &queue, &mut sky);
        *sky.requested.borrow_mut() = None;
        bind_hdri_sky(&mut renderer, &device, &queue, &mut sky);
        assert!(sky.requested.borrow().is_none());
    }

    pub(super) fn wasm_sky_renderer() -> Option<(wgpu::Device, wgpu::Queue, Renderer3D)> {
        let (device, queue) = ornis_render::try_headless_device()?;
        let edge = 8;
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: wgpu::TextureFormat::Rgba8Unorm,
            width: edge,
            height: edge,
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode: wgpu::CompositeAlphaMode::Opaque,
            view_formats: Vec::new(),
            desired_maximum_frame_latency: 1,
            color_space: wgpu::SurfaceColorSpace::Auto,
        };
        let renderer = Renderer3D::new(&device, &config, 1);
        Some((device, queue, renderer))
    }

    fn block_on<F: std::future::Future>(future: F) -> F::Output {
        use std::task::{Context, Poll, Waker};
        let waker = Waker::noop();
        let mut context = Context::from_waker(waker);
        let mut future = std::pin::pin!(future);
        loop {
            if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
                return value;
            }
        }
    }
}

#[cfg(test)]
mod fog_sync_tests {
    use super::*;
    use ornis_assets::scene::{
        FogDesc, FogOverrides, FogParameter, FogVolumeDesc, FogVolumeMode, FogVolumeShape,
    };

    fn overrides(density: f32, enabled: Option<bool>) -> FogOverrides {
        FogOverrides {
            enabled: enabled
                .map_or_else(|| FogOverrides::default().enabled, FogParameter::overridden),
            density: FogParameter::overridden(density),
            ..FogOverrides::default()
        }
    }

    fn entity(
        id: &str,
        translation: glam::Vec3,
        component: &str,
        value: serde_json::Value,
    ) -> ornis_assets::scene::EntityDesc {
        let mut entity = ornis_assets::scene::EntityDesc {
            id: Some(id.to_owned()),
            name: id.to_owned(),
            transform: TransformDesc {
                translation,
                ..TransformDesc::IDENTITY
            },
            ..ornis_assets::scene::EntityDesc::default()
        };
        entity.components.insert(component.to_owned(), value);
        entity
    }

    /// Global legacy `Fog`, a global `FogVolume` with the same priority and a
    /// later id, and a local box around x = 10.
    fn fog_scene() -> Scene {
        let legacy = FogDesc {
            enabled: true,
            density: 0.1,
            ..FogDesc::default()
        };
        let global = FogVolumeDesc {
            priority: 0.0,
            overrides: overrides(0.2, None),
            ..FogVolumeDesc::default()
        };
        let cave = FogVolumeDesc {
            mode: FogVolumeMode::Local {
                shape: FogVolumeShape::Box {
                    half_extents: [2.0, 2.0, 2.0],
                },
                blend_distance: 4.0,
            },
            priority: 5.0,
            overrides: overrides(0.6, None),
            ..FogVolumeDesc::default()
        };
        Scene {
            name: "wasm-fog".to_owned(),
            format: ornis_assets::SCENE_FORMAT_CURRENT,
            entities: vec![
                entity(
                    "legacy",
                    glam::Vec3::ZERO,
                    "Fog",
                    serde_json::to_value(&legacy).expect("json"),
                ),
                entity(
                    "global",
                    glam::Vec3::ZERO,
                    "FogVolume",
                    serde_json::to_value(&global).expect("json"),
                ),
                entity(
                    "cave",
                    glam::Vec3::new(10.0, 0.0, 0.0),
                    "FogVolume",
                    serde_json::to_value(&cave).expect("json"),
                ),
            ],
            ..Scene::default()
        }
    }

    /// The wasm fog path applies the same blend as the shared scene path,
    /// through the real `sync_scene_fog_at` and a real `Renderer3D`.
    #[test]
    fn wasm_sync_scene_fog_matches_scene_blend_per_camera() {
        let Some((_device, _queue, renderer)) = integration_tests::wasm_sky_renderer() else {
            assert!(
                !ornis_render::gpu_required(),
                "ORNIS_REQUIRE_GPU is set but no wgpu adapter is available"
            );
            return;
        };
        let scene = fog_scene();
        let mut volumes = Vec::new();
        let mut order = Vec::new();
        ornis_assets::collect_scene_fog_volumes_into(&scene, &mut volumes);
        ornis_assets::sort_fog_volume_order(&volumes, &mut order);
        assert_eq!(volumes.len(), 3);
        let lights = scene.environment().lights;

        for camera in [
            glam::Vec3::ZERO,
            glam::Vec3::new(10.0, 0.0, 0.0),
            glam::Vec3::new(14.0, 0.0, 0.0),
            glam::Vec3::new(30.0, 0.0, 0.0),
        ] {
            sync_scene_fog_at(&renderer, &volumes, &order, &lights, camera);
            let expected = ornis_assets::blend_fog_volumes(&scene.fog_volumes(), camera);
            assert!(expected.enabled);
            assert_eq!(
                renderer.fog_state(),
                ornis_render::fog::fog_state_from_desc(&expected, &lights),
                "camera {camera:?}"
            );
        }
        // Inside the cave the local volume wins, outside it does not.
        sync_scene_fog_at(
            &renderer,
            &volumes,
            &order,
            &lights,
            glam::Vec3::new(10.0, 0.0, 0.0),
        );
        let inside = renderer.fog_state();
        sync_scene_fog_at(&renderer, &volumes, &order, &lights, glam::Vec3::ZERO);
        assert_ne!(inside, renderer.fog_state());

        // No volumes: the renderer is switched off.
        sync_scene_fog_at(&renderer, &[], &[], &lights, glam::Vec3::ZERO);
        assert_eq!(
            renderer.fog_state(),
            ornis_render::frame_passes::FogState::Disabled
        );
    }
}
