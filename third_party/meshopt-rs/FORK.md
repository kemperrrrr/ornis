# meshopt-rs — Ornis vendor

Upstream: https://github.com/yzsolt/meshopt-rs at commit
`7b64153167830dfe4fb28d6bd699a28d106f172e` (2025-12-18, master after
v0.1.2; a pure-Rust port of meshoptimizer 0.22). MIT, see `LICENSE.md`.
The commit the checks use is the one in `UPSTREAM_COMMIT` (this text is
for readers).


The sources under `src/` are unmodified. Changes are limited to
`Cargo.toml`:

- the package is renamed `ornis-meshopt` (library `ornis_meshopt`), so it
  can sit next to the crates.io `meshopt-rs = "=0.2.0"` that the mesh LOD
  levels (`crates/assets/src/mesh_lod.rs`) stay pinned to: an update would
  change those generated levels;
- the dev-dependencies, benches and the `codec_bench` binary are dropped
  (the crate is not a workspace member, so its tests do not run here);
- `bitflags = "2"` instead of `"2.10.0"`, resolving to the workspace's
  existing `bitflags` 2.x;
- a `Cargo.lock` of its own (the crate is not a workspace member), so the
  check below runs `--locked`.

Why vendored (#385): the cluster DAG simplifies each group of clusters
with its border locked, so neighbouring groups never crack. That needs
`simplify_with_attributes` with `vertex_lock`, and the
`SimplifyErrorAbsolute` option with the resulting error (each group is
simplified over its own compacted vertices, so `SimplifySparse` is not
needed). meshopt-rs 0.1.2 lacked both; upstream master has both (the
LOD levels since moved to the 0.2.0 release carrying them). Vendoring keeps the
build pure Rust (no C++ toolchain, wasm32 included) and pins the exact
simplifier the DAG tests were written against. The vendor goes once a
release carries these APIs: #423.

The crate is excluded from the workspace (`Cargo.toml` `exclude`) and from
rustqual (`third_party/**`), so the workspace's clippy, rustdoc and test
gates do not run on vendored code. Instead the `vendor` stage of
`cargo xtask quality` (docs shard of `.github/workflows/quality.yml`) runs
`.github/scripts/vendor-meshopt-check.sh`:

1. `src/`, `LICENSE.md`, `README.md`, `CHANGELOG.md` and `rustfmt.toml` are
   diffed against upstream at the commit in `UPSTREAM_COMMIT` (the sources
   stay unmodified);
2. upstream's own unit tests run (`cargo test --lib --all-features`; the
   doctests import the crate as `meshopt_rs`, so they are skipped);
3. the crate is checked for `wasm32-unknown-unknown` (the browser build
   also links it through `ornis-assets`, in the `wasm-check` stage).

The `audit` stage runs `cargo audit --file third_party/meshopt-rs/Cargo.lock`
next to the workspace audit, so advisories against the vendor's own
dependencies (`bitflags`) are not missed.

Nothing in the browser build calls the DAG yet, so the linker drops the
vendored simplifier from the wasm module; what it costs once a wasm caller
appears is tracked in #423 along with the two meshopt copies.

## `unsafe` in the vendored sources

All of it is upstream's. The DAG calls only `simplify_with_attributes`
(with `[f32; 3]` positions and `u32` indices), which reaches only the
position hash below; meshlet bounds and the spatial sort still come from
the crates.io `meshopt-rs` 0.2.0.

- `src/util.rs`, `as_bytes` / `as_mut_bytes`: `slice::from_raw_parts(_mut)`
  views of a `&[T]` as bytes (used by the vertex/index codecs, which the
  DAG does not call);
- `src/simplify.rs`, `VertexPosition::as_bytes`: `mem::transmute` of a
  `[f32; 3]` into `[u8; 12]` to hash positions (same size, no padding);
- `src/cluster.rs`, `compute_cluster_bounds`: `mem::transmute` of
  `&[[[f32; 3]; 3]]` corner triples into a flat `&[[f32; 3]]` for the
  bounding sphere (not called by the DAG).

## Update

Copy `src/` (and `LICENSE.md`, `README.md`, `CHANGELOG.md`,
`rustfmt.toml`) of a new upstream commit over this directory, write the
commit into `UPSTREAM_COMMIT` (and the text above), update the version in
`Cargo.toml`, `crates/assets/Cargo.toml` and both lockfiles, then run
`cargo xtask quality --ci --only vendor,audit` and the DAG tests
(`cargo test -p ornis-assets cluster_dag`). Once a crates.io release
carries these APIs, drop the vendor in favour of it (#423).
