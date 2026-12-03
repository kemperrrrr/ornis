//! The template picker (`#wl-new`): category rail, filterable template
//! grid and the Cancel/Next footer. Only "Empty Project" is live today.

use dioxus::prelude::*;

use crate::launcher::{Screen, use_template};

struct Template {
    id: &'static str,
    name: &'static str,
    desc: &'static str,
    sec: &'static str,
    cat: &'static [&'static str],
    ico: &'static str,
}

const TEMPLATES: &[Template] = &[
    Template {
        id: "empty",
        name: "Empty Project",
        desc: "Blank scene with a camera and light",
        sec: "games",
        cat: &["3d", "2d"],
        ico: "<rect x=\"8\" y=\"8\" width=\"32\" height=\"32\" rx=\"4\"/><path class=\"wl5-a\" d=\"M24 18v12M18 24h12\"/>",
    },
    Template {
        id: "first-person",
        name: "First-Person",
        desc: "FPS controller, mouse look, crosshair",
        sec: "games",
        cat: &["3d"],
        ico: "<circle cx=\"24\" cy=\"24\" r=\"13\"/><path class=\"wl5-a\" d=\"M24 7v8M24 33v8M7 24h8M33 24h8\"/><circle class=\"wl5-a\" cx=\"24\" cy=\"24\" r=\"2\"/>",
    },
    Template {
        id: "third-person",
        name: "Third-Person",
        desc: "Orbit camera and character movement",
        sec: "games",
        cat: &["3d"],
        ico: "<circle cx=\"24\" cy=\"13\" r=\"5\"/><path d=\"M15 38v-9a9 9 0 0 1 18 0v9\"/><path class=\"wl5-a\" d=\"M8 42h32\"/><path class=\"wl5-a\" d=\"M6 8l5 3M42 8l-5 3\"/>",
    },
    Template {
        id: "top-down",
        name: "Top-Down",
        desc: "Isometric camera with click-to-move",
        sec: "games",
        cat: &["3d", "2d"],
        ico: "<rect x=\"7\" y=\"7\" width=\"34\" height=\"34\" rx=\"3\"/><path d=\"M7 19h34M7 30h34M19 7v34M30 7v34\"/><circle class=\"wl5-a\" cx=\"24.5\" cy=\"24.5\" r=\"3.5\"/>",
    },
    Template {
        id: "platformer-2d",
        name: "Platformer 2D",
        desc: "Side-scroller with tight jump physics",
        sec: "games",
        cat: &["2d"],
        ico: "<path d=\"M5 40h14M27 30h16M12 22h12\"/><rect class=\"wl5-a\" x=\"15\" y=\"11\" width=\"6\" height=\"8\" rx=\"1.5\"/><path class=\"wl5-a\" d=\"M26 20q5-6 9 4\"/>",
    },
    Template {
        id: "racing",
        name: "Racing",
        desc: "Vehicle physics and a lap track",
        sec: "games",
        cat: &["3d"],
        ico: "<path d=\"M8 30l3-9a4 4 0 0 1 4-3h18a4 4 0 0 1 4 3l3 9v6H8z\"/><circle cx=\"15\" cy=\"36\" r=\"3\"/><circle cx=\"33\" cy=\"36\" r=\"3\"/><path class=\"wl5-a\" d=\"M4 12h10M2 17h8\"/>",
    },
    Template {
        id: "open-world",
        name: "Open World",
        desc: "Streaming procedural terrain",
        sec: "games",
        cat: &["3d"],
        ico: "<path d=\"M4 38l11-16 7 9 6-8 16 15z\"/><path class=\"wl5-a\" d=\"M4 43c6-3 10 0 14-2s8-3 12-1 9 1 14-1\"/><circle cx=\"36\" cy=\"11\" r=\"4\"/>",
    },
    Template {
        id: "puzzle",
        name: "Puzzle",
        desc: "Grid logic and level progression",
        sec: "games",
        cat: &["2d", "3d"],
        ico: "<path d=\"M10 10h10a4 4 0 1 1 8 0h10v10a4 4 0 1 0 0 8v10H28a4 4 0 1 0-8 0H10V28a4 4 0 1 1 0-8z\"/><circle class=\"wl5-a\" cx=\"24\" cy=\"24\" r=\"3\"/>",
    },
    Template {
        id: "multiplayer-arena",
        name: "Multiplayer Arena",
        desc: "Server-authoritative arena match",
        sec: "games",
        cat: &["multiplayer", "3d"],
        ico: "<ellipse cx=\"24\" cy=\"30\" rx=\"18\" ry=\"8\"/><circle class=\"wl5-a\" cx=\"15\" cy=\"15\" r=\"4\"/><circle class=\"wl5-a\" cx=\"33\" cy=\"15\" r=\"4\"/><path d=\"M19 15h10\"/><path class=\"wl5-a\" d=\"M24 11v8\"/>",
    },
    Template {
        id: "coop-survival",
        name: "Co-op Survival",
        desc: "Shared world for 2–4 players",
        sec: "games",
        cat: &["multiplayer", "3d"],
        ico: "<path d=\"M24 6l14 5v11c0 9-6 16-14 20-8-4-14-11-14-20V11z\"/><path class=\"wl5-a\" d=\"M17 24l5 5 9-10\"/>",
    },
    Template {
        id: "physics-playground",
        name: "Physics Playground",
        desc: "Rigid bodies, joints and forces",
        sec: "tools",
        cat: &["3d", "other"],
        ico: "<rect x=\"8\" y=\"28\" width=\"12\" height=\"12\" rx=\"1.5\"/><rect x=\"20\" y=\"28\" width=\"12\" height=\"12\" rx=\"1.5\"/><rect x=\"14\" y=\"16\" width=\"12\" height=\"12\" rx=\"1.5\"/><circle class=\"wl5-a\" cx=\"36\" cy=\"12\" r=\"5\"/><path class=\"wl5-a\" d=\"M36 20v5M33 23l3 3 3-3\"/>",
    },
    Template {
        id: "mesh-editing",
        name: "Mesh Editing Sample",
        desc: "Edit vertices and faces in-scene",
        sec: "tools",
        cat: &["3d", "other"],
        ico: "<path d=\"M24 5l17 10v18L24 43 7 33V15z\"/><path d=\"M7 15l17 10 17-10M24 25v18\"/><circle class=\"wl5-a\" cx=\"24\" cy=\"5\" r=\"2.5\"/><circle class=\"wl5-a\" cx=\"41\" cy=\"15\" r=\"2.5\"/><circle class=\"wl5-a\" cx=\"24\" cy=\"25\" r=\"2.5\"/>",
    },
    Template {
        id: "terrain-sample",
        name: "Procedural Terrain",
        desc: "Heightmap noise and erosion",
        sec: "tools",
        cat: &["3d", "other"],
        ico: "<path d=\"M4 34l8-6 6 4 8-10 8 6 10-8\"/><path d=\"M4 42l8-6 6 4 8-10 8 6 10-8\" opacity=\".5\"/><path class=\"wl5-a\" d=\"M24 6v8M20 10h8\"/>",
    },
    Template {
        id: "ui-sample",
        name: "UI & Menus",
        desc: "Menus, HUD and settings screens",
        sec: "tools",
        cat: &["2d", "other"],
        ico: "<rect x=\"7\" y=\"9\" width=\"34\" height=\"30\" rx=\"3\"/><path d=\"M7 16h34\"/><path class=\"wl5-a\" d=\"M13 24h14M13 30h22\"/>",
    },
    Template {
        id: "netcode-sample",
        name: "Netcode Sample",
        desc: "Replication and client prediction",
        sec: "tools",
        cat: &["multiplayer", "other"],
        ico: "<rect x=\"6\" y=\"8\" width=\"14\" height=\"10\" rx=\"2\"/><rect x=\"28\" y=\"30\" width=\"14\" height=\"10\" rx=\"2\"/><path class=\"wl5-a\" d=\"M13 18v8h22v4\"/><path class=\"wl5-a\" d=\"M31 27l4 3 4-3\"/>",
    },
];

const SECTIONS: &[(&str, &str)] = &[("games", "Games"), ("tools", "Tools & Samples")];
const CATS: &[(&str, &str)] = &[
    ("all", "All templates"),
    ("3d", "3D"),
    ("2d", "2D"),
    ("multiplayer", "Multiplayer"),
    ("other", "Other"),
];

/// The "New project" sheet.
#[component]
pub fn TemplatePicker(screen: Signal<Screen>) -> Element {
    let mut cat = use_signal(|| "all");
    let mut query = use_signal(String::new);
    let sel = use_signal(|| "empty");
    let q = query().trim().to_lowercase();
    let any = TEMPLATES.iter().any(|t| matches_filter(t, cat(), &q));
    let chosen_label = TEMPLATES
        .iter()
        .find(|t| t.id == sel())
        .map_or(String::new(), |t| format!("Selected: {}", t.name));
    let query_value = query();
    let current_cat = cat();
    let current_query = query();

    rsx! {
        div {
            id: "wl-new",
            class: "wl-root wl-screen wl5-modal wl-on",
            tabindex: "-1",
            role: "dialog",
            aria_modal: "true",
            aria_label: "New project",
            div { class: "wl5-sheet",
                nav { class: "wl5-cats", role: "tablist",
                    h2 { "New project" }
                    for (id, label) in CATS.iter().copied() {
                        button {
                            key: "{id}",
                            class: if current_cat == id { "wl5-on" } else { "" },
                            role: "tab",
                            onclick: move |_| cat.set(id),
                            "{label}"
                        }
                    }
                }
                div { class: "wl5-pane",
                    div { class: "wl5-head",
                        label { class: "wl5-filter",
                            svg { class: "wl-ico", view_box: "0 0 24 24",
                                circle { cx: "11", cy: "11", r: "6.5" }
                                path { d: "M20 20l-4.4-4.4" }
                            }
                            input {
                                id: "wl5-q",
                                placeholder: "Filter templates",
                                autocomplete: "off",
                                spellcheck: "false",
                                value: "{query_value}",
                                oninput: move |event| query.set(event.value()),
                            }
                        }
                    }
                    div { class: "wl5-body",
                        if !any {
                            div { class: "wl5-none", "No templates match the filter." }
                        }
                        for (sec, heading) in SECTIONS.iter().copied() {
                            TemplateSection {
                                key: "{sec}",
                                sec,
                                heading,
                                cat: current_cat,
                                query: current_query.clone(),
                                sel,
                            }
                        }
                    }
                    div { class: "wl5-foot",
                        button {
                            class: "wl5-fb",
                            onclick: move |_| screen.set(Screen::Start),
                            "Cancel"
                        }
                        span { class: "wl5-sp", "{chosen_label}" }
                        button { class: "wl5-fb", disabled: true, "Previous" }
                        button {
                            class: "wl5-fb wl5-primary",
                            onclick: move |_| use_template(sel()),
                            "Next"
                        }
                    }
                }
            }
        }
    }
}

fn matches_filter(template: &Template, cat: &str, query: &str) -> bool {
    (cat == "all" || template.cat.contains(&cat))
        && (query.is_empty() || template.name.to_lowercase().contains(query))
}

/// One section of the grid; renders nothing when the filter empties it.
#[component]
fn TemplateSection(
    sec: &'static str,
    heading: &'static str,
    cat: &'static str,
    query: String,
    mut sel: Signal<&'static str>,
) -> Element {
    let q = query.trim().to_lowercase();
    let templates: Vec<&Template> = TEMPLATES
        .iter()
        .filter(|t| t.sec == sec && matches_filter(t, cat, &q))
        .collect();
    if templates.is_empty() {
        return rsx! {};
    }
    let selected = sel();
    rsx! {
        section { class: "wl5-sec",
            h3 { "{heading}" }
            div { class: "wl5-grid",
                for template in templates {
                    button {
                        key: "{template.id}",
                        class: if selected == template.id { "wl5-tpl wl5-sel" } else { "wl5-tpl" },
                        onclick: move |_| sel.set(template.id),
                        ondoubleclick: move |_| use_template(template.id),
                        svg { class: "wl-ico", view_box: "0 0 48 48", dangerous_inner_html: "{template.ico}" }
                        span { b { "{template.name}" } small { "{template.desc}" } }
                    }
                }
            }
        }
    }
}
