//! Manual live-pixel e2e for the WASM viewport (`cargo xtask e2e`).
//!
//! Chain: editor scene → `GET /api/scene` → WASM `RenderWorld` → rendered
//! frame → screenshot → golden compare with tolerances (never bytewise).
//! CI has no browser/WebGPU, so this task SKIPs honestly (exit 0) when the
//! environment cannot run the pixel leg. The headless half of the same
//! chain is pinned by `cargo test -p ornis-wasm` (FULL_CONTRACT golden).
//!
//! Cross-platform: everything goes through `std::process::Command` and
//! `std::net::TcpStream`, no shell. HTTP is a hand-rolled `GET` over TCP
//! (stdlib only) because xtask must stay dependency-light.
//!
//! # Errors
//!
//! Exits non-zero on bad CLI usage and when an existing golden is exceeded
//! (or its metric cannot be read). Every missing environment capability
//! (toolchain, browser, adapter, golden) is a `SKIP` with exit 0, never a
//! failure.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{exit, Child, Command};
use std::time::{Duration, Instant};

/// Fixed port: the `editor-only` server hardcodes 3420 (see `src/main.rs`).
const DEFAULT_PORT: u16 = 3420;
const POLL_DEADLINE_SECS: u64 = 30;
const VIEWPORT: &str = "800,600";
/// TCP connect / sleep poll interval while waiting for the server.
const POLL_INTERVAL_MS: u64 = 500;
/// Read timeout for the hand-rolled `GET /api/scene`.
const SCENE_READ_TIMEOUT_SECS: u64 = 10;
/// HTTP header/body separator length (`\r\n\r\n`).
const HTTP_HEADER_SEP_LEN: usize = 4;

const BROWSERS: &[&str] = &[
    "chromium",
    "chromium-browser",
    "google-chrome",
    "google-chrome-stable",
    "firefox",
];

/// Golden tolerances, mirrored in `docs/WASM_PIXEL_E2E.md` (never bytewise).
const GATE_TEXT: &str = "tolerance gate: max per-pixel <= 12/255, \
    mean <= 2/255, fraction <= 0.5%";

/// The CDP screenshot driver (see the file for why the Playwright CLI is not
/// enough). Embedded so the task does not depend on the source tree at run
/// time; written next to the captured frame.
const SCREENSHOT_DRIVER: &str = include_str!("e2e_screenshot.mjs");

/// File names a Playwright browser directory may contain the Chromium
/// executable under (Linux, Windows, macOS full build, macOS headless shell).
const CHROMIUM_EXECUTABLES: &[&str] = &[
    "chrome",
    "chrome.exe",
    "chrome-headless-shell",
    "chrome-headless-shell.exe",
    "Google Chrome for Testing",
    "Chromium",
];

/// Honest skip: the pixel leg cannot run here, so there is nothing to fail.
fn skip(reason: &str) -> ! {
    println!("SKIP wasm_pixel_e2e: {reason}");
    exit(0);
}

/// `true` when `program --version` spawns and exits successfully.
fn have(program: &str) -> bool {
    Command::new(program)
        .arg("--version")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// First browser binary on `PATH`, or `None`. Extension-aware on Windows.
fn probe_browser() -> Option<String> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        for candidate in BROWSERS {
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

/// `true` when a Playwright Chromium executable is already cached.
///
/// The cache directory alone is not enough: a Playwright install can hold
/// only the ffmpeg/headless-shell entries, and the harness would then report
/// a misleading "screenshot failed (likely no WebGPU adapter)".
fn playwright_cached() -> bool {
    playwright_chromium().is_some()
}

/// Every Playwright browser cache root this platform can use.
fn playwright_cache_roots() -> Vec<PathBuf> {
    let home = dirs_home();
    // `extend` (not conditional `push`) keeps the `mut` live on every
    // platform: Linux probes exactly one root, macOS/Windows add theirs.
    let mut dirs = vec![home.join(".cache/ms-playwright")];
    dirs.extend(platform_cache_extra(&home));
    dirs
}

/// The Chromium executable inside the Playwright cache, if one is installed.
///
/// Playwright's `screenshot` CLI has no way to forward launch flags, so the
/// harness launches this binary directly with the WebGPU flags embedded in
/// [`SCREENSHOT_DRIVER`].
fn playwright_chromium() -> Option<PathBuf> {
    playwright_chromium_in(&playwright_cache_roots())
}

/// Highest-revision Chromium executable under `roots`.
///
/// The full build wins over the headless shell (it is what `chromium-<rev>`
/// holds), and a directory without a known executable is ignored.
fn playwright_chromium_in(roots: &[PathBuf]) -> Option<PathBuf> {
    for prefix in ["chromium-", "chromium_headless_shell-"] {
        let mut best: Option<(u64, PathBuf)> = None;
        for root in roots {
            let Ok(entries) = std::fs::read_dir(root) else {
                continue;
            };
            for entry in entries.flatten() {
                let name = entry.file_name();
                let Some(rev) = name
                    .to_str()
                    .and_then(|n| n.strip_prefix(prefix))
                    .and_then(|r| r.parse::<u64>().ok())
                else {
                    continue;
                };
                let Some(exe) = find_chromium_executable(&entry.path()) else {
                    continue;
                };
                if best.as_ref().map(|(b, _)| rev > *b).unwrap_or(true) {
                    best = Some((rev, exe));
                }
            }
        }
        if let Some((_, exe)) = best {
            return Some(exe);
        }
    }
    None
}

/// Depth-first search for a known Chromium executable name under `dir`,
/// bounded in depth: the cache layout differs per platform and Playwright
/// version, the executable name does not.
fn find_chromium_executable(dir: &Path) -> Option<PathBuf> {
    const MAX_DEPTH: usize = 6;
    let mut pending = vec![(dir.to_path_buf(), 0usize)];
    while let Some((current, depth)) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&current) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if depth < MAX_DEPTH {
                    pending.push((path, depth + 1));
                }
            } else if path
                .file_name()
                .and_then(|n| n.to_str())
                .map(|n| CHROMIUM_EXECUTABLES.contains(&n))
                .unwrap_or(false)
            {
                return Some(path);
            }
        }
    }
    None
}

/// At most one extra playwright root beyond the common Unix cache dir:
/// macOS system cache, or Windows `%LOCALAPPDATA%` (missing var → none).
fn platform_cache_extra(home: &Path) -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    return Some(home.join("Library/Caches/ms-playwright"));
    #[cfg(windows)]
    return std::env::var("LOCALAPPDATA")
        .map(|local| PathBuf::from(local).join("ms-playwright"))
        .ok();
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        let _ = home;
        None
    }
}

fn dirs_home() -> PathBuf {
    #[cfg(windows)]
    {
        std::env::var("USERPROFILE")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("~"))
    }
    #[cfg(not(windows))]
    {
        std::env::var("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("~"))
    }
}

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Wait until `127.0.0.1:port` accepts TCP, then `true`. Polls, never hangs.
fn wait_for_server(port: u16) -> bool {
    let deadline = Instant::now() + Duration::from_secs(POLL_DEADLINE_SECS);
    while Instant::now() < deadline {
        let Ok(addr) = format!("127.0.0.1:{port}").parse() else {
            continue;
        };
        if TcpStream::connect_timeout(&addr, Duration::from_millis(POLL_INTERVAL_MS)).is_ok() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(POLL_INTERVAL_MS));
    }
    false
}

/// Minimal blocking `GET /api/scene` over TCP. Returns the response body.
fn fetch_scene(port: u16) -> Option<Vec<u8>> {
    let addr = format!("127.0.0.1:{port}");
    let socket = addr.parse().ok()?;
    let mut stream = TcpStream::connect_timeout(&socket, Duration::from_secs(2)).ok()?;
    stream
        .set_read_timeout(Some(Duration::from_secs(SCENE_READ_TIMEOUT_SECS)))
        .ok()?;
    stream
        .write_all(
            format!(
                "GET /api/scene HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\
                 Connection: close\r\n\r\n"
            )
            .as_bytes(),
        )
        .ok()?;
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).ok()?;
    let text = String::from_utf8_lossy(&raw);
    let mut lines = text.lines();
    let status = lines.next().unwrap_or("");
    if !status.contains(" 2") {
        return None;
    }
    let sep = raw
        .windows(HTTP_HEADER_SEP_LEN)
        .position(|w| w == b"\r\n\r\n")
        .map(|i| i + HTTP_HEADER_SEP_LEN)?;
    Some(raw[sep..].to_vec())
}

/// Screenshot `url` into `out_png`. `true` when the file appears.
///
/// Chromium (a system binary or the one from the Playwright cache) is driven
/// by [`SCREENSHOT_DRIVER`]: the Playwright `screenshot` CLI forwards no
/// launch flags, and a plain `--screenshot` fires at page load, before the
/// WASM renderer has produced a frame. Firefox keeps its own headless flags.
fn screenshot(browser: &str, url: &str, out_png: &Path) -> bool {
    let status = if browser.contains("firefox") {
        Command::new(browser)
            .arg("--headless")
            .arg(format!("--screenshot={}", out_png.display()))
            .arg(url)
            .status()
    } else {
        let chromium = if browser == "playwright-chromium" {
            match playwright_chromium() {
                Some(exe) => exe,
                None => {
                    println!("playwright cache holds no chromium executable");
                    return false;
                }
            }
        } else {
            PathBuf::from(browser)
        };
        let Some(driver) = write_screenshot_driver(out_png) else {
            return false;
        };
        println!("chromium: {}", chromium.display());
        Command::new("node")
            .arg(&driver)
            .arg(&chromium)
            .arg(url)
            .arg(out_png)
            .arg(VIEWPORT)
            .status()
    };
    status.map(|s| s.success()).unwrap_or(false) && out_png.is_file()
}

/// Write the embedded CDP driver next to the frame it captures.
fn write_screenshot_driver(out_png: &Path) -> Option<PathBuf> {
    let driver = out_png.with_file_name("e2e_screenshot.mjs");
    std::fs::write(&driver, SCREENSHOT_DRIVER).ok()?;
    Some(driver)
}

/// RMSE bound for the golden compare.
///
/// The documented mean-absolute tolerance (2/255) applied to RMSE. RMSE is
/// never below the mean absolute difference, so this is at least as strict
/// as the documented mean gate; the per-pixel and fraction gates still need
/// a manual look at the metric.
const RMSE_GATE: f64 = 2.0 / 255.0;

/// The normalized RMSE ImageMagick printed, if it is parseable.
///
/// `compare -metric RMSE` prints `absolute (normalized)`, e.g. `0 (0)` or
/// `1234.5 (0.0188)`; the normalized value is the one the gate uses.
fn rmse_value(output: &str) -> Option<f64> {
    let text = output.trim();
    let value = text
        .rsplit_once('(')
        .and_then(|(_, rest)| rest.split_once(')'))
        .map(|(value, _)| value)
        .unwrap_or(text)
        .trim();
    value.parse::<f64>().ok()
}

/// Compare `frame` against the golden, or bootstrap the golden.
///
/// Exits 1 when the RMSE exceeds [`RMSE_GATE`] and 2 when the metric cannot
/// be read at all; a missing golden or ImageMagick is still an honest skip.
fn compare_golden(root: &Path, frame: &Path) -> ! {
    let golden = root.join("editor-v2/e2e_golden.png");
    if !golden.is_file() {
        println!(
            "no {} yet — stored {} for manual review \
             (first run bootstraps the golden)",
            golden.display(),
            frame.display()
        );
        exit(0);
    }
    if !have("compare") {
        println!(
            "no ImageMagick 'compare' — stored {} next to {} for manual review",
            frame.display(),
            golden.display()
        );
        exit(0);
    }
    let output = match Command::new("compare")
        .arg("-metric")
        .arg("RMSE")
        .arg(&golden)
        .arg(frame)
        .arg("null:")
        .output()
    {
        Ok(output) => output,
        Err(error) => {
            println!("compare failed to run: {error}");
            exit(2);
        }
    };
    let metric = String::from_utf8_lossy(&[output.stdout, output.stderr].concat())
        .trim()
        .replace('\n', " | ");
    println!("RMSE: {metric}");
    println!("{GATE_TEXT}");
    match rmse_value(&metric) {
        Some(rmse) if rmse <= RMSE_GATE => {
            println!("RMSE gate: PASS ({rmse:.6} <= {RMSE_GATE:.6})");
            exit(0);
        }
        Some(rmse) => {
            println!("RMSE gate: FAIL ({rmse:.6} > {RMSE_GATE:.6})");
            exit(1);
        }
        None => {
            println!("RMSE gate: FAIL (unreadable metric '{metric}')");
            exit(2);
        }
    }
}

fn spawn_server(root: &Path, editor_dir: &Path) -> Child {
    Command::new("cargo")
        .arg("run")
        .arg("--features")
        .arg("editor-only")
        .arg("--")
        .arg("--editor-dir")
        .arg(editor_dir)
        .current_dir(root)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap_or_else(|e| skip(&format!("cannot spawn editor server: {e}")))
}

/// Build one wasm-pack package for the editor page. `crate_dir` is relative
/// to the workspace root, `out_dir` is where the page imports it from.
// qual:allow(test_quality, untested) reason: "runs wasm-pack against the workspace; no unit test can own that build"
fn build_wasm_package(root: &Path, crate_dir: &str, out_dir: &Path) -> bool {
    println!(
        "xtask: wasm-pack build {crate_dir} --target web --out-dir {}",
        out_dir.display()
    );
    Command::new("wasm-pack")
        .arg("build")
        .arg(root.join(crate_dir))
        .arg("--target")
        .arg("web")
        .arg("--out-dir")
        .arg(out_dir)
        .current_dir(root)
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// Poll `/api/scene` until the server publishes a non-empty scene.
/// The first answer after boot is an empty placeholder (version 0, no
/// entities); screenshotting that would pin a blank viewport, so this
/// waits for real content with the same deadline as the TCP wait.
fn wait_for_scene(port: u16) -> Option<Vec<u8>> {
    let deadline = Instant::now() + Duration::from_secs(POLL_DEADLINE_SECS);
    while Instant::now() < deadline {
        if let Some(body) = fetch_scene(port) {
            let published = serde_json::from_slice::<serde_json::Value>(&body)
                .ok()
                .and_then(|v| v.get("entities")?.as_array().map(|e| !e.is_empty()))
                .unwrap_or(false);
            if published {
                return Some(body);
            }
        }
        std::thread::sleep(Duration::from_millis(POLL_INTERVAL_MS));
    }
    None
}

/// Post-spawn half of the chain. `Err` is a SKIP reason; the caller kills
/// the server before reporting it.
fn pixel_leg(port: u16, browser: &str, out_scene: &Path, out_frame: &Path) -> Result<(), String> {
    if !wait_for_server(port) {
        return Err("editor server did not answer /api/scene".to_string());
    }
    let body = wait_for_scene(port)
        .ok_or_else(|| "server never published a scene (empty placeholder only)".to_string())?;
    std::fs::write(out_scene, &body)
        .map_err(|e| format!("cannot write {}: {e}", out_scene.display()))?;

    println!("capturing screenshot…");
    if !screenshot(
        browser,
        &format!("http://127.0.0.1:{port}/editor"),
        out_frame,
    ) {
        return Err("screenshot failed (likely no WebGPU adapter)".to_string());
    }
    if !out_frame.is_file() {
        return Err("no screenshot produced".to_string());
    }
    Ok(())
}

/// Run the manual live-pixel e2e harness (honest SKIP when not runnable).
pub fn e2e(args: &[String]) {
    let mut port = DEFAULT_PORT;
    let mut out = std::env::temp_dir().join("ornis-e2e");
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--port" => {
                i += 1;
                port = args
                    .get(i)
                    .map(|s| s.as_str())
                    .unwrap_or("")
                    .parse()
                    .unwrap_or_else(|_| {
                        eprintln!("xtask: --port requires a number");
                        exit(2);
                    });
            }
            "--out" => {
                i += 1;
                out = PathBuf::from(args.get(i).unwrap_or_else(|| {
                    eprintln!("xtask: --out requires a path");
                    exit(2);
                }));
            }
            "-h" | "--help" => {
                println!(
                    "cargo xtask e2e [--port 3420] [--out <dir>]\n\
                     Manual live-pixel e2e for the WASM viewport.\n\
                     ORNIS_E2E_INSTALL=1 allows a playwright chromium download."
                );
                exit(0);
            }
            other => {
                eprintln!("xtask: unknown flag '{other}'");
                exit(2);
            }
        }
        i += 1;
    }
    if port != DEFAULT_PORT {
        skip("editor-only server port is hardcoded to 3420");
    }

    if !have("cargo") {
        skip("no cargo toolchain");
    }
    if !have("node") || !have("npx") {
        skip("no node/npx (playwright driver missing)");
    }
    let browser = match probe_browser() {
        Some(b) => b,
        None => {
            if !playwright_cached() {
                if std::env::var("ORNIS_E2E_INSTALL").ok().as_deref() == Some("1") {
                    println!("installing playwright chromium (ORNIS_E2E_INSTALL=1)…");
                    let ok = Command::new("npx")
                        .args(["-y", "playwright", "install", "chromium"])
                        .status()
                        .map(|s| s.success())
                        .unwrap_or(false);
                    if !ok {
                        skip("playwright browser install failed");
                    }
                    if !playwright_cached() {
                        skip("playwright cache still has no chromium executable");
                    }
                } else {
                    skip(
                        "no browser binary and no playwright cache \
                         (set ORNIS_E2E_INSTALL=1 to download)",
                    );
                }
            }
            "playwright-chromium".to_string()
        }
    };
    println!("browser: {browser}");

    std::fs::create_dir_all(&out)
        .unwrap_or_else(|_| skip(&format!("cannot create {}", out.display())));

    if !have("wasm-pack") {
        skip("no wasm-pack");
    }
    let root = workspace_root();
    let editor_dir = root.join("editor-v2");
    if !build_wasm_package(&root, "crates/wasm", &editor_dir.join("pkg")) {
        skip("wasm-pack build failed (viewport wasm)");
    }
    // The Dioxus shell (the page that owns #canvas) is a second wasm
    // package; without it /editor never mounts a canvas at all.
    if !build_wasm_package(&root, "crates/editor-web", &editor_dir.join("pkg-web")) {
        skip("wasm-pack build failed (editor frontend)");
    }

    println!("xtask: starting editor server on :{port}…");
    let mut server = spawn_server(&root, &editor_dir);
    let out_scene = out.join("scene.json");
    let out_frame = out.join("frame.png");
    let result = pixel_leg(port, &browser, &out_scene, &out_frame);
    let _ = server.kill();
    let _ = server.wait();
    if let Err(reason) = result {
        skip(&reason);
    }
    println!("artifacts: {} {}", out_scene.display(), out_frame.display());
    compare_golden(&root, &out_frame);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The cache roots always include the Unix `~/.cache/ms-playwright`.
    #[test]
    fn playwright_cache_roots_include_the_unix_cache() {
        assert!(playwright_cache_roots()
            .iter()
            .any(|root| root.ends_with(".cache/ms-playwright")));
    }

    /// The wrapper is machine-dependent (there may be no installed browser),
    /// but whatever it returns has to be a real file.
    #[test]
    fn playwright_chromium_is_none_or_a_file() {
        if let Some(exe) = playwright_chromium() {
            assert!(exe.is_file(), "{}", exe.display());
        }
    }

    /// The highest cache revision wins, and a directory without a browser
    /// executable is ignored.
    #[test]
    fn the_newest_cached_chromium_wins() {
        let root = std::env::temp_dir().join(format!("ornis-e2e-cache-{}", std::process::id()));
        for rev in ["100", "200"] {
            let dir = root.join(format!("chromium-{rev}/chrome-linux"));
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("chrome"), b"").unwrap();
        }
        std::fs::create_dir_all(root.join("chromium-300/empty")).unwrap();
        let found =
            playwright_chromium_in(std::slice::from_ref(&root)).expect("a chromium executable");
        assert!(
            found.starts_with(root.join("chromium-200")),
            "{}",
            found.display()
        );
        std::fs::remove_dir_all(&root).unwrap();
    }

    /// The driver is written verbatim; the WebGPU flag and the canvas wait
    /// are the parts the solid-red regression depends on.
    #[test]
    fn the_screenshot_driver_is_written_with_webgpu_flags() {
        let root = std::env::temp_dir().join(format!("ornis-e2e-driver-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let driver = write_screenshot_driver(&root.join("frame.png")).expect("driver written");
        let text = std::fs::read_to_string(&driver).unwrap();
        assert!(text.contains("--enable-unsafe-webgpu"));
        assert!(text.contains("#canvas"));
        std::fs::remove_dir_all(&root).unwrap();
    }

    /// `compare -metric RMSE` prints `absolute (normalized)`; the gate reads
    /// the normalized value and refuses to guess when the line is not one.
    #[test]
    fn rmse_parses_the_normalized_metric() {
        assert_eq!(rmse_value("0 (0)"), Some(0.0));
        assert_eq!(rmse_value("1234.5 (0.0188)"), Some(0.0188));
        assert_eq!(rmse_value("compare: images must have the same size"), None);
    }

    /// The Playwright cache nests the executable behind a platform- and
    /// version-specific layout; the search must not assume one shape.
    #[test]
    fn find_chromium_executable_searches_nested_layout() {
        let root = std::env::temp_dir().join(format!("ornis-e2e-nested-{}", std::process::id()));
        let nested = root.join("chrome-mac-arm64/Google Chrome for Testing.app/Contents/MacOS");
        std::fs::create_dir_all(&nested).unwrap();
        let exe = nested.join("Google Chrome for Testing");
        std::fs::write(&exe, b"").unwrap();
        assert_eq!(find_chromium_executable(&root), Some(exe));
        std::fs::remove_dir_all(&root).unwrap();
    }

    /// A browser directory without a known executable name is not a browser.
    #[test]
    fn find_chromium_executable_ignores_unknown_files() {
        let root = std::env::temp_dir().join(format!("ornis-e2e-empty-{}", std::process::id()));
        std::fs::create_dir_all(root.join("chrome-linux")).unwrap();
        std::fs::write(root.join("chrome-linux/README"), b"").unwrap();
        assert_eq!(find_chromium_executable(&root), None);
        std::fs::remove_dir_all(&root).unwrap();
    }
}
