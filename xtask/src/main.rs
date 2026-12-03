//! Ornis build/task automation (cargo-xtask pattern, no shell required).
//!
//! Usage:
//!   cargo xtask editor  [--skip-wasm] [--editor-dir `<path>`]
//!   cargo xtask e2e [--port 3420] [--out `<dir>`]
//!   cargo xtask quality [--ci] [--full] [--bench] [--everything] [--only `<ids>`] [--list-stages]
//!   cargo xtask fuzz `<target>` [-- `<libfuzzer args>`]
//!   cargo xtask mutants [-- `<cargo-mutants args>`]
//!   cargo xtask install-hooks
//!   cargo xtask pre-push [`<remote-name>` `<url>`]   (git hook; reads stdin)
//!   cargo editor   [--skip-wasm] [--editor-dir `<path>`]   (alias)
//!
//! `editor` builds the WASM viewport (wasm-pack) and runs the engine with the
//! remote editor server. Cross-platform: everything goes through
//! std::process::Command without a shell.

mod build_shaders;
mod e2e;
mod prepush;
mod quality;

use std::path::{Path, PathBuf};
use std::process::{exit, Command};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first() else {
        usage(2);
    };
    match cmd.as_str() {
        "editor" => editor(&args[1..]),
        "build-shaders" => build_shaders::build_shaders(&args[1..]),
        "e2e" => e2e::e2e(&args[1..]),
        "quality" => quality::quality(&args[1..]),
        "fuzz" => quality::fuzz(&args[1..]),
        "mutants" => quality::mutants(&args[1..]),
        "install-hooks" => install_hooks(),
        "pre-push" => prepush::pre_push(&args[1..]),
        "-h" | "--help" | "help" => usage(0),
        other => {
            eprintln!("xtask: unknown task '{other}'");
            usage(2);
        }
    }
}

fn usage(code: i32) -> ! {
    eprintln!(
        "xtask — Ornis task runner\n\
         \n\
         TASKS:\n  \
         editor [--skip-wasm] [--editor-dir <path>]\n      \
         Build the WASM viewport (wasm-pack) and launch the engine\n      \
         with the remote editor at http://127.0.0.1:3420\n      \
         --skip-wasm    reuse the existing editor-v2/pkg build\n      \
          --editor-dir   editor frontend directory (default: <workspace>/editor-v2)\n  \
           build-shaders [--package ornis-gpu-shaders] [--entry cs_main]\n                         [--opt 1] [--out target/shaders]\n                         [--artifact <wgsl>] [--check]\n                         [--allow-skipped-entries]\n      \
          Compile a no_std shader crate with cargo, translate its LLVM IR\n      \
          to WGSL/SPIR-V, and write/check the checked-in renderer artifact.\n      \
          A skipped entry fails the build unless --allow-skipped-entries is set.\n  \
           e2e [--port 3420] [--out <dir>]\n      \
          Manual live-pixel e2e for the WASM viewport (honest SKIP\n      \
          without a browser/WebGPU adapter; see docs/WASM_PIXEL_E2E.md)\n  \
          quality [--ci] [--full] [--bench] [--everything] [--only <ids>] [--list-stages]\n      \
                   Quality gate: fmt, clippy, rustqual, test, audit, deny, outdated (level 1);\n      \
                   --ci adds rustdoc + wasm32 check (the exact set CI shards run);\n      \
                   --full adds llvm-cov coverage + bench compile-check (level 2);\n      \
                   --bench runs the full criterion suite (long);\n      \
                   --everything = --ci + --full + --bench + mutants + fuzz smoke;\n      \
                   --only a,b runs a CI shard subset (see --list-stages)\n  \
         fuzz <target> [-- <args>]\n      \
         Run a cargo-fuzz target (scene_ron, materialx_parse, editor_command) via +nightly\n  \
          mutants [-- <args>]\n      \
          Run cargo-mutants against ornis-core\n  \
          pre-push [<remote-name> <url>]\n      \
          Hook entry: check packages touched by the pre-push ref list\n      \
          on stdin (ORNIS_PREPUSH_FULL=1 checks the whole workspace;\n      \
          ORNIS_HOOK_FULL=1 adds clippy + wasm32)\n  \
          install-hooks\n      \
          Install .githooks/pre-push into .git/hooks (fmt + check of\n      \
          crates touched by the push; ORNIS_PREPUSH_FULL=1 for a full\n      \
          workspace check; ORNIS_HOOK_FULL=1 adds clippy + wasm32)"
     );
    exit(code);
}

/// Copy the committed `.githooks/` scripts into `.git/hooks/` (git does
/// not execute hooks from the worktree). Opt-in per clone; rerun after
/// pulling hook updates. The installed hook formats the tree and checks
/// only crates touched by the push.
fn install_hooks() {
    let root = workspace_root();
    let src = root.join(".githooks/pre-push");
    let dst = root.join(".git/hooks/pre-push");
    if !src.is_file() {
        eprintln!("xtask: .githooks/pre-push not found");
        exit(1);
    }
    std::fs::copy(&src, &dst).unwrap_or_else(|e| {
        eprintln!("xtask: cannot install hook: {e}");
        exit(1);
    });
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        /// Executable bit for the installed pre-push hook (`rwxr-xr-x`).
        const HOOK_MODE: u32 = 0o755;
        std::fs::set_permissions(&dst, std::fs::Permissions::from_mode(HOOK_MODE)).unwrap_or_else(
            |e| {
                eprintln!("xtask: cannot chmod hook: {e}");
                exit(1);
            },
        );
    }
    eprintln!(
        "xtask: installed pre-push hook (scoped crate check in target/hook; \
         ORNIS_PREPUSH_FULL=1 for a workspace check; ORNIS_HOOK_FULL=1 for clippy + wasm32)"
    );
}

pub(crate) fn workspace_root() -> PathBuf {
    // xtask/Cargo.toml lives one level below the workspace root.
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub(crate) fn run(cmd: &mut Command, what: &str) {
    let status = match cmd.status() {
        Ok(status) => status,
        Err(e) => {
            eprintln!("xtask: failed to spawn {what}: {e}");
            exit(1);
        }
    };
    if !status.success() {
        eprintln!("xtask: {what} failed with {status}");
        exit(status.code().unwrap_or(1));
    }
}

fn which(program: &str) -> bool {
    Command::new(program)
        .arg("--version")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn editor(args: &[String]) {
    let mut skip_wasm = false;
    let mut editor_dir: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--skip-wasm" => skip_wasm = true,
            "--editor-dir" => {
                i += 1;
                editor_dir = Some(
                    args.get(i)
                        .unwrap_or_else(|| {
                            eprintln!("xtask: --editor-dir requires a path");
                            exit(2);
                        })
                        .clone(),
                );
            }
            "-h" | "--help" => usage(0),
            other => {
                eprintln!("xtask: unknown flag '{other}'");
                usage(2);
            }
        }
        i += 1;
    }

    let root = workspace_root();
    let editor_dir = editor_dir
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("editor-v2"));
    let editor_dir = std::fs::canonicalize(&editor_dir).unwrap_or_else(|e| {
        eprintln!(
            "xtask: editor dir '{}' not found: {e}",
            editor_dir.display()
        );
        exit(1);
    });

    // ── 1. WASM build ────────────────────────────────────────────────
    if skip_wasm {
        eprintln!("xtask: skipping wasm build (--skip-wasm)");
    } else {
        if !which("wasm-pack") {
            eprintln!(
                "xtask: wasm-pack not found in PATH.\n\
                 Install it with:  cargo install wasm-pack\n\
                 (or pass --skip-wasm to reuse the existing editor-v2/pkg build)"
            );
            exit(1);
        }
        let out_dir = editor_dir.join("pkg");
        eprintln!(
            "xtask: wasm-pack build crates/wasm --target web --out-dir {}",
            out_dir.display()
        );
        run(
            Command::new("wasm-pack")
                .arg("build")
                .arg(root.join("crates/wasm"))
                .arg("--target")
                .arg("web")
                .arg("--out-dir")
                .arg(&out_dir)
                .current_dir(&root),
            "wasm-pack build",
        );
        let web_out_dir = editor_dir.join("pkg-web");
        eprintln!(
            "xtask: wasm-pack build crates/editor-web --target web --out-dir {}",
            web_out_dir.display()
        );
        run(
            Command::new("wasm-pack")
                .arg("build")
                .arg(root.join("crates/editor-web"))
                .arg("--target")
                .arg("web")
                .arg("--out-dir")
                .arg(&web_out_dir)
                .current_dir(&root),
            "wasm-pack build (editor-web)",
        );
    }

    // ── 2. Run the engine with the remote editor ─────────────────────
    eprintln!(
        "xtask: cargo run --features editor-only (editor dir: {})",
        editor_dir.display()
    );
    run(
        Command::new("cargo")
            .arg("run")
            .arg("--features")
            .arg("editor-only")
            .arg("--")
            .arg("--editor-dir")
            .arg(&editor_dir)
            .current_dir(&root),
        "cargo run --features editor-only",
    );
}
