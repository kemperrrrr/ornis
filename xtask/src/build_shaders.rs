//! `xtask build-shaders`: stable Rust → LLVM IR → WGSL/SPIR-V.
//!
//! Compiles a `no_std` shader crate with `cargo rustc` for
//! `wasm32-unknown-unknown` (so path and proc-macro dependencies resolve),
//! translates the emitted LLVM IR through `ornis-llvm2gpu`, and writes
//! WGSL/SPIR-V. `--artifact <file>` writes the WGSL the renderer includes;
//! `--check` compares it instead and fails on drift. `--multisampled`
//! translates the same kernel with multisampled texture bindings (sample-0
//! loads), which is the 4x MSAA variant of an AO kernel.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{exit, Command};

/// Shader crate compiled when `--package` is omitted.
const DEFAULT_PACKAGE: &str = "ornis-gpu-shaders";
/// Entry extracted by the translator when `--entry` is omitted.
const DEFAULT_ENTRY: &str = "cs_main";
/// `--entry all`: translate every entry point into one module.
const ALL_ENTRIES: &str = "all";
/// Entry-name prefixes the translator recognises a stage from.
///
/// A crate may define more than one entry per stage — `vs_main_indirect` or
/// `fs_main_textured` — and the translator picks the stage by prefix, so the
/// command line accepts any name that starts with one of these. A name that
/// matches none is rejected here, where the message can name the rule.
const ENTRY_PREFIXES: [&str; 3] = [DEFAULT_ENTRY, "vs_main", "fs_main"];
/// LLVM optimisation level used for the shader crate.
///
/// `1` is the canonical level for the checked-in artifacts: it inlines the
/// typed SDK wrappers, keeps dynamic loops as loops (the translator rejects
/// some `opt-level=3` unroll shapes), and is what `quality --ci` compares
/// against. `--opt` exists for experiments only; production WGSL is rebuilt
/// at this level.
const DEFAULT_OPT: &str = "1";
/// Cargo target of the shader crate.
const DEFAULT_TARGET: &str = "wasm32-unknown-unknown";
/// Artifact directory below the workspace root.
const DEFAULT_OUT: &str = "target/shaders";
/// Fallback workgroup size for shaders without entry metadata.
const DEFAULT_WORKGROUP: [u32; 3] = [64, 1, 1];
/// Fallback `ornis_gpu.types` tags for shaders without entry metadata.
const DEFAULT_TYPES: [u8; 7] = [6, 6, 6, 6, 6, 6, 2];

struct Args {
    package: String,
    /// Entry to translate; `None` keeps every entry the crate defines.
    entry: Option<String>,
    opt: String,
    out: PathBuf,
    artifact: Option<PathBuf>,
    check: bool,
    workgroup: [u32; 3],
    types: Vec<u8>,
    multisampled: bool,
    /// `(group, binding)` pairs to declare multisampled when `--multisampled`
    /// would mark every texture.
    multisampled_textures: Vec<(u32, u32)>,
    /// Accept a module where some entries were skipped. Without it a partial
    /// module is an error: a green `quality` run must mean every entry
    /// translated, not that the missing one only printed a warning.
    allow_skipped_entries: bool,
}

pub fn build_shaders(raw: &[String]) {
    let args = match parse(raw) {
        Ok(args) => args,
        Err(message) => {
            eprintln!("xtask build-shaders: {message}");
            exit(2);
        }
    };
    if let Some(entry) = &args.entry {
        let known = ENTRY_PREFIXES
            .iter()
            .any(|prefix| entry.starts_with(prefix));
        if !known {
            eprintln!(
                "xtask build-shaders: entry must start with `{}`, `{}`, or `{}`, or be `{ALL_ENTRIES}`",
                ENTRY_PREFIXES[0], ENTRY_PREFIXES[1], ENTRY_PREFIXES[2]
            );
            exit(2);
        }
    }
    let root = super::workspace_root();
    if let Err(message) = build(&root, &args) {
        eprintln!("xtask build-shaders: {message}");
        exit(1);
    }
}

fn parse(raw: &[String]) -> Result<Args, String> {
    let mut args = Args {
        package: DEFAULT_PACKAGE.to_string(),
        entry: Some(DEFAULT_ENTRY.to_string()),
        opt: DEFAULT_OPT.to_string(),
        out: PathBuf::from(DEFAULT_OUT),
        artifact: None,
        check: false,
        workgroup: DEFAULT_WORKGROUP,
        types: DEFAULT_TYPES.to_vec(),
        multisampled: false,
        multisampled_textures: Vec::new(),
        allow_skipped_entries: false,
    };
    let mut iter = raw.iter();
    while let Some(flag) = iter.next() {
        if flag == "--check" {
            args.check = true;
            continue;
        }
        if flag == "--multisampled" {
            args.multisampled = true;
            continue;
        }
        if flag == "--allow-skipped-entries" {
            args.allow_skipped_entries = true;
            continue;
        }
        let value = iter.next().ok_or_else(|| format!("{flag} needs a value"))?;
        match flag.as_str() {
            "--package" => args.package = value.clone(),
            "--entry" if value == ALL_ENTRIES => args.entry = None,
            "--entry" => args.entry = Some(value.clone()),
            "--opt" => args.opt = value.clone(),
            "--out" => args.out = PathBuf::from(value),
            "--artifact" => args.artifact = Some(PathBuf::from(value)),
            "--workgroup" => args.workgroup = parse_workgroup(value)?,
            "--multisampled-textures" => args.multisampled_textures = parse_bindings(value)?,
            "--types" => args.types = parse_types(value)?,
            other => return Err(format!("unknown argument {other}")),
        }
    }
    if args.check && args.artifact.is_none() {
        return Err("--check needs --artifact <file>".to_string());
    }
    Ok(args)
}

fn parse_workgroup(value: &str) -> Result<[u32; 3], String> {
    let mut parts = value.split(',');
    let mut next = |default: u32| -> Result<u32, String> {
        match parts.next() {
            Some(text) => text
                .parse::<u32>()
                .map_err(|error| format!("invalid workgroup size `{text}`: {error}")),
            None => Ok(default),
        }
    };
    let x = next(0)?;
    let y = next(1)?;
    let z = next(1)?;
    if parts.next().is_some() {
        return Err("workgroup size has more than three components".to_string());
    }
    if x == 0 || y == 0 || z == 0 {
        return Err("workgroup size components must be positive".to_string());
    }
    Ok([x, y, z])
}

fn build(root: &Path, args: &Args) -> Result<(), String> {
    let translated = translate_package(root, args)?;
    // A module can carry several entries; one outside the subset is reported
    // here rather than hiding the ones beside it. By default that is an error:
    // a partial module must be an explicit decision, never a silent success.
    let summary = std::env::var_os("GITHUB_STEP_SUMMARY")
        .filter(|path| !path.is_empty())
        .map(PathBuf::from);
    report_skipped(args, &translated.failures, summary.as_deref())?;

    let out = resolve(root, &args.out);
    std::fs::create_dir_all(&out).map_err(|error| io_error("create", &out, &error))?;
    let stem = args.entry.as_deref().unwrap_or("module");
    let wgsl = out.join(format!("{stem}.wgsl"));
    std::fs::write(&wgsl, &translated.wgsl).map_err(|error| io_error("write", &wgsl, &error))?;
    // The translator emits SPIR-V for the compute entry only; a raster artifact
    // is WGSL-only. Remove a stale `.spv` from an earlier build of the same
    // stem instead of leaving a word list that no longer matches the WGSL.
    let spv = out.join(format!("{stem}.spv"));
    if translated.compute_spirv.is_empty() {
        remove_stale(&spv)?;
    } else {
        let bytes: Vec<u8> = translated
            .compute_spirv
            .iter()
            .flat_map(|word| word.to_le_bytes())
            .collect();
        std::fs::write(&spv, bytes).map_err(|error| io_error("write", &spv, &error))?;
    }

    if let Some(artifact) = &args.artifact {
        check_or_write_artifact(root, args, artifact, &translated.wgsl)?;
    }
    let skipped = skipped_names(&translated.failures);
    let suffix = if skipped.is_empty() {
        String::new()
    } else {
        format!(" (skipped: {skipped})")
    };
    eprintln!(
        "xtask build-shaders: {} -> {}{suffix}",
        translated.entries.join("+"),
        wgsl.display()
    );
    Ok(())
}

/// Print every skipped entry, then fail unless the caller chose a partial
/// module.
///
/// The final `::error` and the job-summary line are for CI: a warning buried
/// in a long `quality` log used to leave the missing stage invisible while the
/// command still exited zero.
fn report_skipped(
    args: &Args,
    failures: &[ornis_llvm2gpu::EntryFailure],
    summary: Option<&Path>,
) -> Result<(), String> {
    if failures.is_empty() {
        return Ok(());
    }
    for failure in failures {
        eprintln!(
            "xtask build-shaders: warning: entry {} was skipped: {}",
            failure.entry, failure.error
        );
    }
    let names = skipped_names(failures);
    if args.allow_skipped_entries {
        eprintln!(
            "xtask build-shaders: note: writing a partial module with \
             --allow-skipped-entries (skipped: {names})"
        );
        return Ok(());
    }
    let message = format!(
        "skipped entries: {names}; pass --allow-skipped-entries only for a \
         deliberately partial module"
    );
    // A GitHub Actions annotation has to stay on one line; names and the flag
    // are enough, while the per-entry reason was printed above.
    eprintln!("::error title=build-shaders::{message}");
    append_job_summary(summary, &format!("build-shaders: {message}"));
    Err(message)
}

/// The names of skipped entries as one comma-separated line.
fn skipped_names(failures: &[ornis_llvm2gpu::EntryFailure]) -> String {
    failures
        .iter()
        .map(|failure| failure.entry.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

/// Add `line` to the caller-supplied job-summary `path`, if there is one.
///
/// Resolving `GITHUB_STEP_SUMMARY` in [`build`] keeps this append out of unit
/// tests, where the variable names the real CI job summary. Failing to write
/// the summary must not mask the translation error, so an I/O error here is
/// only a warning.
fn append_job_summary(path: Option<&Path>, line: &str) {
    let Some(path) = path else {
        return;
    };
    let result = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .and_then(|mut file| writeln!(file, "{line}"));
    if let Err(error) = result {
        eprintln!("xtask build-shaders: warning: cannot append to GITHUB_STEP_SUMMARY: {error}");
    }
}

/// Remove `path` if it exists; a missing file is already the desired state.
fn remove_stale(path: &Path) -> Result<(), String> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(io_error("remove", path, &error)),
    }
}

/// Compile the package's closure and translate its entries.
fn translate_package(root: &Path, args: &Args) -> Result<ornis_llvm2gpu::Translated, String> {
    let ll = compile(root, args)?;
    let ir = std::fs::read_to_string(&ll).map_err(|error| io_error("read", &ll, &error))?;
    // A shader that only calls `ornis_gpu` imports translates from its own
    // module: building the dependency closure would cost a second cargo
    // invocation for nothing, and most shaders are that shape.
    let dependencies = if ornis_llvm2gpu::needs_dependency_closure(&ir) {
        compile_closure(root, args)?
    } else {
        Vec::new()
    };
    // Name the linked modules: a caller (and the cross-crate test) can see which
    // bodies went into the translation, and a missing one is visible instead of
    // guessed at from the WGSL.
    for path in &dependencies {
        eprintln!("xtask build-shaders: linked module {}", path.display());
    }
    let module_texts: Vec<String> = std::iter::once(Ok(ir.clone()))
        .chain(dependencies.iter().map(|path| {
            std::fs::read_to_string(path).map_err(|error| io_error("read", path, &error))
        }))
        .collect::<Result<_, _>>()?;
    let modules: Vec<&str> = module_texts.iter().map(String::as_str).collect();
    let sampling = match (&args.multisampled_textures, args.multisampled) {
        (bindings, _) if !bindings.is_empty() => {
            ornis_llvm2gpu::TextureSampling::Listed(bindings.clone())
        }
        (_, true) => ornis_llvm2gpu::TextureSampling::Multisampled,
        (_, false) => ornis_llvm2gpu::TextureSampling::SingleSample,
    };
    let records = ornis_llvm2gpu::extract_meta(&ir)
        .map_err(|error| format!("translate {}: {error}", args.package))?;
    if records.is_empty() {
        if args.multisampled {
            return Err("--multisampled needs a kernel with entry metadata".to_string());
        }
        let structs: Vec<&[u8]> = if args.types.is_empty() {
            Vec::new()
        } else {
            vec![args.types.as_slice()]
        };
        return ornis_llvm2gpu::translate_types_modules_and_workgroup(
            &modules,
            &structs,
            args.workgroup,
        )
        .map_err(|error| format!("translate {}: {error}", args.package));
    }
    let translated = match &args.entry {
        Some(entry) => {
            ornis_llvm2gpu::translate_modules_entry_with_sampling(&modules, entry, sampling)
        }
        None => ornis_llvm2gpu::translate_modules_with_meta_and_sampling(&modules, sampling),
    };
    translated.map_err(|error| format!("translate {}: {error}", args.package))
}

/// Compare the artifact with `fresh`, or overwrite it.
fn check_or_write_artifact(
    root: &Path,
    args: &Args,
    artifact: &Path,
    fresh: &str,
) -> Result<(), String> {
    let artifact = resolve(root, artifact);
    if !args.check {
        std::fs::write(&artifact, fresh).map_err(|error| io_error("write", &artifact, &error))?;
        eprintln!("xtask build-shaders: wrote {}", artifact.display());
        return Ok(());
    }
    let current =
        std::fs::read_to_string(&artifact).map_err(|error| io_error("read", &artifact, &error))?;
    let current = ornis_llvm2gpu::canonical_wgsl(&current);
    let fresh = ornis_llvm2gpu::canonical_wgsl(fresh);
    if current != fresh {
        return Err(format!(
            "artifact {} is stale ({}); run `{}`",
            artifact.display(),
            drift(&current, &fresh),
            rebuild_command(args, &artifact)
        ));
    }
    eprintln!("xtask build-shaders: {} is current", artifact.display());
    Ok(())
}

fn compile(root: &Path, args: &Args) -> Result<PathBuf, String> {
    let ir = resolve(root, &args.out).join("ir");
    std::fs::create_dir_all(&ir).map_err(|error| format!("create {}: {error}", ir.display()))?;
    // The emit path is part of cargo's fingerprint, so a unique name forces
    // rustc to run and write the IR. A fixed name would let a cached build
    // answer without producing anything, and `cargo clean -p` does not remove
    // per-target artifacts here.
    let ll = ir.join(format!("{}-{}.ll", args.package, fingerprint()));
    run_cargo_rustc(root, args, &ll)?;
    if !ll.exists() {
        return Err(format!(
            "no LLVM IR for `{}` at {} — is the wasm32 target installed?",
            args.package,
            ll.display()
        ));
    }
    // Keep only this run's IR so the directory does not grow without bound.
    remove_stale_ir(&ir, &args.package, &ll);
    Ok(ll)
}

/// Write one LLVM IR text per crate of the package's dependency closure.
///
/// A shader crate calling a non-`#[inline]` function of another crate — another
/// workspace crate, or a `no_std` crate from crates.io — gets an external
/// `declare` in its own IR; the body lives in the dependency's module and only
/// linking the whole closure puts both in one module. `xtask` asks cargo for
/// every crate's IR (with `--emit=llvm-ir` appended to the global `RUSTFLAGS`,
/// see [`emit_ir_rustflags`]), maps each artifact back to its `.ll`, and hands
/// the set to the translator next to the shader crate's own IR.
///
/// The shader crate itself is left out: its IR comes from the `cargo rustc`
/// above, which is what pins `-C opt-level=<--opt>` for it. The build here
/// deliberately does not set an optimisation level, so every dependency keeps
/// the level its release profile gives it — that is what the checked-in
/// artifacts were built against, and changing it would move their WGSL.
///
/// # Errors
///
/// When cargo fails, when an artifact has no `.ll` next to it, or when the
/// closure comes back empty.
fn compile_closure(root: &Path, args: &Args) -> Result<Vec<PathBuf>, String> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut command = closure_command(&cargo, args, root);
    let output = command
        .output()
        .map_err(|error| format!("spawn cargo: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "cargo build for the shader closure failed with {}",
            output.status
        ));
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut found = collect_closure_modules(&stdout, &args.package)?;
    if found.is_empty() {
        // The caller already decided this shader needs the closure, so an
        // empty set means the build did not emit the IR it was asked for.
        // Continuing would translate the shader alone and report a confusing
        // "outside the supported subset" for a call the closure should have
        // resolved.
        return Err(format!(
            "the closure build of `{}` emitted no per-crate LLVM IR; \
             rerun after `cargo clean -p {}`",
            args.package, args.package
        ));
    }
    found.shrink_to_fit();
    Ok(found)
}

/// The dependency modules cargo reported, sorted and with the package's own
/// module dropped.
///
/// Split from [`compile_closure`] so the mapping and the filtering can be tested
/// on a recorded `--message-format=json` stream without running cargo.
fn collect_closure_modules(stdout: &str, package: &str) -> Result<Vec<PathBuf>, String> {
    let wanted = package.replace('-', "_");
    let mut found: Vec<(String, PathBuf)> = Vec::new();
    for line in stdout.lines() {
        let Some((name, ir)) = parse_artifact(line)? else {
            continue;
        };
        // The package's own module is the caller's IR, built with `--opt`.
        if name == wanted {
            continue;
        }
        // A dependency the shader crate never calls contributes nothing, and
        // an empty module (every function `#[inline(always)]`) is normal.
        let text = std::fs::read_to_string(&ir).map_err(|error| io_error("read", &ir, &error))?;
        if !defines_anything(&text) {
            continue;
        }
        found.push((name, ir));
    }
    // Cargo reports artifacts in build-completion order, which is not stable
    // under a parallel build. `closure::merge` sorts the functions by name, so
    // the WGSL does not depend on this order, but a stable list keeps the
    // error messages and the tests deterministic too.
    found.sort();
    found.dedup();
    Ok(found.into_iter().map(|(_, ir)| ir).collect())
}

/// `--emit` of the closure build: text IR for the dependency crates.
const EMIT_IR_FLAGS: &str = "--emit=llvm-ir";

/// The global `RUSTFLAGS` the closure build runs with, from the inherited value.
///
/// The caller's flags are kept (the CI test shard needs its `-fuse-ld=mold`
/// link argument) and the emit flag is appended. It has to go in the global
/// `RUSTFLAGS` rather than in `CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS`:
/// cargo applies the target-scoped variable only when the global one is unset,
/// so with CI's `RUSTFLAGS` in place a target-scoped emit flag is dropped and
/// the build leaves no `.ll` files behind at all.
///
/// Setting the global variable has a cost the caller has to know about: for
/// this build it *replaces* any `CARGO_TARGET_*_RUSTFLAGS` (including the
/// `-C opt-level` the workspace may set for wasm32) **and** the rustflags from
/// `.cargo/config*.toml` (`build.rustflags`, `target.<triple>.rustflags`).
/// [`closure_build_env`] warns when a target-scoped variable is set.
fn emit_ir_rustflags(inherited: Option<&str>) -> String {
    match inherited.map(str::trim) {
        Some(existing) if !existing.is_empty() => format!("{existing} {EMIT_IR_FLAGS}"),
        _ => EMIT_IR_FLAGS.to_string(),
    }
}

/// The target-scoped variable cargo silently stops applying once `RUSTFLAGS`
/// is set, named once so the warning and the docs agree.
const TARGET_SCOPED_RUSTFLAGS: &str = "CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS";

/// The cargo invocation that builds the dependency closure.
///
/// Split from [`compile_closure`] so the environment it runs with is testable:
/// the emit flag has to be in `RUSTFLAGS`, the coverage and cache environment
/// gone, and `CARGO_ENCODED_RUSTFLAGS` dropped (cargo gives it precedence over
/// `RUSTFLAGS`, which would throw the emit flag away).
fn closure_command(cargo: &std::ffi::OsStr, args: &Args, root: &Path) -> Command {
    let env = closure_build_env();
    let mut command = Command::new(cargo);
    command
        .current_dir(root)
        .args(["build", "-p", &args.package, "--target", DEFAULT_TARGET])
        .arg("--release")
        .args(["--message-format=json"])
        .envs(env.set.iter().map(|(key, value)| (key, value)));
    for key in &env.remove {
        command.env_remove(key);
    }
    command
}

/// The environment the closure build runs with: the flags, and the variables it
/// must drop.
///
/// Returned as data rather than applied to a `Command` so a test can assert the
/// whole set — the emit flag in `RUSTFLAGS`, the coverage and cache environment
/// gone — without spawning cargo or mutating the process environment.
#[derive(Debug)]
struct ClosureEnv {
    /// Every variable the build sets.
    set: Vec<(&'static str, String)>,
    /// Variables the build removes, so a cached compilation cannot answer
    /// without writing the `.ll` the closure is collected from, and the
    /// coverage wrapper cannot instrument it.
    remove: Vec<String>,
    /// The target-scoped flags the build cannot apply, when the caller set any.
    ignored_target_scoped: Option<String>,
}

/// Build the closure environment from the values that vary with the caller.
///
/// `inherited_rustflags` is the caller's `RUSTFLAGS`; `target_scoped` is
/// `CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS`, which cargo will **not**
/// apply to this build because `RUSTFLAGS` is set. That is a real difference
/// from the shader crate's own IR, which `cargo rustc` builds with the
/// target-scoped flags still in force, so it is reported rather than hidden.
///
/// `present` is the set of variable *names* in the environment: the coverage
/// family is matched by prefix, and
/// `__CARGO_LLVM_COV_RUSTC_WRAPPER_PRE_EXISTING` only exists when a wrapper was
/// already configured (`coverage.yml` sets `RUSTC_WRAPPER=sccache`), so a fixed
/// list would not be complete.
fn closure_env(
    inherited_rustflags: Option<&str>,
    target_scoped: Option<&str>,
    present: &[&str],
) -> ClosureEnv {
    // The whole nested-build removal list, including cargo's encoded flags, in
    // one place shared with `scrub`: keeping a second copy here is how the two
    // drifted apart before.
    let remove = ornis_gpu_abi::coverage::nested_build_removals(present.iter().copied());
    ClosureEnv {
        set: vec![(
            "RUSTFLAGS",
            // Scrub first, then append the emit flag: the caller's flags (and
            // whatever `--opt` implies) survive, the instrumentation does not,
            // and `--emit` is what the closure build exists for.
            ornis_gpu_abi::coverage::scrubbed_flags(Some(&emit_ir_rustflags(inherited_rustflags))),
        )],
        remove,
        ignored_target_scoped: target_scoped
            .map(str::trim)
            .filter(|flags| !flags.is_empty())
            .map(str::to_string),
    }
}

/// The closure environment for this process, warning about ignored flags.
fn closure_build_env() -> ClosureEnv {
    let inherited = std::env::var("RUSTFLAGS").ok();
    let target_scoped = std::env::var(TARGET_SCOPED_RUSTFLAGS).ok();
    let present: Vec<String> = std::env::vars_os()
        .filter_map(|(name, _)| name.to_str().map(str::to_string))
        .collect();
    let present: Vec<&str> = present.iter().map(String::as_str).collect();
    let env = closure_env(inherited.as_deref(), target_scoped.as_deref(), &present);
    if let Some(flags) = &env.ignored_target_scoped {
        eprintln!(
            "xtask build-shaders: {TARGET_SCOPED_RUSTFLAGS}={flags} cannot apply to the \
             dependency-closure build (cargo ignores it while RUSTFLAGS is set); the closure \
             modules may be compiled with different flags than the shader crate's own IR"
        );
    }
    env
}

/// Whether a module text defines at least one function.
///
/// A line test rather than `contains("\ndefine ")`: the first line has no
/// newline in front of it, so a module whose text starts with a `define`
/// (hand-written IR, or a trimmed module) would be mistaken for an empty one.
fn defines_anything(text: &str) -> bool {
    text.lines().any(|line| line.starts_with("define "))
}

/// The target name and `.ll` a cargo `compiler-artifact` message produced.
///
/// Cargo reports `.rlib`/`.rmeta` paths, and the emitted `.ll` sits next to them
/// under the same stem (`libfoo-<hash>.rlib` → `foo-<hash>.ll`). Only wasm32
/// libraries count: a proc-macro runs on the host and contributes no shader
/// code.
fn parse_artifact(line: &str) -> Result<Option<(String, PathBuf)>, String> {
    let Ok(message) = serde_json::from_str::<serde_json::Value>(line) else {
        return Ok(None);
    };
    if message.get("reason").and_then(|reason| reason.as_str()) != Some("compiler-artifact") {
        return Ok(None);
    }
    let target = message.get("target").ok_or("artifact without a target")?;
    let kinds: Vec<&str> = target
        .get("kind")
        .and_then(|kind| kind.as_array())
        .map(|kinds| kinds.iter().filter_map(|kind| kind.as_str()).collect())
        .unwrap_or_default();
    if !kinds.iter().any(|kind| matches!(*kind, "lib" | "rlib")) {
        return Ok(None);
    }
    let Some(name) = target.get("name").and_then(|name| name.as_str()) else {
        return Ok(None);
    };
    let Some(filenames) = message.get("filenames").and_then(|f| f.as_array()) else {
        return Ok(None);
    };
    for filename in filenames.iter().filter_map(|name| name.as_str()) {
        // Only a `.rmeta` has a `.ll` of the same stem next to it. A host
        // build (a proc-macro's dependencies) carries the same `lib` kind and
        // no `.ll`, so the existence check below filters it — and unlike a
        // `target/` path test this also holds when `CARGO_TARGET_DIR` points
        // somewhere else.
        if !filename.ends_with(".rmeta") {
            continue;
        }
        let Some(stem) = filename
            .rsplit('/')
            .next()
            .and_then(|name| name.strip_prefix("lib"))
            .and_then(|name| name.strip_suffix(".rmeta"))
        else {
            continue;
        };
        let Some(dir) = std::path::Path::new(filename).parent() else {
            continue;
        };
        let ir = dir.join(format!("{stem}.ll"));
        if ir.exists() {
            return Ok(Some((name.to_string(), ir)));
        }
    }
    Ok(None)
}

/// Unique suffix that changes on every run, including within the same process.
fn fingerprint() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::SystemTime::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default()
}

fn remove_stale_ir(ir: &Path, package: &str, keep: &Path) {
    let prefix = format!("{package}-");
    let Ok(entries) = std::fs::read_dir(ir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path == keep {
            continue;
        }
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("");
        if name.starts_with(&prefix) && path.extension().and_then(|ext| ext.to_str()) == Some("ll")
        {
            let _ = std::fs::remove_file(&path);
        }
    }
}

fn run_cargo_rustc(root: &Path, args: &Args, ll: &Path) -> Result<(), String> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut command = Command::new(cargo);
    // The shader crate is compiled for wasm32 too, and wasm32 has no
    // `profiler_builtins`: under `cargo llvm-cov` this nested build would fail
    // with `can't find crate for profiler_builtins`. `scrub` removes the
    // wrapper, the profile environment and the instrumentation, and leaves
    // `RUSTFLAGS` holding the caller's remaining flags — which is exactly what
    // this `cargo rustc` should compile with.
    ornis_gpu_abi::coverage::scrub(&mut command);
    let status = command
        .current_dir(root)
        .args(["rustc", "-p", &args.package, "--target", DEFAULT_TARGET])
        .arg("--release")
        .args(["--", "-C"])
        .arg(format!("opt-level={}", args.opt))
        .args([
            "-C",
            "panic=abort",
            "-C",
            "target-cpu=mvp",
            "-C",
            "codegen-units=1",
        ])
        .arg(format!("--emit=llvm-ir={}", ll.display()))
        .status()
        .map_err(|error| format!("spawn cargo: {error}"))?;
    if !status.success() {
        return Err(format!(
            "cargo rustc failed with {status}{}",
            profiler_hint(coverage_active())
        ));
    }
    Ok(())
}

/// A hint appended to a nested-build failure when coverage is involved.
///
/// The failure itself is `can't find crate for profiler_builtins`, printed by
/// rustc into a cargo error that this command does not capture; the hint names
/// the cause and the fix so the message does not read as a broken shader.
fn profiler_hint(coverage: bool) -> &'static str {
    if coverage {
        " (the shader build still received coverage instrumentation; \
         build-shaders strips it — please report the flags that leaked)"
    } else {
        ""
    }
}

/// Whether this process looks like a `cargo llvm-cov` run.
///
/// The predicate itself is `ornis_gpu_abi::coverage::is_coverage_run`, a pure
/// function tested with fixed inputs there; this only feeds it the process
/// environment.
fn coverage_active() -> bool {
    ornis_gpu_abi::coverage::coverage_active()
}

/// `0:2,1:0` → `[(0, 2), (1, 0)]`.
fn parse_bindings(value: &str) -> Result<Vec<(u32, u32)>, String> {
    value
        .split(',')
        .map(|pair| {
            let (group, binding) = pair
                .split_once(':')
                .ok_or_else(|| format!("binding `{pair}` is not `<group>:<binding>`"))?;
            let group = group
                .trim()
                .parse::<u32>()
                .map_err(|error| format!("invalid group in `{pair}`: {error}"))?;
            let binding = binding
                .trim()
                .parse::<u32>()
                .map_err(|error| format!("invalid binding in `{pair}`: {error}"))?;
            Ok((group, binding))
        })
        .collect()
}

fn parse_types(value: &str) -> Result<Vec<u8>, String> {
    if value.is_empty() {
        return Ok(Vec::new());
    }
    value
        .split(',')
        .map(|tag| {
            tag.trim()
                .parse::<u8>()
                .map_err(|error| format!("invalid field tag `{tag}`: {error}"))
        })
        .collect()
}

/// `read <path>: <error>`, the shape every file operation here reports with.
fn io_error(action: &str, path: &Path, error: &std::io::Error) -> String {
    format!("{action} {}: {error}", path.display())
}

fn resolve(root: &Path, path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        root.join(path)
    }
}

/// The command that regenerates one artifact.
///
/// Every artifact needs its own package and entry, and the stages that declare
/// multisampled textures need those flags too: a suggestion that prints only
/// `--artifact` would regenerate the *default* shader into that file.
fn rebuild_command(args: &Args, artifact: &Path) -> String {
    let mut command = format!(
        "cargo xtask build-shaders --package {} --entry {}",
        args.package,
        args.entry.as_deref().unwrap_or("all")
    );
    if args.multisampled {
        command.push_str(" --multisampled");
    }
    if !args.multisampled_textures.is_empty() {
        command.push_str(" --multisampled-textures");
        for (group, binding) in &args.multisampled_textures {
            command.push_str(&format!(" {group}:{binding}"));
        }
    }
    command.push_str(&format!(" --artifact {}", artifact.display()));
    command
}

/// One-line summary of how a checked-in artifact differs from the fresh one.
///
/// A byte-exact gate that only says "stale" leaves the cause to a manual
/// rebuild-and-diff; the first differing line and the count of differing lines
/// say whether the drift is a whole module (translation changed) or a handful
/// of lines (one helper moved).
fn drift(current: &str, fresh: &str) -> String {
    let generated: Vec<&str> = fresh.lines().collect();
    let checked_in: Vec<&str> = current.lines().collect();
    let differing = generated
        .iter()
        .zip(checked_in.iter())
        .filter(|(left, right)| left != right)
        .count()
        + generated.len().abs_diff(checked_in.len());
    let first = generated
        .iter()
        .zip(checked_in.iter())
        .position(|(left, right)| left != right)
        .map_or_else(
            || "checked-in artifact ends early".to_string(),
            |line| {
                format!(
                    "first difference at line {}: generated `{}`, checked in `{}`",
                    line + 1,
                    generated[line].trim(),
                    checked_in[line].trim()
                )
            },
        );
    format!(
        "{differing} differing lines of {}; {first}",
        generated.len()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drift_names_the_first_differing_line() {
        let report = drift("a\nb\nc\n", "a\nB\nc\n");
        assert!(report.starts_with("1 differing lines of 3;"), "{report}");
        assert!(
            report.contains("first difference at line 2: generated `B`, checked in `b`"),
            "{report}"
        );
    }

    #[test]
    fn drift_reports_a_truncated_artifact() {
        let report = drift("a\n", "a\nb\n");
        assert!(report.starts_with("1 differing lines of 2;"), "{report}");
        assert!(report.contains("ends early"), "{report}");
    }

    #[test]
    fn parse_defaults() {
        let args = parse(&[]).expect("defaults");
        assert_eq!(args.package, DEFAULT_PACKAGE);
        assert_eq!(args.entry.as_deref(), Some(DEFAULT_ENTRY));
        assert_eq!(args.opt, DEFAULT_OPT);
        assert!(!args.check);
        assert!(args.artifact.is_none());
    }

    #[test]
    fn parse_overrides() {
        let raw = vec![
            "--package".to_string(),
            "my-shaders".to_string(),
            "--entry".to_string(),
            "cs_main".to_string(),
            "--opt".to_string(),
            "3".to_string(),
            "--out".to_string(),
            "artifacts".to_string(),
            "--artifact".to_string(),
            "crates/render/src/gpu_culling/cull_generated.wgsl".to_string(),
            "--workgroup".to_string(),
            "32,2".to_string(),
            "--types".to_string(),
            "5,2".to_string(),
            "--check".to_string(),
        ];
        let args = parse(&raw).expect("overrides");
        assert_eq!(args.package, "my-shaders");
        assert_eq!(args.opt, "3");
        assert_eq!(args.out, PathBuf::from("artifacts"));
        assert_eq!(args.workgroup, [32, 2, 1]);
        assert_eq!(args.types, [5, 2]);
        assert!(args.check);
        assert_eq!(
            args.artifact,
            Some(PathBuf::from(
                "crates/render/src/gpu_culling/cull_generated.wgsl"
            ))
        );
    }

    #[test]
    fn check_requires_artifact() {
        assert!(parse(&["--check".to_string()]).is_err());
    }

    fn skipped(entry: &str) -> ornis_llvm2gpu::EntryFailure {
        ornis_llvm2gpu::EntryFailure {
            entry: entry.to_string(),
            error: ornis_llvm2gpu::TranslateError::Parse("bitcast".to_string()),
        }
    }

    #[test]
    fn skipped_entries_fail_by_default() {
        let args = parse(&[]).expect("defaults");
        let failures = [skipped("fs_main")];
        let dir = std::env::temp_dir().join(format!(
            "ornis-build-shaders-summary-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let _guard = TempDir(dir.clone());
        let summary = dir.join("summary.md");
        let message = report_skipped(&args, &failures, Some(&summary))
            .expect_err("partial module is an error");
        assert!(message.contains("fs_main"), "{message}");
        assert!(message.contains("--allow-skipped-entries"), "{message}");
        assert_eq!(skipped_names(&failures), "fs_main");
        let written = std::fs::read_to_string(&summary).expect("summary file");
        assert!(
            written.contains("build-shaders: skipped entries: fs_main"),
            "{written}"
        );
    }

    #[test]
    fn allow_flag_accepts_a_partial_module() {
        let args = parse(&["--allow-skipped-entries".to_string()]).expect("flag");
        assert!(args.allow_skipped_entries);
        report_skipped(&args, &[skipped("fs_main")], None).expect("explicit partial module");
        assert!(!parse(&[]).expect("defaults").allow_skipped_entries);
    }

    #[test]
    fn a_stale_spirv_is_removed_but_a_missing_one_is_fine() {
        let dir = std::env::temp_dir().join(format!(
            "ornis-build-shaders-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let _guard = TempDir(dir.clone());
        let spv = dir.join("cs_main.spv");
        std::fs::write(&spv, [0u8; 4]).expect("stale spv");
        remove_stale(&spv).expect("remove stale");
        assert!(!spv.exists(), "the stale SPIR-V must be gone");
        remove_stale(&spv).expect("missing is already clean");
    }

    #[test]
    fn multisampled_textures_parse_group_binding_pairs() {
        let args = parse(&["--multisampled-textures".to_string(), "0:2,1:0".to_string()])
            .expect("bindings");
        assert_eq!(args.multisampled_textures, [(0, 2), (1, 0)]);
        assert!(parse(&["--multisampled-textures".to_string(), "0".to_string()]).is_err());
    }

    #[test]
    fn entry_all_translates_every_entry_point() {
        let args = parse(&["--entry".to_string(), "all".to_string()]).expect("all");
        assert!(args.entry.is_none());
        let args = parse(&["--entry".to_string(), "vs_main".to_string()]).expect("vertex");
        assert_eq!(args.entry.as_deref(), Some("vs_main"));
    }

    #[test]
    fn multisampled_is_a_flag_not_a_value() {
        let raw = vec!["--multisampled".to_string(), "--package".to_string()];
        // `--package` still needs its value, so parsing must fail after the
        // flag is consumed without swallowing the next argument.
        assert!(parse(&raw).is_err());
        let args = parse(&["--multisampled".to_string()]).expect("flag");
        assert!(args.multisampled);
    }

    /// The `RUSTFLAGS` value `closure_env` produced.
    fn closure_rustflags(env: &ClosureEnv) -> &str {
        env.set
            .iter()
            .find(|(key, _)| *key == "RUSTFLAGS")
            .map(|(_, value)| value.as_str())
            .expect("RUSTFLAGS is set")
    }

    /// The emit flag is appended to whatever the caller had, never replacing it:
    /// the CI shards set `-C link-arg=-fuse-ld=mold` and the closure build still
    /// needs it.
    #[test]
    fn emit_flags_are_appended_not_replaced() {
        assert_eq!(emit_ir_rustflags(None), "--emit=llvm-ir");
        assert_eq!(emit_ir_rustflags(Some("")), "--emit=llvm-ir");
        assert_eq!(emit_ir_rustflags(Some("   ")), "--emit=llvm-ir");
        assert_eq!(
            emit_ir_rustflags(Some("-C link-arg=-fuse-ld=mold")),
            "-C link-arg=-fuse-ld=mold --emit=llvm-ir"
        );
        // No leading or trailing blank from a padded inherited value.
        assert_eq!(
            emit_ir_rustflags(Some("  -C debuginfo=0  ")),
            "-C debuginfo=0 --emit=llvm-ir"
        );
    }

    /// The flag has to be in `RUSTFLAGS`. Cargo drops the target-scoped
    /// variable when `RUSTFLAGS` is set, which is how the CI test shard — where
    /// it *is* set — ended up with an empty closure while a developer shell
    /// worked. A build that puts the flag in `CARGO_TARGET_*_RUSTFLAGS` instead
    /// fails this test.
    #[test]
    fn the_emit_flag_goes_into_the_global_rustflags() {
        // A codegen flag the shader build legitimately inherits. A host link
        // flag (`-fuse-ld=…`) deliberately does not survive — `rust-lld`
        // rejects it — and is covered by the gpu-abi tests.
        let env = closure_env(Some("-C debuginfo=0"), None, &[]);
        let rustflags = closure_rustflags(&env);
        assert!(
            rustflags.contains("--emit=llvm-ir"),
            "the emit flag must be in RUSTFLAGS, got {rustflags:?}"
        );
        assert!(
            rustflags.contains("-C debuginfo=0"),
            "the caller's codegen flags must survive, got {rustflags:?}"
        );
        assert!(
            !env.set
                .iter()
                .any(|(key, _)| key.starts_with("CARGO_TARGET_")),
            "nothing may go into a target-scoped variable: cargo ignores it"
        );
    }

    /// A cached compilation answers without writing the `.ll` the closure is
    /// collected from, so the build must not run under a wrapper — and a
    /// coverage wrapper would instrument it, which wasm32 cannot link.
    #[test]
    fn the_cache_and_coverage_environment_is_removed_from_the_closure_build() {
        let env = closure_env(None, None, &[]);
        for key in ["RUSTC_WRAPPER", "SCCACHE_GHA_ENABLED", "CARGO_LLVM_COV"] {
            assert!(
                env.remove.iter().any(|name| name == key),
                "{key} must be removed: {env:?}"
            );
        }
        assert!(env.ignored_target_scoped.is_none());
    }

    /// `CARGO_ENCODED_RUSTFLAGS` outranks `RUSTFLAGS` in cargo, so a closure
    /// build that leaves it set loses the `--emit=llvm-ir` appended to
    /// `RUSTFLAGS` — and with it the `.ll` files the closure is collected from.
    /// The variable must be in the removal list, and the list must follow the
    /// coverage `PRE_EXISTING` member that `cargo-llvm-cov` adds when a wrapper
    /// (sccache in `coverage.yml`) was already configured.
    #[test]
    fn the_closure_build_drops_the_encoded_rustflags() {
        let env = closure_env(None, None, &[]);
        assert!(
            env.remove
                .iter()
                .any(|name| name == "CARGO_ENCODED_RUSTFLAGS"),
            "the encoded flags outrank RUSTFLAGS and must be removed: {env:?}"
        );
        let present = [
            "__CARGO_LLVM_COV_RUSTC_WRAPPER_PRE_EXISTING",
            "CARGO_TARGET_DIR",
        ];
        let env = closure_env(None, None, &present);
        assert!(
            env.remove
                .iter()
                .any(|name| name == "__CARGO_LLVM_COV_RUSTC_WRAPPER_PRE_EXISTING"),
            "the pre-existing-wrapper variable must be removed: {env:?}"
        );
        assert!(
            !env.remove.iter().any(|name| name == "CARGO_TARGET_DIR"),
            "the target directory is not a coverage variable: {env:?}"
        );
    }

    /// A target-scoped `-C opt-level` cannot apply to the closure build, and
    /// silently ignoring it would compile the dependencies differently from the
    /// shader crate's own IR. It is recorded so `compile_closure` can say so.
    #[test]
    fn a_target_scoped_rustflags_is_reported_as_ignored() {
        let env = closure_env(None, Some("-C opt-level=1"), &[]);
        assert_eq!(env.ignored_target_scoped.as_deref(), Some("-C opt-level=1"));
        let empty = closure_env(None, Some("  "), &[]);
        assert!(
            empty.ignored_target_scoped.is_none(),
            "an empty variable ignores nothing"
        );
    }

    /// `collect_closure_modules` keeps dependency modules and drops the
    /// package's own, in a stable order, so the artifact does not follow
    /// cargo's build-completion order.
    #[test]
    fn the_closure_collects_dependencies_and_drops_the_package() {
        let dir = std::env::temp_dir().join(format!("xtask-closure-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let guard = TempDir(dir.clone());
        let module = |name: &str, defines: bool| {
            let path = dir.join(format!("{name}.ll"));
            let body = if defines {
                "define dso_local float @f(float %x) {\nstart:\n  ret float %x\n}\n"
            } else {
                "; every function is #[inline(always)]\n"
            };
            std::fs::write(&path, body).expect("write module");
            path
        };
        let wave = module("ornis_gpu_wave-aaaa", true);
        let libm = module("libm-bbbb", true);
        let empty = module("ornis_gpu_shader-cccc", false);
        let own = module("ornis_gpu_shaders_cross_crate-dddd", true);
        // Cargo names the rlib `.rmeta` `lib<stem>.rmeta` while the sibling
        // `.ll` is plain `<stem>.ll`, which is exactly the mapping under test.
        let artifact = |name: &str, path: &std::path::Path| {
            let stem = path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .unwrap_or("");
            let meta = dir.join(format!("lib{stem}.rmeta"));
            std::fs::write(&meta, b"").expect("rmeta");
            serde_json::json!({
                "reason": "compiler-artifact",
                "target": { "name": name, "kind": ["lib"] },
                "filenames": [meta.to_string_lossy()],
            })
            .to_string()
        };
        // A host artifact (a proc-macro's dependency) has no `.ll`: the same
        // `lib` kind, but nothing next to its `.rmeta`.
        let host = {
            let path = dir.join("proc_macro2-eeee").with_extension("rmeta");
            serde_json::json!({
                "reason": "compiler-artifact",
                "target": { "name": "proc_macro2", "kind": ["lib"] },
                "filenames": [path.to_string_lossy()],
            })
            .to_string()
        };
        // Deliberately out of order, as a parallel build reports them.
        let stdout = [
            host,
            artifact("ornis_gpu_shaders_cross_crate", &own),
            artifact("ornis_gpu_wave", &wave),
            artifact("libm", &libm),
            artifact("ornis_gpu_shader", &empty),
        ]
        .join("\n");
        let found =
            collect_closure_modules(&stdout, "ornis-gpu-shaders-cross-crate").expect("collect");
        assert_eq!(
            found,
            vec![libm, wave],
            "deps sorted, the package's own module and empty modules dropped"
        );
        drop(guard);
    }

    /// Removes a scratch directory on drop, including when a test fails.
    struct TempDir(std::path::PathBuf);

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// A coverage run must not instrument the nested wasm32 build: wasm32 has no
    /// `profiler_builtins`, so `-C instrument-coverage` reaching it fails with
    /// `can't find crate for profiler_builtins`. That is what made Coverage
    /// Nightly red on master.
    #[test]
    fn coverage_instrumentation_is_stripped_from_the_nested_build() {
        let env = closure_env(Some("-C instrument-coverage -C codegen-units=1"), None, &[]);
        let rustflags = closure_rustflags(&env);
        assert!(
            !rustflags.contains("instrument-coverage"),
            "coverage instrumentation must be removed, got {rustflags:?}"
        );
        assert!(
            rustflags.contains("codegen-units=1"),
            "the rest of the flags must survive, got {rustflags:?}"
        );
        assert!(
            rustflags.contains("--emit=llvm-ir"),
            "the emit flag is still added, got {rustflags:?}"
        );
        // The profiler environment is removed too: a nested build without the
        // flag but with these set is still the coverage profile.
        for key in ["LLVM_PROFILE_FILE", "CARGO_LLVM_COV"] {
            assert!(
                env.remove.iter().any(|name| name == key),
                "{key} must be removed: {env:?}"
            );
        }
    }

    /// The hint only appears when coverage is involved, and it then says what
    /// to report: a build failure during a coverage run is not a broken shader.
    #[test]
    fn the_profiler_hint_appears_only_during_a_coverage_run() {
        assert_eq!(profiler_hint(false), "");
        let hint = profiler_hint(true);
        assert!(hint.contains("coverage instrumentation"), "{hint}");
        assert!(hint.contains("report the flags"), "{hint}");
    }

    /// `cargo-llvm-cov` instruments through its own `RUSTC_WRAPPER` and the
    /// `__CARGO_LLVM_COV_*` variables, so removing `-C instrument-coverage`
    /// from `RUSTFLAGS` alone is not enough: the nested wasm32 build would still
    /// be instrumented and fail on the missing `profiler_builtins`. The family is
    /// matched by prefix, so `present` is what supplies its members.
    #[test]
    fn the_coverage_wrapper_and_its_flags_are_removed() {
        let present = [
            "__CARGO_LLVM_COV_RUSTC_WRAPPER",
            "__CARGO_LLVM_COV_RUSTC_WRAPPER_RUSTFLAGS",
            "__CARGO_LLVM_COV_RUSTC_WRAPPER_CRATE_NAMES",
            "CARGO_LLVM_COV_SHOW_ENV",
        ];
        let env = closure_env(
            Some("-C instrument-coverage --cfg=coverage"),
            None,
            &present,
        );
        for key in [
            "RUSTC_WRAPPER",
            "RUSTC_WORKSPACE_WRAPPER",
            "__CARGO_LLVM_COV_RUSTC_WRAPPER",
            "__CARGO_LLVM_COV_RUSTC_WRAPPER_RUSTFLAGS",
            "__CARGO_LLVM_COV_RUSTC_WRAPPER_CRATE_NAMES",
            "LLVM_PROFILE_FILE",
            "CARGO_LLVM_COV",
        ] {
            assert!(
                env.remove.iter().any(|name| name == key),
                "{key} must be removed: {env:?}"
            );
        }
        let rustflags = closure_rustflags(&env);
        assert!(
            !rustflags.contains("instrument-coverage"),
            "got {rustflags:?}"
        );
        assert!(
            !rustflags.contains("--cfg=coverage"),
            "the coverage cfg is instrumentation too, got {rustflags:?}"
        );
        assert!(rustflags.contains("--emit=llvm-ir"), "got {rustflags:?}");
    }

    /// A `.rmeta` with no `.ll` beside it is skipped, not an error: a host
    /// build (a proc-macro's dependencies) reports the same `lib` kind and has
    /// no IR, and `parse_artifact` already filters it.
    #[test]
    fn a_rmeta_without_ir_is_not_a_closure_module() {
        let line = serde_json::json!({
            "reason": "compiler-artifact",
            "target": { "name": "proc_macro2", "kind": ["lib"] },
            "filenames": ["/nonexistent/libproc_macro2-aaaa.rmeta"],
        })
        .to_string();
        assert_eq!(
            parse_artifact(&line).expect("parse"),
            None,
            "no .ll next to the .rmeta means no module"
        );
    }

    /// Lines that are not `compiler-artifact` records — cargo prints progress
    /// and build-script output on the same stream — are ignored, not rejected.
    #[test]
    fn non_artifact_lines_are_ignored() {
        let stdout = "{\"reason\":\"build-script-executed\"}\nnot json at all\n";
        assert_eq!(
            collect_closure_modules(stdout, "some-package").expect("ignored"),
            Vec::<std::path::PathBuf>::new()
        );
    }

    /// The command the closure build actually spawns carries the emit flag in
    /// `RUSTFLAGS`, and marks `CARGO_ENCODED_RUSTFLAGS` removed. Cargo gives the
    /// encoded form precedence, so a build that left it set would drop
    /// `--emit=llvm-ir` and collect no modules at all — the exact failure that
    /// `cargo clean` in the error message hints at.
    #[test]
    fn the_closure_command_marks_the_encoded_rustflags_removed() {
        let args = parse(&[]).expect("defaults");
        let command = closure_command(
            std::ffi::OsStr::new("cargo"),
            &args,
            std::path::Path::new("."),
        );
        let env: std::collections::HashMap<_, _> = command
            .get_envs()
            .map(|(key, value)| (key.to_string_lossy().into_owned(), value))
            .collect();
        assert_eq!(
            env.get("CARGO_ENCODED_RUSTFLAGS"),
            Some(&None),
            "the encoded flags outrank RUSTFLAGS and must be removed: {env:?}"
        );
        let rustflags = env
            .get("RUSTFLAGS")
            .and_then(|value| *value)
            .and_then(|value| value.to_str())
            .expect("RUSTFLAGS is set");
        assert!(
            rustflags.contains("--emit=llvm-ir"),
            "the closure needs the emit flag: {rustflags:?}"
        );
        assert_eq!(env.get("RUSTC_WRAPPER"), Some(&None), "{env:?}");
        assert_eq!(env.get("RUSTC_WORKSPACE_WRAPPER"), Some(&None), "{env:?}");
    }
}
