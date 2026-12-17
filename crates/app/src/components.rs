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

use ornis_assets::SceneLoadError;
use ornis_assets::collider::ColliderDesc;
use ornis_assets::scene::{
    AmbientDesc, BodyDesc, CameraDesc, EntityDesc, LightDesc, MaterialDesc, MeshDesc, ModelRef,
    TransformDesc,
};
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
    registry.register_default_component::<AmbientDesc>();
    registry.register::<ModelRef>(ModelRef::NAME);
    registry.register_component::<Velocity>();
    registry.register_component::<Position>();
    // Projected decals: the box, its material and its receiver mask are
    // authored in a text scene and edited in the inspector.
    registry.register_default_component::<ornis_render::decal::Decal>();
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

/// One entity's parsed component payloads: registry name plus the
/// type-erased value `ComponentMeta::parse_json` produced.
pub(crate) type ParsedComponents = Vec<(String, Box<dyn std::any::Any>)>;

/// Resolved ids of a scene after validating its hierarchy (dangling parents,
/// self-parents, cycles, duplicate ids). Shared by every load path.
///
/// A file parsed by `Scene::from_ron` was already validated there; this runs
/// again for programmatically built scenes and is cheap (one linear pass),
/// so there is exactly one rule set instead of two.
pub(crate) fn validated_scene_ids(
    scene: &ornis_assets::Scene,
) -> Result<Vec<String>, SceneLoadError> {
    scene
        .validate_hierarchy()
        .map_err(|error| SceneLoadError::new(error.to_string()))?;
    scene
        .resolved_ids()
        .map_err(|error| SceneLoadError::new(error.to_string()))
}

/// What a loader does with `instance`/`Model` references.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReferencePolicy {
    /// The caller expands them into the world (the editor).
    Expand,
    /// The caller cannot read prefab/model files: reject the scene.
    Reject,
}

/// Validates `scene` and parses every entity's component map: resolved ids
/// in file order plus one payload list per entity. The single preparation
/// shared by the editor session and `GameWorld`.
///
/// `policy` decides the fate of `instance`/`Model` references: expanded by
/// the editor, rejected by the runtime, which has no sandbox and cannot read
/// prefab or model files.
pub(crate) fn prepare_scene_components(
    scene: &ornis_assets::Scene,
    policy: ReferencePolicy,
) -> Result<(Vec<String>, Vec<ParsedComponents>), SceneLoadError> {
    for entity in &scene.entities {
        reject_instance_and_model(entity)?;
    }
    if policy == ReferencePolicy::Reject
        && let Some(entity) = scene.entities.iter().find(|entity| {
            entity.instance.is_some() || entity.components.contains_key(ModelRef::NAME)
        })
    {
        let id = entity.id.as_deref().unwrap_or(&entity.name);
        return Err(SceneLoadError::new(format!(
            "entity '{id}': references an instance or Model; the runtime loader cannot instantiate it"
        )));
    }
    let ids = validated_scene_ids(scene)?;
    let mut prepared = Vec::with_capacity(scene.entities.len());
    for (desc, id) in scene.entities.iter().zip(&ids) {
        prepared.push(parse_scene_components(id, &desc.components)?);
    }
    Ok((ids, prepared))
}

/// Rejects an entity that carries both an `instance` and a `Model`
/// reference: the expansion order would be undefined.
pub(crate) fn reject_instance_and_model(desc: &EntityDesc) -> Result<(), SceneLoadError> {
    if desc.instance.is_some() && desc.components.contains_key(ModelRef::NAME) {
        let id = desc.id.as_deref().unwrap_or(&desc.name);
        return Err(SceneLoadError::new(format!(
            "entity '{id}': cannot be both an instance and a Model reference"
        )));
    }
    Ok(())
}

/// Validates and parses one entity's component map without touching a world.
///
/// Shared by the editor session and `GameWorld`, so a file means the same
/// thing on every load path: an unknown name, a runtime-only (transient)
/// component or a payload that does not match the registered schema is an
/// error, never a skipped entry.
pub(crate) fn parse_scene_components(
    entity: &str,
    components: &BTreeMap<String, Value>,
) -> Result<ParsedComponents, SceneLoadError> {
    let mut parsed = Vec::with_capacity(components.len());
    for (name, value) in components {
        let Some(meta) = REGISTRY.by_name(name) else {
            return Err(SceneLoadError::new(format!(
                "entity '{entity}': unknown component '{name}'"
            )));
        };
        if !REGISTRY.persists(name) {
            return Err(SceneLoadError::new(format!(
                "entity '{entity}': component '{name}' is runtime-only and cannot be loaded from a scene"
            )));
        }
        let boxed = meta.parse_json(value).map_err(|error| {
            SceneLoadError::new(format!("entity '{entity}' component '{name}': {error}"))
        })?;
        parsed.push((name.clone(), boxed));
    }
    Ok(parsed)
}

/// Inserts the render view of one entity only for lanes the component map
/// does not already carry: the map is authoritative at spawn, so a parsed
/// component is never overwritten by the (possibly stale) view field.
///
/// `legacy` keeps format-0 behavior (the four fields are the file). In a
/// component format a *default* value the file does not carry is skipped: a group,
/// an empty entity or a light-only entity must not become a visible unit
/// sphere, and `load → save` must keep the same component set. Non-default
/// values (a scene built in code) are still written.
pub(crate) fn insert_render_view(
    store: &mut SmartStore,
    entity: Entity,
    desc: &EntityDesc,
    legacy: bool,
) {
    let carried = |name: &str| desc.components.contains_key(name);
    let wanted = |name: &str, is_default: bool| !carried(name) && (legacy || !is_default);
    if wanted("Transform", desc.transform == TransformDesc::IDENTITY) {
        store.insert(entity, desc.transform.clone());
    }
    if wanted("Mesh", desc.mesh == MeshDesc::default()) {
        store.insert(entity, desc.mesh.clone());
    }
    if wanted("Material", desc.material == MaterialDesc::default()) {
        store.insert(entity, desc.material.clone());
    }
    if let Some(attributes) = &desc.mesh_attributes
        && !carried("MeshAttributes")
    {
        store.insert(entity, attributes.clone());
    }
    if let Some(images) = &desc.material_images
        && !carried("MaterialImages")
    {
        store.insert(entity, images.clone());
    }
}

/// Applies parsed components through the registry (the same seam as the
/// editor's `set_component`).
pub(crate) fn insert_parsed_components(
    store: &mut SmartStore,
    entity: Entity,
    parsed: ParsedComponents,
) -> Result<(), SceneLoadError> {
    for (name, boxed) in parsed {
        let Some(meta) = REGISTRY.by_name(&name) else {
            return Err(SceneLoadError::new(format!(
                "component '{name}' vanished from the registry"
            )));
        };
        if !meta.insert_any(store, entity, boxed) {
            return Err(SceneLoadError::new(format!(
                "component '{name}' has an unexpected payload type"
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ornis_render::decal::Decal;

    #[test]
    fn the_decal_is_registered_and_round_trips() {
        // The registry is what a text scene and the inspector see: the
        // decal must be addressable by name and survive a JSON round trip.
        let meta = REGISTRY.by_name("Decal").expect("Decal is registered");
        let mut world = SmartStore::new();
        let entity = world.create_entity();
        let decal = Decal {
            half_extents: glam::Vec3::new(1.0, 2.0, 3.0),
            priority: 7,
            receiver_mask: 0b101,
            ..Default::default()
        };
        let json = serde_json::to_value(&decal).expect("serializes");
        meta.set_json(&mut world, entity, &json).expect("set");
        let stored = meta
            .get_json(&world, entity)
            .expect("get")
            .expect("present");
        let back: Decal = serde_json::from_value(stored).expect("typed view");
        assert_eq!(back, decal);
    }
}
