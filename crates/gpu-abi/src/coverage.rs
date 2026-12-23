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
//! `scrub` removes all of it and keeps the caller's remaining flags.
//! `nested_build_removals` is the same list for a caller that composes its own
//! `RUSTFLAGS` (the closure build), and `wasm32_installed` / `wasm32_required`
//! say whether a missing target is a skip or a failure. The places that spawn a
//! nested `wasm32` build are `xtask build-shaders` (its shader build through
//! `scrub`, its closure build through `nested_build_removals`),
//! `ornis-wasm2gpu-testkit::compile_wasm`, the `abi_parity` gate and the
//! `llvm2gpu` end-to-end tests, which all call `scrub`. The outer test binary is
//! still measured; only the shader it compiles is not.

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
///
/// These are always removed, whether or not the calling process has them: a
/// nested build states its environment positively rather than inheriting an
/// unknown one. That is why `CARGO_LLVM_COV` is listed even though the
/// `CARGO_LLVM_COV` prefix would also match the bare name.
pub const COVERAGE_ENV: &[&str] = &[
    "RUSTC_WRAPPER",
    "RUSTC_WORKSPACE_WRAPPER",
    "LLVM_PROFILE_FILE",
    "CARGO_LLVM_COV",
    "SCCACHE_GHA_ENABLED",
];

/// Cargo's encoded flags: the `\x1f`-separated form that outranks `RUSTFLAGS`.
///
/// Not an `llvm-cov` variable — `cargo-llvm-cov` 0.8.7 does not set it — but a
/// nested build must drop it all the same: cargo prefers it, so anything a
/// caller puts there (instrumentation included) would silently replace the
/// `RUSTFLAGS` the build composes.
pub const ENCODED_RUSTFLAGS: &str = "CARGO_ENCODED_RUSTFLAGS";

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

/// Every variable a nested `wasm32` build removes, given the names present.
///
/// The single list both `scrub` and the closure build use: the coverage
/// families by prefix, the exact names above (always, present or not), and
/// [`ENCODED_RUSTFLAGS`]. Keeping it in one function is what stops the closure
/// build and the other nested builds from drifting apart again.
#[must_use]
pub fn nested_build_removals<S: AsRef<str>>(present: impl IntoIterator<Item = S>) -> Vec<String> {
    let mut names = coverage_var_names(present);
    names.push(ENCODED_RUSTFLAGS.to_string());
    names.sort();
    names.dedup();
    names
}

/// Apply the removal list and the flag stripping to an inherited environment.
///
/// The pure core of [`scrub`]: `inherited_rustflags` is the caller's
/// `RUSTFLAGS`, `present` the variable names in its environment. Returns the
/// names to remove and the `RUSTFLAGS` value the nested build should use.
///
/// The caller's flags *are* kept — minus the instrumentation, `--cfg=coverage`
/// and host link flags, which `wasm32` cannot link. `xtask`'s shader build
/// relies on that: it wants the workspace's codegen flags, just not the
/// coverage wrapper's.
#[must_use]
pub fn scrub_plan(
    inherited_rustflags: Option<&str>,
    present: impl IntoIterator<Item = impl AsRef<str>>,
) -> (Vec<String>, String) {
    (
        nested_build_removals(present),
        without_coverage_instrumentation(inherited_rustflags.unwrap_or_default()),
    )
}

/// Strip the coverage and cache environment from `command`, and take the
/// instrumentation out of the flags it would inherit.
///
/// The caller's flags are kept, minus the instrumentation, `--cfg=coverage` and
/// host link flags — a nested `wasm32` build wants the workspace's codegen
/// flags but not the coverage wrapper's, and not `-fuse-ld`, which `rust-lld`
/// rejects. `CARGO_ENCODED_RUSTFLAGS` is dropped rather than rewritten: cargo
/// gives it precedence over `RUSTFLAGS`, so leaving it would discard whatever
/// this function sets next.
///
/// Returns the `RUSTFLAGS` value the build now runs with, so a caller can
/// replace it with its own (the testkit does: the guest needs a fixed
/// optimisation level, not the harness's).
pub fn scrub(command: &mut Command) -> String {
    let present: Vec<String> = std::env::vars_os()
        .filter_map(|(name, _)| name.to_str().map(str::to_string))
        .collect();
    let inherited = std::env::var("RUSTFLAGS").ok();
    let (remove, rustflags) = scrub_plan(inherited.as_deref(), present);
    for name in remove {
        command.env_remove(name);
    }
    command.env("RUSTFLAGS", &rustflags);
    rustflags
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
/// wasm32-unknown-unknown`; a GPU requirement ([`crate::gpu_required`], the
/// `ORNIS_REQUIRE_GPU` contract of [`crate::gpu_env`]) implies it, because the
/// GPU parity gates compile a wasm32 kernel. Coverage Nightly sets the latter,
/// so it requires the target too and installs it. Only an environment that
/// sets neither — a developer shell — may skip.
// qual:api — nested-build guard; in-tree callers are the integration tests.
#[must_use]
pub fn wasm32_required() -> bool {
    crate::gpu_required() || std::env::var_os("ORNIS_REQUIRE_WASM").is_some()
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
        // Fixed inputs, not the process environment: the point of the test is
        // that a caller's codegen flags survive while the instrumentation does
        // not. `run_cargo_rustc` depends on exactly this.
        let (_, rustflags) = scrub_plan(
            Some("-C debuginfo=0 -C instrument-coverage --cfg=coverage"),
            ["RUSTC_WRAPPER"],
        );
        assert_eq!(rustflags, "-C debuginfo=0", "got {rustflags:?}");
        assert!(!rustflags.contains("instrument-coverage"), "{rustflags}");
        assert!(!rustflags.contains("--cfg=coverage"), "{rustflags}");

        // A caller with no flags gets an empty value, not a missing one.
        let (_, empty) = scrub_plan(None, std::iter::empty::<&str>());
        assert_eq!(empty, "");

        // And the command a caller hands over carries that same value.
        let mut command = Command::new("cargo");
        let returned = scrub(&mut command);
        let (_, value) = command
            .get_envs()
            .find(|(key, _)| *key == "RUSTFLAGS")
            .expect("RUSTFLAGS is set");
        assert_eq!(
            value.and_then(|value| value.to_str()),
            Some(returned.as_str()),
            "the command must run with the value `scrub` returns"
        );
    }

    /// `nested_build_removals` is the one full list: the coverage families by
    /// prefix, the exact names whether present or not, and cargo's encoded
    /// flags. The closure build uses it, so it must not drift from `scrub`.
    #[test]
    fn the_nested_build_list_holds_every_variable_and_the_encoded_flags() {
        let names = nested_build_removals(["__CARGO_LLVM_COV_RUSTC_WRAPPER_PRE_EXISTING"]);
        // Written out independently of the implementation, and compared whole:
        // a membership loop would not notice a variable the list stopped
        // removing, only one it never had.
        let expected = [
            "CARGO_ENCODED_RUSTFLAGS",
            "CARGO_LLVM_COV",
            "LLVM_PROFILE_FILE",
            "RUSTC_WORKSPACE_WRAPPER",
            "RUSTC_WRAPPER",
            "SCCACHE_GHA_ENABLED",
            "__CARGO_LLVM_COV_RUSTC_WRAPPER_PRE_EXISTING",
        ];
        assert_eq!(names, expected, "the nested-build list changed");
        // A member of the family the caller did not have is not invented, and a
        // variable the nested build needs is not removed.
        assert!(
            !names.iter().any(|name| name == "CARGO_TARGET_DIR"),
            "the target directory is not a coverage variable: {names:?}"
        );
        // `scrub` and the closure build both go through this list, so a name
        // added here reaches both; the plan is what proves that wiring.
        let (planned, rustflags) = scrub_plan(
            Some("-C instrument-coverage -C debuginfo=0"),
            ["__CARGO_LLVM_COV_RUSTC_WRAPPER_PRE_EXISTING"],
        );
        assert_eq!(planned, expected, "the plan must carry the same list");
        assert_eq!(rustflags, "-C debuginfo=0");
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
