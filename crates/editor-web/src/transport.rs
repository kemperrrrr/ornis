//! Typed HTTP/WebSocket client of the editor backend.
//!
//! Every request and response goes through the `editor-protocol` wire
//! types, so the frontend cannot drift from the backend's JSON contract.
//! Functions resolve `Err(String)` with a human-readable reason; callers
//! log it and keep the last good state (the engine may be offline).

use editor_protocol::{
    CommandAck, CommandEnvelope, EditorCommand, EventRecord, EventSeq, FileListing, RequestId,
    SceneSnapshot, SchemaSnapshot, StatusSnapshot, encode_component,
};
use serde::de::DeserializeOwned;
use serde_json::Value;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{Headers, MessageEvent, RequestInit, Response, WebSocket};

fn window() -> web_sys::Window {
    web_sys::window().expect("editor-web runs in a browser window")
}

fn parse_json<T: DeserializeOwned>(text: &str) -> Result<T, String> {
    serde_json::from_str(text).map_err(|e| format!("invalid JSON: {e}"))
}

async fn fetch_text(url: &str, init: Option<&RequestInit>) -> Result<String, String> {
    let promise = match init {
        Some(init) => window().fetch_with_str_and_init(url, init),
        None => window().fetch_with_str(url),
    };
    let value = JsFuture::from(promise)
        .await
        .map_err(|e| format!("{url}: {}", js_message(&e)))?;
    let response: Response = value
        .dyn_into()
        .map_err(|_| format!("{url}: not a response"))?;
    if !response.ok() {
        return Err(format!("{url}: HTTP {}", response.status()));
    }
    let text = JsFuture::from(response.text().map_err(|e| js_message(&e))?)
        .await
        .map_err(|e| js_message(&e))?;
    text.as_string()
        .ok_or_else(|| format!("{url}: response body is not text"))
}

fn js_message(value: &JsValue) -> String {
    value
        .as_string()
        .or_else(|| {
            js_sys::Reflect::get(value, &JsValue::from_str("message"))
                .ok()
                .and_then(|m| m.as_string())
        })
        .unwrap_or_else(|| format!("{value:?}"))
}

/// `GET /api/scene` — the authoritative ECS snapshot.
pub async fn fetch_scene() -> Result<SceneSnapshot, String> {
    parse_json(&fetch_text("/api/scene", None).await?)
}

/// `GET /api/status` — engine name/version/mode and entity count.
pub async fn fetch_status() -> Result<StatusSnapshot, String> {
    parse_json(&fetch_text("/api/status", None).await?)
}

/// `GET /api/schema` — the component schema of the live engine.
///
/// The schema lists the registered components with their addressable
/// fields (and, for enum components, their variants): the inspector builds
/// its sections from it instead of hard-coding one per component.
pub async fn fetch_schema() -> Result<SchemaSnapshot, String> {
    parse_json(&fetch_text("/api/schema", None).await?)
}

/// `GET /api/events?after=cursor` — polling fallback of the event stream.
pub async fn fetch_events(after: EventSeq) -> Result<Vec<EventRecord>, String> {
    parse_json(&fetch_text(&format!("/api/events?after={}", after.get()), None).await?)
}

/// `GET /api/files?path=…` — one directory of the editor sandbox.
///
/// `path` is workspace-relative (`assets`, `assets/scenes`); an empty path
/// lists the sandbox root.
pub async fn fetch_files(path: &str) -> Result<FileListing, String> {
    let url = format!("/api/files?path={}", encode_component(path));
    parse_json(&fetch_text(&url, None).await?)
}

/// `POST /api/command` — queue one command and read its synchronous ack.
///
/// A rejected ack (`accepted: false`) is an `Err` with the server's reason;
/// the caller decides whether to log or retry.
pub async fn send_command(
    command: EditorCommand,
    request_id: RequestId,
    data: Value,
) -> Result<CommandAck, String> {
    let envelope = CommandEnvelope {
        command,
        request_id: Some(request_id),
        data,
    };
    let body = serde_json::to_string(&envelope).map_err(|e| e.to_string())?;
    let headers = Headers::new().map_err(|e| js_message(&e))?;
    headers
        .set("Content-Type", "application/json")
        .map_err(|e| js_message(&e))?;
    let init = RequestInit::new();
    init.set_method("POST");
    init.set_headers(&headers);
    init.set_body(&JsValue::from_str(&body));
    let ack: CommandAck = parse_json(&fetch_text("/api/command", Some(&init)).await?)?;
    if !ack.accepted {
        return Err(ack
            .error
            .unwrap_or_else(|| format!("command rejected: {}", envelope.command)));
    }
    Ok(ack)
}

/// Opens the `/api/events` WebSocket from `after` onwards.
///
/// The caller owns the returned socket and the `on_message` closure (drop
/// both to stop receiving); reconnect policy lives with the caller because
/// only it knows the current cursor.
pub fn open_event_socket(
    after: EventSeq,
    on_message: &Closure<dyn FnMut(MessageEvent)>,
) -> Result<WebSocket, String> {
    let location = window().location();
    let protocol = location.protocol().map_err(|e| js_message(&e))?;
    let host = location.host().map_err(|e| js_message(&e))?;
    let scheme = if protocol == "https:" { "wss:" } else { "ws:" };
    let url = format!("{scheme}//{host}/api/events?after={}", after.get());
    let socket = WebSocket::new(&url).map_err(|e| js_message(&e))?;
    socket.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
    Ok(socket)
}

/// Parses one WebSocket text frame into event records.
pub fn parse_event_frame(data: &JsValue) -> Result<Vec<EventRecord>, String> {
    let text = data
        .as_string()
        .ok_or_else(|| "event frame is not text".to_string())?;
    parse_json(&text)
}
