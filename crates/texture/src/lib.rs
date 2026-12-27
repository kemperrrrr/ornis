//! GPU-independent material images, role-aware mip generation and KTX2 transcoding.

#![warn(missing_docs)]

mod basis;
mod container;
mod dfd;
mod encode;
mod encoding;
mod hdr;
mod hdr_encode;
mod hdr_radiance;
mod hdr_rle;
mod ies;
mod image;
mod mipmaps;
mod normal_map;

pub use container::Ktx2Image;
pub use encode::{encode_rgba8_ktx2, ktx2_container};
pub use encoding::TextureEncoding;
pub use hdr::{EquirectHdr, HdrDecodeError, encode_radiance};
pub use hdr_radiance::decode_environment;
pub use ies::{
    IES_ATLAS_SIZE, IES_MAX_PROFILES, IES_NO_PROFILE_SLOT, IES_SLOT_COUNT, IES_SLOT_SIZE,
    IES_SLOTS_PER_AXIS, IesAtlasImage,
};
pub use image::{TextureImage, TextureLevels};
pub use mipmaps::generate_mipmaps;
pub use normal_map::{
    TangentError, apply_tbn, combine_occlusion, cross, decode_normal_map,
    mikktspace_corner_tangents, mikktspace_tangents, occlusion_factor, try_mikktspace_tangents,
};

/// Maximum texture edge in pixels accepted by [`CpuImage::validate`].
///
/// Matches the guaranteed WebGPU limit (`maxTextureDimension2D` floor), so an
/// image passing validation is uploadable on every backend.
pub const MAX_TEXTURE_EDGE: u32 = 8192;

/// Largest RGBA8 payload a scene file will store: one [`MAX_TEXTURE_EDGE`] square.
///
/// Import may still decode a wider image for CPU use. Saving and loading a
/// scene both refuse a buffer past this size, so a file that was written can
/// be read again.
pub const MAX_STORED_RGBA_BYTES: usize =
    (MAX_TEXTURE_EDGE as usize) * (MAX_TEXTURE_EDGE as usize) * RGBA8_BYTES;
/// Bytes per RGBA8 texel.
const RGBA8_BYTES: usize = 4;
/// Channel count recorded when the source was already RGBA or was not counted.
const RGBA_SOURCE_CHANNELS: u8 = 4;

pub(crate) fn fingerprint_of(bytes: &[u8]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    bytes.hash(&mut hasher);
    hasher.finish()
}
/// Which material slot an uploaded image feeds.
///
/// Mirrors `ornis_gltf::TextureRole` without depending on that crate; the
/// upload matches on this to pick the GPU format and the material binding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextureRole {
    /// `baseColorTexture`: albedo multiplier (sRGB color data).
    BaseColor,
    /// `metallicRoughnessTexture`: green holds roughness, blue holds
    /// metallic (linear data, never sRGB-decoded).
    MetallicRoughness,
    /// `emissiveTexture`: emission multiplier (sRGB color data).
    Emissive,
    /// Tangent-space normal map (linear, renormalized when downsampling).
    Normal,
    /// `occlusionTexture`: red channel is the occlusion factor (linear).
    Occlusion,
}

impl TextureRole {
    /// Every role, in declaration order.
    ///
    /// Bake and upload tables are this list. Adding a variant without
    /// extending it fails the exhaustive match in the bake test.
    pub const ALL: [Self; 5] = [
        Self::BaseColor,
        Self::MetallicRoughness,
        Self::Emissive,
        Self::Normal,
        Self::Occlusion,
    ];
}

/// CPU-side texture image: always RGBA8, row-major, top row first.
///
/// PNG and JPEG decode to this representation. `pixels` holds exactly
/// `width * height * 4` bytes and is shared on clone. Equality and hashing
/// use the construction fingerprint. When two fingerprints match, equality
/// still compares the bytes, because `pixels` can be replaced afterwards.
#[derive(Debug, Clone)]
pub struct CpuImage {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// RGBA8 bytes, row-major from the top row.
    pixel_bytes: std::sync::Arc<[u8]>,
    fingerprint: u64,
    /// Channel count of the source image before expansion to RGBA.
    ///
    /// `4` when the source was already RGBA or the count was not recorded.
    /// A two-channel source (for example LA) stays `2` so a normal map can
    /// select Z reconstruction without inspecting texels in the shader.
    pub source_channels: u8,
}

impl PartialEq for CpuImage {
    fn eq(&self, other: &Self) -> bool {
        self.width == other.width
            && self.height == other.height
            && self.source_channels == other.source_channels
            && (std::sync::Arc::ptr_eq(&self.pixel_bytes, &other.pixel_bytes)
                || (self.fingerprint == other.fingerprint
                    && self.pixel_bytes.as_ref() == other.pixel_bytes.as_ref()))
    }
}

impl Eq for CpuImage {}

impl std::hash::Hash for CpuImage {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.width.hash(state);
        self.height.hash(state);
        self.source_channels.hash(state);
        self.fingerprint.hash(state);
    }
}

impl CpuImage {
    /// Builds an image, validating dimensions and pixel length.
    ///
    /// # Errors
    ///
    /// Returns [`TextureUploadError`] when either dimension is zero, either
    /// edge exceeds [`MAX_TEXTURE_EDGE`], or `pixels` is not exactly
    /// `width * height * 4` bytes.
    pub fn from_rgba8(
        width: u32,
        height: u32,
        pixels: Vec<u8>,
    ) -> Result<Self, TextureUploadError> {
        let image = Self::new(width, height, pixels);
        image.validate()?;
        Ok(image)
    }

    /// Builds an image and its fingerprint without the upload size limit.
    ///
    /// Import keeps images the renderer may still reject at upload. The
    /// fingerprint covers the pixel bytes once; [`PartialEq`] and [`Hash`]
    /// compare that id.
    pub fn new(width: u32, height: u32, pixels: impl Into<std::sync::Arc<[u8]>>) -> Self {
        let pixels = pixels.into();
        let fingerprint = fingerprint_of(&pixels);
        Self {
            width,
            height,
            pixel_bytes: pixels,
            fingerprint,
            source_channels: RGBA_SOURCE_CHANNELS,
        }
    }

    /// Records how many channels the file had before RGBA expansion.
    pub fn with_source_channels(mut self, channels: u8) -> Self {
        self.source_channels = channels;
        self
    }

    /// Fingerprint of the pixel bytes, computed when the image was built.
    pub fn content_id(&self) -> u64 {
        self.fingerprint
    }

    /// RGBA8 bytes, row-major from the top row.
    pub fn pixels(&self) -> &[u8] {
        &self.pixel_bytes
    }

    /// Whether both images share one pixel allocation.
    // qual:api — equality of the allocation is the dedup check; the share test is the gate
    pub fn same_buffer(&self, other: &Self) -> bool {
        std::sync::Arc::ptr_eq(&self.pixel_bytes, &other.pixel_bytes)
    }

    /// Builds an image that may exceed [`MAX_TEXTURE_EDGE`].
    ///
    /// Scene files keep the pixels the importer stored. Upload still rejects
    /// an edge past [`MAX_TEXTURE_EDGE`]. Only a zero edge or a pixel-length
    /// mismatch fails here.
    ///
    /// # Errors
    ///
    /// Returns [`TextureUploadError::EmptyDimensions`] or
    /// [`TextureUploadError::PixelLengthMismatch`].
    // qual:allow(iosp) reason: "one constructor: reject a bad length, then fingerprint the bytes"
    pub fn from_stored(
        width: u32,
        height: u32,
        pixels: Vec<u8>,
    ) -> Result<Self, TextureUploadError> {
        stored_pixels(width, height, pixels.len())?;
        Ok(Self::new(width, height, pixels))
    }

    /// Checks dimensions and pixel length (see [`Self::from_rgba8`]).
    ///
    /// # Errors
    ///
    /// Same as [`Self::from_rgba8`].
    pub fn validate(&self) -> Result<(), TextureUploadError> {
        if self.width == 0 || self.height == 0 {
            return Err(TextureUploadError::EmptyDimensions {
                width: self.width,
                height: self.height,
            });
        }
        if self.width > MAX_TEXTURE_EDGE || self.height > MAX_TEXTURE_EDGE {
            return Err(TextureUploadError::ImageTooLarge {
                width: self.width,
                height: self.height,
            });
        }
        let expected = self.width as u64 * self.height as u64 * RGBA8_BYTES as u64;
        if self.pixel_bytes.len() as u64 != expected {
            return Err(TextureUploadError::PixelLengthMismatch {
                expected,
                actual: self.pixel_bytes.len() as u64,
            });
        }
        Ok(())
    }

    /// RGBA bytes of the texel at `(x, y)` (origin: top-left).
    ///
    /// Returns `None` when the coordinates are out of bounds. Pure helper
    /// for the CPU sampling mirrors below.
    pub fn texel(&self, x: u32, y: u32) -> Option<[u8; 4]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let offset = (y as usize * self.width as usize + x as usize) * RGBA8_BYTES;
        let slice = self.pixel_bytes.get(offset..offset + RGBA8_BYTES)?;
        Some([slice[0], slice[1], slice[2], slice[3]])
    }
}

fn stored_pixels(width: u32, height: u32, len: usize) -> Result<(), TextureUploadError> {
    if width == 0 || height == 0 {
        return Err(TextureUploadError::EmptyDimensions { width, height });
    }
    let expected = width as u64 * height as u64 * RGBA8_BYTES as u64;
    if expected > MAX_STORED_RGBA_BYTES as u64 {
        return Err(TextureUploadError::ImageTooLarge { width, height });
    }
    if len as u64 != expected {
        return Err(TextureUploadError::PixelLengthMismatch {
            expected,
            actual: len as u64,
        });
    }
    Ok(())
}

/// Invalid image data or unsupported texture container.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum TextureUploadError {
    /// Either dimension is zero — there is no honest GPU texture for it.
    #[error("texture has empty dimensions ({width}x{height})")]
    EmptyDimensions {
        /// Offending width.
        width: u32,
        /// Offending height.
        height: u32,
    },
    /// An edge exceeds [`MAX_TEXTURE_EDGE`] (not uploadable everywhere).
    #[error("texture too large ({width}x{height})")]
    ImageTooLarge {
        /// Offending width.
        width: u32,
        /// Offending height.
        height: u32,
    },
    /// `pixels` is not exactly `width * height * 4` bytes.
    #[error("texture pixel length mismatch: expected {expected}, got {actual}")]
    PixelLengthMismatch {
        /// Required byte count.
        expected: u64,
        /// Actual byte count.
        actual: u64,
    },
    /// Malformed KTX2 container or mip payload.
    #[error("invalid KTX2 texture: {0}")]
    InvalidKtx2(&'static str),
    /// Unsupported container shape, format or supercompression.
    #[error("unsupported KTX2 texture: {0}")]
    UnsupportedKtx2(&'static str),
    /// Basis transcoding or native block decoding failed.
    #[error("texture transcoding failed")]
    Transcode,
    /// A volume axis is zero.
    #[error("volume has an empty axis ({width}x{height}x{depth})")]
    EmptyVolume {
        /// Width.
        width: u32,
        /// Height.
        height: u32,
        /// Depth.
        depth: u32,
    },
    /// A volume axis exceeds the device's 3D texture limit.
    #[error("volume too large ({width}x{height}x{depth}, limit {limit})")]
    VolumeTooLarge {
        /// Width.
        width: u32,
        /// Height.
        height: u32,
        /// Depth.
        depth: u32,
        /// The device's `max_texture_dimension_3d`.
        limit: u32,
    },
}

#[cfg(test)]
mod tests {
    use super::{CpuImage, MAX_TEXTURE_EDGE, TextureUploadError};

    #[test]
    fn stored_image_skips_the_upload_edge_and_rejects_a_short_buffer() {
        let wide = MAX_TEXTURE_EDGE + 1;
        let pixels = vec![0; wide as usize * 4];
        let image = CpuImage::from_stored(wide, 1, pixels).unwrap();
        assert_eq!(image.width, wide);
        assert!(CpuImage::from_rgba8(wide, 1, vec![0; wide as usize * 4]).is_err());
        assert!(CpuImage::from_stored(1, 1, vec![0; 3]).is_err());
        assert!(CpuImage::from_stored(0, 1, Vec::new()).is_err());
        assert!(matches!(
            CpuImage::from_stored(MAX_TEXTURE_EDGE, MAX_TEXTURE_EDGE + 1, Vec::new()),
            Err(TextureUploadError::ImageTooLarge { .. })
        ));
    }
}
