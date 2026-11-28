//! Keeping coverage instrumentation out of nested `wasm32` builds.
//!
//! The test suites build small crates for `wasm32-unknown-unknown` from inside
//! a running test. Under `cargo llvm-cov` that nested build inherits the
//! instrumentation, and `wasm32` ships no `profiler_builtins`, so it fails with
//! `error[E0463]: can't find crate for \`profiler_builtins\`` — which is what
//! kept Coverage Nightly red.
//!
//! Removing `-C instrument-coverage` from `RUSTFLAGS` is not enough.
//! `cargo-llvm-cov` (0.8.7, the pin in `coverage.yml`) instruments through its
//! own `RUSTC_WRAPPER` and hands that wrapper the flags in
//! `__CARGO_LLVM_COV_RUSTC_WRAPPER_RUSTFLAGS`, so a build that keeps the
//! wrapper is instrumented whatever `RUSTFLAGS` says. It also sets
//! `CARGO_ENCODED_RUSTFLAGS`, which outranks `RUSTFLAGS`.
//!
//! `scrub` removes all of it, and `wasm32_installed` / `wasm32_required` say
//! whether a missing target is a skip or a failure. Every place that spawns a nested `wasm32` build
//! — `xtask build-shaders`, `ornis-wasm2gpu-testkit::compile_wasm`, the
//! `abi_parity` gate, the `llvm2gpu` end-to-end tests — calls it, so the list
//! has one definition. The outer test binary is still measured; only the shader
//! it compiles is not.

use std::process::Command;

/// Variables `cargo-llvm-cov` sets for the run it measures.
///
/// The wrapper is the important one: `RUSTC_WRAPPER`/`RUSTC_WORKSPACE_WRAPPER`
/// is how 0.8.7 injects the instrumentation at all, and the `__CARGO_LLVM_COV_*`
/// variables carry the flags it passes to that wrapper.
pub const COVERAGE_ENV: &[&str] = &[
    "RUSTC_WRAPPER",
    "RUSTC_WORKSPACE_WRAPPER",
    "LLVM_PROFILE_FILE",
    "CARGO_LLVM_COV",
    "CARGO_LLVM_COV_SHOW_ENV",
    "CARGO_LLVM_COV_TARGET_DIR",
    "CARGO_LLVM_COV_BUILD_DIR",
    "__CARGO_LLVM_COV_RUSTC_WRAPPER",
    "__CARGO_LLVM_COV_RUSTC_WRAPPER_RUSTFLAGS",
    "__CARGO_LLVM_COV_RUSTC_WRAPPER_CRATE_NAMES",
];

/// The build-cache wrapper, unrelated to coverage, that a nested build must not
/// inherit either: a cached compilation writes no `.ll` and no `.wasm`, so an
/// artifact-reading test would find nothing.
pub const CACHE_WRAPPER_ENV: &[&str] = &["RUSTC_WRAPPER", "SCCACHE_GHA_ENABLED"];

/// Whether a coverage run is active, from the values of the variables that mark
/// it.
///
/// A pure function of the environment so callers (and tests) can pass fixed
/// values instead of reading the process: `llvm_profile_file` is
/// `LLVM_PROFILE_FILE`, `cargo_llvm_cov` is `CARGO_LLVM_COV`, and
/// `rustflags` is `RUSTFLAGS` (the `--no-rustc-wrapper` mode instruments through
/// the flags instead of the wrapper).
#[must_use]
pub fn is_coverage_run(
    llvm_profile_file: Option<&str>,
    cargo_llvm_cov: Option<&str>,
    rustflags: Option<&str>,
) -> bool {
    llvm_profile_file.is_some()
        || cargo_llvm_cov.is_some()
        || rustflags.is_some_and(|flags| flags.contains("instrument-coverage"))
}

/// Whether this process runs under `cargo llvm-cov`.
#[must_use]
pub fn coverage_active() -> bool {
    let read = |key: &str| std::env::var(key).ok();
    is_coverage_run(
        read("LLVM_PROFILE_FILE").as_deref(),
        read("CARGO_LLVM_COV").as_deref(),
        read("RUSTFLAGS").as_deref(),
    )
}

/// Remove coverage instrumentation from a flag string.
///
/// `cargo-llvm-cov` adds two things: the instrumentation itself
/// (`-C instrument-coverage`, or the nightly `-Zinstrument-coverage`) and the
/// `--cfg=coverage` that lets code branch on being measured. Both go — a nested
/// shader build compiled with `cfg(coverage)` but no profiler runtime is still
/// a build nobody wants. The `-C` that introduced the flag goes with it, so no
/// orphaned `-C` is left to swallow the next flag. Everything else is kept,
/// joined by single spaces.
#[must_use]
pub fn without_coverage_instrumentation(flags: &str) -> String {
    let mut kept: Vec<&str> = Vec::new();
    let mut tokens = flags.split_whitespace().peekable();
    while let Some(token) = tokens.next() {
        match token {
            "-C" if tokens.peek() == Some(&"instrument-coverage") => {
                tokens.next();
            }
            "-Zinstrument-coverage" | "--cfg=coverage" => {}
            // Host link flags: a nested wasm32 build links with `rust-lld`,
            // which rejects `-fuse-ld=…` (and the mold/bfd choice means nothing
            // there). They are only meaningful for the host binary the test
            // harness itself is.
            _ if token.starts_with("-Clink-arg=-fuse-ld=") => {}
            "-C" if tokens
                .peek()
                .is_some_and(|next| next.starts_with("link-arg=-fuse-ld=")) =>
            {
                tokens.next();
            }
            _ => kept.push(token),
        }
    }
    kept.join(" ")
}

/// Every variable a nested `wasm32` build removes.
#[must_use]
pub fn removed_vars() -> Vec<&'static str> {
    COVERAGE_ENV
        .iter()
        .chain(CACHE_WRAPPER_ENV)
        .copied()
        .collect()
}

/// The flags a nested `wasm32` build runs with, from the caller's flags.
///
/// For a caller that composes its own `RUSTFLAGS` on top (`xtask` appends
/// `--emit=llvm-ir`, the testkit sets its own optimisation level).
#[must_use]
pub fn scrubbed_flags(inherited: Option<&str>) -> String {
    without_coverage_instrumentation(inherited.unwrap_or_default())
}

/// Strip the coverage and cache environment from `command`, and take the
/// instrumentation out of the flags it would inherit.
///
/// `CARGO_ENCODED_RUSTFLAGS` is dropped rather than rewritten: it is the
/// encoded form (flags separated by `\x1f`) and outranks `RUSTFLAGS`, so
/// leaving it would re-introduce the instrumentation the `RUSTFLAGS` rewrite
/// just removed. A nested build does not need the caller's flags at all.
///
/// Returns the `RUSTFLAGS` value the build now runs with, for a caller that
/// wants to append its own (`xtask` adds `--emit=llvm-ir`). The caller should
/// set that value on `command` itself, or read it back from the environment
/// `Command` was built with.
pub fn scrub(command: &mut Command) -> String {
    for key in removed_vars() {
        command.env_remove(key);
    }
    command.env_remove("CARGO_ENCODED_RUSTFLAGS");
    let inherited = std::env::var("RUSTFLAGS").unwrap_or_default();
    let scrubbed = without_coverage_instrumentation(&inherited);
    command.env("RUSTFLAGS", &scrubbed);
    scrubbed
}

/// Whether the `wasm32-unknown-unknown` target is installed for this toolchain.
///
/// The sysroot directory, not `rustc --print target-list`: that lists every
/// target rustc *knows* and includes wasm32 on a toolchain where `rustup target
/// add` was never run. Same criterion as `xtask::quality::wasm_target_installed`
/// (`rustup target list --installed`), without requiring rustup.
// qual:api — nested-build guard; in-tree callers are the integration tests, and
// this crate's wasm32 target (checked in CI) never compiles them.
#[must_use]
pub fn wasm32_installed() -> bool {
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let Ok(output) = Command::new(rustc).args(["--print", "sysroot"]).output() else {
        return false;
    };
    output.status.success()
        && std::path::Path::new(String::from_utf8_lossy(&output.stdout).trim())
            .join("lib/rustlib/wasm32-unknown-unknown")
            .is_dir()
}

/// Whether this environment requires the wasm32 target to be installed.
///
/// `ORNIS_REQUIRE_WASM` is set by the shards that run `rustup target add
/// wasm32-unknown-unknown`; `ORNIS_REQUIRE_GPU` implies it, because the GPU
/// parity gates compile a wasm32 kernel. Coverage Nightly sets the latter, so it
/// requires the target too and installs it. Only an environment that sets
/// neither — a developer shell — may skip.
// qual:api — nested-build guard; in-tree callers are the integration tests.
#[must_use]
pub fn wasm32_required() -> bool {
    std::env::var_os("ORNIS_REQUIRE_GPU").is_some()
        || std::env::var_os("ORNIS_REQUIRE_WASM").is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Both spellings go, with the `-C` that introduced them; unrelated flags
    /// survive a round trip through the token filter.
    #[test]
    fn every_spelling_of_the_instrumentation_flag_is_stripped() {
        let strip = without_coverage_instrumentation;
        assert_eq!(strip("-C instrument-coverage"), "");
        assert_eq!(strip("-Zinstrument-coverage"), "");
        assert_eq!(
            strip("-Zinstrument-coverage -C opt-level=1"),
            "-C opt-level=1"
        );
        assert_eq!(
            strip("-C  instrument-coverage  -C debuginfo=0"),
            "-C debuginfo=0"
        );
        assert_eq!(strip("-C link-arg=-fuse-ld=mold"), "");
        assert_eq!(strip(""), "");
        assert_eq!(
            strip("-C instrument-coverage --cfg=coverage -C opt-level=1"),
            "-C opt-level=1"
        );
        assert_eq!(strip("--cfg=coverage"), "");
        // Host link-arg flags do not apply to a wasm32 link.
        assert_eq!(strip("-Clink-arg=-fuse-ld=lld"), "");
        assert_eq!(
            strip("-C link-arg=-fuse-ld=mold -C opt-level=1"),
            "-C opt-level=1"
        );
        assert_eq!(
            strip("-C link-arg=-Wl,--gc-sections -C opt-level=1"),
            "-C link-arg=-Wl,--gc-sections -C opt-level=1",
            "other link arguments are the caller's business"
        );
    }

    /// `cargo-llvm-cov` 0.8.7 instruments through its wrapper, so the wrapper
    /// and the variables it reads must be removed; so must the cache wrapper,
    /// which would answer without writing the artifact a test reads back.
    #[test]
    fn the_coverage_and_cache_environment_is_removed() {
        let removed: Vec<&str> = COVERAGE_ENV
            .iter()
            .chain(CACHE_WRAPPER_ENV)
            .copied()
            .collect();
        for key in [
            "RUSTC_WRAPPER",
            "RUSTC_WORKSPACE_WRAPPER",
            "LLVM_PROFILE_FILE",
            "CARGO_LLVM_COV",
            "__CARGO_LLVM_COV_RUSTC_WRAPPER",
            "__CARGO_LLVM_COV_RUSTC_WRAPPER_RUSTFLAGS",
            "__CARGO_LLVM_COV_RUSTC_WRAPPER_CRATE_NAMES",
            "SCCACHE_GHA_ENABLED",
        ] {
            assert!(
                removed.contains(&key),
                "{key} must be removed, got {removed:?}"
            );
        }
        // `CARGO_ENCODED_RUSTFLAGS` is dropped by the command scrub itself.
        assert!(!removed.contains(&"CARGO_ENCODED_RUSTFLAGS"));
    }

    /// The two entry points agree: a caller that composes its own flags gets
    /// the same stripping as one that hands the command over.
    #[test]
    fn both_entry_points_strip_the_same_flags() {
        let flags = "-C instrument-coverage -C codegen-units=1";
        assert_eq!(
            scrubbed_flags(Some(flags)),
            "-C codegen-units=1",
            "the caller's own flags survive"
        );
        assert_eq!(scrubbed_flags(None), "");
        assert_eq!(scrubbed_flags(Some("")), "");
    }

    /// Detection is decided by the values, not by the process environment, so
    /// each marker is checked on its own.
    #[test]
    fn a_coverage_run_is_recognised_by_any_of_its_markers() {
        assert!(!is_coverage_run(None, None, None));
        assert!(!is_coverage_run(None, None, Some("-C opt-level=1")));
        assert!(is_coverage_run(Some("/tmp/x.profraw"), None, None));
        assert!(is_coverage_run(None, Some("1"), None));
        assert!(is_coverage_run(None, None, Some("-C instrument-coverage")));
        // The nightly spelling counts too.
        assert!(is_coverage_run(None, None, Some("-Zinstrument-coverage")));
    }
}
