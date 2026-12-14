//! Pure tree building for the hierarchy panel (no Dioxus).
//!
//! Turns the flat `/api/scene` entity list into the visible `ChildOf` tree:
//! filter matching keeps ancestors, collapsed entities hide their subtree
//! and cyclic links fall back to roots. Kept apart from the panel component
//! so the logic is testable without a renderer.

use std::collections::{HashMap, HashSet};

use editor_protocol::EntitySnapshot;

/// Left padding of a top-level tree row, in px.
pub(super) const ROW_PADDING: usize = 6;
/// Extra padding per hierarchy level, in px.
pub(super) const INDENT_STEP: usize = 14;

/// One visible row: the entity, its depth in the `ChildOf` tree and its
/// precomputed selection key (`id:generation`).
pub(super) struct TreeRowData {
    pub entity: EntitySnapshot,
    pub depth: usize,
    pub key: String,
}

impl TreeRowData {
    fn new(entity: &EntitySnapshot, depth: usize) -> Self {
        Self {
            entity: entity.clone(),
            depth,
            key: entity.key(),
        }
    }
}

/// Build the visible tree. A filtered child keeps its ancestors so the
/// hierarchy stays readable; chrome and non-matching subtrees are hidden.
/// The filter is matched case-insensitively (normalized here, not by the
/// caller), and a collapsed entity hides its descendants like its
/// component rows.
pub(super) fn tree_rows(
    entities: &[EntitySnapshot],
    filter: &str,
    collapsed: &[String],
) -> Vec<TreeRowData> {
    let filter = filter.trim().to_lowercase();
    // A search must find matches inside collapsed branches: collapsing only
    // applies while no filter is active.
    let expand_all = !filter.is_empty();
    let visible: Vec<&EntitySnapshot> = entities
        .iter()
        .filter(|entity| !entity.editor.is_some_and(|marks| marks.editor_only))
        .collect();
    let index: HashMap<u32, usize> = visible
        .iter()
        .enumerate()
        .map(|(position, entity)| (entity.id, position))
        .collect();
    // Per-entity strings computed once: the label is matched and the key is
    // compared against `collapsed` for every row on every render.
    let labels: Vec<String> = visible
        .iter()
        .map(|entity| entity.label().to_lowercase())
        .collect();
    let keys: Vec<String> = visible.iter().map(|entity| entity.key()).collect();
    let collapsed: HashSet<&str> = collapsed.iter().map(String::as_str).collect();
    let matched = matched_with_ancestors(&visible, &index, &filter, &labels);
    let children = children_index(&visible, &index);
    let mut rows = Vec::new();
    let mut seen = HashSet::new();
    // Descendants hidden by a collapsed ancestor: the orphan pass below
    // must not re-add them as roots.
    let mut hidden = HashSet::new();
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
        let position = index[&id];
        rows.push(TreeRowData::new(visible[position], depth));
        if !expand_all && collapsed.contains(keys[index[&id]].as_str()) {
            hidden.extend(descendants_of(&children, id));
            continue;
        }
        if let Some(kids) = children.get(&id) {
            for kid in kids.iter().rev() {
                stack.push((*kid, depth + 1));
            }
        }
    }
    // Cyclic links cannot be represented in the tree; show them as roots.
    for entity in &visible {
        if !hidden.contains(&entity.id) && matched.contains(&entity.id) && seen.insert(entity.id) {
            rows.push(TreeRowData::new(entity, 0));
        }
    }
    rows
}

/// Ids of every entity on a path to a filter match: a matched child keeps
/// its ancestors visible. `index` maps live id to position.
fn matched_with_ancestors(
    visible: &[&EntitySnapshot],
    index: &HashMap<u32, usize>,
    filter: &str,
    labels: &[String],
) -> HashSet<u32> {
    let mut matched: HashSet<u32> = visible
        .iter()
        .zip(labels)
        .filter(|(_, label)| filter.is_empty() || label.contains(filter))
        .map(|(entity, _)| entity.id)
        .collect();
    let matches: Vec<u32> = matched.iter().copied().collect();
    for id in matches {
        let mut current = Some(id);
        let mut guard = 0;
        while let Some(node) = current {
            if guard > visible.len() {
                break; // defensive: a cyclic parent chain
            }
            guard += 1;
            matched.insert(node);
            current = visible[index[&node]]
                .parent
                .filter(|parent| index.contains_key(parent));
        }
    }
    matched
}

/// Parent id → child ids, in snapshot order.
fn children_index(
    visible: &[&EntitySnapshot],
    index: &HashMap<u32, usize>,
) -> HashMap<u32, Vec<u32>> {
    let mut children: HashMap<u32, Vec<u32>> = HashMap::new();
    for entity in visible {
        if let Some(parent) = entity.parent
            && index.contains_key(&parent)
        {
            children.entry(parent).or_default().push(entity.id);
        }
    }
    children
}

/// Every descendant of `id`, cycle-safe.
fn descendants_of(children: &HashMap<u32, Vec<u32>>, id: u32) -> Vec<u32> {
    let mut hidden = Vec::new();
    let mut seen = HashSet::new();
    let mut stack: Vec<u32> = children.get(&id).cloned().unwrap_or_default();
    while let Some(descendant) = stack.pop() {
        if seen.insert(descendant) {
            hidden.push(descendant);
            stack.extend(children.get(&descendant).cloned().unwrap_or_default());
        }
    }
    hidden
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn entity(id: u32, name: &str, parent: Option<u32>) -> EntitySnapshot {
        let mut components = serde_json::Map::new();
        components.insert("Name".into(), json!(name));
        EntitySnapshot {
            id,
            generation: 0,
            components,
            editor: None,
            parent,
            instance_member: false,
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
        let order: Vec<(u32, usize)> = tree_rows(&entities, "", &[])
            .iter()
            .map(|row| (row.entity.id, row.depth))
            .collect();
        assert_eq!(order, vec![(1, 0), (2, 1), (3, 2), (4, 0)]);
    }

    #[test]
    fn collapsed_entity_hides_its_subtree() {
        let entities = vec![
            entity(1, "root", None),
            entity(2, "child", Some(1)),
            entity(3, "grand", Some(2)),
        ];
        let ids: Vec<u32> = tree_rows(&entities, "", &["1:0".to_owned()])
            .iter()
            .map(|row| row.entity.id)
            .collect();
        assert_eq!(ids, vec![1]);
    }

    #[test]
    fn filter_expands_collapsed_branches() {
        let entities = vec![
            entity(1, "root", None),
            entity(2, "child", Some(1)),
            entity(3, "grand", Some(2)),
        ];
        // Collapsed would hide 2 and 3, but a search must reach the match.
        let ids: Vec<u32> = tree_rows(&entities, "grand", &["1:0".to_owned()])
            .iter()
            .map(|row| row.entity.id)
            .collect();
        assert_eq!(ids, vec![1, 2, 3]);
    }

    #[test]
    fn filter_keeps_ancestors_of_a_match() {
        let entities = vec![
            entity(1, "root", None),
            entity(2, "child", Some(1)),
            entity(3, "unrelated", None),
        ];
        // The filter is case-insensitive and trimmed inside the function.
        let ids: Vec<u32> = tree_rows(&entities, "  CHILD ", &[])
            .iter()
            .map(|row| row.entity.id)
            .collect();
        assert_eq!(ids, vec![1, 2]);
    }

    #[test]
    fn cyclic_parents_show_as_roots_instead_of_looping() {
        let entities = vec![entity(1, "a", Some(2)), entity(2, "b", Some(1))];
        let mut ids: Vec<u32> = tree_rows(&entities, "", &[])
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
        let ids: Vec<u32> = tree_rows(&entities, "", &[])
            .iter()
            .map(|row| row.entity.id)
            .collect();
        assert_eq!(ids, vec![2], "orphaned children still show as roots");
    }
}
