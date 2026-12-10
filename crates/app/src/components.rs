//! The component registry shared by the editor session and the runtime
//! scene loaders.
//!
//! One registration list defines what `/api/scene` publishes, what the
//! inspector can edit, and what a text scene may contain. Keeping it out of
//! `session` lets `GameWorld` hydrate scene components with the same schema
//! (the WASM replica and the native showcase read the same files as the
//! editor).

use std::collections::BTreeMap;
use std::sync::LazyLock;

use ornis_assets::collider::ColliderDesc;
use ornis_assets::scene::{BodyDesc, CameraDesc, LightDesc, MaterialDesc, MeshDesc, TransformDesc};
use ornis_core::{ComponentRegistry, Entity, GlobalTransform, Name, SmartStore};
use ornis_editor::GizmoHandle;
use ornis_gameplay::{Position, Velocity};
use serde_json::Value;

/// Components editable through the generic protocol (F0; audit §10 D2).
/// Built once: registry ops cover `set_component`, scene snapshots and
/// `create_entity` overrides — no per-type command code in the engine.
/// Registration order is the snapshot order; treat it as protocol.
///
/// The scene descriptors carry a generated field schema
/// (`#[derive(RegisterComponent)]`), so the editor can render and edit
/// them without frontend code; the plain tuple components (`Velocity`,
/// `Position`) and the editor chrome (`GizmoHandle`) have no addressable
/// fields of their own.
pub(crate) static REGISTRY: LazyLock<ComponentRegistry> = LazyLock::new(|| {
    let mut registry = ComponentRegistry::new();
    registry.register::<Name>("Name");
    registry.register_default_component::<TransformDesc>();
    registry.register_default_component::<MeshDesc>();
    registry.register_default_component::<MaterialDesc>();
    registry.register::<ornis_assets::scene::MeshAttributes>("MeshAttributes");
    registry.register::<ornis_assets::material_images::MaterialImages>("MaterialImages");
    registry.register_default_component::<ColliderDesc>();
    registry.register_default_component::<BodyDesc>();
    registry.register_default_component::<LightDesc>();
    registry.register_default_component::<CameraDesc>();
    registry.register_component::<Velocity>();
    registry.register_component::<Position>();
    // Editor chrome: visible in snapshots and editable, but never persisted
    // to a scene file (and rejected when a file tries to load it).
    registry.register_transient::<GizmoHandle>("GizmoHandle");
    registry
});

/// Typed view of one registry component from a scene's JSON payloads.
pub(crate) fn component_from_json<T: serde::de::DeserializeOwned>(
    components: &BTreeMap<String, Value>,
    name: &str,
) -> Option<T> {
    let value = components.get(name)?.clone();
    match serde_json::from_value(value) {
        Ok(typed) => Some(typed),
        Err(error) => {
            // The map stays authoritative; only the typed convenience view
            // falls back. A failure here is a bug in the writer.
            eprintln!("scene: component '{name}' has no typed view: {error}");
            None
        }
    }
}

/// Builds the solver body of one loaded entity from its **world** pose
/// (`GlobalTransform` after hierarchy propagation) and its authored recipe.
///
/// `Collider::None` means "no body", not "auto recipe". A broken collider or
/// a mesh without an exact recipe leaves the entity without a body, like the
/// live projection. Shared by the editor session and the runtime loaders.
pub(crate) fn build_scene_body(store: &mut SmartStore, entity: Entity) {
    let collider = store
        .read_lane::<ColliderDesc>()
        .and_then(|lane| lane.get(entity).cloned());
    if matches!(collider, Some(ColliderDesc::None)) {
        return;
    }
    let Some(global) = store
        .read_lane::<GlobalTransform>()
        .and_then(|lane| lane.get(entity).copied())
    else {
        return;
    };
    let transform = TransformDesc {
        translation: global.translation,
        rotation: global.rotation,
        scale: global.scale,
    };
    let Some(mesh) = store
        .read_lane::<MeshDesc>()
        .and_then(|lane| lane.get(entity).cloned())
    else {
        return;
    };
    let mass = match store
        .read_lane::<BodyDesc>()
        .and_then(|lane| lane.get(entity).copied())
    {
        Some(BodyDesc::Dynamic { mass }) => mass.get(),
        _ => 0.0,
    };
    if let Ok(Some(body)) =
        ornis_physics::colliders::body_for(&transform, &mesh, collider.as_ref(), mass)
    {
        store.insert(entity, body);
    }
}

/// Hydrates one scene entity's component map through the registry.
///
/// Returns the names that could not be applied (unknown to the registry or
/// malformed): the caller decides whether that rejects the scene or is
/// logged. Render components are inserted by the caller beforehand; this
/// overwrites them with the canonical payload when present.
pub(crate) fn insert_scene_components(
    store: &mut SmartStore,
    entity: Entity,
    components: &BTreeMap<String, Value>,
) -> Vec<String> {
    let mut rejected = Vec::new();
    for (name, value) in components {
        let Some(meta) = REGISTRY.by_name(name) else {
            rejected.push(name.clone());
            continue;
        };
        match meta.parse_json(value) {
            Ok(boxed) => {
                if !meta.insert_any(store, entity, boxed) {
                    rejected.push(name.clone());
                }
            }
            Err(_) => rejected.push(name.clone()),
        }
    }
    rejected
}
