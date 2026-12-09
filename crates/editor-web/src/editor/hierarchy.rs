//! Scene hierarchy: filterable `ChildOf` tree with collapsible components.

use std::collections::{HashMap, HashSet};

use dioxus::prelude::*;

use crate::editor::icon::Icon;
use crate::state::{Store, component_icon, entity_icon, send_command};
use editor_protocol::{EditorCommand, EntitySnapshot};
use serde_json::json;

/// Left padding of a top-level tree row, in px.
const ROW_PADDING: usize = 6;
/// Extra padding per hierarchy level, in px.
const INDENT_STEP: usize = 14;

/// One visible row: the entity and its depth in the `ChildOf` tree.
struct TreeRowData {
    entity: EntitySnapshot,
    depth: usize,
}

/// Build the visible tree. A filtered child keeps its ancestors so the
/// hierarchy stays readable; chrome and non-matching subtrees are hidden.
/// The filter is matched case-insensitively (normalized here, not by the
/// caller).
fn tree_rows(entities: &[EntitySnapshot], filter: &str) -> Vec<TreeRowData> {
    let filter = filter.trim().to_lowercase();
    let visible: Vec<&EntitySnapshot> = entities
        .iter()
        .filter(|entity| !entity.editor.is_some_and(|marks| marks.editor_only))
        .collect();
    let index: HashMap<u32, usize> = visible
        .iter()
        .enumerate()
        .map(|(position, entity)| (entity.id, position))
        .collect();
    let mut matched: HashSet<u32> = visible
        .iter()
        .filter(|entity| filter.is_empty() || entity.label().to_lowercase().contains(&filter))
        .map(|entity| entity.id)
        .collect();
    // Keep the path to every match, otherwise a found child looks like a root.
    let matches: Vec<u32> = matched.iter().copied().collect();
    for id in matches {
        let mut current = Some(id);
        let mut guard = 0;
        while let Some(node) = current {
            if guard > visible.len() {
                break;
            }
            guard += 1;
            matched.insert(node);
            current = visible[index[&node]]
                .parent
                .filter(|parent| index.contains_key(parent));
        }
    }
    let mut children: HashMap<u32, Vec<u32>> = HashMap::new();
    for entity in &visible {
        if let Some(parent) = entity.parent
            && index.contains_key(&parent)
        {
            children.entry(parent).or_default().push(entity.id);
        }
    }
    let mut rows = Vec::new();
    let mut seen = HashSet::new();
    let mut stack: Vec<(u32, usize)> = visible
        .iter()
        .filter(|entity| {
            entity
                .parent
                .is_none_or(|parent| !index.contains_key(&parent))
        })
        .map(|entity| (entity.id, 0))
        .rev()
        .collect();
    while let Some((id, depth)) = stack.pop() {
        if !seen.insert(id) || !matched.contains(&id) {
            continue;
        }
        rows.push(TreeRowData {
            entity: visible[index[&id]].clone(),
            depth,
        });
        if let Some(kids) = children.get(&id) {
            for kid in kids.iter().rev() {
                stack.push((*kid, depth + 1));
            }
        }
    }
    // Cyclic links cannot be represented in the tree; show them as roots.
    for entity in &visible {
        if matched.contains(&entity.id) && seen.insert(entity.id) {
            rows.push(TreeRowData {
                entity: (*entity).clone(),
                depth: 0,
            });
        }
    }
    rows
}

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
        .map(|scene| tree_rows(&scene.entities, &filter))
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
                        key: "{row.entity.key()}",
                        entity: row.entity.clone(),
                        depth: row.depth,
                        selected: selected.as_deref() == Some(row.entity.key().as_str()),
                        collapsed: collapsed.iter().any(|key| key == &row.entity.key()),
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

#[cfg(test)]
mod tests {
    use super::*;

    fn entity(id: u32, name: &str, parent: Option<u32>) -> EntitySnapshot {
        let mut components = serde_json::Map::new();
        components.insert("Name".into(), json!(name));
        EntitySnapshot {
            id,
            generation: 0,
            components,
            editor: None,
            parent,
        }
    }

    #[test]
    fn rows_follow_child_of_order_and_indent() {
        let entities = vec![
            entity(1, "root", None),
            entity(2, "child", Some(1)),
            entity(3, "grand", Some(2)),
            entity(4, "other", None),
        ];
        let order: Vec<(u32, usize)> = tree_rows(&entities, "")
            .iter()
            .map(|row| (row.entity.id, row.depth))
            .collect();
        assert_eq!(order, vec![(1, 0), (2, 1), (3, 2), (4, 0)]);
    }

    #[test]
    fn filter_keeps_ancestors_of_a_match() {
        let entities = vec![
            entity(1, "root", None),
            entity(2, "child", Some(1)),
            entity(3, "unrelated", None),
        ];
        // The filter is case-insensitive and trimmed inside the function.
        let ids: Vec<u32> = tree_rows(&entities, "  CHILD ")
            .iter()
            .map(|row| row.entity.id)
            .collect();
        assert_eq!(ids, vec![1, 2]);
    }

    #[test]
    fn cyclic_parents_show_as_roots_instead_of_looping() {
        let entities = vec![entity(1, "a", Some(2)), entity(2, "b", Some(1))];
        let mut ids: Vec<u32> = tree_rows(&entities, "")
            .iter()
            .map(|row| row.entity.id)
            .collect();
        ids.sort_unstable();
        assert_eq!(ids, vec![1, 2]);
    }

    #[test]
    fn chrome_is_hidden_but_its_children_are_not_dropped() {
        let mut chrome = entity(1, "gizmo", None);
        chrome.editor = Some(editor_protocol::EditorMarks {
            editor_only: true,
            selected: false,
            hovered: false,
        });
        let entities = vec![chrome, entity(2, "child", Some(1))];
        let ids: Vec<u32> = tree_rows(&entities, "")
            .iter()
            .map(|row| row.entity.id)
            .collect();
        assert_eq!(ids, vec![2], "orphaned children still show as roots");
    }
}
