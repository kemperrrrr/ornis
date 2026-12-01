//! The start window: brand, New/Open actions and the recent-projects list.

use dioxus::prelude::*;

use crate::launcher::{Screen, open_project, prompt_open_scene, thumbs};
use crate::state::RecentProject;

/// Xcode-style start window (`#wl-start`).
#[component]
pub fn StartScreen(screen: Signal<Screen>, recents: Vec<RecentProject>) -> Element {
    let mut selected = use_signal(|| 0usize);
    rsx! {
        div {
            id: "wl-start",
            class: "wl-root wl-screen wl-on",
            tabindex: "-1",
            role: "dialog",
            aria_modal: "true",
            aria_label: "Welcome to Ornis",
            div { class: "wl5-win",
                div { class: "wl5-main",
                    div { class: "wl5-brand",
                        span { class: "wl5-bird", aria_hidden: "true" }
                        div {
                            h1 { class: "wl5-title", "ornis" }
                            p { class: "wl5-ver", "Version 0.1" }
                        }
                    }
                    p { class: "wl5-tag", "Build worlds, one feather at a time." }
                    div { class: "wl5-actions",
                        button {
                            class: "wl5-btn",
                            onclick: move |_| screen.set(Screen::New),
                            span { class: "wl5-bi",
                                svg { class: "wl-ico", view_box: "0 0 24 24", path { d: "M12 5v14M5 12h14" } }
                            }
                            span { b { "New Project" } small { "Start from a game template" } }
                        }
                        button {
                            class: "wl5-btn",
                            onclick: move |_| prompt_open_scene(),
                            span { class: "wl5-bi",
                                svg { class: "wl-ico", view_box: "0 0 24 24",
                                    path { d: "M3.5 7.5a2 2 0 0 1 2-2h3.7l2 2h7.3a2 2 0 0 1 2 2v7.5a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2z" }
                                }
                            }
                            span { b { "Open Existing Project" } small { "Pick a project folder on disk" } }
                        }
                    }
                }
                section { class: "wl5-recents", aria_label: "Recent projects",
                    div { class: "wl5-rh",
                        h2 { "Recent projects" }
                        a {
                            tabindex: "0",
                            onclick: move |_| screen.set(Screen::All),
                            "View all"
                        }
                    }
                    if recents.is_empty() {
                        div { class: "wl5-empty", "No recent projects yet" }
                    } else {
                        div { class: "wl5-list", role: "listbox",
                            for (index, project) in recents.iter().enumerate() {
                                RecentRow {
                                    key: "{project.id}",
                                    project: project.clone(),
                                    index,
                                    selected: selected() == index,
                                    select: move |index| selected.set(index),
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// One recent-project row: click selects, double-click/Enter opens.
#[component]
fn RecentRow(
    project: RecentProject,
    index: usize,
    selected: bool,
    select: EventHandler<usize>,
) -> Element {
    let class = if selected {
        "wl5-item wl5-sel"
    } else {
        "wl5-item"
    };
    let path = project.path.clone().unwrap_or_default();
    let open = project.clone();
    let open_key = project.clone();
    rsx! {
        div {
            class: "{class}",
            role: "option",
            tabindex: "0",
            title: "{path}",
            onclick: move |_| select.call(index),
            ondoubleclick: move |_| open_project(&open),
            onkeydown: move |event| {
                if event.key() == Key::Enter {
                    event.prevent_default();
                    open_project(&open_key);
                }
            },
            svg { class: "wl-ico", view_box: "0 0 24 24", dangerous_inner_html: thumbs::FILE_ICO }
            div { class: "wl5-tx",
                div { class: "wl5-n", "{project.name}" }
                div { class: "wl5-p", "{path}" }
            }
            span { class: "wl5-dt", "{project.date}" }
        }
    }
}
