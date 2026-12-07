//! Serializable imported mesh views and validation against their source.
//!
//! The original view is authoritative; a generated textured view may have a
//! different topology and must be checked before use.

use serde::{Deserialize, Serialize};

use crate::scene::Scene;

/// Corners in one triangle.
const TRIANGLE_CORNERS: usize = 3;
/// How far a shading normal may drift from unit length.
const UNIT_NORMAL_EPSILON: f32 = 1e-3;
/// Squared length below which a tangent is treated as zero.
const MIN_TANGENT_LEN2: f32 = 1e-12;

/// Scene and lossless per-entity imported vertex data.
///
/// The same data also travels within each scene entity's mesh attributes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SceneWithMeshViews {
    /// Flattened scene with the original geometry.
    pub scene: Scene,
    /// One entry for each entity in scene order.
    pub mesh_views: Vec<ImportedMeshViews>,
}

/// Authoritative and optional generated geometry for one imported primitive.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ImportedMeshViews {
    /// Original source topology and vertex lanes.
    pub original: ImportedMeshView,
    /// Result of preparing a normal-mapped view.
    pub textured: TexturedView,
}

/// A complete set of vertex lanes for one topology.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ImportedMeshView {
    /// Positions in vertex order.
    pub positions: Vec<[f32; 3]>,
    /// Triangle indices.
    pub indices: Vec<u32>,
    /// Authored or resolved normals.
    pub normals: Option<Vec<[f32; 3]>>,
    /// Authored or resolved UVs.
    pub uvs: Option<Vec<[f32; 2]>>,
    /// Tangent direction and bitangent sign.
    pub tangents: Option<Vec<[f32; 4]>>,
    /// Joint indices in vertex order.
    pub joints: Option<Vec<[u16; 4]>>,
    /// Normalized joint weights in vertex order.
    pub weights: Option<Vec<[f32; 4]>>,
    /// Morph target deltas in this view's vertex order.
    pub morph_targets: Vec<ImportedMorphTarget>,
    /// Default morph weights.
    pub morph_weights: Vec<f32>,
    /// Diagnostic morph target names.
    pub target_names: Vec<String>,
}

/// One morph target in the corresponding mesh view's vertex order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ImportedMorphTarget {
    /// Position deltas; empty means no contribution.
    pub positions: Vec<[f32; 3]>,
    /// Optional normal deltas.
    pub normals: Option<Vec<[f32; 3]>>,
    /// Optional tangent deltas.
    pub tangents: Option<Vec<[f32; 3]>>,
}

/// Status of the optional generated normal-mapped view.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TexturedView {
    /// The original view already suffices or no normal-map bake was requested.
    NotRequired,
    /// The generated view, including all remapped vertex lanes.
    Ready(Box<ImportedMeshView>),
    /// Strict tangent generation failed; the original view remains usable.
    Failed(TangentBakeError),
}

/// Serializable tangent generation failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TangentBakeError {
    /// Invalid or non-finite geometry or attributes.
    InvalidMesh,
    /// Multiple incompatible corner frames for a vertex.
    ConflictingCorners {
        /// The source vertex index.
        vertex: usize,
    },
}

impl ImportedMeshViews {
    /// Validates a generated view against the current authoritative mesh.
    ///
    /// Returns `None` for a failed bake, an edited source or inconsistent
    /// topology/lanes. A `NotRequired` view has no generated geometry.
    // qual:allow(complexity, max_cyclomatic=23) reason: "each lane is accepted or rejected independently; folding them would hide which check failed"
    pub fn validated_textured_view(
        &self,
        positions: &[[f32; 3]],
        indices: &[u32],
        attributes: &crate::scene::MeshAttributes,
    ) -> Option<&ImportedMeshView> {
        let source = &self.original;
        if source.positions != positions
            || source.indices != indices
            || source.normals != attributes.normals
            || source.uvs != attributes.uvs
            || source.tangents != attributes.tangents
        {
            return None;
        }
        let TexturedView::Ready(view) = &self.textured else {
            return None;
        };
        let origins = view_origins(source, view)?;
        if !valid_source_lanes(source)
            || !valid_shading(view)
            || !matches_lane(&source.positions, &view.positions, &origins)
            || !matches_optional(&source.joints, &view.joints, &origins)
            || !matches_optional(&source.weights, &view.weights, &origins)
            || !matches_shading(&source.normals, &view.normals, &origins)
            || !matches_shading(&source.uvs, &view.uvs, &origins)
            || source.morph_weights != view.morph_weights
            || source.target_names != view.target_names
            || source.morph_targets.len() != view.morph_targets.len()
            || !source
                .morph_targets
                .iter()
                .zip(&view.morph_targets)
                .all(|(a, b)| {
                    (a.positions.is_empty() && b.positions.is_empty()
                        || matches_lane(&a.positions, &b.positions, &origins))
                        && matches_optional(&a.normals, &b.normals, &origins)
                        && matches_optional(&a.tangents, &b.tangents, &origins)
                })
        {
            return None;
        }
        Some(view)
    }
}

fn valid_source_lanes(source: &ImportedMeshView) -> bool {
    let count = source.positions.len();
    source.normals.as_ref().is_none_or(|v| v.len() == count)
        && source.uvs.as_ref().is_none_or(|v| v.len() == count)
        && source.tangents.as_ref().is_none_or(|v| v.len() == count)
        && source.joints.as_ref().is_none_or(|v| v.len() == count)
        && source
            .weights
            .as_ref()
            .is_none_or(|v| v.len() == count && v.iter().flatten().all(|n| n.is_finite()))
        && source.morph_weights.iter().all(|n| n.is_finite())
        && source.morph_targets.iter().all(|target| {
            (target.positions.is_empty() || target.positions.len() == count)
                && target.positions.iter().flatten().all(|n| n.is_finite())
                && target
                    .normals
                    .as_ref()
                    .is_none_or(|v| v.len() == count && v.iter().flatten().all(|n| n.is_finite()))
                && target
                    .tangents
                    .as_ref()
                    .is_none_or(|v| v.len() == count && v.iter().flatten().all(|n| n.is_finite()))
        })
}

fn view_origins(source: &ImportedMeshView, view: &ImportedMeshView) -> Option<Vec<usize>> {
    let count = source.positions.len();
    if count == 0
        || view.positions.len() < count
        || source.indices.len() != view.indices.len()
        || source.indices.is_empty()
        || !source.indices.len().is_multiple_of(TRIANGLE_CORNERS)
    {
        return None;
    }
    let mut origins: Vec<Option<usize>> = (0..view.positions.len())
        .map(|index| (index < count).then_some(index))
        .collect();
    for (&source_index, &view_index) in source.indices.iter().zip(&view.indices) {
        let (source_index, view_index) = (source_index as usize, view_index as usize);
        if source_index >= count || view_index >= origins.len() {
            return None;
        }
        let origin = &mut origins[view_index];
        if origin.is_some_and(|known| known != source_index) {
            return None;
        }
        *origin = Some(source_index);
    }
    origins.into_iter().collect()
}

fn matches_lane<T: PartialEq>(source: &[T], view: &[T], origins: &[usize]) -> bool {
    view.len() == origins.len()
        && origins
            .iter()
            .enumerate()
            .all(|(i, &origin)| source.get(origin) == view.get(i))
}

fn matches_optional<T: PartialEq>(
    source: &Option<Vec<T>>,
    view: &Option<Vec<T>>,
    origins: &[usize],
) -> bool {
    match (source, view) {
        (None, None) => true,
        (Some(source), Some(view)) => matches_lane(source, view, origins),
        _ => false,
    }
}

fn matches_shading<T: PartialEq>(
    source: &Option<Vec<T>>,
    view: &Option<Vec<T>>,
    origins: &[usize],
) -> bool {
    match (source, view) {
        (Some(source), Some(view)) => matches_lane(source, view, origins),
        (None, Some(view)) => matches_lane(view, view, origins),
        (None, None) => true,
        _ => false,
    }
}

fn valid_shading(view: &ImportedMeshView) -> bool {
    let count = view.positions.len();
    view.positions.iter().flatten().all(|v| v.is_finite())
        && view.normals.as_ref().is_none_or(|normals| {
            normals.len() == count
                && normals.iter().all(|n| {
                    n.iter().all(|v| v.is_finite())
                        && (glam::Vec3::from_array(*n).length_squared() - 1.0).abs()
                            < UNIT_NORMAL_EPSILON
                })
        })
        && view
            .uvs
            .as_ref()
            .is_none_or(|uvs| uvs.len() == count && uvs.iter().flatten().all(|v| v.is_finite()))
        && view.tangents.as_ref().is_some_and(|tangents| {
            tangents.len() == count
                && tangents.iter().all(|t| {
                    t.iter().all(|v| v.is_finite())
                        && {
                            let length = glam::Vec3::new(t[0], t[1], t[2]).length_squared();
                            length.is_finite() && length > MIN_TANGENT_LEN2
                        }
                        && (t[3] == -1.0 || t[3] == 1.0)
                })
        })
}

#[cfg(feature = "gltf")]
// qual:allow(dry, boilerplate) reason: "the view copies every lane of the loaded mesh; a manual copy would be the same clone"
impl From<&ornis_gltf::LoadedMesh> for ImportedMeshView {
    fn from(mesh: &ornis_gltf::LoadedMesh) -> Self {
        Self {
            positions: mesh.positions.clone(),
            indices: mesh.indices.clone(),
            normals: mesh.normals.clone(),
            uvs: mesh.uvs.clone(),
            tangents: mesh.tangents.clone(),
            joints: mesh.joints.clone(),
            weights: mesh.weights.clone(),
            morph_targets: mesh
                .morph_targets
                .iter()
                .map(|target| ImportedMorphTarget {
                    positions: target.positions.clone(),
                    normals: target.normals.clone(),
                    tangents: target.tangents.clone(),
                })
                .collect(),
            morph_weights: mesh.morph_weights.clone(),
            target_names: mesh.target_names.clone(),
        }
    }
}

#[cfg(feature = "gltf")]
impl From<&ornis_gltf::LoadedMesh> for ImportedMeshViews {
    fn from(mesh: &ornis_gltf::LoadedMesh) -> Self {
        let textured = match &mesh.textured_view {
            ornis_gltf::TexturedView::NotRequired => TexturedView::NotRequired,
            ornis_gltf::TexturedView::Ready(view) => {
                TexturedView::Ready(Box::new(view.as_ref().into()))
            }
            ornis_gltf::TexturedView::Failed(error) => TexturedView::Failed(match error {
                ornis_texture::TangentError::InvalidMesh => TangentBakeError::InvalidMesh,
                ornis_texture::TangentError::ConflictingCorners { vertex } => {
                    TangentBakeError::ConflictingCorners { vertex: *vertex }
                }
            }),
        };
        Self {
            original: mesh.into(),
            textured,
        }
    }
}
