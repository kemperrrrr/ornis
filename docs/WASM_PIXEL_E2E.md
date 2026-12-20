# WASM pixel e2e — status and manual runbook

Live pixel e2e chain: editor scene → `GET /api/scene` → WASM `RenderWorld`
→ rendered frame → screenshot → golden compare.

## Status

There is no live pixel run in CI: CI has no browser and no WebGPU adapter.
This is recorded honestly, not papered over:

- `crates/wasm/src/lib.rs`, test `browser_pixel_e2e_gated_on_browser_and_webgpu`:
  passes with a `SKIP` message unless `ORNIS_E2E_BROWSER=1` is set **and**
  a browser binary is on `PATH`. The enabled path pins the contract input
  the harness renders, so contract drift still fails the test.
- `cargo test -p ornis-wasm` pins the same chain headlessly up to
  extraction: `FULL_CONTRACT` golden bytes
  (`full_contract_extract_golden_bytes_pinned`), snapshot versioning
  (`snapshot_versioning_replaces_without_stale_instances`), malformed-JSON
  robustness (`malformed_scene_json_is_rejected_without_panic`), plus the
  pre-existing `scene_snapshot_replace_scene_extracts_without_browser`
  parity (`frame_upload` vs `extract_render_data`).
- `crates/editor-backend/tests/scene_contract.rs` pins the server half of
  the boundary (`version`/`sequence` as `u64`, `entities`/`lights` arrays,
  `camera: null` placeholder as the documented WASM fallback signal).

## Manual run

Prerequisites: `cargo`, `node` (the screenshot driver is plain Node, no npm
packages), `npx` (only for `ORNIS_E2E_INSTALL=1`), `wasm-pack`, a browser
(`chromium`/`google-chrome`/`firefox`) or a playwright cache. The harness
supplies the WebGPU launch flags itself, so no manual adapter setup is needed.

```sh
cargo xtask e2e [--port 3420] [--out /tmp/ornis-e2e]
ORNIS_E2E_INSTALL=1 cargo xtask e2e   # allow browser download
```

The task builds both wasm packages the page imports (`crates/wasm` →
`editor-v2/pkg` for the viewport, `crates/editor-web` → `editor-v2/pkg-web`
for the Dioxus shell), starts `cargo run --features editor-only` (fixed port
3420, `editor-v2/` frontend), polls `/api/scene`, and captures `frame.png`
through `xtask/src/e2e_screenshot.mjs`: Chromium (system binary or the one in
the playwright cache) driven over the Chrome DevTools Protocol with
`--enable-unsafe-webgpu`, the SwiftShader flags, and
`--enable-features=CDPScreenshotNewSurface`. On the Chromium path the shot is
taken only after `window.OrnisViewport.onReady`, so it pins a rendered frame
rather than a boot-time blank (Firefox has no such hook and shoots at load).
When ImageMagick `compare` exists and `editor-v2/e2e_golden.png` is present the
task reports the RMSE and exits non-zero when it exceeds the gate below. Any
missing capability is an honest `SKIP` (exit 0).

## Golden tolerances (never bytewise)

- max per-pixel absolute diff ≤ 12/255,
- mean absolute diff ≤ 2/255,
- mismatched-pixel fraction ≤ 0.5%.

The harness enforces the mean bound as `RMSE ≤ 2/255` (RMSE is never below
the mean absolute diff, so this is at least as strict) and exits non-zero
when an existing golden is exceeded; the per-pixel and fraction bounds remain
a manual check of the reported metric.

First run bootstraps the golden: with no `editor-v2/e2e_golden.png` the
harness stores the screenshot under `--out` for manual review; promote it
to `editor-v2/e2e_golden.png` only after visual sign-off. Re-render with the
default orbit camera (`viewport.js` → `start_renderer('canvas')`) and a
fixed 800×600 viewport so runs are comparable.

## Resolved 2026-12-20: headless canvas renders the scene

The 2026-09-20 gap (solid dark-red canvas, no golden) had two independent
causes, both fixed:

1. **The harness never launched a browser with WebGPU.** `npx playwright
   screenshot` forwards no launch flags, so headless Chromium exposed
   `navigator.gpu` but `requestAdapter()` returned `null`. The harness now
   finds the Chromium executable (system `PATH` or the playwright cache) and
   drives it itself over CDP with `--enable-unsafe-webgpu` (the missing
   switch), the SwiftShader flags, and
   `--enable-features=CDPScreenshotNewSurface` (without it
   `Page.captureScreenshot` does not see the WebGPU canvas at all). It shoots
   only after `window.OrnisViewport.onReady`, because SwiftShader device
   creation takes seconds and a fixed sleep captured a blank frame. `/editor`
   also needs `editor-v2/pkg-web`, which the task now builds too.
2. **Tint, Chrome's WGSL compiler, rejected generated WGSL that naga
   accepts.** Constant `bitcast<f32>(2139095040u)`/`(2143289344u)`
   (`+inf`/`NaN`) and the `f32::MAX` literal `3.4028235e38f` (above
   `f32::MAX`, rejected before rounding) failed to parse, so the composite
   and TAA pipelines were invalid and the viewport stayed black. Fixed in
   `llvm2gpu`: non-finite bit patterns are XOR-ed with a private zero (not a
   constant, so Tint cannot fold it; the value is unchanged at run time),
   `f32::MAX` is written as `3.4028234e38f` (rounds back to `f32::MAX`), and
   `canonical_wgsl` no longer sorts an attributed declaration away from its
   `@group/@binding`. All affected checked-in artifacts were regenerated.

Verified on macOS with Playwright Chromium 149 and the SwiftShader adapter
(`google/swiftshader`): the captured frame is the rendered editor scene, not
a solid fill; `editor-v2/e2e_golden.png` was promoted after visual sign-off,
and a second run reports RMSE 0.
