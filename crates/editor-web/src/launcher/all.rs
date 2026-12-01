//! The all-projects browser (`#wl-all`): animated stage backdrop, glass
//! panel with New/Open/Clone actions and Projects/Templates/Learn tabs.

use dioxus::prelude::*;

use crate::launcher::{Screen, open_project, prompt_open_scene, thumbs, use_template};
use crate::state::RecentProject;

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Projects,
    Templates,
    Learn,
}

/// Full-screen project browser.
#[component]
pub fn AllProjects(screen: Signal<Screen>, recents: Vec<RecentProject>) -> Element {
    let tab = use_signal(|| Tab::Projects);
    let projects_count = recents.len();
    rsx! {
        div {
            id: "wl-all",
            class: "wl-root wl-screen wl-on",
            tabindex: "-1",
            role: "dialog",
            aria_modal: "true",
            aria_label: "All projects",
            div { class: "wl3-stage", aria_hidden: "true",
                div { class: "wl3-floor" }
                div { class: "wl3-scene",
                    div { class: "wl3-horizon" }
                    div { class: "wl3-comp",
                        div { class: "wl3-shadow wl3-a" }
                        div { class: "wl3-obj wl3-fl-cube", img { src: "icons/cube-pbr.svg", alt: "" } }
                        div { class: "wl3-obj wl3-fl-sphere", img { src: "icons/material-pbr.svg", alt: "" } }
                        div { class: "wl3-obj wl3-sphere2", img { src: "icons/sphere-toon.svg", alt: "" } }
                    }
                }
            }
            div { class: "wl3-caption", span { class: "wl3-live" } "Rendered with Ornis PBR · toon" }
            aside { class: "wl3-panel-glass",
                div { class: "wl3-topbar",
                    button {
                        class: "wl3-back",
                        title: "Back (Esc)",
                        aria_label: "Back",
                        onclick: move |_| screen.set(Screen::Start),
                        svg { class: "wl-ico", view_box: "0 0 24 24", path { d: "M14.5 6l-6 6 6 6" } }
                    }
                    span { class: "wl3-crumb",
                        a { onclick: move |_| screen.set(Screen::Start), "Start" }
                        i { "/" }
                        b { "All projects" }
                    }
                }
                div { class: "wl-wordmark", "Ornis" }
                div { class: "wl3-tag", "Version 0.1" }
                div { class: "wl3-acts",
                    button {
                        class: "wl3-act wl3-primary",
                        onclick: move |_| screen.set(Screen::New),
                        span { class: "wl3-ib",
                            svg { class: "wl-ico", view_box: "0 0 24 24", path { d: "M12 5v14M5 12h14" } }
                        }
                        span {
                            div { class: "wl3-tt", "New Project" }
                            div { class: "wl3-ds", "Start from an empty scene or a template" }
                        }
                        kbd { "⌘N" }
                    }
                    button {
                        class: "wl3-act",
                        onclick: move |_| prompt_open_scene(),
                        span { class: "wl3-ib",
                            svg { class: "wl-ico", view_box: "0 0 24 24",
                                path { d: "M3.5 7.5a2 2 0 0 1 2-2h3.7l2 2h7.3a2 2 0 0 1 2 2v7.5a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2z" }
                            }
                        }
                        span {
                            div { class: "wl3-tt", "Open Project" }
                            div { class: "wl3-ds", "Browse for a folder on this Mac" }
                        }
                        kbd { "⌘O" }
                    }
                    button {
                        class: "wl3-act",
                        onclick: |_| {},
                        span { class: "wl3-ib",
                            svg { class: "wl-ico", view_box: "0 0 24 24",
                                circle { cx: "6.5", cy: "5.5", r: "2" }
                                circle { cx: "6.5", cy: "18.5", r: "2" }
                                circle { cx: "17.5", cy: "8.5", r: "2" }
                                path { d: "M6.5 7.5v9M17.5 10.5c0 4-5 3.5-9.6 6.6" }
                            }
                        }
                        span {
                            div { class: "wl3-tt", "Clone Repository" }
                            div { class: "wl3-ds", "Get a project from a Git URL" }
                        }
                        kbd { "⇧⌘C" }
                    }
                }
                div { class: "wl3-tabs", role: "tablist",
                    TabButton { tab, target: Tab::Projects, icon: "wl-i-box", label: "Projects", count: projects_count }
                    TabButton { tab, target: Tab::Templates, icon: "wl-i-template", label: "Templates", count: 4 }
                    TabButton { tab, target: Tab::Learn, icon: "wl-i-book", label: "Learn", count: 4 }
                }
                div { class: "wl3-panes",
                    match tab() {
                        Tab::Projects => rsx! { ProjectsPane { recents: recents.clone() } },
                        Tab::Templates => rsx! { TemplatesPane {} },
                        Tab::Learn => rsx! { LearnPane {} },
                    }
                }
                div { class: "wl3-gfoot",
                    label { class: "wl3-toggle",
                        input { r#type: "checkbox", checked: true }
                        "Show on startup"
                    }
                }
            }
        }
    }
}

#[component]
fn TabButton(
    mut tab: Signal<Tab>,
    target: Tab,
    icon: &'static str,
    label: &'static str,
    count: usize,
) -> Element {
    let active = tab() == target;
    let class = if active { "wl3-tab wl3-on" } else { "wl3-tab" };
    let aria = if active { "true" } else { "false" };
    let use_markup = format!("<use href=\"#{icon}\"></use>");
    rsx! {
        button {
            class: "{class}",
            role: "tab",
            aria_selected: "{aria}",
            onclick: move |_| tab.set(target),
            svg { class: "wl-ico", view_box: "0 0 24 24", dangerous_inner_html: "{use_markup}" }
            "{label} "
            span { "{count}" }
        }
    }
}

#[component]
fn ProjectsPane(recents: Vec<RecentProject>) -> Element {
    rsx! {
        div { class: "wl3-pane wl3-on",
            div { class: "wl3-recent",
                for (index, project) in recents.iter().enumerate() {
                    ProjectRow {
                        key: "{project.id}",
                        project: project.clone(),
                        index,
                        current: index == 0,
                    }
                }
            }
        }
    }
}

/// One project row: click/Enter opens it in the editor.
#[component]
fn ProjectRow(project: RecentProject, index: usize, current: bool) -> Element {
    let class = if current {
        "wl3-ri wl3-current"
    } else {
        "wl3-ri"
    };
    let thumb = thumbs::scene_svg(&project.id, &format!("wlt{index}_"));
    let path = project.path.clone().unwrap_or_default();
    let open = project.clone();
    let open_key = project.clone();
    rsx! {
        div {
            class: "{class}",
            tabindex: "0",
            onclick: move |_| open_project(&open),
            onkeydown: move |event| {
                if event.key() == Key::Enter || event.key() == Key::Character(" ".into()) {
                    event.prevent_default();
                    open_project(&open_key);
                }
            },
            div { class: "wl-thumb", dangerous_inner_html: "{thumb}" }
            div { class: "wl3-tx",
                div { class: "wl3-n", "{project.name}" }
                div { class: "wl3-p", "{path}" }
            }
            span { class: "wl3-dt", "{project.date}" }
        }
    }
}

const TEMPLATE_ROWS: &[(&str, &str, &str, &str)] = &[
    (
        "empty",
        "empty",
        "Empty scene",
        "Camera, light and a ground plane",
    ),
    (
        "physics",
        "physics",
        "Physics sandbox",
        "Stackable rigid bodies with colliders",
    ),
    (
        "terrain",
        "terrain",
        "Terrain",
        "Heightfield landscape with a sky",
    ),
    (
        "materials",
        "materials",
        "Material showcase",
        "PBR and toon material presets",
    ),
];

#[component]
fn TemplatesPane() -> Element {
    rsx! {
        div { class: "wl3-pane wl3-on",
            div { class: "wl3-recent",
                for (index, (id, thumb_id, name, desc)) in TEMPLATE_ROWS.iter().copied().enumerate() {
                    TemplateRow { key: "{id}", id, thumb_id, name, desc, index }
                }
            }
        }
    }
}

#[component]
fn TemplateRow(
    id: &'static str,
    thumb_id: &'static str,
    name: &'static str,
    desc: &'static str,
    index: usize,
) -> Element {
    let thumb = thumbs::scene_svg(thumb_id, &format!("wltpl{index}_"));
    rsx! {
        div {
            class: "wl3-ri",
            tabindex: "0",
            onclick: move |_| use_template(id),
            onkeydown: move |event| {
                if event.key() == Key::Enter || event.key() == Key::Character(" ".into()) {
                    event.prevent_default();
                    use_template(id);
                }
            },
            div { class: "wl-thumb", dangerous_inner_html: "{thumb}" }
            div { class: "wl3-tx",
                div { class: "wl3-n", "{name}" }
                div { class: "wl3-p", "{desc}" }
            }
            span { class: "wl3-go", "Use" }
        }
    }
}

const GUIDES: &[(&str, &str, &str, &str, &str)] = &[
    (
        "start",
        "Getting started",
        "Create a project and run your first scene.",
        "5 min",
        "<path d=\"M4.5 5.5A1.5 1.5 0 0 1 6 4h5.5v15H6a1.5 1.5 0 0 0-1.5 1.5z\"/><path d=\"M19.5 5.5A1.5 1.5 0 0 0 18 4h-5.5v15H18a1.5 1.5 0 0 1 1.5 1.5z\"/>",
    ),
    (
        "editor",
        "Editor basics",
        "Hierarchy, inspector, gizmos and shortcuts.",
        "8 min",
        "<path d=\"M6 4l12 7-5.5 1.5L10 18z\"/>",
    ),
    (
        "physics",
        "Physics",
        "Rigid bodies, colliders and solver settings.",
        "12 min",
        "<path d=\"M12 3l8 4.5v9L12 21l-8-4.5v-9z\"/><path d=\"M4 7.5l8 4.5 8-4.5M12 12v9\"/>",
    ),
    (
        "materials",
        "Materials",
        "PBR and toon shading, roughness, metalness.",
        "10 min",
        "<circle cx=\"12\" cy=\"12\" r=\"8\"/><path d=\"M4.5 10.5c4 2 11 2 15 0\"/>",
    ),
];

#[component]
fn LearnPane() -> Element {
    rsx! {
        div { class: "wl3-pane wl3-on",
            div { class: "wl3-recent",
                for (id, name, desc, minutes, icon) in GUIDES.iter().copied() {
                    GuideRow { key: "{id}", id, name, desc, minutes, icon }
                }
            }
        }
    }
}

#[component]
fn GuideRow(
    id: &'static str,
    name: &'static str,
    desc: &'static str,
    minutes: &'static str,
    icon: &'static str,
) -> Element {
    let (from, to) = thumbs::learn_bg(id);
    let style = format!("background: linear-gradient(135deg, {from}, {to}); position: relative;");
    rsx! {
        div {
            class: "wl3-ri",
            tabindex: "0",
            onclick: move |_| {
                web_sys::console::log_1(&format!("[launcher] open guide {id} (stub)").into());
            },
            div { class: "wl3-icn", style: "{style}",
                svg { class: "wl-ico", view_box: "0 0 24 24", dangerous_inner_html: "{icon}" }
            }
            div { class: "wl3-tx",
                div { class: "wl3-n", "{name}" }
                div { class: "wl3-p", "{desc}" }
            }
            span { class: "wl3-dt",
                svg { class: "wl-ico", view_box: "0 0 24 24",
                    circle { cx: "12", cy: "12", r: "8" }
                    path { d: "M12 8v4l2.5 2" }
                }
                "{minutes}"
            }
        }
    }
}
