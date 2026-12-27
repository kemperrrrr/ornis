//! Foundational GPU texture handle and uploaded-texture wrapper shared
//! across render subcrates.

use ornis_texture::TextureRole;

/// Uploaded GPU texture: image, default view, default sampler, and metadata.
pub struct GpuTexture {
    /// Device texture holding the image bytes.
    pub texture: wgpu::Texture,
    /// Default view of [`GpuTexture::texture`].
    pub view: wgpu::TextureView,
    /// Default sampler built for the uploaded texture role.
    pub sampler: wgpu::Sampler,
    /// Role the image was uploaded under (selects format and binding).
    pub role: TextureRole,
    /// True for a camera output texture: it is a frame render target, not an
    /// uploaded image, so it serves every role and its dimensions follow the
    /// camera.
    pub render_target: bool,
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Exact sum of uploaded mip payloads, excluding driver allocation overhead.
    pub payload_bytes: u64,
}

/// Opaque handle into the renderer's texture cache.
///
/// Wrapping the `u32` cache index prevents mixing handles with material indices
/// or entity ids at the type level.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TextureHandle(u32);

impl TextureHandle {
    /// Wraps a raw `u32` cache index.
    pub const fn from_raw(raw: u32) -> Self {
        Self(raw)
    }

    /// Raw `u32` cache index.
    pub const fn as_u32(self) -> u32 {
        self.0
    }

    /// Cache index as `usize` for table lookups.
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

impl From<u32> for TextureHandle {
    fn from(v: u32) -> Self {
        Self(v)
    }
}

impl From<usize> for TextureHandle {
    fn from(v: usize) -> Self {
        Self(v as u32)
    }
}

impl From<TextureHandle> for u32 {
    fn from(h: TextureHandle) -> Self {
        h.0
    }
}

impl From<TextureHandle> for usize {
    fn from(h: TextureHandle) -> Self {
        h.0 as usize
    }
}
