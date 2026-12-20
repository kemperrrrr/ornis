//! Normal-lane conversion of a custom soup: the transport
//! [`NormalMode`](ornis_assets::scene::NormalMode) mapped onto the mesh
//! editor's rules.
//!
//! [`custom_vertices_with_mode`] is the mode-aware entry behind
//! [`super::custom_vertices_with_attributes`]; [`hash_normal_mode`] feeds the
//! per-frame [`SoupHash`](super::SoupHash) cache key so equal soups under
//! different rules never share a conversion.

use ornis_assets::scene::{MeshAttributes, NormalMode as TransportMode};

use super::{
    MIN_SHADING_LEN2, UNIT_NORMAL_LEN2_EPSILON, apply_box_project_uvs, custom_mesh_data,
    tangent_sign, to_vertices,
};
use crate::mesh::Vertex;
use crate::mesh_upload::{ConvertedSoup, UploadError};

/// Convert a custom soup with shading attributes under an explicit normal
/// rule.
///
/// `Imported` keeps authored normals when they are valid and otherwise falls
/// back to the smooth rebuild; `Smooth` always rebuilds; `Flat` and
/// `AutoSmooth` split vertices per face/smoothing group. Authored uvs ride
/// along (a split copies them per corner). Authored tangents are only used
/// with `Imported`: a regenerated normal lane invalidates the source frame.
///
/// # Errors
///
/// Returns the same errors as [`super::custom_vertices`].
pub fn custom_vertices_with_mode(
    positions: &[[f32; 3]],
    indices: &[u32],
    attributes: &MeshAttributes,
    normal_mode: TransportMode,
) -> Result<ConvertedSoup, UploadError> {
    let mut mesh = custom_mesh_data(positions, indices)?;
    // Authored uvs go in before any split so the rebuild copies them per
    // corner; the legacy path re-applied them after box projection, which
    // ends in the same uvs.
    let authored_uvs = attributes
        .uvs
        .as_ref()
        .filter(|v| v.len() == positions.len() && v.iter().flatten().all(|x| x.is_finite()));
    if let Some(uvs) = authored_uvs {
        mesh.uvs.clone_from(uvs);
    }
    let authored_normals = attributes.normals.as_ref().filter(|v| {
        v.len() == positions.len()
            && v.iter().all(|n| {
                n.iter().all(|x| x.is_finite())
                    && glam::Vec3::from_array(*n).length_squared() > MIN_SHADING_LEN2
            })
    });
    match normal_mode {
        TransportMode::Imported => {
            if let Some(normals) = authored_normals {
                mesh.normals = normalize_normals(normals);
                // The UV fallback depends on the resolved normals.
                if authored_uvs.is_none() {
                    apply_box_project_uvs(&mut mesh);
                }
            }
        }
        TransportMode::Smooth => {}
        TransportMode::Flat => {
            ornis_mesh_editor::recompute_normals(
                &mut mesh,
                None,
                ornis_mesh_editor::NormalMode::Flat,
            );
        }
        TransportMode::AutoSmooth { angle_degrees } => {
            ornis_mesh_editor::recompute_normals(
                &mut mesh,
                None,
                ornis_mesh_editor::NormalMode::AutoSmooth { angle_degrees },
            );
        }
    }
    if normal_mode == TransportMode::Imported
        && let Some(tangents) = attributes.tangents.as_ref().filter(|v| {
            v.len() == positions.len()
                && v.iter().all(|t| {
                    t.iter().all(|x| x.is_finite())
                        && glam::Vec3::new(t[0], t[1], t[2]).length_squared() > MIN_SHADING_LEN2
                        && tangent_sign(t[3]).is_some()
                })
        })
    {
        let vertices = mesh
            .positions
            .iter()
            .zip(&mesh.normals)
            .zip(&mesh.uvs)
            .zip(tangents)
            .map(|(((&position, &normal), &uv), tangent)| Vertex {
                position,
                normal,
                uv,
                tangent: [tangent[0], tangent[1], tangent[2]],
                handedness: [tangent_sign(tangent[3]).unwrap_or(1.0), 0.0],
            })
            .collect();
        return Ok((vertices, mesh.indices));
    }
    to_vertices(&mesh)
}

/// Authored normals as unit vectors: already-unit frames keep their bits
/// (renormalizing moves the last ulps and splits a seam copy from the legacy
/// geometric normal), longer or shorter ones are normalized.
fn normalize_normals(normals: &[[f32; 3]]) -> Vec<[f32; 3]> {
    normals
        .iter()
        .map(|normal| {
            let vector = glam::Vec3::from_array(*normal);
            if (vector.length_squared() - 1.0).abs() <= UNIT_NORMAL_LEN2_EPSILON {
                vector.to_array()
            } else {
                vector.normalize().to_array()
            }
        })
        .collect()
}

/// Hashes a transport normal mode: the variant discriminant plus the
/// auto-smooth angle by bits (`0.0` and `-0.0` differ, like every other
/// float cache key here). The hash is frame-local, like
/// [`SoupHash`](super::SoupHash).
pub(super) fn hash_normal_mode(mode: TransportMode, hasher: &mut impl std::hash::Hasher) {
    use std::hash::Hash;
    std::mem::discriminant(&mode).hash(hasher);
    if let TransportMode::AutoSmooth { angle_degrees } = mode {
        angle_degrees.to_bits().hash(hasher);
    }
}
