//! Godot-style open scene/entity tabs under the top row.

use dioxus::prelude::*;

use crate::editor::icon::Icon;
use crate::state::{Store, entity_icon};

/// The tab strip: project root tab plus one tab per opened entity.
#[component]
pub fn SceneTabs() -> Element {
    let store = use_context::<Store>();
    let state = store.read();
    let tabs = state.tabs.clone();
    let selected = state.selected.clone();
    let project_name = state.project_name.clone();
    let scene = state.scene.clone();
    drop(state);

    rsx! {
        div { class: "scene-tabs", id: "scene-tabs", role: "tablist", aria_label: "Open scenes",
            for tab in tabs {
                SceneTab {
                    key: "{tab.key}",
                    tab_key: tab.key.clone(),
                    root: tab.root,
                    active: tab.key == selected.clone().unwrap_or_else(|| "root".into()),
                    label: if tab.root {
                        project_name.clone()
                    } else {
                        scene
                            .as_ref()
                            .and_then(|scene| scene.find(&tab.key))
                            .map(|entity| entity.label())
                            .unwrap_or_else(|| tab.key.clone())
                    },
                    icon: if tab.root {
                        "cube-outline"
                    } else {
                        scene
                            .as_ref()
                            .and_then(|scene| scene.find(&tab.key))
                            .map(entity_icon)
                            .unwrap_or("circle")
                    },
                }
            }
        }
    }
}

/// One tab; the root tab clears the selection, entity tabs select.
#[component]
fn SceneTab(
    tab_key: String,
    root: bool,
    active: bool,
    label: String,
    icon: &'static str,
) -> Element {
    let mut store = use_context::<Store>();
    let mut class = String::from("scene-tab");
    if root {
        class.push_str(" root");
    }
    if active {
        class.push_str(" active");
    }
    let select_key = tab_key.clone();
    let close_key = tab_key.clone();

    rsx! {
        div {
            class: "{class}",
            "data-id": "{tab_key}",
            onclick: move |_| {
                if root {
                    store.write().select(None);
                } else {
                    store.write().select(Some(select_key.clone()));
                }
            },
            Icon { name: icon }
            span { class: "label", "{label}" }
            if !root {
                button {
                    class: "close",
                    title: "Close tab",
                    onclick: move |event| {
                        event.stop_propagation();
                        store.write().close_tab(&close_key);
                    },
                    "×"
                }
            }
        }
    }
}
