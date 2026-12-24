//! Application roots: launcher and editor, selected from the page URL.

use dioxus::prelude::*;

use crate::root::{Root, pick_root};

/// Top-level component: mounts the root selected by [`pick_root`].
#[allow(non_snake_case)]
pub(crate) fn App() -> Element {
    match current_root() {
        Root::Launcher => rsx! { crate::launcher::Launcher {} },
        Root::Editor => rsx! { crate::editor::Editor {} },
        Root::Game => rsx! { crate::editor::game::Game {} },
    }
}

fn current_root() -> Root {
    let Some(window) = web_sys::window() else {
        return Root::Launcher;
    };
    let location = window.location();
    pick_root(
        &location.pathname().unwrap_or_default(),
        &location.search().unwrap_or_default(),
    )
}
