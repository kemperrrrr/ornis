//! Bottom browser panel: Project (asset placeholder) and Console tabs.

use dioxus::prelude::*;

use crate::editor::icon::Icon;
use crate::state::Store;

/// Which bottom page is visible.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Page {
    /// Asset browser placeholder (no listing API yet).
    #[default]
    Assets,
    /// Live console log.
    Console,
}

/// The bottom panel with its two pages.
#[component]
pub fn BrowserPanel() -> Element {
    let store = use_context::<Store>();
    let mut page = use_signal(Page::default);
    let lines = store.read().console.clone();
    let assets_active = page() == Page::Assets;
    let console_active = page() == Page::Console;

    // Keep the newest line visible (legacy `scrollTop = scrollHeight`).
    use_effect(move || {
        let _ = store.read().console.len();
        #[cfg(target_arch = "wasm32")]
        if let Some(log) = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.get_element_by_id("console-log"))
        {
            log.set_scroll_top(log.scroll_height());
        }
    });

    rsx! {
        div { class: "panel browser-panel",
            div { class: "tabs", role: "tablist",
                button {
                    class: if assets_active { "tab active" } else { "tab" },
                    "data-tab": "assets",
                    onclick: move |_| page.set(Page::Assets),
                    Icon { name: "folder" }
                    "Project"
                }
                button {
                    class: if console_active { "tab active" } else { "tab" },
                    "data-tab": "console",
                    onclick: move |_| page.set(Page::Console),
                    svg {
                        view_box: "0 0 24 24",
                        rect { x: "3", y: "4", width: "18", height: "16", rx: "2", fill: "none", stroke: "currentColor", stroke_width: "2" }
                        path { d: "M7 9l3 3-3 3M12 15h5", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round" }
                    }
                    "Console"
                }
            }
            div { class: if assets_active { "tab-page" } else { "tab-page hidden" }, id: "tab-assets",
                nav { class: "crumb", id: "crumb", aria_label: "Folder path",
                    span { class: "crumb-item", "assets" }
                }
                div { class: "folder-grid", id: "folder-grid",
                    p { class: "muted", "No asset-listing API yet — open a scene with ⌘O." }
                }
            }
            div { class: if console_active { "tab-page" } else { "tab-page hidden" }, id: "tab-console",
                div { class: "console", id: "console-log",
                    div {
                        span { class: "muted", "[live]" }
                        " editor-v2 starting…"
                    }
                    for line in lines {
                        div {
                            span { class: "muted", if line.error { "[error]" } else { "[live]" } }
                            " {line.message}"
                        }
                    }
                }
            }
        }
    }
}
