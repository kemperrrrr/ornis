# meshopt-rs — Ornis vendor

Upstream: https://github.com/yzsolt/meshopt-rs at commit
`7b64153167830dfe4fb28d6bd699a28d106f172e` (2025-12-18, master after
v0.1.2; a pure-Rust port of meshoptimizer 0.22). MIT, see `LICENSE.md`.

The sources under `src/` are unmodified. Changes are limited to
`Cargo.toml`:

- the package is renamed `ornis-meshopt` (library `ornis_meshopt`), so it
  can sit next to the crates.io `meshopt-rs = "=0.1.2"` that the mesh LOD
  levels (`crates/assets/src/mesh_lod.rs`) stay pinned to: an update would
  change those generated levels;
- the dev-dependencies, benches and the `codec_bench` binary are dropped
  (the crate is not a workspace member, so its tests do not run here);
- `bitflags = "2"` instead of `"2.10.0"`, resolving to the workspace's
  existing `bitflags` 2.x.

Why vendored (#385): the cluster DAG simplifies each group of clusters
with its border locked, so neighbouring groups never crack. That needs
`simplify_with_attributes` with `vertex_lock`, and the
`SimplifySparse` / `SimplifyErrorAbsolute` options with the resulting
error. meshopt-rs 0.1.2, the latest release, has none of them; upstream
master has all of them but no release yet. Vendoring keeps the
build offline and wasm32-clean (pure Rust), and pins the exact
simplifier the DAG tests were written against.

The crate is excluded from the workspace (`Cargo.toml` `exclude`) and from
rustqual (`third_party/**`), so the workspace's clippy, rustdoc and test
gates do not run on vendored code.

Update: copy `src/` (and `LICENSE.md`, `README.md`, `CHANGELOG.md`) of a
new upstream commit or release over this directory, update the commit
above, and rerun the DAG tests (`cargo test -p ornis-assets cluster_dag`).
Once a crates.io release carries these APIs, drop the vendor in favour of
it.
