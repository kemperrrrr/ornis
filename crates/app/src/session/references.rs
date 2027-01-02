//! Reference expansion for scene loading: `instance` and `Model` containers
//! become member entities.
//!
//! A scene stores a reference, not the expanded hierarchy. [`Expander`] reads
//! every prefab once per load, [`InstanceBudget`] bounds the entity count and
//! overrides are patched onto the prefab before it is spawned. The members are
//! recorded on the session, so a save keeps the container's reference only.
//!
//! Extracted verbatim from `session.rs` (#408): the sandbox, budget, cycle and
//! override rules are unchanged.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use serde_json::Value;

use editor_backend::remote::ScenePath;
use ornis_assets::SceneLoadError;
use ornis_assets::scene::{CameraDesc, DEFAULT_AMBIENT, Scene};
use ornis_core::Entity;
use ornis_core::hierarchy::set_parent;

use crate::components::{component_from_json, ensure_inside_sandbox};

use super::{
    EditorSession, check_reference_path, instance_error, spawn_handle, spawn_scene_entity,
    subtree_entities,
};

/// Expands the `instance` and `Model` references of the loaded scene and
/// returns the member entities (instance members are recorded on the
/// session, so a save keeps their container's reference only).
pub(super) fn expand_scene_references(
    fresh: &mut EditorSession,
    ids: &[String],
    by_id: &HashMap<String, Entity>,
    models: Vec<(String, ornis_assets::ModelRef)>,
    instances: Vec<(String, ornis_assets::InstanceDesc)>,
) -> Result<Vec<Entity>, SceneLoadError> {
    let mut expander = Expander::new();
    let mut models: HashMap<String, ornis_assets::ModelRef> = models.into_iter().collect();
    let mut instances: HashMap<String, ornis_assets::InstanceDesc> =
        instances.into_iter().collect();
    let round = ReferenceRound {
        fresh,
        ids,
        by_id,
        models: &mut models,
        instances: &mut instances,
        expander: &mut expander,
        members: Vec::new(),
    };
    let expanded = round.expand();
    // Every prefab touched by this load (parsed or not): the host watches
    // them, so an edit re-expands the root scene. Written even on the error
    // path (the caller keeps it for a reload of the current source) so fixing
    // a broken prefab triggers reload. Effect files resolved while spawning
    // are already in the list: keep them.
    for path in expander.visited {
        if !fresh.reference_paths.contains(&path) {
            fresh.reference_paths.push(path);
        }
    }
    expanded
}

/// Mutable state of one expansion pass over the scene's reference containers.
struct ReferenceRound<'a> {
    /// World under construction; instances record their members here.
    fresh: &'a mut EditorSession,
    /// Container ids in file order.
    ids: &'a [String],
    /// Entity of each authored id.
    by_id: &'a HashMap<String, Entity>,
    /// Model references left to expand, keyed by container id.
    models: &'a mut HashMap<String, ornis_assets::ModelRef>,
    /// Instance references left to expand, keyed by container id.
    instances: &'a mut HashMap<String, ornis_assets::InstanceDesc>,
    /// Shared prefab cache, budget and visited set.
    expander: &'a mut Expander,
    /// Member entities spawned so far.
    members: Vec<Entity>,
}

impl ReferenceRound<'_> {
    /// Expands every reference container of the round, in file order (not
    /// "all instances, then all models"): spawn order, budget consumption and
    /// which reference hits the limit first must not depend on the kind.
    fn expand(mut self) -> Result<Vec<Entity>, SceneLoadError> {
        for id in self.ids {
            let container = *spawn_handle(self.by_id, id)?;
            if let Some(instance) = self.instances.remove(id) {
                let spawned = expand_instance(
                    &mut *self.fresh,
                    container,
                    &instance,
                    &mut *self.expander,
                    0,
                )?;
                self.members.extend(spawned.iter().copied());
                self.fresh.instance_members.extend(spawned);
                self.fresh.instance_descs.insert(container, instance);
            }
            if let Some(model) = self.models.remove(id) {
                let spawned = spawn_model_reference(
                    &mut *self.fresh,
                    container,
                    &model.path,
                    &mut self.expander.budget,
                )?;
                self.fresh.instance_members.extend(spawned.iter().copied());
                // glTF members carry no authored colliders today (the
                // container does), but they follow the same member rules as
                // instances.
                self.members.extend(spawned);
            }
        }
        Ok(self.members)
    }
}

/// Spawns the node hierarchy of the model referenced by `container` and
/// returns every created entity (the container excluded): they are instance
/// members and never saved.
///
/// The path goes through the scene sandbox and the model loads through this
/// world's [`AssetServer`](ornis_assets::AssetServer) — the scene stores the
/// reference, not the vertex soup.
fn spawn_model_reference(
    session: &mut EditorSession,
    container: Entity,
    path: &str,
    budget: &mut InstanceBudget,
) -> Result<Vec<Entity>, SceneLoadError> {
    // One place builds the prefixed error, so every failure names the model.
    let fail =
        |error: &dyn std::fmt::Display| SceneLoadError::new(format!("model '{path}': {error}"));
    let resolved = ScenePath::resolve(&session.scene_roots, path)
        .map_err(|error| fail(&error))?
        .as_path()
        .to_path_buf();
    // Load the real path after re-checking it: narrows the TOCTOU window
    // (check and read stay separate operations).
    let canonical = resolved.canonicalize().unwrap_or_else(|_| resolved.clone());
    ensure_inside_sandbox(&session.scene_roots, &canonical)?;
    // A model is external input: cap the bytes before the importer reads
    // them. A failed stat is an error, not a size of zero.
    let size = fs::metadata(&canonical)
        .map_err(|error| fail(&error))?
        .len();
    if size > MAX_MODEL_BYTES {
        return Err(fail(&"model file is too large"));
    }
    // The importer itself rejects remote/absolute/`..` URIs inside the glTF
    // (buffers and textures: `ornis_gltf` `resolve_local_uri`), so external
    // dependencies stay next to the model.
    // Only an asset this attempt actually loaded may be unloaded on failure:
    // a dedup hit belongs to the live scene.
    let already_loaded = session.world.assets().contains_path(&canonical);
    let handle: ornis_assets::Handle<ornis_assets::Model> = session
        .world
        .assets_mut()
        .load(&canonical)
        .map_err(|error| fail(&error))?;
    if !already_loaded {
        session.loaded_assets.push(handle.id());
    }
    // Charge before spawning: a glTF may hold thousands of nodes and the
    // budget must stop it *before* the work is done, not after. A handle that
    // does not resolve is an error, never a silent zero charge.
    let expected = {
        let model = session
            .world
            .assets()
            .get(&handle)
            .ok_or_else(|| fail(&"model handle vanished after load"))?;
        model.nodes.len() + model.primitives.len()
    };
    budget.charge(expected)?;
    let spawn = crate::ModelSpawn {
        parent: Some(container),
        ..crate::ModelSpawn::new(handle)
    };
    let root = session.world.spawn(spawn).map_err(|error| fail(&error))?;
    let members = session
        .store()
        .map(|store| subtree_entities(store, root))
        .unwrap_or_default();
    // The estimate was charged before the spawn; reconcile if the real
    // hierarchy is larger (an over-budget result is discarded by the caller).
    if members.len() > expected {
        budget.charge(members.len() - expected)?;
    }
    // Stable ids for the model's nodes, so a child attached to one can be
    // recorded (`attach`) and restored on load.
    let container_id = session.scene_ids.get(&container).cloned();
    let nodes: Vec<Entity> = session
        .store()
        .and_then(|store| store.read_lane::<crate::ModelInstance>())
        .and_then(|lane| lane.get(root).map(|instance| instance.nodes.clone()))
        .unwrap_or_default();
    if let Some(container_id) = container_id {
        for (index, node) in nodes.iter().enumerate() {
            session.assign_scene_id(*node, Some(&format!("{container_id}/node-{index}")));
        }
    }
    session.alive.extend(members.iter().copied());
    Ok(members)
}

/// Maximum scene-instance nesting: a scene file is external input.
const MAX_INSTANCE_DEPTH: usize = 16;

/// Expands `instance` under `container`: reads the prefab (sandboxed),
/// applies overrides, spawns its entities as members and recurses into the
/// prefab's own instances.
///
/// `stack` holds the canonical prefab paths of the current chain (cycle
/// detection) and `depth` bounds the nesting. Prefab ids are prefixed with
/// the container's scene id, so two instances of one prefab stay
/// independent and their internal parent links remain resolvable.
fn expand_instance(
    session: &mut EditorSession,
    container: Entity,
    instance: &ornis_assets::InstanceDesc,
    expander: &mut Expander,
    depth: usize,
) -> Result<Vec<Entity>, SceneLoadError> {
    let prepared = prepare_instance(session, container, instance, expander, depth)?;
    expander.stack.push(prepared.key.clone());
    let result = spawn_instance(session, container, prepared, expander, depth);
    expander.stack.pop();
    result
}

/// Upper bound of entities one scene load may create by expanding instances:
/// a prefab with two instances per level is exponential, and the file is
/// external input.
const MAX_INSTANCE_ENTITIES: usize = 4096;
/// Largest prefab file read from disk (bytes): a scene file is external
/// input and is parsed before the entity budget can reject it.
const MAX_PREFAB_BYTES: u64 = 8 * 1024 * 1024;
/// Largest model file handed to the AssetServer (bytes). A model is external
/// input too; the expansion budget bounds its entities, this bounds the read.
const MAX_MODEL_BYTES: u64 = 64 * 1024 * 1024;

/// State of one load's instance expansion: the current prefab chain (cycle
/// detection), the entity budget and the parsed-prefab cache.
struct Expander {
    stack: Vec<PathBuf>,
    budget: InstanceBudget,
    /// Parsed prefabs of this load, keyed by canonical path.
    prefabs: HashMap<PathBuf, std::sync::Arc<Scene>>,
    /// Every prefab path touched (including unreadable ones), for the watch.
    /// Ordered and deduplicated by construction. `Model` (`.glb`/`.gltf`)
    /// references are not recorded: they load through the asset server, not
    /// this prefab cache.
    visited: BTreeSet<PathBuf>,
}

impl Expander {
    fn new() -> Self {
        Self {
            stack: Vec::new(),
            budget: InstanceBudget {
                remaining: MAX_INSTANCE_ENTITIES,
            },
            prefabs: HashMap::new(),
            visited: BTreeSet::new(),
        }
    }

    /// Reads `key` once (canonical) and returns the shared prefab. `source`
    /// is the path as written in the scene: errors never leak the host
    /// layout.
    fn prefab(
        &mut self,
        key: &Path,
        source: &str,
    ) -> Result<std::sync::Arc<Scene>, SceneLoadError> {
        // Recorded before the read: a broken prefab must still be watched,
        // otherwise fixing it would not trigger a reload. The set does not
        // consult the cache, so a cached file stays recorded too.
        self.visited.insert(key.to_path_buf());
        if let Some(cached) = self.prefabs.get(key) {
            return Ok(std::sync::Arc::clone(cached));
        }
        let fail = |error: &dyn std::fmt::Display| instance_error(source, error);
        // TODO(#340): prefabs are read with `fs`, not through AssetServer, so
        // editing a prefab does not hot-reload its instances; reloading the
        // root scene re-expands them. The canonical key is read to shrink the
        // TOCTOU window (narrowed, not closed; the threat model is a local
        // editor, and the sandbox allows symlinks inside the workspace).
        // Bounded read: one descriptor for the size check and the read, so a
        // file that grows (or a special file with len 0) cannot hang the load.
        let mut file = fs::File::open(key).map_err(|error| fail(&error))?;
        let mut text = String::new();
        (&mut file)
            .take(MAX_PREFAB_BYTES + 1)
            .read_to_string(&mut text)
            .map_err(|error| fail(&error))?;
        if text.len() as u64 > MAX_PREFAB_BYTES {
            return Err(instance_error(source, "prefab file is too large"));
        }
        let scene = std::sync::Arc::new(Scene::from_ron(&text).map_err(|error| fail(&error))?);
        self.prefabs
            .insert(key.to_path_buf(), std::sync::Arc::clone(&scene));
        Ok(scene)
    }
}

/// Entity budget of one expansion.
struct InstanceBudget {
    remaining: usize,
}

impl InstanceBudget {
    /// Rejects `count` entities that could never fit, without charging them
    /// (used before the expensive component parsing).
    fn ensure(&self, count: usize) -> Result<(), SceneLoadError> {
        if count > self.remaining {
            return Err(SceneLoadError::new(format!(
                "instance expansion exceeds {MAX_INSTANCE_ENTITIES} entities"
            )));
        }
        Ok(())
    }

    /// Charges `count` entities against the budget.
    fn charge(&mut self, count: usize) -> Result<(), SceneLoadError> {
        self.remaining = self.remaining.checked_sub(count).ok_or_else(|| {
            SceneLoadError::new(format!(
                "instance expansion exceeds {MAX_INSTANCE_ENTITIES} entities"
            ))
        })?;
        Ok(())
    }
}

/// One prefab read and prepared for a container: prefixed ids, remapped
/// parent links, parsed components and the canonical path (cycle key).
struct PreparedInstance {
    key: PathBuf,
    /// Path as written in the instance, for error messages.
    source: String,
    /// Shared with the cache: overrides alone force a private copy.
    prefab: std::sync::Arc<Scene>,
    ids: Vec<String>,
    remap: HashMap<String, String>,
    components: Vec<crate::components::ParsedComponents>,
}

/// Resolves, reads, overrides and prefixes one prefab; nothing is spawned.
fn prepare_instance(
    session: &EditorSession,
    container: Entity,
    instance: &ornis_assets::InstanceDesc,
    expander: &mut Expander,
    depth: usize,
) -> Result<PreparedInstance, SceneLoadError> {
    let (key, prefab) = load_prefab(session, instance, expander, depth)?;
    // Reject an oversized prefab before parsing its components (the charge
    // itself happens at spawn, once all limits passed).
    expander.budget.ensure(prefab.entities.len())?;
    // Containers always have a scene id; the fallback stays handle-free.
    let container_id = match session.scene_ids.get(&container) {
        Some(id) => id.clone(),
        None => ornis_assets::IdAllocator::with_existing(session.scene_ids.values().cloned())
            .derive("instance"),
    };
    let source_ids = prefab
        .resolved_ids()
        .map_err(|error| SceneLoadError::new(format!("instance '{}': {error}", instance.scene)))?;
    let remap: HashMap<String, String> = source_ids
        .iter()
        .map(|id| (id.clone(), format!("{container_id}/{id}")))
        .collect();
    let ids: Vec<String> = source_ids
        .iter()
        .map(|id| remap.get(id).cloned().unwrap_or_else(|| id.clone()))
        .collect();
    // Prefixed ids must be free: a silent rename would break `remap`.
    for id in &ids {
        if session.id_entities.contains_key(id) {
            return Err(SceneLoadError::new(format!(
                "instance '{}': member id '{id}' already exists",
                instance.scene
            )));
        }
    }
    // A Model referenced by the prefab reads a file too: same sandbox.
    for desc in &prefab.entities {
        if let Some(model) = component_from_json::<ornis_assets::ModelRef>(
            &desc.components,
            ornis_assets::ModelRef::NAME,
        ) {
            check_reference_path(&session.scene_roots, "model", &model.path)?;
        }
    }
    let mut components = Vec::with_capacity(ids.len());
    for (desc, id) in prefab.entities.iter().zip(&ids) {
        components.push(crate::components::parse_scene_components(
            id,
            &desc.components,
        )?);
    }
    Ok(PreparedInstance {
        key,
        source: instance.scene.clone(),
        prefab,
        ids,
        remap,
        components,
    })
}

/// Resolves, sandboxes, cycle-checks and reads one prefab, applies its
/// overrides and validates that it carries no environment components.
/// Returns the canonical key (for the cycle stack) and the prefab.
fn load_prefab(
    session: &EditorSession,
    instance: &ornis_assets::InstanceDesc,
    expander: &mut Expander,
    depth: usize,
) -> Result<(PathBuf, std::sync::Arc<Scene>), SceneLoadError> {
    // One place builds the prefixed error, so every failure names the prefab.
    let fail = |error: &dyn std::fmt::Display| instance_error(&instance.scene, error);
    if depth >= MAX_INSTANCE_DEPTH {
        return Err(SceneLoadError::new(format!(
            "instance '{}': nested deeper than {MAX_INSTANCE_DEPTH}",
            instance.scene
        )));
    }
    let resolved = ScenePath::resolve(&session.scene_roots, &instance.scene)
        .map_err(|error| fail(&error))?
        .as_path()
        .to_path_buf();
    // Canonical when the file exists, so `A -> ./A` is still a cycle.
    let key = resolved.canonicalize().unwrap_or_else(|_| resolved.clone());
    // The sandbox verdict above was lexical-ish; re-check the real path.
    ensure_inside_sandbox(&session.scene_roots, &key)?;
    if expander.stack.contains(&key) {
        return Err(SceneLoadError::new(format!(
            "instance '{}': cyclic scene instance",
            instance.scene
        )));
    }
    // Parsed once per file even when several instances share it;
    // overrides alone need a private copy.
    let mut prefab = expander.prefab(&key, &instance.scene)?;
    // The loader materializes a prefab's root environment into entities
    // (ADR 0002). A prefab is content, not a scene of its own: its
    // environment is not part of the instance (the root scene owns lights,
    // camera and ambient), so those entities are dropped before overrides and
    // spawn. Pre-S5 behavior was a hard rejection of prefab lights/cameras.
    if prefab.has_environment_entities() {
        let mut owned = (*prefab).clone();
        owned.remove_environment_entities();
        owned.lights.clear();
        owned.camera = CameraDesc::default();
        owned.ambient = DEFAULT_AMBIENT;
        prefab = std::sync::Arc::new(owned);
    }
    if !instance.overrides.is_empty() {
        let mut owned = (*prefab).clone();
        apply_instance_overrides(&mut owned, &instance.overrides, &instance.scene)?;
        prefab = std::sync::Arc::new(owned);
    }
    // Pre-S5 the environment is root-scene state: a prefab light or camera
    // would bypass the single-camera rule and the environment derivation.
    // The instance+Model rule applies to prefabs exactly as to the root
    // scene (an override may have introduced either).
    for entity in prefab.scene_entities() {
        crate::components::reject_instance_and_model(entity)?;
        for name in ["Light", "Camera"] {
            if entity.components.contains_key(name) {
                return Err(SceneLoadError::new(format!(
                    "instance '{}': `{name}` inside a prefab is not supported yet",
                    instance.scene
                )));
            }
        }
    }
    Ok((key, prefab))
}

/// Spawns a prepared prefab under `container`, links its own parents and
/// recurses into its nested instances.
fn spawn_instance(
    session: &mut EditorSession,
    container: Entity,
    mut prepared: PreparedInstance,
    expander: &mut Expander,
    depth: usize,
) -> Result<Vec<Entity>, SceneLoadError> {
    expander.budget.charge(prepared.prefab.entities.len())?;
    let components = std::mem::take(&mut prepared.components);
    let legacy = prepared.prefab.format == ornis_assets::SCENE_FORMAT_LEGACY;
    let mut by_id = HashMap::new();
    let mut created = Vec::new();
    for ((desc, id), parsed) in prepared
        .prefab
        .entities
        .iter()
        .zip(&prepared.ids)
        .zip(components)
    {
        let entity = spawn_scene_entity(session, desc, id, parsed, legacy)?;
        by_id.insert(id.clone(), entity);
        created.push(entity);
    }
    link_instance_parents(session, container, &prepared, &by_id)?;
    created.extend(expand_instance_children(
        session, &prepared, &by_id, expander, depth,
    )?);
    Ok(created)
}

/// Links the prefab's own parent ids; its roots hang under `container`.
fn link_instance_parents(
    session: &mut EditorSession,
    container: Entity,
    prepared: &PreparedInstance,
    by_id: &HashMap<String, Entity>,
) -> Result<(), SceneLoadError> {
    let store = session
        .store_mut()
        .ok_or_else(|| SceneLoadError::new("editor world has no component store"))?;
    for (desc, id) in prepared.prefab.entities.iter().zip(&prepared.ids) {
        let Some(&entity) = by_id.get(id) else {
            return Err(SceneLoadError::new(format!(
                "instance '{}': missing spawn handle for '{id}'",
                prepared.source
            )));
        };
        let parent = match desc.parent_id() {
            Some(parent_id) => {
                let target = prepared.remap.get(parent_id).ok_or_else(|| {
                    SceneLoadError::new(format!(
                        "instance '{}': dangling parent '{parent_id}'",
                        prepared.source
                    ))
                })?;
                *by_id.get(target).ok_or_else(|| {
                    SceneLoadError::new(format!(
                        "instance '{}': dangling parent '{parent_id}'",
                        prepared.source
                    ))
                })?
            }
            None => container,
        };
        set_parent(store, entity, parent)
            .map_err(|error| SceneLoadError::new(format!("entity '{id}': {error}")))?;
    }
    Ok(())
}

/// Recurses into the prefab's nested instances and Model references (their
/// paths are workspace-relative and were sandboxed in `prepare_instance`).
fn expand_instance_children(
    session: &mut EditorSession,
    prepared: &PreparedInstance,
    by_id: &HashMap<String, Entity>,
    expander: &mut Expander,
    depth: usize,
) -> Result<Vec<Entity>, SceneLoadError> {
    let mut created = Vec::new();
    for (desc, id) in prepared.prefab.entities.iter().zip(&prepared.ids) {
        let Some(&node_entity) = by_id.get(id) else {
            return Err(SceneLoadError::new(format!(
                "instance '{}': missing spawn handle for '{id}'",
                prepared.source
            )));
        };
        let mut members = Vec::new();
        if let Some(nested) = desc.instance.clone() {
            members.extend(expand_instance(
                session,
                node_entity,
                &nested,
                expander,
                depth + 1,
            )?);
            session.instance_descs.insert(node_entity, nested);
        }
        if let Some(model) = component_from_json::<ornis_assets::ModelRef>(
            &desc.components,
            ornis_assets::ModelRef::NAME,
        ) {
            members.extend(spawn_model_reference(
                session,
                node_entity,
                &model.path,
                &mut expander.budget,
            )?);
        }
        // One registration path for every member, of either kind.
        session.instance_members.extend(members.iter().copied());
        created.extend(members);
    }
    Ok(created)
}

/// Applies an instance's point overrides to the prefab: `Component` targets
/// the prefab root, `node.Component` the node with that prefab-local id.
fn apply_instance_overrides(
    prefab: &mut Scene,
    overrides: &BTreeMap<String, Value>,
    source: &str,
) -> Result<(), SceneLoadError> {
    if overrides.is_empty() {
        return Ok(());
    }
    let ids = prefab
        .resolved_ids()
        .map_err(|error| instance_error(source, error))?;
    // A `Component` override targets "the" root, so the exactly-one-root
    // requirement only applies when such a key exists: a multi-root prefab is
    // otherwise valid (a forest), and node overrides address it by id.
    let root = if overrides.keys().any(|key| !key.contains('.')) {
        let roots: Vec<usize> = prefab
            .entities
            .iter()
            .enumerate()
            .filter(|(_, entity)| entity.parent_id().is_none())
            .map(|(index, _)| index)
            .collect();
        match roots.as_slice() {
            [root] => Some(*root),
            _ => {
                return Err(SceneLoadError::new(format!(
                    "instance '{source}': a root override needs exactly one root entity, found {}",
                    roots.len()
                )));
            }
        }
    } else {
        None
    };
    for (key, value) in overrides {
        // Last dot: node ids may contain dots (`arm.left`), component names
        // never do.
        let (target, component) = match key.rsplit_once('.') {
            Some((node, component)) => {
                let index = ids.iter().position(|id| id == node).ok_or_else(|| {
                    SceneLoadError::new(format!(
                        "instance '{source}': override names unknown node '{node}'"
                    ))
                })?;
                (index, component)
            }
            None => (
                root.ok_or_else(|| {
                    SceneLoadError::new(format!(
                        "instance '{source}': root override without a single root entity"
                    ))
                })?,
                key.as_str(),
            ),
        };
        prefab.entities[target]
            .components
            .insert(component.to_owned(), value.clone());
        prefab.entities[target]
            .sync_view_from_components()
            .map_err(|error| instance_error(source, error))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::tests::{
        component_of, custom, custom_events, drain_all, error_events, sandboxed_session, scene_of,
        set_component, write_prefab,
    };
    use super::super::{FileWatch, poll_scene_watches, reference_watches, sync_prefab_watches};
    use super::*;
    use crossbeam_channel::{Sender, unbounded};
    use editor_backend::ipc::{GameEvent, UiCommand};
    use editor_backend::remote::SceneRoots;
    use glam::Vec3;
    use ornis_assets::scene::TransformDesc;
    use ornis_core::hierarchy::ChildOf;
    use ornis_editor::EditorMode;
    use std::time::{Duration, SystemTime};

    /// A `Model` component references a glTF by path: the editor loads it
    /// through the AssetServer, spawns its hierarchy and saves the reference
    /// back, not the expanded entities.
    #[test]
    fn model_reference_expands_and_saves_as_a_reference() {
        let (mut world, dir) = sandboxed_session("model-ref");
        let starter = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/starter/ual1_standard.glb");
        fs::copy(&starter, dir.join("assets/hero.glb")).expect("copy model");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(
            path.as_path(),
            r#"
            Scene(
                format: 1,
                name: "models",
                entities: [
                    (id: "hero", components: {"Name": "Hero", "Model": {"path": "assets/hero.glb"}}),
                ],
                lights: [],
                ambient: (0.1, 0.1, 0.1),
            )
            "#,
        )
        .expect("write scene");
        world.load_scene_file(&path).expect("loads the model");
        assert!(
            !world.instance_members.is_empty(),
            "model hierarchy spawned"
        );
        assert!(world.alive.len() > 1, "members join the protocol list");
        // The model handle lives in the surviving AssetServer (it was loaded
        // while building the replacement world).
        let handle = world
            .store()
            .and_then(|store| store.read_lane::<crate::ModelInstance>())
            .and_then(|lane| lane.data.first().map(|instance| instance.model))
            .expect("model instance");
        assert!(
            world.world.assets().get(&handle).is_some(),
            "the loaded model survives the session swap"
        );

        world.save_scene_file(&path).expect("save");
        let on_disk =
            Scene::from_ron(&fs::read_to_string(path.as_path()).unwrap()).expect("valid RON");
        let authored: Vec<_> = on_disk.scene_entities().collect();
        assert_eq!(authored.len(), 1, "only the container is saved");
        assert!(
            authored[0]
                .components
                .contains_key(ornis_assets::ModelRef::NAME),
            "the reference survives"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn model_reference_is_sandboxed_and_missing_files_are_typed() {
        let (mut world, dir) = sandboxed_session("model-errors");
        world.spawn(Some("Keep".into()));
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        let scene = |model: &str| {
            format!(
                r#"
                Scene(
                    format: 1,
                    name: "models",
                    entities: [
                        (id: "hero", components: {{"Name": "Hero", "Model": {{"path": "{model}"}}}}),
                    ],
                    lights: [],
                    ambient: (0.1, 0.1, 0.1),
                )
                "#
            )
        };
        fs::write(path.as_path(), scene("../outside.glb")).expect("write escaping");
        let error = world.load_scene_file(&path).expect_err("sandbox");
        assert!(error.to_string().contains("model"), "{error}");

        fs::write(path.as_path(), scene("assets/nope.glb")).expect("write missing");
        let error = world.load_scene_file(&path).expect_err("missing model");
        assert!(error.to_string().contains("nope.glb"), "{error}");
        assert_eq!(world.entity_count(), 1, "the world is untouched");
        assert_eq!(world.name_of(world.alive[0]).as_deref(), Some("Keep"));
        let _ = fs::remove_dir_all(&dir);
    }

    /// Current text of the `guard` prefab written by [`write_prefab`].
    fn guard_text(dir: &Path) -> String {
        fs::read_to_string(dir.join("assets/prefabs/guard.ron")).expect("guard prefab")
    }

    /// Scene text instantiating `prefab` under one container.
    fn scene_with_instance(prefab: &str) -> String {
        format!(
            r#"
            Scene(
                format: 1,
                name: "level",
                entities: [
                    (id: "npc", components: {{"Name": "Npc"}}, instance: (scene: "{prefab}", overrides: {{}})),
                ],
                lights: [],
                ambient: (0.1, 0.1, 0.1),
            )
            "#
        )
    }

    /// Whether an alive entity carries `name`.
    fn has_name(world: &EditorSession, name: &str) -> bool {
        world
            .alive
            .iter()
            .any(|entity| world.name_of(*entity).as_deref() == Some(name))
    }

    /// Clears the prefab watchers' mtime baselines: the poll logic is what is
    /// under test, not the filesystem's timestamp granularity
    /// ([`prefab_watch_fires_on_a_real_mtime_change`] covers the real mtime).
    fn reset_prefabs(prefab_watches: &mut [FileWatch]) {
        for watch in prefab_watches.iter_mut() {
            watch.last_mtime = None;
        }
    }

    /// Polls the watchers once with cleared prefab baselines. The root scene
    /// watcher keeps its baseline unless the test clears it on purpose.
    fn poll_watches(
        world: &mut EditorSession,
        scene_watch: &mut Option<FileWatch>,
        prefab_watches: &mut [FileWatch],
        ev_tx: &Sender<GameEvent>,
    ) {
        reset_prefabs(prefab_watches);
        poll_scene_watches(world, scene_watch, prefab_watches, ev_tx);
    }

    /// [`poll_watches`] for the common case without a root scene watcher.
    fn poll_prefabs(
        world: &mut EditorSession,
        prefab_watches: &mut [FileWatch],
        ev_tx: &Sender<GameEvent>,
    ) {
        poll_watches(world, &mut None, prefab_watches, ev_tx);
    }

    #[test]
    fn instance_expands_with_overrides_and_saves_as_reference() {
        let (mut world, dir) = sandboxed_session("instance");
        let scene = write_prefab(&dir);
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(path.as_path(), scene).expect("write scene");
        world.load_scene_file(&path).expect("instance expands");
        assert_eq!(world.instance_members.len(), 2, "guard + hat are members");
        let container = world.id_entities["npc"];
        assert!(
            world.instance_descs.contains_key(&container),
            "reference kept"
        );

        // The override targets the prefab root, the child composes under it.
        let root = world.id_entities["npc/guard"];
        let hat = world.id_entities["npc/hat"];
        let store = world.store().expect("store");
        let root_pose = store
            .read_lane::<TransformDesc>()
            .and_then(|lane| lane.get(root).cloned())
            .expect("root pose");
        assert_eq!(root_pose.translation, Vec3::new(4.0, 0.0, 0.0));
        let hat_global = store
            .read_lane::<ornis_core::GlobalTransform>()
            .and_then(|lane| lane.get(hat).copied())
            .expect("hat global");
        assert_eq!(
            hat_global.translation,
            Vec3::new(4.0, 2.0, 0.0),
            "a `node.Component` override reaches that node"
        );

        world.save_scene_file(&path).expect("save");
        let first = fs::read_to_string(path.as_path()).unwrap();
        let on_disk = Scene::from_ron(&first).expect("valid RON");
        let authored: Vec<_> = on_disk.scene_entities().collect();
        assert_eq!(authored.len(), 1, "only the container is saved");
        let instance = authored[0].instance.as_ref().expect("reference");
        assert_eq!(instance.scene, "assets/prefabs/guard.ron");
        assert!(instance.overrides.contains_key("Transform"));
        world.save_scene_file(&path).expect("save again");
        assert_eq!(
            fs::read_to_string(path.as_path()).unwrap(),
            first,
            "instance save is stable"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn prefab_edit_reloads_the_loaded_source_not_the_default() {
        let (ev_tx, _ev_rx) = unbounded();
        let (mut world, dir) = sandboxed_session("prefab-source");
        let scene = write_prefab(&dir);
        // The default file holds a different world: reloading it by mistake
        // would show up as its scene name.
        let default = dir.join("editor/scene.ron");
        fs::write(
            &default,
            r#"Scene(format: 1, name: "default", entities: [], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write default");
        let custom_path = world.scene_path("editor/custom.ron").expect("sandboxed");
        fs::write(custom_path.as_path(), scene).expect("write custom");
        world.load_scene_file(&custom_path).expect("loads custom");
        let prefab = world.reference_paths()[0].clone();
        let text = fs::read_to_string(&prefab).expect("prefab");
        fs::write(&prefab, text.replace("Hat", "Cap")).expect("edit prefab");

        // The scene watcher points at the default file (it never changed).
        let mut scene_watch = Some(FileWatch::new(default));
        let mut prefab_watches = reference_watches(&world);
        poll_watches(&mut world, &mut scene_watch, &mut prefab_watches, &ev_tx);
        assert_eq!(world.scene_name, "level", "the custom source was reloaded");
        assert!(
            world
                .alive
                .iter()
                .any(|entity| world.name_of(*entity).as_deref() == Some("Cap")),
            "the prefab edit is visible"
        );
        // The watchers follow the world (a load changes the reference set).
        world
            .load_scene_file(&custom_path)
            .expect("reloads the custom source");
        sync_prefab_watches(&world, &mut prefab_watches);
        assert_eq!(prefab_watches.len(), world.reference_paths().len());
        let _ = fs::remove_dir_all(&dir);
    }

    /// The full watcher cycle on the root scene: edit the prefab, poll,
    /// break it, poll (world kept, error reported, broken file still
    /// watched), fix it, poll again and see the repaired world.
    #[test]
    fn prefab_edit_reloads_the_root_scene() {
        let (ev_tx, ev_rx) = unbounded();
        let (mut world, dir) = sandboxed_session("prefab-reload");
        let scene = write_prefab(&dir);
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(path.as_path(), scene).expect("write scene");
        world.load_scene_file(&path).expect("loads");
        let prefab = world
            .reference_paths()
            .first()
            .expect("the prefab is a tracked reference")
            .clone();
        assert!(prefab.ends_with("assets/prefabs/guard.ron"), "{prefab:?}");

        // Rename an entity inside the prefab: the poll reloads the root.
        fs::write(&prefab, guard_text(&dir).replace("Hat", "Cap")).expect("edit prefab");
        let mut watches = reference_watches(&world);
        poll_prefabs(&mut world, &mut watches, &ev_tx);
        assert!(has_name(&world, "Cap"), "the prefab edit is visible");

        // A broken prefab keeps the world and reports the error to the UI.
        let entities_before = world.entity_count();
        fs::write(&prefab, "not ron {{{").expect("break prefab");
        let mut watches = reference_watches(&world);
        poll_prefabs(&mut world, &mut watches, &ev_tx);
        assert_eq!(
            world.entity_count(),
            entities_before,
            "the world is untouched"
        );
        assert!(
            world.reference_paths().contains(&prefab),
            "the broken prefab stays watched"
        );
        let events = drain_all(&ev_rx);
        assert_eq!(custom_events(&events, "error").len(), 1, "the UI sees it");

        // Fixing it reloads on the next poll: the watch survived the error.
        fs::write(&prefab, guard_text(&dir).replace("Hat", "Cap")).expect("fix prefab");
        let mut watches = reference_watches(&world);
        poll_prefabs(&mut world, &mut watches, &ev_tx);
        assert!(has_name(&world, "Cap"), "the fixed prefab reloads");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn nested_prefab_is_watched() {
        let (ev_tx, _ev_rx) = unbounded();
        let (mut world, dir) = sandboxed_session("prefab-nested");
        let _ = write_prefab(&dir);
        fs::write(
            dir.join("assets/prefabs/outer.ron"),
            r#"
            Scene(
                format: 1,
                name: "outer",
                entities: [
                    (id: "inner", components: {"Name": "Inner"}, instance: (
                        scene: "assets/prefabs/guard.ron",
                        overrides: {},
                    )),
                ],
                lights: [],
                ambient: (0.1, 0.1, 0.1),
            )
            "#,
        )
        .expect("write outer");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(
            path.as_path(),
            scene_with_instance("assets/prefabs/outer.ron"),
        )
        .expect("write scene");
        world.load_scene_file(&path).expect("nested expands");
        assert!(
            world
                .reference_paths()
                .iter()
                .any(|path| path.ends_with("assets/prefabs/outer.ron")),
            "the referenced prefab is tracked"
        );
        assert!(
            world
                .reference_paths()
                .iter()
                .any(|path| path.ends_with("assets/prefabs/guard.ron")),
            "the nested prefab is tracked too"
        );

        // Editing the nested prefab reloads the root scene.
        let guard = dir
            .join("assets/prefabs/guard.ron")
            .canonicalize()
            .expect("canonical guard");
        fs::write(&guard, guard_text(&dir).replace("Hat", "Cap")).expect("edit nested");
        let mut watches = reference_watches(&world);
        poll_prefabs(&mut world, &mut watches, &ev_tx);
        assert!(has_name(&world, "Cap"), "the nested edit is visible");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn deleted_prefab_stays_watched_and_reloads_when_recreated() {
        let (ev_tx, _ev_rx) = unbounded();
        let (mut world, dir) = sandboxed_session("prefab-deleted");
        let scene = write_prefab(&dir);
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(path.as_path(), scene).expect("write scene");
        world.load_scene_file(&path).expect("loads");
        let prefab = world.reference_paths()[0].clone();
        let text = guard_text(&dir);
        let mut watches = reference_watches(&world);

        // A deleted prefab cannot reload the world, but the watcher stays.
        fs::remove_file(&prefab).expect("delete prefab");
        poll_prefabs(&mut world, &mut watches, &ev_tx);
        assert!(has_name(&world, "Hat"), "the world is untouched");

        // Recreating it fires the same watcher and the world reloads.
        fs::write(&prefab, text.replace("Hat", "Cap")).expect("recreate prefab");
        poll_prefabs(&mut world, &mut watches, &ev_tx);
        assert!(has_name(&world, "Cap"), "the recreated prefab reloads");
        let _ = fs::remove_dir_all(&dir);
    }

    /// A failed load of another scene keeps the live world's watchers: its
    /// prefabs must not reload the file that is still open.
    #[test]
    fn failed_load_of_another_scene_keeps_the_current_watchers() {
        let (ev_tx, _ev_rx) = unbounded();
        let (mut world, dir) = sandboxed_session("prefab-failed-load");
        let scene = write_prefab(&dir);
        let a_path = world.scene_path("editor/a.ron").expect("sandboxed");
        fs::write(a_path.as_path(), scene).expect("write a");
        world.load_scene_file(&a_path).expect("a loads");
        let a_references = world.reference_paths().to_vec();
        assert!(!a_references.is_empty());

        // B references a broken prefab: its load fails and A stays live.
        let broken = dir.join("assets/prefabs/broken.ron");
        fs::write(&broken, "not ron {{{").expect("write broken");
        let b_path = world.scene_path("editor/b.ron").expect("sandboxed");
        fs::write(
            b_path.as_path(),
            scene_with_instance("assets/prefabs/broken.ron"),
        )
        .expect("write b");
        world.load_scene_file(&b_path).expect_err("broken prefab");
        assert_eq!(world.loaded_path.as_deref(), Some(a_path.as_path()));
        assert_eq!(
            world.reference_paths(),
            a_references.as_slice(),
            "B's prefabs do not steal A's watchers"
        );

        // Editing B's prefab must not reload A: no watcher fires.
        let mut watches = reference_watches(&world);
        fs::write(&broken, guard_text(&dir)).expect("edit broken");
        let version = world.version();
        let mut scene_watch = None;
        poll_scene_watches(&mut world, &mut scene_watch, &mut watches, &ev_tx);
        assert_eq!(world.version(), version, "A was not reloaded");
        assert!(has_name(&world, "Hat"));
        let _ = fs::remove_dir_all(&dir);
    }

    /// A prefab edit during Play is deferred: the watcher is not polled, so
    /// the change fires after Stop instead of silently dropping the Play
    /// snapshot mid-simulation.
    #[test]
    fn prefab_reload_is_deferred_until_stop() {
        let (ev_tx, _ev_rx) = unbounded();
        let (mut world, dir) = sandboxed_session("prefab-play");
        let scene = write_prefab(&dir);
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(path.as_path(), scene).expect("write scene");
        world.load_scene_file(&path).expect("loads");
        let prefab = world.reference_paths()[0].clone();
        let mut watches = reference_watches(&world);

        world.play();
        fs::write(&prefab, guard_text(&dir).replace("Hat", "Cap")).expect("edit prefab");
        poll_prefabs(&mut world, &mut watches, &ev_tx);
        assert_eq!(world.mode(), EditorMode::Play, "Play is not interrupted");
        assert!(has_name(&world, "Hat"), "the reload waits for Stop");

        world.stop();
        poll_prefabs(&mut world, &mut watches, &ev_tx);
        assert_eq!(world.mode(), EditorMode::Edit);
        assert!(
            has_name(&world, "Cap"),
            "the deferred edit applies after Stop"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    /// A root watcher that only sees the session's own save must not swallow
    /// a prefab edit from the same tick.
    #[test]
    fn prefab_edit_applies_when_the_root_self_save_is_pending() {
        let (ev_tx, _ev_rx) = unbounded();
        let (mut world, dir) = sandboxed_session("prefab-self-save");
        let scene = write_prefab(&dir);
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(path.as_path(), scene).expect("write scene");
        world.load_scene_file(&path).expect("loads");
        // The session's own save leaves the fingerprint the root poll matches.
        world.save_scene_file(&path).expect("save");

        let mut scene_watch = Some(FileWatch::new(path.as_path().to_path_buf()));
        let mut watches = reference_watches(&world);
        let prefab = world.reference_paths()[0].clone();
        fs::write(&prefab, guard_text(&dir).replace("Hat", "Cap")).expect("edit prefab");
        // The root watcher must fire for the self-save gate to be exercised.
        scene_watch.as_mut().expect("watch").last_mtime = None;
        poll_watches(&mut world, &mut scene_watch, &mut watches, &ev_tx);
        assert!(
            has_name(&world, "Cap"),
            "the prefab edit is not swallowed by the self-save gate"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    /// Two prefabs edited together (a `git checkout`) must reload once: every
    /// watcher is polled, so none keeps a stale baseline for the next tick.
    #[test]
    fn two_changed_prefabs_reload_once() {
        let (ev_tx, ev_rx) = unbounded();
        let (mut world, dir) = sandboxed_session("prefab-two-changed");
        let _ = write_prefab(&dir);
        let guard = dir.join("assets/prefabs/guard.ron");
        let shield = dir.join("assets/prefabs/shield.ron");
        fs::copy(&guard, &shield).expect("copy prefab");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        let instance = |id: &str, prefab: &str| {
            format!(
                r#"(id: "{id}", components: {{"Name": "{id}"}}, instance: (scene: "assets/prefabs/{prefab}", overrides: {{}}))"#
            )
        };
        fs::write(
            path.as_path(),
            format!(
                "Scene(format: 1, name: \"level\", entities: [{}, {}], lights: [], ambient: (0.1, 0.1, 0.1))",
                instance("a", "guard.ron"),
                instance("b", "shield.ron")
            ),
        )
        .expect("write scene");
        world.load_scene_file(&path).expect("loads");
        let mut watches = reference_watches(&world);
        assert_eq!(watches.len(), 2, "both prefabs are watched");

        // Both change at once; the baselines are cleared once, together.
        fs::write(&guard, guard_text(&dir).replace("Hat", "Cap")).expect("edit guard");
        fs::write(&shield, guard_text(&dir).replace("Hat", "Cap")).expect("edit shield");
        reset_prefabs(&mut watches);
        let mut scene_watch = None;
        poll_scene_watches(&mut world, &mut scene_watch, &mut watches, &ev_tx);
        let events = drain_all(&ev_rx);
        assert_eq!(
            custom_events(&events, "warning").len(),
            1,
            "one reload for two edits"
        );

        // No reset before the second poll: a short-circuited watcher would
        // still hold its stale baseline and reload again.
        let version = world.version();
        poll_scene_watches(&mut world, &mut scene_watch, &mut watches, &ev_tx);
        assert_eq!(world.version(), version, "no redundant second reload");
        assert!(drain_all(&ev_rx).is_empty(), "and no duplicate events");
        let _ = fs::remove_dir_all(&dir);
    }

    /// The watcher sees a real filesystem mtime change: no baseline reset, and
    /// the timestamp is moved forward explicitly so even a coarse (1 s) mtime
    /// granularity cannot hide the edit.
    #[test]
    fn prefab_watch_fires_on_a_real_mtime_change() {
        let (ev_tx, _ev_rx) = unbounded();
        let (mut world, dir) = sandboxed_session("prefab-mtime");
        let scene = write_prefab(&dir);
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(path.as_path(), scene).expect("write scene");
        world.load_scene_file(&path).expect("loads");
        let prefab = world.reference_paths()[0].clone();
        let mut watches = reference_watches(&world);

        fs::write(&prefab, guard_text(&dir).replace("Hat", "Cap")).expect("edit prefab");
        fs::OpenOptions::new()
            .write(true)
            .open(&prefab)
            .expect("open prefab")
            .set_modified(SystemTime::now() + Duration::from_secs(2))
            .expect("set mtime");

        let mut scene_watch = None;
        poll_scene_watches(&mut world, &mut scene_watch, &mut watches, &ev_tx);
        assert!(has_name(&world, "Cap"), "a real mtime change reloads");
        let _ = fs::remove_dir_all(&dir);
    }

    /// A failed reload of the current scene keeps its watchers even when the
    /// second path reaches the same file through a symlink: the source
    /// comparison is canonical, not lexical.
    #[cfg(unix)]
    #[test]
    fn symlinked_source_keeps_the_watchers_of_a_failed_reload() {
        use std::os::unix::fs::symlink;
        let (ev_tx, _ev_rx) = unbounded();
        let (mut world, dir) = sandboxed_session("prefab-symlink-source");
        let _ = write_prefab(&dir);
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(
            path.as_path(),
            scene_with_instance("assets/prefabs/guard.ron"),
        )
        .expect("write scene");
        world.load_scene_file(&path).expect("loads");
        assert!(
            world
                .reference_paths()
                .iter()
                .any(|reference| reference.ends_with("assets/prefabs/guard.ron")),
        );

        // The same scene file reached through a symlink now references a
        // broken prefab: the reload fails but must keep watching it.
        let broken = dir.join("assets/prefabs/broken.ron");
        fs::write(&broken, "not ron {{{").expect("write broken");
        fs::write(
            path.as_path(),
            scene_with_instance("assets/prefabs/broken.ron"),
        )
        .expect("rewrite scene");
        symlink(path.as_path(), dir.join("editor/alias.ron")).expect("symlink");
        let alias = world.scene_path("editor/alias.ron").expect("sandboxed");
        world.load_scene_file(&alias).expect_err("broken prefab");
        assert!(
            world
                .reference_paths()
                .iter()
                .any(|reference| reference.ends_with("assets/prefabs/broken.ron")),
            "the failed reload keeps its own prefabs watched, not the stale ones"
        );

        // Fixing the broken prefab reloads through that watcher.
        fs::write(&broken, guard_text(&dir)).expect("fix broken");
        let mut watches = reference_watches(&world);
        poll_prefabs(&mut world, &mut watches, &ev_tx);
        assert!(has_name(&world, "Hat"), "the fixed prefab reloads");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn two_instances_are_independent() {
        let (mut world, dir) = sandboxed_session("two-instances");
        let _ = write_prefab(&dir);
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        let instance = |id: &str| {
            format!(
                r#"(id: "{id}", components: {{"Name": "{id}"}}, instance: (scene: "assets/prefabs/guard.ron", overrides: {{}}))"#
            )
        };
        fs::write(
            path.as_path(),
            format!(
                "Scene(format: 1, name: \"level\", entities: [{}, {}], lights: [], ambient: (0.1, 0.1, 0.1))",
                instance("a"),
                instance("b")
            ),
        )
        .expect("write scene");
        world.load_scene_file(&path).expect("both expand");
        assert_eq!(world.instance_members.len(), 4);
        let a_hat = world.id_entities["a/hat"];
        let b_hat = world.id_entities["b/hat"];
        assert_ne!(a_hat, b_hat, "each instance gets its own entities");
        {
            let store = world.world_mut().store_mut().expect("store");
            let mut lane = store.write_lane::<TransformDesc>().expect("lane");
            lane.get_mut(a_hat).expect("a hat").translation = Vec3::new(9.0, 9.0, 9.0);
        }
        let store = world.store().expect("store");
        assert_eq!(
            store
                .read_lane::<TransformDesc>()
                .and_then(|lane| lane.get(b_hat).cloned())
                .expect("b hat")
                .translation,
            Vec3::new(0.0, 1.0, 0.0),
            "the other instance is untouched"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn cyclic_and_too_deep_instances_are_rejected() {
        let (mut world, dir) = sandboxed_session("instance-errors");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::create_dir_all(dir.join("assets/prefabs")).expect("prefab dir");
        for (from, to) in [("a", "b"), ("b", "a")] {
            fs::write(
                dir.join(format!("assets/prefabs/{from}.ron")),
                format!(
                    r#"Scene(format: 1, name: "{from}", entities: [(id: "root", components: {{"Name": "Root"}}, instance: (scene: "assets/prefabs/{to}.ron", overrides: {{}}))], lights: [], ambient: (0.1, 0.1, 0.1))"#
                ),
            )
            .expect("write prefab");
        }
        fs::write(
            path.as_path(),
            r#"Scene(format: 1, name: "level", entities: [(id: "npc", components: {"Name": "Npc"}, instance: (scene: "assets/prefabs/a.ron", overrides: {}))], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write scene");
        let error = world.load_scene_file(&path).expect_err("cycle");
        assert!(error.to_string().contains("cyclic"), "{error}");

        // A 17-deep chain exceeds the nesting limit (16).
        for level in 0..17 {
            let next = if level == 16 {
                String::new()
            } else {
                format!(
                    r#", (id: "next", components: {{"Name": "Next"}}, instance: (scene: "assets/prefabs/deep{}.ron", overrides: {{}}))"#,
                    level + 1
                )
            };
            fs::write(
                dir.join(format!("assets/prefabs/deep{level}.ron")),
                format!(
                    r#"Scene(format: 1, name: "deep{level}", entities: [(id: "root", components: {{"Name": "Level"}}){next}], lights: [], ambient: (0.1, 0.1, 0.1))"#
                ),
            )
            .expect("write prefab");
        }
        fs::write(
            path.as_path(),
            r#"Scene(format: 1, name: "level", entities: [(id: "deep", components: {"Name": "Deep"}, instance: (scene: "assets/prefabs/deep0.ron", overrides: {}))], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write scene");
        let error = world.load_scene_file(&path).expect_err("too deep");
        assert!(error.to_string().contains("nested deeper"), "{error}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn child_of_an_instance_member_keeps_its_attachment() {
        let (mut world, dir) = sandboxed_session("member-attach");
        let _ = write_prefab(&dir);
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(
            path.as_path(),
            r#"Scene(format: 1, name: "level", entities: [(id: "npc", components: {"Name": "Npc"}, instance: (scene: "assets/prefabs/guard.ron", overrides: {}))], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write scene");
        world.load_scene_file(&path).expect("loads");
        let member = world.id_entities["npc/guard"];
        let child = world.spawn(Some("Child".into()));
        {
            let store = world.world_mut().store_mut().expect("store");
            let pose = TransformDesc::from_translation(Vec3::new(1.0, 0.0, 0.0));
            store.insert(
                child,
                ornis_core::Transform {
                    translation: pose.translation,
                    rotation: pose.rotation,
                    scale: pose.scale,
                },
            );
            store.insert(child, pose);
            ornis_core::set_parent(store, child, member).expect("child under member");
        }
        ornis_core::hierarchy::propagate_transforms(world.world_mut().store_mut().expect("store"));
        let before = world
            .store()
            .and_then(|store| store.read_lane::<ornis_core::GlobalTransform>())
            .and_then(|lane| lane.get(child).copied())
            .expect("child global");

        world.save_scene_file(&path).expect("save");
        let on_disk =
            Scene::from_ron(&fs::read_to_string(path.as_path()).unwrap()).expect("valid RON");
        let child_desc = on_disk
            .entities
            .iter()
            .find(|entity| entity.name == "Child")
            .expect("child saved");
        assert_eq!(
            child_desc.attach.as_deref(),
            Some("npc/guard"),
            "the precise member link is recorded"
        );
        assert_eq!(
            child_desc.parent.as_deref(),
            Some("npc"),
            "`parent` stays the nearest saved ancestor (the file must load)"
        );

        let mut restored = EditorSession::with_roots(SceneRoots::new(&dir));
        restored
            .load_scene_file(&path)
            .expect("the saved file loads");
        let restored_member = restored.id_entities["npc/guard"];
        let restored_child = restored
            .alive
            .iter()
            .copied()
            .find(|entity| restored.name_of(*entity).as_deref() == Some("Child"))
            .expect("child reloaded");
        let link = restored
            .store()
            .and_then(|store| store.read_lane::<ChildOf>())
            .and_then(|lane| lane.get(restored_child).copied())
            .map(ChildOf::parent);
        assert_eq!(
            link,
            Some(restored_member),
            "the attachment is restored after expansion"
        );
        let after = restored
            .store()
            .and_then(|store| store.read_lane::<ornis_core::GlobalTransform>())
            .and_then(|lane| lane.get(restored_child).copied())
            .expect("restored child global");
        assert!(
            (after.translation - before.translation).length() < 1e-5,
            "the world position survives save -> load: {before:?} vs {after:?}"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn attachment_to_an_unknown_member_is_an_error() {
        let (mut world, dir) = sandboxed_session("attach-dangling");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(
            path.as_path(),
            r#"Scene(format: 1, name: "level", entities: [(id: "child", components: {"Name": "Child"}, attach: "ghost/node")], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write scene");
        let error = world.load_scene_file(&path).expect_err("dangling attach");
        assert!(error.to_string().contains("ghost/node"), "{error}");
        let _ = fs::remove_dir_all(&dir);
    }

    /// Writes `scene` to the sandbox scene path and returns the load error.
    fn load_error_of(world: &mut EditorSession, scene: &str) -> String {
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(path.as_path(), scene).expect("write scene");
        world
            .load_scene_file(&path)
            .expect_err("scene must be rejected")
            .to_string()
    }

    #[test]
    fn instance_expansion_budget_is_enforced() {
        let (mut world, dir) = sandboxed_session("instance-budget");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::create_dir_all(dir.join("assets/prefabs")).expect("prefab dir");
        // 13 levels with two instances each: 2^12 spawned prefabs > budget.
        const LEVELS: usize = 13;
        for level in 0..LEVELS {
            let children = if level + 1 < LEVELS {
                format!(
                    r#", (id: "a", components: {{"Name": "A"}}, instance: (scene: "assets/prefabs/bomb{next}.ron", overrides: {{}})), (id: "b", components: {{"Name": "B"}}, instance: (scene: "assets/prefabs/bomb{next}.ron", overrides: {{}}))"#,
                    next = level + 1
                )
            } else {
                String::new()
            };
            fs::write(
                dir.join(format!("assets/prefabs/bomb{level}.ron")),
                format!(
                    r#"Scene(format: 1, name: "bomb{level}", entities: [(id: "root", components: {{"Name": "Root"}}){children}], lights: [], ambient: (0.1, 0.1, 0.1))"#
                ),
            )
            .expect("write prefab");
        }
        fs::write(
            path.as_path(),
            r#"Scene(format: 1, name: "level", entities: [(id: "bomb", components: {"Name": "Bomb"}, instance: (scene: "assets/prefabs/bomb0.ron", overrides: {}))], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write scene");
        let error = world.load_scene_file(&path).expect_err("budget exceeded");
        assert!(error.to_string().contains("4096"), "{error}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn malformed_overrides_are_rejected() {
        let (mut world, dir) = sandboxed_session("overrides");
        let _ = write_prefab(&dir);
        let error = load_error_of(
            &mut world,
            r#"Scene(format: 1, name: "level", entities: [(id: "npc", components: {"Name": "Npc"}, instance: (scene: "assets/prefabs/guard.ron", overrides: {"ghost.Transform": (translation: (0.0, 0.0, 0.0), rotation: (0.0, 0.0, 0.0, 1.0), scale: (1.0, 1.0, 1.0))}))], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        );
        assert!(error.contains("ghost"), "unknown override node: {error}");
        let error = load_error_of(
            &mut world,
            r#"Scene(format: 1, name: "level", entities: [
                (id: "npc/guard", components: {"Name": "Taken"}),
                (id: "npc", components: {"Name": "Npc"}, instance: (scene: "assets/prefabs/guard.ron", overrides: {})),
            ], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        );
        assert!(
            error.contains("reserved"),
            "the '/' namespace is reserved for members: {error}"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn entity_json_matches_the_protocol_shape() {
        let mut world = EditorSession::new();
        world.spawn(Some("Hero".into()));
        let scene = scene_of(&world);
        let row: editor_protocol::EntitySnapshot =
            serde_json::from_value(scene["entities"][0].clone()).expect("protocol shape");
        assert_eq!(row.label(), "Hero");
        assert!(!row.instance_member, "a spawned entity is not a member");
    }

    #[test]
    fn invalid_prefabs_are_rejected() {
        let (mut world, dir) = sandboxed_session("prefab-errors");
        fs::create_dir_all(dir.join("assets/prefabs")).expect("prefab dir");
        fs::write(
            dir.join("assets/prefabs/tworoots.ron"),
            r#"Scene(format: 1, name: "two", entities: [
                (id: "a", components: {"Name": "A"}),
                (id: "b", components: {"Name": "B"}),
            ], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write prefab");
        fs::write(
            dir.join("assets/prefabs/both.ron"),
            r#"Scene(format: 1, name: "both", entities: [
                (id: "root", components: {"Name": "Root", "Model": {"path": "assets/models/x.gltf"}},
                 instance: (scene: "assets/prefabs/tworoots.ron", overrides: {})),
            ], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write prefab");
        fs::write(
            dir.join("assets/prefabs/lamp.ron"),
            r#"Scene(format: 1, name: "lamp", entities: [(id: "lamp", components: {"Name": "Lamp", "Camera": {"position": [0.0, 2.5, 9.0], "target": [0.0, 0.0, 0.0], "up": [0.0, 1.0, 0.0], "fov": 60.0, "near": 0.1, "far": 100.0}})], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write prefab");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        let instance = |prefab: &str, overrides: &str| {
            format!(
                r#"Scene(format: 1, name: "level", entities: [(id: "npc", components: {{"Name": "Npc"}}, instance: (scene: "assets/prefabs/{prefab}.ron", overrides: {{{overrides}}}))], lights: [], ambient: (0.1, 0.1, 0.1))"#
            )
        };
        fs::write(
            path.as_path(),
            instance(
                "tworoots",
                r#""Transform": (translation: (0.0, 0.0, 0.0), rotation: (0.0, 0.0, 0.0, 1.0), scale: (1.0, 1.0, 1.0))"#,
            ),
        )
        .expect("write scene");
        let error = world.load_scene_file(&path).expect_err("ambiguous root");
        assert!(error.to_string().contains("exactly one root"), "{error}");
        fs::write(path.as_path(), instance("lamp", "")).expect("write scene");
        let error = world.load_scene_file(&path).expect_err("prefab camera");
        assert!(error.to_string().contains("Camera"), "{error}");
        fs::write(path.as_path(), instance("both", "")).expect("write scene");
        let error = world.load_scene_file(&path).expect_err("instance + Model");
        assert!(error.to_string().contains("both an instance"), "{error}");
        let _ = fs::remove_dir_all(&dir);
    }

    /// The prefab's environment never competes with the root scene's camera:
    /// the prefab materializes its root camera into a service entity, the
    /// expansion drops it (with the prefab roots), and the scene's active
    /// camera stays the only one. A `Camera` component on a prefab member is
    /// rejected instead (see `invalid_prefabs_are_rejected`).
    #[test]
    fn prefab_environment_does_not_displace_the_scene_camera() {
        let (mut world, dir) = sandboxed_session("prefab-camera");
        fs::create_dir_all(dir.join("assets/prefabs")).expect("prefab dir");
        fs::write(
            dir.join("assets/prefabs/view.ron"),
            r#"Scene(format: 1, name: "view", entities: [(id: "body", components: {"Name": "Body"})],
                lights: [],
                camera: (position: (0.0, 5.0, 5.0), target: (0.0, 0.0, 0.0), up: (0.0, 1.0, 0.0), fov: 60.0, near: 0.1, far: 100.0, active: true),
                ambient: (0.9, 0.9, 0.9))"#,
        )
        .expect("write prefab");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(
            path.as_path(),
            r#"Scene(format: 1, name: "level", entities: [(id: "npc", components: {"Name": "Npc"}, instance: (scene: "assets/prefabs/view.ron", overrides: {}))],
                lights: [],
                camera: (position: (0.0, 2.5, 9.0), target: (0.0, 0.0, 0.0), up: (0.0, 1.0, 0.0), fov: 60.0, near: 0.1, far: 100.0, active: true),
                ambient: (0.1, 0.1, 0.15))"#,
        )
        .expect("write scene");
        world.load_scene_file(&path).expect("loads");
        let environment = world.environment().expect("environment");
        let camera = environment.camera.clone();
        assert_eq!(
            camera.position,
            Vec3::new(0.0, 2.5, 9.0),
            "the root scene camera is the active one"
        );
        assert_eq!(
            environment.ambient,
            [0.1, 0.1, 0.15],
            "the prefab ambient is not inherited"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn override_keys_split_at_the_last_dot() {
        let (mut world, dir) = sandboxed_session("override-dot");
        fs::create_dir_all(dir.join("assets/prefabs")).expect("prefab dir");
        fs::write(
            dir.join("assets/prefabs/rig.ron"),
            r#"Scene(format: 1, name: "rig", entities: [(id: "arm.left", components: {"Name": "Arm", "Transform": (translation: (0.0, 0.0, 0.0), rotation: (0.0, 0.0, 0.0, 1.0), scale: (1.0, 1.0, 1.0))})], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write prefab");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(
            path.as_path(),
            r#"Scene(format: 1, name: "level", entities: [(id: "rig", components: {"Name": "Rig"}, instance: (scene: "assets/prefabs/rig.ron", overrides: {"arm.left.Transform": (translation: (5.0, 0.0, 0.0), rotation: (0.0, 0.0, 0.0, 1.0), scale: (1.0, 1.0, 1.0))}))], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write scene");
        world
            .load_scene_file(&path)
            .expect("the last dot separates node from component");
        let arm = world.id_entities["rig/arm.left"];
        let pose: TransformDesc = component_of(&world, arm).expect("arm pose");
        assert_eq!(pose.translation, Vec3::new(5.0, 0.0, 0.0));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn instance_member_mutations_are_rejected() {
        let (mut world, dir) = sandboxed_session("member-mutation");
        let scene = write_prefab(&dir);
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(path.as_path(), scene).expect("write scene");
        world.load_scene_file(&path).expect("loads");
        let member = *world.instance_members.iter().next().expect("member");
        let (ev_tx, ev_rx) = unbounded();
        world.handle_command(
            &set_component(
                member.id(),
                Some(member.generation()),
                "Transform",
                r#"{"translation":[1.0,0.0,0.0],"rotation":[0.0,0.0,0.0,1.0],"scale":[1.0,1.0,1.0]}"#,
            ),
            &ev_tx,
        );
        world.handle_command(
            &custom(
                "destroy_entity",
                &format!(
                    r#"{{"id":{},"generation":{}}}"#,
                    member.id(),
                    member.generation()
                ),
            ),
            &ev_tx,
        );
        // The typed variant must apply the same guard as the custom one.
        world.handle_command(
            &UiCommand::DestroyEntity {
                entity_id: member.id(),
            },
            &ev_tx,
        );
        let errors = error_events(&ev_rx);
        assert_eq!(errors.len(), 3, "every command is refused: {errors:?}");
        assert!(
            world.store().expect("store").is_alive(member),
            "the member is untouched"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    /// A symlink inside the workspace that points outside is rejected before
    /// the file is read (the sandbox re-checks the canonical path).
    #[cfg(unix)]
    #[test]
    fn symlinks_outside_the_sandbox_are_rejected() {
        use std::os::unix::fs::symlink;
        let (mut world, dir) = sandboxed_session("symlink");
        let outside =
            std::env::temp_dir().join(format!("ornis-outside-{}.ron", std::process::id()));
        fs::write(
            &outside,
            r#"Scene(format: 1, name: "outside", entities: [], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write outside");
        fs::create_dir_all(dir.join("assets/prefabs")).expect("prefab dir");
        symlink(&outside, dir.join("assets/prefabs/escape.ron")).expect("symlink");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(
            path.as_path(),
            r#"Scene(format: 1, name: "level", entities: [(id: "npc", components: {"Name": "Npc"}, instance: (scene: "assets/prefabs/escape.ron", overrides: {}))], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write scene");
        let error = world.load_scene_file(&path).expect_err("symlink escape");
        assert!(
            error.to_string().contains("outside sandbox") || error.to_string().contains("escapes"),
            "{error}"
        );
        // The same symlink through a Model reference.
        fs::write(
            path.as_path(),
            r#"Scene(format: 1, name: "level", entities: [(id: "hero", components: {"Name": "Hero", "Model": {"path": "assets/prefabs/escape.ron"}})], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write scene");
        let error = world
            .load_scene_file(&path)
            .expect_err("model symlink escape");
        assert!(
            error.to_string().contains("outside sandbox") || error.to_string().contains("escapes"),
            "{error}"
        );
        let _ = fs::remove_file(&outside);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn play_stop_keeps_instance_members_and_references() {
        let (mut world, dir) = sandboxed_session("instance-play");
        let _ = write_prefab(&dir);
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(
            path.as_path(),
            r#"Scene(format: 1, name: "level", entities: [(id: "npc", components: {"Name": "Npc"}, instance: (scene: "assets/prefabs/guard.ron", overrides: {}))], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write scene");
        world.load_scene_file(&path).expect("loads");
        let members = world.instance_members.len();
        assert_eq!(members, 2);
        world.play();
        world.tick(1.0 / 60.0);
        world.stop();
        assert_eq!(
            world.instance_members.len(),
            members,
            "members survive Play"
        );
        assert!(
            world
                .instance_descs
                .values()
                .any(|desc| desc.scene == "assets/prefabs/guard.ron"),
            "the reference survives Play"
        );
        world.save_scene_file(&path).expect("save after play");
        let on_disk =
            Scene::from_ron(&fs::read_to_string(path.as_path()).unwrap()).expect("valid RON");
        assert_eq!(
            on_disk.scene_entity_count(),
            1,
            "still one instance entity on disk"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn failed_expansion_keeps_models_of_the_live_scene() {
        let (mut world, dir) = sandboxed_session("shared-model");
        let starter = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/starter/ual1_standard.glb");
        fs::copy(&starter, dir.join("assets/hero.glb")).expect("copy model");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        fs::write(
            path.as_path(),
            r#"Scene(format: 1, name: "ok", entities: [(id: "hero", components: {"Name": "Hero", "Model": {"path": "assets/hero.glb"}})], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write scene");
        world.load_scene_file(&path).expect("first load");
        let handle = world
            .store()
            .and_then(|store| store.read_lane::<crate::ModelInstance>())
            .and_then(|lane| lane.data.first().map(|instance| instance.model))
            .expect("model instance");
        // The second load reuses the same model and then fails: the model
        // belongs to the live scene and must not be unloaded.
        fs::write(
            path.as_path(),
            r#"Scene(format: 1, name: "bad", entities: [
                (id: "hero", components: {"Name": "Hero", "Model": {"path": "assets/hero.glb"}}),
                (id: "missing", components: {"Name": "M", "Model": {"path": "assets/missing.glb"}}),
            ], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write scene");
        assert!(world.load_scene_file(&path).is_err());
        assert!(
            world.world.assets().get(&handle).is_some(),
            "a failed load keeps the models of the live scene"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn failed_expansion_unloads_the_models_it_loaded() {
        let (mut world, dir) = sandboxed_session("orphan-assets");
        let starter = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/starter/ual1_standard.glb");
        fs::copy(&starter, dir.join("assets/hero.glb")).expect("copy model");
        let path = world.scene_path("editor/scene.ron").expect("sandboxed");
        // The first model loads, the second one is missing: the load fails
        // after the first model reached the asset server.
        fs::write(
            path.as_path(),
            r#"Scene(format: 1, name: "models", entities: [
                (id: "a", components: {"Name": "A", "Model": {"path": "assets/hero.glb"}}),
                (id: "b", components: {"Name": "B", "Model": {"path": "assets/missing.glb"}}),
            ], lights: [], ambient: (0.1, 0.1, 0.1))"#,
        )
        .expect("write scene");
        assert!(world.load_scene_file(&path).is_err());
        assert!(
            world.world.assets().is_empty(),
            "a failed load leaves no loaded model behind"
        );
        let _ = fs::remove_dir_all(&dir);
    }
}
