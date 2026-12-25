#![warn(missing_docs)]
//! Dioxus web frontend of the Ornis editor.
//!
//! One wasm application with three roots picked from the page URL: the
//! project launcher (`/`), the single-project editor (`/editor`) and the
//! game HUD demo (`/game`, or `?root=game` on a static server) that draws
//! the `ornis-ui-web` overlay over the live 3D viewport.
//! Built by `cargo xtask editor` (wasm-pack writes `editor-v2/pkg-web`);
//! the WebGPU viewport stays a separate wasm module (`ornis-wasm`) that
//! this app embeds and boots through the `viewport.js` glue.

// The UI tree is only reachable from the wasm entry; on host builds it
// exists so `cargo clippy --workspace` lints it, but nothing calls it.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
mod app;
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
mod editor;
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
mod launcher;
mod root;
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
mod state;
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
mod transport;
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
mod viewport;

pub use root::{Root, pick_root};

/// wasm entry point: runs when the generated JS module is `init()`-ed.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
    dioxus::launch(app::App);
}
