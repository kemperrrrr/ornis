//! Native shell: winit window + wgpu rendering + frame loop over one
//! [`GameWorld`].
//!
//! Extracted from the `ornis` binary so games and examples reuse the same
//! shell instead of forking it: the caller builds a world (spheres
//! showcase, animation demo, real game) and hands it to
//! [`run_native`]. Window creation, GPU init, input routing, the
//! opt-in remote-editor server and the `--frames` smoke-test budget all
//! live here; world content stays with the caller.

#![warn(missing_docs)]

mod stats;

use std::path::PathBuf;
use std::time::Instant;

use crossbeam_channel::{Receiver, Sender};
use ornis_app::GameWorld;
use ornis_app::session::clamp_frame_dt;
use ornis_core::InputState;
use ornis_render::{
    AntiAliasMode, AoMethod, AoSettings, AoWiring, DetailCulling, FrameCulling, FrameRate,
    FrameSize, LodSelection, PointerDpr, RecordingError, RecordingSettings, RecordingSummary,
    VideoRecorder, VideoRecorderSlot,
};
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::PhysicalKey;
use winit::window::WindowAttributes;

/// Default editor HTTP port (loopback).
pub const EDITOR_HTTP_PORT: u16 = 3420;
/// Native window width (px).
pub const WINDOW_WIDTH: u32 = 800;
/// Native window height (px).
pub const WINDOW_HEIGHT: u32 = 600;
/// Storage buffers required by the render shader stages.
const MAX_STORAGE_BUFFERS_PER_STAGE: u32 = 8;
/// Pixel-delta → line-delta scale for mouse wheel.
const WHEEL_PIXELS_PER_LINE: f32 = 100.0;
/// Raw wire code for mouse Back.
const MOUSE_BACK: u8 = 3;
/// Raw wire code for mouse Forward.
const MOUSE_FORWARD: u8 = 4;

/// Native runner options shown by `--help`.
pub const NATIVE_USAGE: &str = "Native rendering options:\n\
  --aa off|msaa|taa|fxaa|smaa  anti-aliasing (default: msaa)\n\
  --textured-materials           textured deferred (--aa off or msaa)\n\
  --textured-forward             opaque textured forward (requires --aa off)\n\
  --ao off|ssao|gtao             screen AO (default: off; requires textured deferred)\n\
  --remote-editor                serve the browser editor\n\
  --frames N                     stop after N frames\n\
  --frame-culling MODE           off|linear|bvh|auto (default: auto)\n\
  --detail-culling SPEC          off|DIST|DIST,SIZE camera distance/size culling\n\
  --lod SPEC                     off|A,B,C mesh LOD screen sizes (default: off)\n\
  --cull-debug                   draw what culling dropped (or ORNIS_CULL_DEBUG=1)\n\
  --meshlet-culling              cluster-DAG meshlet culling (or ORNIS_MESHLET_CULLING=1)\n\
  --record PATH                  record the window to an H.264/MP4 file (F9 toggles)\n\
  --record-fps N                 recording frame rate (default: 30)\n\
  --record-size WxH              recording resolution (default: window size)\n\
  --stats                        show frame statistics\n\
  --help, -h                     show these options";

/// Invalid or unsupported native screen-space AO selection.
#[derive(Clone, PartialEq, Eq)]
pub enum NativeAoError {
    /// `--ao` requires a value.
    MissingValue,
    /// The requested kernel is not one of `off`, `ssao`, or `gtao`.
    UnknownValue(String),
    /// The requested screen-space AO has no compatible native plan.
    RequiresTexturedDeferred,
}

impl std::fmt::Debug for NativeAoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}

impl std::fmt::Display for NativeAoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingValue => write!(f, "--ao requires off, ssao or gtao"),
            Self::UnknownValue(value) => {
                write!(f, "unknown --ao mode {value:?}; expected off, ssao or gtao")
            }
            Self::RequiresTexturedDeferred => write!(
                f,
                "screen-space AO requires --textured-materials (not --textured-forward) and --aa off or --aa msaa"
            ),
        }
    }
}

impl std::error::Error for NativeAoError {}

/// World builder handed to [`run_native`]: a ready-to-run [`GameWorld`]
/// plus its entity count (window title/diagnostics).
pub type BuildWorld = Box<dyn FnOnce() -> (GameWorld, u32)>;

/// Native run options: window title plus the CLI conventions
/// (`--remote-editor`, `--frames N`, `--aa MODE`, `--frame-culling MODE`,
/// `--detail-culling SPEC`, `--lod SPEC`, `--meshlet-culling`, `--textured-materials`, `--textured-forward`, `--ao MODE`, `--stats`,
/// `--record PATH`, `--record-fps N`, `--record-size WxH`); see
/// [`NativeOptions::from_env`].
pub struct NativeOptions {
    /// Window title.
    pub title: String,
    /// Smoke-test budget: exit after N presented frames (`None` = forever).
    pub frames: Option<u64>,
    /// Serve the browser editor alongside the native window.
    pub remote_editor: bool,
    /// The anti-aliasing mode of the frame (`--aa off|msaa|taa|fxaa|smaa`).
    pub anti_alias: AntiAliasMode,
    /// Opt in to textured deferred materials (`--aa off` or `msaa`).
    pub textured_materials: bool,
    /// Select textured forward instead of textured deferred (requires textured materials).
    pub textured_forward: bool,
    /// Screen-space AO settings or a CLI parsing error; `Ok(None)` disables AO.
    pub ambient_occlusion: Result<Option<AoSettings>, NativeAoError>,
    /// Print native options and exit without opening a window.
    pub show_help: bool,
    /// Open the debug stats window (`--stats` or `ORNIS_STATS=1`).
    pub stats: bool,
    /// A rejected `--aa` or `--frames` value. `None` means the flags parsed.
    pub argument_error: Option<String>,
    /// CPU culling of the shared instance batch (#337):
    /// `--frame-culling off|linear|bvh|auto`, else
    /// [`ornis_render::FRAME_CULLING_ENV`], else auto (#233).
    pub frame_culling: FrameCulling,
    /// Distance and screen-size culling of the camera view (#233):
    /// `--detail-culling off|DIST|DIST,SIZE`, else
    /// [`ornis_render::DETAIL_CULLING_ENV`], else off.
    pub detail_culling: DetailCulling,
    /// Mesh LOD selection of the camera view (#126): `--lod off|A,B,C`,
    /// else [`ornis_render::LOD_ENV`], else off.
    pub lod: LodSelection,
    /// Meshlet culling of the shared batch (#385): `--meshlet-culling`,
    /// else [`ornis_render::MESHLET_CULLING_ENV`]
    /// ([`ornis_render::meshlet_culling_from_env`]), else off.
    pub meshlet_culling: bool,
    /// Whether `--meshlet-culling` was given explicitly, as opposed to
    /// the environment alone: an explicit flag combined with the
    /// textured hosts is a launch error, while the environment alone
    /// only warns and is ignored there (`initialize`).
    pub meshlet_culling_explicit: bool,
    /// Video recording (#493): output path from `--record PATH` (started at
    /// launch), rate from `--record-fps N`, resolution from
    /// `--record-size WxH`. `F9` starts and stops a recording at runtime.
    pub record: RecordOptions,
}

/// Video recording options of the native runner (#493).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RecordOptions {
    /// Output file of the launch recording; `Some` starts one immediately.
    /// F9 recordings after that always get a timestamped name.
    pub path: Option<PathBuf>,
    /// Output frame rate (`--record-fps`, 30 by default).
    pub fps: FrameRate,
    /// Output resolution (`--record-size`); `None` records the window size,
    /// rounded down to even dimensions.
    pub size: Option<FrameSize>,
}

impl NativeOptions {
    /// Parses the shell CLI conventions with the given window title:
    /// `--remote-editor` serves the editor on
    /// [`EDITOR_HTTP_PORT`], `--frames N` exits after N frames, `--stats`
    /// (or `ORNIS_STATS=1`) opens the debug stats window. `--textured-materials`
    /// opts into deferred material textures with `--aa off` or `msaa`.
    /// `--textured-forward` opts into the opaque forward variant instead.
    /// `--ao off|ssao|gtao` opts into screen AO for textured deferred.
    /// `--record PATH` records the window to an H.264/MP4 file from launch
    /// (`--record-fps N`, `--record-size WxH` tune it); `F9` toggles a
    /// recording at runtime.
    pub fn from_env(title: impl Into<String>) -> Self {
        let argv: Vec<String> = std::env::args().collect();
        let stats_env = std::env::var(stats::STATS_ENV).ok();
        Self::from_args(title, &argv, stats_env.as_deref())
    }

    fn from_args(title: impl Into<String>, argv: &[String], stats_env: Option<&str>) -> Self {
        let stats = stats::stats_requested(argv, stats_env);
        let mut args = argv.iter().peekable();
        let mut frames = None;
        let mut remote_editor = false;
        let mut anti_alias = AntiAliasMode::Msaa;
        let mut frame_culling = None;
        let mut detail_culling = None;
        let mut lod = None;
        let mut meshlet_culling = false;
        let mut textured_materials = false;
        let mut textured_forward = false;
        let mut ambient_occlusion = Ok(None);
        let mut record = RecordOptions::default();
        let mut show_help = false;
        let mut aa_explicit = false;
        let mut argument_error = None;
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--remote-editor" => remote_editor = true,
                "--textured-materials" => textured_materials = true,
                "--textured-forward" => {
                    textured_materials = true;
                    textured_forward = true;
                }
                "--help" | "-h" => show_help = true,
                "--ao" => keep_first_ao(&mut ambient_occlusion, next_option_value(&mut args)),
                "--frames" => {
                    assign_frames(
                        &mut frames,
                        &mut argument_error,
                        next_option_value(&mut args),
                    );
                }
                "--aa" => {
                    aa_explicit = true;
                    assign_aa(
                        &mut anti_alias,
                        &mut argument_error,
                        next_option_value(&mut args),
                    );
                }
                "--detail-culling" => {
                    detail_culling = next_option_value(&mut args).map(known_detail_culling);
                }
                "--lod" => lod = next_option_value(&mut args).map(known_lod),
                "--meshlet-culling" => meshlet_culling = true,
                "--frame-culling" => assign_frame_culling(
                    &mut frame_culling,
                    &mut argument_error,
                    next_option_value(&mut args),
                ),
                "--record" => assign_record_path(
                    &mut record.path,
                    &mut argument_error,
                    next_option_value(&mut args),
                ),
                "--record-fps" => assign_record_fps(
                    &mut record.fps,
                    &mut argument_error,
                    next_option_value(&mut args),
                ),
                "--record-size" => assign_record_size(
                    &mut record.size,
                    &mut argument_error,
                    next_option_value(&mut args),
                ),
                other => assign_equals_options(
                    other,
                    &mut EqualsOptions {
                        ambient_occlusion: &mut ambient_occlusion,
                        aa_explicit: &mut aa_explicit,
                        anti_alias: &mut anti_alias,
                        argument_error: &mut argument_error,
                        frame_culling: &mut frame_culling,
                        frames: &mut frames,
                        record: &mut record,
                    },
                ),
            }
        }
        if textured_forward && !aa_explicit {
            anti_alias = AntiAliasMode::Off;
        }
        Self {
            title: title.into(),
            frames,
            remote_editor,
            anti_alias,
            textured_materials,
            textured_forward,
            ambient_occlusion,
            show_help,
            stats,
            argument_error,
            frame_culling: frame_culling.unwrap_or_else(ornis_render::frame_culling_from_env),
            detail_culling: detail_culling
                .flatten()
                .unwrap_or_else(ornis_render::detail_culling_from_env),
            lod: lod
                .flatten()
                .unwrap_or_else(ornis_render::lod_selection_from_env),
            meshlet_culling: meshlet_culling || ornis_render::meshlet_culling_from_env(),
            meshlet_culling_explicit: meshlet_culling,
            record,
        }
    }
}

struct EqualsOptions<'a> {
    ambient_occlusion: &'a mut Result<Option<AoSettings>, NativeAoError>,
    aa_explicit: &'a mut bool,
    anti_alias: &'a mut AntiAliasMode,
    argument_error: &'a mut Option<String>,
    frame_culling: &'a mut Option<FrameCulling>,
    frames: &'a mut Option<u64>,
    record: &'a mut RecordOptions,
}

fn assign_equals_options(arg: &str, options: &mut EqualsOptions<'_>) {
    // Dispatch by flag name instead of an else-if chain: the chain nests one
    // level per branch, the match does not.
    let Some((flag, value)) = arg.split_once('=') else {
        return;
    };
    let value = (!value.is_empty()).then_some(value);
    match flag {
        "--ao" => keep_first_ao(options.ambient_occlusion, value),
        "--aa" => assign_aa_equals(options, value),
        "--frame-culling" => {
            assign_frame_culling(options.frame_culling, options.argument_error, value);
        }
        "--frames" => assign_frames(options.frames, options.argument_error, value),
        "--record" => assign_record_path(&mut options.record.path, options.argument_error, value),
        "--record-fps" => {
            assign_record_fps(&mut options.record.fps, options.argument_error, value);
        }
        "--record-size" => {
            assign_record_size(&mut options.record.size, options.argument_error, value);
        }
        _ => {}
    }
}

/// `--aa=...`: the mode was given explicitly, so textured-forward no
/// longer overrides it.
fn assign_aa_equals(options: &mut EqualsOptions<'_>, value: Option<&str>) {
    *options.aa_explicit = true;
    assign_aa(options.anti_alias, options.argument_error, value);
}

/// `--record PATH`: the file a launch recording writes to.
fn assign_record_path(slot: &mut Option<PathBuf>, error: &mut Option<String>, value: Option<&str>) {
    match value.filter(|path| !path.is_empty()) {
        Some(path) => *slot = Some(PathBuf::from(path)),
        None => {
            error.get_or_insert_with(|| "--record requires a file path".to_owned());
        }
    }
}

/// `--record-fps N`: the recording's output rate.
fn assign_record_fps(slot: &mut FrameRate, error: &mut Option<String>, value: Option<&str>) {
    match value
        .and_then(|value| value.parse::<u32>().ok())
        .and_then(FrameRate::new)
    {
        Some(rate) => *slot = rate,
        None => {
            error.get_or_insert_with(|| "--record-fps requires a positive integer".to_owned());
        }
    }
}

/// `--record-size WxH`: the recording's output resolution.
fn assign_record_size(
    slot: &mut Option<FrameSize>,
    error: &mut Option<String>,
    value: Option<&str>,
) {
    match value.and_then(parse_frame_size) {
        Some(size) => *slot = Some(size),
        None => {
            error.get_or_insert_with(|| "--record-size requires WxH".to_owned());
        }
    }
}

/// `WxH` dimensions, e.g. `1280x720` or `1280X720`.
fn parse_frame_size(value: &str) -> Option<FrameSize> {
    let (width, height) = value.split_once(['x', 'X'])?;
    FrameSize::new(width.trim().parse().ok()?, height.trim().parse().ok()?).ok()
}

fn assign_aa(slot: &mut AntiAliasMode, error: &mut Option<String>, value: Option<&str>) {
    let Some(name) = value.filter(|name| !name.is_empty()) else {
        error.get_or_insert_with(|| "--aa requires a value".to_owned());
        return;
    };
    match anti_alias_by_name(name) {
        Some(mode) => *slot = mode,
        None => {
            error.get_or_insert_with(|| {
                format!("unknown --aa mode {name}; expected off, msaa, taa, fxaa or smaa")
            });
        }
    }
}

fn assign_frame_culling(
    slot: &mut Option<FrameCulling>,
    error: &mut Option<String>,
    value: Option<&str>,
) {
    let Some(name) = value.filter(|name| !name.is_empty()) else {
        error.get_or_insert_with(|| "--frame-culling requires a value".to_owned());
        return;
    };
    *slot = known_frame_culling(FrameCulling::from_name(name), name);
}

fn assign_frames(slot: &mut Option<u64>, error: &mut Option<String>, value: Option<&str>) {
    match value.map(str::parse::<u64>) {
        Some(Ok(parsed)) => *slot = Some(parsed),
        Some(Err(_)) | None => {
            error.get_or_insert_with(|| "--frames requires an integer".to_owned());
        }
    }
}

fn keep_first_ao(slot: &mut Result<Option<AoSettings>, NativeAoError>, value: Option<&str>) {
    if slot.is_ok() {
        *slot = parse_ao(value);
    }
}

fn next_option_value<'a>(
    args: &mut std::iter::Peekable<std::slice::Iter<'a, String>>,
) -> Option<&'a str> {
    if args.peek().is_some_and(|value| !value.starts_with('-')) {
        args.next().map(String::as_str)
    } else {
        None
    }
}

fn parse_ao(value: Option<&str>) -> Result<Option<AoSettings>, NativeAoError> {
    let method = match value {
        None => return Err(NativeAoError::MissingValue),
        Some("off") => return Ok(None),
        Some("ssao") => AoMethod::Ssao,
        Some("gtao") => AoMethod::Gtao,
        Some(other) => return Err(NativeAoError::UnknownValue(other.to_owned())),
    };
    let defaults = AoSettings::default();
    Ok(Some(
        AoSettings::new(
            method,
            defaults.radius(),
            defaults.intensity(),
            defaults.bias(),
        )
        .unwrap_or(defaults),
    ))
}

/// The anti-aliasing mode named on the command line (`None` for an
/// unknown name).
fn anti_alias_by_name(name: &str) -> Option<AntiAliasMode> {
    match name {
        "off" => Some(AntiAliasMode::Off),
        "msaa" => Some(AntiAliasMode::Msaa),
        "taa" => Some(AntiAliasMode::Taa),
        "fxaa" => Some(AntiAliasMode::Fxaa),
        "smaa" => Some(AntiAliasMode::Smaa),
        _ => None,
    }
}

/// `mode` as parsed from the `--frame-culling` value `name`; an unknown
/// name warns once on stderr (a typo in a performance flag would otherwise
/// fall back silently) and yields `None`.
fn known_frame_culling(mode: Option<FrameCulling>, name: &str) -> Option<FrameCulling> {
    if mode.is_none() {
        eprintln!(
            "[ornis-runner] unknown --frame-culling value `{name}` (expected off, linear, bvh, \
             or auto); using {} or auto",
            ornis_render::FRAME_CULLING_ENV
        );
    }
    mode
}

/// The thresholds of the `--detail-culling` value `spec`; an unknown
/// spelling warns on stderr and yields `None` (the environment or off).
fn known_detail_culling(spec: &str) -> Option<DetailCulling> {
    let thresholds = DetailCulling::from_spec(spec);
    if thresholds.is_none() {
        eprintln!(
            "[ornis-runner] unknown --detail-culling value `{spec}` (expected off, DIST, or \
             DIST,SIZE); using {} or off",
            ornis_render::DETAIL_CULLING_ENV
        );
    }
    thresholds
}

/// The selection of the `--lod` value `spec`; an unknown spelling warns on
/// stderr and yields `None` (the environment or off).
fn known_lod(spec: &str) -> Option<LodSelection> {
    let selection = LodSelection::from_spec(spec);
    if selection.is_none() {
        eprintln!(
            "[ornis-runner] unknown --lod value `{spec}` (expected off or up to three sizes \
             A,B,C); using {} or off",
            ornis_render::LOD_ENV
        );
    }
    selection
}

/// Whether the culling debug overlay is on: `--cull-debug` in `argv`, else
/// the [`ornis_render::CULL_DEBUG_ENV`] switch `env`.
fn cull_debug_requested(argv: impl IntoIterator<Item = String>, env: bool) -> bool {
    env || argv.into_iter().any(|arg| arg == "--cull-debug")
}

/// Render settings [`GameApp::initialize`] applies to the renderer.
#[derive(Debug, Clone)]
struct RenderOptions {
    /// Anti-aliasing mode of the frame.
    anti_alias: AntiAliasMode,
    /// CPU culling mode of the shared instance batch.
    frame_culling: FrameCulling,
    /// Distance and screen-size culling of the camera view.
    detail_culling: DetailCulling,
    /// Mesh LOD selection of the camera view.
    lod: LodSelection,
    /// Meshlet culling of the shared batch is armed (#385).
    meshlet_culling: bool,
    /// Textured deferred materials are active.
    textured_materials: bool,
    /// Textured forward replaces textured deferred.
    textured_forward: bool,
    /// Screen-space AO for the textured deferred plan.
    ambient_occlusion: Option<AoSettings>,
    /// Video recording options (#493); the path starts one at launch.
    record: RecordOptions,
}

/// Turns a world source into the builder [`run_native`] runs.
pub trait IntoWorldBuild {
    /// Ready world plus the remote-editor entity counter seed.
    fn into_world_build(self) -> BuildWorld;
}

impl<F> IntoWorldBuild for F
where
    F: FnOnce() -> (GameWorld, u32) + 'static,
{
    fn into_world_build(self) -> BuildWorld {
        Box::new(self)
    }
}

impl IntoWorldBuild for GameWorld {
    fn into_world_build(self) -> BuildWorld {
        let count = u32::try_from(self.entity_count()).unwrap_or(u32::MAX);
        Box::new(move || (self, count))
    }
}

/// Window options [`run_native`] accepts.
pub trait IntoNativeOptions {
    /// Resolved native options.
    fn into_native_options(self) -> NativeOptions;
}

impl IntoNativeOptions for NativeOptions {
    fn into_native_options(self) -> NativeOptions {
        self
    }
}

impl IntoNativeOptions for &'static str {
    fn into_native_options(self) -> NativeOptions {
        NativeOptions::from_env(self)
    }
}

/// Runs one [`GameWorld`] in a native window.
///
/// `build` is either a `FnOnce() -> (GameWorld, u32)` or a ready
/// [`GameWorld`]. `options` is [`NativeOptions`] or a title `&'static str`
/// (still reads `--frames` and `--remote-editor` from the environment).
/// The window stays open until close, or until the `--frames` budget
/// runs out.
///
/// # Errors
///
/// When the event loop fails or the selected AO/AA modes are incompatible.
/// GPU initialization failures print to stderr instead.
pub fn run_native(
    build: impl IntoWorldBuild,
    options: impl IntoNativeOptions,
) -> Result<(), Box<dyn std::error::Error>> {
    let options = options.into_native_options();
    if options.show_help {
        println!("{NATIVE_USAGE}");
        return Ok(());
    }
    if let Some(error) = &options.argument_error {
        return Err(error.clone().into());
    }
    validate_textured_options(
        options.textured_materials,
        options.textured_forward,
        options.anti_alias,
    )?;
    if options.textured_forward && !options.textured_materials {
        return Err("textured forward requires textured materials".into());
    }
    let ambient_occlusion = validate_ao_options(&options)?;
    validate_meshlet_culling_options(&options)?;
    let event_loop = EventLoop::new()?;
    let mut app = GameApp {
        context: None,
        remote_editor: None,
        build: Some(build.into_world_build()),
        options,
        ambient_occlusion,
    };
    event_loop.run_app(&mut app)?;
    Ok(())
}

fn validate_ao_options(options: &NativeOptions) -> Result<Option<AoSettings>, NativeAoError> {
    let ao = options.ambient_occlusion.clone()?;
    if ao.is_some()
        && (!options.textured_materials
            || options.textured_forward
            || !matches!(options.anti_alias, AntiAliasMode::Off | AntiAliasMode::Msaa))
    {
        return Err(NativeAoError::RequiresTexturedDeferred);
    }
    Ok(ao)
}

/// `--meshlet-culling` arms an indirect draw, which the native
/// textured hosts reject on every frame (no indirect drawing there):
/// an explicit flag combined with `--textured-materials` or
/// `--textured-forward` is a launch error instead of a window that
/// silently presents nothing. The environment alone
/// (`ORNIS_MESHLET_CULLING=1`) passes: `initialize` warns and ignores
/// it under the textured hosts, so a textured launch keeps working.
fn validate_meshlet_culling_options(options: &NativeOptions) -> Result<(), &'static str> {
    if options.meshlet_culling_explicit && (options.textured_materials || options.textured_forward)
    {
        return Err(
            "--meshlet-culling is not supported by the native textured host (no indirect drawing); drop --textured-materials/--textured-forward or the flag",
        );
    }
    Ok(())
}

fn textured_deferred_plan(
    format: wgpu::TextureFormat,
    size: (u32, u32),
    ao: Option<AoSettings>,
    sample_count: u32,
) -> ornis_render::RenderFrame3D {
    match ao {
        Some(settings) => ornis_render::RenderFrame3D::new_textured_with_ao_samples(
            format,
            size,
            ornis_render::Bloom::Off,
            AoWiring::new(settings),
            sample_count,
        ),
        None => ornis_render::RenderFrame3D::new_textured_samples(
            format,
            size,
            ornis_render::Bloom::Off,
            sample_count,
        ),
    }
}

fn validate_textured_options(
    textured: bool,
    forward: bool,
    aa: AntiAliasMode,
) -> Result<(), &'static str> {
    if !textured {
        return Ok(());
    }
    let allowed = if forward {
        aa == AntiAliasMode::Off
    } else {
        matches!(aa, AntiAliasMode::Off | AntiAliasMode::Msaa)
    };
    if allowed {
        Ok(())
    } else {
        Err("textured materials support --aa off, and deferred also supports msaa")
    }
}

struct GameApp {
    context: Option<GameContext>,
    remote_editor: Option<editor_backend::RemoteEditor>,
    build: Option<BuildWorld>,
    options: NativeOptions,
    ambient_occlusion: Option<AoSettings>,
}

struct GameContext {
    window: winit::window::Window,
    runtime: GameWorld,
    remote_cmd_rx: Receiver<editor_backend::ipc::UiCommand>,
    remote_ev_tx: Sender<editor_backend::ipc::GameEvent>,
    entity_count: u32,
    /// Wall clock of the last presented frame: `render_frame` measures the
    /// real delta against it (clamped, see [`clamp_frame_dt`]).
    last_frame: Instant,
    /// `--frames N` smoke-test budget: `None` runs forever.
    frames_left: Option<u64>,
    /// Debug stats window (`None` unless `--stats`).
    stats: Option<stats::StatsWindow>,
    /// Recording defaults (#493): path starts one, F9 toggles with them.
    record: RecordOptions,
}

/// Pointer scale published to the orbit camera for a window scale factor.
///
/// Native pointer events ([`WindowEvent::CursorMoved`]) arrive in physical
/// pixels, so the camera must divide their deltas by the display scale to
/// rotate at the same speed on 1x and HiDPI screens. The window scale factor
/// is exactly that ratio; the camera itself also treats a degenerate value as
/// `1.0`.
fn pointer_dpr(scale_factor: f64) -> PointerDpr {
    PointerDpr(scale_factor as f32)
}

/// Publishes the measured frame delta to the renderer.
///
/// Auto-exposure consumes it for its EV-per-second smoothing (the adapt pass
/// needs the real delta, or its speed follows the FPS), and the particle pass
/// integrates and spawns with it. Manual exposure simply ignores it. A world
/// without GPU resources (headless tests) is a no-op.
///
/// [`ExposureMode::Auto`]: ornis_render::auto_exposure::ExposureMode::Auto
fn publish_frame_time(runtime: &mut GameWorld, dt_seconds: f32) {
    let Some(frame_state) = runtime
        .engine_mut()
        .world_mut()
        .resources_mut()
        .get_mut::<std::sync::Mutex<ornis_render::gpu_resources::GpuFrameState>>()
    else {
        return;
    };
    frame_state
        .get_mut()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .renderer
        .set_frame_time(dt_seconds);
}

/// Wall-clock seconds since the Unix epoch (0 before it), for auto file names.
fn unix_seconds() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0)
}

/// Default recording file: `ornis-recording-<unix>.mp4` in the working dir.
fn default_recording_path() -> PathBuf {
    PathBuf::from(format!("ornis-recording-{}.mp4", unix_seconds()))
}

/// Starts a video recording into the world's recorder slot (#493).
///
/// The output size defaults to the window size rounded down to even
/// dimensions (H.264 4:2:0); an explicit `--record-size` is used as is.
fn start_recording(runtime: &mut GameWorld, options: &RecordOptions, window: (u32, u32)) {
    let can_capture = runtime
        .engine()
        .world()
        .resources()
        .get::<ornis_render::gpu_resources::GpuSurfaceState>()
        .is_none_or(|state| state.usage.contains(wgpu::TextureUsages::COPY_SRC));
    if !can_capture {
        eprintln!(
            "[recording] the window surface does not support COPY_SRC; recording is unavailable"
        );
        return;
    }
    let path = options.path.clone().unwrap_or_else(default_recording_path);
    let size = options
        .size
        .unwrap_or_else(|| FrameSize::even(window.0, window.1));
    let settings = RecordingSettings::new(path, size, options.fps);
    match VideoRecorder::start(settings) {
        Ok(recorder) => {
            eprintln!(
                "[recording] started {} ({} at {}), F9 stops",
                recorder.settings().path.display(),
                recorder.settings().size,
                recorder.settings().fps,
            );
            runtime
                .engine_mut()
                .world_mut()
                .resources_mut()
                .insert(VideoRecorderSlot(std::sync::Mutex::new(Some(recorder))));
        }
        Err(error) => eprintln!("[recording] cannot start: {error}"),
    }
}

/// Stops the active recording (if any), finalizes the file and prints its
/// summary. Returns the outcome for hosts (and tests) that want it.
fn stop_recording(runtime: &mut GameWorld) -> Option<Result<RecordingSummary, RecordingError>> {
    let slot = runtime
        .engine_mut()
        .world_mut()
        .resources_mut()
        .get_mut::<VideoRecorderSlot>()?;
    let mut guard = slot
        .0
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let mut recorder = guard.take()?;
    let outcome = recorder.stop();
    if let Some(error) = recorder.fatal_error() {
        eprintln!("[recording] capture error: {error}");
    }
    match &outcome {
        Ok(summary) => {
            eprintln!(
                "[recording] saved {} ({} frames, {:.1} s at {})",
                summary.path.display(),
                summary.frames,
                summary.duration_secs(),
                summary.fps,
            );
            let dropped = recorder.dropped_frames();
            if dropped > 0 {
                eprintln!("[recording] dropped {dropped} frame(s): the encoder fell behind");
            }
            let failed = recorder.failed_frames();
            if failed > 0 {
                eprintln!("[recording] {failed} frame(s) failed to read back");
            }
        }
        Err(error) => eprintln!("[recording] failed to finish: {error}"),
    }
    Some(outcome)
}

/// F9: starts a recording with `record`, or stops the active one.
fn toggle_recording(runtime: &mut GameWorld, record: &RecordOptions, window: (u32, u32)) {
    let active = runtime
        .engine()
        .world()
        .resources()
        .get::<VideoRecorderSlot>()
        .is_some_and(|slot| {
            slot.0
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .is_some()
        });
    if active {
        let _ = stop_recording(runtime);
    } else {
        start_recording(runtime, record, window);
    }
}

impl GameApp {
    fn context(&mut self) -> Option<&mut GameContext> {
        self.context.as_mut()
    }

    #[allow(clippy::too_many_arguments, clippy::too_many_lines)]
    fn initialize(
        event_loop: &ActiveEventLoop,
        remote_cmd_rx: Receiver<editor_backend::ipc::UiCommand>,
        remote_ev_tx: Sender<editor_backend::ipc::GameEvent>,
        build: BuildWorld,
        title: String,
        frames: Option<u64>,
        render: RenderOptions,
    ) -> Result<GameContext, String> {
        let RenderOptions {
            anti_alias,
            frame_culling,
            detail_culling,
            lod,
            meshlet_culling,
            textured_materials,
            textured_forward,
            ambient_occlusion,
            record,
        } = render;
        let window_attrs = WindowAttributes::default()
            .with_title(title)
            .with_inner_size(PhysicalSize::new(WINDOW_WIDTH, WINDOW_HEIGHT));
        let window = event_loop
            .create_window(window_attrs)
            .map_err(|e| format!("window creation: {e}"))?;

        let size = window.inner_size();
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            flags: wgpu::InstanceFlags::empty(),
            memory_budget_thresholds: Default::default(),
            backend_options: Default::default(),
            display: None,
        });

        // SAFETY: `event_loop` and `window` are live for this call; the
        // target only borrows them to build the platform handle.
        let surface_target =
            unsafe { wgpu::SurfaceTargetUnsafe::from_display_and_window(event_loop, &window) }
                .map_err(|e| format!("surface target: {e}"))?;
        // SAFETY: the `window` and the created surface are both stored in
        // the returned `GameContext` and live until app teardown — surface
        // use ends when the event loop exits, before either is dropped.
        let surface: wgpu::Surface<'static> = unsafe {
            instance
                .create_surface_unsafe(surface_target)
                .map_err(|e| format!("surface creation: {e}"))?
        };

        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            force_fallback_adapter: false,
            compatible_surface: Some(&surface),
            apply_limit_buckets: false,
        }))
        .map_err(|_| "no adapter found".to_string())?;

        let mut limits = adapter.limits();
        limits.max_storage_buffers_per_shader_stage = MAX_STORAGE_BUFFERS_PER_STAGE;
        // Texture compression and the one-call meshlet draw, where offered.
        let available = adapter.features();
        let required_features =
            ornis_render::texture_upload::texture_compression_features(available)
                | (available & ornis_render::meshlet_cull::MESHLET_DRAW_FEATURES);
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("ornis device"),
            default_queue: wgpu::QueueDescriptor { label: None },
            required_features,
            required_limits: limits,
            memory_hints: wgpu::MemoryHints::Performance,
            experimental_features: wgpu::ExperimentalFeatures::disabled(),
            trace: wgpu::Trace::Off,
        }))
        .map_err(|e| format!("device request: {e}"))?;

        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps
            .formats
            .iter()
            .copied()
            .find(|f| {
                matches!(
                    f,
                    wgpu::TextureFormat::Rgba8UnormSrgb | wgpu::TextureFormat::Bgra8UnormSrgb
                )
            })
            .unwrap_or_else(|| {
                surface_caps
                    .formats
                    .first()
                    .copied()
                    .unwrap_or(wgpu::TextureFormat::Rgba8UnormSrgb)
            });
        // RENDER_ATTACHMENT always; COPY_SRC only where the platform offers
        // it, so the video recorder (#493) can read the final image back and
        // surfaces without the usage still configure.
        let surface_usage = ornis_render::render_backend::surface_usage(surface_caps.usages);

        let surface_config = wgpu::SurfaceConfiguration {
            usage: surface_usage,
            format: surface_format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: ornis_render::surface_present_mode(),
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            color_space: wgpu::SurfaceColorSpace::Auto,
        };

        // Initial configure: without it the first acquire hits a
        // validation error instead of the Outdated/Lost recovery path.
        surface.configure(&device, &surface_config);

        // Negotiated MSAA: 4x when the adapter supports every multisampled
        // format plus resolves (else the documented 1x fallback — never a
        // panic). Plan and renderer share the count: the pool holds the
        // multisampled targets, the renderer the single-sample resolves.
        // The software anti-aliasing modes replace the hardware one, so
        // they run single-sample (their plans are single-sample too).
        let sample_count = match anti_alias {
            AntiAliasMode::Msaa => {
                ornis_render::negotiate_sample_count(&adapter, ornis_render::MSAA_SAMPLE_COUNT)
            }
            AntiAliasMode::Off | AntiAliasMode::Taa | AntiAliasMode::Fxaa | AntiAliasMode::Smaa => {
                ornis_render::SINGLE_SAMPLE_COUNT
            }
        };
        let mut renderer3d = ornis_render::Renderer3D::new(&device, &surface_config, sample_count);
        renderer3d.set_anti_alias(anti_alias);
        renderer3d.set_frame_culling(frame_culling);
        renderer3d.set_detail_culling(detail_culling);
        renderer3d.set_lod_selection(lod);
        renderer3d.set_cull_debug(cull_debug_requested(
            std::env::args(),
            ornis_render::cull_debug_from_env(),
        ));
        let frame3d = if textured_materials {
            if textured_forward {
                renderer3d.ensure_textured_forward(&device, &queue);
                ornis_render::RenderFrame3D::new_textured_forward(
                    surface_format,
                    (surface_config.width, surface_config.height),
                    ornis_render::Bloom::Off,
                )
            } else {
                renderer3d.ensure_textured_gbuffer(&device, &queue);
                textured_deferred_plan(
                    surface_format,
                    (surface_config.width, surface_config.height),
                    ambient_occlusion,
                    sample_count,
                )
            }
        } else if anti_alias.is_enabled() {
            ornis_render::RenderFrame3D::new_with_aa(
                surface_format,
                (surface_config.width, surface_config.height),
                ornis_render::Technique::Hybrid,
                ornis_render::Bloom::Off,
                ornis_render::AaWiring::new(anti_alias),
            )
        } else {
            ornis_render::RenderFrame3D::new_with_aa_samples(
                surface_format,
                (surface_config.width, surface_config.height),
                ornis_render::Technique::Hybrid,
                ornis_render::Bloom::Off,
                ornis_render::AaWiring::new(anti_alias),
                sample_count,
            )
        };
        // #126: the shared sphere carries its coarser levels; level 0 is
        // the sphere drawn while LOD selection is off.
        let sphere_mesh = ornis_render::create_sphere_lods(
            &device,
            1.0,
            &ornis_render::sphere_lod_chain((DEFAULT_SPHERE_SEGMENTS, DEFAULT_SPHERE_RINGS)),
        );
        // The textured hosts reject an armed indirect draw on every
        // frame, so the culling is never armed under them: an
        // explicit flag was already refused at launch
        // (`validate_meshlet_culling_options`); reaching here with
        // both on means the environment asked — warn and ignore it
        // instead of arming a draw the host cannot present.
        if meshlet_culling && textured_materials {
            eprintln!(
                "meshlet culling: ignored — the native textured host does not support indirect drawing"
            );
        } else if meshlet_culling
            && !renderer3d.arm_sphere_meshlet_culling(
                &device,
                &sphere_mesh,
                1.0,
                DEFAULT_SPHERE_SEGMENTS,
                DEFAULT_SPHERE_RINGS,
            )
        {
            eprintln!("meshlet culling: the sphere DAG was refused; drawing instances");
        }

        let (mut runtime, entity_count) = build();
        // Native pointer deltas are physical pixels: publish the window scale
        // so the orbit camera rotates at the same speed on HiDPI and 1x
        // displays (refreshed on `ScaleFactorChanged`).
        runtime
            .engine_mut()
            .world_mut()
            .resources_mut()
            .insert(pointer_dpr(window.scale_factor()));
        // S7: GPU state lives as Engine resources, RenderSubmit/RenderPresent run in schedule.
        {
            use ornis_render::gpu_resources::{
                GpuFrameState, GpuMesh, GpuSurfaceState, install_gpu_resources,
            };
            install_gpu_resources(
                runtime.engine_mut(),
                device.clone(),
                queue.clone(),
                surface,
                GpuSurfaceState {
                    size: (surface_config.width, surface_config.height),
                    format: surface_format,
                    usage: surface_usage,
                },
                GpuFrameState {
                    renderer: renderer3d,
                    frame3d,
                },
                GpuMesh {
                    mesh: sphere_mesh,
                    params: (DEFAULT_SPHERE_SEGMENTS, DEFAULT_SPHERE_RINGS),
                },
            );
            if textured_materials {
                ornis_render::gpu_resources::install_textured_materials(runtime.engine_mut());
            }
        }

        // #493: `--record PATH` starts recording before the first presented
        // frame; the surface was configured with `COPY_SRC` above.
        if record.path.is_some() {
            start_recording(
                &mut runtime,
                &record,
                (surface_config.width, surface_config.height),
            );
        }

        Ok(GameContext {
            window,
            runtime,
            remote_cmd_rx,
            remote_ev_tx,
            entity_count,
            last_frame: Instant::now(),
            frames_left: frames,
            stats: None,
            record,
        })
    }

    fn render_frame(ctx: &mut GameContext) {
        // S7 step 2: the whole GPU frame (upload + acquire → record → submit → present)
        // runs in Engine::schedule as RenderSubmit/RenderPresent. Only the
        // frame stays here (fixed + variable schedules + CPU extraction); the Present
        // system acquires via surface.get_current_texture and renders via frame3d itself.
        //
        // Vsync is ON by default: the surface is configured with
        // `ornis_render::surface_present_mode()` (`AutoVsync`; see
        // `initialize` and the `Resized` handler), and `ORNIS_NO_VSYNC=1`
        // switches to unthrottled `AutoNoVsync`. Either way the wall-clock
        // interval can vary with load (missed vblanks, uncapped mode). The simulation therefore measures the
        // real delta since the last frame (clamped against hitches by
        // `clamp_frame_dt`, at most ~6 fixed steps) instead of assuming
        // 1/60 s — sim speed is independent of FPS; the engine's bounded
        // fixed accumulator absorbs the residual jitter.
        let elapsed = ctx.last_frame.elapsed();
        ctx.last_frame = Instant::now();
        let delta = clamp_frame_dt(elapsed);
        // Auto exposure adapts in EV per second: hand it the same measured,
        // clamped delta the simulation gets (manual mode ignores it).
        publish_frame_time(&mut ctx.runtime, delta.get());
        let Some(stats) = ctx.stats.as_mut() else {
            ctx.runtime.frame_secs(delta);
            return;
        };
        let work = Instant::now();
        ctx.runtime.frame_secs(delta);
        let work = work.elapsed();
        let stages = ctx.runtime.engine_mut().take_stage_timings();
        let cull = stats::CullSnapshot::of_engine(ctx.runtime.engine());
        stats.on_frame((elapsed, work), &stages, cull);
    }
}

/// Default procedural sphere resolution (matches the showcase): sector count.
const DEFAULT_SPHERE_SEGMENTS: u32 = 32;
/// Default procedural sphere resolution (matches the showcase): stack count.
const DEFAULT_SPHERE_RINGS: u32 = 24;

impl GameApp {
    fn update_input(ctx: &mut GameContext, update: impl FnOnce(&mut InputState)) {
        let resources = ctx.runtime.engine_mut().world_mut().resources_mut();
        if resources.get_mut::<InputState>().is_none() {
            resources.insert(InputState::default());
        }
        if let Some(input) = resources.get_mut::<InputState>() {
            update(input);
        }
    }

    fn process_remote_commands(ctx: &mut GameContext) {
        use editor_backend::ipc::{GameEvent, UiCommand};
        while let Ok(command) = ctx.remote_cmd_rx.try_recv() {
            // Browser input channel (WS bidirectionally + POST /api/input):
            // replace authoritative InputState in the unified World (single
            // World/Engine/Schedule, no polling / scene.ron fallback). The
            // unwrap path handles WithRequestId(Input) for completeness even
            // though the transport never wraps input.
            let input = match &command {
                UiCommand::Input { input } => Some(input.clone()),
                UiCommand::WithRequestId { command, .. } => match &**command {
                    UiCommand::Input { input } => Some(input.clone()),
                    _ => None,
                },
                _ => None,
            };
            if let Some(input) = input {
                Self::apply_browser_input(ctx, &input);
                continue;
            }
            let (request_id, command) = match command {
                UiCommand::WithRequestId {
                    request_id,
                    command,
                } => (Some(request_id), *command),
                command => (None, command),
            };
            let success = Self::execute_native_command(ctx, &command);
            if let Some(request_id) = request_id {
                ctx.remote_ev_tx
                    .send(GameEvent::CommandCompleted {
                        request_id,
                        command: Self::command_name(&command),
                        success,
                        error: (!success).then_some("native showcase command is a stub".into()),
                    })
                    .ok();
            }
        }
    }

    fn execute_native_command(
        ctx: &mut GameContext,
        command: &editor_backend::ipc::UiCommand,
    ) -> bool {
        use editor_backend::ipc::UiCommand;
        let UiCommand::Custom {
            cmd_type,
            json_data: _,
        } = command
        else {
            return false;
        };
        match cmd_type.as_str() {
            "create_entity" => {
                ctx.entity_count += 1;
                let id = ctx.entity_count;
                ctx.remote_ev_tx
                    .send(editor_backend::ipc::GameEvent::CustomEvent {
                        cmd_type: "entity_created".into(),
                        json_data: format!(r#"{{"entity_id":{id}}}"#),
                    })
                    .ok();
                true
            }
            "list_entities" => {
                ctx.remote_ev_tx
                    .send(editor_backend::ipc::GameEvent::CustomEvent {
                        cmd_type: "entity_list".into(),
                        json_data: format!(r#"{{"count":{}}}"#, ctx.entity_count),
                    })
                    .ok();
                true
            }
            _ => false,
        }
    }

    fn command_name(
        command: &editor_backend::ipc::UiCommand,
    ) -> editor_backend::ipc::EditorCommand {
        use editor_backend::ipc::EditorCommand;
        use editor_backend::ipc::UiCommand;
        match command {
            UiCommand::CreateEntity => EditorCommand::CreateEntity,
            UiCommand::DestroyEntity { .. } => EditorCommand::DestroyEntity,
            UiCommand::SetComponent { .. } => EditorCommand::SetComponent,
            UiCommand::SetField { .. } => EditorCommand::SetField,
            UiCommand::Select { .. } => EditorCommand::Select,
            UiCommand::Custom { cmd_type, .. } => cmd_type.clone(),
            UiCommand::Input { .. } => EditorCommand::Input,
            UiCommand::WithRequestId { command, .. } => Self::command_name(command),
        }
    }

    fn apply_browser_input(ctx: &mut GameContext, input: &editor_backend::BrowserInput) {
        let world = ctx.runtime.engine_mut().world_mut();
        let state = world.resources_mut().get_mut::<InputState>();
        // Always ensure the resource exists even if never initialized elsewhere.
        let state = if let Some(s) = state {
            s
        } else {
            world.resources_mut().insert(InputState::default());
            let Some(s) = world.resources_mut().get_mut::<InputState>() else {
                return;
            };
            s
        };
        state.apply_snapshot(
            &input.pressed_keys,
            &input.pressed_mouse_buttons,
            input.pointer_position,
            input.pointer_delta,
            input.wheel_delta,
        );
    }
}

impl ApplicationHandler for GameApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let (cmd_tx, cmd_rx) = crossbeam_channel::unbounded();
            let (ev_tx, ev_rx) = crossbeam_channel::unbounded();
            // The remote editor server is a dev-tool: opt-in in native
            // mode; when off, the channels simply idle (`process_remote_commands`
            // polls an empty/disconnected receiver, sends are `.ok()`-dropped).
            if self.options.remote_editor {
                self.remote_editor = Some(editor_backend::RemoteEditor::start(
                    EDITOR_HTTP_PORT,
                    cmd_tx,
                    ev_rx,
                ));
            }
            let build = self.build.take();
            let options_title = self.options.title.clone();
            let options_frames = self.options.frames;
            let options_render = RenderOptions {
                anti_alias: self.options.anti_alias,
                frame_culling: self.options.frame_culling,
                detail_culling: self.options.detail_culling,
                lod: self.options.lod,
                meshlet_culling: self.options.meshlet_culling,
                textured_materials: self.options.textured_materials,
                textured_forward: self.options.textured_forward,
                ambient_occlusion: self.ambient_occlusion,
                record: self.options.record.clone(),
            };
            match build {
                Some(build) => match Self::initialize(
                    event_loop,
                    cmd_rx,
                    ev_tx,
                    build,
                    options_title,
                    options_frames,
                    options_render,
                ) {
                    Ok(mut ctx) => {
                        // Opt-in stats window; a failure only logs (the
                        // game keeps running without stats).
                        match self
                            .options
                            .stats
                            .then(|| stats::StatsWindow::open(event_loop))
                        {
                            Some(Ok(window)) => {
                                ctx.runtime.engine_mut().set_stage_timing(true);
                                ctx.stats = Some(window);
                            }
                            Some(Err(e)) => eprintln!("ornis: stats window: {e}"),
                            None => {}
                        }
                        self.context = Some(ctx);
                    }
                    Err(e) => {
                        eprintln!("ornis: failed to initialize: {e}");
                    }
                },
                None => eprintln!("ornis: resumed without a world builder"),
            }
        }));
        if let Err(e) = result {
            let msg = if let Some(s) = e.downcast_ref::<&str>() {
                s.to_string()
            } else if let Some(s) = e.downcast_ref::<String>() {
                s.clone()
            } else {
                "unknown cause".to_string()
            };
            eprintln!("ornis: initialization panicked: {msg}");
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        let ctx = self.context();
        let Some(ctx) = ctx else { return };
        // Stats window: closing it drops only the stats (timers off), a
        // resize reconfigures its surface; nothing reaches the game.
        if let Some(stats) = ctx.stats.as_mut().filter(|s| s.id() == window_id) {
            match event {
                WindowEvent::CloseRequested => {
                    ctx.stats = None;
                    ctx.runtime.engine_mut().set_stage_timing(false);
                }
                WindowEvent::Resized(size) => stats.resize(size),
                _ => {}
            }
            return;
        }
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {
                Self::render_frame(ctx);
            }
            WindowEvent::Resized(size) => {
                let (w, h) = (size.width.max(1), size.height.max(1));
                // Sync the ECS resources with the new size — reconfigure the
                // Surface (held in a resource) and update GpuFrameState.
                let device = ctx
                    .runtime
                    .engine()
                    .world()
                    .resources()
                    .get::<ornis_render::gpu_resources::GpuDevice>()
                    .map(|d| d.0.clone());
                if let Some(state) = ctx
                    .runtime
                    .engine_mut()
                    .world_mut()
                    .resources_mut()
                    .get_mut::<ornis_render::gpu_resources::GpuSurfaceState>()
                {
                    state.size = (w, h);
                }
                if let (Some(device), Some(surface)) = (
                    device,
                    ctx.runtime
                        .engine()
                        .world()
                        .resources()
                        .get::<ornis_render::gpu_resources::GpuSurface>(),
                ) {
                    let guard = surface.0.lock().unwrap_or_else(|e| e.into_inner());
                    // Take the format and usage from the updated GpuSurfaceState.
                    let (format, usage) = ctx
                        .runtime
                        .engine()
                        .world()
                        .resources()
                        .get::<ornis_render::gpu_resources::GpuSurfaceState>()
                        .map(|s| (s.format, s.usage))
                        .unwrap_or((
                            wgpu::TextureFormat::Bgra8UnormSrgb,
                            wgpu::TextureUsages::RENDER_ATTACHMENT,
                        ));
                    guard.configure(
                        &device,
                        &wgpu::SurfaceConfiguration {
                            usage,
                            format,
                            width: w,
                            height: h,
                            present_mode: ornis_render::surface_present_mode(),
                            alpha_mode: wgpu::CompositeAlphaMode::Auto,
                            view_formats: vec![],
                            desired_maximum_frame_latency: 2,
                            color_space: wgpu::SurfaceColorSpace::Auto,
                        },
                    );
                }
                if let (Some(fs), Some(dev)) = (
                    ctx.runtime
                        .engine()
                        .world()
                        .resources()
                        .get::<std::sync::Mutex<ornis_render::gpu_resources::GpuFrameState>>(),
                    ctx.runtime
                        .engine()
                        .world()
                        .resources()
                        .get::<ornis_render::gpu_resources::GpuDevice>(),
                ) {
                    let mut fs = fs.lock().unwrap_or_else(|e| e.into_inner());
                    fs.renderer.resize(&dev.0, w, h);
                    fs.frame3d.set_surface_size(w, h);
                }
                ctx.window.request_redraw();
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let pressed = matches!(event.state, ElementState::Pressed);
                if pressed
                    && !event.repeat
                    && event.physical_key == PhysicalKey::Code(winit::keyboard::KeyCode::F9)
                {
                    let size = ctx.window.inner_size();
                    // F9 recordings never overwrite the launch file: they
                    // get a timestamped name even after `--record PATH`.
                    let mut options = ctx.record.clone();
                    options.path = None;
                    toggle_recording(&mut ctx.runtime, &options, (size.width, size.height));
                }
                if let PhysicalKey::Code(code) = event.physical_key {
                    Self::update_input(ctx, |input| input.set_key(code as u32, pressed));
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let code = match button {
                    MouseButton::Left => 0,
                    MouseButton::Right => 1,
                    MouseButton::Middle => 2,
                    MouseButton::Back => MOUSE_BACK,
                    MouseButton::Forward => MOUSE_FORWARD,
                    MouseButton::Other(code) => code.min(u16::from(u8::MAX)) as u8,
                };
                let pressed = matches!(state, ElementState::Pressed);
                Self::update_input(ctx, |input| {
                    if pressed {
                        input.clear_frame_transients();
                    }
                    input.set_mouse_button(code, pressed);
                });
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                // Pointer deltas stay physical pixels; only the divisor moves.
                ctx.runtime
                    .engine_mut()
                    .world_mut()
                    .resources_mut()
                    .insert(pointer_dpr(scale_factor));
            }
            WindowEvent::CursorMoved { position, .. } => {
                Self::update_input(ctx, |input| {
                    input.set_pointer_position([position.x as f32, position.y as f32]);
                });
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let amount = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(position) => {
                        position.y as f32 / WHEEL_PIXELS_PER_LINE
                    }
                };
                Self::update_input(ctx, |input| input.add_wheel_delta(amount));
            }
            WindowEvent::Focused(false) => {
                Self::update_input(ctx, InputState::clear_all);
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(ctx) = &mut self.context {
            Self::process_remote_commands(ctx);
            if let Some(left) = ctx.frames_left.as_mut() {
                if *left == 0 {
                    event_loop.exit();
                    return;
                }
                *left -= 1;
            }
            ctx.window.request_redraw();
        }
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        // Finalize an active recording before the GPU state goes away.
        if let Some(ctx) = self.context.as_mut() {
            stop_recording(&mut ctx.runtime);
        }
        self.context = None;
    }
}

#[cfg(test)]
mod tests {
    use super::{
        AntiAliasMode, AoMethod, AoSettings, DetailCulling, FrameCulling, LodSelection,
        NATIVE_USAGE, NativeAoError, NativeOptions, RecordOptions, VideoRecorderSlot,
        anti_alias_by_name, cull_debug_requested, default_recording_path, known_detail_culling,
        known_frame_culling, known_lod, pointer_dpr, publish_frame_time, start_recording,
        stop_recording, textured_deferred_plan, toggle_recording, unix_seconds,
        validate_ao_options, validate_meshlet_culling_options, validate_textured_options,
    };

    fn options(args: &[&str]) -> NativeOptions {
        let args: Vec<String> = args.iter().map(|arg| (*arg).into()).collect();
        NativeOptions::from_args("test", &args, None)
    }

    #[test]
    fn meshlet_culling_flag_opts_in() {
        assert!(options(&["--meshlet-culling"]).meshlet_culling);
        assert!(options(&["--meshlet-culling"]).meshlet_culling_explicit);
        assert!(!options(&[]).meshlet_culling_explicit);
    }

    #[test]
    fn explicit_meshlet_culling_rejects_the_textured_host() {
        // The textured hosts reject an armed indirect draw per frame,
        // so the explicit flag with them fails launch validation
        // instead of presenting nothing.
        for args in [
            &["--meshlet-culling", "--textured-materials"][..],
            &["--meshlet-culling", "--textured-forward"][..],
        ] {
            assert!(
                validate_meshlet_culling_options(&options(args)).is_err(),
                "{args:?} must be refused"
            );
        }
        // The environment alone (culling on, flag absent) must not
        // break a textured launch: validation passes and `initialize`
        // warns and ignores it.
        let mut env_only = options(&["--textured-materials"]);
        env_only.meshlet_culling = true;
        assert!(validate_meshlet_culling_options(&env_only).is_ok());
        // The plain host arms from either source.
        assert!(validate_meshlet_culling_options(&options(&["--meshlet-culling"])).is_ok());
        assert!(validate_meshlet_culling_options(&options(&[])).is_ok());
    }

    #[test]
    fn ao_cli_does_not_silently_drop_requested_modes() {
        let default = options(&[]);
        assert_eq!(default.ambient_occlusion, Ok(None));
        for (name, method) in [("ssao", AoMethod::Ssao), ("gtao", AoMethod::Gtao)] {
            let selected = options(&["--textured-materials", "--aa", "off", "--ao", name]);
            assert_eq!(
                validate_ao_options(&selected).unwrap().unwrap().method(),
                method
            );
            assert_eq!(
                validate_ao_options(&options(&["--ao", name])),
                Err(NativeAoError::RequiresTexturedDeferred)
            );
            assert_eq!(
                validate_ao_options(&options(&[
                    "--textured-forward",
                    "--aa",
                    "off",
                    "--ao",
                    name
                ])),
                Err(NativeAoError::RequiresTexturedDeferred)
            );
            assert_eq!(
                validate_ao_options(&options(&["--textured-materials", "--ao", name]))
                    .unwrap()
                    .unwrap()
                    .method(),
                method,
                "the default MSAA mode keeps screen-space AO"
            );
            assert_eq!(
                validate_ao_options(&options(&[
                    "--textured-materials",
                    "--aa",
                    "taa",
                    "--ao",
                    name
                ])),
                Err(NativeAoError::RequiresTexturedDeferred)
            );
        }
        assert_eq!(validate_ao_options(&options(&["--ao", "off"])), Ok(None));
        assert_eq!(
            validate_ao_options(&options(&["--ao"])),
            Err(NativeAoError::MissingValue)
        );
        assert_eq!(
            validate_ao_options(&options(&["--ao", "--aa", "off"])),
            Err(NativeAoError::MissingValue)
        );
        assert_eq!(
            options(&["--aa", "--ao", "ssao"])
                .ambient_occlusion
                .unwrap()
                .unwrap()
                .method(),
            AoMethod::Ssao
        );
        assert_eq!(
            options(&["--frames", "--ao=gtao"])
                .ambient_occlusion
                .unwrap()
                .unwrap()
                .method(),
            AoMethod::Gtao
        );
        assert_eq!(
            validate_ao_options(&options(&["--ao="])),
            Err(NativeAoError::MissingValue)
        );
        assert_eq!(
            validate_ao_options(&options(&["--ao", "bad", "--ao", "off"])),
            Err(NativeAoError::UnknownValue("bad".into()))
        );
        assert!(options(&["--help"]).show_help);
        let equal = options(&["--textured-forward", "--aa=off", "--frames=3"]);
        assert_eq!(equal.anti_alias, AntiAliasMode::Off);
        assert_eq!(equal.frames, Some(3));
        assert!(equal.argument_error.is_none());
        assert!(
            options(&["--aa", "nope"])
                .argument_error
                .unwrap()
                .contains("unknown --aa mode")
        );
        assert!(
            options(&["--aa"])
                .argument_error
                .unwrap()
                .contains("requires a value")
        );
        assert!(
            options(&["--frame-culling"])
                .argument_error
                .unwrap()
                .contains("requires a value")
        );
        assert!(
            options(&["--frame-culling="])
                .argument_error
                .unwrap()
                .contains("requires a value")
        );
        assert_eq!(
            options(&["--frame-culling=off"]).frame_culling,
            FrameCulling::Off
        );
        assert!(options(&["--frames", "nope"]).argument_error.is_some());
        assert_eq!(
            options(&["--textured-forward"]).anti_alias,
            AntiAliasMode::Off
        );
        assert!(NATIVE_USAGE.contains("--ao off|ssao|gtao"));
    }

    #[test]
    fn native_deferred_plan_keeps_screen_ao_wiring() {
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let mut plain = textured_deferred_plan(format, (64, 64), None, 1);
        assert!(!plain.layout_dump().contains("ao_raw"));
        for method in [AoMethod::Ssao, AoMethod::Gtao] {
            let settings = AoSettings::new(method, 0.75, 0.4, 0.02).unwrap();
            let mut selected = textured_deferred_plan(format, (64, 64), Some(settings), 1);
            let layout = selected.layout_dump();
            assert!(layout.contains("ao_raw"), "{method:?}: {layout}");
            assert!(layout.contains("ao_blur"), "{method:?}: {layout}");
        }
    }

    #[test]
    fn native_entry_rejects_bad_ao_before_opening_a_window() {
        let never_build = || -> (ornis_app::GameWorld, u32) { panic!("world must not be built") };
        for args in [
            vec!["--ao", "ssao", "--aa", "off"],
            vec!["--textured-forward", "--aa", "off", "--ao", "gtao"],
            vec!["--textured-materials", "--aa", "off", "--ao", "invalid"],
        ] {
            assert!(
                super::run_native(never_build, options(&args)).is_err(),
                "{args:?}"
            );
        }
        assert!(super::run_native(never_build, options(&["--help"])).is_ok());
    }

    #[test]
    fn textured_mode_accepts_msaa_only_for_deferred() {
        for aa in [AntiAliasMode::Taa, AntiAliasMode::Fxaa, AntiAliasMode::Smaa] {
            assert!(validate_textured_options(true, false, aa).is_err());
            assert!(validate_textured_options(false, false, aa).is_ok());
        }
        assert!(validate_textured_options(true, false, AntiAliasMode::Off).is_ok());
        assert!(validate_textured_options(true, false, AntiAliasMode::Msaa).is_ok());
        assert!(validate_textured_options(true, true, AntiAliasMode::Off).is_ok());
        assert!(validate_textured_options(true, true, AntiAliasMode::Msaa).is_err());
    }

    #[test]
    fn native_cli_recognizes_every_anti_alias_mode() {
        for (name, expected) in [
            ("off", AntiAliasMode::Off),
            ("msaa", AntiAliasMode::Msaa),
            ("taa", AntiAliasMode::Taa),
            ("fxaa", AntiAliasMode::Fxaa),
            ("smaa", AntiAliasMode::Smaa),
        ] {
            assert_eq!(anti_alias_by_name(name), Some(expected));
        }
        assert_eq!(anti_alias_by_name("unknown"), None);
    }

    #[test]
    fn publish_frame_time_without_gpu_resources_is_a_noop() {
        // A world that never installed the renderer (headless/editor-only)
        // must not panic on the per-frame hook; with GPU resources the
        // renderer's own test pins the Auto gate and the stored delta.
        let mut world = ornis_app::GameWorld::new();
        publish_frame_time(&mut world, 1.0 / 30.0);
    }

    #[test]
    fn native_cli_keeps_known_frame_culling_and_rejects_typos() {
        let known = known_frame_culling(FrameCulling::from_name("bvh"), "bvh");
        assert_eq!(known, Some(FrameCulling::Bvh));
        let typo = known_frame_culling(FrameCulling::from_name("bvhh"), "bvhh");
        assert_eq!(typo, None, "a typo falls back after the warning");
    }

    #[test]
    fn native_cli_reads_the_cull_debug_switch() {
        let argv = |args: &[&str]| args.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>();
        assert!(cull_debug_requested(argv(&["app", "--cull-debug"]), false));
        assert!(cull_debug_requested(argv(&["app"]), true));
        assert!(!cull_debug_requested(argv(&["app", "--stats"]), false));
    }

    #[test]
    fn native_cli_reads_detail_culling_and_rejects_typos() {
        let parsed = options(&["--detail-culling", "300,0.004"]).detail_culling;
        assert_eq!(
            parsed,
            DetailCulling::from_spec("300,0.004").unwrap_or_default()
        );
        assert!(!parsed.is_off());
        assert_eq!(known_detail_culling("off"), Some(DetailCulling::OFF));
        assert_eq!(known_detail_culling("far"), None, "a typo falls back");
    }

    #[test]
    fn native_cli_reads_the_lod_selection_and_rejects_typos() {
        let parsed = options(&["--lod", "0.1,0.04"]).lod;
        assert_eq!(
            parsed,
            LodSelection::from_spec("0.1,0.04").unwrap_or_default()
        );
        assert!(!parsed.is_off());
        assert_eq!(known_lod("off"), Some(LodSelection::OFF));
        assert_eq!(known_lod("near"), None, "a typo falls back");
    }

    #[test]
    fn record_cli_parses_path_rate_and_size() {
        assert_eq!(options(&[]).record, RecordOptions::default());
        let parsed = options(&[
            "--record",
            "clip.mp4",
            "--record-fps",
            "60",
            "--record-size",
            "1280x720",
        ]);
        assert_eq!(
            parsed.record,
            RecordOptions {
                path: Some(std::path::PathBuf::from("clip.mp4")),
                fps: ornis_render::FrameRate::new(60).expect("non-zero"),
                size: Some(ornis_render::FrameSize::new(1280, 720).expect("non-zero")),
            }
        );
        let equals = options(&[
            "--record=clip.mp4",
            "--record-fps=24",
            "--record-size=640x480",
        ]);
        assert_eq!(
            equals.record.path,
            Some(std::path::PathBuf::from("clip.mp4"))
        );
        assert_eq!(equals.record.fps.get(), 24);
        assert_eq!(equals.record.size.map(|size| size.width()), Some(640));
    }

    #[test]
    fn record_cli_rejects_bad_values() {
        let cases: [&[&str]; 5] = [
            &["--record-fps", "0"],
            &["--record-fps", "fast"],
            &["--record-size", "1280"],
            &["--record-size", "0x720"],
            &["--record"],
        ];
        for args in cases {
            let parsed = options(args);
            assert!(parsed.argument_error.is_some(), "{args:?}");
        }
    }

    /// The same drag measured in CSS pixels rotates the orbit camera by the
    /// same angle on a 1x and a 2x display. `CursorMoved` keeps delivering
    /// physical pixels, so the runner publishes the window scale factor as
    /// `PointerDpr` and the camera divides by it: 80 device px at 2x must
    /// match 40 device px at 1x. Without the published scale the 2x drag
    /// would rotate twice as far and the eye positions would differ.
    #[test]
    fn orbit_speed_is_independent_of_display_scale() {
        let eye_after_drag = |scale_factor: f64, device_dx: f32| {
            let mut engine = ornis_core::Engine::new();
            ornis_render::install_orbit_camera(
                &mut engine,
                ornis_render::OrbitCamera::looking_at(
                    glam::Vec3::new(0.0, 0.0, 5.0),
                    glam::Vec3::ZERO,
                ),
            );
            engine
                .world_mut()
                .resources_mut()
                .insert(pointer_dpr(scale_factor));
            {
                let input = engine
                    .world_mut()
                    .resources_mut()
                    .get_mut::<ornis_core::InputState>()
                    .expect("engine input resource");
                input.set_mouse_button(0, true);
                input.set_pointer_anchor([0.0, 0.0]);
                input.set_pointer_position([device_dx, 0.0]);
            }
            engine.run_frame(0.0);
            ornis_render::read_orbit_camera(&engine)
                .expect("camera resource")
                .position()
        };

        let one_x = eye_after_drag(1.0, 40.0);
        let two_x = eye_after_drag(2.0, 80.0);
        assert_ne!(one_x, eye_after_drag(1.0, 0.0), "the drag must rotate");
        assert!(
            (one_x - two_x).length() < 1e-5,
            "40 CSS px at 1x put the eye at {one_x}, the same drag at 2x at {two_x}"
        );
    }

    /// Recording file removed when the test ends.
    struct TempVideo(std::path::PathBuf);

    impl Drop for TempVideo {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    /// A fast-rate recording into a per-test temp file.
    fn record_options(name: &str) -> (TempVideo, RecordOptions) {
        let file = TempVideo(
            std::env::temp_dir().join(format!("ornis-runner-{name}-{}.mp4", std::process::id())),
        );
        let options = RecordOptions {
            path: Some(file.0.clone()),
            // 500 fps: every millisecond of the synthetic frames is a new
            // tick, so three pushed frames become three output frames.
            fps: ornis_render::FrameRate::new(500).expect("non-zero"),
            size: Some(ornis_render::FrameSize::even(64, 48)),
        };
        (file, options)
    }

    /// Three CPU frames one tick apart, through the installed recorder.
    fn push_test_frames(world: &mut ornis_app::GameWorld) {
        let slot = world
            .engine()
            .world()
            .resources()
            .get::<VideoRecorderSlot>()
            .expect("recorder installed");
        let mut guard = slot
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let recorder = guard.as_mut().expect("recording active");
        for (millis, shade) in [(0u64, 20u8), (2, 90), (4, 200)] {
            let pixels = [shade, shade, shade, 255].repeat(64 * 48);
            recorder.push_cpu_frame(
                std::time::Duration::from_millis(millis),
                ornis_render::RgbaFrame::new(64, 48, pixels).expect("matching buffer"),
            );
        }
    }

    #[test]
    fn recording_starts_stops_and_writes_an_mp4() {
        let (file, options) = record_options("start-stop");
        let mut world = ornis_app::GameWorld::new();
        start_recording(&mut world, &options, (320, 240));
        push_test_frames(&mut world);
        let summary = stop_recording(&mut world)
            .expect("a recording was active")
            .expect("clean finish");
        assert_eq!(summary.frames, 3, "one output frame per pushed tick");
        assert_eq!(summary.fps.get(), 500);
        let bytes = std::fs::read(&file.0).expect("recording written");
        assert_eq!(&bytes[4..8], b"ftyp", "an MP4 file");
    }

    #[test]
    fn toggle_recording_starts_then_stops() {
        let (file, options) = record_options("toggle");
        let mut world = ornis_app::GameWorld::new();
        toggle_recording(&mut world, &options, (320, 240));
        push_test_frames(&mut world);
        toggle_recording(&mut world, &options, (320, 240));
        assert!(
            std::fs::metadata(&file.0).expect("recording written").len() > 0,
            "the toggle finalized a non-empty file"
        );
    }

    #[test]
    fn default_recording_path_is_a_timestamped_mp4() {
        let path = default_recording_path();
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .expect("file name");
        let stamp = name
            .strip_prefix("ornis-recording-")
            .and_then(|rest| rest.strip_suffix(".mp4"))
            .expect("timestamped mp4 name");
        assert!(stamp.parse::<u64>().is_ok(), "{stamp}");
        assert!(unix_seconds() > 0, "epoch seconds");
    }
}
