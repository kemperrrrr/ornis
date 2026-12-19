#!/usr/bin/env bash
# Package release binaries into a versioned archive.
#
# One archive per platform: `ornis-v<version>-<target>.tar.gz` containing the
# `ornis` and `ornis-shell` binaries, the editor frontend (when `--editor-dir`
# is given), and the licence/readme files. The release workflow calls this on
# every matrix entry, so the layout is identical on Linux, macOS and Windows
# (Git Bash); the aggregate `SHA256SUMS.txt` is generated from the archives in
# the final job.
#
# Usage:
#   package-release.sh --version <x.y.z> --target <rust-target-triple> \
#     [--bin-dir target/release] [--editor-dir editor-v2] [--out target/dist]
#
# Every input is validated: a missing binary or editor directory fails the
# step instead of silently producing a partial archive.
set -euo pipefail

usage() {
  sed -n '2,16p' "$0" | sed 's/^# \{0,1\}//'
}

version=""
target=""
bin_dir="target/release"
editor_dir=""
out_dir="target/dist"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --version) version="${2:-}"; shift 2 ;;
    --target) target="${2:-}"; shift 2 ;;
    --bin-dir) bin_dir="${2:-}"; shift 2 ;;
    --editor-dir) editor_dir="${2:-}"; shift 2 ;;
    --out) out_dir="${2:-}"; shift 2 ;;
    -h | --help) usage; exit 0 ;;
    *) echo "package-release: unknown argument '$1'" >&2; usage >&2; exit 2 ;;
  esac
done

[[ -n "$version" ]] || { echo "package-release: --version is required" >&2; exit 2; }
[[ -n "$target" ]] || { echo "package-release: --target is required" >&2; exit 2; }

exe=""
case "$target" in
  *windows*) exe=".exe" ;;
esac

name="ornis-v${version}-${target}"
stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT

mkdir -p "$stage/$name" "$out_dir"

for bin in ornis ornis-shell; do
  src="$bin_dir/$bin$exe"
  if [[ ! -f "$src" ]]; then
    echo "package-release: missing binary '$src' (build it first)" >&2
    exit 1
  fi
  cp "$src" "$stage/$name/"
done

for doc in README.md LICENSE-MIT LICENSE-APACHE; do
  [[ -f "$doc" ]] && cp "$doc" "$stage/$name/"
done

if [[ -n "$editor_dir" ]]; then
  if [[ ! -d "$editor_dir" ]]; then
    echo "package-release: editor directory '$editor_dir' not found" >&2
    exit 1
  fi
  cp -R "$editor_dir" "$stage/$name/editor-v2"
fi

archive="$out_dir/$name.tar.gz"
tar -czf "$archive" -C "$stage" "$name"
echo "package-release: wrote $archive"
