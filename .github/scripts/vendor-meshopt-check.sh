#!/usr/bin/env bash
# Checks the vendored meshopt-rs (`third_party/meshopt-rs`, see its FORK.md),
# which is outside the workspace and so outside every other gate:
#
#   1. its sources are upstream's at the commit FORK.md pins, unmodified;
#   2. upstream's own unit tests pass (`--lib`: the doctests import the
#      crate as `meshopt_rs`, which the vendor renames to `ornis_meshopt`);
#   3. it builds for wasm32-unknown-unknown (the browser build links it
#      through ornis-assets).
#
# Usage: .github/scripts/vendor-meshopt-check.sh [--sources-only]
set -euo pipefail

root=$(git rev-parse --show-toplevel)
vendor="$root/third_party/meshopt-rs"
commit=$(grep -oE '[0-9a-f]{40}' "$vendor/FORK.md" | head -n 1)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

echo "meshopt-rs vendor: comparing with upstream $commit"
git -C "$work" init -q
git -C "$work" fetch -q --depth 1 https://github.com/yzsolt/meshopt-rs "$commit"
git -C "$work" checkout -q FETCH_HEAD
for path in src LICENSE.md README.md CHANGELOG.md rustfmt.toml; do
  diff -r "$work/$path" "$vendor/$path"
done
echo "meshopt-rs vendor: sources match upstream"

if [[ "${1:-}" == "--sources-only" ]]; then
  exit 0
fi

export CARGO_TARGET_DIR="$root/target/meshopt-vendor"
manifest=(--manifest-path "$vendor/Cargo.toml" --locked)
cargo test "${manifest[@]}" --lib --all-features
cargo check "${manifest[@]}" --all-features --target wasm32-unknown-unknown
