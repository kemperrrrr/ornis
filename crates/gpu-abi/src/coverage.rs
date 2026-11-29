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
//! wrapper is instrumented whatever `RUSTFLAGS` says. Its markers are the
//! `__CARGO_LLVM_COV_*` and `CARGO_LLVM_COV*` families plus the wrapper
//! variables; the families are matched by prefix rather than by name, because
//! 0.8.7 adds a member when it finds a wrapper already configured
//! (`__CARGO_LLVM_COV_RUSTC_WRAPPER_PRE_EXISTING`, which is the `coverage.yml`
//! case with `RUSTC_WRAPPER=sccache`). The one variable it does not set —
//! `CARGO_ENCODED_RUSTFLAGS` — matters for a different reason: cargo gives it
//! precedence over `RUSTFLAGS`, so it has to go for the emit flag to apply.
//!
//! `scrub` removes all of it, and `wasm32_installed` / `wasm32_required` say
//! whether a missing target is a skip or a failure. The places that spawn a
//! nested `wasm32` build and call it are `xtask build-shaders` (both of its
//! builds, the first through `scrub` itself and the closure build through the
//! same variable list), `ornis-wasm2gpu-testkit::compile_wasm`, the `abi_parity`
//! gate and the `llvm2gpu` end-to-end tests. The outer test binary is still
//! measured; only the shader it compiles is not.

use std::process::Command;

/// Variable *prefixes* `cargo-llvm-cov` sets for the run it measures.
///
/// Matched by prefix rather than by exact name: 0.8.7 adds a variable when it
/// notices a pre-existing wrapper (`__CARGO_LLVM_COV_RUSTC_WRAPPER_PRE_EXISTING`,
/// which is what happens in `coverage.yml`, where `RUSTC_WRAPPER=sccache`), and
/// a fixed list would leave the next such variable behind.
pub const COVERAGE_ENV_PREFIXES: &[&str] = &["__CARGO_LLVM_COV_", "CARGO_LLVM_COV"];

/// Exact variables a nested build removes besides the prefixes.
///
/// The wrapper is how `cargo-llvm-cov` injects the instrumentation at all;
/// `RUSTC_WORKSPACE_WRAPPER` does the same for workspace members. The profile
/// file is the output of a measured run, meaningless for a nested build.
/// `SCCACHE_GHA_ENABLED` keeps a cache wrapper active even after
/// `RUSTC_WRAPPER` is gone.
pub const COVERAGE_ENV: &[&str] = &[
    "RUSTC_WRAPPER",
    "RUSTC_WORKSPACE_WRAPPER",
    "LLVM_PROFILE_FILE",
    // The bare marker: the prefix family below is `CARGO_LLVM_COV*`, and this
    // name has no suffix, so it needs its own entry.
    "CARGO_LLVM_COV",
    "SCCACHE_GHA_ENABLED",
];

/// Whether a variable name belongs to the coverage machinery.
#[must_use]
pub fn is_coverage_var(name: &str) -> bool {
    COVERAGE_ENV.contains(&name)
        || COVERAGE_ENV_PREFIXES
            .iter()
            .any(|prefix| name.starts_with(prefix))
}

/// The variables a nested build removes, from the names present in its
/// environment.
///
/// Pure, so a test can hand it the exact environment `cargo llvm-cov` produces
/// — including the `PRE_EXISTING` member that only appears when a wrapper was
/// already configured — instead of depending on what the test process happens
/// to carry. The known names are always included, so removal does not depend on
/// the caller's environment being complete.
#[must_use]
pub fn coverage_var_names<S: AsRef<str>>(present: impl IntoIterator<Item = S>) -> Vec<String> {
    let mut names: Vec<String> = COVERAGE_ENV
        .iter()
        .map(|name| (*name).to_string())
        .collect();
    for name in present {
        let name = name.as_ref();
        if is_coverage_var(name) {
            names.push(name.to_string());
        }
    }
    // `std::env::vars_os` yields an undefined order; sorting keeps the result
    // deterministic for the tests without changing what is removed.
    names.sort();
    names.dedup();
    names
}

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
/// orphaned `-C` is left to swallow the next flag. Host link flags
/// (`-C link-arg=-fuse-ld=…`) go too: a nested `wasm32` build links with
/// `rust-lld`, which rejects them. Everything else is kept, joined by single
/// spaces.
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

/// Strip the coverage and cache environment from `command`, and take the
/// instrumentation out of the flags it would inherit.
///
/// `CARGO_ENCODED_RUSTFLAGS` is dropped rather than rewritten: it is cargo's
/// encoded form (flags separated by `\x1f`) and outranks `RUSTFLAGS`, so
/// leaving it would re-introduce the caller's flags — the instrumentation among
/// them — and would also silently discard whatever the caller sets on
/// `RUSTFLAGS` afterwards. A nested build does not need the caller's flags at
/// all.
///
/// Returns the `RUSTFLAGS` value the build now runs with, so a caller can
/// replace it with its own (the testkit does: the guest needs a fixed
/// optimisation level, not the harness's).
pub fn scrub(command: &mut Command) -> String {
    let present: Vec<String> = std::env::vars_os()
        .filter_map(|(name, _)| name.to_str().map(str::to_string))
        .collect();
    for name in coverage_var_names(present) {
        command.env_remove(name);
    }
    // Not in the prefix list: it is not an `llvm-cov` variable, it is cargo's
    // own, and it outranks `RUSTFLAGS`.
    command.env_remove("CARGO_ENCODED_RUSTFLAGS");
    let inherited = std::env::var("RUSTFLAGS").unwrap_or_default();
    let scrubbed = without_coverage_instrumentation(&inherited);
    command.env("RUSTFLAGS", &scrubbed);
    scrubbed
}

/// The flags a nested `wasm32` build runs with, from the caller's flags.
///
/// For a caller that composes its own `RUSTFLAGS` on top instead of taking the
/// value `scrub` returns (`xtask` appends `--emit=llvm-ir`).
#[must_use]
pub fn scrubbed_flags(inherited: Option<&str>) -> String {
    without_coverage_instrumentation(inherited.unwrap_or_default())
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

    /// Every name `cargo-llvm-cov` 0.8.7 sets is recognised, including the one
    /// that only appears when a wrapper such as sccache was already configured
    /// (`coverage.yml` sets exactly that). A fixed list would miss it.
    #[test]
    fn every_coverage_variable_is_recognised_by_name() {
        for key in [
            "RUSTC_WRAPPER",
            "RUSTC_WORKSPACE_WRAPPER",
            "LLVM_PROFILE_FILE",
            "SCCACHE_GHA_ENABLED",
            "CARGO_LLVM_COV",
            "CARGO_LLVM_COV_SHOW_ENV",
            "CARGO_LLVM_COV_TARGET_DIR",
            "CARGO_LLVM_COV_BUILD_DIR",
            "__CARGO_LLVM_COV_RUSTC_WRAPPER",
            "__CARGO_LLVM_COV_RUSTC_WRAPPER_RUSTFLAGS",
            "__CARGO_LLVM_COV_RUSTC_WRAPPER_CRATE_NAMES",
            // Only present when the caller already had a wrapper.
            "__CARGO_LLVM_COV_RUSTC_WRAPPER_PRE_EXISTING",
        ] {
            assert!(is_coverage_var(key), "{key} must be recognised");
        }
        // A variable a nested build must keep: the emit path, the target dir.
        for key in ["CARGO_TARGET_DIR", "RUSTFLAGS", "CARGO_BUILD_JOBS"] {
            assert!(!is_coverage_var(key), "{key} must be kept");
        }
    }

    /// `scrub` is what the nested builds actually call, so the assertions are on
    /// the `Command` it was handed: every coverage variable marked removed, the
    /// encoded flags dropped, and `RUSTFLAGS` set to the stripped value.
    #[test]
    fn scrub_marks_the_coverage_environment_removed() {
        let mut command = Command::new("cargo");
        scrub(&mut command);
        let set: std::collections::HashMap<_, _> = command
            .get_envs()
            .map(|(key, value)| (key.to_string_lossy().into_owned(), value))
            .collect();
        for key in [
            "RUSTC_WRAPPER",
            "RUSTC_WORKSPACE_WRAPPER",
            "LLVM_PROFILE_FILE",
            "SCCACHE_GHA_ENABLED",
            "CARGO_LLVM_COV",
        ] {
            assert_eq!(
                set.get(key),
                Some(&None),
                "{key} must be marked removed, got {set:?}"
            );
        }
        assert_eq!(
            set.get("CARGO_ENCODED_RUSTFLAGS"),
            Some(&None),
            "the encoded flags outrank RUSTFLAGS and must be dropped"
        );
        assert!(
            set.contains_key("RUSTFLAGS"),
            "RUSTFLAGS must be set explicitly, got {set:?}"
        );
    }

    /// The variables chosen for removal are the prefix family, not a fixed list:
    /// `PRE_EXISTING` is what 0.8.7 adds when `RUSTC_WRAPPER=sccache` was
    /// already set, which is exactly the `coverage.yml` environment.
    #[test]
    fn the_removal_list_follows_the_prefix_not_a_fixed_list() {
        let present = [
            "__CARGO_LLVM_COV_RUSTC_WRAPPER_PRE_EXISTING",
            "__CARGO_LLVM_COV_SOMETHING_NEW",
            "RUSTOM_UNRELATED",
            "CARGO_TARGET_DIR",
        ];
        let names = coverage_var_names(present);
        assert!(
            names.iter().any(|name| name.ends_with("PRE_EXISTING")),
            "the pre-existing-wrapper variable must be removed: {names:?}"
        );
        assert!(
            names
                .iter()
                .any(|name| name == "__CARGO_LLVM_COV_SOMETHING_NEW"),
            "an unseen member of the family must be removed too: {names:?}"
        );
        assert!(
            !names.iter().any(|name| name == "CARGO_TARGET_DIR"),
            "a variable the nested build needs must stay: {names:?}"
        );
        assert!(
            !names.iter().any(|name| name == "RUSTOM_UNRELATED"),
            "an unrelated variable must stay: {names:?}"
        );
        // Every known name is included even when absent from the caller.
        for key in COVERAGE_ENV {
            assert!(names.iter().any(|name| name == key), "{key} missing");
        }
    }

    /// The value `scrub` puts in `RUSTFLAGS` is the caller's flags with the
    /// instrumentation gone — not an empty string that would drop a flag the
    /// nested build needs.
    #[test]
    fn scrub_keeps_the_caller_flags_that_are_not_instrumentation() {
        let mut command = Command::new("cargo");
        let returned = scrub(&mut command);
        assert!(!returned.contains("instrument-coverage"), "{returned}");
        // The value the command carries is the one returned.
        let (_, value) = command
            .get_envs()
            .find(|(key, _)| *key == "RUSTFLAGS")
            .expect("RUSTFLAGS is set");
        assert_eq!(
            value.and_then(|value| value.to_str()),
            Some(returned.as_str())
        );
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
