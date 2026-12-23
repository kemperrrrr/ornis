//! Declarative scene descriptions (de)serialized as RON.
//!
//! The `*Desc` types are the serde-canonical contract shared by the demo
//! asset (`assets/scene.ron`), the editor protocol and the WASM viewport:
//! component payloads travel over the wire in exactly this shape.
//!
//! Placement, light and camera fields are typed (`Vec3`, [`UnitVec3`](ornis_core::units::UnitVec3),
//! [`UnitQuat`](ornis_core::units::UnitQuat), [`Meters`](ornis_core::units::Meters), [`Degrees`](ornis_core::units::Degrees)) but serialize through
//! `serde(with = ...)` adapters (`crate::wire`) as the legacy `[f32; 3]` /
//! `[x, y, z, w]` / `f32` shapes, so RON files and the editor/WASM JSON
//! protocol are byte-compatible. On read, non-unit directions and
//! quaternions are normalized; zero-length or non-finite ones are a parse
//! error (see `crate::wire`).

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap, HashSet};

use glam::{Quat, Vec3};
use ornis_macros::RegisterComponent;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value as JsonValue;
use thiserror::Error;

use ornis_core::units::{
    Clamped01, Degrees, Ior, LinearRgb, Metallic, Meters, PositiveF32, UnitQuat, UnitVec3,
};

#[cfg(not(feature = "gltf"))]
pub use crate::tri::{TriIndex, Triangle};
#[cfg(feature = "gltf")]
pub use ornis_gltf::{TriIndex, Triangle};

/// Indices per triangle (flat soup alignment).
const TRIANGLE_VERTS: usize = 3;
/// Minimum sphere sector / cylinder radial segments.
const MIN_RADIAL_SEGMENTS: u32 = 3;
/// Minimum sphere stack rings.
const MIN_SPHERE_RINGS: u32 = 2;
/// Squared length below which a direction/up is treated as degenerate.
const DEGENERATE_LEN2: f32 = 1e-12;
/// Open upper bound for camera FOV (degrees).
const FOV_OPEN_MAX_DEG: f32 = 180.0;
/// Stored vertical field of view for orthographic cameras (degrees).
/// Ignored while the projection is orthographic; kept valid so a mode
/// switch back to perspective needs no repair.
const ORTHO_PLACEHOLDER_FOV_DEG: f32 = 60.0;
/// Absolute view·up cosine above which the camera basis is parallel.
const CAMERA_UP_PARALLEL_DOT: f32 = 0.999;

/// Format marker of a scene file. Files without `format` are format 0.
pub const SCENE_FORMAT_LEGACY: u32 = 0;
/// Format 1: stable ids, parent links and a component map. Read-only since
/// format 2; a save always upgrades it.
pub const SCENE_FORMAT_V1: u32 = 1;
/// Format 2: component-only environment. The root `lights`/`camera`/
/// `ambient` fields are not written; loader-owned environment entities are
/// persisted with their [`EntityDesc::environment`] marker instead.
pub const SCENE_FORMAT_V2: u32 = 2;
/// Format new files are written as.
pub const SCENE_FORMAT_CURRENT: u32 = SCENE_FORMAT_V2;

/// Reserved id prefix of loader-owned environment entities.
///
/// A scene may keep its environment in the scene root (`lights` / `camera` /
/// `ambient`). The loader materializes those roots once into entities
/// carrying the matching components (see
/// `docs/adr/0002-environment-as-components.md`): format 2 saves write them
/// with [`EntityDesc::environment`] set, formats 0 and 1 omit them because
/// their root fields already describe the same environment. The prefix keeps
/// the generated ids from colliding with authored entities, and the loader
/// rejects any other entity id that uses it.
pub const ENVIRONMENT_ENTITY_PREFIX: &str = "__environment";

/// Typed failure while reading or writing a scene file (RON syntax or
/// format contract).
#[derive(Debug, Error)]
pub enum SceneError {
    /// The file is not valid RON.
    #[error("scene RON: {0}")]
    Ron(#[from] ron::error::SpannedError),
    /// The scene could not be written as RON.
    #[error("scene RON serialization: {0}")]
    Serialize(#[from] ron::error::Error),
    /// The `format` field is newer than this loader understands.
    #[error("unsupported scene format {0}; expected 0, 1 or 2")]
    UnsupportedFormat(u32),
    /// An entity violates the format contract (duplicate id, dangling
    /// parent, cycle, ...). The whole scene is rejected, never applied
    /// partially.
    #[error("scene entity {entity}: {message}")]
    InvalidEntity {
        /// Stable id (or display name for legacy files) of the bad entity.
        entity: String,
        /// Why the entity cannot be loaded.
        message: String,
    },
    /// A field the file's format requires is absent.
    #[error("scene is missing required field `{0}`")]
    MissingField(&'static str),
}

/// Named external resource referenced by a scene (the `ext_resource` seam).
///
/// Paths are workspace-relative and are re-checked against the editor path
/// sandbox when the scene is loaded by the editor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResourceDesc {
    /// Stable scene-local id used by components and instance nodes.
    pub id: String,
    /// Path to the asset, e.g. `assets/models/hero.gltf`.
    pub path: String,
}

/// Reference to another scene file with point overrides.
///
/// Override keys are `Component` (applied to the instance root) or
/// `node_id.Component` (applied to a node of the instantiated scene).
///
/// The editor expands an instance on load: the prefab's entities join the
/// world as members and only the reference (plus overrides) is saved. The
/// runtime loader rejects instances it cannot resolve to a prefab instead of
/// spawning a stub.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InstanceDesc {
    /// Path of the scene to instantiate.
    pub scene: String,
    /// Component values overriding the prefab, keyed as described above.
    #[serde(default)]
    pub overrides: BTreeMap<String, JsonValue>,
}

/// Full scene description in RON format (see `assets/scene.ron`).
///
/// Three on-disk formats are understood and normalized into this one type:
///
/// - **format 0** (`format` absent): the legacy entity with
///   `name`/`transform`/`mesh`/`material` and the optional attribute bundles;
/// - **format 1** (`format: 1`): each entity carries a stable `id`, an
///   optional `parent` id and a `components` map keyed by canonical
///   [`ComponentRegistry`](ornis_core::ComponentRegistry) names. Component
///   values are the same JSON the editor protocol publishes, so editing the
///   file and the inspector touch one representation;
/// - **format 2** (`format: 2`, the current write format): format 1 plus the
///   component-only environment. Root `lights`/`camera`/`ambient` are not
///   written, and loader-owned environment entities are saved with
///   [`EntityDesc::environment`] instead.
///
/// `resources` is the named-resource header (`ext_resource` analogue) and
/// `instance` on an entity references another scene with point overrides.
/// A legacy format-0 file serializes back as format 0 (byte-stable
/// fixtures); every other scene is saved as the current format
/// ([`SCENE_FORMAT_CURRENT`], see `promote_to_current`).
#[derive(Debug, Clone, PartialEq)]
pub struct Scene {
    /// Human-readable scene label.
    pub name: String,
    /// Entities in deterministic file order (roots first, then children).
    /// Since ADR 0002 this includes the loader-owned environment entities
    /// materialized from legacy root fields (see
    /// [`ENVIRONMENT_ENTITY_PREFIX`]).
    pub entities: Vec<EntityDesc>,
    /// Normalized environment lights: the `Light` components in entity
    /// order. Kept as a view for legacy consumers; the current format never
    /// writes it (the components are the source of truth).
    pub lights: Vec<LightDesc>,
    /// The active viewing camera (the first marked `Camera` component, else
    /// the first). Kept as a view; the current format never writes the root
    /// camera.
    pub camera: CameraDesc,
    /// Ambient light RGB multiplier (the first `Ambient` component's color
    /// when present). Kept as a view; the current format never writes it.
    pub ambient: [f32; 3],
    /// Format this scene was loaded as, or the format to write.
    pub format: u32,
    /// Named external resources declared in the scene header.
    pub resources: Vec<ResourceDesc>,
}

/// One scene entity: identity, optional parent and components by canonical
/// registry name.
///
/// `transform`/`mesh`/`material` are the normalized render view: they are
/// kept in sync with the corresponding entries of `components` by the scene
/// loader and by the editor's save path. Consumers that only render a scene
/// can keep using them without knowing about the registry.
///
/// The derived serde impl is the legacy transport shape of one entity; the
/// scene file itself is read and written through the internal `EntityFile` /
/// `EntityOut` views, which add ids, parents and strict format checks.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EntityDesc {
    /// Display name; the editor uses it as the default `Name` component.
    pub name: String,
    /// Local placement under `parent` (world placement for roots).
    pub transform: TransformDesc,
    /// Geometry.
    pub mesh: MeshDesc,
    /// OpenPBR surface description.
    pub material: MaterialDesc,
    /// Optional per-vertex shading data for the custom mesh.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mesh_attributes: Option<MeshAttributes>,
    /// Optional CPU material images and map factors.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material_images: Option<crate::material_images::MaterialImages>,
    /// Stable id unique inside the scene. `None` only in a legacy view.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Stable id of the parent entity, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    /// Component payloads keyed by canonical names from `ComponentRegistry`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub components: BTreeMap<String, JsonValue>,
    /// Nested scene instance, if this entity is a prefab instance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instance: Option<InstanceDesc>,
    /// Scene id of the expanded instance member this entity is attached to.
    ///
    /// Members are never written to the file, so `parent` only names the
    /// nearest saved ancestor; `attach` keeps the precise link and is
    /// restored after the references are expanded. The local transform stays
    /// relative to the attached member.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attach: Option<String>,
    /// Loader-owned environment entity (ADR 0002): carries only
    /// `Light`/`Camera`/`Ambient` (plus `Name`), is not renderable and is
    /// kept out of the authored views ([`Scene::scene_entities`]).
    ///
    /// This is the one definition of a service entity: the id prefix
    /// [`ENVIRONMENT_ENTITY_PREFIX`] is reserved for these, never inferred
    /// from the components. Format 2 writes the marker; formats 0 and 1 do
    /// not write the entity at all.
    #[serde(default, skip)]
    pub environment: bool,
}

impl EntityDesc {
    /// Parent id, treating an empty string as "no parent". The file loader
    /// normalizes `Some("")` away; programmatic scenes may still carry it.
    pub fn parent_id(&self) -> Option<&str> {
        self.parent.as_deref().filter(|id| !id.is_empty())
    }

    /// Whether this is a loader-owned environment entity.
    ///
    /// Reads the [`Self::environment`] marker, the one definition shared by
    /// the file loader, the editor session and the `/api/scene` replica. The
    /// id prefix is a consequence ([`ENVIRONMENT_ENTITY_PREFIX`]), never the
    /// test: an authored entity that happens to use the prefix is rejected
    /// by the loader instead of being silently treated as service state.
    pub fn is_environment_entity(&self) -> bool {
        self.environment
    }

    /// Re-derives the normalized render view from the component map.
    ///
    /// Use after editing `components` directly (instance overrides): the map
    /// is authoritative on disk while the view feeds spawning.
    ///
    /// # Errors
    ///
    /// [`SceneError::InvalidEntity`] when a canonical component no longer
    /// matches its type.
    pub fn sync_view_from_components(&mut self) -> Result<(), SceneError> {
        let label = self.id.clone().unwrap_or_else(|| self.name.clone());
        if let Some(transform) =
            component_value(self.components.get("Transform"), &label, "Transform")?
        {
            self.transform = transform;
        }
        if let Some(mesh) = component_value(self.components.get("Mesh"), &label, "Mesh")? {
            self.mesh = mesh;
        }
        if let Some(material) =
            component_value(self.components.get("Material"), &label, "Material")?
        {
            self.material = material;
        }
        if let Some(attributes) = component_value(
            self.components.get("MeshAttributes"),
            &label,
            "MeshAttributes",
        )? {
            self.mesh_attributes = Some(attributes);
        }
        if let Some(images) = component_value(
            self.components.get("MaterialImages"),
            &label,
            "MaterialImages",
        )? {
            self.material_images = Some(images);
        }
        Ok(())
    }
}

impl Default for Scene {
    fn default() -> Self {
        Self {
            name: String::new(),
            entities: Vec::new(),
            lights: Vec::new(),
            camera: CameraDesc::default(),
            ambient: [0.1, 0.1, 0.15],
            // Legacy by default: a struct literal starts from the four render
            // fields. Writing still flips to the current format when entities
            // carry a component map or the scene was promoted.
            format: SCENE_FORMAT_LEGACY,
            resources: Vec::new(),
        }
    }
}

/// How a custom mesh's shading normals are produced at upload.
///
/// Transport spelling of `ornis_mesh_editor::NormalMode` (this crate must not
/// depend on the mesh editor, so the rule is restated here and converted in
/// `ornis-render`). The variants match by name but not by context: the mesh
/// editor applies them to an existing normal lane, where `Imported` is a
/// no-op, while the upload path starts from positions only, so `Imported`
/// here means "prefer the authored `normals` lane, else fall back to the
/// smooth area-weighted rebuild". Absent in older scenes means
/// [`Self::Imported`], the historical upload behavior.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub enum NormalMode {
    /// Use the authored `normals` when present, else smooth area-weighted.
    #[default]
    Imported,
    /// Ignore authored normals: average every face touching a vertex.
    Smooth,
    /// One face normal per triangle (vertices split per face).
    Flat,
    /// Average only across edges whose faces differ by at most
    /// `angle_degrees`; sharper edges split the vertex.
    AutoSmooth {
        /// Largest dihedral angle (degrees) that still averages.
        angle_degrees: f32,
    },
}

impl NormalMode {
    /// Whether this is the legacy default ([`Self::Imported`]); used by
    /// `skip_serializing_if` so old scenes keep their exact wire shape.
    // Referenced by name from the serde attribute, which static analysis
    // cannot see as a call.
    #[allow(dead_code)]
    pub const fn is_imported(&self) -> bool {
        matches!(self, Self::Imported)
    }

    /// Whether this mode rebuilds the vertex list (mirror of the mesh
    /// editor's rule: `Flat` and `AutoSmooth` split, the others keep
    /// topology).
    pub const fn splits_vertices(&self) -> bool {
        matches!(self, Self::Flat | Self::AutoSmooth { .. })
    }
}

/// Optional custom-mesh attributes in vertex order.
///
/// Each present array must match the position count. Tangent `w` is the
/// bitangent sign. Missing or malformed arrays are independently rebuilt.
/// [`MeshAttributes::normal_mode`] selects how the normal lane is produced:
/// the splitting modes (`Flat`, `AutoSmooth`) duplicate vertices at upload,
/// so every array here still describes the source vertices.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MeshAttributes {
    /// Authored vertex normals.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub normals: Option<Vec<[f32; 3]>>,
    /// Authored texture coordinates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uvs: Option<Vec<[f32; 2]>>,
    /// Tangent direction and bitangent sign.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tangents: Option<Vec<[f32; 4]>>,
    /// Normal generation rule for this mesh. Absent in older files, which
    /// load as [`NormalMode::Imported`] (the historical behavior).
    #[serde(default, skip_serializing_if = "NormalMode::is_imported")]
    pub normal_mode: NormalMode,
    /// Imported original and generated textured topology, when available.
    ///
    /// A consumer must reject this data when the authoritative mesh or
    /// attributes no longer match the original view.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mesh_views: Option<crate::mesh_views::ImportedMeshViews>,
    /// Authored coarser levels of the mesh (glTF `MSFT_lod`, #126),
    /// finest first; a renderer draws them in place of generated levels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lods: Option<crate::mesh_lod::AuthoredLods>,
}

/// Placement of an entity in world space.
///
/// Wire form (RON/JSON) is unchanged: `translation`/`scale` as `[f32; 3]`,
/// `rotation` as `[x, y, z, w]`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, RegisterComponent)]
#[component(name = "Transform")]
pub struct TransformDesc {
    /// Translation in world units.
    #[serde(with = "crate::wire::vec3")]
    pub translation: Vec3,
    /// Orientation (unit quaternion; serialized in `(x, y, z, w)` order,
    /// normalized on load).
    #[serde(with = "crate::wire::unit_quat")]
    pub rotation: UnitQuat,
    /// Non-uniform scale per axis.
    #[serde(with = "crate::wire::vec3")]
    pub scale: Vec3,
}

impl Default for TransformDesc {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl TransformDesc {
    /// Origin, no rotation, unit scale.
    pub const IDENTITY: Self = Self {
        translation: Vec3::ZERO,
        rotation: UnitQuat::IDENTITY,
        scale: Vec3::ONE,
    };

    /// Placement at `translation` with no rotation and unit scale.
    pub const fn from_translation(translation: Vec3) -> Self {
        Self {
            translation,
            rotation: UnitQuat::IDENTITY,
            scale: Vec3::ONE,
        }
    }

    /// Builds from raw wire arrays (`rotation` in `(x, y, z, w)` order).
    /// The quaternion is normalized; a zero/non-finite one falls back to
    /// identity (same policy as glTF imports of degenerate nodes).
    pub fn from_arrays(translation: [f32; 3], rotation: [f32; 4], scale: [f32; 3]) -> Self {
        Self {
            translation: Vec3::from_array(translation),
            rotation: crate::wire::stable_unit_quat(Quat::from_array(rotation))
                .unwrap_or(UnitQuat::IDENTITY),
            scale: Vec3::from_array(scale),
        }
    }

    /// Rotation as a raw `[x, y, z, w]` array (wire/GPU order).
    pub fn rotation_array(&self) -> [f32; 4] {
        self.rotation.get().to_array()
    }
}

/// Geometry description (procedurally generated at load time).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, RegisterComponent)]
#[component(name = "Mesh")]
pub enum MeshDesc {
    /// UV sphere centered at the transform origin.
    Sphere {
        /// Radius in world units (positive; checked at construction).
        radius: PositiveF32,
        /// Longitude divisions (minimum 3 at generation time).
        segments: u32,
        /// Latitude divisions (minimum 2 at generation time).
        rings: u32,
    },
    /// Axis-aligned box centered at the transform origin.
    Box {
        /// Full extents per axis in world units (all positive).
        size: [PositiveF32; 3],
    },
    /// Flat quad in the local XZ plane (`+Y` face normal), centered at
    /// the transform origin.
    Plane {
        /// Full extents in world units: `[width_x, depth_z]` (both positive).
        size: [PositiveF32; 2],
    },
    /// Flat sprite quad in the local XY plane (`+Z` face normal), centered
    /// at the transform origin. Unlike [`MeshDesc::Plane`] (XZ, `+Y`) it
    /// faces an orthographic camera looking down `-Z` without rotation.
    /// UV `(0, 0)` is the top-left corner, `(1, 1)` the bottom-right.
    Quad {
        /// Full extents in world units: `[width_x, height_y]` (both positive).
        size: [PositiveF32; 2],
    },
    /// Right circular cylinder around local `+Y`, centered at the
    /// transform origin.
    Cylinder {
        /// Radius in world units (positive; checked at construction).
        radius: PositiveF32,
        /// Height along `+Y` in world units (positive; checked at construction).
        height: PositiveF32,
        /// Radial divisions (minimum 3 at generation time).
        radial_segments: u32,
    },
    /// Inline vertex soup: positions plus a triangle index list.
    /// Optional shading attributes are stored separately in
    /// [`EntityDesc::mesh_attributes`]; otherwise they are rebuilt at load.
    /// Shape checks live in the mesh editor, not in this transport.
    Custom {
        /// Vertex positions in engine units.
        positions: Vec<[f32; 3]>,
        /// Triangle index list (`u32`, triples, CCW from outside).
        indices: Vec<u32>,
    },
}

/// Longitude divisions of the default sphere.
const DEFAULT_SPHERE_SEGMENTS: u32 = 32;
/// Latitude divisions of the default sphere.
const DEFAULT_SPHERE_RINGS: u32 = 24;
/// Roughness of the default material.
const DEFAULT_ROUGHNESS: f32 = 0.5;

impl Default for MeshDesc {
    /// Unit sphere: the geometry the editor adds to a fresh entity.
    fn default() -> Self {
        Self::Sphere {
            radius: PositiveF32::expect_valid(1.0),
            segments: DEFAULT_SPHERE_SEGMENTS,
            rings: DEFAULT_SPHERE_RINGS,
        }
    }
}

impl MeshDesc {
    /// Borrows the inline soup of a [`MeshDesc::Custom`].
    ///
    /// Returns `None` for procedural variants (`Sphere`, `Box`, `Plane`,
    /// `Quad`, `Cylinder`). The render extraction routes `Some` into the per-entity
    /// upload path (`mesh_upload::custom_vertices`); the transport itself
    /// never validates shapes — see `MeshData::validate` in the mesh editor.
    /// The flat list stays triple-aligned by construction (see
    /// [`MeshDesc::try_custom`], built through [`Triangle::from_raw`]).
    pub fn as_custom(&self) -> Option<(&[[f32; 3]], &[u32])> {
        match self {
            Self::Custom { positions, indices } => Some((positions, indices)),
            Self::Sphere { .. }
            | Self::Box { .. }
            | Self::Plane { .. }
            | Self::Quad { .. }
            | Self::Cylinder { .. } => None,
        }
    }

    /// Checked inline soup: `None` unless `indices.len() % 3 == 0` and every
    /// index is in range for `positions` (checked through
    /// [`Triangle::from_raw`] / [`TriIndex::index`).
    pub fn try_custom(positions: Vec<[f32; 3]>, indices: Vec<u32>) -> Option<Self> {
        if !indices.len().is_multiple_of(TRIANGLE_VERTS) {
            return None;
        }
        let triangles: Vec<Triangle> = indices
            .chunks_exact(TRIANGLE_VERTS)
            .map(|c| Triangle::from_raw([c[0], c[1], c[2]]))
            .collect();
        if triangles
            .iter()
            .flat_map(|t| t.as_u32())
            .any(|index| TriIndex::from_raw(index).index() >= positions.len())
        {
            return None;
        }
        Some(Self::Custom { positions, indices })
    }

    /// Typed triangle view over a [`MeshDesc::Custom`] soup.
    ///
    /// Returns `None` for procedural variants or malformed soups
    /// (non-triple length or out-of-range indices) — the physics projection
    /// (`body_for`) reports those as typed errors instead.
    pub fn as_triangles(&self) -> Option<Vec<Triangle>> {
        let (positions, indices) = self.as_custom()?;
        if !indices.len().is_multiple_of(TRIANGLE_VERTS) {
            return None;
        }
        let triangles: Vec<Triangle> = indices
            .chunks_exact(TRIANGLE_VERTS)
            .map(|c| Triangle::from_raw([c[0], c[1], c[2]]))
            .collect();
        if triangles
            .iter()
            .flat_map(|t| t.as_u32())
            .any(|index| TriIndex::from_raw(index).index() >= positions.len())
        {
            return None;
        }
        Some(triangles)
    }

    /// Checked sphere: `None` unless `radius` is finite and `> 0`,
    /// `segments >= 3` and `rings >= 2` (the documented generation minima).
    /// This is the canonical sphere constructor: the `Sphere` fields are
    /// typed, so direct literals need [`PositiveF32`] values.
    pub fn try_sphere_units(radius: Meters, segments: u32, rings: u32) -> Option<Self> {
        let radius = PositiveF32::try_new(radius.get())?;
        if segments >= MIN_RADIAL_SEGMENTS && rings >= MIN_SPHERE_RINGS {
            Some(Self::Sphere {
                radius,
                segments,
                rings,
            })
        } else {
            None
        }
    }

    /// Checked box: `None` unless every full extent is finite and `> 0`.
    /// Canonical constructor for the typed `Box` fields.
    pub fn try_box_units(size: [Meters; 3]) -> Option<Self> {
        let size = [
            PositiveF32::try_new(size[0].get())?,
            PositiveF32::try_new(size[1].get())?,
            PositiveF32::try_new(size[2].get())?,
        ];
        Some(Self::Box { size })
    }

    /// Checked plane: `None` unless both extents are finite and `> 0`.
    /// Canonical constructor for the typed `Plane` fields.
    pub fn try_plane_units(size: [Meters; 2]) -> Option<Self> {
        let size = [
            PositiveF32::try_new(size[0].get())?,
            PositiveF32::try_new(size[1].get())?,
        ];
        Some(Self::Plane { size })
    }

    /// Checked sprite quad: `None` unless both extents are finite and
    /// `> 0`. Canonical constructor for the typed `Quad` fields.
    pub fn try_quad_units(size: [Meters; 2]) -> Option<Self> {
        let size = [
            PositiveF32::try_new(size[0].get())?,
            PositiveF32::try_new(size[1].get())?,
        ];
        Some(Self::Quad { size })
    }

    /// Checked cylinder: `None` unless radius/height are finite and `> 0`
    /// and `radial_segments >= 3`. Canonical constructor for the typed
    /// `Cylinder` fields.
    pub fn try_cylinder_units(
        radius: Meters,
        height: Meters,
        radial_segments: u32,
    ) -> Option<Self> {
        let radius = PositiveF32::try_new(radius.get())?;
        let height = PositiveF32::try_new(height.get())?;
        if radial_segments >= MIN_RADIAL_SEGMENTS {
            Some(Self::Cylinder {
                radius,
                height,
                radial_segments,
            })
        } else {
            None
        }
    }

    /// Sphere radius as [`PositiveF32`], or `None` for other variants.
    pub fn sphere_radius_units(&self) -> Option<PositiveF32> {
        match self {
            Self::Sphere { radius, .. } => Some(*radius),
            _ => None,
        }
    }

    /// Full box extents in meters, or `None` for other variants.
    pub fn box_size_units(&self) -> Option<[Meters; 3]> {
        match self {
            Self::Box { size } => Some(size.map(|v| Meters::new(v.get()))),
            _ => None,
        }
    }
}

/// Material preset mapped onto the engine's OpenPBR surface model.
///
/// Every preset carries a continuous [`Metallic`]. Older files omit the
/// field: [`MaterialDesc::Metal`] defaults to `1`, every other preset to
/// `0`. The GPU blends that number; the variant name is the authored
/// recipe, not a threshold on the factor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, RegisterComponent)]
#[component(name = "Material")]
pub enum MaterialDesc {
    /// Non-metal with specular reflection.
    Dielectric {
        /// Albedo color in linear space.
        base_color: [f32; 3],
        /// Microfacet roughness in [0, 1].
        roughness: Clamped01,
        /// Emissive RGB in linear space (`[0, 0, 0]` = no emission).
        /// Absent in older files — defaults to off.
        #[serde(default)]
        emission: [f32; 3],
        /// Base metalness in [0, 1]. Absent in older files — this preset
        /// defaults to `0`.
        #[serde(default)]
        metallic: Metallic,
    },
    /// Conductor with tinted specular reflection.
    Metal {
        /// Reflectance color in linear space.
        base_color: [f32; 3],
        /// Microfacet roughness in [0, 1].
        roughness: Clamped01,
        /// Emissive RGB in linear space (`[0, 0, 0]` = no emission).
        /// Absent in older files — defaults to off.
        #[serde(default)]
        emission: [f32; 3],
        /// Base metalness in [0, 1]. Absent in older files — this preset
        /// defaults to `1`.
        #[serde(default = "default_metal_metallic")]
        metallic: Metallic,
    },
    /// Base layer with a clearcoat on top.
    Coat {
        /// Albedo color of the base layer.
        base_color: [f32; 3],
        /// Clearcoat strength in [0, 1].
        coat_weight: Clamped01,
        /// Clearcoat roughness in [0, 1].
        coat_roughness: Clamped01,
        /// Emissive RGB in linear space (`[0, 0, 0]` = no emission).
        /// Absent in older files — defaults to off.
        #[serde(default)]
        emission: [f32; 3],
        /// Base metalness in [0, 1]. Absent in older files — this preset
        /// defaults to `0`.
        #[serde(default)]
        metallic: Metallic,
    },
    /// Rough diffuse-only surface (no specular lobe).
    Matte {
        /// Albedo color in linear space.
        base_color: [f32; 3],
        /// Diffuse roughness in [0, 1].
        roughness: Clamped01,
        /// Base metalness in [0, 1]. Absent in older files — this preset
        /// defaults to `0`.
        #[serde(default)]
        metallic: Metallic,
    },
    /// Transparent refractive surface (thin-walled glass).
    Glass {
        /// Transmitted tint in linear space.
        base_color: [f32; 3],
        /// Microfacet roughness in [0, 1].
        roughness: Clamped01,
        /// Index of refraction (>= 1.0). Absent in older files —
        /// defaults to 1.5.
        #[serde(default = "default_glass_ior")]
        ior: Ior,
        /// Base metalness in [0, 1]. Absent in older files — this preset
        /// defaults to `0`.
        #[serde(default)]
        metallic: Metallic,
    },
    /// Unlit sprite color: radiance = `color`, with no BRDF, light,
    /// shadow or IBL contribution. Tonemap and exposure apply exactly
    /// as for emission.
    Unlit {
        /// Sprite color in linear space.
        color: [f32; 3],
    },
}

/// Metalness of [`MaterialDesc::Metal`] when a file omits `metallic`.
fn default_metal_metallic() -> Metallic {
    Metallic::new(1.0)
}

/// Default [`MaterialDesc::Glass`] index of refraction (crown glass).
fn default_glass_ior() -> Ior {
    Ior::default()
}

impl Default for MaterialDesc {
    /// White dielectric: the surface the editor adds to a fresh entity.
    fn default() -> Self {
        Self::Dielectric {
            base_color: [1.0, 1.0, 1.0],
            roughness: Clamped01::new(DEFAULT_ROUGHNESS),
            emission: [0.0, 0.0, 0.0],
            metallic: Metallic::new(0.0),
        }
    }
}

impl MaterialDesc {
    /// Typed dielectric: albedo as [`LinearRgb`], roughness as [`Clamped01`].
    pub fn dielectric_units(base_color: LinearRgb, roughness: Clamped01) -> Self {
        Self::Dielectric {
            base_color: base_color.as_array(),
            roughness,
            emission: [0.0, 0.0, 0.0],
            metallic: Metallic::new(0.0),
        }
    }

    /// Typed metal: reflectance as [`LinearRgb`], roughness as [`Clamped01`].
    pub fn metal_units(base_color: LinearRgb, roughness: Clamped01) -> Self {
        Self::Metal {
            base_color: base_color.as_array(),
            roughness,
            emission: [0.0, 0.0, 0.0],
            metallic: default_metal_metallic(),
        }
    }

    /// Typed matte: albedo as [`LinearRgb`], roughness as [`Clamped01`].
    pub fn matte_units(base_color: LinearRgb, roughness: Clamped01) -> Self {
        Self::Matte {
            base_color: base_color.as_array(),
            roughness,
            metallic: Metallic::new(0.0),
        }
    }

    /// Typed coat: albedo as [`LinearRgb`], weights as [`Clamped01`].
    pub fn coat_units(
        base_color: LinearRgb,
        coat_weight: Clamped01,
        coat_roughness: Clamped01,
    ) -> Self {
        Self::Coat {
            base_color: base_color.as_array(),
            coat_weight,
            coat_roughness,
            emission: [0.0, 0.0, 0.0],
            metallic: Metallic::new(0.0),
        }
    }

    /// Typed glass: tint as [`LinearRgb`], roughness as [`Clamped01`],
    /// index of refraction as [`Ior`] (values below `1.0` clamp up).
    pub fn glass_units(base_color: LinearRgb, roughness: Clamped01, ior: Ior) -> Self {
        Self::Glass {
            base_color: base_color.as_array(),
            roughness,
            ior,
            metallic: Metallic::new(0.0),
        }
    }

    /// Typed unlit sprite: color as [`LinearRgb`].
    pub fn unlit_units(color: LinearRgb) -> Self {
        Self::Unlit {
            color: color.as_array(),
        }
    }

    /// Albedo/base color as [`LinearRgb`] (all variants; for
    /// [`MaterialDesc::Unlit`] this is the sprite color).
    pub fn base_color_units(&self) -> LinearRgb {
        LinearRgb::new(match self {
            Self::Dielectric { base_color, .. }
            | Self::Metal { base_color, .. }
            | Self::Coat { base_color, .. }
            | Self::Matte { base_color, .. }
            | Self::Glass { base_color, .. } => *base_color,
            Self::Unlit { color } => *color,
        })
    }

    /// Roughness as [`Clamped01`] (stored typed; legacy out-of-range
    /// values were clamped on load through the `serde` impl).
    /// [`MaterialDesc::Unlit`] has no roughness lobe and reports `0`.
    pub fn roughness_units(&self) -> Clamped01 {
        match self {
            Self::Dielectric { roughness, .. }
            | Self::Metal { roughness, .. }
            | Self::Matte { roughness, .. }
            | Self::Glass { roughness, .. } => *roughness,
            Self::Coat { coat_roughness, .. } => *coat_roughness,
            Self::Unlit { .. } => Clamped01::new(0.0),
        }
    }

    /// Base metalness. Files that omit the field load as `1` for
    /// [`MaterialDesc::Metal`] and `0` for every other preset;
    /// [`MaterialDesc::Unlit`] has no metalness and reports `0`.
    pub fn metallic_units(&self) -> Metallic {
        match self {
            Self::Dielectric { metallic, .. }
            | Self::Metal { metallic, .. }
            | Self::Coat { metallic, .. }
            | Self::Matte { metallic, .. }
            | Self::Glass { metallic, .. } => *metallic,
            Self::Unlit { .. } => Metallic::new(0.0),
        }
    }

    /// Index of refraction as [`Ior`] (`None` for non-glass variants).
    pub fn ior_units(&self) -> Option<Ior> {
        match self {
            Self::Glass { ior, .. } => Some(*ior),
            _ => None,
        }
    }
}

/// Authored rigid-body recipe for a scene entity.
///
/// This is *not* solver state: only the authoring inputs (static vs dynamic
/// and mass) survive save/load. The physics engine rebuilds its `RigidBody`
/// from this plus the entity's [`ColliderDesc`](crate::collider::ColliderDesc).
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize, RegisterComponent)]
#[component(name = "Body")]
pub enum BodyDesc {
    /// Immovable body (mass 0), the default for authored props.
    #[default]
    Static,
    /// Simulated body with a positive mass.
    Dynamic {
        /// Mass in kilograms, strictly positive.
        mass: PositiveF32,
    },
}

/// Reference to a model asset (glTF/GLB) instantiated by a scene entity.
///
/// The path is workspace-relative and goes through the same sandbox as the
/// scene file. The entity is the instance container: the model's node
/// hierarchy is spawned under it at load time, and those entities are not
/// persisted — the reference is, so a save keeps one line instead of the
/// baked vertex soup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, RegisterComponent)]
#[component(name = "Model")]
pub struct ModelRef {
    /// Path inside the workspace, e.g. `assets/models/hero.gltf`.
    pub path: String,
}

impl ModelRef {
    /// Registry name of the component (matches the derive attribute).
    pub const NAME: &str = "Model";
}

/// Whether a light casts a shadow map (typed storage for the `shadow`
/// field on [`LightDesc`] variants).
///
/// The serialized form stays `bool` (older files default to off), so the
/// wire schema is unchanged: construction and storage take [`ShadowCast`],
/// `serde` reads/writes the legacy `bool` polarity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ShadowCast {
    /// No shadow map (default; absent in older files).
    #[default]
    Disabled,
    /// Depth pre-pass + PCF sampling in the evaluators.
    Enabled,
}

impl Serialize for ShadowCast {
    /// Wire form is the legacy `shadow: bool` (transport schemas stay unchanged).
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_bool(self.is_enabled())
    }
}

impl<'de> Deserialize<'de> for ShadowCast {
    /// Reads the legacy `shadow: bool` wire form.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(Self::from(bool::deserialize(deserializer)?))
    }
}

impl ShadowCast {
    /// `true` for [`ShadowCast::Enabled`].
    pub fn is_enabled(self) -> bool {
        matches!(self, Self::Enabled)
    }
}

impl From<bool> for ShadowCast {
    /// Legacy `shadow: bool` polarity.
    fn from(shadow: bool) -> Self {
        if shadow {
            Self::Enabled
        } else {
            Self::Disabled
        }
    }
}

impl From<ShadowCast> for bool {
    /// Legacy `shadow: bool` polarity.
    fn from(cast: ShadowCast) -> bool {
        cast.is_enabled()
    }
}

/// Light source description.
///
/// Convention (shared by the shader evaluators): `direction` fields point
/// *toward* the light, except spot axes, which point from the light into
/// the scene (spotlight aim).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, RegisterComponent)]
#[component(name = "Light")]
pub enum LightDesc {
    /// Infinitely distant light shining from a fixed direction.
    Directional {
        /// Direction toward the light (from the scene); unit length.
        #[serde(with = "crate::wire::unit_vec3")]
        direction: UnitVec3,
        /// Radiometric strength multiplier.
        // TODO(core): switch to `ornis_core::Lux` once the Core track lands it.
        intensity: f32,
        /// Emission color in linear space.
        // TODO(core): switch to `ornis_core::Color` once the Core track lands it.
        color: [f32; 3],
        /// Cast a shadow map (depth pre-pass + PCF in the evaluators).
        /// Absent in older files — defaults to off. Wire form is the
        /// legacy `bool`.
        #[serde(default)]
        shadow: ShadowCast,
    },
    /// Local light with inverse-square falloff and a finite range.
    Point {
        /// World-space position.
        #[serde(with = "crate::wire::vec3")]
        position: Vec3,
        /// Radiometric strength multiplier.
        // TODO(core): switch to `ornis_core::Lux` once the Core track lands it.
        intensity: f32,
        /// Emission color in linear space.
        // TODO(core): switch to `ornis_core::Color` once the Core track lands it.
        color: [f32; 3],
        /// Cutoff distance (must be > 0).
        #[serde(with = "crate::wire::meters")]
        range: Meters,
        /// Cast a shadow cube (6 depth faces + analytic major-axis
        /// sample in the evaluators).
        /// Absent in older files — defaults to off. Wire form is the
        /// legacy `bool`.
        #[serde(default)]
        shadow: ShadowCast,
    },
    /// Local light inside a cone aimed into the scene.
    Spot {
        /// World-space position.
        #[serde(with = "crate::wire::vec3")]
        position: Vec3,
        /// Spotlight axis, from the light into the scene; unit length.
        #[serde(with = "crate::wire::unit_vec3")]
        direction: UnitVec3,
        /// Radiometric strength multiplier.
        // TODO(core): switch to `ornis_core::Lux` once the Core track lands it.
        intensity: f32,
        /// Emission color in linear space.
        // TODO(core): switch to `ornis_core::Color` once the Core track lands it.
        color: [f32; 3],
        /// Cutoff distance (must be > 0).
        #[serde(with = "crate::wire::meters")]
        range: Meters,
        /// Inner cone angle (full brightness inside).
        #[serde(with = "crate::wire::degrees")]
        inner_angle: Degrees,
        /// Outer cone angle (zero outside, soft edge between).
        #[serde(with = "crate::wire::degrees")]
        outer_angle: Degrees,
        /// Cast a shadow map (depth pre-pass + PCF in the evaluators).
        /// Absent in older files — defaults to off. Wire form is the
        /// legacy `bool`.
        #[serde(default)]
        shadow: ShadowCast,
    },
    /// Rectangular area light (a panel) emitting from both faces.
    Rectangle {
        /// World-space centre of the rectangle.
        #[serde(with = "crate::wire::vec3")]
        position: Vec3,
        /// First (u) axis of the rectangle plane; unit length. The panel
        /// spans `± half_width` along it.
        #[serde(with = "crate::wire::unit_vec3")]
        u_axis: UnitVec3,
        /// Second (v) axis of the rectangle plane; unit length and not
        /// parallel to `u_axis`. The panel spans `± half_height` along it.
        #[serde(with = "crate::wire::unit_vec3")]
        v_axis: UnitVec3,
        /// Half width along `u_axis` in meters (`>= 0`).
        #[serde(with = "crate::wire::meters")]
        half_width: Meters,
        /// Half height along `v_axis` in meters (`>= 0`).
        #[serde(with = "crate::wire::meters")]
        half_height: Meters,
        /// Radiometric strength multiplier.
        // TODO(core): switch to `ornis_core::Lux` once the Core track lands it.
        intensity: f32,
        /// Emission color in linear space.
        // TODO(core): switch to `ornis_core::Color` once the Core track lands it.
        color: [f32; 3],
        /// Cutoff distance from the emitter (must be > 0).
        #[serde(with = "crate::wire::meters")]
        range: Meters,
        /// Shadow request. Shape shadows are not in this slice (#161):
        /// the renderer reports the request as dropped. Absent in older
        /// files — defaults to off. Wire form is the legacy `bool`.
        #[serde(default)]
        shadow: ShadowCast,
    },
    /// Disk area light emitting from both faces of the disk.
    Disk {
        /// World-space centre of the disk.
        #[serde(with = "crate::wire::vec3")]
        position: Vec3,
        /// Disk normal; unit length.
        #[serde(with = "crate::wire::unit_vec3")]
        normal: UnitVec3,
        /// Disk radius in meters (`>= 0`).
        #[serde(with = "crate::wire::meters")]
        radius: Meters,
        /// Radiometric strength multiplier.
        // TODO(core): switch to `ornis_core::Lux` once the Core track lands it.
        intensity: f32,
        /// Emission color in linear space.
        // TODO(core): switch to `ornis_core::Color` once the Core track lands it.
        color: [f32; 3],
        /// Cutoff distance from the emitter (must be > 0).
        #[serde(with = "crate::wire::meters")]
        range: Meters,
        /// Shadow request. Shape shadows are not in this slice (#161):
        /// the renderer reports the request as dropped. Absent in older
        /// files — defaults to off. Wire form is the legacy `bool`.
        #[serde(default)]
        shadow: ShadowCast,
    },
}

impl Default for LightDesc {
    /// A plain white directional light from above, no shadows: the
    /// inspector's starting point when a `Light` component is added.
    fn default() -> Self {
        Self::Directional {
            direction: UnitVec3::Y,
            intensity: 1.0,
            color: [1.0, 1.0, 1.0],
            shadow: ShadowCast::Disabled,
        }
    }
}

impl LightDesc {
    /// Normalizes a raw direction; `None` for zero/non-finite input.
    fn checked_dir(direction: [f32; 3]) -> Option<UnitVec3> {
        crate::wire::stable_unit_vec3(Vec3::from_array(direction))
    }

    /// Checked intensity: `Some` only for finite values `>= 0`.
    fn checked_intensity(intensity: f32) -> Option<f32> {
        if intensity.is_finite() && intensity >= 0.0 {
            Some(intensity)
        } else {
            None
        }
    }

    /// Typed directional light (`None` for degenerate direction or
    /// negative/non-finite intensity).
    pub fn directional_units(
        direction: [f32; 3],
        intensity: f32,
        color: LinearRgb,
        shadow: ShadowCast,
    ) -> Option<Self> {
        Some(Self::Directional {
            direction: Self::checked_dir(direction)?,
            intensity: Self::checked_intensity(intensity)?,
            color: color.as_array(),
            shadow,
        })
    }

    /// Typed point light (`None` unless the position is finite, the
    /// intensity is `>= 0` and the range is finite and `> 0`).
    pub fn point_units(
        position: [Meters; 3],
        intensity: f32,
        color: LinearRgb,
        range: Meters,
        shadow: ShadowCast,
    ) -> Option<Self> {
        let position = Vec3::new(position[0].get(), position[1].get(), position[2].get());
        if !position.is_finite() {
            return None;
        }
        if !range.is_finite() || range.get() <= 0.0 {
            return None;
        }
        Some(Self::Point {
            position,
            intensity: Self::checked_intensity(intensity)?,
            color: color.as_array(),
            range,
            shadow,
        })
    }

    /// Typed spot light (`None` unless position/range/angles/intensity
    /// satisfy the documented invariants: finite position, `intensity >= 0`,
    /// `range > 0`, `0 <= inner <= outer`).
    #[allow(clippy::too_many_arguments)]
    pub fn spot_units(
        position: [Meters; 3],
        direction: [f32; 3],
        intensity: f32,
        color: LinearRgb,
        range: Meters,
        inner_angle: Degrees,
        outer_angle: Degrees,
        shadow: ShadowCast,
    ) -> Option<Self> {
        let position = Vec3::new(position[0].get(), position[1].get(), position[2].get());
        if !position.is_finite() {
            return None;
        }
        if !range.is_finite() || range.get() <= 0.0 {
            return None;
        }
        let (inner, outer) = (inner_angle.get(), outer_angle.get());
        if !inner.is_finite() || !outer.is_finite() || inner < 0.0 || inner > outer {
            return None;
        }
        Some(Self::Spot {
            position,
            direction: Self::checked_dir(direction)?,
            intensity: Self::checked_intensity(intensity)?,
            color: color.as_array(),
            range,
            inner_angle,
            outer_angle,
            shadow,
        })
    }

    /// Whether this light casts a shadow map (stored typed; the wire
    /// form is the legacy `shadow: bool`).
    pub fn shadow_cast(&self) -> ShadowCast {
        match self {
            Self::Directional { shadow, .. }
            | Self::Point { shadow, .. }
            | Self::Spot { shadow, .. }
            | Self::Rectangle { shadow, .. }
            | Self::Disk { shadow, .. } => *shadow,
        }
    }

    /// Sets shadow casting from a [`ShadowCast`].
    pub fn set_shadow_cast(&mut self, cast: ShadowCast) {
        let slot = match self {
            Self::Directional { shadow, .. }
            | Self::Point { shadow, .. }
            | Self::Spot { shadow, .. }
            | Self::Rectangle { shadow, .. }
            | Self::Disk { shadow, .. } => shadow,
        };
        *slot = cast;
    }

    /// Emission color as [`LinearRgb`] (all variants).
    pub fn color_units(&self) -> LinearRgb {
        LinearRgb::new(match self {
            Self::Directional { color, .. }
            | Self::Point { color, .. }
            | Self::Spot { color, .. }
            | Self::Rectangle { color, .. }
            | Self::Disk { color, .. } => *color,
        })
    }

    /// Cutoff range in meters (`None` for directionals).
    pub fn range_units(&self) -> Option<Meters> {
        match self {
            Self::Directional { .. } => None,
            Self::Point { range, .. }
            | Self::Spot { range, .. }
            | Self::Rectangle { range, .. }
            | Self::Disk { range, .. } => Some(*range),
        }
    }
}

/// Ambient light term of the environment as a registered component.
///
/// Historically the ambient color lived only in the scene root (`ambient`).
/// It is now an ordinary component so the environment has one source of
/// truth (see `docs/adr/0002-environment-as-components.md`): legacy files are
/// materialized into a service entity on load and current-format saves never
/// write the root mirror.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, RegisterComponent)]
#[component(name = "Ambient")]
pub struct AmbientDesc {
    /// Linear RGB multiplier applied to the whole environment.
    pub color: [f32; 3],
}

impl Default for AmbientDesc {
    /// The legacy scene default (`0.10, 0.10, 0.15`): a runtime that never
    /// loaded an ambient component keeps the old look.
    fn default() -> Self {
        Self {
            color: DEFAULT_AMBIENT,
        }
    }
}

impl AmbientDesc {
    /// Ambient color as [`LinearRgb`].
    pub fn units(&self) -> LinearRgb {
        LinearRgb::new(self.color)
    }
}

/// Default ambient multiplier of a scene without an `Ambient` component.
pub const DEFAULT_AMBIENT: [f32; 3] = [0.10, 0.10, 0.15];

/// Environment of a scene read from its components (ADR 0002).
///
/// This is the single runtime view: the loader materializes legacy root
/// fields into components, so consumers no longer read `Scene::lights`,
/// `Scene::camera` or `Scene::ambient` directly.
#[derive(Debug, Clone, PartialEq)]
pub struct EnvironmentDesc {
    /// Ambient term (`Ambient` component, or the legacy default).
    pub ambient: AmbientDesc,
    /// `Light` components in entity order.
    pub lights: Vec<LightDesc>,
    /// Primary `Camera` component: the first marked active, else the first
    /// in entity order, else `None` when the scene carries no camera
    /// component. Further active cameras render too (#490), but the
    /// environment carries only the primary one.
    pub camera: Option<CameraDesc>,
}

impl Default for EnvironmentDesc {
    /// Empty lights, no camera component and the historical ambient
    /// default: the environment of a scene without any component.
    fn default() -> Self {
        Self {
            ambient: AmbientDesc::default(),
            lights: Vec::new(),
            camera: None,
        }
    }
}

/// Camera projection: perspective foreshortening or an orthographic
/// box (K0: 2D as degenerate 3D). The wire form is the variant name;
/// [`CameraProjection::Orthographic`] carries its half-height as a plain
/// `f32` in meters. Absent in older files — defaults to perspective.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub enum CameraProjection {
    /// Perspective foreshortening (`fov` applies).
    #[default]
    Perspective,
    /// Orthographic box: vertical half-extent in world units (`fov`
    /// is stored but ignored).
    Orthographic {
        /// Vertical half-extent of the view box in meters.
        #[serde(with = "crate::wire::meters")]
        half_height: Meters,
    },
}

impl CameraProjection {
    /// Wire predicate for `skip_serializing_if`: perspective is the default
    /// and stays absent on the wire, so perspective cameras serialize exactly
    /// like pre-`projection` payloads. Referenced by name from the serde
    /// attribute below, which static analysis cannot see as a call.
    #[allow(dead_code)]
    pub const fn is_perspective(&self) -> bool {
        matches!(self, Self::Perspective)
    }
}

/// Stable name of a camera output texture.
///
/// A camera with [`CameraTarget::Texture`] renders into the texture of this
/// name; a material image slot of [`MaterialImages`] referencing the same
/// name samples that texture. The name is the link that survives resizes and
/// scene round trips, so it must be non-empty (enforced on deserialize).
///
/// [`MaterialImages`]: crate::material_images::MaterialImages
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(transparent)]
pub struct RenderTextureId(String);

impl RenderTextureId {
    /// Named texture id, `None` for an empty name.
    pub fn new(name: impl Into<String>) -> Option<Self> {
        let name = name.into();
        (!name.is_empty()).then_some(Self(name))
    }

    /// The name as authored.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl<'de> Deserialize<'de> for RenderTextureId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let name = String::deserialize(deserializer)?;
        Self::new(name).ok_or_else(|| serde::de::Error::custom("render texture id is empty"))
    }
}

impl std::fmt::Display for RenderTextureId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Storage format of a camera output texture.
///
/// The camera image is the composited frame, so every variant holds
/// display-ready values; the format only picks the GPU storage precision and
/// transfer function. Materials sample all of them as linear color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum RenderTextureFormat {
    /// 8-bit sRGB color: the display-ready default.
    #[default]
    Rgba8UnormSrgb,
    /// 8-bit linear color, for data-like consumers.
    Rgba8Unorm,
    /// 16-bit float color: more precision for highlights.
    Rgba16Float,
}

/// Offscreen output of a camera: a named texture sized in pixels.
///
/// Deserialization rejects zero extents (a GPU texture needs a positive
/// size); the format defaults to [`RenderTextureFormat::Rgba8UnormSrgb`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CameraTextureDesc {
    /// Name shared with material image slots.
    pub id: RenderTextureId,
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// GPU storage format.
    pub format: RenderTextureFormat,
}

/// Wire form of [`CameraTextureDesc`] with the format defaulted.
#[derive(Deserialize)]
struct CameraTextureWire {
    id: RenderTextureId,
    width: u32,
    height: u32,
    #[serde(default)]
    format: RenderTextureFormat,
}

impl TryFrom<CameraTextureWire> for CameraTextureDesc {
    type Error = String;

    fn try_from(wire: CameraTextureWire) -> Result<Self, Self::Error> {
        if wire.width == 0 || wire.height == 0 {
            return Err("camera texture extent must be non-zero".into());
        }
        Ok(Self {
            id: wire.id,
            width: wire.width,
            height: wire.height,
            format: wire.format,
        })
    }
}

impl<'de> Deserialize<'de> for CameraTextureDesc {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        CameraTextureWire::deserialize(deserializer)?
            .try_into()
            .map_err(serde::de::Error::custom)
    }
}

impl CameraTextureDesc {
    /// Texture description of `id` at `width`×`height` with `format`, `None`
    /// for a zero extent.
    pub fn new(
        id: RenderTextureId,
        width: u32,
        height: u32,
        format: RenderTextureFormat,
    ) -> Option<Self> {
        (width > 0 && height > 0).then_some(Self {
            id,
            width,
            height,
            format,
        })
    }
}

/// Where a camera presents its image.
///
/// [`Window`](Self::Window) is the default and stays absent on the wire, so
/// every existing camera payload serializes exactly as before. The texture
/// variant is a struct variant on purpose: component payloads travel as JSON
/// values, and a newtype variant around a struct does not round-trip through
/// that representation.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(try_from = "CameraTargetWire")]
pub enum CameraTarget {
    /// The window (default).
    #[default]
    Window,
    /// An offscreen texture shared with materials by name.
    Texture {
        /// Name shared with material image slots.
        id: RenderTextureId,
        /// Width in pixels (non-zero).
        width: u32,
        /// Height in pixels (non-zero).
        height: u32,
        /// GPU storage format.
        #[serde(default)]
        format: RenderTextureFormat,
    },
}

/// Wire form of [`CameraTarget`]: deserialization validates the extent.
#[derive(Deserialize)]
enum CameraTargetWire {
    Window,
    Texture {
        id: RenderTextureId,
        width: u32,
        height: u32,
        #[serde(default)]
        format: RenderTextureFormat,
    },
}

impl TryFrom<CameraTargetWire> for CameraTarget {
    type Error = String;

    fn try_from(wire: CameraTargetWire) -> Result<Self, Self::Error> {
        match wire {
            CameraTargetWire::Window => Ok(Self::Window),
            CameraTargetWire::Texture {
                id,
                width,
                height,
                format,
            } => {
                if width == 0 || height == 0 {
                    return Err("camera texture extent must be non-zero".into());
                }
                Ok(Self::Texture {
                    id,
                    width,
                    height,
                    format,
                })
            }
        }
    }
}

impl CameraTarget {
    /// Wire predicate for `skip_serializing_if`: the window target is the
    /// default and stays absent.
    #[allow(dead_code)]
    pub fn is_window(&self) -> bool {
        matches!(self, Self::Window)
    }

    /// The offscreen texture description, `None` for the window target or a
    /// zero extent.
    pub fn texture(&self) -> Option<CameraTextureDesc> {
        match self {
            Self::Window => None,
            Self::Texture {
                id,
                width,
                height,
                format,
            } => CameraTextureDesc::new(id.clone(), *width, *height, *format),
        }
    }
}

/// Region of a window (or camera output) a camera draws into.
///
/// Authored either as fractions of the output ([`Self::Relative`], resolution
/// independent) or in physical pixels ([`Self::Pixels`]). The origin is the
/// top-left corner, like the wgpu viewport: a horizontal split screen is two
/// cameras at `(0, 0, 0.5, 1)` and `(0.5, 0, 0.5, 1)`. A camera without a
/// viewport draws over the whole output, so existing scenes are unchanged.
///
/// Deserialization rejects a non-finite or negative origin and a non-positive
/// extent; a region reaching past the output is clamped by
/// [`Self::resolve`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CameraViewport {
    /// Fractions of the output: every value in `0..=1` is meaningful,
    /// larger ones clamp at resolve time.
    Relative {
        /// Left edge, as a fraction of the output width.
        x: f32,
        /// Top edge, as a fraction of the output height.
        y: f32,
        /// Width, as a fraction of the output width.
        width: f32,
        /// Height, as a fraction of the output height.
        height: f32,
    },
    /// Physical pixels from the top-left corner.
    Pixels {
        /// Left edge in pixels.
        x: u32,
        /// Top edge in pixels.
        y: u32,
        /// Width in pixels (non-zero).
        width: u32,
        /// Height in pixels (non-zero).
        height: u32,
    },
}

/// Wire form of [`CameraViewport`]: deserialization validates it.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum CameraViewportWire {
    Relative {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    },
    Pixels {
        x: u32,
        y: u32,
        width: u32,
        height: u32,
    },
}

impl CameraViewport {
    /// A relative viewport, `None` unless every value is finite,
    /// non-negative and the extent is positive.
    pub fn relative(x: f32, y: f32, width: f32, height: f32) -> Option<Self> {
        let values = [x, y, width, height];
        let valid =
            values.iter().all(|v| v.is_finite() && *v >= 0.0) && width > 0.0 && height > 0.0;
        valid.then_some(Self::Relative {
            x,
            y,
            width,
            height,
        })
    }

    /// A pixel viewport, `None` for a zero extent.
    pub fn pixels(x: u32, y: u32, width: u32, height: u32) -> Option<Self> {
        (width > 0 && height > 0).then_some(Self::Pixels {
            x,
            y,
            width,
            height,
        })
    }

    /// Validated viewport of its wire form: one delegation per variant.
    fn checked(wire: CameraViewportWire) -> Option<Self> {
        match wire {
            CameraViewportWire::Relative {
                x,
                y,
                width,
                height,
            } => Self::relative(x, y, width, height),
            CameraViewportWire::Pixels {
                x,
                y,
                width,
                height,
            } => Self::pixels(x, y, width, height),
        }
    }

    /// Resolved pixel rectangle on an output of `size`, clamped into it,
    /// `None` when nothing of the region remains.
    pub fn resolve(self, size: (u32, u32)) -> Option<ViewportRect> {
        let (limit_x, limit_y) = size;
        if limit_x == 0 || limit_y == 0 {
            return None;
        }
        // Both spaces reduce to edges first; the rect is built once.
        let (x, y, width, height) = match self {
            Self::Relative {
                x,
                y,
                width,
                height,
            } => {
                let (x0, x1) = relative_span(x, width, limit_x);
                let (y0, y1) = relative_span(y, height, limit_y);
                (x0, y0, x1 - x0, y1 - y0)
            }
            Self::Pixels {
                x,
                y,
                width,
                height,
            } => {
                let x = x.min(limit_x);
                let y = y.min(limit_y);
                (x, y, width.min(limit_x - x), height.min(limit_y - y))
            }
        };
        (width > 0 && height > 0).then_some(ViewportRect {
            x,
            y,
            width,
            height,
        })
    }
}

/// Start and end pixel of one relative axis span, rounded and clamped.
fn relative_span(origin: f32, extent: f32, limit: u32) -> (u32, u32) {
    let limit_f = limit as f32;
    let start = (origin * limit_f).round().clamp(0.0, limit_f);
    let end = ((origin + extent) * limit_f).round().clamp(0.0, limit_f);
    (start as u32, end as u32)
}

impl<'de> Deserialize<'de> for CameraViewport {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::checked(CameraViewportWire::deserialize(deserializer)?).ok_or_else(|| {
            serde::de::Error::custom(
                "camera viewport needs a finite, non-negative origin and a positive extent",
            )
        })
    }
}

/// A camera viewport resolved to pixels: where on the output it draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ViewportRect {
    /// Left edge in pixels.
    pub x: u32,
    /// Top edge in pixels.
    pub y: u32,
    /// Width in pixels (non-zero).
    pub width: u32,
    /// Height in pixels (non-zero).
    pub height: u32,
}

impl ViewportRect {
    /// Width and height in pixels.
    pub fn size(self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// Width / height, `1.0` for a zero height (never produced by
    /// [`CameraViewport::resolve`], but the projection helper takes any
    /// rect).
    pub fn aspect(self) -> f32 {
        if self.height == 0 {
            1.0
        } else {
            self.width as f32 / self.height as f32
        }
    }
}

/// Number of object layers a [`CameraLayers`] mask covers (`RenderLayer`
/// stores four bits).
const CAMERA_LAYER_COUNT: u8 = 16;

/// Visibility mask of a camera: a camera draws an object whose
/// `RenderLayer` bit is set.
///
/// The bitset is the Bevy `RenderLayers` idea on the existing four-bit layer
/// range. Absent means every layer (all bits), which keeps pre-layer scenes
/// unchanged; a camera that must not see an object sets the mask without
/// that object's bit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CameraLayers(u16);

impl CameraLayers {
    /// Every layer.
    pub const ALL: Self = Self::from_mask(u16::MAX);

    /// Mask with the given bits.
    pub const fn from_mask(mask: u16) -> Self {
        Self(mask)
    }

    /// Raw bitmask.
    pub const fn mask(self) -> u16 {
        self.0
    }

    /// Whether layer `index` (`0..=15`) is in the mask.
    pub const fn sees(self, index: u8) -> bool {
        index < CAMERA_LAYER_COUNT && (self.0 & (1 << index)) != 0
    }

    /// Wire predicate for `skip_serializing_if`: the all-layers default
    /// stays absent.
    #[allow(dead_code)]
    pub fn is_all(&self) -> bool {
        *self == Self::ALL
    }
}

impl Default for CameraLayers {
    fn default() -> Self {
        Self::ALL
    }
}

/// Viewing camera described look-at style.
///
/// Vectors travel as `[f32; 3]`, `fov`/`near`/`far` as `f32`; the additive
/// `projection`, `output`, `layers`, `order` and `viewport` fields ride
/// alongside (absent in older payloads, which load as a perspective camera
/// into the window, seeing every layer, at order `0`, over the whole output).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, RegisterComponent)]
#[component(name = "Camera")]
pub struct CameraDesc {
    /// Eye position in world units.
    #[serde(with = "crate::wire::vec3")]
    pub position: Vec3,
    /// Point the camera looks at.
    #[serde(with = "crate::wire::vec3")]
    pub target: Vec3,
    /// Up direction, unit length (should not be parallel to the view
    /// direction; deserialization only re-normalizes without rejecting
    /// a parallel up).
    #[serde(with = "crate::wire::unit_vec3")]
    pub up: UnitVec3,
    /// Vertical field of view.
    #[serde(with = "crate::wire::degrees")]
    pub fov: Degrees,
    /// Near clip distance.
    #[serde(with = "crate::wire::meters")]
    pub near: Meters,
    /// Far clip distance.
    #[serde(with = "crate::wire::meters")]
    pub far: Meters,
    /// Projection: perspective foreshortening or an orthographic box.
    /// Absent in older files — defaults to [`CameraProjection::Perspective`].
    /// In [`CameraProjection::Orthographic`] mode `fov` is ignored.
    /// `Perspective` stays absent on the wire, so perspective cameras
    /// serialize exactly like pre-`projection` payloads.
    #[serde(default, skip_serializing_if = "CameraProjection::is_perspective")]
    pub projection: CameraProjection,
    /// Where the camera presents its image: the window (default) or a named
    /// offscreen texture a material can sample.
    #[serde(default, skip_serializing_if = "CameraTarget::is_window")]
    pub output: CameraTarget,
    /// Which object layers the camera draws. Absent means every layer.
    #[serde(default, skip_serializing_if = "CameraLayers::is_all")]
    pub layers: CameraLayers,
    /// Draw order among cameras; lower runs first. Cameras rendering into
    /// textures always run before the window camera in a host that shows
    /// both.
    #[serde(default, skip_serializing_if = "is_zero_order")]
    pub order: i32,
    /// Region of the output this camera draws into. Absent means the whole
    /// output, so every pre-viewport payload renders exactly as before.
    /// With several active window cameras each viewport is drawn in
    /// `order`, and a later camera never erases an earlier one outside its
    /// region.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub viewport: Option<CameraViewport>,
    /// Whether this is the active camera. A scene may carry several
    /// `Camera` components; every active one renders (the first active
    /// window camera is the interactive primary view). Absent means
    /// inactive (and older files never carry it).
    #[serde(default, skip_serializing_if = "is_inactive")]
    pub active: bool,
}

/// `skip_serializing_if` predicate for [`CameraDesc::order`].
#[allow(dead_code)]
fn is_zero_order(order: &i32) -> bool {
    *order == 0
}

/// `skip_serializing_if` predicate for [`CameraDesc::active`], referenced by
/// name from the serde attribute (static analysis cannot see that call).
#[allow(dead_code)]
fn is_inactive(active: &bool) -> bool {
    !active
}

/// Default camera eye height above the origin.
const DEFAULT_CAMERA_EYE_Y: f32 = 2.5;
/// Default camera distance along `+Z` from the origin.
const DEFAULT_CAMERA_EYE_Z: f32 = 9.0;
/// Default vertical field of view in degrees.
const DEFAULT_CAMERA_FOV: f32 = 60.0;
/// Default near clip in meters.
const DEFAULT_CAMERA_NEAR: f32 = 0.1;
/// Default far clip in meters.
const DEFAULT_CAMERA_FAR: f32 = 100.0;

impl Default for CameraDesc {
    /// The editor's starting view: eye above and in front of the origin,
    /// looking at it, perspective 60° FOV.
    fn default() -> Self {
        Self {
            position: Vec3::new(0.0, DEFAULT_CAMERA_EYE_Y, DEFAULT_CAMERA_EYE_Z),
            target: Vec3::ZERO,
            up: UnitVec3::Y,
            fov: Degrees::new(DEFAULT_CAMERA_FOV),
            near: Meters::new(DEFAULT_CAMERA_NEAR),
            far: Meters::new(DEFAULT_CAMERA_FAR),
            projection: CameraProjection::Perspective,
            output: CameraTarget::Window,
            layers: CameraLayers::ALL,
            order: 0,
            viewport: None,
            active: false,
        }
    }
}

impl CameraDesc {
    /// Shared look-at framing validation of [`Self::try_new_units`] and
    /// [`Self::try_orthographic_units`]: finite eye/target, a non-degenerate
    /// view offset, a finite non-zero `up` not parallel to the view, and
    /// `0 < near < far`. Pure validation over plain arrays (the up
    /// normalization lives in [`Self::checked_up`] lining up with
    /// [`LightDesc::checked_dir`]), so the checked constructors stay pure
    /// orchestration (IOSP). Returns the eye, target and validated raw up.
    fn validated_framing(
        position: [Meters; 3],
        target: [Meters; 3],
        up: [f32; 3],
        near: Meters,
        far: Meters,
    ) -> Option<(Vec3, Vec3, [f32; 3])> {
        let position = [position[0].get(), position[1].get(), position[2].get()];
        let target = [target[0].get(), target[1].get(), target[2].get()];
        if !position.iter().chain(target.iter()).all(|v| v.is_finite()) {
            return None;
        }
        if !near.is_finite() || near.get() <= 0.0 || !far.is_finite() || far.get() <= near.get() {
            return None;
        }
        if !up.iter().all(|v| v.is_finite()) {
            return None;
        }
        let view = [
            target[0] - position[0],
            target[1] - position[1],
            target[2] - position[2],
        ];
        let view_len2 = view[0] * view[0] + view[1] * view[1] + view[2] * view[2];
        let up_len2 = up[0] * up[0] + up[1] * up[1] + up[2] * up[2];
        if !view_len2.is_finite()
            || view_len2 < DEGENERATE_LEN2
            || !up_len2.is_finite()
            || up_len2 < DEGENERATE_LEN2
        {
            return None;
        }
        let dot = (view[0] * up[0] + view[1] * up[1] + view[2] * up[2]).abs()
            / (view_len2.sqrt() * up_len2.sqrt());
        if !dot.is_finite() || dot > CAMERA_UP_PARALLEL_DOT {
            return None;
        }
        Some((Vec3::from_array(position), Vec3::from_array(target), up))
    }

    /// Stable up normalization: the canonical re-normalization-cycle member,
    /// so `parse(serialize(camera)) == camera` for every constructed value
    /// (a single `v / |v|` can move an already-unit value by an ULP; see
    /// [`crate::wire::stable_unit_vec3`]). `None` for zero/non-finite input
    /// (already rejected by [`Self::validated_framing`] in practice).
    fn checked_up(up: [f32; 3]) -> Option<UnitVec3> {
        crate::wire::stable_unit_vec3(Vec3::from_array(up))
    }

    /// Validated vertical field of view: strictly inside `(0, 180)` degrees.
    fn validated_fov(fov: Degrees) -> Option<Degrees> {
        if !fov.is_finite() || fov.get() <= 0.0 || fov.get() >= FOV_OPEN_MAX_DEG {
            None
        } else {
            Some(fov)
        }
    }

    /// Validated orthographic half-height: finite and `> 0`.
    fn validated_half_height(half_height: Meters) -> Option<Meters> {
        if !half_height.is_finite() || half_height.get() <= 0.0 {
            None
        } else {
            Some(half_height)
        }
    }

    /// Checked camera: `None` unless the fov is strictly inside
    /// `(0, 180)` degrees, `near` is finite and `> 0`, `far > near`, all
    /// positions are finite, and `up` is finite, non-zero and not parallel
    /// to the view direction.
    pub fn try_new_units(
        position: [Meters; 3],
        target: [Meters; 3],
        up: [f32; 3],
        fov: Degrees,
        near: Meters,
        far: Meters,
    ) -> Option<Self> {
        let (position, target, up) = Self::validated_framing(position, target, up, near, far)?;
        let up = Self::checked_up(up)?;
        let fov = Self::validated_fov(fov)?;
        Some(Self {
            position,
            target,
            up,
            fov,
            near,
            far,
            projection: CameraProjection::Perspective,
            output: CameraTarget::Window,
            layers: CameraLayers::ALL,
            order: 0,
            viewport: None,
            active: false,
        })
    }

    /// Checked orthographic camera: `None` unless `half_height` is finite
    /// and `> 0`, plus all [`Self::try_new_units`] framing checks (finite
    /// eye/target, non-parallel `up`, `0 < near < far`). The stored `fov`
    /// is a valid placeholder and is ignored while the projection is
    /// orthographic.
    pub fn try_orthographic_units(
        position: [Meters; 3],
        target: [Meters; 3],
        up: [f32; 3],
        half_height: Meters,
        near: Meters,
        far: Meters,
    ) -> Option<Self> {
        let (position, target, up) = Self::validated_framing(position, target, up, near, far)?;
        let up = Self::checked_up(up)?;
        let half_height = Self::validated_half_height(half_height)?;
        Some(Self {
            position,
            target,
            up,
            fov: Degrees::new(ORTHO_PLACEHOLDER_FOV_DEG),
            near,
            far,
            projection: CameraProjection::Orthographic { half_height },
            output: CameraTarget::Window,
            layers: CameraLayers::ALL,
            order: 0,
            viewport: None,
            active: false,
        })
    }

    /// Vertical field of view in degrees.
    pub fn fov_units(&self) -> Degrees {
        self.fov
    }

    /// Near clip distance in meters.
    pub fn near_units(&self) -> Meters {
        self.near
    }

    /// Far clip distance in meters.
    pub fn far_units(&self) -> Meters {
        self.far
    }
}

/// On-disk shape of a scene. Formats 0 (bare four-field entities), 1 and 2
/// (id + components, the latter with the environment marker) deserialize
/// into this type; the `Scene` loader normalizes them so consumers see one
/// representation.
///
/// Named `Scene` on the wire: existing files start with `Scene(` (or a bare
/// tuple) and must keep parsing.
#[derive(Serialize, Deserialize)]
#[serde(rename = "Scene", deny_unknown_fields)]
struct SceneFile {
    #[serde(default)]
    format: u32,
    name: String,
    #[serde(default)]
    resources: Vec<ResourceDesc>,
    #[serde(default)]
    entities: Vec<EntityFile>,
    /// Legacy root lights. Format-2 saves omit them; a loaded file
    /// materializes them into `Light` components (ADR 0002).
    #[serde(default)]
    lights: Vec<LightDesc>,
    /// Legacy root camera. Optional since format 1 and omitted by format 2.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    camera: Option<CameraDesc>,
    /// Legacy root ambient term. Required in formats 0 and 1 (every file of
    /// those formats was written with it) and optional in format 2, where the
    /// `Ambient` component is the source of truth.
    #[serde(
        default,
        deserialize_with = "root_ambient",
        skip_serializing_if = "Option::is_none"
    )]
    ambient: Option<[f32; 3]>,
}

/// Reads the root `ambient` field in both historical shapes: the bare array
/// (`implicit_some` readers, every pre-ADR-0002 file) and the explicit
/// `Some(...)`/`None` wrapper (plain RON readers of `Scene`'s `Serialize`).
fn root_ambient<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<[f32; 3]>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Wire {
        Bare([f32; 3]),
        Wrapped(Option<[f32; 3]>),
    }
    Ok(match Wire::deserialize(deserializer)? {
        Wire::Bare(ambient) => Some(ambient),
        Wire::Wrapped(ambient) => ambient,
    })
}

/// `skip_serializing_if` predicate for the environment marker, referenced by
/// name from the serde attributes (static analysis cannot see that call).
#[allow(dead_code)]
fn is_false(value: &bool) -> bool {
    !*value
}

/// Borrowed on-disk view used by `Serialize`: no field is copied, the
/// component map is `Cow` (cloned only when a mirror entry must be added).
#[derive(Serialize)]
#[serde(rename = "Scene")]
struct SceneOut<'a> {
    format: u32,
    name: &'a str,
    #[serde(skip_serializing_if = "<[ResourceDesc]>::is_empty")]
    resources: &'a [ResourceDesc],
    entities: Vec<EntityOut<'a>>,
    /// Only written for legacy output: format 2 carries the environment as
    /// components (ADR 0002) and omits the root lists.
    #[serde(skip_serializing_if = "<[LightDesc]>::is_empty")]
    lights: &'a [LightDesc],
    #[serde(skip_serializing_if = "Option::is_none")]
    camera: Option<&'a CameraDesc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    ambient: Option<[f32; 3]>,
}

/// Display name written as the bare string (legacy output only).
struct DisplayName<'a>(Option<&'a str>);

/// `skip_serializing_if` predicate for [`DisplayName`].
fn is_absent_name(name: &DisplayName<'_>) -> bool {
    name.0.is_none()
}

impl Serialize for DisplayName<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self.0 {
            Some(name) => serializer.serialize_str(name),
            None => serializer.serialize_none(),
        }
    }
}

/// Borrowed on-disk view of one entity; legacy render fields are `Some`
/// only for format-0 output.
#[derive(Serialize)]
struct EntityOut<'a> {
    /// Only written for legacy output: the component formats keep the
    /// identity in the `Name` component alone (one place to rename by hand).
    /// Bare string, not `Some(...)`, so a plain RON deserializer can read it.
    #[serde(skip_serializing_if = "is_absent_name")]
    name: DisplayName<'a>,
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    parent: Option<&'a str>,
    #[serde(skip_serializing_if = "CanonicalComponents::is_empty")]
    components: CanonicalComponents<'a>,
    #[serde(skip_serializing_if = "Option::is_none")]
    instance: Option<&'a InstanceDesc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    attach: Option<&'a str>,
    /// Loader-owned environment marker (format 2 only; see
    /// [`EntityDesc::environment`]).
    #[serde(skip_serializing_if = "is_false")]
    environment: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    transform: Option<&'a TransformDesc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    mesh: Option<&'a MeshDesc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    material: Option<&'a MaterialDesc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    mesh_attributes: Option<&'a MeshAttributes>,
    #[serde(skip_serializing_if = "Option::is_none")]
    material_images: Option<&'a crate::material_images::MaterialImages>,
}

/// On-disk shape of one entity. Legacy render fields are optional here so a
/// component-format file can carry only the component map. Unknown fields
/// are rejected: a mistyped field must not silently load as a root.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct EntityFile {
    /// Display name. Empty is "absent": component formats fall back to the
    /// `Name` component, format 0 requires it. A plain string (not `Option`)
    /// so files also parse with a plain RON deserializer.
    #[serde(default)]
    name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    parent: Option<String>,
    /// Expanded instance member this entity is attached to (see
    /// [`EntityDesc::attach`]); restored after references are expanded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    attach: Option<String>,
    /// Loader-owned environment marker (format 2 only; see
    /// [`EntityDesc::environment`]).
    #[serde(default, skip_serializing_if = "is_false")]
    environment: bool,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    components: BTreeMap<String, JsonValue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    instance: Option<InstanceDesc>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    transform: Option<TransformDesc>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    mesh: Option<MeshDesc>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    material: Option<MaterialDesc>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    mesh_attributes: Option<MeshAttributes>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    material_images: Option<crate::material_images::MaterialImages>,
}

impl EntityFile {
    /// Display label for errors before ids are resolved.
    fn label(&self) -> String {
        self.id
            .clone()
            .or_else(|| (!self.name.is_empty()).then(|| self.name.clone()))
            .unwrap_or_else(|| "entity".to_owned())
    }

    /// Fields of the other format are rejected, not dropped on the next
    /// save (a legacy file would otherwise lose its component map).
    fn validate_format_fields(&self, format: u32) -> Result<(), SceneError> {
        let label = self.label();
        if format == SCENE_FORMAT_LEGACY {
            if self.id.is_some()
                || self.parent.is_some()
                || self.attach.is_some()
                || !self.components.is_empty()
                || self.instance.is_some()
                || self.environment
            {
                return Err(SceneError::InvalidEntity {
                    entity: label,
                    message: "legacy format cannot carry `id`/`parent`/`attach`/`components`/`instance`/`environment`; write the current format".to_owned(),
                });
            }
        } else if self.transform.is_some()
            || self.mesh.is_some()
            || self.material.is_some()
            || self.mesh_attributes.is_some()
            || self.material_images.is_some()
        {
            return Err(SceneError::InvalidEntity {
                entity: label,
                message: "component entities carry `components`, not the legacy render fields"
                    .to_owned(),
            });
        }
        if self.environment && format < SCENE_FORMAT_V2 {
            return Err(SceneError::InvalidEntity {
                entity: label,
                message: "`environment` is a format-2 marker; formats 0 and 1 keep the environment in the scene root"
                    .to_owned(),
            });
        }
        Ok(())
    }

    /// Display name: the `Name` component is canonical, the `name` field is
    /// the fallback (legacy always carries it, the empty string included).
    fn resolve_name(&self, legacy: bool, label: &str) -> Result<String, SceneError> {
        if let Some(component) =
            component_value::<String>(self.components.get("Name"), label, "Name")?
        {
            return Ok(component);
        }
        if legacy || !self.name.is_empty() {
            return Ok(self.name.clone());
        }
        Err(SceneError::InvalidEntity {
            entity: label.to_owned(),
            message: "entity needs a `name` or a `Name` component".to_owned(),
        })
    }

    /// Stable id: derived from the name in legacy format, required (and
    /// unique) in the component formats.
    fn resolve_id(
        &mut self,
        legacy: bool,
        name: &str,
        ids: &mut IdAllocator,
    ) -> Result<(), SceneError> {
        let label = self.label();
        let id = self.id.take();
        self.id = match (legacy, id) {
            (true, _) => Some(ids.derive(name)),
            (false, Some(id)) if !id.is_empty() => Some(ids.reserve(&id)?),
            (false, _) => {
                return Err(SceneError::InvalidEntity {
                    entity: label,
                    message: "component entity is missing a non-empty `id`".to_owned(),
                });
            }
        };
        Ok(())
    }

    /// Keeps the reserved environment prefix and the environment marker in
    /// agreement, so an authored id can never alias a service entity and a
    /// marked entity is never lost by the legacy projections.
    fn validate_environment_marker(&self) -> Result<(), SceneError> {
        let id = self.id.as_deref().unwrap_or_default();
        let reserved = id.starts_with(ENVIRONMENT_ENTITY_PREFIX);
        if self.environment && !reserved {
            return Err(SceneError::InvalidEntity {
                entity: id.to_owned(),
                message: format!(
                    "an environment entity needs the reserved `{ENVIRONMENT_ENTITY_PREFIX}` id prefix"
                ),
            });
        }
        if !self.environment && reserved {
            return Err(SceneError::InvalidEntity {
                entity: id.to_owned(),
                message: format!(
                    "entity id must not use the reserved `{ENVIRONMENT_ENTITY_PREFIX}` prefix (loader-owned environment); rename it"
                ),
            });
        }
        if !self.environment {
            return Ok(());
        }
        if self.parent.is_some() || self.attach.is_some() || self.instance.is_some() {
            return Err(SceneError::InvalidEntity {
                entity: id.to_owned(),
                message: "an environment entity is a root without instance/attach links".to_owned(),
            });
        }
        for component in [
            "Transform",
            "Mesh",
            "Material",
            "MeshAttributes",
            "MaterialImages",
        ] {
            if self.components.contains_key(component) {
                return Err(SceneError::InvalidEntity {
                    entity: id.to_owned(),
                    message: format!(
                        "an environment entity is not renderable, but carries `{component}`"
                    ),
                });
            }
        }
        Ok(())
    }

    /// Render view from either the legacy fields or the component map. The
    /// map is filled for format 0 so both formats normalize identically.
    fn normalize_render_view(
        &mut self,
        legacy: bool,
        name: &str,
        label: &str,
    ) -> Result<(TransformDesc, MeshDesc, MaterialDesc), SceneError> {
        if legacy {
            let transform = self
                .transform
                .take()
                .ok_or_else(|| SceneError::InvalidEntity {
                    entity: label.to_owned(),
                    message: "legacy entity is missing `transform`".to_owned(),
                })?;
            let mesh = self.mesh.take().ok_or_else(|| SceneError::InvalidEntity {
                entity: label.to_owned(),
                message: "legacy entity is missing `mesh`".to_owned(),
            })?;
            let material = self
                .material
                .take()
                .ok_or_else(|| SceneError::InvalidEntity {
                    entity: label.to_owned(),
                    message: "legacy entity is missing `material`".to_owned(),
                })?;
            for (component, value) in [
                ("Name", component_json(&name, label, "Name")?),
                ("Transform", component_json(&transform, label, "Transform")?),
                ("Mesh", component_json(&mesh, label, "Mesh")?),
                ("Material", component_json(&material, label, "Material")?),
            ] {
                self.components.insert(component.to_owned(), value);
            }
            return Ok((transform, mesh, material));
        }
        let transform = component_value(self.components.get("Transform"), label, "Transform")?
            .unwrap_or_default();
        let mesh = component_value(self.components.get("Mesh"), label, "Mesh")?.unwrap_or_default();
        let material = component_value(self.components.get("Material"), label, "Material")?
            .unwrap_or_default();
        if !self.components.contains_key("Name") {
            self.components
                .insert("Name".to_owned(), component_json(&name, label, "Name")?);
        }
        Ok((transform, mesh, material))
    }

    /// Optional attribute bundles: legacy fields or registry components.
    fn take_attributes(
        &mut self,
        legacy: bool,
        label: &str,
    ) -> Result<
        (
            Option<MeshAttributes>,
            Option<crate::material_images::MaterialImages>,
        ),
        SceneError,
    > {
        if legacy {
            return Ok((self.mesh_attributes.take(), self.material_images.take()));
        }
        Ok((
            component_value(
                self.components.get("MeshAttributes"),
                label,
                "MeshAttributes",
            )?,
            component_value(
                self.components.get("MaterialImages"),
                label,
                "MaterialImages",
            )?,
        ))
    }
}

/// Stable scene id derived from a display name: Unicode letters and digits
/// are lowercased and kept, `_` is kept, any other run becomes one `-`
/// (trimmed at the edges), empty names fall back to `entity`.
/// Uniqueness is the caller's job (`-2`, `-3`, ... suffixes).
///
/// The result follows the runtime's Unicode tables, so a Rust upgrade may
/// change an id derived from exotic scripts; ids already written in a file
/// are explicit and never re-derived.
pub fn scene_id_from_name(name: &str) -> String {
    let mut id = String::with_capacity(name.len());
    for c in name.chars() {
        if c.is_alphanumeric() {
            // Unicode letters survive (`Игрок` → `игрок`): the repo and its
            // scenes are not ASCII-only.
            id.extend(c.to_lowercase());
        } else if c == '_' {
            id.push('_');
        } else if !id.ends_with('-') {
            id.push('-');
        }
    }
    let id = id.trim_matches('-');
    if id.is_empty() {
        "entity".to_owned()
    } else {
        id.to_owned()
    }
}

/// Hands out unique scene ids.
///
/// The single allocation rule for the file loader, hierarchy validation and
/// the editor session: explicit ids are reserved first, then a name derives
/// `name`, `name-2`, `name-3`, …
#[derive(Debug, Clone, Default)]
pub struct IdAllocator {
    used: HashSet<String>,
    /// Next suffix per base, so k duplicates of one name cost O(k), not O(k²).
    next: HashMap<String, usize>,
}

impl IdAllocator {
    /// Empty allocator.
    pub fn new() -> Self {
        Self::default()
    }

    /// Allocator that already holds `ids` (e.g. the live session's).
    pub fn with_existing(ids: impl IntoIterator<Item = String>) -> Self {
        Self {
            used: ids.into_iter().collect(),
            next: HashMap::new(),
        }
    }

    /// Reserves an explicit id.
    ///
    /// # Errors
    ///
    /// [`SceneError::InvalidEntity`] for an empty or already taken id.
    pub fn reserve(&mut self, id: &str) -> Result<String, SceneError> {
        if id.is_empty() {
            return Err(SceneError::InvalidEntity {
                entity: "<empty>".to_owned(),
                message: "entity id must not be empty".to_owned(),
            });
        }
        // Reserved for expanded instance members (`container/node`), so an
        // authored id can never alias them.
        if id.contains('/') {
            return Err(SceneError::InvalidEntity {
                entity: id.to_owned(),
                message: "entity id must not contain '/' (reserved for instance members); rename it, e.g. 'npc-guard'"
                    .to_owned(),
            });
        }
        if !self.used.insert(id.to_owned()) {
            return Err(SceneError::InvalidEntity {
                entity: id.to_owned(),
                message: "duplicate entity id".to_owned(),
            });
        }
        Ok(id.to_owned())
    }

    /// Returns a unique id derived from `name` (never fails: empty names fall
    /// back to `entity`).
    pub fn derive(&mut self, name: &str) -> String {
        let base = scene_id_from_name(name);
        self.claim(&base)
    }

    /// Claims `base` verbatim (`base`, `base-2`, …).
    ///
    /// For ids the caller already sanitized: an instance member id like
    /// `container/node` must not be re-normalized. Suffixes resume from the
    /// last one handed out, so k duplicates of one base cost O(k).
    pub fn claim(&mut self, base: &str) -> String {
        let mut id = base.to_owned();
        if self.used.contains(&id) {
            let mut suffix = self.next.get(base).copied().unwrap_or(2);
            loop {
                id = format!("{base}-{suffix}");
                suffix += 1;
                if !self.used.contains(&id) {
                    break;
                }
            }
            self.next.insert(base.to_owned(), suffix);
        }
        self.used.insert(id.clone());
        id
    }
}

/// Stable id of every entity in order: explicit ids must be unique, missing
/// ones derive from the name (numeric suffix on collision). The single
/// resolution shared by hierarchy validation and the live loader.
fn resolve_ids(entities: &[EntityDesc]) -> Result<Vec<String>, SceneError> {
    let mut ids = IdAllocator::new();
    // Explicit ids first: a derived id must not steal a later authored one.
    for entity in entities {
        if let Some(id) = &entity.id {
            ids.reserve(id)?;
        }
    }
    Ok(entities
        .iter()
        .map(|entity| match &entity.id {
            Some(id) => id.clone(),
            None => ids.derive(&entity.name),
        })
        .collect())
}

fn component_json<T: Serialize>(
    value: &T,
    entity: &str,
    component: &str,
) -> Result<JsonValue, SceneError> {
    serde_json::to_value(value).map_err(|error| SceneError::InvalidEntity {
        entity: entity.to_owned(),
        message: format!("cannot encode component {component}: {error}"),
    })
}

fn component_value<T: serde::de::DeserializeOwned>(
    value: Option<&JsonValue>,
    entity: &str,
    component: &str,
) -> Result<Option<T>, SceneError> {
    value
        .map(|value| {
            serde_json::from_value(value.clone()).map_err(|error| SceneError::InvalidEntity {
                entity: entity.to_owned(),
                message: format!("invalid component {component}: {error}"),
            })
        })
        .transpose()
}

/// RON options for reading scenes.
///
/// `implicit_some` is enabled by default here so files without the
/// `#![enable(implicit_some)]` header (older saves) keep parsing; files
/// written by [`Scene::to_ron`] carry the header and parse with plain
/// `ron::from_str` too. Both forms accept optional fields bare
/// (`parent: "id"`) or the legacy `Some(...)` wrapper.
fn scene_ron_read_options() -> ron::Options {
    ron::Options::default().with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
}

/// Pretty config for writing scenes: enables `implicit_some` *explicitly* so
/// the serializer emits the `#![enable(implicit_some)]` header. The file then
/// documents its own extension instead of relying on the reader's options.
fn scene_ron_write_config() -> ron::ser::PrettyConfig {
    ron::ser::PrettyConfig::default().extensions(ron::extensions::Extensions::IMPLICIT_SOME)
}

impl Scene {
    /// Load a scene from a RON file. Syntax errors and format violations are
    /// typed; no partially loaded scene is ever returned.
    pub fn from_ron(ron_str: &str) -> Result<Self, SceneError> {
        let file: SceneFile = scene_ron_read_options().from_str(ron_str)?;
        Self::from_file(file)
    }

    /// Normalize an on-disk scene: assign stable ids, lift legacy fields into
    /// the component map, materialize the legacy root environment into
    /// components (ADR 0002) and validate every parent link.
    fn from_file(file: SceneFile) -> Result<Self, SceneError> {
        match file.format {
            SCENE_FORMAT_LEGACY | SCENE_FORMAT_V1 | SCENE_FORMAT_V2 => {}
            other => return Err(SceneError::UnsupportedFormat(other)),
        }
        let SceneFile {
            format,
            name,
            resources,
            entities: raw_entities,
            lights: root_lights,
            camera: root_camera,
            ambient: root_ambient,
        } = file;
        let mut entity_ids = IdAllocator::new();
        let mut entities = Vec::with_capacity(raw_entities.len());
        for raw in raw_entities {
            entities.push(EntityDesc::from_file(raw, format, &mut entity_ids)?);
        }
        let ids = resolve_ids(&entities)?;
        validate_parents(&entities, &ids)?;

        // The root camera is required by format 0 (old files always wrote
        // it) and optional since format 1. The ambient term was written by
        // every format-0/1 file and is optional only in format 2, where the
        // components are the source of truth (ADR 0002): a format-1 file
        // without it is truncated, not a new variant.
        let camera = match root_camera {
            Some(camera) => camera,
            None if format == SCENE_FORMAT_LEGACY => {
                return Err(SceneError::MissingField("camera"));
            }
            None => CameraDesc::default(),
        };
        let ambient = match root_ambient {
            Some(ambient) => ambient,
            None if format < SCENE_FORMAT_V2 => {
                return Err(SceneError::MissingField("ambient"));
            }
            None => DEFAULT_AMBIENT,
        };
        let mut scene = Self {
            name,
            entities,
            lights: root_lights,
            camera,
            ambient,
            format,
            resources,
        };
        // Legacy roots become ordinary components once; the normalized view
        // fields are then derived back from them (idempotent on reload).
        scene.materialize_environment()?;
        scene.sync_environment_view()?;
        // One normalization for both entry points (`from_ron` and the manual
        // `Deserialize`): equal material images share one pixel buffer.
        scene.share_material_images();
        Ok(scene)
    }

    /// Stable id of every entity in file order (see the shared resolution:
    /// explicit ids must be unique, missing ones derive from the name).
    ///
    /// # Errors
    ///
    /// [`SceneError::InvalidEntity`] on duplicate explicit ids.
    pub fn resolved_ids(&self) -> Result<Vec<String>, SceneError> {
        resolve_ids(&self.entities)
    }

    /// Validate ids and parent links of a programmatically built scene with
    /// the same rules as the loader (duplicate ids, dangling ids,
    /// self-parents and cycles).
    ///
    /// # Errors
    ///
    /// [`SceneError::InvalidEntity`] for the first violating entity.
    pub fn validate_hierarchy(&self) -> Result<(), SceneError> {
        let ids = self.resolved_ids()?;
        validate_parents(&self.entities, &ids)
    }

    /// Mark this scene as the current format so the next save writes the
    /// component map (and, since format 2, the environment entities instead
    /// of the root mirror). Ids and component payloads are already present
    /// after loading.
    pub fn promote_to_current(&mut self) {
        self.format = SCENE_FORMAT_CURRENT;
        // Seed with every explicit id first: a derived id must not steal a
        // later entity's authored id.
        let mut ids =
            IdAllocator::with_existing(self.entities.iter().filter_map(|entity| entity.id.clone()));
        for entity in &mut self.entities {
            if entity.id.is_none() {
                entity.id = Some(ids.derive(&entity.name));
            }
        }
    }

    /// Authored entities of the scene, in file order.
    ///
    /// Loader-owned environment entities are excluded; they are service
    /// state, not scene content, and every consumer that counts, renders or
    /// saves authored entities goes through this one filter. Read them with
    /// [`Self::environment_entities`].
    pub fn scene_entities(&self) -> impl Iterator<Item = &EntityDesc> + '_ {
        self.entities
            .iter()
            .filter(|entity| !entity.is_environment_entity())
    }

    /// Loader-owned environment entities, in file order.
    ///
    /// The separate half of [`Self::scene_entities`]: lights, cameras and
    /// ambient terms materialized from legacy roots or carried by a
    /// `/api/scene` snapshot.
    pub fn environment_entities(&self) -> impl Iterator<Item = &EntityDesc> + '_ {
        self.entities
            .iter()
            .filter(|entity| entity.is_environment_entity())
    }

    /// Number of authored entities (environment excluded).
    pub fn scene_entity_count(&self) -> usize {
        self.scene_entities().count()
    }

    /// Whether the scene carries loader-owned environment entities.
    pub fn has_environment_entities(&self) -> bool {
        self.environment_entities().next().is_some()
    }

    /// Drops the loader-owned environment entities (used when a prefab's
    /// environment must not leak into the instance that expands it).
    pub fn remove_environment_entities(&mut self) {
        self.entities
            .retain(|entity| !entity.is_environment_entity());
    }

    /// Format actually written: the current format when the scene was
    /// loaded/promoted as a component format or an entity carries data only
    /// the component formats can represent (ids, parents, instances or
    /// components beyond the canonical render set). Plain legacy scenes stay
    /// legacy so old fixtures round-trip byte-stably, and programmatic
    /// component scenes never lose their map.
    fn write_format(&self) -> u32 {
        if self.format >= SCENE_FORMAT_V1 || self.carries_v1_only_data() {
            SCENE_FORMAT_CURRENT
        } else {
            SCENE_FORMAT_LEGACY
        }
    }

    /// Whether any entity holds data the legacy entity shape cannot write.
    ///
    /// Loader-owned environment entities are skipped: a legacy scene
    /// materializes them in memory but still writes the root fields, so they
    /// must not force a component-format save.
    fn carries_v1_only_data(&self) -> bool {
        self.scene_entities().any(|entity| {
            entity.instance.is_some()
                || entity.attach.is_some()
                || entity.parent_id().is_some()
                || entity.components.keys().any(|name| {
                    !matches!(
                        name.as_str(),
                        "Name"
                            | "Transform"
                            | "Mesh"
                            | "Material"
                            | "MeshAttributes"
                            | "MaterialImages"
                    )
                })
        })
    }

    /// Whether writing as a component format would drop entities without ids.
    fn needs_id_normalization(&self) -> bool {
        self.write_format() != SCENE_FORMAT_LEGACY
            && self.entities.iter().any(|entity| entity.id.is_none())
    }

    /// Whether a root environment field is not represented by a component
    /// yet and would be lost by a component-format save (or a component-only load).
    pub fn needs_environment_materialization(&self) -> bool {
        let has = |component: &str| {
            self.entities
                .iter()
                .any(|entity| entity.components.contains_key(component))
        };
        (!self.lights.is_empty() && !has("Light"))
            || (self.camera != CameraDesc::default() && !has("Camera"))
            || (self.ambient != DEFAULT_AMBIENT && !has("Ambient"))
    }

    /// The scene normalized for writing: ids and environment components are
    /// materialized when the current format needs them. Borrowed when nothing changes.
    fn normalized_for_write(&self) -> Result<Cow<'_, Self>, SceneError> {
        let needs_ids = self.needs_id_normalization();
        let needs_environment =
            self.write_format() != SCENE_FORMAT_LEGACY && self.needs_environment_materialization();
        if !needs_ids && !needs_environment {
            return Ok(Cow::Borrowed(self));
        }
        let mut normalized = self.clone();
        if needs_ids {
            normalized.promote_to_current();
        }
        if needs_environment {
            normalized.materialize_environment()?;
        }
        Ok(Cow::Owned(normalized))
    }

    /// Borrowed on-disk view. A legacy scene stays legacy (so old fixtures
    /// round-trip byte-stably); every other scene is written as the current
    /// format, which keeps no root environment and persists the service
    /// entities with their marker instead (ADR 0002).
    fn out(&self) -> SceneOut<'_> {
        let format = self.write_format();
        let legacy = format == SCENE_FORMAT_LEGACY;
        SceneOut {
            format,
            name: &self.name,
            resources: &self.resources,
            entities: if legacy {
                self.scene_entities()
                    .map(|entity| entity.out(format))
                    .collect()
            } else {
                self.entities
                    .iter()
                    .map(|entity| entity.out(format))
                    .collect()
            },
            lights: if legacy { &self.lights } else { &[] },
            camera: legacy.then_some(&self.camera),
            ambient: legacy.then_some(self.ambient),
        }
    }

    /// Points equal material images at one pixel buffer.
    ///
    /// RON and JSON give every entity its own copy. Extraction compares those
    /// images every frame, so the copies are joined once here.
    pub fn share_material_images(&mut self) {
        let mut share = crate::material_images::ImageShare::default();
        for entity in &mut self.entities {
            if let Some(images) = &mut entity.material_images {
                images.share_with(&mut share);
            }
        }
    }

    /// Save scene to RON string (pretty, deterministic component order).
    ///
    /// # Errors
    ///
    /// [`SceneError::Serialize`] when the scene cannot be written as RON
    /// (unreachable for the plain data types used here, kept typed).
    pub fn to_ron(&self) -> Result<String, SceneError> {
        // An entity without an id and an unmaterialized root environment
        // cannot be read back in a component format: normalize them first (exactly
        // like `promote_to_current` / the loader) instead of writing a broken or
        // lossy file.
        let normalized = self.normalized_for_write()?;
        Ok(
            ron::Options::default()
                .to_string_pretty(&normalized.out(), scene_ron_write_config())?,
        )
    }

    /// Every `component` payload of the scene, in entity order.
    fn component_values<T: serde::de::DeserializeOwned>(
        &self,
        component: &str,
    ) -> Result<Vec<T>, SceneError> {
        let mut values = Vec::new();
        for entity in &self.entities {
            if let Some(value) = component_value::<T>(
                entity.components.get(component),
                entity_label(entity),
                component,
            )? {
                values.push(value);
            }
        }
        Ok(values)
    }

    /// Environment carried by the components (ADR 0002).
    ///
    /// The infallible view used by renderers. Degradation is per category:
    /// a malformed `Light` payload keeps the root lights but does not
    /// discard a valid camera or ambient term (and vice versa), each fallback
    /// is reported to stderr. Loaders validate strictly before a scene
    /// enters the world.
    ///
    /// Not for per-frame use: the component payloads are JSON and are parsed
    /// (and the lights cloned) on every call. Call it once per scene change
    /// and keep the result.
    pub fn environment(&self) -> EnvironmentDesc {
        let parts = EnvironmentParts::read(self);
        match parts {
            EnvironmentParts {
                lights: Ok(lights),
                cameras: Ok(cameras),
                ambients: Ok(ambients),
            } => EnvironmentDesc {
                ambient: select_ambient(&ambients).unwrap_or(AmbientDesc {
                    color: self.ambient,
                }),
                lights: if lights.is_empty() {
                    self.lights.clone()
                } else {
                    lights
                },
                camera: select_active_camera(&cameras),
            },
            parts => parts.lenient(self),
        }
    }

    /// Strict environment read: every `Light`/`Camera`/`Ambient` payload is
    /// parsed.
    ///
    /// Several active cameras are legitimate (#490: every one renders); the
    /// environment carries the primary one, chosen by
    /// [`select_active_camera`]. Duplicate `Ambient` components follow the
    /// live-session rule: the first is used and [`select_ambient`] reports
    /// the conflict.
    ///
    /// # Errors
    ///
    /// [`SceneError::InvalidEntity`] for a malformed payload.
    pub fn environment_checked(&self) -> Result<EnvironmentDesc, SceneError> {
        let parts = EnvironmentParts::read(self);
        let lights = parts.lights?;
        let cameras = parts.cameras?;
        let ambients = parts.ambients?;
        Ok(EnvironmentDesc {
            ambient: select_ambient(&ambients).unwrap_or(AmbientDesc {
                color: self.ambient,
            }),
            // No component at all: the root list is the compatibility input
            // of a programmatic or not-yet-materialized scene. As soon as one
            // component exists it is authoritative (a despawned light is not
            // resurrected from the root mirror).
            lights: if lights.is_empty() {
                self.lights.clone()
            } else {
                lights
            },
            camera: select_active_camera(&cameras),
        })
    }

    /// Active camera of the scene: the first marked `Camera` component,
    /// else the first in entity order, else `None` (then [`Self::camera`] is
    /// the legacy default).
    ///
    /// Same selection rule as the live editor session
    /// (`environment_from_store`), and not for per-frame use for the same
    /// reason as [`Self::environment`].
    pub fn active_camera(&self) -> Option<CameraDesc> {
        self.environment().camera
    }

    /// Camera the viewport should use: the active component when the scene
    /// has one, else the normalized root camera.
    ///
    /// Not for per-frame use: see [`Self::environment`].
    pub fn view_camera(&self) -> CameraDesc {
        self.active_camera().unwrap_or_else(|| self.camera.clone())
    }

    /// Materializes the legacy root environment (`lights`/`camera`/`ambient`)
    /// into ordinary entities carrying `Light`/`Camera`/`Ambient` components.
    ///
    /// Idempotent: a category that already has a component is left alone, so
    /// reloading a saved scene adds nothing. The generated ids use
    /// [`ENVIRONMENT_ENTITY_PREFIX`] and are claimed through the scene's
    /// [`IdAllocator`], so they are unique and deterministic.
    ///
    /// # Errors
    ///
    /// [`SceneError::InvalidEntity`] when the scene has duplicate ids, or a
    /// component payload cannot be encoded.
    pub fn materialize_environment(&mut self) -> Result<(), SceneError> {
        let mut ids = IdAllocator::with_existing(self.resolved_ids()?);
        let has = |entities: &[EntityDesc], component: &str| {
            entities
                .iter()
                .any(|entity| entity.components.contains_key(component))
        };
        let mut created = Vec::new();
        if has(&self.entities, "Light") {
            if !self.lights.is_empty() {
                eprintln!("scene: root `lights` ignored; Light components win");
            }
        } else {
            for (index, light) in self.lights.iter().enumerate() {
                let id = ids.claim(&format!("{ENVIRONMENT_ENTITY_PREFIX}-light-{index}"));
                created.push(environment_entity(
                    &id,
                    &format!("Light {index}"),
                    "Light",
                    component_json(light, &id, "Light")?,
                )?);
            }
        }
        let root_camera =
            self.format == SCENE_FORMAT_LEGACY || self.camera != CameraDesc::default();
        if has(&self.entities, "Camera") {
            if root_camera {
                eprintln!("scene: root `camera` ignored; the Camera component wins");
            }
        } else if root_camera {
            let id = ids.claim(&format!("{ENVIRONMENT_ENTITY_PREFIX}-camera"));
            created.push(environment_entity(
                &id,
                "Camera",
                "Camera",
                component_json(&self.camera, &id, "Camera")?,
            )?);
        }
        let root_ambient = self.format == SCENE_FORMAT_LEGACY || self.ambient != DEFAULT_AMBIENT;
        if !has(&self.entities, "Ambient") && root_ambient {
            let id = ids.claim(&format!("{ENVIRONMENT_ENTITY_PREFIX}-ambient"));
            created.push(environment_entity(
                &id,
                "Ambient",
                "Ambient",
                component_json(
                    &AmbientDesc {
                        color: self.ambient,
                    },
                    &id,
                    "Ambient",
                )?,
            )?);
        }
        self.entities.extend(created);
        Ok(())
    }

    /// Rewrites the normalized view fields from the components, so
    /// `lights`/`camera`/`ambient` always agree with what a current-format
    /// save would keep.
    fn sync_environment_view(&mut self) -> Result<(), SceneError> {
        let environment = self.environment_checked()?;
        self.lights = environment.lights;
        if let Some(camera) = environment.camera {
            self.camera = camera;
        }
        self.ambient = environment.ambient.color;
        Ok(())
    }
}

/// One loader-owned environment entity: `Name` plus the environment
/// component, nothing renderable.
fn environment_entity(
    id: &str,
    label: &str,
    component: &str,
    value: JsonValue,
) -> Result<EntityDesc, SceneError> {
    let name = format!("Environment {label}");
    let mut components = BTreeMap::new();
    components.insert("Name".to_owned(), component_json(&name, id, "Name")?);
    components.insert(component.to_owned(), value);
    Ok(EntityDesc {
        name,
        id: Some(id.to_owned()),
        components,
        environment: true,
        ..EntityDesc::default()
    })
}

/// The primary camera among the `Camera` components.
///
/// Several cameras are allowed and every active one renders (#490); this
/// returns the one that drives the interactive window view: the first marked
/// `active`, or the first in entity order when none is marked. This is the
/// one rule shared with the live editor session (`environment_from_store`),
/// so the file and the world never disagree.
pub fn select_active_camera(cameras: &[CameraDesc]) -> Option<CameraDesc> {
    cameras
        .iter()
        .find(|camera| camera.active)
        .or_else(|| cameras.first())
        .cloned()
}

/// The ambient term among the `Ambient` components.
///
/// `Ambient` is a singleton like the active camera: the first wins and a
/// duplicate is reported, never silently ignored.
pub fn select_ambient(ambients: &[AmbientDesc]) -> Option<AmbientDesc> {
    if ambients.len() > 1 {
        eprintln!(
            "scene: {} Ambient components; the first is used",
            ambients.len()
        );
    }
    ambients.first().copied()
}

/// Parsed environment components of one scene, one result per category so
/// a malformed payload degrades only its own category.
struct EnvironmentParts {
    lights: Result<Vec<LightDesc>, SceneError>,
    cameras: Result<Vec<CameraDesc>, SceneError>,
    ambients: Result<Vec<AmbientDesc>, SceneError>,
}

impl EnvironmentParts {
    fn read(scene: &Scene) -> Self {
        Self {
            lights: scene.component_values("Light"),
            cameras: scene.component_values("Camera"),
            ambients: scene.component_values("Ambient"),
        }
    }

    /// The root value of each category whose components did not parse.
    fn lenient(self, scene: &Scene) -> EnvironmentDesc {
        let lights = match self.lights {
            Ok(lights) if !lights.is_empty() => lights,
            Ok(_) => scene.lights.clone(),
            Err(error) => {
                eprintln!("scene: {error}; keeping the root lights");
                scene.lights.clone()
            }
        };
        let ambient = match self.ambients {
            Ok(ambients) => select_ambient(&ambients).unwrap_or(AmbientDesc {
                color: scene.ambient,
            }),
            Err(error) => {
                eprintln!("scene: {error}; keeping the root ambient");
                AmbientDesc {
                    color: scene.ambient,
                }
            }
        };
        let camera = match self.cameras {
            Ok(cameras) => select_active_camera(&cameras)
                .or_else(|| (scene.camera != CameraDesc::default()).then(|| scene.camera.clone())),
            Err(error) => {
                eprintln!("scene: {error}; keeping the root camera");
                (scene.camera != CameraDesc::default()).then(|| scene.camera.clone())
            }
        };
        EnvironmentDesc {
            ambient,
            lights,
            camera,
        }
    }
}

/// Display label for error messages: the stable id, or the name before ids
/// are resolved.
fn entity_label(entity: &EntityDesc) -> &str {
    entity.id.as_deref().unwrap_or(&entity.name)
}

/// Reject dangling parents, self-parents and cycles against the resolved id
/// table (`ids[i]` belongs to `entities[i]`), before any link reaches the
/// live world.
///
/// Each parent chain is walked once (memoized coloring): a file is external
/// input and a deep chain must stay linear.
fn validate_parents(entities: &[EntityDesc], ids: &[String]) -> Result<(), SceneError> {
    let parents: BTreeMap<&str, Option<&str>> = entities
        .iter()
        .zip(ids)
        .map(|(entity, id)| (id.as_str(), entity.parent_id()))
        .collect();
    // 1 = on the current chain, 2 = finished.
    let mut state: HashMap<&str, u8> = HashMap::with_capacity(parents.len());
    for id in ids {
        // Self-parent is checked once, up front: inside the walk it would
        // mislabel any cycle that returns to the chain start (A→B→A).
        if parents.get(id.as_str()) == Some(&Some(id.as_str())) {
            return Err(SceneError::InvalidEntity {
                entity: id.clone(),
                message: "entity is its own parent".to_owned(),
            });
        }
        let mut chain = Vec::new();
        let mut current = Some(id.as_str());
        // Entity whose parent field names `node`: the dangling error must
        // point at it, not at the start of the chain.
        let mut claimant = id.as_str();
        while let Some(node) = current {
            match state.get(node).copied() {
                Some(2) => break,
                Some(_) => {
                    // Name a cycle member, not the chain start: for
                    // A → B → C → B the problem is B/C, not A.
                    return Err(SceneError::InvalidEntity {
                        entity: node.to_owned(),
                        message: format!("parent cycle through '{node}'"),
                    });
                }
                None => {}
            }
            state.insert(node, 1);
            chain.push(node);
            let Some(parent) = parents.get(node) else {
                return Err(SceneError::InvalidEntity {
                    entity: claimant.to_owned(),
                    message: format!("dangling parent '{node}'"),
                });
            };
            claimant = node;
            current = *parent;
        }
        for node in chain {
            state.insert(node, 2);
        }
    }
    Ok(())
}

impl EntityDesc {
    /// Normalize one on-disk entity. Format 0 supplies the four legacy
    /// fields; the component formats supply the component map.
    fn from_file(
        mut raw: EntityFile,
        format: u32,
        ids: &mut IdAllocator,
    ) -> Result<Self, SceneError> {
        let legacy = format == SCENE_FORMAT_LEGACY;
        raw.validate_format_fields(format)?;
        let label = raw.label();
        let name = raw.resolve_name(legacy, &label)?;
        raw.resolve_id(legacy, &name, ids)?;
        raw.validate_environment_marker()?;
        let (transform, mesh, material) = raw.normalize_render_view(legacy, &name, &label)?;
        let (mesh_attributes, material_images) = raw.take_attributes(legacy, &label)?;
        Ok(Self {
            name,
            transform,
            mesh,
            material,
            mesh_attributes,
            material_images,
            id: raw.id.take(),
            parent: raw.parent.take().filter(|id| !id.is_empty()),
            components: std::mem::take(&mut raw.components),
            instance: raw.instance.take(),
            attach: raw.attach.take().filter(|id| !id.is_empty()),
            environment: raw.environment,
        })
    }

    /// Borrowed on-disk view of the normalized entity.
    ///
    /// In a component format the component map is the contract, but the
    /// public normalized view (`transform`/`mesh`/`material`, …) is what a
    /// caller edits after loading, so an existing entry is rewritten from it;
    /// a non-default view with no entry is written too. Defaults are never
    /// materialized: an absent component keeps its load-time default. The
    /// map is borrowed unless a write is actually needed.
    fn out(&self, format: u32) -> EntityOut<'_> {
        let legacy = format == SCENE_FORMAT_LEGACY;
        let mut components = if legacy {
            Cow::Owned(BTreeMap::new())
        } else {
            Cow::Borrowed(&self.components)
        };
        if !legacy {
            // Component formats have no `name` field: the `Name` component
            // is the identity and is always present, even when empty.
            write_view(&mut components, "Name", &self.name, |_| true);
            // Environment entities carry only their environment component:
            // the normalized render view defaults must not be materialized
            // into them (they are not renderable).
            if !self.is_environment_entity() {
                write_view(&mut components, "Transform", &self.transform, |t| {
                    t != &TransformDesc::IDENTITY
                });
                write_view(&mut components, "Mesh", &self.mesh, |m| {
                    m != &MeshDesc::default()
                });
                write_view(&mut components, "Material", &self.material, |m| {
                    m != &MaterialDesc::default()
                });
                if let Some(attributes) = &self.mesh_attributes {
                    write_view(&mut components, "MeshAttributes", attributes, |_| true);
                }
                if let Some(images) = &self.material_images {
                    write_view(&mut components, "MaterialImages", images, |_| true);
                }
            }
        }
        EntityOut {
            name: DisplayName(legacy.then_some(self.name.as_str())),
            id: if legacy { None } else { self.id.as_deref() },
            parent: self.parent_id(),
            attach: self.attach.as_deref().filter(|id| !id.is_empty()),
            environment: !legacy && self.environment,
            components: CanonicalComponents(components),
            instance: self.instance.as_ref(),
            transform: legacy.then_some(&self.transform),
            mesh: legacy.then_some(&self.mesh),
            material: legacy.then_some(&self.material),
            mesh_attributes: if legacy {
                self.mesh_attributes.as_ref()
            } else {
                None
            },
            material_images: if legacy {
                self.material_images.as_ref()
            } else {
                None
            },
        }
    }
}

/// Writes the normalized view of `name` into the component map: an existing
/// entry is rewritten only when the view **changed semantically** (the
/// public field is what a caller edits, authored bytes are kept otherwise),
/// and a non-default value is inserted when absent. Defaults are never
/// materialized unless the component already exists. The map is cloned on
/// the first actual write only; serialization failures are impossible for
/// plain data, so a failed write just leaves the map unchanged.
fn write_view<T>(
    components: &mut Cow<'_, BTreeMap<String, JsonValue>>,
    name: &str,
    value: &T,
    keep: impl Fn(&T) -> bool,
) where
    T: Serialize + serde::de::DeserializeOwned + PartialEq,
{
    let present = components.get(name);
    // Semantically unchanged: keep the authored bytes (explicit defaults,
    // number spelling), only a real view edit rewrites the entry.
    if let Some(existing) = present
        && serde_json::from_value::<T>(existing.clone()).is_ok_and(|typed| &typed == value)
    {
        return;
    }
    if present.is_none() && !keep(value) {
        return;
    }
    match serde_json::to_value(value) {
        Ok(json) => {
            components.to_mut().insert(name.to_owned(), json);
        }
        // Impossible for the plain data types registered here; never fail
        // silently if it happens.
        Err(error) => eprintln!("scene: component '{name}' does not serialize: {error}"),
    }
}

/// Component map written with canonical `f32` decimals ([`CanonicalJson`]).
struct CanonicalComponents<'a>(Cow<'a, BTreeMap<String, JsonValue>>);

impl CanonicalComponents<'_> {
    /// `skip_serializing_if` predicate.
    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl Serialize for CanonicalComponents<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (name, value) in self.0.iter() {
            map.serialize_entry(name, &CanonicalJson(value))?;
        }
        map.end()
    }
}

/// JSON value whose float numbers write as the shortest decimal that still
/// round-trips through `f32`.
///
/// Component values are engine `f32` data stored in `serde_json::Value`,
/// whose numbers are `f64`: a naive cast writes `0.800000011920929` into the
/// scene file. The canonical form keeps diffs readable and parses back to
/// the same `f32`. Integers are untouched.
struct CanonicalJson<'a>(&'a JsonValue);

impl Serialize for CanonicalJson<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::{SerializeMap, SerializeSeq};
        match self.0 {
            JsonValue::Number(number) if number.is_f64() => {
                let value = number.as_f64().unwrap_or_default();
                let narrowed = value as f32;
                // Only numbers that are exactly an `f32` are canonicalized:
                // a genuine `f64` payload keeps full precision.
                if narrowed.is_finite()
                    && f64::from(narrowed) == value
                    && let Ok(shortest) = narrowed.to_string().parse::<f64>()
                {
                    return serializer.serialize_f64(shortest);
                }
                number.serialize(serializer)
            }
            JsonValue::Array(items) => {
                let mut seq = serializer.serialize_seq(Some(items.len()))?;
                for item in items {
                    seq.serialize_element(&CanonicalJson(item))?;
                }
                seq.end()
            }
            JsonValue::Object(map) => {
                let mut out = serializer.serialize_map(Some(map.len()))?;
                for (key, value) in map {
                    out.serialize_entry(key, &CanonicalJson(value))?;
                }
                out.end()
            }
            other => other.serialize(serializer),
        }
    }
}

impl Serialize for Scene {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let normalized = self
            .normalized_for_write()
            .map_err(serde::ser::Error::custom)?;
        normalized.out().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Scene {
    /// # Parsing
    ///
    /// Saved files write optional fields bare (`parent: "x"`), which relies
    /// on RON's `implicit_some` extension: the supported entry point is
    /// [`Scene::from_ron`]. A plain `ron::from_str` only accepts the
    /// explicit `Some(...)` form (see `docs/scene-format.md`).
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let file = SceneFile::deserialize(deserializer)?;
        Self::from_file(file).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One entity per material variant, one directional light.
    const FULL_SCENE_RON: &str = r#"
Scene(
    name: "test",
    entities: [
        (
            name: "dielectric",
            transform: (
                translation: (1.0, 2.0, 3.0),
                rotation: (0.0, 0.0, 0.0, 1.0),
                scale: (1.0, 1.0, 1.0),
            ),
            mesh: Sphere(radius: 2.0, segments: 16, rings: 8),
            material: Dielectric(base_color: (0.5, 0.5, 0.5), roughness: 0.9),
        ),
        (
            name: "metal",
            transform: (
                translation: (0.0, 0.0, 0.0),
                rotation: (0.0, 0.7071, 0.0, 0.7071),
                scale: (2.0, 2.0, 2.0),
            ),
            mesh: Sphere(radius: 1.0, segments: 32, rings: 24),
            material: Metal(base_color: (0.9, 0.7, 0.1), roughness: 0.2),
        ),
        (
            name: "coat",
            transform: (
                translation: (-1.0, 0.0, 0.0),
                rotation: (0.0, 0.0, 0.0, 1.0),
                scale: (1.0, 1.0, 1.0),
            ),
            mesh: Sphere(radius: 0.5, segments: 8, rings: 4),
            material: Coat(base_color: (1.0, 1.0, 1.0), coat_weight: 1.0, coat_roughness: 0.1),
        ),
    ],
    lights: [
        Directional(direction: (1.0, 1.0, 1.0), intensity: 0.6, color: (1.0, 1.0, 1.0)),
    ],
    camera: (
        position: (0.0, 2.5, 9.0),
        target: (0.0, 0.0, 0.0),
        up: (0.0, 1.0, 0.0),
        fov: 60.0,
        near: 0.1,
        far: 100.0,
    ),
    ambient: (0.1, 0.1, 0.15),
)
"#;

    /// The "Empty Project" template offered by the editor welcome flow must
    /// stay loadable by `load_scene` (see `assets/templates/empty.ron`).
    #[test]
    fn empty_project_template_parses() {
        let scene = Scene::from_ron(include_str!("../../../assets/templates/empty.ron"))
            .expect("empty project template");
        assert_eq!(scene.name, "untitled");
        // One authored entity plus the materialized environment: one light,
        // the camera and the ambient term.
        assert_eq!(scene.entities.len(), 4);
        assert_eq!(scene.lights.len(), 1);
    }

    #[test]
    fn parses_all_material_variants() {
        let scene = Scene::from_ron(FULL_SCENE_RON).expect("valid scene");
        assert_eq!(scene.name, "test");
        // Three authored entities plus one light, camera and ambient entity.
        assert_eq!(scene.entities.len(), 6);
        assert_eq!(scene.lights.len(), 1);

        match &scene.entities[0].material {
            MaterialDesc::Dielectric {
                base_color,
                roughness,
                emission,
                ..
            } => {
                assert_eq!(*base_color, [0.5, 0.5, 0.5]);
                assert_eq!(roughness.get(), 0.9);
                // Old RON without `emission` defaults to no emission.
                assert_eq!(*emission, [0.0, 0.0, 0.0]);
            }
            other => panic!("expected Dielectric, got {other:?}"),
        }
        assert!(matches!(
            scene.entities[1].material,
            MaterialDesc::Metal { .. }
        ));
        match &scene.entities[2].material {
            MaterialDesc::Coat {
                coat_weight,
                coat_roughness,
                ..
            } => {
                assert_eq!(coat_weight.get(), 1.0);
                assert_eq!(coat_roughness.get(), 0.1);
            }
            other => panic!("expected Coat, got {other:?}"),
        }

        match &scene.entities[0].mesh {
            MeshDesc::Sphere {
                radius,
                segments,
                rings,
            } => {
                assert_eq!(radius.get(), 2.0);
                assert_eq!(*segments, 16);
                assert_eq!(*rings, 8);
            }
            // New variants must extend this assertion, not break it: old
            // files stay Sphere-only.
            other => panic!("expected Sphere, got {other:?}"),
        }
        assert_eq!(
            scene.entities[0].transform.translation.to_array(),
            [1.0, 2.0, 3.0]
        );
        assert_eq!(
            scene.entities[0].transform.rotation_array(),
            [0.0, 0.0, 0.0, 1.0]
        );

        match &scene.lights[0] {
            LightDesc::Directional {
                direction,
                intensity,
                color,
                ..
            } => {
                // `(1, 1, 1)` on the wire is normalized on load.
                let n = 1.0 / 3.0_f32.sqrt();
                assert!(direction.get().abs_diff_eq(Vec3::splat(n), 1e-6));
                assert_eq!(*intensity, 0.6);
                assert_eq!(*color, [1.0, 1.0, 1.0]);
            }
            _ => panic!("expected the directional test light"),
        }
        assert_eq!(scene.camera.fov.get(), 60.0);
        assert_eq!(scene.camera.near.get(), 0.1);
        assert_eq!(scene.camera.far.get(), 100.0);
        assert_eq!(scene.ambient, [0.1, 0.1, 0.15]);
    }

    #[test]
    fn ron_round_trip_is_stable() {
        let scene = Scene::from_ron(FULL_SCENE_RON).expect("valid scene");
        let serialized = scene.to_ron().expect("serialize");
        let reparsed = Scene::from_ron(&serialized).expect("re-parse");
        let reserialized = reparsed.to_ron().expect("re-serialize");
        assert_eq!(serialized, reserialized);
    }

    #[test]
    fn quad_and_unlit_round_trip() {
        // Typed constructors, explicit parameters, no builders.
        let mesh = MeshDesc::try_quad_units([Meters::new(2.0), Meters::new(1.0)])
            .expect("positive quad size");
        let material = MaterialDesc::unlit_units(LinearRgb::new([0.2, 0.4, 0.8]));
        match &mesh {
            MeshDesc::Quad { size } => {
                assert_eq!(size.map(PositiveF32::get), [2.0, 1.0]);
            }
            other => panic!("expected Quad, got {other:?}"),
        }
        match &material {
            MaterialDesc::Unlit { color } => assert_eq!(*color, [0.2, 0.4, 0.8]),
            other => panic!("expected Unlit, got {other:?}"),
        }
        assert_eq!(material.base_color_units().as_array(), [0.2, 0.4, 0.8]);
        assert_eq!(material.metallic_units().get(), 0.0);
        assert_eq!(material.roughness_units().get(), 0.0);
        assert_eq!(material.ior_units(), None);
        let mesh_ron = ron::ser::to_string(&mesh).expect("serialize quad");
        let material_ron = ron::ser::to_string(&material).expect("serialize unlit");
        let mesh_back: MeshDesc = ron::de::from_str(&mesh_ron).expect("re-parse quad");
        let material_back: MaterialDesc = ron::de::from_str(&material_ron).expect("re-parse unlit");
        match mesh_back {
            MeshDesc::Quad { size } => assert_eq!(size.map(PositiveF32::get), [2.0, 1.0]),
            other => panic!("quad round-trip broke the variant: {other:?}"),
        }
        assert_eq!(material_back, material);
        // Degenerate sizes are rejected, like the plane constructor.
        assert!(MeshDesc::try_quad_units([Meters::new(0.0), Meters::new(1.0)]).is_none());
        assert!(MeshDesc::try_quad_units([Meters::new(1.0), Meters::new(-2.0)]).is_none());
        // Old scenes without the new variants load exactly as before:
        // every entity keeps its Sphere mesh and original preset — no
        // Quad mesh and no Unlit material may appear from legacy RON.
        let old = Scene::from_ron(FULL_SCENE_RON).expect("old scene");
        assert_eq!(old.entities.len(), 6);
        assert!(
            old.entities
                .iter()
                .all(|e| matches!(e.mesh, MeshDesc::Sphere { .. })),
            "legacy scene must stay Sphere-only"
        );
        assert!(
            matches!(old.entities[0].material, MaterialDesc::Dielectric { .. }),
            "entity 0 keeps its Dielectric preset"
        );
        assert!(
            matches!(old.entities[1].material, MaterialDesc::Metal { .. }),
            "entity 1 keeps its Metal preset"
        );
        assert!(
            matches!(old.entities[2].material, MaterialDesc::Coat { .. }),
            "entity 2 keeps its Coat preset"
        );
    }

    #[test]
    fn rejects_malformed_ron() {
        assert!(Scene::from_ron("Scene(name: 42)").is_err());
        assert!(Scene::from_ron("not a scene at all").is_err());
        // Unknown material variant.
        assert!(
            Scene::from_ron(&FULL_SCENE_RON.replace("Dielectric(base_color", "Crystal(base_color"))
                .is_err()
        );
    }

    #[test]
    fn rejects_missing_fields() {
        // `ambient` is missing.
        let broken = FULL_SCENE_RON.replace("    ambient: (0.1, 0.1, 0.15),\n", "");
        assert!(Scene::from_ron(&broken).is_err());
    }

    #[test]
    fn metallic_defaults_from_the_preset_and_round_trips() {
        // `FULL_SCENE_RON` predates `metallic`. The preset supplies it:
        // Metal → 1, every other variant → 0.
        let scene = Scene::from_ron(FULL_SCENE_RON).expect("old ron");
        assert_eq!(default_metal_metallic().get(), 1.0);
        assert_eq!(scene.entities[0].material.metallic_units().get(), 0.0);
        assert_eq!(
            scene.entities[1].material.metallic_units().get(),
            default_metal_metallic().get()
        );
        assert_eq!(scene.entities[2].material.metallic_units().get(), 0.0);

        let explicit = FULL_SCENE_RON.replace(
            "Dielectric(base_color: (0.5, 0.5, 0.5), roughness: 0.9)",
            "Dielectric(base_color: (0.5, 0.5, 0.5), roughness: 0.9, metallic: 0.3)",
        );
        let parsed = Scene::from_ron(&explicit).expect("partial metal");
        assert!((parsed.entities[0].material.metallic_units().get() - 0.3).abs() < f32::EPSILON);
        let serialized = parsed.to_ron().expect("serialize");
        let again = Scene::from_ron(&serialized).expect("re-parse");
        assert_eq!(parsed.entities[0].material, again.entities[0].material);
        assert_eq!(serialized, again.to_ron().expect("re-serialize"));

        // An explicit factor on Metal overrides the preset default of 1.
        let metal = FULL_SCENE_RON.replace(
            "Metal(base_color: (0.9, 0.7, 0.1), roughness: 0.2)",
            "Metal(base_color: (0.9, 0.7, 0.1), roughness: 0.2, metallic: 0.3)",
        );
        let metal_scene = Scene::from_ron(&metal).expect("metal factor");
        assert!(
            (metal_scene.entities[1].material.metallic_units().get() - 0.3).abs() < f32::EPSILON
        );

        let matte = Scene::from_ron(&FULL_SCENE_RON.replace(
            "Dielectric(base_color: (0.5, 0.5, 0.5), roughness: 0.9)",
            "Matte(base_color: (0.2, 0.4, 0.6), roughness: 0.7)",
        ))
        .expect("old matte");
        assert_eq!(matte.entities[0].material.metallic_units().get(), 0.0);

        let glass = Scene::from_ron(&FULL_SCENE_RON.replace(
            "Dielectric(base_color: (0.5, 0.5, 0.5), roughness: 0.9)",
            "Glass(base_color: (0.9, 0.95, 1.0), roughness: 0.05)",
        ))
        .expect("old glass");
        assert_eq!(glass.entities[0].material.metallic_units().get(), 0.0);
    }

    #[test]
    fn emission_defaults_to_off_for_old_ron() {
        // `FULL_SCENE_RON` predates `emission`: all three variants must
        // deserialize with zero emission (additive schema change).
        let scene = Scene::from_ron(FULL_SCENE_RON).expect("valid scene");
        for entity in &scene.entities {
            let emission = match &entity.material {
                MaterialDesc::Dielectric { emission, .. }
                | MaterialDesc::Metal { emission, .. }
                | MaterialDesc::Coat { emission, .. } => *emission,
                MaterialDesc::Unlit { color } => *color,
                MaterialDesc::Matte { .. } | MaterialDesc::Glass { .. } => [0.0, 0.0, 0.0],
            };
            assert_eq!(emission, [0.0, 0.0, 0.0]);
        }
    }

    #[test]
    fn emission_and_matte_round_trip() {
        let scene = Scene::from_ron(FULL_SCENE_RON).expect("valid scene");
        let with_new = scene.to_ron().expect("serialize").replacen(
            "emission: (0.0, 0.0, 0.0)",
            "emission: (2.0, 1.0, 0.5)",
            1,
        );
        let parsed = Scene::from_ron(&with_new).expect("emission parses");
        assert!(matches!(
            parsed.entities[0].material,
            MaterialDesc::Dielectric {
                emission: [2.0, 1.0, 0.5],
                ..
            }
        ));

        let matte_ron = FULL_SCENE_RON.replace(
            "Dielectric(base_color: (0.5, 0.5, 0.5), roughness: 0.9)",
            "Matte(base_color: (0.2, 0.4, 0.6), roughness: 0.7)",
        );
        let matte = Scene::from_ron(&matte_ron).expect("matte parses");
        assert!(matches!(
                    matte.entities[0].material,
                    MaterialDesc::Matte {
                        base_color: [0.2, 0.4, 0.6],
                        roughness,
                        ..
        } if (roughness.get() - 0.7).abs() < f32::EPSILON
                ));
        let reserialized = matte.to_ron().expect("serialize");
        let reparsed = Scene::from_ron(&reserialized).expect("re-parse");
        assert_eq!(reserialized, reparsed.to_ron().expect("re-serialize"));
    }

    #[test]
    fn glass_defaults_ior_and_round_trips() {
        // `ior` absent → 1.5 (additive schema change, same as `emission`).
        let without_ior = FULL_SCENE_RON.replace(
            "Dielectric(base_color: (0.5, 0.5, 0.5), roughness: 0.9)",
            "Glass(base_color: (0.9, 0.95, 1.0), roughness: 0.05)",
        );
        let scene = Scene::from_ron(&without_ior).expect("glass parses");
        assert!(matches!(
                    scene.entities[0].material,
                    MaterialDesc::Glass {
                        base_color: [0.9, 0.95, 1.0],
                        roughness,
                        ior,
                        ..
        } if (roughness.get() - 0.05).abs() < f32::EPSILON
                        && (ior.get() - 1.5).abs() < f32::EPSILON
                ));

        let with_ior = FULL_SCENE_RON.replace(
            "Dielectric(base_color: (0.5, 0.5, 0.5), roughness: 0.9)",
            "Glass(base_color: (0.9, 0.95, 1.0), roughness: 0.05, ior: 1.33)",
        );
        let explicit = Scene::from_ron(&with_ior).expect("glass ior parses");
        assert!(matches!(
            explicit.entities[0].material,
            MaterialDesc::Glass { ior, .. } if (ior.get() - 1.33).abs() < f32::EPSILON
        ));
        let serialized = explicit.to_ron().expect("serialize");
        let reparsed = Scene::from_ron(&serialized).expect("re-parse");
        assert_eq!(serialized, reparsed.to_ron().expect("re-serialize"));
    }

    #[test]
    fn demo_asset_parses() {
        // Keeps the shipped demo scene in sync with the schema.
        let scene = Scene::from_ron(include_str!("../../../assets/scene.ron")).expect("demo scene");
        assert_eq!(scene.name, "demo");
        // Five authored entities plus two lights, camera and ambient.
        assert_eq!(scene.entities.len(), 9);
        assert_eq!(scene.lights.len(), 2);
        assert_eq!(scene.camera.fov.get(), 60.0);
    }

    /// Shipped scene files (the wire contract under test).
    const SHIPPED_RON: [(&str, &str); 3] = [
        ("scene.ron", include_str!("../../../assets/scene.ron")),
        (
            "demo_scene.ron",
            include_str!("../../../assets/demo_scene.ron"),
        ),
        (
            "render_to_texture.ron",
            include_str!("../../../assets/render_to_texture.ron"),
        ),
    ];

    /// Legacy, untyped mirror of the pre-typing descriptors: the exact
    /// serde shape the RON files and the editor/WASM JSON protocol used.
    mod legacy {
        use serde::{Deserialize, Serialize};

        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
        pub struct Transform {
            pub translation: [f32; 3],
            pub rotation: [f32; 4],
            pub scale: [f32; 3],
        }

        /// Only the typed parts of a scene; other fields are ignored.
        #[derive(Debug, Clone, Deserialize)]
        pub struct Scene {
            pub lights: Vec<Light>,
            #[allow(dead_code)]
            pub camera: Camera,
        }

        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
        pub struct Camera {
            pub position: [f32; 3],
            pub target: [f32; 3],
            pub up: [f32; 3],
            pub fov: f32,
            pub near: f32,
            pub far: f32,
        }

        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
        pub enum Light {
            Directional {
                direction: [f32; 3],
                intensity: f32,
                color: [f32; 3],
                #[serde(default)]
                shadow: bool,
            },
            Point {
                position: [f32; 3],
                intensity: f32,
                color: [f32; 3],
                range: f32,
                #[serde(default)]
                shadow: bool,
            },
            Spot {
                position: [f32; 3],
                direction: [f32; 3],
                intensity: f32,
                color: [f32; 3],
                range: f32,
                inner_angle: f32,
                outer_angle: f32,
                #[serde(default)]
                shadow: bool,
            },
        }
    }

    fn unit(v: [f32; 3]) -> [f32; 3] {
        Vec3::from_array(v).normalize().to_array()
    }

    #[test]
    fn shipped_ron_round_trips_equivalently_and_stably() {
        for (name, text) in SHIPPED_RON {
            let scene = Scene::from_ron(text).unwrap_or_else(|e| panic!("{name}: {e}"));
            let first = scene.to_ron().expect("serialize");
            let reparsed = Scene::from_ron(&first).expect("re-parse");
            // Idempotent after the first (normalizing) load: byte-identical.
            assert_eq!(first, reparsed.to_ron().expect("re-serialize"), "{name}");
            // Equivalent to the source: same entities/transforms/camera;
            // directions equal up to normalization.
            assert_eq!(reparsed.entities.len(), scene.entities.len());
            for (a, b) in scene.entities.iter().zip(&reparsed.entities) {
                assert_eq!(a.transform, b.transform, "{name}: {}", a.name);
            }
            assert_eq!(scene.camera, reparsed.camera, "{name}");
            // The typed re-serialization reads back through the legacy
            // untyped mirror (shape unchanged) with matching values.
            let legacy: Vec<legacy::Light> = reparsed
                .lights
                .iter()
                .map(|light| {
                    ron::de::from_str(&ron::ser::to_string(light).expect("ser")).expect("legacy")
                })
                .collect();
            let source: Vec<legacy::Light> = scene_lights_legacy(text);
            assert_eq!(legacy.len(), source.len());
            for (typed, raw) in legacy.iter().zip(&source) {
                match (typed, raw) {
                    (
                        legacy::Light::Directional { direction: a, .. },
                        legacy::Light::Directional { direction: b, .. },
                    ) => {
                        let (a, b) = (Vec3::from_array(*a), Vec3::from_array(unit(*b)));
                        assert!(a.abs_diff_eq(b, 1e-6), "{name}: {a} vs {b}");
                    }
                    other => panic!("{name}: unexpected light pair {other:?}"),
                }
            }
        }
    }

    /// Lights of a shipped file parsed through the legacy mirror.
    fn scene_lights_legacy(text: &str) -> Vec<legacy::Light> {
        let scene: legacy::Scene = ron::de::from_str(text).expect("legacy mirror parses");
        scene.lights
    }

    #[test]
    fn typed_wire_shape_matches_legacy_in_ron_and_json() {
        let transform = TransformDesc {
            translation: Vec3::new(1.0, -2.5, 3.0),
            rotation: UnitQuat::normalize(Quat::from_xyzw(0.0, 0.6, 0.0, 0.8)).expect("unit"),
            scale: Vec3::new(2.0, 2.0, 0.5),
        };
        let legacy_transform = legacy::Transform {
            translation: [1.0, -2.5, 3.0],
            rotation: transform.rotation_array(),
            scale: [2.0, 2.0, 0.5],
        };
        assert_eq!(
            ron::ser::to_string(&transform).expect("ron"),
            ron::ser::to_string(&legacy_transform).expect("ron")
        );
        assert_eq!(
            serde_json::to_string(&transform).expect("json"),
            serde_json::to_string(&legacy_transform).expect("json")
        );
        // Rotation stays (x, y, z, w) on the wire.
        assert!(
            serde_json::to_string(&transform)
                .expect("json")
                .contains("\"rotation\":[0.0,0.6,0.0,0.8]")
        );

        let camera = CameraDesc {
            position: Vec3::new(0.0, 2.5, 9.0),
            target: Vec3::ZERO,
            up: UnitVec3::Y,
            fov: Degrees::new(60.0),
            near: Meters::new(0.1),
            far: Meters::new(100.0),
            projection: CameraProjection::Perspective,
            ..CameraDesc::default()
        };
        let legacy_camera = legacy::Camera {
            position: [0.0, 2.5, 9.0],
            target: [0.0, 0.0, 0.0],
            up: [0.0, 1.0, 0.0],
            fov: 60.0,
            near: 0.1,
            far: 100.0,
        };
        assert_eq!(
            serde_json::to_string(&camera).expect("json"),
            serde_json::to_string(&legacy_camera).expect("json")
        );
        assert_eq!(
            ron::ser::to_string(&camera).expect("ron"),
            ron::ser::to_string(&legacy_camera).expect("ron")
        );

        let spot = LightDesc::spot_units(
            [Meters::new(1.0), Meters::new(4.0), Meters::new(0.0)],
            [0.0, -1.0, 0.0],
            8.0,
            LinearRgb::WHITE,
            Meters::new(12.0),
            Degrees::new(15.0),
            Degrees::new(30.0),
            ShadowCast::Enabled,
        )
        .expect("valid spot");
        let legacy_spot = legacy::Light::Spot {
            position: [1.0, 4.0, 0.0],
            direction: [0.0, -1.0, 0.0],
            intensity: 8.0,
            color: [1.0, 1.0, 1.0],
            range: 12.0,
            inner_angle: 15.0,
            outer_angle: 30.0,
            shadow: true,
        };
        assert_eq!(
            serde_json::to_string(&spot).expect("json"),
            serde_json::to_string(&legacy_spot).expect("json")
        );
        let point = LightDesc::point_units(
            [Meters::new(0.0), Meters::new(3.0), Meters::new(0.0)],
            5.0,
            LinearRgb::WHITE,
            Meters::new(10.0),
            ShadowCast::Disabled,
        )
        .expect("valid point");
        let legacy_point = legacy::Light::Point {
            position: [0.0, 3.0, 0.0],
            intensity: 5.0,
            color: [1.0, 1.0, 1.0],
            range: 10.0,
            shadow: false,
        };
        assert_eq!(
            ron::ser::to_string(&point).expect("ron"),
            ron::ser::to_string(&legacy_point).expect("ron")
        );
        // Legacy JSON reads back into the typed descriptor.
        let parsed: LightDesc =
            serde_json::from_str(&serde_json::to_string(&legacy_spot).expect("json"))
                .expect("legacy JSON parses");
        assert_eq!(
            serde_json::to_string(&parsed).expect("json"),
            serde_json::to_string(&legacy_spot).expect("json")
        );
    }

    #[test]
    fn non_unit_rotation_and_direction_are_normalized_on_load() {
        let ron = FULL_SCENE_RON
            .replace(
                "rotation: (0.0, 0.0, 0.0, 1.0),\n                scale: (1.0, 1.0, 1.0),\n            ),\n            mesh: Sphere(radius: 2.0",
                "rotation: (0.0, 0.0, 0.0, 2.0),\n                scale: (1.0, 1.0, 1.0),\n            ),\n            mesh: Sphere(radius: 2.0",
            )
            .replace("up: (0.0, 1.0, 0.0)", "up: (0.0, 3.0, 0.0)");
        assert_ne!(ron, FULL_SCENE_RON, "fixture replacement applied");
        let scene = Scene::from_ron(&ron).expect("non-unit values normalize");
        assert_eq!(
            scene.entities[0].transform.rotation_array(),
            [0.0, 0.0, 0.0, 1.0]
        );
        assert_eq!(scene.camera.up, UnitVec3::Y);
        // The 0.7071 hand-typed quaternion is accepted and normalized.
        let q = scene.entities[1].transform.rotation.get();
        assert!((q.length() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn degenerate_rotation_and_direction_are_parse_errors() {
        let zero_quat = FULL_SCENE_RON.replacen(
            "rotation: (0.0, 0.0, 0.0, 1.0)",
            "rotation: (0.0, 0.0, 0.0, 0.0)",
            1,
        );
        let error = Scene::from_ron(&zero_quat).expect_err("zero quaternion rejected");
        assert!(error.to_string().contains("rotation"), "{error}");

        let zero_dir =
            FULL_SCENE_RON.replace("direction: (1.0, 1.0, 1.0)", "direction: (0.0, 0.0, 0.0)");
        let error = Scene::from_ron(&zero_dir).expect_err("zero direction rejected");
        assert!(error.to_string().contains("direction"), "{error}");

        let zero_up = FULL_SCENE_RON.replace("up: (0.0, 1.0, 0.0)", "up: (0.0, 0.0, 0.0)");
        assert!(Scene::from_ron(&zero_up).is_err(), "zero up rejected");

        // Same policy over JSON (editor/WASM protocol).
        let json = r#"{"translation":[0,0,0],"rotation":[0,0,0,0],"scale":[1,1,1]}"#;
        assert!(serde_json::from_str::<TransformDesc>(json).is_err());
        let json = r#"{"translation":[0,0,0],"rotation":[0,0,0,3],"scale":[1,1,1]}"#;
        let t: TransformDesc = serde_json::from_str(json).expect("normalized");
        assert_eq!(t.rotation, UnitQuat::IDENTITY);
    }

    #[test]
    fn transform_from_arrays_normalizes_or_falls_back_to_identity() {
        let t = TransformDesc::from_arrays([1.0, 2.0, 3.0], [0.0, 0.0, 0.0, 0.0], [1.0; 3]);
        assert_eq!(t.rotation, UnitQuat::IDENTITY);
        assert_eq!(t.translation, Vec3::new(1.0, 2.0, 3.0));
        let t = TransformDesc::from_arrays([0.0; 3], [0.0, 0.0, 2.0, 0.0], [1.0; 3]);
        assert_eq!(t.rotation_array(), [0.0, 0.0, 1.0, 0.0]);
        assert_eq!(TransformDesc::default(), TransformDesc::IDENTITY);
    }

    #[test]
    fn procedural_variants_parse_and_round_trip() {
        let ron = FULL_SCENE_RON
            .replace(
                "mesh: Sphere(radius: 2.0, segments: 16, rings: 8),",
                "mesh: Box(size: (2.0, 4.0, 6.0)),",
            )
            .replace(
                "mesh: Sphere(radius: 1.0, segments: 32, rings: 24),",
                "mesh: Plane(size: (3.0, 5.0)),",
            )
            .replace(
                "mesh: Sphere(radius: 0.5, segments: 8, rings: 4),",
                "mesh: Cylinder(radius: 1.5, height: 7.0, radial_segments: 12),",
            );
        let scene = Scene::from_ron(&ron).expect("procedural variants parse");
        assert!(matches!(
            scene.entities[0].mesh,
            MeshDesc::Box { size } if size.map(PositiveF32::get) == [2.0, 4.0, 6.0]
        ));
        assert!(matches!(
            scene.entities[1].mesh,
            MeshDesc::Plane { size } if size.map(PositiveF32::get) == [3.0, 5.0]
        ));
        assert!(matches!(
            scene.entities[2].mesh,
            MeshDesc::Cylinder {
                radius,
                height,
                radial_segments,
            } if radius.get() == 1.5 && height.get() == 7.0 && radial_segments == 12
        ));
        let serialized = scene.to_ron().expect("serialize");
        let reparsed = Scene::from_ron(&serialized).expect("re-parse");
        let reserialized = reparsed.to_ron().expect("re-serialize");
        assert_eq!(serialized, reserialized);
    }

    #[test]
    fn as_custom_returns_none_for_procedurals() {
        let variants = [
            MeshDesc::Sphere {
                radius: PositiveF32::expect_valid(1.0),
                segments: 16,
                rings: 8,
            },
            MeshDesc::Box {
                size: [
                    PositiveF32::expect_valid(1.0),
                    PositiveF32::expect_valid(2.0),
                    PositiveF32::expect_valid(3.0),
                ],
            },
            MeshDesc::Plane {
                size: [
                    PositiveF32::expect_valid(1.0),
                    PositiveF32::expect_valid(2.0),
                ],
            },
            MeshDesc::Cylinder {
                radius: PositiveF32::expect_valid(1.0),
                height: PositiveF32::expect_valid(2.0),
                radial_segments: 8,
            },
        ];
        for mesh in &variants {
            assert!(mesh.as_custom().is_none(), "procedural: {mesh:?}");
        }
        let custom = MeshDesc::Custom {
            positions: vec![[0.0, 0.0, 0.0]],
            indices: vec![0, 0, 0],
        };
        let (positions, indices) = custom.as_custom().expect("custom borrows soup");
        assert_eq!(positions.len(), 1);
        assert_eq!(indices.len(), 3);
    }

    #[test]
    fn try_custom_validates_triples_and_range() {
        let positions = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        let valid = MeshDesc::try_custom(positions.clone(), vec![0, 1, 2]).expect("triple builds");
        let tris = valid.as_triangles().expect("typed view");
        assert_eq!(tris, vec![Triangle::from_raw([0, 1, 2])]);
        assert_eq!(tris[0].as_u32(), [0, 1, 2]);
        assert_eq!(tris[0].index(1), TriIndex::from_raw(1));
        assert!(MeshDesc::try_custom(positions.clone(), vec![0, 1]).is_none());
        assert!(MeshDesc::try_custom(positions, vec![0, 1, 9]).is_none());
        assert!(
            MeshDesc::Sphere {
                radius: PositiveF32::expect_valid(1.0),
                segments: 16,
                rings: 8,
            }
            .as_triangles()
            .is_none()
        );
    }

    #[test]
    fn checked_dir_normalizes_or_rejects() {
        assert_eq!(LightDesc::checked_dir([2.0, 0.0, 0.0]), Some(UnitVec3::X));
        assert!(LightDesc::checked_dir([0.0, 0.0, 0.0]).is_none());
        assert!(LightDesc::checked_dir([f32::NAN, 0.0, 0.0]).is_none());
        assert!(LightDesc::checked_dir([f32::INFINITY, 0.0, 0.0]).is_none());
    }

    #[test]
    fn checked_intensity_accepts_finite_non_negative() {
        assert_eq!(LightDesc::checked_intensity(2.5), Some(2.5));
        assert_eq!(LightDesc::checked_intensity(0.0), Some(0.0));
        assert!(LightDesc::checked_intensity(-1.0).is_none());
        assert!(LightDesc::checked_intensity(f32::NAN).is_none());
        assert!(LightDesc::checked_intensity(f32::INFINITY).is_none());
    }

    #[test]
    fn glass_ior_defaults_to_crown() {
        assert_eq!(default_glass_ior().get(), 1.5);
    }

    #[test]
    fn camera_unnormalized_up_round_trips_in_json_and_ron() {
        // Regression test: the constructors must store the stable normal
        // (see `checked_up`), so a serialize/parse cycle is bit-exact. A
        // plain `v / |v|` differs in the last bit for these inputs, which
        // made every load/save cycle rewrite the camera.
        for up in [[0.0, 1.0, 1.0], [1.0, 1.0, 0.0], [0.1, 1.0, 0.0]] {
            let eye = [Meters::new(0.0), Meters::new(2.5), Meters::new(9.0)];
            let at = [Meters::new(0.0), Meters::new(0.0), Meters::new(0.0)];
            let perspective = CameraDesc::try_new_units(
                eye,
                at,
                up,
                Degrees::new(60.0),
                Meters::new(0.1),
                Meters::new(100.0),
            )
            .expect("valid perspective camera");
            let ortho = CameraDesc::try_orthographic_units(
                eye,
                at,
                up,
                Meters::new(2.0),
                Meters::new(0.1),
                Meters::new(100.0),
            )
            .expect("valid orthographic camera");
            for camera in [&perspective, &ortho] {
                for text in [
                    serde_json::to_string(camera).expect("json"),
                    ron::ser::to_string(camera).expect("ron"),
                ] {
                    let back: CameraDesc = if text.starts_with('{') {
                        serde_json::from_str(&text).expect("json round-trip")
                    } else {
                        ron::de::from_str(&text).expect("ron round-trip")
                    };
                    assert_eq!(back, *camera, "round-trip for up {up:?}: {text}");
                }
            }
        }
    }

    #[test]
    fn camera_without_projection_loads_as_perspective() {
        // `FULL_SCENE_RON` and the shipped scenes predate `projection`.
        let scene = Scene::from_ron(FULL_SCENE_RON).expect("old ron");
        assert_eq!(scene.camera.projection, CameraProjection::Perspective);
        let json = r#"{"position":[0,2.5,9],"target":[0,0,0],"up":[0,1,0],
            "fov":60.0,"near":0.1,"far":100.0}"#;
        let camera: CameraDesc = serde_json::from_str(json).expect("old json");
        assert_eq!(camera.projection, CameraProjection::Perspective);
        // The wire predicate backs `skip_serializing_if`: only perspective
        // stays absent on the wire.
        assert!(CameraProjection::Perspective.is_perspective());
        assert!(
            !CameraProjection::Orthographic {
                half_height: Meters::new(2.0)
            }
            .is_perspective()
        );
    }

    #[test]
    fn orthographic_camera_round_trips_in_ron_and_json() {
        let camera = CameraDesc::try_orthographic_units(
            [Meters::new(0.0), Meters::new(2.5), Meters::new(9.0)],
            [Meters::new(0.0), Meters::new(0.0), Meters::new(0.0)],
            [0.0, 1.0, 0.0],
            Meters::new(2.0),
            Meters::new(0.1),
            Meters::new(100.0),
        )
        .expect("valid ortho camera");
        assert!(matches!(
            camera.projection,
            CameraProjection::Orthographic { half_height }
                if half_height == Meters::new(2.0)
        ));
        for text in [
            ron::ser::to_string(&camera).expect("ron"),
            serde_json::to_string(&camera).expect("json"),
        ] {
            let back: CameraDesc = if text.starts_with('{') {
                serde_json::from_str(&text).expect("json round-trip")
            } else {
                ron::de::from_str(&text).expect("ron round-trip")
            };
            assert_eq!(back, camera);
        }
        // The half-height travels as a plain `f32` in meters.
        let json = serde_json::to_string(&camera).expect("json");
        assert!(
            json.contains("\"half_height\":2.0"),
            "unexpected ortho wire form: {json}"
        );
    }

    #[test]
    fn camera_output_layers_and_order_round_trip_and_stay_absent_by_default() {
        let camera = CameraDesc {
            output: CameraTarget::Texture {
                id: RenderTextureId::new("screen").expect("name"),
                width: 256,
                height: 128,
                format: RenderTextureFormat::Rgba16Float,
            },
            layers: CameraLayers::from_mask(0b101),
            order: -1,
            ..CameraDesc::default()
        };
        for text in [
            ron::ser::to_string(&camera).expect("ron"),
            serde_json::to_string(&camera).expect("json"),
        ] {
            let back: CameraDesc = if text.starts_with('{') {
                serde_json::from_str(&text).expect("json round-trip")
            } else {
                ron::de::from_str(&text).expect("ron round-trip")
            };
            assert_eq!(back, camera, "{text}");
        }
        // The window default keeps every pre-feature payload's shape.
        let plain = ron::ser::to_string(&CameraDesc::default()).expect("ron");
        for field in ["output", "layers", "order"] {
            assert!(!plain.contains(field), "{field} leaked into {plain}");
        }
        assert!(CameraTarget::default().is_window());
        assert!(CameraLayers::default().is_all());
        assert!(CameraLayers::default().sees(0) && CameraLayers::default().sees(15));
        assert!(!CameraLayers::from_mask(0b1).sees(1));
        // A zero extent is rejected at deserialize time, and an empty name
        // is not a valid texture id.
        assert!(
            ron::de::from_str::<CameraTextureDesc>(r#"(id: "x", width: 0, height: 4)"#).is_err()
        );
        assert!(ron::de::from_str::<RenderTextureId>(r#""""#).is_err());
        assert!(
            ron::de::from_str::<CameraTarget>(r#"Texture(id: "x", width: 0, height: 4)"#).is_err(),
            "the camera target validates its extent too"
        );
        assert!(
            serde_json::from_str::<CameraTarget>(r#"{"Texture":{"id":"x","width":4,"height":0}}"#)
                .is_err()
        );
    }

    #[test]
    fn camera_viewport_round_trips_and_stays_absent_by_default() {
        let split = CameraDesc {
            viewport: Some(CameraViewport::relative(0.0, 0.0, 0.5, 1.0).expect("valid")),
            active: true,
            order: -1,
            ..CameraDesc::default()
        };
        for text in [
            ron::ser::to_string(&split).expect("ron"),
            serde_json::to_string(&split).expect("json"),
        ] {
            let back: CameraDesc = if text.starts_with('{') {
                serde_json::from_str(&text).expect("json round-trip")
            } else {
                ron::de::from_str(&text).expect("ron round-trip")
            };
            assert_eq!(back, split, "{text}");
        }

        // Invalid wire forms are rejected at deserialize time; a relative
        // viewport is the snake_case enum form in both RON and JSON.
        assert!(
            ron::de::from_str::<CameraViewport>(
                r#"relative(x: 0.0, y: 0.0, width: 0.5, height: 1.0)"#
            )
            .is_ok()
        );
        for bad in [
            r#"{"relative":{"x":0.0,"y":0.0,"width":0.0,"height":1.0}}"#,
            r#"{"relative":{"x":-0.5,"y":0.0,"width":0.5,"height":1.0}}"#,
            r#"{"pixels":{"x":0,"y":0,"width":10,"height":0}}"#,
        ] {
            assert!(
                serde_json::from_str::<CameraViewport>(bad).is_err(),
                "{bad} must be rejected"
            );
        }
        assert!(CameraViewport::relative(f32::NAN, 0.0, 0.5, 1.0).is_none());
        assert_eq!(CameraViewport::pixels(0, 0, 0, 10), None, "zero extent");

        // The default camera keeps its pre-viewport wire shape.
        let plain = ron::ser::to_string(&CameraDesc::default()).expect("ron");
        assert!(!plain.contains("viewport"), "viewport leaked into {plain}");
    }

    #[test]
    fn camera_viewport_resolves_halves_and_corners() {
        // Halves of a 1280x720 window tile it exactly.
        let left = CameraViewport::relative(0.0, 0.0, 0.5, 1.0)
            .expect("valid")
            .resolve((1280, 720))
            .expect("resolves");
        let right = CameraViewport::relative(0.5, 0.0, 0.5, 1.0)
            .expect("valid")
            .resolve((1280, 720))
            .expect("resolves");
        assert_eq!(
            left,
            ViewportRect {
                x: 0,
                y: 0,
                width: 640,
                height: 720
            }
        );
        assert_eq!(
            right,
            ViewportRect {
                x: 640,
                y: 0,
                width: 640,
                height: 720
            }
        );
        assert_eq!(left.x + left.width, right.x, "the halves meet with no gap");
        // Aspect comes from the region, not from the surface: the same
        // left-half region is wide on a landscape window and tall on a
        // portrait one.
        assert_eq!(left.aspect(), 640.0 / 720.0);
        let portrait = CameraViewport::relative(0.0, 0.0, 0.5, 1.0)
            .expect("valid")
            .resolve((720, 1280))
            .expect("resolves");
        assert_eq!(portrait.aspect(), 360.0 / 1280.0);

        // A corner overlay.
        let corner = CameraViewport::relative(0.75, 0.75, 0.25, 0.25)
            .expect("valid")
            .resolve((800, 600))
            .expect("resolves");
        assert_eq!(
            corner,
            ViewportRect {
                x: 600,
                y: 450,
                width: 200,
                height: 150
            }
        );
    }

    #[test]
    fn camera_viewport_clamps_pixel_regions_to_the_surface() {
        // Pixel regions clamp into the surface; a region fully outside is gone.
        let px = CameraViewport::pixels(10, 20, 100, 50)
            .expect("valid")
            .resolve((800, 600));
        assert_eq!(
            px,
            Some(ViewportRect {
                x: 10,
                y: 20,
                width: 100,
                height: 50
            })
        );
        assert_eq!(
            CameraViewport::pixels(790, 590, 100, 100)
                .expect("valid")
                .resolve((800, 600)),
            Some(ViewportRect {
                x: 790,
                y: 590,
                width: 10,
                height: 10
            })
        );
        assert_eq!(
            CameraViewport::pixels(800, 0, 10, 10)
                .expect("valid")
                .resolve((800, 600)),
            None
        );
        assert_eq!(
            CameraViewport::pixels(0, 0, 10, 10)
                .expect("valid")
                .resolve((0, 0)),
            None,
            "a zero surface has no region"
        );
    }

    /// Several active cameras (each with its own region and order) survive a
    /// scene save/load: #490 makes them a legitimate scene, not a conflict.
    #[test]
    fn several_active_cameras_round_trip_through_a_scene() {
        let camera = |x: f32, width: f32, order: i32| {
            serde_json::to_value(CameraDesc {
                position: Vec3::new(x, 2.5, 9.0),
                viewport: Some(
                    CameraViewport::relative(x, 0.0, width, 1.0).expect("valid viewport"),
                ),
                order,
                active: true,
                ..CameraDesc::default()
            })
            .expect("camera json")
        };
        let mut scene = Scene::default();
        for (id, camera) in [
            ("left", camera(0.0, 0.5, 0)),
            ("right", camera(0.5, 0.5, 1)),
        ] {
            let mut components = BTreeMap::new();
            components.insert("Name".to_owned(), serde_json::json!(id));
            components.insert("Camera".to_owned(), camera);
            scene.entities.push(EntityDesc {
                id: Some(id.to_owned()),
                name: id.to_owned(),
                components,
                ..EntityDesc::default()
            });
        }
        scene.promote_to_current();
        let text = scene.to_ron().expect("save");
        let reloaded = Scene::from_ron(&text).expect("reload");
        let cameras: Vec<CameraDesc> = reloaded
            .entities
            .iter()
            .filter_map(|entity| {
                entity
                    .components
                    .get("Camera")
                    .and_then(|value| serde_json::from_value(value.clone()).ok())
            })
            .collect();
        assert_eq!(cameras.len(), 2, "{text}");
        assert!(cameras.iter().all(|camera| camera.active));
        assert_eq!(cameras[0].order, 0);
        assert_eq!(cameras[1].order, 1);
        assert_eq!(
            cameras[1]
                .viewport
                .expect("right viewport")
                .resolve((640, 480)),
            Some(ViewportRect {
                x: 320,
                y: 0,
                width: 320,
                height: 480
            })
        );
        // The primary follows the first active camera.
        assert_eq!(reloaded.active_camera().map(|c| c.position.x), Some(0.0));
    }

    #[test]
    fn try_orthographic_units_rejects_degenerate_input() {
        fn ortho(half_height: Meters) -> Option<CameraDesc> {
            CameraDesc::try_orthographic_units(
                [Meters::new(0.0), Meters::new(2.5), Meters::new(9.0)],
                [Meters::new(0.0), Meters::new(0.0), Meters::new(0.0)],
                [0.0, 1.0, 0.0],
                half_height,
                Meters::new(0.1),
                Meters::new(100.0),
            )
        }
        assert!(ortho(Meters::new(2.0)).is_some());
        assert!(ortho(Meters::new(0.0)).is_none());
        assert!(ortho(Meters::new(-1.0)).is_none());
        assert!(ortho(Meters::new(f32::NAN)).is_none());
        assert!(ortho(Meters::new(f32::INFINITY)).is_none());
        // Shared framing checks still apply: coincident eye/target,
        // zero up, (anti-)parallel up, non-finite up and inverted clip
        // planes reject.
        let eye = [Meters::new(0.0), Meters::new(0.0), Meters::new(0.0)];
        assert!(
            CameraDesc::try_orthographic_units(
                eye,
                eye,
                [0.0, 1.0, 0.0],
                Meters::new(2.0),
                Meters::new(0.1),
                Meters::new(100.0),
            )
            .is_none()
        );
        assert!(
            CameraDesc::try_orthographic_units(
                [Meters::new(0.0), Meters::new(2.5), Meters::new(9.0)],
                [Meters::new(0.0), Meters::new(0.0), Meters::new(0.0)],
                [0.0, 0.0, 0.0],
                Meters::new(2.0),
                Meters::new(0.1),
                Meters::new(100.0),
            )
            .is_none()
        );
        assert!(
            CameraDesc::try_orthographic_units(
                [Meters::new(0.0), Meters::new(2.5), Meters::new(9.0)],
                [Meters::new(0.0), Meters::new(0.0), Meters::new(0.0)],
                [0.0, -2.5, -9.0],
                Meters::new(2.0),
                Meters::new(0.1),
                Meters::new(100.0),
            )
            .is_none(),
            "up parallel to the view direction must reject"
        );
        assert!(
            CameraDesc::try_orthographic_units(
                [Meters::new(0.0), Meters::new(2.5), Meters::new(9.0)],
                [Meters::new(0.0), Meters::new(0.0), Meters::new(0.0)],
                [0.0, 2.5, 9.0],
                Meters::new(2.0),
                Meters::new(0.1),
                Meters::new(100.0),
            )
            .is_none(),
            "up antiparallel to the view direction must reject"
        );
        assert!(
            CameraDesc::try_orthographic_units(
                [Meters::new(0.0), Meters::new(2.5), Meters::new(9.0)],
                [Meters::new(0.0), Meters::new(0.0), Meters::new(0.0)],
                [0.0, f32::NAN, 0.0],
                Meters::new(2.0),
                Meters::new(0.1),
                Meters::new(100.0),
            )
            .is_none(),
            "non-finite up must reject"
        );
        assert!(
            CameraDesc::try_orthographic_units(
                [Meters::new(0.0), Meters::new(2.5), Meters::new(9.0)],
                [Meters::new(0.0), Meters::new(0.0), Meters::new(0.0)],
                [0.0, 1.0, 0.0],
                Meters::new(2.0),
                Meters::new(100.0),
                Meters::new(0.1),
            )
            .is_none()
        );
        // The perspective constructor keeps rejecting a degenerate fov.
        assert!(
            CameraDesc::try_new_units(
                [Meters::new(0.0), Meters::new(2.5), Meters::new(9.0)],
                [Meters::new(0.0), Meters::new(0.0), Meters::new(0.0)],
                [0.0, 1.0, 0.0],
                Degrees::new(0.0),
                Meters::new(0.1),
                Meters::new(100.0),
            )
            .is_none()
        );
    }

    /// Format 1: components are the source of truth, ids are stable and
    /// arbitrary registered components ride along as canonical JSON.
    const V1_SCENE_RON: &str = r#"
Scene(
    format: 1,
    name: "level",
    entities: [
        (
            id: "player",
            name: "Player",
            components: {
                "Name": "Player",
                "Transform": (
                    translation: (0.0, 1.0, 0.0),
                    rotation: (0.0, 0.0, 0.0, 1.0),
                    scale: (1.0, 1.0, 1.0),
                ),
                "Mesh": {"Sphere": (radius: 0.5, segments: 16, rings: 8)},
                "Material": {"Dielectric": (base_color: (0.8, 0.2, 0.2), roughness: 0.5)},
                "Collider": {"Sphere": (radius: 0.5)},
                "Velocity": [1.0, 2.0, 3.0],
            },
        ),
        (
            id: "weapon",
            name: "Weapon",
            parent: "player",
            components: {
                "Name": "Weapon",
                "Transform": (
                    translation: (0.3, 0.0, 0.0),
                    rotation: (0.0, 0.0, 0.0, 1.0),
                    scale: (1.0, 1.0, 1.0),
                ),
            },
        ),
    ],
    lights: [],
    camera: (
        position: (0.0, 2.5, 9.0),
        target: (0.0, 0.0, 0.0),
        up: (0.0, 1.0, 0.0),
        fov: 60.0,
        near: 0.1,
        far: 100.0,
    ),
    ambient: (0.1, 0.1, 0.15),
)
"#;

    /// ADR 0002: a legacy root environment becomes components once, and a
    /// current-format save writes no root lists and reloads without
    /// duplicates.
    #[test]
    fn legacy_environment_materializes_once_and_current_format_saves_component_only() {
        let scene = Scene::from_ron(FULL_SCENE_RON).expect("legacy scene");
        let materialized: Vec<&EntityDesc> = scene.environment_entities().collect();
        assert_eq!(
            materialized.len(),
            3,
            "one Light, one Camera and one Ambient entity"
        );
        assert_eq!(scene.environment().lights.len(), 1);
        assert_eq!(scene.environment().ambient.color, [0.1, 0.1, 0.15]);

        // A legacy save keeps the old root shape (and skips the service
        // entities), so old fixtures stay byte-stable.
        let legacy_text = scene.to_ron().expect("legacy save");
        assert!(legacy_text.contains("    lights:"), "{legacy_text}");
        let reloaded = Scene::from_ron(&legacy_text).expect("legacy reload");
        assert_eq!(
            reloaded.entities.len(),
            scene.entities.len(),
            "no duplicates"
        );

        // A current-format save carries the environment as components only.
        let mut promoted = scene.clone();
        promoted.promote_to_current();
        let text = promoted.to_ron().expect("current-format save");
        for root in ["    lights:", "    camera:", "    ambient:"] {
            assert!(!text.contains(root), "root `{root}` written: {text}");
        }
        assert!(text.contains("\"Light\":"), "{text}");
        assert!(text.contains("\"Camera\":"), "{text}");
        assert!(text.contains("\"Ambient\":"), "{text}");
        let reparsed = Scene::from_ron(&text).expect("format 1 reload");
        assert_eq!(
            reparsed.entities.len(),
            promoted.entities.len(),
            "reload materializes nothing new"
        );
        assert_eq!(reparsed.environment(), promoted.environment());
    }

    /// A file that only carries components (no root lists) loads exactly
    /// like the legacy file it was saved from.
    #[test]
    fn component_only_scene_loads_without_root_lists() {
        let ron = r#"
Scene(
    format: 2,
    name: "components",
    entities: [
        (id: "key", components: {
            "Name": "Key",
            "Light": {"Directional": (direction: (1.0, 1.0, 1.0), intensity: 0.6, color: (1.0, 1.0, 1.0))},
        }),
        (id: "view", components: {
            "Name": "View",
            "Camera": (position: (0.0, 2.5, 9.0), target: (0.0, 0.0, 0.0), up: (0.0, 1.0, 0.0), fov: 60.0, near: 0.1, far: 100.0),
        }),
        (id: "glow", components: {
            "Name": "Glow",
            "Ambient": (color: (0.2, 0.3, 0.4)),
        }),
    ],
)
"#;
        let scene = Scene::from_ron(ron).expect("component-only scene");
        let environment = scene.environment();
        assert_eq!(environment.lights.len(), 1);
        assert_eq!(environment.ambient.color, [0.2, 0.3, 0.4]);
        let camera = environment.camera.expect("camera component");
        assert_eq!(camera.position, Vec3::new(0.0, 2.5, 9.0));
        // Nothing was materialized: the three entities are the authored ones.
        assert_eq!(scene.entities.len(), 3);
    }

    /// The root `ambient` field has two historical RON shapes: the bare
    /// array (implicit_some writers) and the explicit `Some(...)`/`None`
    /// wrapper. Both must read the same through the untagged adapter.
    #[test]
    fn root_ambient_reads_bare_and_wrapped_ron_forms() {
        let scene = |ambient: &str| {
            Scene::from_ron(&format!(
                r#"Scene(format: 2, name: "ambient", entities: [], lights: [], {ambient})"#
            ))
        };
        for ambient in ["ambient: (0.1, 0.2, 0.3)", "ambient: Some((0.1, 0.2, 0.3))"] {
            let parsed = scene(ambient).unwrap_or_else(|error| panic!("{ambient}: {error}"));
            assert_eq!(parsed.ambient, [0.1, 0.2, 0.3], "{ambient}");
        }
        assert_eq!(
            scene("ambient: None").expect("explicit none").ambient,
            DEFAULT_AMBIENT
        );
        // Round trip: format 2 writes no root mirror, the component keeps the
        // value, and the reload reads it back.
        let text = scene("ambient: (0.1, 0.2, 0.3)")
            .expect("bare ambient")
            .to_ron()
            .expect("save");
        assert!(!text.contains("ambient:"), "no root mirror: {text}");
        assert_eq!(
            Scene::from_ron(&text).expect("reload").ambient,
            [0.1, 0.2, 0.3]
        );
    }

    /// The `__environment` prefix is reserved: an authored entity carrying it
    /// is rejected instead of silently disappearing from a legacy save. A
    /// marked service entity is accepted and survives the round trip.
    #[test]
    fn reserved_environment_prefix_requires_the_marker() {
        let foreign = r#"Scene(format: 2, name: "x", entities: [(id: "__environment-foo", components: {"Name": "Foo"})], lights: [])"#;
        let error = Scene::from_ron(foreign).expect_err("unmarked reserved id");
        assert!(error.to_string().contains("reserved"), "{error}");
        // Format 0 derives the id from the display name: same rejection.
        let legacy = r#"Scene(name: "x", entities: [(name: "__environment-foo", transform: (translation: (0.0, 0.0, 0.0), rotation: (0.0, 0.0, 0.0, 1.0), scale: (1.0, 1.0, 1.0)), mesh: Sphere(radius: 1.0, segments: 8, rings: 4), material: Dielectric(base_color: (1.0, 1.0, 1.0), roughness: 0.5))], lights: [], camera: (position: (0.0, 2.5, 9.0), target: (0.0, 0.0, 0.0), up: (0.0, 1.0, 0.0), fov: 60.0, near: 0.1, far: 100.0), ambient: (0.1, 0.1, 0.15))"#;
        assert!(Scene::from_ron(legacy).is_err(), "legacy derived prefix");
        let marked = r#"Scene(format: 2, name: "x", entities: [(id: "__environment-foo", environment: true, components: {"Name": "Foo", "Ambient": (color: (0.1, 0.2, 0.3))})], lights: [])"#;
        let scene = Scene::from_ron(marked).expect("marked service entity");
        assert_eq!(scene.environment_entities().count(), 1);
        let saved = scene.to_ron().expect("save");
        let reloaded = Scene::from_ron(&saved).expect("reload");
        assert_eq!(reloaded.environment_entities().count(), 1);
        assert_eq!(reloaded.ambient, [0.1, 0.2, 0.3]);
    }

    /// The active-camera marker is a component field, so it survives a save.
    #[test]
    fn active_camera_marker_survives_a_save() {
        let camera = |active: bool| {
            serde_json::json!({
                "position": [0.0, 2.5, 9.0],
                "target": [0.0, 0.0, 0.0],
                "up": [0.0, 1.0, 0.0],
                "fov": 60.0,
                "near": 0.1,
                "far": 100.0,
                "active": active,
            })
        };
        let mut scene = Scene::default();
        for (id, active) in [("first", false), ("second", true)] {
            let mut components = BTreeMap::new();
            components.insert("Name".to_owned(), serde_json::json!(id));
            components.insert("Camera".to_owned(), camera(active));
            scene.entities.push(EntityDesc {
                id: Some(id.to_owned()),
                name: id.to_owned(),
                components,
                ..EntityDesc::default()
            });
        }
        scene.promote_to_current();
        let text = scene.to_ron().expect("save");
        let reparsed = Scene::from_ron(&text).expect("reload");
        assert!(
            reparsed.active_camera().expect("active").active,
            "the marked camera is still the active one"
        );
        assert_eq!(reparsed.entities.len(), 2, "no environment entities added");
    }

    #[test]
    fn format_1_round_trips_components_and_hierarchy_stably() {
        let scene = Scene::from_ron(V1_SCENE_RON).expect("format 1 scene");
        assert_eq!(scene.format, SCENE_FORMAT_V1);
        // Two authored entities: the root camera equals the implicit default
        // and the ambient is the default too, so nothing is materialized.
        assert_eq!(scene.entities.len(), 2);
        assert_eq!(scene.entities[0].id.as_deref(), Some("player"));
        assert_eq!(scene.entities[1].parent.as_deref(), Some("player"));
        assert!(scene.entities[0].components.contains_key("Collider"));
        assert_eq!(
            scene.entities[0].components["Velocity"],
            serde_json::json!([1.0, 2.0, 3.0])
        );
        let first = scene.to_ron().expect("serialize current format");
        let mut reparsed = Scene::from_ron(&first).expect("re-parse current format");
        // A format-1 file is upgraded on write; the payload is unchanged.
        assert_eq!(reparsed.format, SCENE_FORMAT_CURRENT);
        reparsed.format = scene.format;
        assert_eq!(reparsed, scene);
        assert_eq!(
            first,
            reparsed.to_ron().expect("re-serialize current format")
        );
    }

    #[test]
    fn legacy_scene_gains_ids_and_components_without_losing_fields() {
        let old = Scene::from_ron(FULL_SCENE_RON).expect("format 0 scene");
        assert_eq!(old.format, SCENE_FORMAT_LEGACY);
        assert_eq!(old.entities.len(), 6);
        let ids: Vec<&str> = old
            .entities
            .iter()
            .take(3)
            .map(|e| e.id.as_deref().unwrap())
            .collect();
        assert_eq!(ids, ["dielectric", "metal", "coat"]);
        for entity in old.scene_entities() {
            assert_eq!(entity.parent, None);
            for component in ["Name", "Transform", "Mesh", "Material"] {
                assert!(entity.components.contains_key(component), "{component}");
            }
        }
        // A legacy file still serializes as legacy, and promotion is explicit.
        let legacy_ron = old.to_ron().expect("legacy serialization");
        assert!(!legacy_ron.contains("format: 1"));
        let mut promoted = old;
        promoted.promote_to_current();
        let ron = promoted.to_ron().expect("promoted serialization");
        let parsed = Scene::from_ron(&ron).expect("promoted parse");
        // The first write normalizes `f32` decimals (0.9 → "0.9"), so the
        // reparse is compared by render fields and by write stability, not
        // by raw component bytes.
        for (before, after) in promoted.entities.iter().zip(&parsed.entities) {
            assert_eq!(before.name, after.name);
            assert_eq!(before.transform, after.transform);
            assert_eq!(before.mesh, after.mesh);
            assert_eq!(before.material, after.material);
        }
        assert_eq!(parsed.lights.len(), promoted.lights.len());
        assert_eq!(
            parsed.to_ron().expect("re-serialize"),
            ron,
            "promoted serialization is stable"
        );
        assert_eq!(parsed.entities[0].id.as_deref(), Some("dielectric"));
    }

    #[test]
    fn legacy_duplicate_names_get_stable_suffixed_ids() {
        let ron = FULL_SCENE_RON
            .replace("name: \"dielectric\"", "name: \"twin\"")
            .replace("name: \"metal\"", "name: \"twin\"");
        let scene = Scene::from_ron(&ron).expect("duplicates are legal display names");
        let ids: Vec<&str> = scene
            .entities
            .iter()
            .take(3)
            .map(|e| e.id.as_deref().unwrap())
            .collect();
        assert_eq!(ids, ["twin", "twin-2", "coat"]);
        assert_eq!(
            scene,
            Scene::from_ron(&scene.to_ron().unwrap()).expect("stable ids")
        );
    }

    #[test]
    fn format_1_rejects_broken_hierarchy_and_duplicate_ids() {
        let broken = |parent: &str| {
            V1_SCENE_RON.replace("parent: \"player\"", &format!("parent: \"{parent}\""))
        };
        for case in ["weapon", "missing"] {
            let error = Scene::from_ron(&broken(case)).expect_err("invalid parent");
            assert!(
                matches!(error, SceneError::InvalidEntity { .. }),
                "{case}: {error}"
            );
        }
        let cycle = V1_SCENE_RON.replace(
            "id: \"player\",",
            "id: \"player\",\n            parent: \"weapon\",",
        );
        assert!(Scene::from_ron(&cycle).is_err(), "two-node cycle");
        let duplicate = V1_SCENE_RON.replace("id: \"weapon\",", "id: \"player\",");
        assert!(Scene::from_ron(&duplicate).is_err(), "duplicate id");
        assert!(matches!(
            Scene::from_ron(&V1_SCENE_RON.replace("format: 1", "format: 7")),
            Err(SceneError::UnsupportedFormat(7))
        ));
    }

    #[test]
    fn instances_and_resources_round_trip_through_the_file() {
        let ron = V1_SCENE_RON
            .replace(
                "format: 1,",
                "format: 1,\n    resources: [(id: \"hero\", path: \"assets/models/hero.gltf\")],",
            )
            .replace(
                "id: \"weapon\",",
                "id: \"weapon\",\n            instance: (scene: \"assets/prefabs/guard.ron\", overrides: {\"Transform\": (translation: (4.0, 0.0, 0.0), rotation: (0.0, 0.0, 0.0, 1.0), scale: (1.0, 1.0, 1.0))}),",
            );
        let scene = Scene::from_ron(&ron).expect("instance and resource parse");
        assert_eq!(scene.resources[0].id, "hero");
        assert_eq!(scene.resources[0].path, "assets/models/hero.gltf");
        let instance = scene.entities[1].instance.as_ref().expect("instance kept");
        assert_eq!(instance.scene, "assets/prefabs/guard.ron");
        assert!(instance.overrides.contains_key("Transform"));
        let mut reparsed = Scene::from_ron(&scene.to_ron().unwrap()).expect("round trip");
        assert_eq!(reparsed.format, SCENE_FORMAT_CURRENT);
        reparsed.format = scene.format;
        assert_eq!(reparsed, scene);
    }

    #[test]
    fn unknown_entity_fields_are_rejected() {
        // A mistyped field used to load silently as a root without
        // components. The typo is built at runtime so the spell checker
        // does not flag the intentional misspelling.
        let mistyped = ["par", "ant"].join("");
        let typo = FULL_SCENE_RON.replace(
            "name: \"dielectric\",",
            &format!("name: \"dielectric\",\n            {mistyped}: \"x\","),
        );
        assert!(
            Scene::from_ron(&typo).is_err(),
            "unknown `{mistyped}` field"
        );
        let typo = FULL_SCENE_RON.replace("transform: (", "component: (");
        assert!(Scene::from_ron(&typo).is_err(), "unknown `component` field");
        let typo = FULL_SCENE_RON.replace("name: \"test\",", "names: \"test\",");
        assert!(Scene::from_ron(&typo).is_err(), "unknown scene field");
    }

    #[test]
    fn view_edit_after_load_reaches_the_file() {
        let mut scene = Scene::from_ron(V1_SCENE_RON).expect("scene");
        scene.entities[0].transform.translation = Vec3::new(7.0, 8.0, 9.0);
        let reparsed = Scene::from_ron(&scene.to_ron().expect("serialize")).expect("re-parse");
        assert_eq!(
            reparsed.entities[0].transform, scene.entities[0].transform,
            "the public view field is what a caller edits, so it must win"
        );
    }

    #[test]
    fn shipped_scenes_serialize_idempotently() {
        // Stands in for a fuzz run in environments without nightly/libfuzzer.
        for (name, text) in SHIPPED_RON
            .iter()
            .copied()
            .chain([(
                "empty.ron",
                include_str!("../../../assets/templates/empty.ron"),
            )])
            .chain([("v1", V1_SCENE_RON)])
        {
            let scene = Scene::from_ron(text).unwrap_or_else(|e| panic!("{name}: {e}"));
            let first = scene.to_ron().expect("serialize");
            let reparsed = Scene::from_ron(&first).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(
                reparsed.to_ron().expect("re-serialize"),
                first,
                "{name}: serialization is not idempotent"
            );
        }
    }

    #[test]
    fn programmatic_scene_without_ids_still_round_trips() {
        let scene = Scene {
            name: "built".into(),
            entities: vec![EntityDesc {
                name: "Box".into(),
                ..EntityDesc::default()
            }],
            ..Scene::default()
        };
        let ron = scene.to_ron().expect("serialize");
        let parsed = Scene::from_ron(&ron).expect("serialized scene must be readable");
        assert_eq!(parsed.entities[0].name, "Box");
        assert_eq!(parsed.entities[0].id.as_deref(), Some("box"));
        let json = serde_json::to_string(&scene).expect("json");
        let decoded: Scene = serde_json::from_str(&json).expect("json back");
        assert_eq!(decoded.entities[0].id.as_deref(), Some("box"));
        // An empty scene is trivially fine too.
        assert!(Scene::from_ron(&Scene::default().to_ron().unwrap()).is_ok());
    }

    #[test]
    fn mixed_format_fields_are_rejected() {
        // A legacy entity cannot carry the component map: re-saving would
        // silently drop it.
        let legacy_with_components = FULL_SCENE_RON.replacen(
            "name: \"dielectric\",",
            "name: \"dielectric\",\n            components: {\"Name\": \"dielectric\"},",
            1,
        );
        assert!(Scene::from_ron(&legacy_with_components).is_err());

        // A format-1 entity cannot carry the legacy render fields either.
        let v1_with_legacy = V1_SCENE_RON.replacen(
            "id: \"player\",",
            "id: \"player\",\n            mesh: Sphere(radius: 1.0, segments: 8, rings: 4),",
            1,
        );
        assert!(Scene::from_ron(&v1_with_legacy).is_err());
    }

    #[test]
    fn id_allocator_reserves_then_derives() {
        let mut ids = IdAllocator::new();
        assert_eq!(ids.reserve("hero").expect("free"), "hero");
        assert!(ids.reserve("hero").is_err(), "duplicate is rejected");
        assert!(ids.reserve("").is_err(), "empty is rejected");
        assert_eq!(ids.derive("Hero"), "hero-2");
        assert_eq!(ids.derive("Hero"), "hero-3");
        assert_eq!(ids.derive("Игрок"), "игрок");
        assert_eq!(ids.derive(""), "entity");
        // `/` is reserved for instance members, so a name never derives one.
        assert_eq!(ids.derive("a/b"), "a-b");
        let mut existing = IdAllocator::with_existing(["a".to_owned()]);
        assert_eq!(existing.derive("a"), "a-2");
    }

    #[test]
    fn model_component_name_matches_the_schema() {
        use ornis_core::RegisterComponent;
        assert_eq!(
            ModelRef::NAME,
            <ModelRef as RegisterComponent>::COMPONENT_NAME
        );
    }

    #[test]
    fn scene_ids_keep_unicode_names_readable() {
        assert_eq!(scene_id_from_name("Игрок"), "игрок");
        assert_eq!(scene_id_from_name("Враг"), "враг");
        assert_eq!(scene_id_from_name("Big  Boss!"), "big-boss");
        assert_eq!(scene_id_from_name("---"), "entity");
    }

    #[test]
    fn duplicate_ids_fail_validation_and_derived_ids_resolve_parents() {
        let scene = Scene {
            entities: vec![
                EntityDesc {
                    id: Some("a".into()),
                    name: "A".into(),
                    ..EntityDesc::default()
                },
                EntityDesc {
                    id: Some("a".into()),
                    name: "B".into(),
                    ..EntityDesc::default()
                },
            ],
            ..Scene::default()
        };
        assert!(matches!(
            scene.validate_hierarchy(),
            Err(SceneError::InvalidEntity { .. })
        ));

        // A parent may reference a name-derived id: validation and the
        // loader share one resolution.
        let scene = Scene {
            entities: vec![
                EntityDesc {
                    name: "child".into(),
                    parent: Some("parent".into()),
                    ..EntityDesc::default()
                },
                EntityDesc {
                    name: "parent".into(),
                    ..EntityDesc::default()
                },
            ],
            ..Scene::default()
        };
        assert_eq!(
            scene.resolved_ids().expect("ids"),
            vec!["child".to_owned(), "parent".to_owned()]
        );
        scene.validate_hierarchy().expect("valid hierarchy");
    }

    #[test]
    fn light_components_win_over_the_root_list() {
        let component = r#""Light": {"Directional": (direction: (0.0, 1.0, 0.0), intensity: 2.0, color: (1.0, 0.0, 0.0))},"#;
        let with_both = V1_SCENE_RON
            .replace("\"Velocity\": [1.0, 2.0, 3.0],", component)
            .replace(
                "lights: [],",
                "lights: [Directional(direction: (1.0, 1.0, 1.0), intensity: 0.6, color: (1.0, 1.0, 1.0))],",
            );
        let scene = Scene::from_ron(&with_both).expect("both sources parse");
        assert_eq!(scene.lights.len(), 1);
        assert!(
            matches!(&scene.lights[0], LightDesc::Directional { intensity, .. } if *intensity == 2.0),
            "the component is authoritative: {:?}",
            scene.lights
        );
        // Removing the root list changes nothing while the component exists.
        let component_only = with_both.replace(
            "lights: [Directional(direction: (1.0, 1.0, 1.0), intensity: 0.6, color: (1.0, 1.0, 1.0))],",
            "lights: [],",
        );
        let again = Scene::from_ron(&component_only).expect("component only");
        assert_eq!(again.lights, scene.lights);
        // Without the component the root list is still the fallback.
        let roots_only = with_both.replace(component, "\"Velocity\": [1.0, 2.0, 3.0],");
        let legacy = Scene::from_ron(&roots_only).expect("roots only");
        assert_eq!(legacy.lights.len(), 1);
        assert!(
            matches!(&legacy.lights[0], LightDesc::Directional { intensity, .. } if *intensity == 0.6)
        );
    }

    #[test]
    fn format_1_takes_the_name_from_the_component() {
        let ron = V1_SCENE_RON.replacen("            name: \"Weapon\",\n", "", 1);
        let scene = Scene::from_ron(&ron).expect("name from the Name component");
        assert_eq!(scene.entities[1].name, "Weapon");
        // The component is canonical: a stale `name` hint is ignored, not a
        // load error, and the next save rewrites it.
        let disagreeing = V1_SCENE_RON.replace("name: \"Weapon\",", "name: \"Other\",");
        let scene = Scene::from_ron(&disagreeing).expect("stale hint is tolerated");
        assert_eq!(scene.entities[1].name, "Weapon");
        assert!(!scene.to_ron().unwrap().contains("name: \"Other\""));
    }

    #[test]
    fn legacy_some_wrapped_options_still_parse() {
        // The pre-component serializer wrote `Some(...)` for optional
        // bundles; those files must keep loading.
        let ron = FULL_SCENE_RON.replacen(
            "material: Dielectric(base_color: (0.5, 0.5, 0.5), roughness: 0.9),",
            "material: Dielectric(base_color: (0.5, 0.5, 0.5), roughness: 0.9),\n            mesh_attributes: Some((normals: Some([(0.0, 1.0, 0.0)]), uvs: None)),",
            1,
        );
        let scene = Scene::from_ron(&ron).expect("legacy Some(...) form parses");
        let attributes = scene.entities[0]
            .mesh_attributes
            .as_ref()
            .expect("attributes kept");
        assert_eq!(attributes.normals.as_ref().map(Vec::len), Some(1));
    }

    #[test]
    fn legacy_empty_name_still_loads() {
        let ron = FULL_SCENE_RON.replacen("name: \"dielectric\",", "name: \"\",", 1);
        let scene = Scene::from_ron(&ron).expect("empty legacy name is valid");
        assert_eq!(scene.entities[0].name, "");
        assert_eq!(scene.entities[0].id.as_deref(), Some("entity"));
    }

    #[test]
    fn parent_cycles_are_reported_as_cycles() {
        let entity = |id: &str, parent: &str| EntityDesc {
            id: Some(id.into()),
            name: id.into(),
            parent: Some(parent.into()),
            ..EntityDesc::default()
        };
        for (label, entities) in [
            ("two nodes", vec![entity("a", "b"), entity("b", "a")]),
            (
                "three nodes",
                vec![entity("a", "b"), entity("b", "c"), entity("c", "a")],
            ),
        ] {
            let scene = Scene {
                entities,
                ..Scene::default()
            };
            let error = scene.validate_hierarchy().expect_err(label);
            assert!(
                error.to_string().contains("parent cycle"),
                "{label}: {error}"
            );
        }
    }

    #[test]
    fn empty_explicit_id_is_rejected() {
        let scene = Scene {
            entities: vec![EntityDesc {
                id: Some(String::new()),
                name: "A".into(),
                ..EntityDesc::default()
            }],
            ..Scene::default()
        };
        assert!(matches!(
            scene.validate_hierarchy(),
            Err(SceneError::InvalidEntity { .. })
        ));
    }

    /// A malformed payload degrades its own category only: the valid
    /// camera/ambient components survive a broken Light (and the root mirror
    /// is the fallback of that category). Several Ambient components follow
    /// the same first-wins rule as several cameras.
    #[test]
    fn environment_degrades_per_category_and_handles_duplicate_ambient() {
        let light = |intensity: f32| {
            serde_json::from_value(serde_json::json!({
                "Directional": {"direction": [0.0, 1.0, 0.0], "intensity": intensity, "color": [1.0, 1.0, 1.0]}
            }))
            .expect("light payload")
        };
        let camera = |y: f32| {
            serde_json::from_value(serde_json::json!({
                "position": [0.0, y, 9.0], "target": [0.0, 0.0, 0.0], "up": [0.0, 1.0, 0.0],
                "fov": 60.0, "near": 0.1, "far": 100.0
            }))
            .expect("camera payload")
        };
        let mut scene = Scene {
            lights: vec![light(1.0)],
            camera: camera(2.5),
            ambient: [0.9, 0.9, 0.9],
            ..Scene::default()
        };
        let entity = |id: &str, component: &str, value: serde_json::Value| EntityDesc {
            id: Some(id.to_owned()),
            components: [(component.to_owned(), value)].into_iter().collect(),
            ..EntityDesc::default()
        };
        scene
            .entities
            .push(entity("broken", "Light", serde_json::json!({"Nope": {}})));
        scene.entities.push(entity(
            "view",
            "Camera",
            serde_json::json!({
                "position": [0.0, 4.0, 9.0], "target": [0.0, 0.0, 0.0], "up": [0.0, 1.0, 0.0],
                "fov": 60.0, "near": 0.1, "far": 100.0
            }),
        ));
        scene.entities.push(entity(
            "glow",
            "Ambient",
            serde_json::json!({"color": [0.2, 0.3, 0.4]}),
        ));
        scene.entities.push(entity(
            "glow-2",
            "Ambient",
            serde_json::json!({"color": [0.5, 0.5, 0.5]}),
        ));

        assert!(
            scene.environment_checked().is_err(),
            "the broken payload is reported"
        );
        let environment = scene.environment();
        assert_eq!(
            environment.lights, scene.lights,
            "the broken Light keeps only the root lights"
        );
        assert_eq!(
            environment.camera.expect("valid camera").position,
            Vec3::new(0.0, 4.0, 9.0),
            "a broken Light does not discard the camera"
        );
        assert_eq!(
            environment.ambient.color,
            [0.2, 0.3, 0.4],
            "the first Ambient wins, like the first camera"
        );
    }

    #[test]
    fn active_camera_rule_handles_several_cameras() {
        // The two cameras differ by height, so the chosen one is visible.
        let camera = |active: &str, y: f32| {
            format!(
                r#""Camera": {{"position": [0.0, {y}, 9.0], "target": [0.0, 0.0, 0.0], "up": [0.0, 1.0, 0.0], "fov": 60.0, "near": 0.1, "far": 100.0{active}}},"#
            )
        };
        let two = |first: &str, second: &str| {
            V1_SCENE_RON
                .replace(
                    "\"Velocity\": [1.0, 2.0, 3.0],",
                    &format!("{} \"Velocity\": [1.0, 2.0, 3.0],", camera(first, 2.5)),
                )
                .replace(
                    "\"Name\": \"Weapon\",",
                    &format!("\"Name\": \"Weapon\", {}", camera(second, 3.5)),
                )
        };
        // Marked camera wins over the earlier one.
        let scene = Scene::from_ron(&two(r#", "active": false"#, r#", "active": true"#))
            .expect("two cameras");
        assert_eq!(scene.camera.position, Vec3::new(0.0, 3.5, 9.0));
        // No marker: the first in file order is the documented default.
        let scene = Scene::from_ron(&two("", "")).expect("default");
        assert_eq!(scene.camera.position, Vec3::new(0.0, 2.5, 9.0));
        // Two markers: same rule as the live session, the first marked wins.
        let scene = Scene::from_ron(&two(r#", "active": true"#, r#", "active": true"#))
            .expect("first marked wins");
        assert_eq!(scene.camera.position, Vec3::new(0.0, 2.5, 9.0));
        // One camera stays the scene camera.
        let single = V1_SCENE_RON.replace(
            "\"Velocity\": [1.0, 2.0, 3.0],",
            &format!("{} \"Velocity\": [1.0, 2.0, 3.0],", camera("", 2.5)),
        );
        let scene = Scene::from_ron(&single).expect("one camera");
        assert_eq!(scene.camera.position, Vec3::new(0.0, 2.5, 9.0));
    }

    #[test]
    fn format_1_rejects_invalid_component_payloads() {
        let bad = V1_SCENE_RON.replace(
            "\"Mesh\": {\"Sphere\": (radius: 0.5, segments: 16, rings: 8)},",
            "\"Mesh\": {\"Sphere\": (radius: -1.0, segments: 16, rings: 8)},",
        );
        let error = Scene::from_ron(&bad).expect_err("invalid component value");
        assert!(matches!(error, SceneError::InvalidEntity { .. }), "{error}");
    }

    /// Every light kind round-trips through RON and JSON, and a pre-area
    /// payload still loads (the new variants are additive, `shadow`
    /// keeps its serde default).
    #[test]
    fn every_light_kind_round_trips() {
        let lights = [
            LightDesc::directional_units(
                [1.0, 1.0, 1.0],
                2.0,
                LinearRgb::WHITE,
                ShadowCast::Disabled,
            )
            .expect("directional"),
            LightDesc::point_units(
                [Meters::new(0.0), Meters::new(3.0), Meters::new(0.0)],
                5.0,
                LinearRgb::WHITE,
                Meters::new(10.0),
                ShadowCast::Disabled,
            )
            .expect("point"),
            LightDesc::spot_units(
                [Meters::new(1.0), Meters::new(4.0), Meters::new(0.0)],
                [0.0, -1.0, 0.0],
                8.0,
                LinearRgb::WHITE,
                Meters::new(12.0),
                Degrees::new(15.0),
                Degrees::new(30.0),
                ShadowCast::Enabled,
            )
            .expect("spot"),
            LightDesc::Rectangle {
                position: Vec3::new(-1.0, 2.0, 0.5),
                u_axis: UnitVec3::X,
                v_axis: UnitVec3::Z,
                half_width: Meters::new(1.5),
                half_height: Meters::new(0.5),
                intensity: 4.0,
                color: LinearRgb::WHITE.as_array(),
                range: Meters::new(8.0),
                shadow: ShadowCast::Disabled,
            },
            LightDesc::Disk {
                position: Vec3::new(0.5, 1.0, -2.0),
                normal: UnitVec3::Y,
                radius: Meters::new(2.0),
                intensity: 3.0,
                color: LinearRgb::WHITE.as_array(),
                range: Meters::new(6.0),
                shadow: ShadowCast::Enabled,
            },
        ];
        for light in &lights {
            let ron = ron::ser::to_string(light).expect("serialize ron");
            let back: LightDesc = ron::de::from_str(&ron).expect("parse ron");
            assert_eq!(&back, light, "{ron}");
            let json = serde_json::to_string(light).expect("serialize json");
            let back: LightDesc = serde_json::from_str(&json).expect("parse json");
            assert_eq!(&back, light, "{json}");
        }
        // A payload written before the area variants existed still loads;
        // an absent `shadow` keeps defaulting to off.
        let old: LightDesc = ron::de::from_str(
            "Point(position: (0.0, 1.0, 0.0), intensity: 1.0, \
             color: (1.0, 1.0, 1.0), range: 4.0)",
        )
        .expect("legacy point");
        assert_eq!(old.shadow_cast(), ShadowCast::Disabled);
        assert_eq!(old.range_units(), Some(Meters::new(4.0)));
    }
}
