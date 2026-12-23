//! Shared index and vertex-row validation for mesh uploads.

use super::super::TRIANGLE_VERTS;

/// Shared validation of pre-converted vertex rows + a triangle index list.
///
/// # Errors
///
/// [`crate::mesh_upload::UploadError::EmptyMesh`] for an empty side,
/// [`crate::mesh_upload::UploadError::InvalidMesh`] for a non-triangle
/// count or an index past `vertex_count`.
pub(crate) fn validate_rows(
    vertex_count: usize,
    indices: &[u32],
) -> Result<(), crate::mesh_upload::UploadError> {
    use crate::mesh_upload::UploadError;
    use ornis_mesh_editor::MeshError;
    if vertex_count == 0 || indices.is_empty() {
        return Err(UploadError::EmptyMesh);
    }
    if !indices.len().is_multiple_of(TRIANGLE_VERTS) {
        return Err(UploadError::InvalidMesh(
            MeshError::IndexCountNotMultipleOfThree,
        ));
    }
    if indices
        .iter()
        .any(|index| (*index as usize) >= vertex_count)
    {
        return Err(UploadError::InvalidMesh(MeshError::IndexOutOfBounds));
    }
    Ok(())
}
