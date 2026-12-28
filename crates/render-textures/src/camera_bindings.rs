//! Name-to-handle map for offscreen camera and dynamic material textures.

use ornis_assets::scene::RenderTextureId;
use ornis_render_core::TextureHandle;

/// Resolved name → handle map handed to the material upload.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct CameraTextureBindings {
    entries: Vec<(RenderTextureId, TextureHandle)>,
}

impl CameraTextureBindings {
    /// Builds a binding table from pre-resolved `(id, handle)` pairs.
    pub fn from_entries(entries: Vec<(RenderTextureId, TextureHandle)>) -> Self {
        Self { entries }
    }

    /// Cache handle named `id`, if the texture exists.
    pub fn handle(&self, id: &RenderTextureId) -> Option<TextureHandle> {
        self.entries
            .iter()
            .find(|(name, _)| name == id)
            .map(|(_, handle)| *handle)
    }

    /// Adds the texture named `id` unless a camera texture already owns that
    /// name (a camera output wins over a dynamic texture of the same name).
    pub fn insert_if_absent(&mut self, id: RenderTextureId, handle: TextureHandle) {
        if self.handle(&id).is_none() {
            self.entries.push((id, handle));
        }
    }

    /// True when no camera texture is bound.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}
