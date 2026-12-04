//! Right panel: entity name, Transform/Material editors and raw components.
//!
//! Transform vec fields and the Material color/roughness controls debounce
//! their `set_component` posts (250 ms, legacy behaviour) and keep a local
//! draft so snapshot refreshes never clobber an in-progress edit.

use dioxus::prelude::*;
use editor_protocol::{EditorCommand, EntitySnapshot};
use serde_json::{Value, json};
use wasm_bindgen_futures::spawn_local;

use crate::editor::icon::Icon;
use crate::state::{Store, component_icon, entity_icon, send_command, set_component};

/// Debounce window of the component editors (legacy `debounce(…, 250)`).
const EDIT_DEBOUNCE_MS: u32 = 250;
/// Roughness assumed when a material variant omits it.
const DEFAULT_ROUGHNESS: f64 = 0.5;
/// Linear-channel → byte scale of the `#rrggbb` picker value.
const RGB_BYTE_SCALE: f64 = 255.0;

/// The right panel: entity head, inspector sections, component picker stub.
#[component]
pub fn Inspector() -> Element {
    let mut store = use_context::<Store>();
    let state = store.read();
    let entity = state.selected_entity().cloned();
    drop(state);

    let icon = entity.as_ref().map(entity_icon).unwrap_or("cube-outline");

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
                        if entity.components.contains_key("Transform") {
                            TransformSection { entity: entity.clone() }
                        }
                        if entity.components.contains_key("Material") {
                            MaterialSection { entity: entity.clone() }
                        }
                        for (name, value) in entity.components.iter() {
                            if name != "Transform" && name != "Material" && name != "Name" {
                                details { class: "section",
                                    summary {
                                        Icon { name: component_icon(name), class: "section-icon" }
                                        "{name}"
                                    }
                                    div { class: "body",
                                        pre { class: "muted", "{serde_json::to_string_pretty(value).unwrap_or_default()}" }
                                    }
                                }
                            }
                        }
                        button {
                            class: "add-component",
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
            button {
                class: "add-component",
                id: "add-component",
                onclick: move |_| {
                    store.write().log("component picker is not wired yet (follow-up after E2/E3)", false);
                },
                Icon { name: "plus" }
                "Add Component"
            }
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

/// Position/scale vec rows plus the read-only rotation line.
#[component]
fn TransformSection(entity: EntitySnapshot) -> Element {
    let store = use_context::<Store>();
    let transform = entity
        .components
        .get("Transform")
        .cloned()
        .unwrap_or(json!({}));
    let translation = vec3(&transform["translation"], [0.0, 0.0, 0.0]);
    let scale = vec3(&transform["scale"], [1.0, 1.0, 1.0]);
    let rotation = transform["rotation"].clone();
    let signature = format!("{translation:?}{scale:?}{rotation}");

    let mut draft = use_signal(|| None::<([f64; 3], [f64; 3], String)>);
    let mut generation = use_signal(|| 0u64);
    let stale = draft().as_ref().is_none_or(|(_, _, sig)| sig != &signature);
    if stale && !inspector_has_focus() {
        draft.set(Some((translation, scale, signature.clone())));
    }
    let (translation, scale, _) = draft().unwrap_or((translation, scale, String::new()));

    let id = entity.id;
    let entity_generation = entity.generation;
    let send_rotation = if rotation.is_array() {
        rotation.clone()
    } else {
        json!([0.0, 0.0, 0.0, 1.0])
    };
    let schedule = move |translation: [f64; 3], scale: [f64; 3]| {
        generation += 1;
        let mine = generation();
        let rotation = send_rotation.clone();
        spawn_local(async move {
            gloo_timers::future::TimeoutFuture::new(EDIT_DEBOUNCE_MS).await;
            if generation() != mine {
                return;
            }
            set_component(
                store,
                id,
                entity_generation,
                "Transform",
                json!({"translation": translation, "rotation": rotation, "scale": scale}),
            );
        });
    };

    let position_signature = signature.clone();
    let scale_signature = signature;
    let mut schedule_position = schedule.clone();
    let mut schedule_scale = schedule;
    rsx! {
        details { class: "section", open: true,
            summary {
                Icon { name: "transform-gizmo", class: "section-icon" }
                "Transform"
            }
            div { class: "body",
                VecField {
                    label: "Position",
                    values: translation,
                    on_change: move |(index, value)| {
                        let mut next = translation;
                        next[index] = value;
                        draft.set(Some((next, scale, position_signature.clone())));
                        schedule_position(next, scale);
                    },
                }
                VecField {
                    label: "Scale",
                    values: scale,
                    on_change: move |(index, value)| {
                        let mut next = scale;
                        next[index] = value;
                        draft.set(Some((translation, next, scale_signature.clone())));
                        schedule_scale(translation, next);
                    },
                }
                if let Some(rotation) = rotation.as_array() {
                    div { class: "muted",
                        "Rotation (xyzw): {rotation.iter().map(Value::to_string).collect::<Vec<_>>().join(\", \")}"
                    }
                }
            }
        }
    }
}

/// One labelled vec3 row of number inputs (commit on change). `step: "any"`
/// keeps server-authored f32 values (e.g. -5.5999999) from failing the
/// browser's native step validation.
#[component]
fn VecField(
    label: &'static str,
    values: [f64; 3],
    on_change: EventHandler<(usize, f64)>,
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
                                let parsed = event.value().parse::<f64>().unwrap_or(0.0);
                                on_change.call((index, parsed));
                            },
                        }
                    }
                }
            }
        }
    }
}

/// Base-color picker and roughness slider of the first material variant.
#[component]
fn MaterialSection(entity: EntitySnapshot) -> Element {
    let store = use_context::<Store>();
    let material = entity
        .components
        .get("Material")
        .cloned()
        .unwrap_or(json!({}));
    let Some(variant_name) = material
        .as_object()
        .and_then(|map| map.keys().next().cloned())
    else {
        return rsx! {};
    };
    let variant = material[&variant_name].clone();
    if !variant.is_object() {
        return rsx! {};
    }
    let base_color = vec3(&variant["base_color"], [1.0, 1.0, 1.0]);
    let roughness = variant["roughness"].as_f64().unwrap_or(DEFAULT_ROUGHNESS);
    let signature = format!("{base_color:?}{roughness}");

    let mut draft = use_signal(|| None::<(String, f64, String)>);
    let mut generation = use_signal(|| 0u64);
    let stale = draft().as_ref().is_none_or(|(_, _, sig)| sig != &signature);
    if stale && !inspector_has_focus() {
        draft.set(Some((rgb_to_hex(base_color), roughness, signature.clone())));
    }
    let (hex, roughness, _) = draft().unwrap_or((rgb_to_hex(base_color), roughness, String::new()));

    let id = entity.id;
    let entity_generation = entity.generation;
    let send_variant_name = variant_name.clone();
    let schedule = move |hex: String, roughness: f64| {
        generation += 1;
        let mine = generation();
        let variant_name = send_variant_name.clone();
        let variant = variant.clone();
        spawn_local(async move {
            gloo_timers::future::TimeoutFuture::new(EDIT_DEBOUNCE_MS).await;
            if generation() != mine {
                return;
            }
            let mut fields = variant.as_object().cloned().unwrap_or_default();
            fields.insert("base_color".into(), json!(hex_to_rgb(&hex)));
            if fields.contains_key("roughness") {
                fields.insert("roughness".into(), json!(roughness));
            }
            set_component(
                store,
                id,
                entity_generation,
                "Material",
                json!({ variant_name: Value::Object(fields) }),
            );
        });
    };

    let color_signature = signature.clone();
    let slider_signature = signature;
    let color_hex = hex.clone();
    let slider_hex = hex;
    let mut schedule_color = schedule.clone();
    let mut schedule_slider = schedule;
    rsx! {
        details { class: "section", open: true,
            summary {
                Icon { name: "material-toon", class: "section-icon" }
                "Material ({variant_name})"
            }
            div { class: "body",
                div { class: "field",
                    span { "Base color" }
                    input {
                        r#type: "color",
                        value: "{color_hex}",
                        oninput: move |event| {
                            let hex = event.value();
                            draft.set(Some((hex.clone(), roughness, color_signature.clone())));
                            schedule_color(hex, roughness);
                        },
                    }
                }
                div { class: "slider-row",
                    span { "Roughness" }
                    input {
                        r#type: "range",
                        min: "0",
                        max: "1",
                        step: "0.01",
                        value: "{roughness}",
                        oninput: move |event| {
                            let value = event.value().parse::<f64>().unwrap_or(0.5);
                            draft.set(Some((slider_hex.clone(), value, slider_signature.clone())));
                            schedule_slider(slider_hex.clone(), value);
                        },
                    }
                    span { "{roughness:.2}" }
                }
            }
        }
    }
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
}
