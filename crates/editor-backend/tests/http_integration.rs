//! Integration test: boot the real `RemoteEditor` HTTP server and exercise
//! its endpoints over a live TCP socket. Covers the server thread, request
//! routing, and the tiny_http bindings that unit tests mock around.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use crossbeam_channel::unbounded;
use editor_backend::ipc::RequestId;
use editor_backend::{GameEvent, RemoteEditor, UiCommand};

/// Pick a free ephemeral port. We bind to port 0 (OS assigns one), read it
/// back, then drop the listener. There is a small race between releasing the
/// port and the server binding it, but for single-process tests this is
/// reliable enough.
fn free_port() -> u16 {
    use std::net::TcpListener;
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral");
    let port = listener.local_addr().expect("local_addr").port();
    drop(listener);
    port
}

fn http_get(port: u16, path: &str) -> (u16, String) {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect");
    stream
        .write_all(
            format!("GET {path} HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n").as_bytes(),
        )
        .expect("write");
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .expect("timeout");

    let mut raw = Vec::new();
    let _ = stream.read_to_end(&mut raw);
    let text = String::from_utf8_lossy(&raw).to_string();

    // Parse status code and body (after the blank line).
    let status = text
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(0);
    let body = match text.find("\r\n\r\n") {
        Some(idx) => text[idx + 4..].to_string(),
        None => String::new(),
    };
    (status, body)
}

fn http_post(port: u16, path: &str, body: &str) -> (u16, String) {
    http_post_with_headers(
        port,
        path,
        &[
            ("Host", &format!("127.0.0.1:{port}")),
            ("Content-Type", "application/json"),
        ],
        body.as_bytes(),
    )
}

/// Raw POST with explicit headers (no defaults): the loopback server
/// derives its `Host` expectation from the bound port, so callers pass it
/// explicitly (`Host: 127.0.0.1:{port}` for legit clients, anything else to
/// probe the DNS-rebinding gate). Absent `Origin` models non-browser
/// clients (curl, raw sockets).
fn http_post_with_headers(
    port: u16,
    path: &str,
    headers: &[(&str, &str)],
    body: &[u8],
) -> (u16, String) {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect");
    let mut req = format!("POST {path} HTTP/1.1\r\n");
    for (name, value) in headers {
        req.push_str(&format!("{name}: {value}\r\n"));
    }
    req.push_str(&format!(
        "Content-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    ));
    stream.write_all(req.as_bytes()).expect("write headers");
    stream.write_all(body).expect("write body");
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .expect("timeout");
    let mut raw = Vec::new();
    let _ = stream.read_to_end(&mut raw);
    let text = String::from_utf8_lossy(&raw).to_string();
    let status = text
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(0);
    let body = match text.find("\r\n\r\n") {
        Some(idx) => text[idx + 4..].to_string(),
        None => String::new(),
    };
    (status, body)
}

#[test]
fn remote_editor_http_endpoints() {
    let port = free_port();
    let (cmd_tx, _cmd_rx) = unbounded::<UiCommand>();
    let (_ev_tx, ev_rx) = unbounded::<GameEvent>();

    let mut editor = RemoteEditor::start(port, cmd_tx, ev_rx);

    // Give the server thread a moment to bind and start accepting.
    std::thread::sleep(Duration::from_millis(300));

    // /api/status returns the empty-status placeholder.
    let (status, body) = http_get(port, "/api/status");
    assert_eq!(status, 200);
    assert!(body.contains("Ornis Engine"), "status body: {body}");

    // /api/scene returns the empty-scene placeholder.
    let (status, body) = http_get(port, "/api/scene");
    assert_eq!(status, 200);
    assert!(body.contains("entities"), "scene body: {body}");

    // /api/events initially empty array.
    let (status, body) = http_get(port, "/api/events");
    assert_eq!(status, 200);
    assert_eq!(body, "[]");

    // POST /api/command returns an explicit queue acknowledgement while the
    // game side remains asynchronous.
    let (code, body) = http_post(
        port,
        "/api/command",
        r#"{"type":"set_component","request_id":99,"data":{"id":1,"component":"T","value":{}}}"#,
    );
    assert_eq!(code, 200);
    let ack: serde_json::Value = serde_json::from_str(&body).expect("ack JSON");
    assert_eq!(ack["accepted"], true);
    assert_eq!(ack["request_id"], 99);

    let (code, body) = http_post(port, "/api/command", "not-json");
    assert_eq!(code, 200);
    let ack: serde_json::Value = serde_json::from_str(&body).expect("rejection JSON");
    assert_eq!(ack["accepted"], false);
    assert_eq!(ack["request_id"], 100);
    assert_eq!(ack["error"], "request body is not valid JSON");

    // Typed selection posts follow the same ACK contract; the server
    // allocates the next id when the client supplies none.
    let (code, body) = http_post(
        port,
        "/api/command",
        r#"{"type":"select","data":{"id":1,"generation":0}}"#,
    );
    assert_eq!(code, 200);
    let ack: serde_json::Value = serde_json::from_str(&body).expect("select ack JSON");
    assert_eq!(ack["accepted"], true);
    assert_eq!(ack["request_id"], 101);

    // Unknown path → 404.
    let (status, _) = http_get(port, "/no-such-thing");
    assert_eq!(status, 404);

    editor.stop();
}

/// The Project panel's file seam: `GET /api/files` lists one directory of
/// the editor sandbox and refuses anything outside it.
#[test]
fn remote_editor_files_endpoint_lists_the_sandbox() {
    let port = free_port();
    let (cmd_tx, _cmd_rx) = unbounded::<UiCommand>();
    let (_ev_tx, ev_rx) = unbounded::<GameEvent>();
    let mut editor = RemoteEditor::start(port, cmd_tx, ev_rx);
    std::thread::sleep(Duration::from_millis(300));

    // The sandbox root lists the two roots the engine may read and write.
    let (status, body) = http_get(port, "/api/files");
    assert_eq!(status, 200);
    let listing: serde_json::Value = serde_json::from_str(&body).expect("listing JSON");
    assert_eq!(listing["path"], "");
    assert!(listing["parent"].is_null(), "root has no parent: {body}");
    let names: Vec<&str> = listing["entries"]
        .as_array()
        .expect("entries array")
        .iter()
        .map(|entry| entry["name"].as_str().expect("entry name"))
        .collect();
    assert!(names.contains(&"assets"), "assets root: {body}");
    assert!(names.contains(&"editor"), "editor root: {body}");

    // A directory inside the sandbox lists its own entries.
    let (status, body) = http_get(port, "/api/files?path=assets");
    assert_eq!(status, 200);
    let listing: serde_json::Value = serde_json::from_str(&body).expect("listing JSON");
    assert_eq!(listing["path"], "assets");
    assert!(listing["entries"].is_array(), "entries array: {body}");

    // A path outside the sandbox is refused, not silently listed.
    let (status, body) = http_get(port, "/api/files?path=..%2F..%2Fetc");
    assert_eq!(status, 400, "escaping path must be refused: {body}");
    assert!(
        body.contains("escapes the sandbox"),
        "error body names the sandbox: {body}"
    );

    editor.stop();
}

/// Sends a raw request head (no request line of our own) and reads the
/// answer: the malformed-request probes need bytes the HTTP parser will
/// refuse.
fn http_raw(port: u16, request: &str) -> (u16, String) {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect");
    stream.write_all(request.as_bytes()).expect("write");
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .expect("timeout");
    let mut raw = Vec::new();
    let _ = stream.read_to_end(&mut raw);
    let text = String::from_utf8_lossy(&raw).to_string();
    let status = text
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(0);
    (status, text)
}

/// A malformed request must not take the editor server down: the request
/// target is untrusted input, and a request the HTTP parser refuses (raw
/// multi-byte bytes in the URL, a garbage request line) used to end the
/// server thread — every HTTP endpoint died with it.
#[test]
fn remote_editor_files_endpoint_survives_a_malformed_path() {
    let port = free_port();
    let (cmd_tx, _cmd_rx) = unbounded::<UiCommand>();
    let (_ev_tx, ev_rx) = unbounded::<GameEvent>();
    let mut editor = RemoteEditor::start(port, cmd_tx, ev_rx);
    std::thread::sleep(Duration::from_millis(300));

    // The raw UTF-8 bytes of the euro sign right after the percent sign:
    // the parser refuses the request line, so the connection is closed
    // without an answer. The percent-decoder behind it must never see such
    // a path (a byte-wise scan cannot cut a character in half).
    let (status, _body) = http_get(port, "/api/files?path=%\u{20ac}");
    assert!(
        status == 0 || status == 400 || status == 500,
        "the malformed path is refused, not fatal: {status}"
    );

    // A request line the parser cannot read at all.
    let (status, _body) = http_raw(port, "NOT-A-REQUEST\r\n\r\n");
    assert!(
        status == 0 || status == 400,
        "the garbage request is refused, not fatal: {status}"
    );

    // The server is still there.
    let (status, body) = http_get(port, "/api/files");
    assert_eq!(status, 200, "the server survived: {body}");

    editor.stop();
}

#[test]
fn remote_editor_serves_the_published_component_schema() {
    let port = free_port();
    let (cmd_tx, _cmd_rx) = unbounded::<UiCommand>();
    let (ev_tx, ev_rx) = unbounded::<GameEvent>();
    let mut editor = RemoteEditor::start(port, cmd_tx, ev_rx);
    std::thread::sleep(Duration::from_millis(200));

    // Before the engine publishes one, the endpoint serves the placeholder.
    let (status, body) = http_get(port, "/api/schema");
    assert_eq!(status, 200);
    assert!(body.contains("\"components\":[]"), "schema body: {body}");

    ev_tx
        .send(GameEvent::CustomEvent {
            cmd_type: "schema".into(),
            json_data: r#"{"version":42,"components":[{"name":"Transform","type_name":"TransformDesc","fields":[{"name":"translation","path":"translation","type_name":"Vec3","writable":true}],"variants":[]}]}"#.into(),
        })
        .expect("send schema event");
    std::thread::sleep(Duration::from_millis(200));

    let (status, body) = http_get(port, "/api/schema");
    assert_eq!(status, 200);
    let schema: serde_json::Value = serde_json::from_str(&body).expect("schema JSON");
    assert_eq!(schema["version"], 42);
    assert_eq!(schema["components"][0]["name"], "Transform");
    assert_eq!(
        schema["components"][0]["fields"][0]["path"], "translation",
        "schema body: {body}"
    );
    assert!(
        schema["sequence"].as_u64().is_some_and(|seq| seq > 0),
        "the cached schema carries transport metadata: {body}"
    );

    // The schema snapshot refreshes a cache — it is not a user-facing event.
    let (_, events) = http_get(port, "/api/events?after=0");
    assert_eq!(events, "[]");

    editor.stop();
}

#[test]
fn remote_editor_post_guards_reject_untrusted_requests() {
    let port = free_port();
    let (cmd_tx, _cmd_rx) = unbounded::<UiCommand>();
    let (_ev_tx, ev_rx) = unbounded::<GameEvent>();

    let mut editor = RemoteEditor::start(port, cmd_tx, ev_rx);
    std::thread::sleep(Duration::from_millis(300));

    let host = format!("127.0.0.1:{port}");
    let origin = format!("http://127.0.0.1:{port}");
    let body = br#"{"type":"ping"}"#;

    // Legit editor-page request (served origin) passes.
    let (code, _) = http_post_with_headers(
        port,
        "/api/command",
        &[
            ("Host", host.as_str()),
            ("Content-Type", "application/json"),
            ("Origin", origin.as_str()),
        ],
        body,
    );
    assert_eq!(code, 200);

    // Foreign Origin (CSRF from another page) → 403.
    let (code, _) = http_post_with_headers(
        port,
        "/api/command",
        &[
            ("Host", host.as_str()),
            ("Content-Type", "application/json"),
            ("Origin", "http://evil.com"),
        ],
        body,
    );
    assert_eq!(code, 403);

    // Foreign Host (DNS-rebinding) → 403.
    let (code, _) = http_post_with_headers(
        port,
        "/api/command",
        &[("Host", "evil.com"), ("Content-Type", "application/json")],
        body,
    );
    assert_eq!(code, 403);

    // Wrong or missing media type → 415.
    let (code, _) = http_post_with_headers(
        port,
        "/api/command",
        &[("Host", host.as_str()), ("Content-Type", "text/plain")],
        body,
    );
    assert_eq!(code, 415);
    let (code, _) = http_post_with_headers(port, "/api/command", &[("Host", host.as_str())], body);
    assert_eq!(code, 415);

    // Oversized body → 413 (the same guards cover /api/input).
    let big = vec![b'a'; (1 << 20) + 1];
    let (code, _) = http_post_with_headers(
        port,
        "/api/input",
        &[
            ("Host", host.as_str()),
            ("Content-Type", "application/json"),
        ],
        &big,
    );
    assert_eq!(code, 413);

    editor.stop();
}

#[test]
fn remote_editor_replays_events_after_cursor() {
    let port = free_port();
    let (cmd_tx, _cmd_rx) = unbounded::<UiCommand>();
    let (ev_tx, ev_rx) = unbounded::<GameEvent>();
    let mut editor = RemoteEditor::start(port, cmd_tx, ev_rx);
    std::thread::sleep(Duration::from_millis(200));

    ev_tx
        .send(GameEvent::CommandCompleted {
            request_id: RequestId::new(7),
            command: "create_entity".into(),
            success: true,
            error: None,
        })
        .expect("send event");
    std::thread::sleep(Duration::from_millis(200));

    let (status, body) = http_get(port, "/api/events?after=0");
    assert_eq!(status, 200);
    let events: serde_json::Value = serde_json::from_str(&body).expect("replay JSON");
    assert_eq!(events[0]["sequence"], 1);
    assert_eq!(events[0]["CommandCompleted"]["request_id"], 7);

    let (status, body) = http_get(port, "/api/events?after=1");
    assert_eq!(status, 200);
    assert_eq!(body, "[]");
    editor.stop();
}

fn read_websocket_text(stream: &mut TcpStream) -> String {
    let mut header = [0_u8; 2];
    stream
        .read_exact(&mut header)
        .expect("read WebSocket frame header");
    assert_eq!(header[0], 0x81, "server sends a final text frame");
    assert_eq!(header[1] & 0x80, 0, "server frames are not masked");
    let length = match header[1] & 0x7f {
        length @ 0..=125 => usize::from(length),
        126 => {
            let mut bytes = [0_u8; 2];
            stream
                .read_exact(&mut bytes)
                .expect("read medium frame length");
            usize::from(u16::from_be_bytes(bytes))
        }
        127 => {
            let mut bytes = [0_u8; 8];
            stream
                .read_exact(&mut bytes)
                .expect("read large frame length");
            u64::from_be_bytes(bytes) as usize
        }
        _ => unreachable!(),
    };
    let mut payload = vec![0_u8; length];
    stream
        .read_exact(&mut payload)
        .expect("read WebSocket payload");
    String::from_utf8(payload).expect("text frame is UTF-8")
}

#[test]
fn remote_editor_websocket_stream_replays_events() {
    let port = free_port();
    let (cmd_tx, _cmd_rx) = unbounded::<UiCommand>();
    let (ev_tx, ev_rx) = unbounded::<GameEvent>();
    let mut editor = RemoteEditor::start(port, cmd_tx, ev_rx);
    std::thread::sleep(Duration::from_millis(200));

    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect WebSocket");
    stream
        .write_all(
            b"GET /api/events?after=0 HTTP/1.1\r\nHost: x\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n\r\n",
        )
        .expect("write WebSocket handshake");
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .expect("WebSocket read timeout");

    let mut handshake = Vec::new();
    let mut byte = [0_u8; 1];
    while !handshake.ends_with(b"\r\n\r\n") {
        stream.read_exact(&mut byte).expect("read handshake");
        handshake.push(byte[0]);
    }
    let handshake = String::from_utf8(handshake).expect("handshake headers");
    assert!(
        handshake.starts_with("HTTP/1.1 101"),
        "handshake: {handshake}"
    );
    // Header names are case-insensitive (RFC 9110 §5.1); tungstenite
    // serializes them lowercase while the accept *value* (base64,
    // case-sensitive) must match the RFC 6455 test vector exactly.
    assert!(
        handshake
            .to_ascii_lowercase()
            .contains("sec-websocket-accept:"),
        "handshake: {handshake}"
    );
    assert!(
        handshake.contains("s3pPLMBiTxaQ9kYGzzhZRbK+xOo="),
        "handshake: {handshake}"
    );

    ev_tx
        .send(GameEvent::CommandCompleted {
            request_id: RequestId::new(17),
            command: "ping".into(),
            success: true,
            error: None,
        })
        .expect("send event");
    let events: serde_json::Value =
        serde_json::from_str(&read_websocket_text(&mut stream)).expect("WebSocket event JSON");
    assert_eq!(events[0]["sequence"], 1);
    assert_eq!(events[0]["CommandCompleted"]["request_id"], 17);

    editor.stop();
    let mut close_header = [0_u8; 2];
    stream
        .read_exact(&mut close_header)
        .expect("read server close frame");
    assert_eq!(close_header, [0x88, 2]);
    let mut close_code = [0_u8; 2];
    stream.read_exact(&mut close_code).expect("read close code");
    assert_eq!(u16::from_be_bytes(close_code), 1001);
}

/// Open a WebSocket `/api/events` connection over a raw TcpStream: write the
/// RFC 6455 upgrade request and assert the 101 handshake response.
fn websocket_connect(port: u16, path: &str) -> TcpStream {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect WebSocket");
    stream
        .write_all(
            format!(
                "GET {path} HTTP/1.1\r\nHost: x\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n\r\n"
            )
            .as_bytes(),
        )
        .expect("write WebSocket handshake");
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .expect("WebSocket read timeout");

    let mut handshake = Vec::new();
    let mut byte = [0_u8; 1];
    while !handshake.ends_with(b"\r\n\r\n") {
        stream.read_exact(&mut byte).expect("read handshake");
        handshake.push(byte[0]);
    }
    let handshake = String::from_utf8(handshake).expect("handshake headers");
    assert!(
        handshake.starts_with("HTTP/1.1 101"),
        "handshake: {handshake}"
    );
    stream
}

/// Read WebSocket text frames until at least `count` events have
/// accumulated: the server may deliver several records batched per frame.
fn collect_websocket_events(stream: &mut TcpStream, count: usize) -> Vec<serde_json::Value> {
    let mut events = Vec::new();
    while events.len() < count {
        let frame = read_websocket_text(stream);
        let batch: Vec<serde_json::Value> =
            serde_json::from_str(&frame).expect("WebSocket event JSON");
        events.extend(batch);
    }
    events
}

#[test]
fn remote_editor_websocket_reconnect_resumes_after_cursor() {
    let port = free_port();
    let (cmd_tx, _cmd_rx) = unbounded::<UiCommand>();
    let (ev_tx, ev_rx) = unbounded::<GameEvent>();
    let mut editor = RemoteEditor::start(port, cmd_tx, ev_rx);
    std::thread::sleep(Duration::from_millis(200));

    let send_completed = |request_id: u64| {
        ev_tx
            .send(GameEvent::CommandCompleted {
                request_id: RequestId::new(request_id),
                command: "ping".into(),
                success: true,
                error: None,
            })
            .expect("send event");
    };

    // First connection: consume two live events and remember the cursor.
    let mut stream = websocket_connect(port, "/api/events?after=0");
    send_completed(101);
    send_completed(102);
    let events = collect_websocket_events(&mut stream, 2);
    let last_sequence = events[1]["sequence"].as_u64().expect("sequence");
    assert_eq!(last_sequence, 2);

    // Client-side disconnect, then two more events land while no client is
    // connected. The drop is detected by the server on its next write.
    drop(stream);
    send_completed(103);
    send_completed(104);

    // Reconnect with the cursor at the last received event: the server must
    // replay exactly the missed ones — no duplicates, no losses, no gap.
    let mut stream = websocket_connect(port, &format!("/api/events?after={last_sequence}"));
    let replayed = collect_websocket_events(&mut stream, 2);
    let sequences: Vec<u64> = replayed
        .iter()
        .map(|event| event["sequence"].as_u64().expect("sequence"))
        .collect();
    assert_eq!(sequences, vec![3, 4], "replay must resume after the cursor");
    let request_ids: Vec<u64> = replayed
        .iter()
        .map(|event| {
            event["CommandCompleted"]["request_id"]
                .as_u64()
                .expect("request_id")
        })
        .collect();
    assert_eq!(request_ids, vec![103, 104]);
    assert!(
        replayed.iter().all(|event| event.get("EventGap").is_none()),
        "no history gap expected: {replayed:?}"
    );

    // Nothing else is replayed: the next read must time out.
    stream
        .set_read_timeout(Some(Duration::from_millis(400)))
        .expect("short read timeout");
    let mut header = [0_u8; 2];
    assert!(
        stream.read_exact(&mut header).is_err(),
        "no extra frames after the replay"
    );

    editor.stop();
}

#[test]
fn remote_editor_websocket_reconnect_reports_gap_after_history_rollover() {
    let port = free_port();
    let (cmd_tx, _cmd_rx) = unbounded::<UiCommand>();
    let (ev_tx, ev_rx) = unbounded::<GameEvent>();
    let mut editor = RemoteEditor::start(port, cmd_tx, ev_rx);
    std::thread::sleep(Duration::from_millis(200));

    // Overflow the bounded replay history (capacity 256) so a reconnect with
    // a prehistoric cursor can no longer be served losslessly.
    for entity_id in 0..260_u32 {
        ev_tx
            .send(GameEvent::EntityCreated { entity_id })
            .expect("send event");
    }
    std::thread::sleep(Duration::from_millis(400));

    // Kept records carry sequences 5..=260; the replay must start with an
    // EventGap marker instead of silently skipping sequences 1..=4.
    let mut stream = websocket_connect(port, "/api/events?after=0");
    let events = collect_websocket_events(&mut stream, 257);
    assert_eq!(
        events[0]["EventGap"],
        serde_json::json!({"after": 0, "oldest": 5}),
        "rollover must be signalled: {:?}",
        events[0]
    );
    assert_eq!(events[0]["sequence"], 4);
    assert_eq!(events[1]["sequence"], 5);
    assert_eq!(events[1]["EntityCreated"]["entity_id"], 4);

    editor.stop();
}

#[test]
fn remote_editor_bind_failure_is_safe() {
    // Starting two editors on the same port: the second must not panic,
    // it returns a stopped (handle=None) instance.
    let port = free_port();
    let (cmd_tx, _cmd_rx) = unbounded::<UiCommand>();
    let (_ev_tx, ev_rx) = unbounded::<GameEvent>();

    let mut first = RemoteEditor::start(port, cmd_tx.clone(), ev_rx.clone());
    std::thread::sleep(Duration::from_millis(100));
    let mut second = RemoteEditor::start(port, cmd_tx, ev_rx);

    // Both should be droppable without panic.
    second.stop();
    first.stop();
}

/// Write one masked client frame (RFC 6455 §5.3): FIN set, 4-byte mask,
/// payload XORed. Server replies are unmasked; client sends masked.
fn send_masked_client_frame(stream: &mut TcpStream, opcode: u8, payload: &[u8]) {
    assert!(payload.len() <= 125, "test payloads stay in the short form");
    let mask = [0x12_u8, 0x34, 0x56, 0x78];
    let mut frame = vec![0x80 | opcode, 0x80 | payload.len() as u8];
    frame.extend_from_slice(&mask);
    for (i, b) in payload.iter().enumerate() {
        frame.push(b ^ mask[i % 4]);
    }
    stream.write_all(&frame).expect("write masked client frame");
}

/// Read one unmasked server close frame, returning (code, reason).
fn read_server_close(stream: &mut TcpStream) -> (u16, Vec<u8>) {
    let mut header = [0_u8; 2];
    stream.read_exact(&mut header).expect("read close header");
    assert_eq!(header[0], 0x88, "server must echo a final close frame");
    assert_eq!(header[1] & 0x80, 0, "server frames are not masked");
    let len = usize::from(header[1] & 0x7f);
    assert!(len >= 2, "close echo carries at least a status code");
    let mut payload = vec![0_u8; len];
    stream.read_exact(&mut payload).expect("read close payload");
    (
        u16::from_be_bytes([payload[0], payload[1]]),
        payload[2..].to_vec(),
    )
}

#[test]
fn remote_editor_websocket_client_close_is_echoed_and_closes() {
    let port = free_port();
    let (cmd_tx, _cmd_rx) = unbounded::<UiCommand>();
    let (_ev_tx, ev_rx) = unbounded::<GameEvent>();
    let mut editor = RemoteEditor::start(port, cmd_tx, ev_rx);
    std::thread::sleep(Duration::from_millis(200));

    // Close with a code + reason: the server must echo both back, then
    // drop the connection (no further frames, read hits EOF).
    let mut stream = websocket_connect(port, "/api/events?after=0");
    let mut payload = 1000_u16.to_be_bytes().to_vec();
    payload.extend_from_slice(b"bye");
    send_masked_client_frame(&mut stream, 0x8, &payload);
    let (code, reason) = read_server_close(&mut stream);
    assert_eq!(code, 1000);
    assert_eq!(reason, b"bye");
    stream
        .set_read_timeout(Some(Duration::from_millis(400)))
        .expect("short read timeout");
    let mut byte = [0_u8; 1];
    assert!(
        stream.read_exact(&mut byte).is_err(),
        "connection must close after the close handshake"
    );

    // Empty client close (no status code): tungstenite echoes the empty
    // close back instead of synthesizing a code (RFC 6455 permits omitting
    // the status code; the old hand-rolled transport sent 1000 here).
    let mut stream = websocket_connect(port, "/api/events?after=0");
    send_masked_client_frame(&mut stream, 0x8, &[]);
    let mut header = [0_u8; 2];
    stream.read_exact(&mut header).expect("read close echo");
    assert_eq!(header, [0x88, 0], "empty close is echoed empty");

    editor.stop();
}

#[test]
fn remote_editor_websocket_forwards_input_frames_to_game() {
    let port = free_port();
    let (cmd_tx, cmd_rx) = unbounded::<UiCommand>();
    let (_ev_tx, ev_rx) = unbounded::<GameEvent>();
    let mut editor = RemoteEditor::start(port, cmd_tx, ev_rx);
    std::thread::sleep(Duration::from_millis(200));

    // A masked text frame carrying a `BrowserInput` snapshot (the wasm
    // viewport's live input lane) must reach the game thread as `Input`.
    let mut stream = websocket_connect(port, "/api/events?after=0");
    send_masked_client_frame(&mut stream, 0x1, br#"{"pressed_keys":[87]}"#);
    match cmd_rx
        .recv_timeout(Duration::from_secs(2))
        .expect("input forwarded to game")
    {
        UiCommand::Input { input } => assert_eq!(input.pressed_keys, vec![87]),
        _ => panic!("expected Input command"),
    }

    editor.stop();
}

#[test]
fn remote_editor_websocket_forwards_select_frames_to_game() {
    let port = free_port();
    let (cmd_tx, cmd_rx) = unbounded::<UiCommand>();
    let (_ev_tx, ev_rx) = unbounded::<GameEvent>();
    let mut editor = RemoteEditor::start(port, cmd_tx, ev_rx);
    std::thread::sleep(Duration::from_millis(200));

    // The replica sends its picking result as a command envelope on the
    // same bidirectional socket that carries input snapshots.
    let mut stream = websocket_connect(port, "/api/events?after=0");
    send_masked_client_frame(
        &mut stream,
        0x1,
        br#"{"type":"select","data":{"id":4,"generation":2}}"#,
    );
    match cmd_rx
        .recv_timeout(Duration::from_secs(2))
        .expect("select forwarded to game")
    {
        UiCommand::Select {
            entity_id,
            generation,
        } => {
            assert_eq!(entity_id, Some(4));
            assert_eq!(generation, Some(2));
        }
        _ => panic!("expected Select command"),
    }

    editor.stop();
}

/// Read one HTTP response head (up to the blank line) from `stream`.
fn read_response_head(stream: &mut TcpStream) -> String {
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .expect("read timeout");
    let mut head = Vec::new();
    let mut byte = [0_u8; 1];
    while !head.ends_with(b"\r\n\r\n") {
        stream.read_exact(&mut byte).expect("read response head");
        head.push(byte[0]);
    }
    String::from_utf8(head).expect("response headers")
}

/// A foreign `Origin` on the WebSocket handshake must be rejected (403):
/// otherwise any open page could read the event stream and inject input
/// frames past the `POST /api/*` guards. Absent `Origin` (non-browser
/// clients) and the editor origin stay accepted — see `websocket_connect`.
#[test]
fn remote_editor_websocket_rejects_foreign_origin() {
    let port = free_port();
    let (cmd_tx, _cmd_rx) = unbounded::<UiCommand>();
    let (_ev_tx, ev_rx) = unbounded::<GameEvent>();
    let mut editor = RemoteEditor::start(port, cmd_tx, ev_rx);
    std::thread::sleep(Duration::from_millis(200));

    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect WebSocket");
    stream
        .write_all(
            b"GET /api/events?after=0 HTTP/1.1\r\nHost: x\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\nOrigin: https://evil.example\r\n\r\n",
        )
        .expect("write WebSocket handshake");
    let head = read_response_head(&mut stream);
    assert!(
        head.starts_with("HTTP/1.1 403"),
        "foreign origin must be rejected: {head}"
    );

    // The editor's own origin on the same server stays accepted.
    let mut good = TcpStream::connect(("127.0.0.1", port)).expect("connect WebSocket");
    good.write_all(
        format!(
            "GET /api/events?after=0 HTTP/1.1\r\nHost: x\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\nOrigin: http://127.0.0.1:{port}\r\n\r\n"
        )
        .as_bytes(),
    )
    .expect("write WebSocket handshake");
    let head = read_response_head(&mut good);
    assert!(
        head.starts_with("HTTP/1.1 101"),
        "editor origin must be accepted: {head}"
    );

    editor.stop();
}
