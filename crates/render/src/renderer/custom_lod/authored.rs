//! Authored levels of a custom mesh ([`CustomLod::Authored`](crate::extraction::CustomLod::Authored)):
//! each level converted like a custom soup with its own attributes, its
//! rows appended after the source rows.

use std::hash::{Hash, Hasher};

use ornis_assets::mesh_lod::{AuthoredLod, AuthoredLods};
use ornis_assets::scene::MeshAttributes;

use super::CustomLods;
use crate::lod::MAX_LOD_LEVELS;
use crate::mesh::{LodLevel, Vertex, vertex_radius};
use crate::mesh_upload::custom_vertices_with_attributes;

/// The source (`vertices`, `indices`) followed by the first levels of
/// `lods` that convert, up to [`MAX_LOD_LEVELS`] in all; `None` when none
/// converts. Selection measures the source rows.
pub(super) fn levels(
    vertices: &[Vertex],
    indices: &[u32],
    lods: &AuthoredLods,
) -> Option<CustomLods> {
    let mut rows = vertices.to_vec();
    let mut all = indices.to_vec();
    let mut levels = vec![LodLevel {
        first_index: 0,
        index_count: u32::try_from(indices.len()).ok()?,
        base_vertex: 0,
    }];
    let converted = lods.levels().iter().filter_map(convert);
    for (level_rows, level_indices) in converted.take(MAX_LOD_LEVELS - 1) {
        levels.push(LodLevel {
            first_index: u32::try_from(all.len()).ok()?,
            index_count: u32::try_from(level_indices.len()).ok()?,
            base_vertex: i32::try_from(rows.len()).ok()?,
        });
        rows.extend(level_rows);
        all.extend(level_indices);
    }
    (levels.len() > 1).then(|| CustomLods {
        indices: all,
        levels,
        radius: vertex_radius(vertices),
        vertices: Some(rows),
    })
}

/// One level's rows and indices, or `None` for a soup the custom
/// conversion rejects.
fn convert(level: &AuthoredLod) -> Option<(Vec<Vertex>, Vec<u32>)> {
    let mut attributes = MeshAttributes::default();
    attributes.normals.clone_from(&level.normals);
    attributes.uvs.clone_from(&level.uvs);
    attributes.tangents.clone_from(&level.tangents);
    custom_vertices_with_attributes(&level.positions, &level.indices, &attributes).ok()
}

/// Feeds every level's soup and attributes to `hasher`.
pub(super) fn hash(lods: &AuthoredLods, hasher: &mut impl Hasher) {
    for level in lods.levels() {
        bytemuck::cast_slice::<_, u8>(&level.positions).hash(hasher);
        level.indices.hash(hasher);
        level
            .normals
            .as_deref()
            .map(bytemuck::cast_slice::<_, u8>)
            .hash(hasher);
        level
            .uvs
            .as_deref()
            .map(bytemuck::cast_slice::<_, u8>)
            .hash(hasher);
        level
            .tangents
            .as_deref()
            .map(bytemuck::cast_slice::<_, u8>)
            .hash(hasher);
    }
}
