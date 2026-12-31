//! `ornis` binary: native mode (winit + wgpu) and `editor-only`
//! (editor HTTP server on port 3420 without a native window).

#![warn(missing_docs)]

#[cfg(feature = "editor-only")]
use crossbeam_channel::unbounded;
#[cfg(feature = "editor-only")]
use editor_backend::RemoteEditor;
#[cfg(not(feature = "editor-only"))]
mod showcase_physics;

#[cfg(not(feature = "editor-only"))]
use glam::Vec3;
#[cfg(not(feature = "editor-only"))]
use ornis_app::physics_runtime::install_physics;
#[cfg(not(feature = "editor-only"))]
use ornis_app::{GameWorld, install_gameplay_physics_bridge, install_object_animation};
#[cfg(not(feature = "editor-only"))]
use ornis_assets::scene::Scene;
#[cfg(not(feature = "editor-only"))]
use ornis_audio::AudioPlugin;
#[cfg(not(feature = "editor-only"))]
use ornis_audio::bridge::install_gameplay_audio_bridge;
#[cfg(not(feature = "editor-only"))]
use ornis_gameplay::install_gameplay;
#[cfg(not(feature = "editor-only"))]
use ornis_render::OrbitCamera;
#[cfg(not(feature = "editor-only"))]
use showcase_physics::{install_scene_bodies, spawn_showcase_floor};

#[cfg(feature = "editor-only")]
use ornis_runner::EDITOR_HTTP_PORT;

/// Earth-surface gravity along −Y (m/s²).
#[cfg(not(feature = "editor-only"))]
const DEFAULT_GRAVITY_Y: f32 = -9.81;

// ═══════════════════════════════════════════════════════════════════════════
// "BROWSER-ONLY EDITOR" MODE (editor-only)
// ═══════════════════════════════════════════════════════════════════════════
// Run with: cargo run --features editor-only
// No native winit window is created; only the RemoteEditor HTTP server
// on port 3420 runs. `ornis` without arguments opens the launcher
// (http://127.0.0.1:3420/); `ornis edit <project>` opens the editor for
// exactly one project (issue #268). Switching projects = restart.
//
// Strategic pivot from native UI to the browser editor
// (July 2026, see PLAN.md). The native UI crate was removed (August 2026).
// ═══════════════════════════════════════════════════════════════════════════

#[cfg(feature = "editor-only")]
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let start_path = match args.first().map(String::as_str) {
        Some("edit") => editor_url(args.get(1).map(String::as_str)),
        _ => String::from("/"),
    };

    let (cmd_tx, cmd_rx) = unbounded();
    let (ev_tx, ev_rx) = unbounded();

    // Live ECS world on a dedicated thread: executes commands from
    // POST /api/command and publishes status/scene snapshots + events.
    ornis_app::session::run(cmd_rx, ev_tx);

    // The binding keeps RemoteEditor alive until main ends (Drop stops the server).
    let _editor = RemoteEditor::start(EDITOR_HTTP_PORT, cmd_tx, ev_rx);

    println!("Ornis Engine — browser editor mode");
    println!("  Open:    http://127.0.0.1:{EDITOR_HTTP_PORT}{start_path}");
    println!("  Status:  http://127.0.0.1:{EDITOR_HTTP_PORT}/api/status");
    println!("  Scene:   http://127.0.0.1:{EDITOR_HTTP_PORT}/api/scene");
    println!("  CLI:     `ornis edit <project>` opens the editor directly");
    println!("  Press Ctrl+C to stop");

    // Wait forever — the server runs on a separate thread.
    loop {
        std::thread::park();
    }
}

/// Editor URL for `ornis edit <project>`: scene paths load the asset,
/// other names only set the project identity (the engine keeps its scene).
#[cfg(feature = "editor-only")]
fn editor_url(project: Option<&str>) -> String {
    let Some(project) = project else {
        return String::from("/editor");
    };
    let name = encode_component(project);
    let lower = project.to_ascii_lowercase();
    if lower.ends_with(".ron") || lower.ends_with(".glb") || lower.ends_with(".gltf") {
        let base = project.rsplit('/').next().unwrap_or(project);
        let stem = base.rsplit_once('.').map_or(base, |(stem, _)| stem);
        format!(
            "/editor?path={}&name={}",
            encode_component(project),
            encode_component(stem)
        )
    } else {
        format!("/editor?name={name}")
    }
}

/// Percent-encoding matching JS `encodeURIComponent` (unreserved set).
#[cfg(feature = "editor-only")]
fn encode_component(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z'
            | b'a'..=b'z'
            | b'0'..=b'9'
            | b'-'
            | b'_'
            | b'.'
            | b'!'
            | b'~'
            | b'*'
            | b'\''
            | b'('
            | b')' => out.push(char::from(byte)),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

// ═══════════════════════════════════════════════════════════════════════════
// FULL ENGINE WITH A NATIVE WINDOW (default mode)
// ═══════════════════════════════════════════════════════════════════════════
// Run with: cargo run
// winit window, wgpu rendering and the OpenPBR showcase scene.
// Animation demo: `cargo run --example anim` (starter character via
// [`ornis::run`], not a binary flag).
// The browser editor server is opt-in here: `cargo run -- --remote-editor`
// serves it on port 3420 (off by default — audit §6.2, backlog #16).
// The native UI overlay was removed with the ornis-ui crate — the editor
// lives in the browser (see editor-only mode / cargo xtask editor).
// ═══════════════════════════════════════════════════════════════════════════

/// Showcase world: RON scene plus physics bodies, audio and object
/// animation. `ornis::run` owns the window; content builders
/// like this one stay here.
#[cfg(not(feature = "editor-only"))]
fn showcase_engine() -> GameWorld {
    let Ok(scene) = Scene::from_ron(include_str!("../assets/demo_scene.ron")) else {
        return GameWorld::default();
    };
    let mut runtime = GameWorld::from_scene(&scene);
    runtime.spawn(OrbitCamera::from_desc(&scene.camera));
    install_physics(runtime.engine_mut(), Vec3::new(0.0, DEFAULT_GRAVITY_Y, 0.0));
    install_gameplay(runtime.engine_mut());
    install_gameplay_physics_bridge(runtime.engine_mut());
    // Audio steps in the same DAG (after motion); silently skipped when
    // no output device is available. No showcase entity carries an
    // AudioSource yet, so this is a no-op until content arrives.
    if let Some(audio) = AudioPlugin::try_default() {
        audio.install(runtime.engine_mut());
    }
    // Listener pose/gain sync; no-op until a host is installed.
    install_gameplay_audio_bridge(runtime.engine_mut());
    // Object animation in the same DAG (after body poses); no-op
    // until an entity carries animation lanes.
    install_object_animation(runtime.engine_mut());
    let _ = install_scene_bodies(&mut runtime, &scene);
    // Hidden static floor: physics only, so it stays out of the frame upload.
    if let Err(error) = spawn_showcase_floor(runtime.engine_mut()) {
        eprintln!("showcase floor was not spawned: {error}");
    }
    runtime.frame(0.0);
    runtime
}

#[cfg(not(feature = "editor-only"))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    dispatch(&args)
}

/// Routes the command line: `calibrate` runs the explicit clean measurement,
/// `--help`/`-h` reaches the runner without starting a measurement, anything
/// else is the game.
#[cfg(not(feature = "editor-only"))]
fn dispatch(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    match command(args) {
        Invocation::Calibrate => run_calibrate(&args[1..]),
        Invocation::Help => run_runner_only(),
        Invocation::Game => run_game(),
    }
}

/// Native command line of the binary.
#[cfg(not(feature = "editor-only"))]
enum Invocation {
    /// `ornis calibrate [--force]`.
    Calibrate,
    /// `ornis --help` or `ornis -h`.
    Help,
    /// Default showcase run.
    Game,
}

/// Pure command-line classification; the arguments themselves are passed to
/// [`run_calibrate`] unchanged.
#[cfg(not(feature = "editor-only"))]
fn command(args: &[String]) -> Invocation {
    if args.first().map(String::as_str) == Some("calibrate") {
        Invocation::Calibrate
    } else if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        Invocation::Help
    } else {
        Invocation::Game
    }
}

/// `--help`/`-h`: the runner answers it without opening a window, so the
/// first-launch measurement is skipped.
#[cfg(not(feature = "editor-only"))]
fn run_runner_only() -> Result<(), Box<dyn std::error::Error>> {
    ornis::run(showcase_engine())
}

/// Default mode: separate clean measurement on first launch, then the game.
#[cfg(not(feature = "editor-only"))]
fn run_game() -> Result<(), Box<dyn std::error::Error>> {
    first_launch_calibration();
    ornis::run(showcase_engine())
}

/// Runs the separate clean calibration measurement before the game starts
/// when the cache has no reusable result for this machine yet. Prints the
/// outcome; a missing adapter is only a warning because the loading screen
/// remains the fallback.
#[cfg(all(not(feature = "editor-only"), feature = "gpu"))]
fn first_launch_calibration() {
    match ornis_app::calibration_boot::ensure_clean_measurement() {
        None => {}
        Some(Ok(status)) => println!(
            "calibration: {}",
            ornis_app::calibration_boot::describe_status(&status)
        ),
        Some(Err(error)) => eprintln!("calibration skipped: {error}"),
    }
}

/// Without the `gpu` feature there is no headless device to measure on.
#[cfg(all(not(feature = "editor-only"), not(feature = "gpu")))]
fn first_launch_calibration() {}

/// Parsed `ornis calibrate` arguments.
#[cfg(all(not(feature = "editor-only"), feature = "gpu"))]
enum CalibrateArgs {
    /// Run the measurement; `--force` ignores a cached result and CPU load.
    Run { force: bool },
    /// Print usage and exit successfully.
    Help,
}

/// Parses `--force` and `--help`/`-h`; any other option is an error.
#[cfg(all(not(feature = "editor-only"), feature = "gpu"))]
fn parse_calibrate_args(args: &[String]) -> Result<CalibrateArgs, String> {
    let mut force = false;
    for arg in args {
        match arg.as_str() {
            "--force" => force = true,
            "--help" | "-h" => return Ok(CalibrateArgs::Help),
            other => {
                return Err(format!(
                    "unknown calibrate option `{other}` (usage: ornis calibrate [--force])"
                ));
            }
        }
    }
    Ok(CalibrateArgs::Run { force })
}

/// `ornis calibrate [--force]`: explicit separate clean measurement on a
/// fresh headless device, outside any game frame.
#[cfg(all(not(feature = "editor-only"), feature = "gpu"))]
fn run_calibrate(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    match parse_calibrate_args(args)? {
        CalibrateArgs::Help => print_calibrate_usage(),
        CalibrateArgs::Run { force } => run_calibrate_force(force)?,
    }
    Ok(())
}

#[cfg(all(not(feature = "editor-only"), feature = "gpu"))]
fn print_calibrate_usage() {
    println!("Usage: ornis calibrate [--force]");
}

#[cfg(all(not(feature = "editor-only"), feature = "gpu"))]
fn run_calibrate_force(force: bool) -> Result<(), String> {
    let status = ornis_app::calibration_boot::clean_measurement(force)?;
    println!(
        "calibration: {}",
        ornis_app::calibration_boot::describe_status(&status)
    );
    if matches!(
        status,
        ornis_app::calibration_boot::CalibrationStatus::Ready(_)
    ) {
        Ok(())
    } else {
        Err("calibration did not produce a saved result".to_owned())
    }
}

/// `ornis calibrate` needs the headless GPU device from the `gpu` feature.
#[cfg(all(not(feature = "editor-only"), not(feature = "gpu")))]
fn run_calibrate(_args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    Err("`ornis calibrate` requires the `gpu` feature".into())
}

#[cfg(all(test, feature = "editor-only"))]
mod tests {
    use super::{editor_url, encode_component};

    #[test]
    fn edit_urls_route_projects_and_scenes() {
        assert_eq!(editor_url(None), "/editor");
        assert_eq!(
            editor_url(Some("terrain_test")),
            "/editor?name=terrain_test"
        );
        assert_eq!(
            editor_url(Some("editor/scene.ron")),
            "/editor?path=editor%2Fscene.ron&name=scene"
        );
        assert_eq!(
            editor_url(Some("assets/Mesh.GLB")),
            "/editor?path=assets%2FMesh.GLB&name=Mesh"
        );
    }

    #[test]
    fn encoding_matches_encode_uri_component() {
        assert_eq!(encode_component("a b&c=d"), "a%20b%26c%3Dd");
        assert_eq!(encode_component("-_.!~*'()"), "-_.!~*'()");
    }
}
