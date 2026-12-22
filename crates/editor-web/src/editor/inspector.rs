//! Right panel: the entity head and the schema-driven inspector.
//!
//! The inspector is generated from the component schema the engine
//! publishes (`GET /api/schema`): one section per component of the
//! selected entity, one row per field the schema describes. The widget
//! follows the JSON shape of the value (number, bool, string, vec3,
//! color), and every write goes through the generic `set_field`
//! mutation — a new field shows up without frontend code.
//!
//! What the flat schema cannot address (a component the engine does not
//! describe, a nested object, a four-number quaternion) falls back to
//! the read-only raw JSON view.

use dioxus::prelude::*;
use editor_protocol::{ComponentSchema, EditorCommand, EntitySnapshot, FieldSchema};
use serde_json::{Value, json};

use crate::editor::icon::Icon;
use crate::state::{Store, component_icon, entity_icon, send_command, set_component, set_field};

/// Linear-channel → byte scale of the `#rrggbb` picker value.
const RGB_BYTE_SCALE: f64 = 255.0;
/// Shortest number array the inspector edits cell by cell (a plane size).
const MIN_NUMBER_ARRAY: usize = 2;
/// Longest number array the inspector edits cell by cell (a quaternion).
const MAX_NUMBER_ARRAY: usize = 4;
/// Number of channels of a color value.
const COLOR_CHANNELS: usize = 3;

/// The right panel: entity head, inspector sections, component picker stub.
#[component]
pub fn Inspector() -> Element {
    let mut store = use_context::<Store>();
    let state = store.read();
    let entity = state.selected_entity().cloned();
    let schema = state.schema.clone();
    drop(state);

    let icon = entity.as_ref().map(entity_icon).unwrap_or("cube-outline");
    // Instance members are regenerated from their prefab: edits would be
    // lost on the next save/load, so the inspector keeps them read-only.
    let read_only = entity.as_ref().is_some_and(|entity| entity.instance_member);

    // The sections are collected before the markup: the schema decides
    // which components have rows and which fall back to raw JSON.
    let sections: Vec<(String, Value, Option<ComponentSchema>)> = entity
        .as_ref()
        .map(|entity| {
            entity
                .components
                .iter()
                .filter(|(name, _)| name.as_str() != "Name")
                .map(|(name, value)| {
                    let schema = schema.as_ref().and_then(|schema| schema.component(name));
                    (name.clone(), value.clone(), schema.cloned())
                })
                .collect()
        })
        .unwrap_or_default();

    rsx! {
        aside { class: "panel right",
            div { class: "panel-bar",
                button {
                    class: "ghost",
                    id: "toggle-right",
                    title: "Collapse panel",
                    onclick: move |_| store.write().hide_right = true,
                    Icon { name: "dock-right" }
                }
            }
            div { class: "entity-head",
                Icon { name: icon, class: "entity-icon" }
                NameInput { entity: entity.clone() }
            }
            div { id: "inspector",
                match &entity {
                    None => rsx! { p { class: "muted", "Select an entity." } },
                    Some(entity) => rsx! {
                        if read_only {
                            p { class: "muted", "Instance member: edits are not saved. Edit the prefab or its overrides." }
                        }
                        for (name, value, schema) in sections {
                            ComponentSection {
                                entity: entity.clone(),
                                name,
                                value,
                                schema,
                                read_only,
                            }
                        }
                        button {
                            class: "add-component",
                            disabled: read_only,
                            onclick: {
                                let id = entity.id;
                                let generation = entity.generation;
                                move |_| {
                                    store.write().select(None);
                                    send_command(
                                        store,
                                        EditorCommand::DestroyEntity,
                                        json!({"id": id, "generation": generation}),
                                        true,
                                    );
                                }
                            },
                            "Delete entity"
                        }
                    },
                }
            }
            AddComponent { entity: entity.clone() }
            div { class: "preview-panel",
                div { class: "preview-box", id: "preview-box",
                    button {
                        class: "viewport-settings",
                        id: "btn-preview-settings",
                        title: "Preview settings",
                        onclick: move |_| store.write().log("preview settings not wired yet", false),
                        Icon { name: "settings" }
                    }
                    Icon { name: icon, class: "preview-icon" }
                }
            }
        }
    }
}

/// The entity name field; commits on change, skips no-op edits.
#[component]
fn NameInput(entity: Option<EntitySnapshot>) -> Element {
    let store = use_context::<Store>();
    let mut draft = use_signal(String::new);
    let mut draft_key = use_signal(String::new);

    let key = entity.as_ref().map(EntitySnapshot::key).unwrap_or_default();
    let name = entity
        .as_ref()
        .and_then(EntitySnapshot::name)
        .unwrap_or("")
        .to_owned();
    if draft_key() != key {
        draft_key.set(key);
        draft.set(name);
    }
    let disabled = entity.is_none();

    rsx! {
        input {
            id: "inspector-name",
            r#type: "text",
            aria_label: "Entity name",
            value: "{draft}",
            disabled,
            oninput: move |event| draft.set(event.value()),
            onchange: move |_| {
                let Some(entity) = &entity else { return };
                let trimmed = draft().trim().to_owned();
                if trimmed.is_empty() || entity.name() == Some(trimmed.as_str()) {
                    return;
                }
                set_component(store, entity.id, entity.generation, "Name", json!(trimmed));
            },
        }
    }
}

/// The component picker: the components the schema describes with a
/// default value and the entity does not have yet.
///
/// The default value comes from the engine (the schema carries it), so
/// the added component is the engine's own answer to "what does a fresh
/// component look like" — the frontend never invents one.
#[component]
fn AddComponent(entity: Option<EntitySnapshot>) -> Element {
    let mut store = use_context::<Store>();
    let schema = store.read().schema.clone();
    let open = store.read().picker_open;

    let addable: Vec<(String, Value)> = match (schema.as_ref(), entity.as_ref()) {
        (Some(schema), Some(entity)) => schema
            .components
            .iter()
            .filter(|component| !entity.components.contains_key(&component.name))
            .filter_map(|component| {
                component
                    .default
                    .clone()
                    .map(|value| (component.name.clone(), value))
            })
            .collect(),
        _ => Vec::new(),
    };

    rsx! {
        div { class: "component-picker",
            button {
                class: "add-component",
                id: "add-component",
                disabled: entity.is_none(),
                onclick: move |_| store.write().toggle_picker(),
                Icon { name: "plus" }
                "Add Component"
            }
            if open {
                // A click outside the picker closes it: the backdrop covers
                // the page and takes the click.
                div { class: "picker-backdrop", onclick: move |_| store.write().close_picker() }
                div { class: "picker-list",
                    if addable.is_empty() {
                        // The entity already has every component the schema
                        // describes — the picker says so instead of opening
                        // an empty list.
                        p { class: "muted", "No components to add" }
                    } else {
                        for (name, value) in addable {
                            button {
                                class: "picker-item",
                                onclick: {
                                    let target = entity.as_ref().map(|entity| (entity.id, entity.generation));
                                    let name = name.clone();
                                    let value = value.clone();
                                    move |_| {
                                        let Some((id, generation)) = target else { return; };
                                        set_component(store, id, generation, &name, value.clone());
                                        store.write().close_picker();
                                    }
                                },
                                Icon { name: component_icon(&name) }
                                "{name}"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// One component section: the schema rows of the component, or the raw
/// JSON fallback when the schema cannot address its values.
#[component]
fn ComponentSection(
    entity: EntitySnapshot,
    name: String,
    value: Value,
    schema: Option<ComponentSchema>,
    read_only: bool,
) -> Element {
    let rows = schema_rows(&value, schema.as_ref());
    let has_rows = !rows.is_empty();
    let title = match variant_tag(&value, schema.as_ref()) {
        Some(tag) => format!("{name} ({tag})"),
        None => name.clone(),
    };

    rsx! {
        details { class: "section", open: has_rows,
            summary {
                Icon { name: component_icon(&name), class: "section-icon" }
                "{title}"
            }
            div { class: "body",
                if rows.is_empty() {
                    pre { class: "muted", "{serde_json::to_string_pretty(&value).unwrap_or_default()}" }
                } else {
                    for (field, field_value) in rows {
                        FieldRow {
                            entity: entity.clone(),
                            component: name.clone(),
                            field,
                            value: field_value,
                            read_only,
                        }
                    }
                }
            }
        }
    }
}

/// One field row: the widget the value gets and the write it performs.
///
/// The draft keeps an in-progress edit alive across snapshot refreshes:
/// the engine answers a write with a new scene, and re-rendering the
/// input from that scene would drop what the user is typing.
#[component]
fn FieldRow(
    entity: EntitySnapshot,
    component: String,
    field: FieldSchema,
    value: Value,
    read_only: bool,
) -> Element {
    let store = use_context::<Store>();
    let signature = value.to_string();
    let mut draft = use_signal(|| None::<(Value, String)>);
    // A refused write leaves the draft unconfirmed: the input would show a
    // value the engine never took. The failure counter is global (any
    // refusal means the engine and the editor disagree), so the row drops
    // its draft and the snapshot value takes its place.
    let mut seen_failures = use_signal(|| 0u64);
    let failures = store.read().command_failures;
    if failures != seen_failures() {
        seen_failures.set(failures);
        draft.set(None);
    }
    let stale = draft().as_ref().is_none_or(|(_, sig)| sig != &signature);
    if stale && !inspector_has_focus() {
        draft.set(Some((value.clone(), signature.clone())));
    }
    let current = draft()
        .map(|(value, _)| value)
        .unwrap_or_else(|| value.clone());
    let label = field.name.clone();
    let path = field.path.clone();
    let commit = move |new_value: Value| {
        set_field(store, &entity, &component, &path, new_value);
    };

    if !field.writable || read_only {
        return rsx! {
            div { class: "field",
                span { "{label}" }
                span { class: "muted", "{current}" }
            }
        };
    }

    match widget_for(&current, &label) {
        Widget::Number => rsx! {
            NumberWidget {
                label,
                value: current.as_f64().unwrap_or_default(),
                on_commit: move |value| commit(json!(value)),
            }
        },
        Widget::Bool => rsx! {
            BoolWidget {
                label,
                value: current.as_bool().unwrap_or(false),
                on_commit: move |value| commit(json!(value)),
            }
        },
        Widget::Text => rsx! {
            TextWidget {
                label,
                value: current.as_str().unwrap_or_default().to_owned(),
                on_commit: move |value| commit(json!(value)),
            }
        },
        Widget::Numbers => rsx! {
            NumberArrayWidget {
                label,
                values: numbers(&current),
                on_commit: move |(index, value)| {
                    let mut next = numbers(&current);
                    next[index] = value;
                    commit(json!(next));
                },
            }
        },
        Widget::Color => rsx! {
            ColorWidget {
                label,
                values: vec3(&current, [1.0; 3]),
                on_commit: move |values| commit(json!(values)),
            }
        },
        Widget::Raw => rsx! {
            div { class: "field",
                span { "{label}" }
                span { class: "muted", "{current}" }
            }
        },
    }
}

/// A labelled number input (commit on change). `step: "any"` keeps
/// server-authored f32 values (e.g. -5.5999999) from failing the
/// browser's native step validation.
#[component]
fn NumberWidget(label: String, value: f64, on_commit: EventHandler<f64>) -> Element {
    rsx! {
        div { class: "field",
            span { "{label}" }
            input {
                r#type: "number",
                step: "any",
                value: "{value}",
                onchange: move |event: Event<FormData>| {
                    // A value the browser cannot read is not a write:
                    // committing `0.0` instead would wipe the field.
                    if let Ok(parsed) = event.value().parse::<f64>() {
                        on_commit.call(parsed);
                    }
                },
            }
        }
    }
}

/// A labelled text input (commit on change).
#[component]
fn TextWidget(label: String, value: String, on_commit: EventHandler<String>) -> Element {
    rsx! {
        div { class: "field",
            span { "{label}" }
            input {
                r#type: "text",
                value: "{value}",
                onchange: move |event: Event<FormData>| on_commit.call(event.value()),
            }
        }
    }
}

/// A labelled checkbox (commit on click).
///
/// The new state is the inverse of the rendered value. Two fast clicks
/// before the re-render therefore send the same toggle twice; the DOM
/// keeps the truth and the snapshot catches up. Reading the element's
/// `checked` would fix it, but Dioxus 0.7 hands the handler no element.
#[component]
fn BoolWidget(label: String, value: bool, on_commit: EventHandler<bool>) -> Element {
    rsx! {
        div { class: "field",
            span { "{label}" }
            input {
                r#type: "checkbox",
                checked: value,
                onclick: move |_| on_commit.call(!value),
            }
        }
    }
}

/// One labelled row of number inputs (commit on change).
///
/// The row holds as many cells as the value has numbers: a vec3 is three
/// cells, a quaternion four, a plane size two. The handler reports the
/// changed cell; the caller rebuilds the whole array.
#[component]
fn NumberArrayWidget(
    label: String,
    values: Vec<f64>,
    on_commit: EventHandler<(usize, f64)>,
) -> Element {
    rsx! {
        div { class: "field",
            span { "{label}" }
            div { class: "vec",
                for (index, value) in values.iter().enumerate() {
                    span { class: "vec-cell",
                        input {
                            r#type: "number",
                            step: "any",
                            value: "{value}",
                            onchange: move |event: Event<FormData>| {
                                // An unparsable cell is not a write:
                                // committing `0.0` instead would wipe it.
                                if let Ok(parsed) = event.value().parse::<f64>() {
                                    on_commit.call((index, parsed));
                                }
                            },
                        }
                    }
                }
            }
        }
    }
}

/// A labelled color picker (linear RGB, commit on change).
#[component]
fn ColorWidget(label: String, values: [f64; 3], on_commit: EventHandler<[f64; 3]>) -> Element {
    let hex = rgb_to_hex(values);
    rsx! {
        div { class: "field",
            span { "{label}" }
            input {
                r#type: "color",
                value: "{hex}",
                onchange: move |event: Event<FormData>| on_commit.call(hex_to_rgb(&event.value())),
            }
        }
    }
}

/// The widget a value is edited with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Widget {
    /// A single number.
    Number,
    /// A boolean flag.
    Bool,
    /// A text value.
    Text,
    /// Two to four numbers (a vector, a size, a quaternion).
    Numbers,
    /// Three numbers in linear RGB (a color).
    Color,
    /// Anything else: read-only.
    Raw,
}

/// Picks the widget by the JSON shape of the value.
///
/// The schema names the fields and their paths, not their widgets, so the
/// shape of the value decides. A color is the one exception: three
/// numbers of a field named like a color (`base_color`, `color`).
fn widget_for(value: &Value, field_name: &str) -> Widget {
    match value {
        Value::Bool(_) => Widget::Bool,
        Value::Number(_) => Widget::Number,
        Value::String(_) => Widget::Text,
        Value::Array(items) => {
            let is_numbers = (MIN_NUMBER_ARRAY..=MAX_NUMBER_ARRAY).contains(&items.len())
                && items.iter().all(Value::is_number);
            if !is_numbers {
                return Widget::Raw;
            }
            let is_color =
                items.len() == COLOR_CHANNELS && field_name.to_lowercase().contains("color");
            if is_color {
                Widget::Color
            } else {
                Widget::Numbers
            }
        }
        _ => Widget::Raw,
    }
}

/// The addressable rows of a component: its schema fields with the
/// current values, resolved by the field's dotted path.
///
/// An enum component carries its variant tag in the JSON (`{ "Dielectric":
/// { … } }`); the rows are the fields of that variant, addressed from
/// the component root (`Dielectric.base_color`). An empty result means
/// "no rows" — the section falls back to the raw JSON view.
fn schema_rows(value: &Value, schema: Option<&ComponentSchema>) -> Vec<(FieldSchema, Value)> {
    let Some(schema) = schema else {
        return Vec::new();
    };
    if value.as_object().is_none() {
        return Vec::new();
    }
    let fields = if schema.is_enum() {
        let Some(tag) = value.as_object().and_then(|object| object.keys().next()) else {
            return Vec::new();
        };
        let Some(variant) = schema.variant(tag) else {
            return Vec::new();
        };
        variant.fields.as_slice()
    } else {
        schema.fields.as_slice()
    };
    fields
        .iter()
        .map(|field| {
            let current = value_at_path(value, &field.path)
                .cloned()
                .unwrap_or(Value::Null);
            (field.clone(), current)
        })
        .collect()
}

/// One value inside `root` by a dotted schema path: object keys and array
/// indices, the same grammar as [`editor_protocol`] field paths.
fn value_at_path<'a>(root: &'a Value, path: &str) -> Option<&'a Value> {
    let mut current = root;
    for segment in path.split('.') {
        current = match current {
            Value::Object(map) => map.get(segment)?,
            Value::Array(items) => items.get(segment.parse::<usize>().ok()?)?,
            _ => return None,
        };
    }
    Some(current)
}

/// The active variant tag of an enum component (its JSON key).
fn variant_tag(value: &Value, schema: Option<&ComponentSchema>) -> Option<String> {
    let schema = schema?;
    if !schema.is_enum() {
        return None;
    }
    value.as_object()?.keys().next().cloned()
}

/// The numbers of a JSON array, or an empty list.
fn numbers(value: &Value) -> Vec<f64> {
    value
        .as_array()
        .map(|items| items.iter().filter_map(Value::as_f64).collect())
        .unwrap_or_default()
}

/// First three numbers of a JSON array, or the fallback.
fn vec3(value: &Value, fallback: [f64; 3]) -> [f64; 3] {
    let Some(array) = value.as_array() else {
        return fallback;
    };
    let mut out = fallback;
    for (slot, item) in out.iter_mut().zip(array) {
        if let Some(number) = item.as_f64() {
            *slot = number;
        }
    }
    out
}

/// Linear RGB → `#rrggbb` (legacy `rgbToHex`).
fn rgb_to_hex(rgb: [f64; 3]) -> String {
    let mut out = String::from("#");
    for channel in rgb {
        let byte = (channel.clamp(0.0, 1.0) * RGB_BYTE_SCALE).round() as u32;
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// `#rrggbb` → linear RGB (legacy `hexToRgb`).
fn hex_to_rgb(hex: &str) -> [f64; 3] {
    let channel = |index: usize| {
        u32::from_str_radix(hex.get(index..index + 2).unwrap_or("ff"), 16).unwrap_or(255) as f64
            / 255.0
    };
    [channel(1), channel(3), channel(5)]
}

/// Whether an inspector input owns the focus (snapshot refreshes must not
/// rebuild the field mid-edit). Native builds have no DOM.
fn inspector_has_focus() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        let Some(document) = web_sys::window().and_then(|window| window.document()) else {
            return false;
        };
        let Some(active) = document.active_element() else {
            return false;
        };
        let Some(inspector) = document.get_element_by_id("inspector") else {
            return false;
        };
        active.tag_name() == "INPUT" && inspector.contains(Some(&active))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_round_trip_matches_legacy() {
        assert_eq!(rgb_to_hex([1.0, 0.0, 0.5]), "#ff0080");
        let rgb = hex_to_rgb("#ff0080");
        assert!((rgb[0] - 1.0).abs() < 1e-9);
        assert_eq!(rgb[1], 0.0);
        assert!((rgb[2] - 128.0 / 255.0).abs() < 1e-9);
        assert_eq!(rgb_to_hex([2.0, -1.0, 0.0]), "#ff0000");
    }

    #[test]
    fn vec3_reads_prefix_and_falls_back() {
        assert_eq!(vec3(&json!([1, 2]), [9.0; 3]), [1.0, 2.0, 9.0]);
        assert_eq!(vec3(&json!(null), [1.0; 3]), [1.0; 3]);
        assert_eq!(vec3(&json!([1, 2, 3, 4]), [0.0; 3]), [1.0, 2.0, 3.0]);
    }

    #[test]
    fn widget_follows_the_shape_of_the_value() {
        assert_eq!(widget_for(&json!(1.0), "radius"), Widget::Number);
        assert_eq!(widget_for(&json!(true), "flag"), Widget::Bool);
        assert_eq!(widget_for(&json!("hero"), "label"), Widget::Text);
        assert_eq!(
            widget_for(&json!([1, 2, 3]), "translation"),
            Widget::Numbers
        );
        assert_eq!(widget_for(&json!([1, 2]), "size"), Widget::Numbers);
        assert_eq!(
            widget_for(&json!([1, 2, 3, 4]), "rotation"),
            Widget::Numbers
        );
        assert_eq!(widget_for(&json!([[1, 2, 3]]), "positions"), Widget::Raw);
        assert_eq!(widget_for(&json!({"a": 1}), "nested"), Widget::Raw);
        // A color is a three-number array of a color-named field.
        assert_eq!(widget_for(&json!([1, 1, 1]), "base_color"), Widget::Color);
        assert_eq!(widget_for(&json!([1, 1, 1]), "emission"), Widget::Numbers);
    }

    #[test]
    fn numbers_reads_the_array() {
        assert_eq!(numbers(&json!([1, 2, 3])), vec![1.0, 2.0, 3.0]);
        assert_eq!(numbers(&json!(null)), Vec::<f64>::new());
    }

    fn schema() -> ComponentSchema {
        ComponentSchema {
            name: "Material".into(),
            type_name: "MaterialDesc".into(),
            fields: Vec::new(),
            variants: vec![editor_protocol::VariantSchema {
                name: "Dielectric".into(),
                path: "Dielectric".into(),
                fields: vec![FieldSchema {
                    name: "base_color".into(),
                    path: "Dielectric.base_color".into(),
                    type_name: "[f32; 3]".into(),
                    writable: true,
                }],
            }],
            default: None,
        }
    }

    #[test]
    fn enum_rows_come_from_the_active_variant() {
        let value = json!({"Dielectric": {"base_color": [1.0, 1.0, 1.0]}});
        let rows = schema_rows(&value, Some(&schema()));
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].0.path, "Dielectric.base_color");
        assert_eq!(rows[0].1, json!([1.0, 1.0, 1.0]));
        assert_eq!(
            variant_tag(&value, Some(&schema())).as_deref(),
            Some("Dielectric")
        );
    }

    #[test]
    fn nested_field_paths_resolve_from_the_component_root() {
        let schema = ComponentSchema {
            name: "ParticleEffect".into(),
            type_name: "ParticleEffect".into(),
            fields: vec![
                FieldSchema {
                    name: "gravity".into(),
                    path: "forces.gravity".into(),
                    type_name: "Vec3".into(),
                    writable: true,
                },
                FieldSchema {
                    name: "spawn_rate".into(),
                    path: "emitters.0.spawn_rate".into(),
                    type_name: "f32".into(),
                    writable: true,
                },
            ],
            variants: Vec::new(),
            default: None,
        };
        let value = json!({
            "forces": {"gravity": [0.0, -9.8, 0.0]},
            "emitters": [{"spawn_rate": 5.0}],
        });
        let rows = schema_rows(&value, Some(&schema));
        assert_eq!(rows[0].1, json!([0.0, -9.8, 0.0]));
        assert_eq!(rows[1].1, json!(5.0));
    }

    #[test]
    fn unknown_components_fall_back_to_raw_json() {
        // No schema at all.
        assert!(schema_rows(&json!({"a": 1}), None).is_empty());
        // A variant the schema does not describe.
        let value = json!({"Unknown": {}});
        assert!(schema_rows(&value, Some(&schema())).is_empty());
    }
}
