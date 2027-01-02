#!/usr/bin/env python3
"""Decide whether the Cull BVH workflow should run for a git diff.

Computes the transitive workspace dependency closure (normal, dev, and build
dependencies) of `ornis-render` and `ornis-render-tests` via `cargo metadata`,
plus shared workspace/toolchain/workflow files.

Fails open (`run=true`) on any error (missing git history, `cargo metadata`
failure, workflow_dispatch, etc.) so benchmarks are never silently skipped.
"""

from __future__ import annotations

import json
import os
import subprocess
import sys
from pathlib import Path

ROOT_CRATES = ("ornis-render", "ornis-render-tests")

SHARED_EXACT = {
    "Cargo.toml",
    "Cargo.lock",
    "rust-toolchain.toml",
    ".github/workflows/cull-bvh.yml",
    ".github/scripts/cull-bvh-iai-check.py",
    ".github/scripts/cull-bvh-wall-check.py",
    ".github/scripts/frame-cull-ab-check.py",
    ".github/scripts/cull-bvh-should-run.py",
}

SHARED_PREFIXES = (".cargo/",)


def emit(run: bool, reason: str) -> int:
    val = "true" if run else "false"
    print(f"cull-bvh should-run={val}: {reason}")
    gh_out = os.environ.get("GITHUB_OUTPUT")
    if gh_out:
        with open(gh_out, "a", encoding="utf-8") as fh:
            fh.write(f"run={val}\n")
            fh.write(f"reason={reason}\n")
    return 0


def transitive_crate_prefixes() -> list[str]:
    proc = subprocess.run(
        ["cargo", "metadata", "--no-deps", "--format-version", "1"],
        check=True,
        capture_output=True,
        text=True,
    )
    meta = json.loads(proc.stdout)
    workspace_root = Path(meta["workspace_root"]).resolve()
    by_name = {pkg["name"]: pkg for pkg in meta["packages"]}

    missing = [name for name in ROOT_CRATES if name not in by_name]
    if missing:
        raise RuntimeError(f"root crates not found in cargo metadata: {missing}")

    visited: set[str] = set()
    queue = list(ROOT_CRATES)
    while queue:
        cur = queue.pop(0)
        if cur in visited:
            continue
        visited.add(cur)
        for dep in by_name[cur].get("dependencies", []):
            dep_name = dep.get("name")
            if dep_name in by_name and dep_name not in visited:
                queue.append(dep_name)

    prefixes: list[str] = []
    for name in sorted(visited):
        crate_dir = Path(by_name[name]["manifest_path"]).resolve().parent
        rel = crate_dir.relative_to(workspace_root).as_posix().rstrip("/")
        prefixes.append(f"{rel}/")
    return prefixes


def changed_files(base: str, head: str, three_dot: bool) -> list[str]:
    if not base or set(base) == {"0"} or not head:
        raise RuntimeError(f"invalid git range: base={base!r}, head={head!r}")
    spec = f"{base}...{head}" if three_dot else f"{base}..{head}"
    proc = subprocess.run(
        ["git", "diff", "--name-only", spec],
        check=True,
        capture_output=True,
        text=True,
    )
    return [line.strip() for line in proc.stdout.splitlines() if line.strip()]


def matches(path: str, crate_prefixes: list[str]) -> bool:
    if path in SHARED_EXACT:
        return True
    if any(path.startswith(prefix) for prefix in SHARED_PREFIXES):
        return True
    return any(path.startswith(prefix) for prefix in crate_prefixes)


def main() -> int:
    event = os.environ.get("EVENT_NAME", "")
    if event == "workflow_dispatch":
        return emit(True, "workflow_dispatch")

    try:
        crate_prefixes = transitive_crate_prefixes()
        if len(sys.argv) >= 2 and sys.argv[1] == "--files":
            files = sys.argv[2:]
        else:
            base = os.environ.get("BASE_SHA", "")
            head = os.environ.get("HEAD_SHA", "HEAD")
            three_dot = event == "pull_request"
            files = changed_files(base, head, three_dot=three_dot)
    except Exception as exc:  # fail open
        print(f"::notice title=cull-bvh change detection::failing open ({exc})", file=sys.stderr)
        return emit(True, f"detection-error: {exc}")

    hits = [f for f in files if matches(f, crate_prefixes)]
    if hits:
        sample = ", ".join(hits[:5])
        more = f" (+{len(hits) - 5} more)" if len(hits) > 5 else ""
        return emit(True, f"matched {len(hits)} file(s): {sample}{more}")
    return emit(False, f"no changes in {len(crate_prefixes)} transitive crates or shared files ({len(files)} file(s) changed)")


if __name__ == "__main__":
    sys.exit(main())
