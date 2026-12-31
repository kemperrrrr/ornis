//! Client-side parser of the `/api/scene` JSON contract.
//!
//! The contract is served by `editor_backend::remote` and consumed by every
//! viewport client: the browser/WASM viewport (`crates/wasm`) and the native
//! viewport inside `ornis-shell`. It lives in `ornis-app` because this crate
//! is also the one that *writes* the server-side snapshot
//! ([`EditorSession::scene_json`](crate::session::EditorSession::scene_json)),
//! so one crate owns both halves and the two viewport clients cannot drift.
//! Kept free of web-sys/wgpu/winit types so it compiles — and is
//! unit-tested — on every target, including hosts without a display.
//!
//! Since the D2 rewrite (audit 2026-08-22 §6.2) the contract is generic:
//! every entity carries a `components` map keyed by the registry name,
//! the root also carries a transport `sequence`, and payloads are
//! serde-canonical forms of the component types from
//! `ornis_render::scene` (externally-tagged enums) — both sides use the
//! same types, no per-variant mirror code. The server may answer with a
//! reduced variant whose entities lack `components` (no live world yet) —
//! parsing such a payload fails here and the caller reports the error:
//! there is no static `scene.ron` fallback (unified runtime: `/api/scene`
//! is the sole source of truth).

use ornis_assets::scene::{
    AmbientDesc, CameraDesc, EntityDesc, FogDesc, FogVolumeDesc, LightDesc, MaterialDesc, MeshDesc,
    Scene, SkyDesc, TransformDesc,
};
use ornis_editor::{EditorMarks, GizmoHandle};
use serde::Deserialize;

/// Client-side scene snapshot: the renderable scene plus the transport
/// metadata of the `/api/scene` reply.
#[derive(Debug, Clone)]
pub struct SceneSnapshot {
    /// Authoritative server-side scene version.
    pub version: u64,
    /// Transport sequence assigned by the editor backend.
    pub sequence: u64,
    /// Renderable scene description reconstructed from the snapshot.
    pub scene: Scene,
    /// Server identity and editor marks, in the same order as the authored
    /// entities ([`Scene::scene_entities`]). Loader-owned environment
    /// entities are spawned but not addressable, so they have no entry here;
    /// the replica applies the marks to its local handles and uses the ids to
    /// address the server.
    pub meta: Vec<SnapshotEntityMeta>,
}

/// Per-entity data the render path does not consume but the replica needs:
/// the authoritative handle and the editor marks.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
pub struct SnapshotEntityMeta {
    /// Authoritative entity id; `None` when the snapshot omitted it.
    #[serde(default)]
    pub id: Option<u32>,
    /// Authoritative entity generation; `None` when the snapshot omitted it.
    #[serde(default)]
    pub generation: Option<u32>,
    /// Live id of the `ChildOf` parent, when the snapshot carried one.
    #[serde(default)]
    pub parent: Option<u32>,
    /// Editor marks (`selected`/`hovered`/`editor_only`) from the server.
    #[serde(default)]
    pub editor: EditorMarks,
    /// Gizmo handle identity for E3 chrome (absent on scene entities).
    #[serde(default)]
    pub gizmo: Option<GizmoHandle>,
}

impl SnapshotEntityMeta {
    /// Authoritative `(id, generation)` handle, only when the snapshot
    /// carried both halves. A partial or missing identity is not an
    /// address: the replica must not send commands for such an entity.
    #[must_use]
    pub fn server_handle(&self) -> Option<(u32, u32)> {
        self.id.zip(self.generation)
    }
}

/// Root object of the `/api/scene` response. Unknown fields
/// (`entity_count`, entity `id`/`generation`, …) are ignored by serde.
#[derive(Debug, Clone, Deserialize)]
struct ApiScene {
    /// Server-side scene version; the client re-uploads GPU data only when
    /// this changes between polls.
    pub version: u64,
    /// Transport sequence assigned by the editor backend. It is independent
    /// of the scene version and lets consumers reject out-of-order replies.
    #[serde(default)]
    pub sequence: u64,
    #[serde(default)]
    pub entities: Vec<ApiEntity>,
    /// Legacy root mirrors. The components on the entities are the source of
    /// truth (ADR 0002); the fields are kept for older servers and read as
    /// the fallback when no entity carries them yet.
    ///
    /// `camera` stays required on purpose: a truncated payload (`{}`,
    /// `{"version":1}`) must fail here instead of parsing as an empty scene,
    /// because the caller uses the error as its fallback signal. The
    /// placeholder `camera: null` of the backend is rejected for the same
    /// reason.
    #[serde(default)]
    pub lights: Vec<LightDesc>,
    pub camera: CameraDesc,
    #[serde(default)]
    pub ambient: [f32; 3],
}

/// Entity entry: server identity, editor marks and the components map.
///
/// `id`/`generation` are kept so the replica can address the authoritative
/// entity when it sends commands back (`select`); `editor.selected` is the
/// server-side selection the replica mirrors. Both are optional on the
/// wire: a missing id stays `None` instead of defaulting to `0`, which is
/// a valid server entity and must never be invented.
#[derive(Debug, Clone, Deserialize)]
struct ApiEntity {
    #[serde(default)]
    pub id: Option<u32>,
    #[serde(default)]
    pub generation: Option<u32>,
    /// Live id of the `ChildOf` parent; the replica rebuilds the hierarchy
    /// from it so children render at their world pose.
    #[serde(default)]
    pub parent: Option<u32>,
    #[serde(default)]
    pub editor: EditorMarks,
    /// Loader-owned environment entity, published by the server from the
    /// same [`EntityDesc::environment`] marker the file loader uses.
    /// Absent (false) for content entities and for older servers.
    #[serde(default)]
    pub environment: bool,
    pub components: RenderComponents,
}

/// The components the renderer needs. The render triple is optional: an
/// entity carrying only environment components (`Light`/`Camera`/`Ambient`)
/// or editor chrome is legal in a live snapshot. Other registry entries
/// (`Name`, future types) are ignored by serde.
#[derive(Debug, Clone, Deserialize)]
struct RenderComponents {
    #[serde(rename = "Transform", default)]
    pub transform: Option<TransformDesc>,
    #[serde(rename = "Mesh", default)]
    pub mesh: Option<MeshDesc>,
    #[serde(rename = "Material", default)]
    pub material: Option<MaterialDesc>,
    #[serde(rename = "MeshAttributes", default)]
    pub mesh_attributes: Option<ornis_assets::scene::MeshAttributes>,
    #[serde(rename = "MaterialImages", default)]
    pub material_images: Option<ornis_assets::material_images::MaterialImages>,
    /// Environment components: they are the source of truth for lights,
    /// cameras and ambient (ADR 0002) and travel in the entity map.
    #[serde(rename = "Light", default)]
    pub light: Option<LightDesc>,
    #[serde(rename = "Camera", default)]
    pub camera: Option<CameraDesc>,
    #[serde(rename = "Ambient", default)]
    pub ambient: Option<AmbientDesc>,
    /// Sky / environment map. Absent means off.
    #[serde(rename = "Sky", default)]
    pub sky: Option<SkyDesc>,
    /// Legacy atmospheric fog. Absent means off.
    #[serde(rename = "Fog", default)]
    pub fog: Option<FogDesc>,
    /// HDRP-style atmospheric fog volume. Absent means none on this entity.
    #[serde(rename = "FogVolume", default)]
    pub fog_volume: Option<FogVolumeDesc>,
    /// Gizmo handle identity, present only on editor chrome.
    #[serde(rename = "GizmoHandle", default)]
    pub gizmo: Option<GizmoHandle>,
}

impl RenderComponents {
    /// The entity's registry components as JSON, keyed by canonical name.
    ///
    /// Every component travels in the map (the server publishes the registry
    /// as JSON): the replica reads the same representation as the editor and
    /// a scene file, instead of the normalized fields or a root mirror. A
    /// default value must stay in the map too — an absent `Mesh` means "not
    /// renderable", not "the default sphere".
    fn component_map(&self) -> std::collections::BTreeMap<String, serde_json::Value> {
        let mut map = std::collections::BTreeMap::new();
        let mut put = |name: &str, value: Option<serde_json::Value>| {
            if let Some(value) = value {
                map.insert(name.to_owned(), value);
            }
        };
        put(
            "Transform",
            self.transform
                .as_ref()
                .and_then(|value| serde_json::to_value(value).ok()),
        );
        put(
            "Mesh",
            self.mesh
                .as_ref()
                .and_then(|value| serde_json::to_value(value).ok()),
        );
        put(
            "Material",
            self.material
                .as_ref()
                .and_then(|value| serde_json::to_value(value).ok()),
        );
        put(
            "MeshAttributes",
            self.mesh_attributes
                .as_ref()
                .and_then(|value| serde_json::to_value(value).ok()),
        );
        put(
            "MaterialImages",
            self.material_images
                .as_ref()
                .and_then(|value| serde_json::to_value(value).ok()),
        );
        put(
            "Light",
            self.light
                .as_ref()
                .and_then(|value| serde_json::to_value(value).ok()),
        );
        put(
            "Camera",
            self.camera
                .as_ref()
                .and_then(|value| serde_json::to_value(value).ok()),
        );
        put(
            "Ambient",
            self.ambient
                .as_ref()
                .and_then(|value| serde_json::to_value(value).ok()),
        );
        put(
            "Sky",
            self.sky
                .as_ref()
                .and_then(|value| serde_json::to_value(value).ok()),
        );
        put(
            "Fog",
            self.fog
                .as_ref()
                .and_then(|value| serde_json::to_value(value).ok()),
        );
        put(
            "FogVolume",
            self.fog_volume
                .as_ref()
                .and_then(|value| serde_json::to_value(value).ok()),
        );
        map
    }
}

/// One wire entity as the replica's scene entry plus its transport meta.
///
/// The meta keeps the numeric wire handles; the scene links use the mapped
/// string ids. A parent outside this snapshot is dropped (degrade to a root
/// instead of freezing the replica). The wire addresses entities by live id;
/// scene-level links use the stable string form so the replica loader can
/// match them after spawning (same convention for id and parent). Ids are
/// unique within one snapshot; the generation is not encoded, so these
/// strings are not stable across snapshots.
fn entity_entry(
    entity: ApiEntity,
    scene_ids: &std::collections::HashMap<u32, String>,
) -> (EntityDesc, SnapshotEntityMeta) {
    let ApiEntity {
        id,
        generation,
        parent,
        editor,
        environment,
        components,
    } = entity;
    let wire_parent = parent.filter(|parent| scene_ids.contains_key(parent));
    let parent = wire_parent.and_then(|parent| scene_ids.get(&parent).cloned());
    let entity_id = id.and_then(|id| scene_ids.get(&id).cloned());
    let component_map = components.component_map();
    let desc = EntityDesc {
        name: String::new(),
        transform: components.transform.unwrap_or_default(),
        mesh: components.mesh.unwrap_or_default(),
        material: components.material.unwrap_or_default(),
        mesh_attributes: components.mesh_attributes,
        material_images: components.material_images,
        components: component_map,
        id: entity_id,
        parent,
        environment,
        ..EntityDesc::default()
    };
    let meta = SnapshotEntityMeta {
        id,
        generation,
        parent: wire_parent,
        editor,
        gizmo: components.gizmo,
    };
    (desc, meta)
}

impl ApiScene {
    fn into_snapshot(self) -> SceneSnapshot {
        // A parent that is not part of this snapshot (filtered or omitted)
        // would make the replica reject the whole scene and freeze on the
        // last frame. Degrade to a root instead; ids are unique per snapshot.
        let scene_ids: std::collections::HashMap<u32, String> = self
            .entities
            .iter()
            .filter_map(|entity| entity.id.map(|id| (id, format!("e{id}"))))
            .collect();
        let mut entities = Vec::with_capacity(self.entities.len());
        let mut meta = Vec::with_capacity(self.entities.len());
        for entity in self.entities {
            let (desc, entry) = entity_entry(entity, &scene_ids);
            // The service entities are spawned (their components drive the
            // environment) but carry no addressable mark: `meta` stays
            // positional with the authored view of the replica world.
            if !desc.is_environment_entity() {
                meta.push(entry);
            }
            entities.push(desc);
        }
        let scene = Scene {
            name: "live".to_string(),
            entities,
            // Older servers send only the root mirror; `Scene::environment`
            // reads it as the fallback, while a component-carrying snapshot
            // is read from the entity map (ADR 0002).
            lights: self.lights,
            camera: self.camera,
            ambient: self.ambient,
            format: ornis_assets::SCENE_FORMAT_CURRENT,
            ..Scene::default()
        };
        SceneSnapshot {
            version: self.version,
            sequence: self.sequence,
            scene,
            meta,
        }
    }
}

/// Parse a `/api/scene` JSON body. Returns `Err` for malformed JSON and —
/// intentionally — for the reduced server variant without per-entity
/// `components`, so the caller reports the error instead of rendering.
pub fn parse_scene_json(json: &str) -> Result<SceneSnapshot, serde_json::Error> {
    let mut snapshot = serde_json::from_str::<ApiScene>(json)?.into_snapshot();
    snapshot.scene.share_material_images();
    Ok(snapshot)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ornis_core::units::{Clamped01, PositiveF32};

    /// The canonical `/api/scene` payload: one lit sphere with a camera, one
    /// light and an ambient term.
    ///
    /// Lives as data (`tests/fixtures/api_scene.json`) rather than a Rust
    /// literal so the WASM viewport's headless end-to-end gate can assert
    /// against the *same bytes* — one copy, no drift between the two crates.
    pub(crate) const FULL_CONTRACT: &str = include_str!("../tests/fixtures/api_scene.json");

    /// Authored entities of a parsed snapshot: the materialized environment
    /// entities are loader-owned and counted separately.
    fn authored(scene: &Scene) -> usize {
        scene.scene_entity_count()
    }

    #[test]
    fn parses_full_contract() {
        let live = parse_scene_json(FULL_CONTRACT).expect("full contract must parse");
        assert_eq!(live.version, 5);
        assert_eq!(live.sequence, 12);
        assert_eq!(authored(&live.scene), 1);
        assert_eq!(
            live.meta,
            vec![SnapshotEntityMeta {
                id: Some(4),
                generation: Some(2),
                parent: None,
                editor: EditorMarks {
                    editor_only: false,
                    selected: true,
                    hovered: true,
                },
                gizmo: None,
            }]
        );
        assert_eq!(live.scene.lights.len(), 1);
        assert_eq!(live.scene.ambient, [0.10, 0.10, 0.15]);
        assert_eq!(live.scene.camera.position.to_array(), [0.0, 2.5, 9.0]);
        assert!((live.scene.camera.fov.0 - 60.0).abs() < f32::EPSILON);
        let e = &live.scene.entities[0];
        assert_eq!(e.transform.translation.to_array(), [-5.6, 0.0, 0.0]);
        assert!(matches!(
            e.mesh,
            MeshDesc::Sphere {
                radius,
                segments: 32,
                rings: 24
            } if (radius.get() - 1.0).abs() < f32::EPSILON
        ));
        assert!(matches!(
            e.material,
            MaterialDesc::Dielectric { roughness, .. } if (roughness.get() - 0.5).abs() < f32::EPSILON
        ));
    }

    /// Editor chrome carries its `GizmoHandle` marker through the same
    /// components map: the replica needs the mode/space/axis to show only
    /// the active handle set and to pick it before scene content.
    #[test]
    fn entity_parent_links_survive_the_snapshot() {
        let json = r#"{
            "version": 1, "sequence": 1,
            "entities": [
                {"id": 1, "generation": 0, "parent": null, "components": {
                    "Transform": {"translation": [0.0, 0.0, 0.0], "rotation": [0.0, 0.0, 0.0, 1.0], "scale": [1.0, 1.0, 1.0]},
                    "Mesh": {"Sphere": {"radius": 1.0, "segments": 8, "rings": 4}},
                    "Material": {"Dielectric": {"base_color": [1.0, 1.0, 1.0], "roughness": 0.5}}
                }},
                {"id": 2, "generation": 0, "parent": 1, "components": {
                    "Transform": {"translation": [1.0, 0.0, 0.0], "rotation": [0.0, 0.0, 0.0, 1.0], "scale": [1.0, 1.0, 1.0]},
                    "Mesh": {"Sphere": {"radius": 1.0, "segments": 8, "rings": 4}},
                    "Material": {"Dielectric": {"base_color": [1.0, 1.0, 1.0], "roughness": 0.5}}
                }}
            ],
            "lights": [],
            "camera": {"position": [0.0, 2.5, 9.0], "target": [0.0, 0.0, 0.0], "up": [0.0, 1.0, 0.0], "fov": 60.0, "near": 0.1, "far": 100.0},
            "ambient": [0.1, 0.1, 0.1]
        }"#;
        let live = parse_scene_json(json).expect("snapshot with parent parses");
        assert_eq!(live.meta[1].parent, Some(1));
        assert_eq!(live.scene.entities[1].id.as_deref(), Some("e2"));
        assert_eq!(live.scene.entities[1].parent.as_deref(), Some("e1"));
        assert_eq!(live.scene.entities[0].parent, None);
    }

    #[test]
    fn dangling_wire_parent_degrades_to_a_root() {
        // A parent missing from the snapshot would otherwise make the whole
        // scene invalid and freeze the viewport on an old frame.
        let json = r#"{
            "version": 1, "sequence": 1,
            "entities": [
                {"id": 2, "generation": 0, "parent": 99, "components": {
                    "Transform": {"translation": [1.0, 0.0, 0.0], "rotation": [0.0, 0.0, 0.0, 1.0], "scale": [1.0, 1.0, 1.0]},
                    "Mesh": {"Sphere": {"radius": 1.0, "segments": 8, "rings": 4}},
                    "Material": {"Dielectric": {"base_color": [1.0, 1.0, 1.0], "roughness": 0.5}}
                }}
            ],
            "lights": [],
            "camera": {"position": [0.0, 2.5, 9.0], "target": [0.0, 0.0, 0.0], "up": [0.0, 1.0, 0.0], "fov": 60.0, "near": 0.1, "far": 100.0},
            "ambient": [0.1, 0.1, 0.1]
        }"#;
        let live = parse_scene_json(json).expect("snapshot parses");
        assert_eq!(live.meta[0].parent, None, "unknown parent is dropped");
        assert_eq!(live.scene.entities[0].parent, None);
        assert_eq!(live.scene.entities[0].id.as_deref(), Some("e2"));
    }

    #[test]
    fn parses_gizmo_handle_meta() {
        use ornis_editor::{GizmoAxis, GizmoMode, GizmoSpace};

        let json = r#"{
            "version": 1,
            "entities": [{
                "id": 9, "generation": 0,
                "editor": {"editor_only": true, "selected": false, "hovered": false},
                "components": {
                    "Transform": {"translation":[0.55,0,0],"rotation":[0,0,0,1],"scale":[0.7,0.045,0.045]},
                    "Mesh": {"Box": {"size": [1.0, 1.0, 1.0]}},
                    "Material": {"Dielectric": {"base_color":[0.85,0.2,0.2],"roughness":0.5}},
                    "GizmoHandle": {"mode": "move", "space": "world", "axis": "x"}
                }
            }],
            "lights": [],
            "camera": {"position":[0,0,5],"target":[0,0,0],"up":[0,1,0],"fov":60.0,"near":0.1,"far":100.0}
        }"#;
        let live = parse_scene_json(json).expect("gizmo payload must parse");
        assert_eq!(
            live.meta[0].gizmo,
            Some(GizmoHandle {
                mode: GizmoMode::Move,
                space: GizmoSpace::World,
                axis: GizmoAxis::X,
            })
        );
        assert!(live.meta[0].editor.editor_only);
        assert_eq!(live.meta[0].server_handle(), Some((9, 0)));
    }

    /// A missing `id`/`generation` must stay absent rather than turning
    /// into the valid server handle `(0, 0)`; an explicit `0/0` and a
    /// half-present identity are kept apart.
    #[test]
    fn missing_entity_id_is_not_server_entity_zero() {
        let components = r#""components": {
            "Transform": {"translation":[0,0,0],"rotation":[0,0,0,1],"scale":[1,1,1]},
            "Mesh": {"Sphere": {"radius":1.0,"segments":8,"rings":6}},
            "Material": {"Dielectric": {"base_color":[1,1,1],"roughness":0.5}}
        }"#;
        let json = format!(
            r#"{{"version": 1, "entities": [
                {{ {components} }},
                {{"id": 0, "generation": 0, {components} }},
                {{"id": 7, {components} }},
                {{"generation": 3, {components} }}
            ], "lights": [],
            "camera": {{"position":[0,0,5],"target":[0,0,0],"up":[0,1,0],"fov":60.0,"near":0.1,"far":100.0}} }}"#
        );
        let live = parse_scene_json(&json).expect("payload must parse");
        let handles: Vec<_> = live
            .meta
            .iter()
            .map(SnapshotEntityMeta::server_handle)
            .collect();
        assert_eq!(handles, vec![None, Some((0, 0)), None, None]);
        assert_eq!(live.meta[0].id, None);
        assert_eq!(live.meta[0].generation, None);
    }

    #[test]
    fn rejects_reduced_variant_without_entity_fields() {
        // Server without a live world: entities lack `components`.
        // Parse must fail so the caller reports the error (no fallback).
        let reduced = r#"{
            "version": 3, "entity_count": 1,
            "entities": [{"id": 0, "generation": 0}],
            "lights": [{"Directional": {"direction":[1,1,1],"intensity":0.6,"color":[1,1,1]}}],
            "camera": {"position":[0,2.5,9],"target":[0,0,0],"up":[0,1,0],"fov":60.0,"near":0.1,"far":100.0},
            "ambient": [0.10,0.10,0.15]
        }"#;
        assert!(parse_scene_json(reduced).is_err());
    }

    #[test]
    fn parses_coat_and_metal_materials_and_multiple_meshes() {
        let json = r#"{
            "version": 7,
            "entities": [
                {
                    "components": {
                        "Transform": {"translation":[0,0,0],"rotation":[0,0,0,1],"scale":[1,1,1]},
                        "Mesh": {"Sphere": {"radius":2.0,"segments":48,"rings":32}},
                        "Material": {"Coat": {"base_color":[0.1,0.2,0.9],"coat_weight":0.8,"coat_roughness":0.1}}
                    }
                },
                {
                    "components": {
                        "Transform": {"translation":[3,0,0],"rotation":[0,0,0,1],"scale":[1,1,1]},
                        "Mesh": {"Sphere": {"radius":0.5,"segments":16,"rings":12}},
                        "Material": {"Metal": {"base_color":[0.9,0.8,0.3],"roughness":0.2}}
                    }
                }
            ],
            "lights": [],
            "camera": {"position":[0,2,8],"target":[0,0,0],"up":[0,1,0],"fov":55.0,"near":0.1,"far":100.0},
            "ambient": [0.1,0.1,0.1]
        }"#;
        let live = parse_scene_json(json).expect("coat/metal payload must parse");
        assert_eq!(live.version, 7);
        assert_eq!(authored(&live.scene), 2);
        // Missing identity/marks default instead of failing the parse.
        assert_eq!(
            live.meta,
            vec![SnapshotEntityMeta::default(), SnapshotEntityMeta::default()]
        );
        assert!(
            live.meta.iter().all(|meta| meta.server_handle().is_none()),
            "a missing id must not become server entity 0"
        );
        assert!(matches!(
            live.scene.entities[0].material,
            MaterialDesc::Coat {
                coat_weight,
                coat_roughness,
                ..
            } if (coat_weight.get() - 0.8).abs() < f32::EPSILON
                && (coat_roughness.get() - 0.1).abs() < f32::EPSILON
        ));
        assert!(matches!(
            live.scene.entities[1].material,
            MaterialDesc::Metal { .. }
        ));
        // Radii differ between entities — the GPU builder must not assume a
        // single shared radius.
        let (r0, r1) = match (&live.scene.entities[0].mesh, &live.scene.entities[1].mesh) {
            (MeshDesc::Sphere { radius: r0, .. }, MeshDesc::Sphere { radius: r1, .. }) => {
                (r0.get(), r1.get())
            }
            (a, b) => panic!("expected spheres, got {a:?} and {b:?}"),
        };
        assert!((r0 - 2.0).abs() < f32::EPSILON);
        assert!((r1 - 0.5).abs() < f32::EPSILON);
    }

    #[test]
    fn parses_custom_mesh_variant() {
        let json = r#"{
            "version": 2,
            "entities": [{
                "components": {
                    "Transform": {"translation":[0,0,0],"rotation":[0,0,0,1],"scale":[1,1,1]},
                    "Mesh": {"Custom": {"positions": [[0,0,0],[1,0,0],[0,1,0]], "indices": [0,1,2]}},
                    "Material": {"Dielectric": {"base_color":[1,1,1],"roughness":0.5}}
                }
            }],
            "lights": [],
            "camera": {"position":[0,0,5],"target":[0,0,0],"up":[0,1,0],"fov":60.0,"near":0.1,"far":100.0}
        }"#;
        let live = parse_scene_json(json).expect("Custom mesh must parse");
        let MeshDesc::Custom { positions, indices } = &live.scene.entities[0].mesh else {
            panic!(
                "expected Custom mesh, got {:?}",
                live.scene.entities[0].mesh
            );
        };
        assert_eq!(positions.len(), 3);
        assert_eq!(*indices, vec![0, 1, 2]);
    }

    #[test]
    fn custom_mesh_with_bad_indices_still_parses() {
        // Shape checks live in mesh-editor validation, not in the scene
        // transport: the scene must parse even when `indices` is not a
        // multiple of 3 (the exact condition `MeshData::validate`
        // rejects with `IndexCountNotMultipleOfThree`).
        let json = r#"{
            "version": 2,
            "entities": [{
                "components": {
                    "Transform": {"translation":[0,0,0],"rotation":[0,0,0,1],"scale":[1,1,1]},
                    "Mesh": {"Custom": {"positions": [[0,0,0],[1,0,0],[0,1,0]], "indices": [0,1]}},
                    "Material": {"Dielectric": {"base_color":[1,1,1],"roughness":0.5}}
                }
            }],
            "lights": [],
            "camera": {"position":[0,0,5],"target":[0,0,0],"up":[0,1,0],"fov":60.0,"near":0.1,"far":100.0}
        }"#;
        let live = parse_scene_json(json).expect("transport must not shape-check");
        let MeshDesc::Custom { positions, indices } = &live.scene.entities[0].mesh else {
            panic!(
                "expected Custom mesh, got {:?}",
                live.scene.entities[0].mesh
            );
        };
        assert_eq!(positions.len(), 3);
        assert!(!indices.len().is_multiple_of(3));
    }

    #[test]
    fn parses_box_plane_cylinder_and_emission_parity() {
        // WASM transport parity for the procedural variants in `MeshDesc`
        // plus `MaterialDesc::emission`: new payloads parse with values
        // intact, while old payloads without `emission` keep loading with
        // emission off (serde default).
        let json = r#"{
            "version": 9,
            "entities": [
                {
                    "components": {
                        "Transform": {"translation":[0,0,0],"rotation":[0,0,0,1],"scale":[1,1,1]},
                        "Mesh": {"Box": {"size": [2.0, 4.0, 6.0]}},
                        "Material": {"Dielectric": {"base_color":[0.8,0.2,0.2],"roughness":0.4,"emission":[2.0,1.0,0.5]}}
                    }
                },
                {
                    "components": {
                        "Transform": {"translation":[3,0,0],"rotation":[0,0,0,1],"scale":[1,1,1]},
                        "Mesh": {"Plane": {"size": [3.0, 5.0]}},
                        "Material": {"Metal": {"base_color":[0.9,0.8,0.3],"roughness":0.2}}
                    }
                },
                {
                    "components": {
                        "Transform": {"translation":[-3,0,0],"rotation":[0,0,0,1],"scale":[1,1,1]},
                        "Mesh": {"Cylinder": {"radius": 1.5, "height": 7.0, "radial_segments": 12}},
                        "Material": {"Coat": {"base_color":[0.1,0.2,0.9],"coat_weight":0.8,"coat_roughness":0.1,"emission":[0.0,0.0,1.0]}}
                    }
                }
            ],
            "lights": [],
            "camera": {"position":[0,2,8],"target":[0,0,0],"up":[0,1,0],"fov":55.0,"near":0.1,"far":100.0},
            "ambient": [0.1,0.1,0.1]
        }"#;
        let live =
            parse_scene_json(json).expect("box/plane/cylinder + emission payload must parse");
        assert_eq!(authored(&live.scene), 3);
        assert!(matches!(
            live.scene.entities[0].mesh,
            MeshDesc::Box { size } if size.map(PositiveF32::get) == [2.0, 4.0, 6.0]
        ));
        assert!(matches!(
            live.scene.entities[0].material,
            MaterialDesc::Dielectric {
                emission: [2.0, 1.0, 0.5],
                ..
            }
        ));
        // Old payloads omit `metallic`: Dielectric/Coat stay 0, Metal is 1.
        assert_eq!(live.scene.entities[0].material.metallic_units().get(), 0.0);
        assert_eq!(live.scene.entities[1].material.metallic_units().get(), 1.0);
        assert_eq!(live.scene.entities[2].material.metallic_units().get(), 0.0);
        assert!(matches!(
            live.scene.entities[1].mesh,
            MeshDesc::Plane { size } if size.map(PositiveF32::get) == [3.0, 5.0]
        ));
        // Old payload without `emission`: defaults to off, still loads.
        assert!(matches!(
            live.scene.entities[1].material,
            MaterialDesc::Metal {
                emission: [0.0, 0.0, 0.0],
                ..
            }
        ));
        assert!(matches!(
            live.scene.entities[2].mesh,
            MeshDesc::Cylinder {
                radius,
                height,
                radial_segments,
            } if radius.get() == 1.5 && height.get() == 7.0 && radial_segments == 12
        ));
        assert!(matches!(
            live.scene.entities[2].material,
            MaterialDesc::Coat {
                emission: [0.0, 0.0, 1.0],
                ..
            }
        ));
    }

    #[test]
    fn box_and_emission_survive_transport_round_trip() {
        // Serialize components exactly as the server would, embed them in
        // an `/api/scene` payload, and parse back: the JSON transport
        // preserves Box geometry and emission bit-exactly.
        let mesh_json = serde_json::to_string(&MeshDesc::Box {
            size: [
                PositiveF32::expect_valid(2.0),
                PositiveF32::expect_valid(4.0),
                PositiveF32::expect_valid(6.0),
            ],
        })
        .expect("mesh serializes");
        let material_json = serde_json::to_string(&MaterialDesc::Dielectric {
            base_color: [0.8, 0.2, 0.2],
            roughness: Clamped01::new(0.4),
            emission: [2.0, 1.0, 0.5],
            metallic: ornis_core::Metallic::new(0.0),
        })
        .expect("material serializes");
        let payload = format!(
            r#"{{"version": 1, "entities": [{{"components": {{
                "Transform": {{"translation":[0,0,0],"rotation":[0,0,0,1],"scale":[1,1,1]}},
                "Mesh": {mesh_json},
                "Material": {material_json}
            }} }}], "lights": [],
            "camera": {{"position":[0,0,5],"target":[0,0,0],"up":[0,1,0],"fov":60.0,"near":0.1,"far":100.0}} }}"#
        );
        let live = parse_scene_json(&payload).expect("round-tripped payload must parse");
        assert!(matches!(
            live.scene.entities[0].mesh,
            MeshDesc::Box { size } if size.map(PositiveF32::get) == [2.0, 4.0, 6.0]
        ));
        let MaterialDesc::Dielectric { emission, .. } = &live.scene.entities[0].material else {
            panic!(
                "expected Dielectric, got {:?}",
                live.scene.entities[0].material
            );
        };
        assert_eq!(*emission, [2.0, 1.0, 0.5]);
        assert_eq!(live.scene.entities[0].material.metallic_units().get(), 0.0);
    }

    #[test]
    fn quad_and_unlit_survive_json_transport() {
        // Wire parity for the K0b variants: the JSON transport preserves
        // sprite-quad geometry and the unlit color bit-exactly.
        let mesh_json = serde_json::to_string(&MeshDesc::Quad {
            size: [
                PositiveF32::expect_valid(2.0),
                PositiveF32::expect_valid(1.0),
            ],
        })
        .expect("mesh serializes");
        let material_json = serde_json::to_string(&MaterialDesc::Unlit {
            color: [0.2, 0.4, 0.8],
        })
        .expect("material serializes");
        let payload = format!(
            r#"{{"version": 1, "entities": [{{"components": {{
                "Transform": {{"translation":[0,0,0],"rotation":[0,0,0,1],"scale":[1,1,1]}},
                "Mesh": {mesh_json},
                "Material": {material_json}
            }} }}], "lights": [],
            "camera": {{"position":[0,0,5],"target":[0,0,0],"up":[0,1,0],"fov":60.0,"near":0.1,"far":100.0}} }}"#
        );
        let live = parse_scene_json(&payload).expect("round-tripped payload must parse");
        assert!(matches!(
            live.scene.entities[0].mesh,
            MeshDesc::Quad { size } if size.map(PositiveF32::get) == [2.0, 1.0]
        ));
        let MaterialDesc::Unlit { color } = &live.scene.entities[0].material else {
            panic!("expected Unlit, got {:?}", live.scene.entities[0].material);
        };
        assert_eq!(*color, [0.2, 0.4, 0.8]);
    }

    #[test]
    fn metallic_factor_survives_json_transport() {
        let material = MaterialDesc::Dielectric {
            base_color: [0.2, 0.4, 0.6],
            roughness: Clamped01::new(0.4),
            emission: [0.0, 0.0, 0.0],
            metallic: ornis_core::Metallic::new(0.3),
        };
        let json = serde_json::to_string(&material).expect("serialize");
        let back: MaterialDesc = serde_json::from_str(&json).expect("parse");
        assert!((back.metallic_units().get() - 0.3).abs() < f32::EPSILON);
        assert_eq!(json, serde_json::to_string(&back).expect("again"));
    }

    #[test]
    fn rejects_unknown_enum_variants() {
        let unknown_mesh = r#"{
            "version": 1,
            "entities": [{
                "components": {
                    "Transform": {"translation":[0,0,0],"rotation":[0,0,0,1],"scale":[1,1,1]},
                    "Mesh": {"Torus": {"radius":1.0}},
                    "Material": {"Dielectric": {"base_color":[1,1,1],"roughness":0.5}}
                }
            }],
            "lights": [],
            "camera": {"position":[0,0,5],"target":[0,0,0],"up":[0,1,0],"fov":60.0,"near":0.1,"far":100.0}
        }"#;
        assert!(parse_scene_json(unknown_mesh).is_err());

        let unknown_material = r#"{
            "version": 1,
            "entities": [{
                "components": {
                    "Transform": {"translation":[0,0,0],"rotation":[0,0,0,1],"scale":[1,1,1]},
                    "Mesh": {"Sphere": {"radius":1.0,"segments":32,"rings":24}},
                    "Material": {"Hair": {"base_color":[1,1,1]}}
                }
            }],
            "lights": [],
            "camera": {"position":[0,0,5],"target":[0,0,0],"up":[0,1,0],"fov":60.0,"near":0.1,"far":100.0}
        }"#;
        assert!(parse_scene_json(unknown_material).is_err());
    }

    #[test]
    fn rejects_missing_version_and_malformed_json() {
        let no_version = r#"{
            "entities": [],
            "lights": [],
            "camera": {"position":[0,0,5],"target":[0,0,0],"up":[0,1,0],"fov":60.0,"near":0.1,"far":100.0}
        }"#;
        assert!(parse_scene_json(no_version).is_err());
        assert!(parse_scene_json("not json").is_err());
        assert!(parse_scene_json("").is_err());
    }
}
