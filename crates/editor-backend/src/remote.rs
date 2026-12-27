//! Remote editor transport: HTTP server and asset sync for live editing.
//!
//! Mutating endpoints (`POST /api/*`) are loopback-only hardening targets:
//! every POST re-checks the `Host` header (DNS-rebinding), the `Origin`
//! header (CSRF), and the `Content-Type` (JSON only), and bodies are read
//! bounded ([`MAX_COMMAND_BYTES`](crate::remote::MAX_COMMAND_BYTES)). Scene-file commands additionally resolve
//! their `path` into a [`ScenePath`](crate::remote::ScenePath) sandboxed to `<workspace>/assets` or
//! `<workspace>/editor`.

use std::collections::VecDeque;
use std::fs;
use std::io::{Cursor, Read};
use std::net::TcpListener;
#[cfg(not(target_arch = "wasm32"))]
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
#[cfg(not(target_arch = "wasm32"))]
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, Sender};
use tiny_http::{Header, Request, Response, Server};
/// Native-only transport: the loopback WebSocket/TCP server cannot run in
/// the browser, so everything below up to the HTTP section is compiled out
/// on wasm32 (the protocol types, guards and `ScenePath` above stay — the
/// browser crate links those, never the socket code).
#[cfg(not(target_arch = "wasm32"))]
use tungstenite::handshake::server::{ErrorResponse, Request as WsRequest, Response as WsResponse};
#[cfg(not(target_arch = "wasm32"))]
use tungstenite::http::StatusCode;
#[cfg(not(target_arch = "wasm32"))]
use tungstenite::protocol::frame::CloseFrame;
#[cfg(not(target_arch = "wasm32"))]
use tungstenite::protocol::frame::coding::CloseCode;
#[cfg(not(target_arch = "wasm32"))]
use tungstenite::{Bytes, Message, Utf8Bytes, WebSocket, accept_hdr_with_config};

use crate::ipc::{
    EditorCommand, EventSeq, GameEvent, RequestId, SelectPayload, SetComponentPayload,
    SetFieldPayload, UiCommand,
};
use editor_protocol::{CommandAck, EMPTY_SCHEMA};

/// HTTP accept poll interval (ms).
const HTTP_ACCEPT_POLL_MS: u64 = 100;
/// TCP accept backoff on `WouldBlock` (ms).
#[cfg(not(target_arch = "wasm32"))]
const TCP_ACCEPT_BACKOFF_MS: u64 = 50;
/// WebSocket sniff poll interval while the head is incomplete (ms).
#[cfg(not(target_arch = "wasm32"))]
const SNIFF_POLL_MS: u64 = 10;
/// How many consecutive unreadable requests end the HTTP loop.
///
/// A malformed request (an unparsable request line, raw bytes in the URL)
/// or an aborted connection closes that one connection — it must not take
/// the server down. The counter only stops a permanently broken listener
/// from spinning the loop forever.
const MAX_REQUEST_ERRORS: u32 = 8;
/// HTTP 400 Bad Request.
const HTTP_BAD_REQUEST: u16 = 400;
/// HTTP 403 Forbidden.
const HTTP_FORBIDDEN: u16 = 403;
/// HTTP 413 Payload Too Large.
const HTTP_PAYLOAD_TOO_LARGE: u16 = 413;
/// HTTP 415 Unsupported Media Type.
const HTTP_UNSUPPORTED_MEDIA: u16 = 415;
/// HTTP 500 Internal Server Error.
const HTTP_INTERNAL_ERROR: u16 = 500;

/// Editor frontend root. Resolution order:
///   1. `--editor-dir <path>` CLI argument
///   2. `ORNIS_EDITOR_DIR` environment variable
///   3. `<workspace>/editor-v2` (this crate lives at `crates/editor-backend`,
///      so CARGO_MANIFEST_DIR is two levels below the workspace root)
fn assets_root() -> PathBuf {
    let mut args = std::env::args().skip_while(|a| a != "--editor-dir");
    if args.next().is_some()
        && let Some(dir) = args.next()
    {
        return PathBuf::from(dir);
    }
    if let Ok(dir) = std::env::var("ORNIS_EDITOR_DIR")
        && !dir.is_empty()
    {
        return PathBuf::from(dir);
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../editor-v2")
}

/// The HTTP remote editor server: serves the static editor assets and the
/// `/api/*` endpoints from background threads; `stop` shuts them down and joins.
///
/// Transport layout: the public port is owned by a plain `TcpListener` that
/// peek-dispatches each connection — `/api/events` WebSocket upgrades are
/// framed by tungstenite right here (over our own `TcpStream`, so read
/// timeouts are legitimate socket options), everything else is byte-proxied
/// to an internal tiny_http server on an ephemeral port.
pub struct RemoteEditor {
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
    accept_handle: Option<JoinHandle<()>>,
    websocket_handles: Arc<Mutex<Vec<JoinHandle<()>>>>,
}

impl RemoteEditor {
    /// Bind `127.0.0.1:{port}` and start serving. On bind failure prints an
    /// error and returns an inert handle instead of panicking.
    pub fn start(port: u16, game_tx: Sender<UiCommand>, game_rx: Receiver<GameEvent>) -> Self {
        let inert = || Self {
            stop: Arc::new(AtomicBool::new(true)),
            handle: None,
            accept_handle: None,
            websocket_handles: Arc::new(Mutex::new(Vec::new())),
        };
        let addr = format!("127.0.0.1:{port}");
        let listener = match TcpListener::bind(&addr) {
            Ok(listener) => listener,
            Err(e) => {
                eprintln!("ornis: remote editor failed to bind {addr}: {e}");
                return inert();
            }
        };
        let internal = match Server::http("127.0.0.1:0") {
            Ok(server) => server,
            Err(e) => {
                eprintln!("ornis: remote editor failed to bind internal HTTP server: {e}");
                return inert();
            }
        };
        let Some(internal_addr) = internal.server_addr().to_ip() else {
            eprintln!("ornis: remote editor internal HTTP server has no IP address");
            return inert();
        };
        let internal_port = internal_addr.port();

        let stop = Arc::new(AtomicBool::new(false));
        // Replay log shared between the internal HTTP server thread (which
        // drains `game_rx` into it) and the `/api/events` socket handlers.
        let event_log = Arc::new(Mutex::new(EventLog::default()));
        let stop_clone = stop.clone();
        let websocket_handles = Arc::new(Mutex::new(Vec::new()));
        let websocket_handles_for_accept = Arc::clone(&websocket_handles);
        let game_tx_for_accept = game_tx.clone();
        let event_log_for_accept = Arc::clone(&event_log);
        let accept_handle = spawn_accept_loop(
            listener,
            stop_clone,
            game_tx_for_accept,
            event_log_for_accept,
            websocket_handles_for_accept,
            internal_port,
            port,
        );
        let stop_clone = stop.clone();

        let Ok(handle) = thread::Builder::new()
            .name("remote-editor".into())
            .spawn(move || serve(internal, stop_clone, game_tx, game_rx, event_log, port))
        else {
            eprintln!("ornis: remote editor failed to spawn serve thread");
            return inert();
        };

        eprintln!("ornis: remote editor at http://{addr}");
        Self {
            stop,
            handle: Some(handle),
            accept_handle,
            websocket_handles,
        }
    }

    /// Signal shutdown and join the server threads.
    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
        if let Some(handle) = self.accept_handle.take() {
            let _ = handle.join();
        }
        join_background_threads(&self.websocket_handles);
    }
}

/// Join connection threads, then any handler they pushed before exiting.
///
/// A dispatch thread records its WebSocket handler in the same list and
/// returns, so a single drain would leave that handler unjoined. Finished
/// handles may already have been dropped when a later connection was
/// queued; anything still here is joined, including that handler.
fn join_background_threads(handles: &Mutex<Vec<JoinHandle<()>>>) {
    loop {
        let pending = std::mem::take(
            &mut *handles
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()),
        );
        if pending.is_empty() {
            break;
        }
        for handle in pending {
            let _ = handle.join();
        }
    }
}

impl Drop for RemoteEditor {
    fn drop(&mut self) {
        self.stop();
    }
}

const EMPTY_STATUS: &str = r#"{"entity_count":0,"name":"Ornis Engine","version":0,"sequence":0}"#;
const EMPTY_SCENE: &str = r#"{"version":0,"entity_count":0,"entities":[],"lights":[],"camera":null,"ambient":null,"sequence":0}"#;

/// Snapshot payloads refreshed out of the game-event stream; served by the
/// `/api/status`, `/api/scene` and `/api/schema` endpoints until the next
/// snapshot arrives. `sequence` is transport metadata and is independent of
/// the scene's authoritative `version`.
struct Snapshots {
    status: String,
    scene: String,
    schema: String,
    sequence: EventSeq,
}

impl Default for Snapshots {
    fn default() -> Self {
        Self {
            status: EMPTY_STATUS.to_string(),
            scene: EMPTY_SCENE.to_string(),
            schema: EMPTY_SCHEMA.to_string(),
            sequence: EventSeq::new(0),
        }
    }
}

const EVENT_HISTORY_CAPACITY: usize = 256;

/// One user-facing event plus its server-side replay sequence.
#[derive(Debug, Clone)]
struct EventRecord {
    sequence: EventSeq,
    event: GameEvent,
}

/// Bounded replay log for `/api/events?after=<sequence>`.
///
/// Snapshot cache updates use their own sequence field; this cursor covers
/// command/completion/domain events that are returned by `/api/events`.
#[derive(Debug)]
struct EventLog {
    records: VecDeque<EventRecord>,
    next_sequence: EventSeq,
}

impl Default for EventLog {
    fn default() -> Self {
        Self {
            records: VecDeque::new(),
            next_sequence: EventSeq::new(1),
        }
    }
}

impl EventLog {
    fn push(&mut self, event: GameEvent) {
        let sequence = EventSeq::new(self.next_sequence.get().max(1));
        self.next_sequence = EventSeq::new(sequence.get().saturating_add(1));
        if self.records.len() == EVENT_HISTORY_CAPACITY {
            self.records.pop_front();
        }
        self.records.push_back(EventRecord { sequence, event });
    }

    fn after(&self, cursor: EventSeq) -> Vec<EventRecord> {
        let mut events = Vec::new();
        if let Some(first) = self.records.front()
            && cursor.get().saturating_add(1) < first.sequence.get()
        {
            events.push(EventRecord {
                sequence: EventSeq::new(first.sequence.get().saturating_sub(1)),
                event: GameEvent::EventGap {
                    after: cursor,
                    oldest: first.sequence,
                },
            });
        }
        events.extend(
            self.records
                .iter()
                .filter(|record| record.sequence > cursor)
                .cloned(),
        );
        events
    }
}

/// Internal HTTP loop: drains `game_rx` into the shared replay log and
/// answers proxied plain-HTTP requests. WebSocket upgrades never reach this
/// loop — the public accept loop dispatches them to tungstenite beforehand.
fn serve(
    server: Server,
    stop: Arc<AtomicBool>,
    game_tx: Sender<UiCommand>,
    game_rx: Receiver<GameEvent>,
    event_log: Arc<Mutex<EventLog>>,
    server_port: u16,
) {
    let mut snapshots = Snapshots::default();
    let mut next_request_id = RequestId::new(1);
    let root = assets_root();
    let mut request_errors: u32 = 0;

    loop {
        if stop.load(Ordering::Relaxed) {
            break;
        }
        {
            let mut buffer = event_log
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            drain_game_events(&game_rx, &mut buffer, &mut snapshots);
        }

        // Accept one request with a short timeout.
        let mut request =
            match server.recv_timeout(std::time::Duration::from_millis(HTTP_ACCEPT_POLL_MS)) {
                Ok(Some(r)) => r,
                Ok(None) => continue,
                Err(_) => {
                    // The request could not be read: a malformed request
                    // line, raw bytes in the URL, or a client that hung
                    // up. That closes one connection, not the server — the
                    // other endpoints keep answering. Only a permanently
                    // broken listener stops the loop.
                    request_errors += 1;
                    if request_errors > MAX_REQUEST_ERRORS {
                        break;
                    }
                    continue;
                }
            };
        request_errors = 0;

        // A panic in one handler must not take the whole editor server
        // down: the client gets an error, the loop keeps serving the other
        // endpoints. The request path is untrusted input, so the handler
        // is a place where a panic is a denial of service, not a crash
        // report.
        let response = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            route_request(
                &root,
                &mut request,
                &event_log,
                &snapshots,
                &game_tx,
                &mut next_request_id,
                server_port,
            )
        }))
        .unwrap_or_else(|_| error_response(HTTP_INTERNAL_ERROR, "internal error"));
        let _ = request.respond(response);
    }
}

fn header_value(request: &Request, name: &'static str) -> Option<String> {
    request
        .headers()
        .iter()
        .find(|header| header.field.equiv(name))
        .map(|header| header.value.to_string())
}

// ── `/api/events` transport ─────────────────────────────────────────────
// The public port is a plain `TcpListener` (see `accept_loop`): each
// connection is peek-dispatched by `classify_connection`. WebSocket upgrades
// for `/api/events` are framed by tungstenite over our own `TcpStream`, so
// read timeouts are legitimate socket options — this replaces the
// hand-rolled handshake/SHA-1/base64/framing and the raw-fd timeout hack.
// Everything else is byte-proxied to the internal tiny_http server.
//
// Wire protocol (unchanged, byte-compatible): the server sends unmasked
// text frames carrying JSON event batches, empty pings every
// `WS_HEARTBEAT_INTERVAL`, and close code 1001 (`Away`) on shutdown; the
// client sends masked text/binary frames carrying `BrowserInput` snapshots.

/// Read timeout for `/api/events` sockets: bounds one poll iteration so the
/// push loop stays responsive. Set via the public `TcpStream` API.
#[cfg(not(target_arch = "wasm32"))]
const WS_READ_TIMEOUT: Duration = Duration::from_millis(10);
/// Idle interval between heartbeat pings.
#[cfg(not(target_arch = "wasm32"))]
const WS_HEARTBEAT_INTERVAL: Duration = Duration::from_secs(15);
/// Push-loop cadence for newly appended replay records.
#[cfg(not(target_arch = "wasm32"))]
const WS_PUSH_INTERVAL: Duration = Duration::from_millis(100);
/// Max HTTP head bytes peeked for routing; larger heads fall through to
/// plain HTTP (the client then uses the polling fallback).
#[cfg(not(target_arch = "wasm32"))]
const SNIFF_HEAD_LIMIT: usize = 8192;
/// Total budget for completing the routing peek of one connection.
#[cfg(not(target_arch = "wasm32"))]
const SNIFF_TIMEOUT: Duration = Duration::from_secs(5);

/// Server side of one `/api/events` stream: tungstenite over our own socket.
#[cfg(not(target_arch = "wasm32"))]
type EventsSocket = WebSocket<TcpStream>;

/// Routing outcome for one accepted TCP connection. Carries the replay
/// cursor for event streams so the handshake path never re-parses the URL.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ConnectionRoute {
    /// RFC 6455 upgrade for exactly `/api/events`, with the `?after=` cursor.
    EventsStream { cursor: EventSeq },
    /// Anything else: byte-proxy to the internal HTTP server.
    Http,
}

/// What the connection handler should do after one inbound poll.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ServeAction {
    /// Keep serving: a frame was handled or none was available.
    KeepServing,
    /// Terminate: the peer closed or the transport died.
    StopServing,
}

/// Spawn the public-port accept loop. Native only: browsers have no
/// loopback listener, so the wasm32 twin below drops the bound socket and
/// yields no thread (the internal tiny_http server is likewise never
/// driven — `RemoteEditor::start` is not called from wasm targets).
#[cfg(not(target_arch = "wasm32"))]
fn spawn_accept_loop(
    listener: TcpListener,
    stop: Arc<AtomicBool>,
    game_tx: Sender<UiCommand>,
    event_log: Arc<Mutex<EventLog>>,
    websocket_handles: Arc<Mutex<Vec<JoinHandle<()>>>>,
    internal_port: u16,
    server_port: u16,
) -> Option<JoinHandle<()>> {
    thread::Builder::new()
        .name("remote-editor-accept".into())
        .spawn(move || {
            accept_loop(
                listener,
                stop,
                game_tx,
                event_log,
                websocket_handles,
                internal_port,
                server_port,
            )
        })
        .ok()
}

/// wasm32 twin of [`spawn_accept_loop`]: no accept loop in the browser.
#[cfg(target_arch = "wasm32")]
fn spawn_accept_loop(
    _listener: TcpListener,
    _stop: Arc<AtomicBool>,
    _game_tx: Sender<UiCommand>,
    _event_log: Arc<Mutex<EventLog>>,
    _websocket_handles: Arc<Mutex<Vec<JoinHandle<()>>>>,
    _internal_port: u16,
    _server_port: u16,
) -> Option<JoinHandle<()>> {
    None
}

/// Accept loop for the public port. Each accepted socket is forced into
/// blocking mode and sniffed on its own thread — a silent peer can sit in
/// [`classify_connection`] for up to [`SNIFF_TIMEOUT`], and doing that on
/// the accept thread would stall every other client. The sniff then starts
/// the tungstenite event stream or the internal HTTP proxy. Runs until
/// `stop`. `server_port` is the public port: it feeds the WebSocket
/// `Origin` gate (proxied HTTP keeps its bytes, so the internal server
/// checks the same port independently — see [`check_post_guards`]). Native
/// only (see the transport note at the tungstenite imports).
#[cfg(not(target_arch = "wasm32"))]
fn accept_loop(
    listener: TcpListener,
    stop: Arc<AtomicBool>,
    game_tx: Sender<UiCommand>,
    event_log: Arc<Mutex<EventLog>>,
    websocket_handles: Arc<Mutex<Vec<JoinHandle<()>>>>,
    internal_port: u16,
    server_port: u16,
) {
    if listener.set_nonblocking(true).is_err() {
        return;
    }
    while !stop.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((stream, _)) => {
                enqueue_connection(
                    stream,
                    &stop,
                    &game_tx,
                    &event_log,
                    &websocket_handles,
                    internal_port,
                    server_port,
                );
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(TCP_ACCEPT_BACKOFF_MS));
            }
            Err(_) => thread::sleep(Duration::from_millis(TCP_ACCEPT_BACKOFF_MS)),
        }
    }
}

/// Put an accepted socket onto its own thread and remember the handle so
/// [`join_background_threads`] can wait for it (and for a WebSocket handler
/// it may spawn) on shutdown.
///
/// macOS and Windows copy the listener's non-blocking flag onto accepted
/// sockets. `peek`, tungstenite and the proxy copy all assume a blocking
/// stream; `WouldBlock` from a non-blocking accept breaks every one of them.
#[cfg(not(target_arch = "wasm32"))]
fn enqueue_connection(
    stream: TcpStream,
    stop: &Arc<AtomicBool>,
    game_tx: &Sender<UiCommand>,
    event_log: &Arc<Mutex<EventLog>>,
    websocket_handles: &Arc<Mutex<Vec<JoinHandle<()>>>>,
    internal_port: u16,
    server_port: u16,
) {
    if stream.set_nonblocking(false).is_err() {
        return;
    }
    let stop = Arc::clone(stop);
    let game_tx = game_tx.clone();
    let event_log = Arc::clone(event_log);
    let handles_for_thread = Arc::clone(websocket_handles);
    let spawned = thread::Builder::new()
        .name("remote-editor-dispatch".into())
        .spawn(move || {
            dispatch_connection(
                stream,
                &stop,
                &game_tx,
                &event_log,
                &handles_for_thread,
                internal_port,
                server_port,
            );
        });
    if let Ok(handle) = spawned {
        push_connection_handle(websocket_handles, handle);
    }
}

/// Remember `handle` after dropping threads that have already exited.
///
/// One dispatch thread is queued per accepted connection and exits as soon
/// as the WebSocket handler or the HTTP proxy is running, so the list would
/// otherwise grow without bound until [`RemoteEditor::stop`]. Dropping a
/// finished [`JoinHandle`] does not detach a live thread.
#[cfg(not(target_arch = "wasm32"))]
fn push_connection_handle(handles: &Mutex<Vec<JoinHandle<()>>>, handle: JoinHandle<()>) {
    let mut pending = handles
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    pending.retain(|existing| !existing.is_finished());
    pending.push(handle);
}

/// Sniff one connection and either spawn a joined event-stream handler or
/// proxy it to the internal HTTP server. Runs off the accept thread.
#[cfg(not(target_arch = "wasm32"))]
fn dispatch_connection(
    stream: TcpStream,
    stop: &Arc<AtomicBool>,
    game_tx: &Sender<UiCommand>,
    event_log: &Arc<Mutex<EventLog>>,
    websocket_handles: &Arc<Mutex<Vec<JoinHandle<()>>>>,
    internal_port: u16,
    server_port: u16,
) {
    if stream.set_read_timeout(Some(SNIFF_TIMEOUT)).is_err() {
        return;
    }
    match classify_connection(&stream) {
        ConnectionRoute::EventsStream { cursor } => {
            let event_log = Arc::clone(event_log);
            let stop = Arc::clone(stop);
            let game_tx = game_tx.clone();
            if let Ok(handle) = thread::Builder::new()
                .name("remote-editor-websocket".into())
                .spawn(move || {
                    serve_events_stream(stream, event_log, stop, cursor, game_tx, server_port)
                })
            {
                push_connection_handle(websocket_handles, handle);
            }
        }
        ConnectionRoute::Http => proxy_http(stream, internal_port),
    }
}

/// Peek at the pending HTTP head without consuming it and decide where the
/// connection goes. Anything that is not a complete, well-formed
/// `/api/events` WebSocket upgrade — including timeouts, oversize heads and
/// undecodable bytes — routes to plain HTTP, where tiny_http answers (and
/// the editor falls back to cursor polling).
#[cfg(not(target_arch = "wasm32"))]
fn classify_connection(stream: &TcpStream) -> ConnectionRoute {
    let mut buf = vec![0_u8; SNIFF_HEAD_LIMIT];
    let deadline = Instant::now() + SNIFF_TIMEOUT;
    loop {
        match stream.peek(&mut buf) {
            Ok(0) => return ConnectionRoute::Http,
            Ok(n) => match sniff_route(&buf[..n]) {
                Some(route) => return route,
                None if n >= SNIFF_HEAD_LIMIT => return ConnectionRoute::Http,
                None => {
                    if Instant::now() >= deadline {
                        return ConnectionRoute::Http;
                    }
                    thread::sleep(Duration::from_millis(SNIFF_POLL_MS));
                }
            },
            Err(_) => return ConnectionRoute::Http,
        }
    }
}

/// Route one peeked head: `Some` when the head is complete, `None` when more
/// bytes are needed. Mirrors the old upgrade gate exactly — path
/// `/api/events` plus `Upgrade: websocket` (case-insensitive) — without
/// tightening it: tungstenite itself enforces the remaining RFC 6455
/// requirements (method, version, key) during the handshake.
#[cfg(not(target_arch = "wasm32"))]
fn sniff_route(head: &[u8]) -> Option<ConnectionRoute> {
    let text = std::str::from_utf8(head).ok()?;
    let end = text.find("\r\n\r\n")?;
    let mut lines = text[..end].split("\r\n");
    let target = lines.next()?.split_whitespace().nth(1)?;
    if target.split('?').next() != Some("/api/events") {
        return Some(ConnectionRoute::Http);
    }
    let upgrade = lines
        .filter_map(|line| line.split_once(':'))
        .any(|(name, value)| {
            name.trim().eq_ignore_ascii_case("upgrade")
                && value.trim().eq_ignore_ascii_case("websocket")
        });
    if !upgrade {
        return Some(ConnectionRoute::Http);
    }
    Some(ConnectionRoute::EventsStream {
        cursor: event_cursor(target),
    })
}

/// Serve one WebSocket `/api/events` connection over our own `TcpStream`.
/// Bidirectional: the server pushes replay records past the initial cursor
/// and newly appended ones; client text/binary frames carry command
/// envelopes or `BrowserInput` snapshots forwarded to the game thread.
/// Idle connections get periodic pings; server shutdown sends close code
/// 1001 (`Away`).
///
/// `#[allow]` below: tungstenite's `Callback` fixes the handshake error
/// type to `ErrorResponse` (a full HTTP response, inherently large), so no
/// smaller `Err` spelling exists for the Origin gate.
#[allow(clippy::result_large_err)]
#[cfg(not(target_arch = "wasm32"))]
fn serve_events_stream(
    stream: TcpStream,
    event_log: Arc<Mutex<EventLog>>,
    stop: Arc<AtomicBool>,
    mut cursor: EventSeq,
    game_tx: Sender<UiCommand>,
    server_port: u16,
) {
    if stream.set_read_timeout(Some(WS_READ_TIMEOUT)).is_err() {
        return;
    }
    // `accept_unmasked_frames` preserves the previous transport's tolerance:
    // it unmasked when present and accepted frames without a mask instead of
    // failing the connection (browsers always mask; the old code tolerated).
    let config = tungstenite::protocol::WebSocketConfig::default().accept_unmasked_frames(true);
    // Same trust roots as `POST /api/*` (see [`decide_origin`]): a foreign
    // page must not read the event stream or inject input frames through a
    // socket — browsers always send `Origin` on WebSocket handshakes, so a
    // present-but-foreign value is denied while absent stays allowed for
    // non-browser clients.
    let mut ws = match accept_hdr_with_config(
        stream,
        |request: &WsRequest, response: WsResponse| {
            let origin = request
                .headers()
                .get("origin")
                .and_then(|value| value.to_str().ok());
            match decide_origin(origin, server_port) {
                OriginDecision::Allow => Ok(response),
                OriginDecision::Deny => {
                    let mut denied: ErrorResponse = response.map(|_| None);
                    *denied.status_mut() = StatusCode::FORBIDDEN;
                    Err(denied)
                }
            }
        },
        Some(config),
    ) {
        Ok(ws) => ws,
        // Tungstenite already wrote the rejection response.
        Err(_) => return,
    };
    let mut last_heartbeat = Instant::now();

    loop {
        if stop.load(Ordering::Relaxed) {
            break;
        }
        match poll_inbound(&mut ws, &game_tx) {
            ServeAction::KeepServing => {}
            ServeAction::StopServing => return,
        }
        if push_pending(&mut ws, &event_log, &mut cursor).is_err() {
            return;
        }
        if last_heartbeat.elapsed() >= WS_HEARTBEAT_INTERVAL {
            if ws.send(Message::Ping(Bytes::new())).is_err() {
                return;
            }
            last_heartbeat = Instant::now();
        }
        thread::sleep(WS_PUSH_INTERVAL);
    }
    let _ = ws.close(Some(CloseFrame {
        code: CloseCode::Away,
        reason: Utf8Bytes::from_static(""),
    }));
}

/// Read one inbound message without blocking the push loop (the socket has
/// `WS_READ_TIMEOUT`): forward data frames as commands or `BrowserInput`,
/// drive tungstenite's automatic pong/close replies, and report whether
/// serving should continue.
#[cfg(not(target_arch = "wasm32"))]
fn poll_inbound(ws: &mut EventsSocket, game_tx: &Sender<UiCommand>) -> ServeAction {
    match ws.read() {
        Ok(Message::Text(payload)) => {
            forward_client_frame(payload.as_bytes(), game_tx);
            ServeAction::KeepServing
        }
        Ok(Message::Binary(payload)) => {
            forward_client_frame(&payload, game_tx);
            ServeAction::KeepServing
        }
        // Pings are answered with a queued pong by tungstenite itself; the
        // reply flushes on the next read/write. Pongs need no handling.
        // `Frame` never surfaces from `read`.
        Ok(Message::Ping(_)) | Ok(Message::Pong(_)) | Ok(Message::Frame(_)) => {
            ServeAction::KeepServing
        }
        Ok(Message::Close(_)) => {
            // Flush the queued close echo before dropping the socket.
            let _ = ws.flush();
            ServeAction::StopServing
        }
        Err(tungstenite::Error::Io(err))
            if err.kind() == std::io::ErrorKind::WouldBlock
                || err.kind() == std::io::ErrorKind::TimedOut =>
        {
            // No frame available — the push loop continues. Partial frames
            // stay buffered inside tungstenite and resume on the next read.
            ServeAction::KeepServing
        }
        Err(_) => ServeAction::StopServing,
    }
}

/// Forward one client data frame to the game thread. Garbage payloads are
/// dropped like on the POST endpoints.
#[cfg(not(target_arch = "wasm32"))]
fn forward_client_frame(payload: &[u8], game_tx: &Sender<UiCommand>) {
    if let Some(command) = parse_client_frame(payload) {
        let _ = game_tx.send(command);
    }
}

/// Parse one client WS data frame: a `{"type": …, "data": …}` command
/// envelope takes precedence, otherwise the frame is a `BrowserInput`
/// snapshot (the legacy, input-only shape). The update path is the same
/// as `POST /api/command` / `POST /api/input`, so WS clients (`select`
/// from the replica) are validated exactly like HTTP callers.
#[cfg(not(target_arch = "wasm32"))]
fn parse_client_frame(payload: &[u8]) -> Option<UiCommand> {
    if let Ok(text) = std::str::from_utf8(payload)
        && let Some(command) = parse_command_payload(text)
    {
        return Some(command);
    }
    parse_browser_input(payload).map(|input| UiCommand::Input { input })
}

/// Push replay records past `cursor` as one text frame. `Err` means the
/// connection died; the caller terminates the handler (the client is
/// expected to reconnect with its last cursor).
#[cfg(not(target_arch = "wasm32"))]
fn push_pending(
    ws: &mut EventsSocket,
    event_log: &Arc<Mutex<EventLog>>,
    cursor: &mut EventSeq,
) -> Result<(), tungstenite::Error> {
    let records = event_log
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .after(*cursor);
    if let Some(last) = records.last() {
        *cursor = last.sequence;
        ws.send(Message::text(format_event_records(&records)))?;
    }
    Ok(())
}

/// Proxy one plain-HTTP connection to the internal tiny_http server.
/// Byte-transparent in both directions, so HTTP semantics (keep-alive,
/// framing, guards) stay exactly tiny_http's.
///
/// The sniff read timeout is cleared first. It is only a routing budget;
/// left in place, `io::copy` treats keep-alive idle as an error and the
/// sibling pump stays blocked on a cloned socket. With the timeout gone,
/// idle keep-alive never ends either copy: both threads stay blocked in
/// `read`, and the next request still flows. tiny_http does not close an
/// idle HTTP/1.1 connection on its own — it waits for another request,
/// `Connection: close`, or EOF. A peer that vanishes with neither FIN nor
/// RST therefore leaves both pumps blocked; that is an idle socket, not
/// the old hang, and it is the same wait tiny_http is already in.
#[cfg(not(target_arch = "wasm32"))]
fn proxy_http(client: TcpStream, internal_port: u16) {
    if client.set_read_timeout(None).is_err() {
        return;
    }
    let upstream = match TcpStream::connect(("127.0.0.1", internal_port)) {
        Ok(upstream) => upstream,
        Err(_) => return,
    };
    let (client_reader, client_writer) = match (client.try_clone(), client.try_clone()) {
        (Ok(reader), Ok(writer)) => (reader, writer),
        _ => return,
    };
    let (upstream_reader, upstream_writer) = match (upstream.try_clone(), upstream.try_clone()) {
        (Ok(reader), Ok(writer)) => (reader, writer),
        _ => return,
    };
    drop(client);
    drop(upstream);
    for (name, from, to) in [
        ("remote-editor-proxy-up", client_reader, upstream_writer),
        ("remote-editor-proxy-down", upstream_reader, client_writer),
    ] {
        let _ = thread::Builder::new()
            .name(name.into())
            .spawn(move || pump_one(from, to));
    }
}

/// Copy bytes one direction until EOF or error.
///
/// A clean EOF is a half-close: only the destination's write side is shut
/// down, so the FIN reaches the peer and the reverse direction can still
/// deliver a response (a client that `shutdown(Write)`s after its request
/// must be able to read that response). An I/O error shuts both sockets
/// down instead — a cloned fd would otherwise leave the sibling blocked
/// even though this direction is already dead. Idle keep-alive hits
/// neither path; the sniff timeout was cleared, so `io::copy` waits.
#[cfg(not(target_arch = "wasm32"))]
fn pump_one(mut from: TcpStream, mut to: TcpStream) {
    match std::io::copy(&mut from, &mut to) {
        Ok(_) => {
            let _ = to.shutdown(std::net::Shutdown::Write);
        }
        Err(_) => {
            let _ = from.shutdown(std::net::Shutdown::Both);
            let _ = to.shutdown(std::net::Shutdown::Both);
        }
    }
}

/// Drain incoming game events into `buffer`. "status"/"scene"/"schema"
/// snapshots only refresh the endpoint caches — they are not user-facing
/// events, so they skip the buffer.
fn drain_game_events(game_rx: &Receiver<GameEvent>, buffer: &mut EventLog, snaps: &mut Snapshots) {
    while let Ok(ev) = game_rx.try_recv() {
        match &ev {
            GameEvent::CustomEvent {
                cmd_type,
                json_data,
            } if cmd_type.as_str() == "status" => {
                snaps.sequence = snaps.sequence.next();
                snaps.status = add_sequence(json_data, snaps.sequence);
                continue;
            }
            GameEvent::CustomEvent {
                cmd_type,
                json_data,
            } if cmd_type.as_str() == "scene" => {
                snaps.sequence = snaps.sequence.next();
                snaps.scene = add_sequence(json_data, snaps.sequence);
                continue;
            }
            GameEvent::CustomEvent {
                cmd_type,
                json_data,
            } if cmd_type.as_str() == "schema" => {
                snaps.sequence = snaps.sequence.next();
                snaps.schema = add_sequence(json_data, snaps.sequence);
                continue;
            }
            _ => {}
        }
        buffer.push(ev);
    }
}

/// Add transport sequence metadata to an object snapshot while preserving
/// its existing JSON shape. The scene's authoritative `version` remains a
/// separate field and is never rewritten.
fn add_sequence(body: &str, sequence: EventSeq) -> String {
    let Ok(mut value) = serde_json::from_str::<serde_json::Value>(body) else {
        return body.to_owned();
    };
    let Some(object) = value.as_object_mut() else {
        return body.to_owned();
    };
    object.insert("sequence".into(), serde_json::json!(sequence));
    serde_json::to_string(&value).unwrap_or_else(|_| body.to_owned())
}

/// Serialize the shared [`CommandAck`] wire type. Field order (`accepted`,
/// `request_id`, optional `error`) is pinned by the protocol crate and stays
/// byte-identical to the former manual `json!` assembly.
fn command_ack_json(ack: &CommandAck) -> String {
    serde_json::to_string(ack).expect("CommandAck is plain serde data")
}

fn allocate_request_id(next_request_id: &mut RequestId) -> RequestId {
    let request_id = RequestId::new(next_request_id.get().max(1));
    *next_request_id = request_id.next();
    request_id
}

/// Use a client-provided positive request id when present; otherwise allocate
/// a monotonic server id. Advancing the allocator past a supplied id avoids
/// collisions with subsequent generated ids.
fn command_request_id(body: &str, next_request_id: &mut RequestId) -> RequestId {
    let requested = serde_json::from_str::<serde_json::Value>(body)
        .ok()
        .and_then(|value| value.get("request_id").and_then(|id| id.as_u64()))
        .filter(|&id| id > 0)
        .map(RequestId::new);
    if let Some(request_id) = requested {
        if request_id >= *next_request_id {
            *next_request_id = request_id.next();
        }
        request_id
    } else {
        allocate_request_id(next_request_id)
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// POST /api/* request guards: CSRF + DNS-rebinding + payload limits.
// ═══════════════════════════════════════════════════════════════════════════
// The editor server binds `127.0.0.1` without authentication, so any page
// open in the browser could otherwise POST to it. Every mutating endpoint
// re-checks three trust roots before touching the body: the `Host` header
// (DNS-rebinding — the socket must be addressed as this loopback server,
// not as `evil.com` resolving to 127.0.0.1), the `Origin` header (CSRF —
// only the served editor page may drive the API from a browser;
// non-browser clients send no `Origin` and stay allowed), and the
// `Content-Type` (JSON only — blocks `text/plain` simple-request CSRF).
// Bodies are read bounded ([`MAX_COMMAND_BYTES`]). GET endpoints are
// read-only and intentionally unguarded.

/// Maximum accepted body size for `POST /api/*` (1 MiB): command and input
/// payloads are small JSON snapshots, so anything larger is rejected with
/// 413 before parsing.
pub const MAX_COMMAND_BYTES: usize = 1 << 20;

/// Verdict of a loopback header check — an enum, never a bare `bool`, so
/// call sites read as `decide_host(..) == OriginDecision::Deny`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OriginDecision {
    /// The header is absent (non-browser client) or names this server.
    Allow,
    /// The header names a foreign origin/host: reject with 403.
    Deny,
}

/// CSRF gate for `POST /api/*`: an absent `Origin` (curl, raw-socket
/// clients) is allowed; a present one must exactly match the served editor
/// page (`http://127.0.0.1:{port}` or `http://localhost:{port}`).
#[must_use]
pub fn decide_origin(origin: Option<&str>, server_port: u16) -> OriginDecision {
    let Some(origin) = origin else {
        return OriginDecision::Allow;
    };
    let origin = origin.trim().trim_end_matches('/').to_ascii_lowercase();
    if origin == format!("http://127.0.0.1:{server_port}")
        || origin == format!("http://localhost:{server_port}")
    {
        OriginDecision::Allow
    } else {
        OriginDecision::Deny
    }
}

/// DNS-rebinding gate for `POST /api/*`: an absent `Host` is allowed
/// (plain HTTP/1.0 clients); a present one must be this loopback server
/// (`127.0.0.1:{port}` or `localhost:{port}`).
#[must_use]
pub fn decide_host(host: Option<&str>, server_port: u16) -> OriginDecision {
    let Some(host) = host else {
        return OriginDecision::Allow;
    };
    let host = host.trim().to_ascii_lowercase();
    if host == format!("127.0.0.1:{server_port}") || host == format!("localhost:{server_port}") {
        OriginDecision::Allow
    } else {
        OriginDecision::Deny
    }
}

/// Why a `POST /api/*` request was rejected before reaching the engine:
/// typed HTTP-guard failures with fixed status codes (never strings).
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ApiGuardError {
    /// `Origin` names a foreign page (CSRF).
    #[error("forbidden origin")]
    ForbiddenOrigin,
    /// `Host` is not this loopback server (DNS-rebinding).
    #[error("forbidden host")]
    ForbiddenHost,
    /// `Content-Type` is not `application/json`.
    #[error("unsupported media type: expected application/json")]
    UnsupportedMediaType,
    /// The body exceeds [`MAX_COMMAND_BYTES`].
    #[error("request body exceeds 1048576 bytes")]
    PayloadTooLarge,
}

impl ApiGuardError {
    /// HTTP status code for the rejection: 403 for trust roots, 415 for a
    /// wrong media type, 413 for an over-limit body.
    #[must_use]
    pub fn status_code(self) -> u16 {
        match self {
            Self::ForbiddenOrigin | Self::ForbiddenHost => HTTP_FORBIDDEN,
            Self::UnsupportedMediaType => HTTP_UNSUPPORTED_MEDIA,
            Self::PayloadTooLarge => HTTP_PAYLOAD_TOO_LARGE,
        }
    }
}

/// `Content-Type` gate for `POST /api/*`: requires `application/json`,
/// tolerating parameters (`application/json; charset=utf-8`) and case
/// differences. Absent or foreign types are rejected (415).
pub fn check_content_type(value: Option<&str>) -> Result<(), ApiGuardError> {
    let Some(value) = value else {
        return Err(ApiGuardError::UnsupportedMediaType);
    };
    let mime = value
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    if mime == "application/json" {
        Ok(())
    } else {
        Err(ApiGuardError::UnsupportedMediaType)
    }
}

/// Read a request body bounded by `limit` bytes: longer bodies are rejected
/// with [`ApiGuardError::PayloadTooLarge`] without buffering the excess.
/// Best-effort like the previous unbounded read — a torn stream yields
/// whatever arrived (later rejected as invalid JSON), and non-UTF-8 bytes
/// surface the same way.
pub fn read_limited_body(reader: &mut dyn Read, limit: usize) -> Result<String, ApiGuardError> {
    let mut body = String::new();
    let _ = reader.take(limit as u64 + 1).read_to_string(&mut body);
    if body.len() > limit {
        Err(ApiGuardError::PayloadTooLarge)
    } else {
        Ok(body)
    }
}

/// The three header/body gates for `POST /api/*`, in rejection order:
/// `Host` (403), `Origin` (403), `Content-Type` (415). The body limit (413)
/// applies when the body is actually read.
fn check_post_guards(request: &Request, server_port: u16) -> Result<(), ApiGuardError> {
    if decide_host(header_value(request, "Host").as_deref(), server_port) == OriginDecision::Deny {
        return Err(ApiGuardError::ForbiddenHost);
    }
    if decide_origin(header_value(request, "Origin").as_deref(), server_port)
        == OriginDecision::Deny
    {
        return Err(ApiGuardError::ForbiddenOrigin);
    }
    check_content_type(header_value(request, "Content-Type").as_deref())
}

/// JSON rejection body for a guard failure, carrying its status code.
fn guard_response(error: ApiGuardError) -> Response<Cursor<Vec<u8>>> {
    let body = serde_json::json!({"accepted": false, "error": error.to_string()}).to_string();
    with_json_content_type(Response::from_string(body).with_status_code(error.status_code()))
}

// ═══════════════════════════════════════════════════════════════════════════
// Scene-path sandbox: `save_scene`/`load_scene` stay in assets/ or editor/.
// ═══════════════════════════════════════════════════════════════════════════
// Validation lives in two places, deliberately: the HTTP backend drops
// escaping paths fail-fast in [`build_command`] (never queued), and the
// session re-resolves every path on execution (defense in depth — direct
// `UiCommand` senders bypass the HTTP edge). Both sides share [`ScenePath`].

/// Validated scene-file roots: `<workspace>/assets` plus
/// `<workspace>/editor`. The only directories `save_scene`/`load_scene`
/// may read or write.
///
/// The fields are crate-visible: the sandbox is one value with three
/// paths, and the listing layer reads them directly instead of through
/// trivial accessors.
#[derive(Debug, Clone)]
pub struct SceneRoots {
    /// The workspace root the sandbox is anchored at.
    pub(crate) root: PathBuf,
    /// The `<workspace>/assets` directory.
    pub(crate) assets: PathBuf,
    /// The `<workspace>/editor` directory.
    pub(crate) editor: PathBuf,
}

impl SceneRoots {
    /// Roots anchored at `workspace_root`.
    #[must_use]
    pub fn new(workspace_root: &Path) -> Self {
        Self {
            root: workspace_root.to_path_buf(),
            assets: workspace_root.join("assets"),
            editor: workspace_root.join("editor"),
        }
    }

    /// Production roots: the workspace this crate was compiled in (the same
    /// `../../` convention as `assets_root`).
    #[must_use]
    pub fn workspace_defaults() -> Self {
        Self::new(&workspace_root())
    }

    /// The workspace root the sandbox is anchored at. Callers that
    /// re-validate a path after `canonicalize` (TOCTOU) need the same anchor.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }
}

/// Workspace root anchor: this crate lives at `crates/editor-backend`, so
/// its manifest dir is two levels below the root.
fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")))
}

/// Why a scene `path` was rejected: typed, never a plain string or panic.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ScenePathError {
    /// The `path` field was empty.
    #[error("scene path is empty")]
    Empty,
    /// The resolved path leaves `<workspace>/assets` and `<workspace>/editor`.
    #[error("scene path escapes the sandbox (<workspace>/assets, <workspace>/editor): {path}")]
    OutsideSandbox {
        /// The raw user-supplied path (for diagnostics, never joined blindly).
        path: String,
    },
}

/// A scene-file path validated to stay inside [`SceneRoots`].
///
/// Construction is the check: [`ScenePath::resolve`] joins a user-supplied
/// `save_scene`/`load_scene` `path` onto the workspace root (absolute inputs
/// are kept as-is), normalizes `.`/`..` lexically, and requires the result
/// to sit under `<workspace>/assets` or `<workspace>/editor` — a
/// component-wise prefix comparison, so `editor-evil/` never matches
/// `editor/`. Existing path prefixes are additionally canonicalized
/// (symlink hardening); not-yet-existing files keep the lexical verdict so
/// `save_scene` can create them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScenePath(PathBuf);

impl ScenePath {
    /// Validate `raw` against `roots`. See the type docs for the checks.
    ///
    /// # Errors
    ///
    /// [`ScenePathError::Empty`] for an empty input, [`ScenePathError::OutsideSandbox`]
    /// when the resolved path is not under either sandbox root.
    pub fn resolve(roots: &SceneRoots, raw: &str) -> Result<Self, ScenePathError> {
        if raw.is_empty() {
            return Err(ScenePathError::Empty);
        }
        let candidate = if Path::new(raw).is_absolute() {
            PathBuf::from(raw)
        } else {
            roots.root.join(raw)
        };
        let normalized = lexical_normalize(&candidate);
        let assets = lexical_normalize(&roots.assets);
        let editor = lexical_normalize(&roots.editor);
        if !normalized.starts_with(&assets) && !normalized.starts_with(&editor) {
            return Err(ScenePathError::OutsideSandbox {
                path: raw.to_owned(),
            });
        }
        if canonical_escapes(&assets, &editor, &normalized) {
            return Err(ScenePathError::OutsideSandbox {
                path: raw.to_owned(),
            });
        }
        Ok(Self(normalized))
    }

    /// The validated absolute path, for filesystem use.
    #[must_use]
    pub fn as_path(&self) -> &Path {
        &self.0
    }
}

/// Collapse `.`/`..`/duplicate separators without touching the filesystem
/// (the target may not exist yet for `save_scene`). A `..` that would climb
/// past the filesystem root is preserved, so the sandbox prefix check
/// below rejects it.
fn lexical_normalize(path: &Path) -> PathBuf {
    use std::path::Component;
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// Symlink hardening for a lexically approved candidate: canonicalize the
/// nearest existing ancestor and require it under a canonical root.
/// Layouts that cannot be verified (missing roots or ancestors) keep the
/// lexical verdict instead of failing closed on ordinary new files.
fn canonical_escapes(assets: &Path, editor: &Path, candidate: &Path) -> bool {
    let canonical_roots: Vec<PathBuf> = [assets, editor]
        .iter()
        .filter_map(|root| fs::canonicalize(root).ok())
        .collect();
    if canonical_roots.is_empty() {
        return false;
    }
    let mut current = candidate.to_path_buf();
    let mut tail: Vec<std::ffi::OsString> = Vec::new();
    loop {
        if current.exists() {
            let Ok(canonical) = fs::canonicalize(&current) else {
                return false;
            };
            let mut full = canonical;
            for component in tail.iter().rev() {
                full.push(component);
            }
            return !canonical_roots.iter().any(|root| full.starts_with(root));
        }
        let Some(name) = current.file_name() else {
            return false;
        };
        tail.push(name.to_os_string());
        current.pop();
    }
}

/// Serve one HTTP request. `/api/command` posts are validated, forwarded to
/// the game thread and acknowledged synchronously; snapshot responses carry
/// transport sequence metadata; everything else is answered from current
/// server state.
///
/// `server_port` is the bound loopback port: `POST /api/*` requests are
/// gated on it (see [`decide_host`]/[`decide_origin`]).
fn route_request(
    root: &Path,
    request: &mut Request,
    buffer: &Arc<Mutex<EventLog>>,
    snapshots: &Snapshots,
    game_tx: &Sender<UiCommand>,
    next_request_id: &mut RequestId,
    server_port: u16,
) -> Response<Cursor<Vec<u8>>> {
    let url = request.url().to_string();
    let method = request.method().as_str().to_string();
    let path = url.split('?').next().unwrap_or(url.as_str());

    match (method.as_str(), path) {
        ("GET", "/") | ("GET", "/index.html") => serve_static(root, "index.html"),
        // The editor root serves the same Dioxus entry; the wasm app picks
        // the editor root from the `/editor` pathname (issue #268).
        ("GET", "/editor") => serve_static(root, "index.html"),
        ("GET", "/api/status") => json_response(&snapshots.status),
        ("GET", "/api/scene") => json_response(&snapshots.scene),
        ("GET", "/api/schema") => json_response(&snapshots.schema),
        // One directory of the editor sandbox (`<workspace>/assets`,
        // `<workspace>/editor`): the Project panel's file seam.
        ("GET", "/api/files") => files_response(&url),
        // Sandboxed asset bytes (HDRI and other scene-relative files) for
        // the browser viewport, which cannot read the host filesystem.
        ("GET", "/api/asset") => asset_response(&url, snapshots),
        ("GET", "/api/events") => {
            let cursor = event_cursor(&url);
            let records = buffer
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .after(cursor);
            let body = format_event_records(&records);
            json_response(&body)
        }
        ("POST", "/api/command") => {
            if let Err(guard) = check_post_guards(request, server_port) {
                return guard_response(guard);
            }
            let body = match read_limited_body(request.as_reader(), MAX_COMMAND_BYTES) {
                Ok(body) => body,
                Err(guard) => return guard_response(guard),
            };
            let request_id = command_request_id(&body, next_request_id);
            let ack = post_command(&body, game_tx, request_id);
            let ack_body = command_ack_json(&ack);
            json_response(&ack_body)
        }
        ("POST", "/api/input") => {
            if let Err(guard) = check_post_guards(request, server_port) {
                return guard_response(guard);
            }
            let body = match read_limited_body(request.as_reader(), MAX_COMMAND_BYTES) {
                Ok(body) => body,
                Err(guard) => return guard_response(guard),
            };
            if let Some(input) = parse_browser_input(body.as_bytes()) {
                let _ = game_tx.send(UiCommand::Input { input });
                json_response(r#"{"accepted":true}"#)
            } else {
                with_json_content_type(
                    Response::from_string(r#"{"accepted":false,"error":"invalid input"}"#)
                        .with_status_code(HTTP_BAD_REQUEST),
                )
            }
        }
        ("GET", _) => serve_static(root, &url),
        _ => not_found(),
    }
}

fn event_cursor(url: &str) -> EventSeq {
    url.split_once('?')
        .and_then(|(_, query)| {
            query.split('&').find_map(|part| {
                let (key, value) = part.split_once('=')?;
                (key == "after")
                    .then(|| value.parse::<u64>().ok())
                    .flatten()
            })
        })
        .map(EventSeq::new)
        .unwrap_or(EventSeq::new(0))
}

/// Answers `GET /api/files?path=…` with one directory of the editor sandbox.
///
/// The path is workspace-relative and empty means the sandbox root; a path
/// outside the sandbox is refused. The answer never carries an absolute path.
fn files_response(url: &str) -> Response<Cursor<Vec<u8>>> {
    let roots = SceneRoots::workspace_defaults();
    let requested = query_param(url, "path").unwrap_or_default();
    match crate::files::list_directory(&roots, &requested) {
        Ok(listing) => match serde_json::to_string(&listing) {
            Ok(body) => json_response(&body),
            Err(error) => error_response(HTTP_INTERNAL_ERROR, &error.to_string()),
        },
        Err(error) => error_response(HTTP_BAD_REQUEST, &error.to_string()),
    }
}

/// Answers `GET /api/asset?path=…` with the bytes of one sandboxed file.
///
/// A relative path is resolved beside the loaded scene file when that file
/// exists; otherwise it is resolved as a workspace-relative sandbox path.
fn asset_response(url: &str, snapshots: &Snapshots) -> Response<Cursor<Vec<u8>>> {
    let requested = query_param(url, "path").unwrap_or_default();
    let scene_path = scene_path_from_status(&snapshots.status);
    match resolve_asset_path(&requested, scene_path.as_deref()) {
        Some(path) => match fs::read(&path) {
            Ok(bytes) => Response::from_data(bytes),
            Err(_) => not_found(),
        },
        None => not_found(),
    }
}

fn scene_path_from_status(status: &str) -> Option<PathBuf> {
    let value: serde_json::Value = serde_json::from_str(status).ok()?;
    let raw = value.get("scene_path")?.as_str()?;
    if raw.is_empty() {
        None
    } else {
        Some(PathBuf::from(raw))
    }
}

fn resolve_asset_path(raw: &str, scene_path: Option<&Path>) -> Option<PathBuf> {
    if raw.is_empty() || raw.contains("..") {
        return None;
    }
    let roots = SceneRoots::workspace_defaults();
    if !Path::new(raw).is_absolute()
        && let Some(dir) = scene_path.and_then(Path::parent)
    {
        let beside = dir.join(raw);
        if beside.is_file()
            && let Ok(path) = ScenePath::resolve(&roots, &beside.display().to_string())
        {
            return Some(path.as_path().to_path_buf());
        }
    }
    ScenePath::resolve(&roots, raw)
        .ok()
        .map(|path| path.as_path().to_path_buf())
}

/// One query parameter of the request URL, percent-decoded.
fn query_param(url: &str, key: &str) -> Option<String> {
    url.split_once('?').and_then(|(_, query)| {
        query.split('&').find_map(|pair| {
            let (name, value) = pair.split_once('=')?;
            (name == key).then(|| editor_protocol::decode_component(value))
        })
    })
}

/// A JSON error body with the given status code.
fn error_response(status: u16, message: &str) -> Response<Cursor<Vec<u8>>> {
    let body = serde_json::json!({ "error": message }).to_string();
    with_json_content_type(Response::from_string(body).with_status_code(status))
}

fn serve_static(root: &Path, url_path: &str) -> Response<Cursor<Vec<u8>>> {
    // Strip query string (e.g. `Inter-Regular.woff2?v=4.0`).
    let path = url_path.split('?').next().unwrap_or(url_path);
    let rel = path.trim_start_matches('/');
    if rel.contains("..") {
        return not_found();
    }

    let mut full = root.join(rel);
    if rel.is_empty() || full.is_dir() {
        full = root.join("index.html");
    }

    match fs::read(&full) {
        Ok(bytes) => {
            let response = Response::from_data(bytes);
            match content_type(&full) {
                Some(header) => response.with_header(header),
                None => response,
            }
        }
        Err(_) => not_found(),
    }
}

/// Parse a posted command envelope `{"type": …, "data": …}` and forward it
/// to the game thread. The returned acknowledgement distinguishes malformed
/// input and a disconnected game channel from a successfully queued command.
fn post_command(body: &str, game_tx: &Sender<UiCommand>, request_id: RequestId) -> CommandAck {
    let cmd = match serde_json::from_str::<serde_json::Value>(body) {
        Ok(cmd) => cmd,
        Err(_) => {
            return CommandAck {
                request_id,
                accepted: false,
                error: Some("request body is not valid JSON".into()),
            };
        }
    };
    let Some(cmd_type) = cmd.get("type").and_then(|value| value.as_str()) else {
        return CommandAck {
            request_id,
            accepted: false,
            error: Some("command type must be a string".into()),
        };
    };
    let Some(command) = build_command(cmd_type, cmd.get("data")) else {
        return CommandAck {
            request_id,
            accepted: false,
            error: Some("invalid command data".into()),
        };
    };
    let command = UiCommand::WithRequestId {
        request_id,
        command: Box::new(command),
    };
    if game_tx.send(command).is_err() {
        return CommandAck {
            request_id,
            accepted: false,
            error: Some("engine command channel is disconnected".into()),
        };
    }
    CommandAck {
        request_id,
        accepted: true,
        error: None,
    }
}

/// Parse a raw `/api/command` request body into a validated `UiCommand`.
///
/// Pure protocol-parser entry point: it never touches the game channel and
/// never panics on arbitrary input. Returns `Some` for a well-formed
/// `{"type": …, "data": …}` envelope and `None` for malformed JSON, a
/// missing/non-string `type`, or schema-violating `set_component` data.
/// `post_command` keeps its finer-grained ack errors by performing the same
/// steps itself; this function exists for fuzzing and other callers that
/// only need the valid/garbage distinction.
#[must_use]
pub fn parse_command_payload(body: &str) -> Option<UiCommand> {
    let cmd = serde_json::from_str::<serde_json::Value>(body).ok()?;
    let cmd_type = cmd.get("type").and_then(|value| value.as_str())?;
    build_command(cmd_type, cmd.get("data"))
}

/// Route a posted command to its `UiCommand`: `set_component` and `select`
/// are the typed lanes (via [`SetComponentPayload`]/[`SelectPayload`]);
/// anything else is a Custom pass-through keyed by the typed
/// [`EditorCommand`] tag. Malformed typed shapes are dropped (`None`) like
/// any garbage on this endpoint.
///
/// `save_scene`/`load_scene` additionally fail fast on sandbox violations:
/// a `path` escaping `<workspace>/assets` or `<workspace>/editor` is
/// dropped here and never queued; the session re-validates on execution
/// (defense in depth). An absent or non-string `path` falls through to the
/// session default.
fn build_command(cmd_type: &str, data: Option<&serde_json::Value>) -> Option<UiCommand> {
    if cmd_type == EditorCommand::SetComponent.as_str() {
        return parse_set_component(data);
    }
    if cmd_type == EditorCommand::SetField.as_str() {
        return parse_set_field(data);
    }
    if cmd_type == EditorCommand::Select.as_str() {
        return parse_select(data);
    }
    if cmd_type == "save_scene" || cmd_type == "load_scene" {
        let raw = data
            .and_then(|value| value.get("path"))
            .and_then(|path| path.as_str());
        if let Some(raw) = raw
            && ScenePath::resolve(&SceneRoots::workspace_defaults(), raw).is_err()
        {
            return None;
        }
    }
    let json_data = data.map(|v| v.to_string()).unwrap_or_default();
    Some(UiCommand::Custom {
        cmd_type: EditorCommand::from(cmd_type),
        json_data,
    })
}

/// Build the typed generic upsert from `data` of a `set_component` post:
/// `{"id": u32, "generation"?: u32, "component": "Transform", "value": {…}}`.
/// Deserializes through [`SetComponentPayload`] (out-of-range integers are
/// rejected, never truncated) and converts via `TryFrom`.
/// `None` on any schema violation — the world emits no ack, and the
/// malformed post is dropped like any other garbage on this endpoint.
fn parse_set_component(data: Option<&serde_json::Value>) -> Option<UiCommand> {
    let data = data?;
    let payload: SetComponentPayload = serde_json::from_value(data.clone()).ok()?;
    UiCommand::try_from(payload).ok()
}

/// Build the typed field write from `data` of a `set_field` post:
/// `{"id": u32, "generation"?: u32, "component": "Transform",
/// "path": "translation", "value": [1, 2, 3]}`.
///
/// The path is forwarded as written: the engine owns the path grammar and
/// validates it against the live registry, so one rule decides what a path
/// means. `None` on any schema violation, like `set_component`.
fn parse_set_field(data: Option<&serde_json::Value>) -> Option<UiCommand> {
    let data = data?;
    let payload: SetFieldPayload = serde_json::from_value(data.clone()).ok()?;
    UiCommand::try_from(payload).ok()
}

/// Build the typed select from `data` of a `select` post:
/// `{"id": u32, "generation"?: u32}`; an absent/`null` id clears the
/// selection. `None` on any schema violation, like `set_component`.
fn parse_select(data: Option<&serde_json::Value>) -> Option<UiCommand> {
    let data = data
        .cloned()
        .filter(|value| !value.is_null())
        .unwrap_or_else(|| serde_json::json!({}));
    let payload: SelectPayload = serde_json::from_value(data).ok()?;
    UiCommand::try_from(payload).ok()
}

/// Lenient wire shape of a browser input snapshot: integer codes arrive as
/// `u64` and are narrowed with `TryFrom` (out-of-range codes are dropped,
/// never truncated); pointer pairs keep the first two entries so older
/// payloads with trailing fields still parse.
#[derive(Debug, Default, serde::Deserialize)]
struct BrowserInputWire {
    #[serde(default)]
    pressed_keys: Vec<u64>,
    #[serde(default)]
    pressed_mouse_buttons: Vec<u64>,
    #[serde(default)]
    pointer_position: Vec<f64>,
    #[serde(default)]
    pointer_delta: Vec<f64>,
    #[serde(default)]
    wheel_delta: f64,
}

impl BrowserInputWire {
    fn into_input(self) -> crate::ipc::BrowserInput {
        fn pair(values: &[f64]) -> [f32; 2] {
            [
                values.first().copied().unwrap_or(0.0) as f32,
                values.get(1).copied().unwrap_or(0.0) as f32,
            ]
        }
        crate::ipc::BrowserInput {
            pressed_keys: self
                .pressed_keys
                .into_iter()
                .filter_map(|code| u32::try_from(code).ok())
                .collect(),
            pressed_mouse_buttons: self
                .pressed_mouse_buttons
                .into_iter()
                .filter_map(|code| u8::try_from(code).ok())
                .collect(),
            pointer_position: pair(&self.pointer_position),
            pointer_delta: pair(&self.pointer_delta),
            wheel_delta: self.wheel_delta as f32,
        }
    }
}

fn parse_browser_input(bytes: &[u8]) -> Option<crate::ipc::BrowserInput> {
    let value: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    // WS clients may double-encode the snapshot as a JSON string.
    let value = if let Some(inner) = value.as_str() {
        serde_json::from_str::<serde_json::Value>(inner).ok()?
    } else {
        value
    };
    serde_json::from_value::<BrowserInputWire>(value)
        .ok()
        .map(BrowserInputWire::into_input)
}

fn json_response(body: &str) -> Response<Cursor<Vec<u8>>> {
    with_json_content_type(Response::from_data(body))
}

fn with_json_content_type(response: Response<Cursor<Vec<u8>>>) -> Response<Cursor<Vec<u8>>> {
    match Header::from_bytes("Content-Type", "application/json") {
        Ok(header) => response.with_header(header),
        Err(_) => response,
    }
}

fn not_found() -> Response<Cursor<Vec<u8>>> {
    Response::from_data("404 Not Found").with_status_code(404)
}

fn content_type(path: &Path) -> Option<Header> {
    let ct = match path.extension().and_then(|e| e.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("js") => "application/javascript; charset=utf-8",
        Some("json") => "application/json; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("gif") => "image/gif",
        Some("woff2") => "font/woff2",
        Some("woff") => "font/woff",
        Some("ttf") => "font/ttf",
        Some("wasm") => "application/wasm",
        _ => "application/octet-stream",
    };
    Header::from_bytes("Content-Type", ct).ok()
}

fn event_json_data(json_data: &str) -> serde_json::Value {
    serde_json::from_str(json_data)
        .unwrap_or_else(|_| serde_json::Value::String(json_data.to_owned()))
}

/// Convert one event to its canonical externally-tagged JSON value.
fn event_value(event: &GameEvent) -> serde_json::Value {
    match event {
        GameEvent::EntityCreated { entity_id } => {
            serde_json::json!({"EntityCreated": {"entity_id": entity_id}})
        }
        GameEvent::EntityDestroyed { entity_id } => {
            serde_json::json!({"EntityDestroyed": {"entity_id": entity_id}})
        }
        GameEvent::ComponentUpdated {
            entity_id,
            type_name,
            json_data,
        } => serde_json::json!({
            "ComponentUpdated": {
                "entity_id": entity_id,
                "type_name": type_name,
                "json_data": event_json_data(json_data),
            }
        }),
        GameEvent::CustomEvent {
            cmd_type,
            json_data,
        } => serde_json::json!({
            "CustomEvent": {
                "cmd_type": cmd_type,
                "json_data": event_json_data(json_data),
            }
        }),
        GameEvent::CommandCompleted {
            request_id,
            command,
            success,
            error,
        } => serde_json::json!({
            "CommandCompleted": {
                "request_id": request_id,
                "command": command,
                "success": success,
                "error": error,
            }
        }),
        GameEvent::EventGap { after, oldest } => serde_json::json!({
            "EventGap": {
                "after": after,
                "oldest": oldest,
            }
        }),
    }
}

/// Serialize events as valid JSON, escaping all string fields through
/// `serde_json` and preserving canonical object payloads when `json_data`
/// contains JSON. Malformed payload strings remain valid JSON strings rather
/// than corrupting the entire `/api/events` response.
#[cfg(test)]
fn format_events(events: &[GameEvent]) -> String {
    let values: Vec<serde_json::Value> = events.iter().map(event_value).collect();
    serde_json::to_string(&values).expect("event values are serializable")
}

/// Serialize replay records with a transport `sequence` sibling next to the
/// canonical event variant, keeping existing consumers' `ev.CustomEvent`
/// shape intact.
fn format_event_records(records: &[EventRecord]) -> String {
    let values: Vec<serde_json::Value> = records
        .iter()
        .map(|record| {
            let mut value = event_value(&record.event);
            if let Some(object) = value.as_object_mut() {
                object.insert("sequence".into(), serde_json::json!(record.sequence));
            }
            value
        })
        .collect();
    serde_json::to_string(&values).expect("event record values are serializable")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossbeam_channel::unbounded;
    use std::io::{Read, Write};

    // ── format_events ──────────────────────────────────────────────────────

    #[test]
    fn format_events_empty() {
        assert_eq!(format_events(&[]), "[]");
    }

    #[test]
    fn format_events_all_variants() {
        let events = vec![
            GameEvent::EntityCreated { entity_id: 1 },
            GameEvent::EntityDestroyed { entity_id: 2 },
            GameEvent::ComponentUpdated {
                entity_id: 3,
                type_name: "Transform".into(),
                json_data: r#"{"x":1}"#.into(),
            },
            GameEvent::CustomEvent {
                cmd_type: "status".into(),
                json_data: r#"{"v":7}"#.into(),
            },
            GameEvent::CommandCompleted {
                request_id: RequestId::new(4),
                command: "set_component".into(),
                success: true,
                error: None,
            },
        ];
        let out = serde_json::from_str::<serde_json::Value>(&format_events(&events))
            .expect("all event variants must serialize as valid JSON");
        assert_eq!(
            out,
            serde_json::json!([
                {"EntityCreated": {"entity_id": 1}},
                {"EntityDestroyed": {"entity_id": 2}},
                {"ComponentUpdated": {
                    "entity_id": 3,
                    "type_name": "Transform",
                    "json_data": {"x": 1}
                }},
                {"CustomEvent": {
                    "cmd_type": "status",
                    "json_data": {"v": 7}
                }},
                {"CommandCompleted": {
                    "request_id": 4,
                    "command": "set_component",
                    "success": true,
                    "error": null
                }}
            ])
        );
    }

    #[test]
    fn format_events_escapes_text_and_invalid_payloads() {
        let events = vec![
            GameEvent::ComponentUpdated {
                entity_id: 3,
                type_name: "Transform\"\n".into(),
                json_data: "not-json".into(),
            },
            GameEvent::CustomEvent {
                cmd_type: "error\\tag".into(),
                json_data: "also-not-json".into(),
            },
        ];
        let value = serde_json::from_str::<serde_json::Value>(&format_events(&events))
            .expect("escaped event output must remain valid JSON");
        assert_eq!(value[0]["ComponentUpdated"]["type_name"], "Transform\"\n");
        assert_eq!(value[0]["ComponentUpdated"]["json_data"], "not-json");
        assert_eq!(value[1]["CustomEvent"]["cmd_type"], "error\\tag");
        assert_eq!(value[1]["CustomEvent"]["json_data"], "also-not-json");
    }

    #[test]
    fn add_sequence_preserves_snapshot_fields() {
        let value = serde_json::from_str::<serde_json::Value>(&add_sequence(
            r#"{"version":9,"entities":[]}"#,
            EventSeq::new(17),
        ))
        .expect("sequenced snapshot must be valid JSON");
        assert_eq!(value["version"], 9);
        assert_eq!(value["sequence"], 17);
        assert_eq!(value["entities"], serde_json::json!([]));
        assert_eq!(add_sequence("not-json", EventSeq::new(4)), "not-json");
    }

    // ── parse_set_component ────────────────────────────────────────────────

    #[test]
    fn parse_set_component_valid() {
        let data = serde_json::json!({
            "id": 42u64,
            "generation": 3u64,
            "component": "Transform",
            "value": {"x": 1.0}
        });
        let cmd = parse_set_component(Some(&data)).expect("valid");
        match cmd {
            UiCommand::SetComponent {
                entity_id,
                generation,
                type_name,
                json_data,
            } => {
                assert_eq!(entity_id, 42);
                assert_eq!(generation, Some(3));
                assert_eq!(type_name, "Transform");
                assert_eq!(json_data, r#"{"x":1.0}"#);
            }
            _ => panic!("expected SetComponent"),
        }
    }

    #[test]
    fn parse_set_component_no_generation() {
        let data = serde_json::json!({
            "id": 7u64,
            "component": "Mesh",
            "value": {"path": "cube.glb"}
        });
        let cmd = parse_set_component(Some(&data)).expect("valid");
        match cmd {
            UiCommand::SetComponent {
                entity_id,
                generation,
                ..
            } => {
                assert_eq!(entity_id, 7);
                assert_eq!(generation, None);
            }
            _ => panic!("expected SetComponent"),
        }
    }

    #[test]
    fn parse_set_component_missing_id() {
        let data = serde_json::json!({"component": "Mesh", "value": {}});
        assert!(parse_set_component(Some(&data)).is_none());
    }

    // ── parse_set_field ───────────────────────────────────────────────────

    #[test]
    fn parse_set_field_valid() {
        let data = serde_json::json!({
            "id": 42u64,
            "generation": 3u64,
            "component": "Transform",
            "path": "translation",
            "value": [1.0, 2.0, 3.0]
        });
        let cmd = parse_set_field(Some(&data)).expect("valid");
        match cmd {
            UiCommand::SetField {
                entity_id,
                generation,
                type_name,
                path,
                value,
            } => {
                assert_eq!(entity_id, 42);
                assert_eq!(generation, Some(3));
                assert_eq!(type_name, "Transform");
                assert_eq!(path, "translation");
                assert_eq!(value, serde_json::json!([1.0, 2.0, 3.0]));
            }
            _ => panic!("expected SetField"),
        }
    }

    #[test]
    fn parse_set_field_rejects_empty_component_and_path() {
        let empty_path = serde_json::json!({
            "id": 1u64, "component": "Transform", "path": "", "value": 1
        });
        assert!(parse_set_field(Some(&empty_path)).is_none());
        let empty_component = serde_json::json!({
            "id": 1u64, "component": "", "path": "x", "value": 1
        });
        assert!(parse_set_field(Some(&empty_component)).is_none());
        // A missing path is not a field write either.
        let no_path = serde_json::json!({"id": 1u64, "component": "T", "value": 1});
        assert!(parse_set_field(Some(&no_path)).is_none());
    }

    #[test]
    fn set_field_post_reaches_the_typed_lane() {
        let cmd = parse_command_payload(
            r#"{"type":"set_field","data":{"id":1,"generation":0,"component":"Transform","path":"translation","value":[0,0,0]}}"#,
        )
        .expect("set_field post parses");
        assert!(matches!(cmd, UiCommand::SetField { .. }));
    }

    #[test]
    fn parse_set_component_missing_component() {
        let data = serde_json::json!({"id": 1u64, "value": {}});
        assert!(parse_set_component(Some(&data)).is_none());
    }

    #[test]
    fn parse_set_component_null_data() {
        assert!(parse_set_component(None).is_none());
    }

    #[test]
    fn parse_set_component_rejects_u32_overflow_without_truncation() {
        // `4_294_967_296` truncated with `as u32` would silently become `0`;
        // the typed payload rejects it instead.
        let data = serde_json::json!({
            "id": 4_294_967_296u64,
            "component": "T",
            "value": {}
        });
        assert!(parse_set_component(Some(&data)).is_none());
        let data = serde_json::json!({
            "id": 1u64,
            "generation": 4_294_967_296u64,
            "component": "T",
            "value": {}
        });
        assert!(parse_set_component(Some(&data)).is_none());
    }

    #[test]
    fn parse_browser_input_drops_out_of_range_codes_without_truncation() {
        // `4_294_967_296` truncated with `as u32` would silently become `0`
        // (a held Left mouse button); the typed wire drops it instead, while
        // valid codes and pointer pairs survive.
        let input = parse_browser_input(
            br#"{"pressed_keys":[17,4294967296],"pressed_mouse_buttons":[1,256],
                "pointer_position":[3.5,4.5],"pointer_delta":[0.5,-0.5],"wheel_delta":1.25}"#,
        )
        .expect("valid shape parses");
        assert_eq!(input.pressed_keys, vec![17]);
        assert_eq!(input.pressed_mouse_buttons, vec![1]);
        assert_eq!(input.pointer_position, [3.5, 4.5]);
        assert_eq!(input.pointer_delta, [0.5, -0.5]);
        assert_eq!(input.wheel_delta, 1.25);
        // Missing fields default; double-encoded WS strings still parse.
        let minimal = parse_browser_input(br#"{}"#).expect("empty object parses");
        assert_eq!(minimal, crate::ipc::BrowserInput::default());
        let encoded = parse_browser_input(br#""{\"pressed_keys\":[87]}""#)
            .expect("string-wrapped snapshot parses");
        assert_eq!(encoded.pressed_keys, vec![87]);
    }

    // ── build_command ──────────────────────────────────────────────────────

    #[test]
    fn build_command_set_component_lane() {
        let data = serde_json::json!({"id": 1u64, "component": "X", "value": {}});
        let cmd = build_command("set_component", Some(&data));
        assert!(matches!(cmd, Some(UiCommand::SetComponent { .. })));
    }

    #[test]
    fn build_command_select_lane() {
        let data = serde_json::json!({"id": 7u32, "generation": 2u32});
        match build_command("select", Some(&data)) {
            Some(UiCommand::Select {
                entity_id,
                generation,
            }) => {
                assert_eq!(entity_id, Some(7));
                assert_eq!(generation, Some(2));
            }
            other => panic!("expected typed select, got {other:?}"),
        }
        // Empty payload clears the selection; a generation alone is invalid.
        assert!(matches!(
            build_command("select", None),
            Some(UiCommand::Select {
                entity_id: None,
                generation: None
            })
        ));
        assert!(build_command("select", Some(&serde_json::json!({}))).is_some());
        assert!(build_command("select", Some(&serde_json::json!({"generation": 3}))).is_none());
        assert!(build_command("select", Some(&serde_json::json!({"id": "seven"}))).is_none());
    }

    #[test]
    fn client_frame_routes_commands_and_input() {
        let command = parse_client_frame(br#"{"type":"select","data":{"id":3,"generation":1}}"#);
        assert!(matches!(
            command,
            Some(UiCommand::Select {
                entity_id: Some(3),
                generation: Some(1)
            })
        ));
        let input = parse_client_frame(br#"{"pressed_keys":[87]}"#);
        assert!(matches!(
            input,
            Some(UiCommand::Input { input }) if input.pressed_keys == vec![87]
        ));
        assert!(parse_client_frame(b"not json").is_none());
    }

    #[test]
    fn build_command_custom_passthrough() {
        let data = serde_json::json!({"foo": "bar"});
        let cmd = build_command("create_entity", Some(&data)).expect("custom");
        match cmd {
            UiCommand::Custom {
                cmd_type,
                json_data,
            } => {
                assert_eq!(cmd_type, "create_entity");
                assert_eq!(json_data, r#"{"foo":"bar"}"#);
            }
            _ => panic!("expected Custom"),
        }
    }

    #[test]
    fn build_command_custom_no_data() {
        let cmd = build_command("ping", None).expect("custom");
        match cmd {
            UiCommand::Custom {
                cmd_type,
                json_data,
            } => {
                assert_eq!(cmd_type, "ping");
                assert_eq!(json_data, "");
            }
            _ => panic!("expected Custom"),
        }
    }

    // ── parse_command_payload ──────────────────────────────────────────────

    #[test]
    fn parse_command_payload_accepts_valid_and_rejects_garbage() {
        let valid = parse_command_payload(
            r#"{"type":"set_component","data":{"id":5,"component":"T","value":{}}}"#,
        );
        assert!(matches!(
            valid,
            Some(UiCommand::SetComponent { entity_id: 5, .. })
        ));

        let custom = parse_command_payload(r#"{"type":"ping"}"#);
        assert!(matches!(custom, Some(UiCommand::Custom { .. })));

        assert!(parse_command_payload("this is not json").is_none());
        assert!(parse_command_payload(r#"{"foo":1}"#).is_none());
        assert!(parse_command_payload(r#"{"type":7}"#).is_none());
        assert!(parse_command_payload(r#"{"type":"set_component","data":{"id":1}}"#).is_none());
        assert!(matches!(
            parse_command_payload(r#"{"type":"select","data":{"id":1}}"#),
            Some(UiCommand::Select {
                entity_id: Some(1),
                generation: None
            })
        ));
        assert!(matches!(
            parse_command_payload(r#"{"type":"select"}"#),
            Some(UiCommand::Select {
                entity_id: None,
                generation: None
            })
        ));
    }

    // ── post_command ───────────────────────────────────────────────────────

    #[test]
    fn post_command_valid_forwards_to_game_with_ack() {
        let (tx, rx) = unbounded::<UiCommand>();
        let ack = post_command(
            r#"{"type":"set_component","data":{"id":5,"component":"T","value":{}}}"#,
            &tx,
            RequestId::new(42),
        );
        assert_eq!(
            ack,
            CommandAck {
                request_id: RequestId::new(42),
                accepted: true,
                error: None,
            }
        );
        let cmd = rx.try_recv().expect("command forwarded");
        match cmd {
            UiCommand::WithRequestId {
                request_id,
                command,
            } => {
                assert_eq!(request_id, 42);
                assert!(matches!(
                    *command,
                    UiCommand::SetComponent { entity_id: 5, .. }
                ));
            }
            _ => panic!("expected request-id wrapper"),
        }
    }

    #[test]
    fn post_command_garbage_returns_rejections_without_panicking() {
        let (tx, rx) = unbounded::<UiCommand>();
        // not JSON at all
        let invalid_json = post_command("this is not json", &tx, RequestId::new(1));
        assert!(!invalid_json.accepted);
        assert_eq!(invalid_json.request_id, 1);
        // JSON but no "type"
        let missing_type = post_command(r#"{"foo":1}"#, &tx, RequestId::new(2));
        assert!(!missing_type.accepted);
        // JSON with unknown type (still a Custom, not dropped)
        let accepted = post_command(r#"{"type":"unknown","data":{}}"#, &tx, RequestId::new(3));
        assert!(accepted.accepted);
        // exactly one command should have been sent (the Custom unknown)
        let cmd = rx.try_recv().expect("one command");
        match cmd {
            UiCommand::WithRequestId {
                request_id,
                command,
            } => {
                assert_eq!(request_id, 3);
                assert!(
                    matches!(*command, UiCommand::Custom { cmd_type, .. } if cmd_type == "unknown")
                );
            }
            _ => panic!("expected request-id wrapper"),
        }
        assert!(rx.try_recv().is_err(), "no more commands");
    }

    #[test]
    fn command_request_ids_are_monotonic_and_accept_client_ids() {
        let mut next = RequestId::new(1);
        assert_eq!(command_request_id(r#"{"type":"ping"}"#, &mut next), 1);
        assert_eq!(
            command_request_id(r#"{"type":"ping","request_id":41}"#, &mut next),
            41
        );
        assert_eq!(next, 42);
        assert_eq!(command_request_id(r#"{"type":"ping"}"#, &mut next), 42);
        assert_eq!(
            command_request_id(r#"{"type":"ping","request_id":0}"#, &mut next),
            43
        );
    }

    #[test]
    fn command_ack_json_is_explicit_and_valid() {
        let accepted = serde_json::from_str::<serde_json::Value>(&command_ack_json(&CommandAck {
            request_id: RequestId::new(7),
            accepted: true,
            error: None,
        }))
        .expect("accepted ack is valid JSON");
        assert_eq!(accepted["accepted"], true);
        assert_eq!(accepted["request_id"], 7);
        assert!(accepted.get("error").is_none());

        let rejected = serde_json::from_str::<serde_json::Value>(&command_ack_json(&CommandAck {
            request_id: RequestId::new(8),
            accepted: false,
            error: Some("bad request".into()),
        }))
        .expect("rejected ack is valid JSON");
        assert_eq!(rejected["accepted"], false);
        assert_eq!(rejected["error"], "bad request");
    }

    // ── content_type ───────────────────────────────────────────────────────

    #[test]
    fn content_type_variants() {
        let ct = |ext: &str| {
            let p = PathBuf::from(format!("x.{ext}"));
            content_type(&p)
                .expect("ASCII content-type literals parse")
                .value
                .to_string()
        };
        assert!(ct("html").starts_with("text/html"));
        assert!(ct("css").starts_with("text/css"));
        assert!(ct("js").starts_with("application/javascript"));
        assert!(ct("json").starts_with("application/json"));
        assert!(ct("svg").starts_with("image/svg+xml"));
        assert!(ct("png").starts_with("image/png"));
        assert!(ct("woff2").starts_with("font/woff2"));
        assert_eq!(ct("wasm"), "application/wasm");
        assert_eq!(ct("unknown"), "application/octet-stream");
    }

    // ── serve_static ───────────────────────────────────────────────────────

    #[test]
    fn serve_static_reads_file() {
        let dir = std::env::temp_dir().join("editor_backend_test_static");
        let _ = fs::create_dir_all(&dir);
        let file = dir.join("hello.txt");
        fs::write(&file, b"hello world").unwrap();
        let resp = serve_static(&dir, "/hello.txt");
        assert_eq!(resp.status_code(), 200);
        let body = read_response(resp);
        assert_eq!(body, "hello world");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn serve_static_traversal_blocked() {
        let dir = std::env::temp_dir().join("editor_backend_test_static2");
        let _ = fs::create_dir_all(&dir);
        let resp = serve_static(&dir, "/../etc/passwd");
        assert_eq!(resp.status_code(), 404);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn serve_static_missing_file_404() {
        let dir = std::env::temp_dir().join("editor_backend_test_static3");
        let _ = fs::create_dir_all(&dir);
        let resp = serve_static(&dir, "/does-not-exist.txt");
        assert_eq!(resp.status_code(), 404);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn event_cursor_reads_optional_after_query() {
        assert_eq!(event_cursor("/api/events"), EventSeq::new(0));
        assert_eq!(event_cursor("/api/events?after=41"), EventSeq::new(41));
        assert_eq!(event_cursor("/api/events?foo=1&after=9"), EventSeq::new(9));
        assert_eq!(event_cursor("/api/events?after=bad"), EventSeq::new(0));
    }

    #[test]
    fn event_log_replays_after_cursor_without_consuming_history() {
        let mut log = EventLog::default();
        log.push(GameEvent::EntityCreated { entity_id: 1 });
        log.push(GameEvent::CommandCompleted {
            request_id: RequestId::new(7),
            command: "create_entity".into(),
            success: true,
            error: None,
        });

        let first = log.after(EventSeq::new(0));
        assert_eq!(first.len(), 2);
        assert_eq!(first[0].sequence, EventSeq::new(1));
        assert_eq!(first[1].sequence, EventSeq::new(2));
        assert!(matches!(
            log.after(EventSeq::new(1)).as_slice(),
            [record] if record.sequence.get() == 2
                && matches!(
                    record.event,
                    GameEvent::CommandCompleted { request_id, .. } if request_id.get() == 7
                )
        ));
        assert!(log.after(EventSeq::new(2)).is_empty());
        assert_eq!(log.records.len(), 2, "replay must not drain history");
    }

    #[test]
    fn event_log_reports_gap_after_bounded_history_rollover() {
        let mut log = EventLog::default();
        for entity_id in 0..(EVENT_HISTORY_CAPACITY as u32 + 2) {
            log.push(GameEvent::EntityCreated { entity_id });
        }

        let replay = log.after(EventSeq::new(0));
        assert_eq!(replay.len(), EVENT_HISTORY_CAPACITY + 1);
        assert!(matches!(
            replay[0],
            EventRecord {
                event: GameEvent::EventGap { .. },
                ..
            } if replay[0].sequence.get() == 2
                && matches!(
                    replay[0].event,
                    GameEvent::EventGap { after, oldest }
                        if after.get() == 0 && oldest.get() == 3
                )
        ));
        assert_eq!(replay[1].sequence, EventSeq::new(3));
    }

    #[test]
    fn event_records_keep_legacy_event_shape_and_add_cursor_metadata() {
        let records = vec![EventRecord {
            sequence: EventSeq::new(9),
            event: GameEvent::EntityCreated { entity_id: 4 },
        }];
        let value = serde_json::from_str::<serde_json::Value>(&format_event_records(&records))
            .expect("event records must be valid JSON");
        assert_eq!(value[0]["sequence"], 9);
        assert_eq!(value[0]["EntityCreated"]["entity_id"], 4);
    }

    // ── sniff_route ────────────────────────────────────────────────────────

    #[test]
    fn sniff_route_splits_events_stream_from_plain_http() {
        let stream = b"GET /api/events?after=41 HTTP/1.1\r\nHost: x\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n\r\n";
        assert_eq!(
            sniff_route(stream),
            Some(ConnectionRoute::EventsStream {
                cursor: EventSeq::new(41)
            })
        );
        // Same path without the upgrade header → plain HTTP (the polling
        // fallback serves it).
        let http =
            b"GET /api/events?after=41 HTTP/1.1\r\nHost: x\r\nConnection: keep-alive\r\n\r\n";
        assert_eq!(sniff_route(http), Some(ConnectionRoute::Http));
        // Other paths never upgrade, even with the header present.
        let other = b"GET /api/scene HTTP/1.1\r\nHost: x\r\nUpgrade: websocket\r\n\r\n";
        assert_eq!(sniff_route(other), Some(ConnectionRoute::Http));
        // A lookalike path prefix must not upgrade either.
        let prefix = b"GET /api/events2 HTTP/1.1\r\nHost: x\r\nUpgrade: websocket\r\n\r\n";
        assert_eq!(sniff_route(prefix), Some(ConnectionRoute::Http));
        // Header names and values are case-insensitive; no cursor → zero.
        let mixed = b"GET /api/events HTTP/1.1\r\nHost: x\r\nuPgRaDe: WeBsOcKeT\r\n\r\n";
        assert_eq!(
            sniff_route(mixed),
            Some(ConnectionRoute::EventsStream {
                cursor: EventSeq::new(0)
            })
        );
        // Incomplete head → None (the caller peeks for more bytes).
        assert_eq!(
            sniff_route(b"GET /api/events?after=1 HTTP/1.1\r\nHost: x\r\n"),
            None
        );
        // Complete garbage → None as well (bounded by the caller's timeout).
        assert_eq!(sniff_route(b"\r\n\r\n"), None);
    }

    /// Public accept loop plus the internal HTTP server, on an ephemeral port.
    struct RunningEditor {
        port: u16,
        stop: Arc<AtomicBool>,
        handles: Arc<Mutex<Vec<JoinHandle<()>>>>,
        http: Option<JoinHandle<()>>,
        accept: Option<JoinHandle<()>>,
        _ui_rx: Receiver<UiCommand>,
        _event_tx: Sender<GameEvent>,
    }

    impl RunningEditor {
        fn spawn() -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").expect("bind public listener");
            let port = listener.local_addr().expect("public addr").port();
            let internal = Server::http("127.0.0.1:0").expect("bind internal http");
            let internal_port = internal.server_addr().to_ip().expect("internal ip").port();

            let stop = Arc::new(AtomicBool::new(false));
            let (game_tx, ui_rx) = unbounded::<UiCommand>();
            let (event_tx, game_rx) = unbounded::<GameEvent>();
            let event_log = Arc::new(Mutex::new(EventLog::default()));
            let handles = Arc::new(Mutex::new(Vec::new()));

            let http_stop = Arc::clone(&stop);
            let http_tx = game_tx.clone();
            let http_log = Arc::clone(&event_log);
            let http = thread::Builder::new()
                .name("test-remote-editor".into())
                .spawn(move || serve(internal, http_stop, http_tx, game_rx, http_log, port))
                .expect("spawn http");

            let accept_stop = Arc::clone(&stop);
            let accept_log = Arc::clone(&event_log);
            let accept_handles = Arc::clone(&handles);
            let accept = thread::Builder::new()
                .name("test-remote-editor-accept".into())
                .spawn(move || {
                    accept_loop(
                        listener,
                        accept_stop,
                        game_tx,
                        accept_log,
                        accept_handles,
                        internal_port,
                        port,
                    )
                })
                .expect("spawn accept");

            Self {
                port,
                stop,
                handles,
                http: Some(http),
                accept: Some(accept),
                _ui_rx: ui_rx,
                _event_tx: event_tx,
            }
        }

        fn stop(&mut self) {
            self.stop.store(true, Ordering::Relaxed);
            if let Some(handle) = self.accept.take() {
                let _ = handle.join();
            }
            if let Some(handle) = self.http.take() {
                let _ = handle.join();
            }
            join_background_threads(&self.handles);
        }
    }

    impl Drop for RunningEditor {
        fn drop(&mut self) {
            self.stop();
        }
    }

    /// A peer that never sends bytes must not stall the accept loop. The
    /// sniff budget is several seconds; a later client has to be answered
    /// well inside that window.
    #[test]
    fn silent_connection_does_not_block_accept() {
        let editor = RunningEditor::spawn();
        let silent = TcpStream::connect(("127.0.0.1", editor.port)).expect("silent connect");
        // The accept loop polls every 50ms. Wait until that silent socket is
        // the one being sniffed before opening the client that must not wait.
        thread::sleep(Duration::from_millis(200));

        let started = Instant::now();
        let mut client = TcpStream::connect(("127.0.0.1", editor.port)).expect("http connect");
        client
            .set_read_timeout(Some(Duration::from_secs(2)))
            .expect("client read timeout");
        client
            .write_all(b"GET /api/status HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n")
            .expect("write status request");
        let response = read_http_message(&mut client);
        let elapsed = started.elapsed();

        assert!(
            response.contains("200") && response.contains("entity_count"),
            "silent peer blocked or broke the status request after {elapsed:?}: {response}"
        );
        assert!(
            elapsed < Duration::from_secs(2),
            "silent peer blocked accept for {elapsed:?}"
        );

        drop(silent);
        drop(client);
    }

    /// `shutdown(Write)` after a full request is a half-close: the response
    /// must still arrive, complete, and end with EOF.
    #[test]
    fn half_close_still_delivers_the_response() {
        let editor = RunningEditor::spawn();
        let mut client = TcpStream::connect(("127.0.0.1", editor.port)).expect("connect");
        client
            .set_read_timeout(Some(Duration::from_secs(2)))
            .expect("client read timeout");
        client
            .write_all(b"GET /api/status HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n")
            .expect("write status request");
        client
            .shutdown(std::net::Shutdown::Write)
            .expect("half-close client write");

        let (body, saw_eof) = read_until_eof(&mut client);
        let text = String::from_utf8_lossy(&body);
        assert!(
            saw_eof,
            "expected the response to end with EOF, got: {text}"
        );
        assert!(
            text.starts_with("HTTP/1.1 200"),
            "missing status line: {text}"
        );
        assert!(
            http_message_complete(&body) && text.contains("entity_count"),
            "truncated status body: {text}"
        );
    }

    /// Dispatch handles are pruned when the next connection is queued, so a
    /// burst of short requests must not leave one handle per connection.
    #[test]
    fn connection_handles_stay_bounded() {
        let editor = RunningEditor::spawn();
        const CONNECTIONS: usize = 32;
        for _ in 0..CONNECTIONS {
            let mut client = TcpStream::connect(("127.0.0.1", editor.port)).expect("connect");
            client
                .set_read_timeout(Some(Duration::from_secs(2)))
                .expect("client read timeout");
            client
                .write_all(
                    b"GET /api/status HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
                )
                .expect("write status request");
            let response = read_http_message(&mut client);
            assert!(
                response.contains("entity_count"),
                "short connection failed: {response}"
            );
        }
        let queued = editor
            .handles
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .len();
        assert!(
            queued <= 8,
            "handle list grew with connections: {queued} after {CONNECTIONS}"
        );
    }

    /// Read one HTTP/1.1 response, stopping at `Content-Length`, EOF, or the
    /// stream's read timeout.
    fn read_http_message(stream: &mut TcpStream) -> String {
        let mut buf = Vec::new();
        let mut tmp = [0_u8; 1024];
        loop {
            match stream.read(&mut tmp) {
                Ok(0) => break,
                Ok(n) => {
                    buf.extend_from_slice(&tmp[..n]);
                    if http_message_complete(&buf) {
                        break;
                    }
                }
                Err(e)
                    if e.kind() == std::io::ErrorKind::WouldBlock
                        || e.kind() == std::io::ErrorKind::TimedOut =>
                {
                    break;
                }
                Err(e) => panic!("read response: {e}"),
            }
        }
        String::from_utf8_lossy(&buf).into_owned()
    }

    /// Read until clean EOF. `false` means the read timed out or failed
    /// before the peer closed, which a half-close must not do.
    fn read_until_eof(stream: &mut TcpStream) -> (Vec<u8>, bool) {
        let mut buf = Vec::new();
        let mut tmp = [0_u8; 1024];
        loop {
            match stream.read(&mut tmp) {
                Ok(0) => return (buf, true),
                Ok(n) => buf.extend_from_slice(&tmp[..n]),
                Err(e)
                    if e.kind() == std::io::ErrorKind::WouldBlock
                        || e.kind() == std::io::ErrorKind::TimedOut =>
                {
                    return (buf, false);
                }
                Err(e) => panic!(
                    "read response: {e}; so far {}",
                    String::from_utf8_lossy(&buf)
                ),
            }
        }
    }

    fn http_message_complete(buf: &[u8]) -> bool {
        let Some(header_end) = buf.windows(4).position(|w| w == b"\r\n\r\n") else {
            return false;
        };
        let headers = String::from_utf8_lossy(&buf[..header_end]);
        let body_len = headers.lines().find_map(|line| {
            let (name, value) = line.split_once(':')?;
            if name.eq_ignore_ascii_case("content-length") {
                value.trim().parse::<usize>().ok()
            } else {
                None
            }
        });
        match body_len {
            Some(len) => buf.len() >= header_end + 4 + len,
            None => false,
        }
    }

    // ── tungstenite wire bytes ───────────────────────────────────────────
    // The transport changed, the wire format must not: assert tungstenite
    // emits byte-identical frames for the text/ping/close messages the
    // server sends.

    /// Write-only byte sink: tungstenite's `send` path never reads, so
    /// `Read` always reports no data.
    struct VecSink(Vec<u8>);

    impl std::io::Read for VecSink {
        fn read(&mut self, _buf: &mut [u8]) -> std::io::Result<usize> {
            Err(std::io::Error::new(
                std::io::ErrorKind::WouldBlock,
                "write-only sink",
            ))
        }
    }

    impl std::io::Write for VecSink {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.0.extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    fn tungstenite_bytes(message: Message) -> Vec<u8> {
        let mut ws = WebSocket::from_raw_socket(
            VecSink(Vec::new()),
            tungstenite::protocol::Role::Server,
            None,
        );
        ws.send(message).expect("send into sink");
        ws.into_inner().0
    }

    #[test]
    fn tungstenite_text_frame_encodes_short_and_extended_lengths() {
        assert_eq!(
            tungstenite_bytes(Message::text("hello")),
            vec![0x81, 5, b'h', b'e', b'l', b'l', b'o']
        );

        let medium = tungstenite_bytes(Message::text("x".repeat(126)));
        assert_eq!(&medium[..4], &[0x81, 126, 0, 126]);
        assert_eq!(medium.len(), 4 + 126);
    }

    #[test]
    fn tungstenite_control_frames_encode_ping_and_away_close() {
        assert_eq!(
            tungstenite_bytes(Message::Ping(Bytes::new())),
            vec![0x89, 0]
        );

        assert_eq!(
            tungstenite_bytes(Message::Close(Some(CloseFrame {
                code: CloseCode::Away,
                reason: Utf8Bytes::from_static(""),
            }))),
            vec![0x88, 2, 0x03, 0xe9]
        );
    }

    // ── drain_game_events ──────────────────────────────────────────────────

    #[test]
    fn drain_game_events_routes_status_and_scene() {
        let (tx, rx) = unbounded::<GameEvent>();
        // drain_game_events only READS from rx; we send via tx.
        tx.send(GameEvent::CustomEvent {
            cmd_type: "status".into(),
            json_data: r#"{"value":"STAT"}"#.into(),
        })
        .unwrap();
        tx.send(GameEvent::CustomEvent {
            cmd_type: "scene".into(),
            json_data: r#"{"value":"SCN"}"#.into(),
        })
        .unwrap();
        tx.send(GameEvent::EntityCreated { entity_id: 11 }).unwrap();

        let mut buffer = EventLog::default();
        let mut snaps = Snapshots::default();
        drain_game_events(&rx, &mut buffer, &mut snaps);

        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&snaps.status).expect("status JSON")["sequence"],
            1
        );
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&snaps.scene).expect("scene JSON")["sequence"],
            2
        );
        assert_eq!(snaps.sequence, EventSeq::new(2));
        assert_eq!(buffer.records.len(), 1);
        assert_eq!(buffer.records[0].sequence, EventSeq::new(1));
        assert!(matches!(
            buffer.records[0].event,
            GameEvent::EntityCreated { entity_id: 11 }
        ));
    }

    // ── assets_root ────────────────────────────────────────────────────────

    #[test]
    fn assets_root_cli_arg_wins() {
        // cannot easily inject args without affecting the real process; we
        // at least verify the env + default path resolve without panicking.
        let _ = assets_root();
    }

    /// The default frontend must stay self-contained: both static servers
    /// reject `..` segments, so any `../editor/…` reference in `editor-v2/`
    /// would 404 in the browser and in the native shell. The UI itself is
    /// Dioxus (`crates/editor-web`); `index.html` is only the wasm entry.
    #[test]
    fn editor_v2_frontend_is_self_contained() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../editor-v2");
        for entry in ["index.html", "viewport.js", "styles.css"] {
            let text = std::fs::read_to_string(root.join(entry))
                .unwrap_or_else(|e| panic!("read editor-v2/{entry}: {e}"));
            assert!(
                !text.contains("../editor/"),
                "editor-v2/{entry} still references ../editor/ (rejected by the static servers)"
            );
        }
        let index = std::fs::read_to_string(root.join("index.html")).expect("editor-v2 index");
        assert!(
            index.contains("pkg-web/ornis_editor_web.js"),
            "the entry must boot the Dioxus wasm frontend"
        );
        let web = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../crates/editor-web/src");
        let toolbar = std::fs::read_to_string(web.join("editor/toolbar.rs")).expect("toolbar");
        assert!(
            toolbar.contains("id: \"canvas\""),
            "live viewport canvas missing"
        );
        let tabs = std::fs::read_to_string(web.join("editor/tabs.rs")).expect("tabs");
        assert!(
            tabs.contains("id: \"scene-tabs\""),
            "scene tab strip missing"
        );
        // The viewport loads the wasm-pack package `cargo xtask editor` builds
        // into `editor-v2/pkg` (`--skip-wasm` reuses the same path).
        let viewport =
            std::fs::read_to_string(root.join("viewport.js")).expect("editor-v2 viewport");
        assert!(
            viewport.contains("pkg/ornis_wasm.js"),
            "viewport must import the wasm-pack package under editor-v2/pkg"
        );
    }

    /// The rotate grid coerces the requested step (divisor of 360°, half-turn
    /// at the coarse end), so the toolbar must show the effective step next
    /// to the field and read it back from the replica rather than re-deriving
    /// it in the UI (E4 review, Editor 2).
    #[test]
    fn editor_v2_shows_the_effective_rotate_step() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../editor-v2");
        let toolbar = std::fs::read_to_string(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../crates/editor-web/src/editor/toolbar.rs"),
        )
        .expect("toolbar");
        assert!(
            toolbar.contains("id: \"snap-rotate-effective\""),
            "the effective rotate step must have a slot next to the step field"
        );
        assert!(
            toolbar.contains("viewport::effective_rotate_step()"),
            "the toolbar must fill the slot from the replica's effective step"
        );
        let viewport =
            std::fs::read_to_string(root.join("viewport.js")).expect("editor-v2 viewport");
        assert!(
            viewport.contains("snap_effective_rotate_deg"),
            "viewport.js must expose the wasm effective-step export"
        );
    }

    /// Snap can be enabled before the wasm module finishes loading: the click
    /// only updates the replica mirror then, so the effective-step label reads
    /// back `null` and stays empty until the next field edit. Boot re-applies
    /// the mirror and must notify the toolbar afterwards, and the toolbar must
    /// subscribe (E4 review, Editor 3).
    #[test]
    fn editor_v2_repaints_the_effective_rotate_step_after_boot() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../editor-v2");
        let toolbar = std::fs::read_to_string(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../crates/editor-web/src/editor/toolbar.rs"),
        )
        .expect("toolbar");
        assert!(
            toolbar.contains("viewport::on_ready(")
                && toolbar.contains("effective.set(effective_rotate_label"),
            "the toolbar must repaint the effective step once the viewport is ready"
        );
        let viewport =
            std::fs::read_to_string(root.join("viewport.js")).expect("editor-v2 viewport");
        assert!(
            viewport.contains("onReady(callback)"),
            "window.OrnisViewport must expose the ready hook to the toolbar"
        );
        let ready = viewport
            .split("function onViewportReady(callback)")
            .nth(1)
            .expect("viewport.js must define the ready hook");
        assert!(
            ready.contains("if (booted)"),
            "subscribing after boot must run at once — there is no second boot"
        );
        let boot = viewport
            .split("async function boot()")
            .nth(1)
            .expect("viewport.js must boot the wasm module");
        let mirror = boot
            .find("set_snap(")
            .expect("boot must re-apply the snap mirror");
        let notify = boot
            .find("const callbacks = readyCallbacks;")
            .expect("boot must run the ready subscribers");
        assert!(
            mirror < notify,
            "the subscribers must run after the snap mirror is re-applied, \
             otherwise the effective step is read back before it is set"
        );
    }

    /// The `editor_v2_*` checks above read the sources; this one executes them.
    /// `tests/viewport_ready.mjs` imports the real `viewport.js` against a stub
    /// wasm package, so the onReady queue, the boot mirror re-apply, the
    /// subscriber error isolation and the `null` contract are covered by
    /// behaviour, not by substrings (E4 review, Editor 2). The effective-step
    /// label itself is Dioxus (`format_effective_label`) with Rust unit tests.
    ///
    /// Node is preinstalled on the CI runners and already used by the `e2e`
    /// stage; the harness needs no npm package. A box without Node skips, as
    /// `e2e` does — but under CI a missing Node fails, so the check cannot
    /// silently stop running there.
    #[test]
    fn editor_v2_viewport_ready_runs_in_node() {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let harness = manifest.join("tests/viewport_ready.mjs");
        assert!(harness.is_file(), "missing {}", harness.display());
        let version = std::process::Command::new("node").arg("--version").output();
        let Ok(version) = version else {
            assert!(
                std::env::var_os("CI").is_none(),
                "CI must have Node to execute viewport_ready.mjs"
            );
            eprintln!("skip: no node on PATH, viewport.js behaviour not executed");
            return;
        };
        assert!(version.status.success(), "node --version must succeed");
        let out = std::process::Command::new("node")
            .arg(&harness)
            .current_dir(manifest.join("../.."))
            .output()
            .expect("run the viewport readiness harness");
        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            out.status.success(),
            "viewport_ready.mjs failed:\n{stdout}\n{stderr}"
        );
        assert!(
            stdout.contains("OK: onReady queue"),
            "the harness must report that its assertions ran:\n{stdout}\n{stderr}"
        );
    }

    // ── POST guards: Origin / Host / Content-Type / body limit ────────────

    #[test]
    fn origin_decision_allows_editor_and_non_browser_clients() {
        assert_eq!(decide_origin(None, 3420), OriginDecision::Allow);
        assert_eq!(
            decide_origin(Some("http://127.0.0.1:3420"), 3420),
            OriginDecision::Allow
        );
        assert_eq!(
            decide_origin(Some("http://localhost:3420"), 3420),
            OriginDecision::Allow
        );
    }

    #[test]
    fn origin_decision_denies_foreign_pages() {
        assert_eq!(
            decide_origin(Some("http://evil.com"), 3420),
            OriginDecision::Deny
        );
        assert_eq!(
            decide_origin(Some("http://127.0.0.1:9999"), 3420),
            OriginDecision::Deny
        );
        assert_eq!(
            decide_origin(Some("https://localhost:3420"), 3420),
            OriginDecision::Deny
        );
        assert_eq!(decide_origin(Some("null"), 3420), OriginDecision::Deny);
    }

    #[test]
    fn host_decision_denies_rebinding() {
        assert_eq!(decide_host(None, 3420), OriginDecision::Allow);
        assert_eq!(
            decide_host(Some("127.0.0.1:3420"), 3420),
            OriginDecision::Allow
        );
        assert_eq!(
            decide_host(Some("localhost:3420"), 3420),
            OriginDecision::Allow
        );
        assert_eq!(decide_host(Some("evil.com"), 3420), OriginDecision::Deny);
        assert_eq!(
            decide_host(Some("127.0.0.1:9999"), 3420),
            OriginDecision::Deny
        );
    }

    #[test]
    fn content_type_requires_json() {
        assert!(check_content_type(Some("application/json")).is_ok());
        assert!(check_content_type(Some("application/json; charset=utf-8")).is_ok());
        assert!(check_content_type(Some("Application/JSON")).is_ok());
        assert_eq!(
            check_content_type(Some("text/plain")),
            Err(ApiGuardError::UnsupportedMediaType)
        );
        assert_eq!(
            check_content_type(Some("application/x-www-form-urlencoded")),
            Err(ApiGuardError::UnsupportedMediaType)
        );
        assert_eq!(
            check_content_type(None),
            Err(ApiGuardError::UnsupportedMediaType)
        );
    }

    #[test]
    fn guard_errors_map_to_fixed_status_codes() {
        assert_eq!(ApiGuardError::ForbiddenOrigin.status_code(), 403);
        assert_eq!(ApiGuardError::ForbiddenHost.status_code(), 403);
        assert_eq!(ApiGuardError::UnsupportedMediaType.status_code(), 415);
        assert_eq!(ApiGuardError::PayloadTooLarge.status_code(), 413);
    }

    #[test]
    fn limited_body_read_accepts_small_and_rejects_oversized() {
        let mut small = std::io::Cursor::new(b"{}".to_vec());
        assert_eq!(
            read_limited_body(&mut small, MAX_COMMAND_BYTES).expect("small body"),
            "{}"
        );
        let big = vec![b'a'; MAX_COMMAND_BYTES + 1];
        let mut cursor = std::io::Cursor::new(big);
        assert_eq!(
            read_limited_body(&mut cursor, MAX_COMMAND_BYTES),
            Err(ApiGuardError::PayloadTooLarge)
        );
    }

    // ── ScenePath sandbox ────────────────────────────────────────────────

    fn sandbox_roots(tag: &str) -> (SceneRoots, PathBuf) {
        let dir = std::env::temp_dir().join(format!("ornis-sandbox-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("assets")).expect("sandbox assets");
        fs::create_dir_all(dir.join("editor")).expect("sandbox editor");
        (SceneRoots::new(&dir), dir)
    }

    #[test]
    fn scene_path_accepts_assets_and_editor_paths() {
        let (roots, dir) = sandbox_roots("accept");
        for raw in [
            "editor/scene.ron",
            "assets/scene.ron",
            "assets/sub/nested.ron",
        ] {
            let resolved = ScenePath::resolve(&roots, raw).expect("legit path resolves");
            assert!(resolved.as_path().is_absolute(), "{raw}");
        }
        let absolute = dir.join("editor").join("scene.ron");
        let resolved =
            ScenePath::resolve(&roots, &absolute.to_string_lossy()).expect("absolute inside");
        assert_eq!(resolved.as_path(), absolute);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn scene_path_rejects_traversal_and_outside_absolute_paths() {
        let (roots, dir) = sandbox_roots("reject");
        for raw in [
            "../secret.ron",
            "../../etc/passwd",
            "editor/../../secret.ron",
            "assets/../editor/../../secret.ron",
            "/etc/passwd",
            "",
        ] {
            assert!(
                matches!(
                    ScenePath::resolve(&roots, raw),
                    Err(ScenePathError::OutsideSandbox { .. } | ScenePathError::Empty)
                ),
                "{raw} must be rejected"
            );
        }
        let outside = std::env::temp_dir().join("ornis-sandbox-outside.ron");
        assert!(matches!(
            ScenePath::resolve(&roots, &outside.to_string_lossy()),
            Err(ScenePathError::OutsideSandbox { .. })
        ));
        // A sibling that merely shares a name prefix is not inside.
        let evil = format!("{}-evil/x.ron", dir.join("editor").display());
        assert!(matches!(
            ScenePath::resolve(&roots, &evil),
            Err(ScenePathError::OutsideSandbox { .. })
        ));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn build_command_drops_escaping_scene_paths_fail_fast() {
        let traversal = serde_json::json!({"path": "../../secret.ron"});
        assert!(build_command("save_scene", Some(&traversal)).is_none());
        let absolute = serde_json::json!({"path": "/etc/passwd"});
        assert!(build_command("load_scene", Some(&absolute)).is_none());
        // Legit and default paths still pass through to the session check.
        let legit = serde_json::json!({"path": "editor/scene.ron"});
        assert!(build_command("save_scene", Some(&legit)).is_some());
        assert!(build_command("load_scene", None).is_some());
        // Unrelated commands are untouched by the sandbox.
        let other = serde_json::json!({"path": "../../secret.ron"});
        assert!(build_command("ping", Some(&other)).is_some());
    }

    #[test]
    fn asset_path_rejects_escape_and_reads_the_scene_status() {
        assert!(resolve_asset_path("", None).is_none());
        assert!(resolve_asset_path("../secret.hdr", None).is_none());
        assert!(resolve_asset_path("/etc/passwd", None).is_none());
        let status = r#"{"scene_path":"assets/scene.ron"}"#;
        assert_eq!(
            scene_path_from_status(status).as_deref(),
            Some(Path::new("assets/scene.ron"))
        );
        assert!(scene_path_from_status("{}").is_none());
        assert_eq!(
            query_param("/api/asset?path=studio.hdr", "path").as_deref(),
            Some("studio.hdr")
        );
    }

    // ── helpers ────────────────────────────────────────────────────────────

    fn read_response(resp: Response<Cursor<Vec<u8>>>) -> String {
        let mut body = String::new();
        let mut reader = resp.into_reader();
        let _ = reader.read_to_string(&mut body);
        body
    }
}
