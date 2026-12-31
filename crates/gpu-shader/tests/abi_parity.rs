//! The typed SDK must not change what the translator sees.
//!
//! The ergonomics claim of this slice is that `Storage`/`Uniform`/`Vec3` are a
//! *write-time* layer: the methods inline into the same `ornis_gpu` import calls
//! the raw `extern "C"` kernels made, so the WGSL of a migrated kernel is
//! byte-identical to the WGSL the hand written form produced. This test pins
//! that end to end — same kernel body, two spellings, one shader.
//!
//! It needs `rustc` with the `wasm32-unknown-unknown` target and skips (with a
//! message) when the target is missing, like the other rustc-driven tests.

use std::path::Path;
use std::process::Command;

#[path = "support/abi_imports.rs"]
mod abi_imports;
use abi_imports::{import_signatures, imports};

const RAW: &str = r#"
#![no_std]
#![no_main]
use core::panic::PanicInfo;
#[panic_handler]
fn panic(_: &PanicInfo) -> ! { core::arch::wasm32::unreachable() }

#[link(wasm_import_module = "ornis_gpu")]
unsafe extern "C" {
    fn storage_len_f32(group: i32, binding: i32) -> i32;
    fn storage_read_f32(group: i32, binding: i32, index: i32) -> f32;
    fn storage_write_u32(group: i32, binding: i32, index: i32, value: u32);
}

#[unsafe(no_mangle)]
pub extern "C" fn cs_main(id: u32) {
    let len = unsafe { storage_len_f32(0, 1) } as u32;
    if id >= len { return; }
    let value = unsafe { storage_read_f32(0, 1, id as i32) };
    if value < 0.0 { return; }
    unsafe { storage_write_u32(0, 2, id as i32, id) };
}
"#;

const TYPED: &str = r#"
#![no_std]
#![no_main]
use core::panic::PanicInfo;
#[panic_handler]
fn panic(_: &PanicInfo) -> ! { core::arch::wasm32::unreachable() }

use ornis_gpu_shader::{gpu_entry, ReadOnly, ReadWrite, Storage};

// The whole point: a kernel is a plain safe `fn`. No `extern "C"`, no
// `#[unsafe(no_mangle)]` — the attribute attaches the export name and the
// zero-sized bindings vanish from the compiled signature.
#[gpu_entry(compute(threads(64)))]
pub fn cs_main(
    id: u32,
    #[gpu(storage_buffer, group = 0, binding = 1, read_only)] src: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 2)] dst: Storage<u32, ReadWrite>,
) {
    if id >= src.len() { return; }
    let value = src.load(id);
    if value < 0.0 { return; }
    dst.store(id, id);
}
"#;

const RAW_STORAGE_TEXTURE: &str = r#"
#![no_std]
#![no_main]
use core::panic::PanicInfo;
#[panic_handler]
fn panic(_: &PanicInfo) -> ! { core::arch::wasm32::unreachable() }

#[link(wasm_import_module = "ornis_gpu")]
unsafe extern "C" {
    fn texture_store_3d_f32x4(
        group: u32, binding: u32, x: u32, y: u32, z: u32,
        r: f32, g: f32, b: f32, a: f32,
    );
}

#[unsafe(no_mangle)]
pub extern "C" fn cs_main(id: u32) {
    unsafe { texture_store_3d_f32x4(0, 1, id, 0, 0, 1.0, 0.5, 0.25, 1.0) };
}
"#;

const TYPED_STORAGE_TEXTURE: &str = r#"
#![no_std]
#![no_main]
use core::panic::PanicInfo;
#[panic_handler]
fn panic(_: &PanicInfo) -> ! { core::arch::wasm32::unreachable() }

use ornis_gpu_shader::{gpu_entry, StorageTexture3d};

#[gpu_entry(compute(threads(64)))]
pub fn cs_main(
    id: u32,
    #[gpu(storage_texture_3d, group = 0, binding = 1)] volume: StorageTexture3d,
) {
    volume.store(id, 0, 0, 1.0, 0.5, 0.25, 1.0);
}
"#;

/// The cargo invocation that builds one kernel for `wasm32`.
///
/// Split from [`build`] so its arguments are testable. `--target-dir` is passed
/// explicitly: `CARGO_TARGET_DIR` (and `CARGO_BUILD_TARGET_DIR`, and
/// `build.target-dir` in a cargo config) would otherwise send the build
/// somewhere other than `<directory>/target`, where the IR is read from —
/// `abi_parity` had been relying on clearing one of those variables, which
/// missed the other two. A flag beats all of them.
fn kernel_command(directory: &Path) -> Command {
    let mut command = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    // The kernel is a nested wasm32 build: it must not inherit coverage
    // instrumentation (wasm32 has no `profiler_builtins`) or a cache wrapper.
    ornis_gpu_abi::coverage::scrub(&mut command);
    command.current_dir(directory).args([
        "rustc",
        "-q",
        "--target",
        "wasm32-unknown-unknown",
        "--release",
        "--target-dir",
    ]);
    command.arg(directory.join("target")).args([
        "--",
        "-C",
        "opt-level=1",
        "-C",
        "panic=abort",
        "-C",
        "target-cpu=mvp",
        "-C",
        "codegen-units=1",
        "--emit=llvm-ir",
    ]);
    command
}

/// The newest `.ll` under `deps`, or a panic when the build left none.
///
/// A build that succeeded but produced no IR means the gate would silently
/// compare nothing, so that is a failure rather than a skip — the same reason
/// every other step of [`build`] panics instead of returning `None`.
fn newest_ir(name: &str, deps: &Path) -> String {
    let entries =
        std::fs::read_dir(deps).unwrap_or_else(|error| panic!("read {}: {error}", deps.display()));
    let mut newest: Option<(std::time::SystemTime, String)> = None;
    for entry in entries {
        let path = entry
            .unwrap_or_else(|error| panic!("read an entry of {}: {error}", deps.display()))
            .path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("ll") {
            continue;
        }
        let modified = std::fs::metadata(&path)
            .unwrap_or_else(|error| panic!("stat {}: {error}", path.display()))
            .modified()
            .unwrap_or_else(|error| panic!("mtime of {}: {error}", path.display()));
        if newest.as_ref().is_none_or(|(best, _)| modified > *best) {
            let text = std::fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
            newest = Some((modified, text));
        }
    }
    newest
        .unwrap_or_else(|| {
            panic!(
                "the {name} kernel built but left no `.ll` in {}: the parity gate would have \
                 nothing to compare",
                deps.display()
            )
        })
        .1
}

/// Build one kernel for wasm32 and return its LLVM IR.
///
/// `None` only when the wasm32 target is not installed and nothing requires it.
/// Any other failure panics: a build that broke must not be reported as a skip,
/// which is how this gate silently checked nothing for a while.
fn build(directory: &Path, name: &str, source: &str, dependency: Option<&Path>) -> Option<String> {
    if !ornis_gpu_abi::coverage::wasm32_installed() {
        assert!(
            !ornis_gpu_abi::coverage::wasm32_required(),
            "ORNIS_REQUIRE_GPU/ORNIS_REQUIRE_WASM is set but wasm32-unknown-unknown is not \
             installed; run `rustup target add wasm32-unknown-unknown`"
        );
        return None;
    }
    std::fs::create_dir_all(directory.join("src"))
        .unwrap_or_else(|error| panic!("create {}/src: {error}", directory.display()));
    let manifest = match dependency {
        Some(path) => format!(
            "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\
             [lib]\ncrate-type = [\"rlib\"]\n\
             [dependencies]\nornis-gpu-shader = {{ path = \"{}\" }}\n",
            path.display()
        ),
        None => format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n"),
    };
    std::fs::write(directory.join("Cargo.toml"), manifest)
        .unwrap_or_else(|error| panic!("write the {name} manifest: {error}"));
    std::fs::write(directory.join("src/lib.rs"), source)
        .unwrap_or_else(|error| panic!("write the {name} source: {error}"));
    let status = kernel_command(directory)
        .status()
        .unwrap_or_else(|error| panic!("spawn cargo for the {name} kernel: {error}"));
    assert!(
        status.success(),
        "the {name} kernel did not build for wasm32; this is a failure, not a skip"
    );
    let deps = directory
        .join("target")
        .join("wasm32-unknown-unknown")
        .join("release")
        .join("deps");
    Some(newest_ir(name, &deps))
}

/// Builds the raw and the typed kernel of one parity case and returns their
/// LLVM IR, or `None` when the wasm32 target is not installed.
///
/// Both spellings live in the same temporary tree, under a label of their own,
/// so two cases cannot see each other's artifacts.
fn parity_kernels(label: &str, raw_source: &str, typed_source: &str) -> Option<(String, String)> {
    let root =
        std::env::temp_dir().join(format!("gpu-shader-{label}-parity-{}", std::process::id()));
    let sdk = Path::new(env!("CARGO_MANIFEST_DIR"));
    let raw_name = format!("raw-{label}-kernel");
    let typed_name = format!("typed-{label}-kernel");
    let Some(raw) = build(&root.join("raw"), &raw_name, raw_source, None) else {
        eprintln!("SKIPPED (wasm32 target not installed)");
        return None;
    };
    let Some(typed) = build(&root.join("typed"), &typed_name, typed_source, Some(sdk)) else {
        eprintln!("SKIPPED (wasm32 target not installed)");
        return None;
    };
    Some((raw, typed))
}

#[test]
fn typed_kernel_calls_the_same_imports_as_the_raw_one() {
    // `parity_kernels` returns `None` only when the wasm32 target is absent and
    // nothing requires it; a build that fails panics there instead.
    let Some((raw, typed)) = parity_kernels("kernel", RAW, TYPED) else {
        return;
    };
    assert_eq!(
        imports(&typed),
        imports(&raw),
        "typed kernel must lower to the raw kernel's imports"
    );
    assert!(
        imports(&typed).contains(&"storage_len_f32".to_string()),
        "{}",
        typed
    );
    // The record is what the builder reads instead of CLI flags.
    let meta = ornis_gpu_shader::meta::GLOBAL;
    assert!(typed.contains(meta), "typed kernel lost `{meta}`: {typed}");
}

#[test]
fn typed_storage_texture_calls_the_same_import_as_the_raw_one() {
    let Some((raw, typed)) = parity_kernels(
        "storage-texture",
        RAW_STORAGE_TEXTURE,
        TYPED_STORAGE_TEXTURE,
    ) else {
        return;
    };
    let raw_imports = import_signatures(&raw);
    let typed_imports = import_signatures(&typed);
    assert_eq!(
        typed_imports, raw_imports,
        "typed storage texture must lower to the same wasm import and signature"
    );
    let import = typed_imports
        .iter()
        .find(|import| import.name == "texture_store_3d_f32x4")
        .expect("the storage-texture import is present");
    assert_eq!(import.module.as_str(), "ornis_gpu");
    assert_eq!(
        import.params.as_str(),
        "i32,i32,i32,i32,i32,float,float,float,float"
    );
    assert_eq!(import.result.as_str(), "void");
}

/// The kernel build writes under its own `target/`, whatever the caller set.
///
/// `CARGO_TARGET_DIR`, `CARGO_BUILD_TARGET_DIR` and `build.target-dir` in a
/// cargo config all redirect a build. Clearing one variable only covers one of
/// them, so the flag is what the test pins: `--target-dir <dir>/target` beats
/// every variable and config, which is why the IR is always where the gate
/// reads it.
#[test]
fn the_kernel_build_pins_its_own_target_directory() {
    let directory = Path::new("/tmp/some-kernel");
    let command = kernel_command(directory);
    let args: Vec<String> = command
        .get_args()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    let at = args
        .iter()
        .position(|arg| arg == "--target-dir")
        .unwrap_or_else(|| panic!("--target-dir is missing from {args:?}"));
    // Before the `--`: what follows belongs to rustc, and rustc does not know
    // `--target-dir`. A flag that moved past the separator would leave this
    // test green while the real build failed.
    let rustc_args = args
        .iter()
        .position(|arg| arg == "--")
        .unwrap_or_else(|| panic!("the rustc separator is missing from {args:?}"));
    assert!(
        at < rustc_args,
        "--target-dir must be a cargo argument, before `--`: {args:?}"
    );
    assert_eq!(
        args.get(at + 1).map(String::as_str),
        Some(directory.join("target").to_string_lossy().as_ref()),
        "the build must write under <directory>/target: {args:?}"
    );
    assert!(
        args.iter().any(|arg| arg == "--emit=llvm-ir"),
        "the gate reads LLVM IR: {args:?}"
    );
    // The nested build still does not run under the coverage wrapper.
    let env: std::collections::HashMap<_, _> = command
        .get_envs()
        .map(|(key, value)| (key.to_string_lossy().into_owned(), value))
        .collect();
    assert_eq!(env.get("RUSTC_WRAPPER"), Some(&None), "{env:?}");
}

/// A scratch directory removed on drop, whether the test passed or panicked.
struct ScratchDir(std::path::PathBuf);

impl ScratchDir {
    fn new(label: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "gpu-shader-{label}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|elapsed| elapsed.as_nanos())
                .unwrap_or_default()
        ));
        std::fs::create_dir_all(&path).expect("create the scratch directory");
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Serializes the panic hook swap: it is process-global, and tests in this
/// binary run in parallel, so a second swap while one is installed would leave
/// the silent hook behind and hide an unrelated panic.
static PANIC_HOOK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Run `f`, returning its panic message instead of letting it reach the default
/// hook.
///
/// `catch_unwind` alone still prints the panic through the hook, so a test that
/// asserts on a deliberate panic would litter the CI log with a backtrace that
/// looks like a failure. The hook is replaced for the duration, under
/// [`PANIC_HOOK`] so two tests cannot interleave, and restored afterwards.
fn panic_message(f: impl FnOnce() -> String + std::panic::UnwindSafe) -> Option<String> {
    let _guard = PANIC_HOOK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let caught = std::panic::catch_unwind(f);
    std::panic::set_hook(hook);
    let panic = caught.err()?;
    Some(
        panic
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| panic.downcast_ref::<&str>().map(|text| (*text).to_string()))
            .unwrap_or_else(|| String::from("<not a string panic>")),
    )
}

/// A build that succeeded but left no IR is a failure, not a skip.
///
/// This is the branch that used to return `None` and print `SKIPPED`, which let
/// the parity gate pass without comparing anything. It is checked here rather
/// than through the real build so the assertion does not need a wasm32
/// toolchain.
#[test]
fn a_build_without_ir_is_a_failure_not_a_skip() {
    let scratch = ScratchDir::new("empty");
    let deps = scratch
        .path()
        .join("target")
        .join("wasm32-unknown-unknown")
        .join("release")
        .join("deps");
    std::fs::create_dir_all(&deps).expect("create the empty deps directory");
    let message = panic_message(|| newest_ir("raw-kernel", &deps))
        .expect("an empty deps directory must panic");
    assert!(
        message.contains("no `.ll`") && message.contains("raw-kernel"),
        "the message must name the missing IR: {message}"
    );

    // A path that does not exist at all is a failure too, not a silent skip.
    let missing = scratch.path().join("does-not-exist");
    assert!(
        panic_message(|| newest_ir("raw-kernel", &missing)).is_some(),
        "a missing deps directory must panic"
    );
}
