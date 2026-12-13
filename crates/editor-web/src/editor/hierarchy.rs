//! Scene hierarchy: filterable `ChildOf` tree with collapsible components.

use dioxus::prelude::*;

use crate::editor::hierarchy_tree::{INDENT_STEP, ROW_PADDING, tree_rows};
use crate::editor::icon::Icon;
use crate::state::{Store, component_icon, entity_icon, send_command};
use editor_protocol::{EditorCommand, EntitySnapshot};
use serde_json::json;

/// The left panel: filter, add-entity button and the entity tree.
#[component]
pub fn Hierarchy() -> Element {
    let mut store = use_context::<Store>();
    let state = store.read();
    let filter = state.filter.clone();
    let selected = state.selected.clone();
    let collapsed = state.collapsed.clone();
    let scene = state.scene.clone();
    drop(state);

    let rows: Vec<_> = scene
        .as_ref()
        .map(|scene| tree_rows(&scene.entities, &filter, &collapsed))
        .unwrap_or_default();

    rsx! {
        aside { class: "panel left",
            div { class: "panel-bar",
                button {
                    class: "ghost",
                    id: "toggle-left",
                    title: "Collapse panel",
                    onclick: move |_| store.write().hide_left = true,
                    Icon { name: "dock-left" }
                }
            }
            div { class: "tree-tools",
                label { class: "search",
                    Icon { name: "search" }
                    input {
                        id: "tree-filter",
                        r#type: "text",
                        placeholder: "Filter",
                        value: "{filter}",
                        oninput: move |event| store.write().filter = event.value(),
                    }
                }
                button {
                    class: "ghost",
                    id: "add-entity",
                    title: "Add entity",
                    onclick: move |_| {
                        send_command(store, EditorCommand::CreateEntity, json!({"name": "Entity"}), true);
                    },
                    Icon { name: "plus" }
                }
            }
            div { class: "tree", id: "tree", tabindex: "0", aria_label: "Scene hierarchy",
                if scene.is_none() {
                    div { class: "muted", "Waiting for the engine…" }
                } else if scene.as_ref().is_some_and(|scene| scene.entities.is_empty()) {
                    div { class: "muted", "Scene is empty — press + to create an entity" }
                } else if rows.is_empty() {
                    div { class: "muted", "No entities match the filter." }
                }
                for row in rows {
                    TreeRow {
                        key: "{row.key}",
                        depth: row.depth,
                        selected: selected.as_deref() == Some(row.key.as_str()),
                        // With a filter active the tree is fully expanded (see
                        // `tree_rows`), so the caret must show that state
                        // instead of the stored collapse.
                        collapsed: filter.trim().is_empty()
                            && collapsed.iter().any(|entry| entry == &row.key),
                        entity: row.entity,
                    }
                }
            }
        }
    }
}

/// One entity row plus its component children.
#[component]
fn TreeRow(entity: EntitySnapshot, depth: usize, selected: bool, collapsed: bool) -> Element {
    let mut store = use_context::<Store>();
    let key = entity.key();
    let label = entity.label();
    let icon = entity_icon(&entity);
    let row_key = key.clone();
    let tab_key = key.clone();
    let toggle_key = key.clone();
    let caret_class = if collapsed {
        "caret clickable"
    } else {
        "caret clickable open"
    };
    let row_class = if selected {
        "tree-row selected"
    } else {
        "tree-row"
    };
    let row_style = format!("padding-left: {}px", ROW_PADDING + depth * INDENT_STEP);

    rsx! {
        button {
            class: "{row_class}",
            style: "{row_style}",
            "data-id": "{key}",
            title: "id {entity.id}, generation {entity.generation}",
            onclick: move |_| store.write().select(Some(row_key.clone())),
            ondoubleclick: move |_| store.write().open_tab(&tab_key),
            span {
                class: "{caret_class}",
                onclick: move |event| {
                    event.stop_propagation();
                    store.write().toggle_collapsed(&toggle_key);
                },
            }
            Icon { name: icon }
            span { "{label}" }
        }
        if !collapsed {
            div { class: "tree-children",
                for component in entity.components.keys() {
                    button {
                        class: "tree-row",
                        onclick: {
                            let row_key = key.clone();
                            move |_| store.write().select(Some(row_key.clone()))
                        },
                        span { class: "caret" }
                        Icon { name: component_icon(component) }
                        span { "{component}" }
                    }
                }
            }
        }
    }
}
