//! The component registry shared by the editor session and the runtime
//! scene loaders.
//!
//! One registration list defines what `/api/scene` publishes, what the
//! inspector can edit, and what a text scene may contain. Keeping it out of
//! `session` lets `GameWorld` hydrate scene components with the same schema
//! (the WASM replica and the native showcase read the same files as the
//! editor).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use editor_backend::remote::{ScenePath, SceneRoots};
use ornis_assets::SceneLoadError;
use ornis_assets::collider::ColliderDesc;
use ornis_assets::scene::{
    AmbientDesc, BodyDesc, CameraDesc, EntityDesc, FogDesc, FogVolumeDesc, LightDesc, MaterialDesc,
    MeshDesc, ModelRef, SkyDesc, TransformDesc,
};
use ornis_core::{ComponentRegistry, Entity, GlobalTransform, Name, SmartStore};
use ornis_editor::GizmoHandle;
use ornis_gameplay::{Position, Velocity};
use ornis_render::particles::ParticleEffect;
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
    registry.register_default_component::<SkyDesc>();
    registry.register_default_component::<FogDesc>();
    registry.register_default_component::<FogVolumeDesc>();
    // Object layer: decal receiver masks and camera visibility masks.
    registry.register::<ornis_render::extraction::RenderLayer>("RenderLayer");
    registry.register::<ModelRef>(ModelRef::NAME);
    registry.register_component::<Velocity>();
    registry.register_component::<Position>();
    // Projected decals: the box, its material and its receiver mask are
    // authored in a text scene and edited in the inspector.
    registry.register_default_component::<ornis_render::decal::Decal>();
    // Particle emitters: shape, rate, lifetimes, curves and blend mode are
    // authored in a text scene and edited in the inspector.
    registry.register_default_component::<ornis_render::particles::ParticleEmitter>();
    // Particle effects: the scene reference is persisted, the parsed effect
    // is runtime state (the loader reads the referenced asset file) the
    // inspector edits.
    registry.register_component::<ornis_render::particles::ParticleEffectRef>();
    registry.register_transient_component::<ornis_render::particles::ParticleEffect>();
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
/// prefab or model files. `ParticleEffectRef` references pass either way —
/// both loaders resolve them through [`load_particle_effect`] against the
/// same scene sandbox, the editor session after the entity exists, the
/// runtime (see `game_world::resolve_particle_effect_refs`) before anything
/// is created.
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

/// Reads one [`ParticleEffectRef`] asset through the scene sandbox.
///
/// The path is workspace-relative (like a scene) and re-checked on the
/// canonical path before the read. Returns the parsed (sanitized) effect
/// and the resolved file so the caller can add it to the hot-reload watch
/// list. Shared by the editor session and the runtime scene loader, so a
/// reference means the same thing on every load path.
///
/// # Errors
///
/// [`SceneLoadError`] when the path escapes the sandbox, the file cannot be
/// read, or the text is not a valid effect.
pub(crate) fn load_particle_effect(
    roots: &SceneRoots,
    path: &str,
) -> Result<(ParticleEffect, PathBuf), SceneLoadError> {
    let describe = |error: &dyn std::fmt::Display| {
        SceneLoadError::new(format!("particle effect '{path}': {error}"))
    };
    let resolved = ScenePath::resolve(roots, path).map_err(|error| describe(&error))?;
    ensure_inside_sandbox(roots, resolved.as_path())?;
    let text = std::fs::read_to_string(resolved.as_path()).map_err(|error| describe(&error))?;
    let effect = ParticleEffect::from_ron(&text).map_err(|error| describe(&error))?;
    Ok((effect, resolved.as_path().to_path_buf()))
}

/// Re-checks containment on the canonical path before it is read.
///
/// [`ScenePath::resolve`] is the lexical verdict and canonicalizes the
/// nearest existing ancestor; a symlink may still appear between this
/// check and the read (the window is narrowed, **not closed**). The threat
/// model is a local editor, and the sandbox allows symlinks inside the
/// workspace. A missing file keeps the lexical verdict (the read then fails
/// with its own error).
pub(crate) fn ensure_inside_sandbox(roots: &SceneRoots, path: &Path) -> Result<(), SceneLoadError> {
    // A root that cannot be canonicalized means the check cannot run: that is
    // an error, not a pass (fail closed).
    let root = roots
        .root()
        .canonicalize()
        .map_err(|error| SceneLoadError::new(format!("workspace sandbox root: {error}")))?;
    let canonical = match path.canonicalize() {
        Ok(canonical) => canonical,
        // Missing file: `ScenePath::resolve` was the lexical verdict and the
        // read reports its own error.
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(SceneLoadError::new(format!(
                "path '{}': {error}",
                path.display()
            )));
        }
    };
    if canonical.starts_with(&root) {
        Ok(())
    } else {
        Err(SceneLoadError::new(format!(
            "path '{}' escapes the workspace sandbox",
            path.display()
        )))
    }
}

/// Boxes one parsed [`ParticleEffect`] as a registry payload for
/// [`insert_parsed_components`]: the same parse seam a scene file uses, so
/// the runtime loader inserts the resolved effect exactly like an authored
/// component.
///
/// # Errors
///
/// [`SceneLoadError`] when the effect component is not registered (a
/// startup-order bug, never a scene fault), the effect cannot be serialized
/// or the registry schema rejects it (a bug in the writer, never in a
/// scene).
pub(crate) fn parse_effect_payload(
    effect: &ParticleEffect,
) -> Result<Box<dyn std::any::Any>, SceneLoadError> {
    let meta = REGISTRY.by_name(ParticleEffect::NAME).ok_or_else(|| {
        SceneLoadError::new(format!(
            "particle effect: component '{}' is not registered",
            ParticleEffect::NAME
        ))
    })?;
    let value = serde_json::to_value(effect)
        .map_err(|error| SceneLoadError::new(format!("particle effect: {error}")))?;
    meta.parse_json(&value)
        .map_err(|error| SceneLoadError::new(format!("particle effect: {error}")))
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
    use ornis_render::particles::{ParticleEffectRef, ParticleEmitter};

    /// Writes `component` through the registry by `name`, reads it back and
    /// compares: what a text scene and the inspector do, in one place.
    fn assert_registered_round_trip<T>(name: &str, component: T)
    where
        T: serde::Serialize + serde::de::DeserializeOwned + PartialEq + std::fmt::Debug,
    {
        let meta = REGISTRY
            .by_name(name)
            .unwrap_or_else(|| panic!("{name} is registered"));
        let mut world = SmartStore::new();
        let entity = world.create_entity();
        let json = serde_json::to_value(&component).expect("serializes");
        meta.set_json(&mut world, entity, &json).expect("set");
        let stored = meta
            .get_json(&world, entity)
            .expect("get")
            .expect("present");
        let back: T = serde_json::from_value(stored).expect("typed view");
        assert_eq!(back, component);
    }

    #[test]
    fn the_decal_is_registered_and_round_trips() {
        // The registry is what a text scene and the inspector see: the
        // decal must be addressable by name and survive a JSON round trip.
        assert_registered_round_trip(
            "Decal",
            Decal {
                half_extents: glam::Vec3::new(1.0, 2.0, 3.0),
                priority: 7,
                receiver_mask: 0b101,
                ..Default::default()
            },
        );
    }

    #[test]
    fn the_particle_emitter_is_registered_and_round_trips() {
        // The emitter is scene-authorable like the decal: addressable by
        // name and stable across a JSON round trip.
        assert_registered_round_trip(
            "ParticleEmitter",
            ParticleEmitter {
                spawn_rate: 250.0,
                lifetime: [0.5, 1.5],
                blend: ornis_render::particles::ParticleBlend::Alpha,
                seed: 42,
                ..Default::default()
            },
        );
    }

    #[test]
    fn the_particle_effect_reference_and_runtime_effect_are_registered() {
        use ornis_render::particles::{
            ParticleEffect, ParticleEffectEmitter, ParticleField, ParticleForces,
        };

        // Downward gravity of the fixture: a non-default value proves the
        // nested force field survives the round trip.
        const GRAVITY_Y: f32 = -2.0;

        // The reference is what a scene persists; the parsed effect is the
        // inspector-editable runtime value derived from the asset file.
        assert!(REGISTRY.persists(ParticleEffectRef::NAME));
        assert!(!REGISTRY.persists("ParticleEffect"));
        assert_registered_round_trip(
            ParticleEffectRef::NAME,
            ParticleEffectRef {
                path: "assets/particles/spark.particle.ron".into(),
            },
        );
        assert_registered_round_trip(
            "ParticleEffect",
            ParticleEffect {
                emitters: vec![ParticleEffectEmitter {
                    emitter: ParticleEmitter {
                        spawn_rate: 30.0,
                        ..Default::default()
                    },
                    offset: glam::Vec3::new(0.0, 1.0, 0.0),
                }],
                forces: ParticleForces {
                    gravity: glam::Vec3::new(0.0, GRAVITY_Y, 0.0),
                    collision: ornis_render::particles::ParticleCollision::Kill,
                    field: ParticleField::Attractor {
                        center: glam::Vec3::ZERO,
                        strength: 1.0,
                        radius: 2.0,
                    },
                    ..Default::default()
                },
            },
        );
    }
}
