//! 3D texture upload: one volume with its view and sampler.
//!
//! A volume is a different image dimension and view dimension, not a
//! different format: the payload stays RGBA8 rows, `depth` slices of `height`
//! rows of `width` texels.

use ornis_render_core::SamplerKind;
use ornis_texture::TextureUploadError;

/// Bytes per RGBA8 texel.
const RGBA8_BYTES: u32 = 4;

/// Dimensions of a volume texture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VolumeSize {
    /// Width in texels (x).
    pub width: u32,
    /// Height in texels (y).
    pub height: u32,
    /// Depth in texels (z).
    pub depth: u32,
}

impl VolumeSize {
    /// Bytes of an RGBA8 payload of this size.
    pub fn payload_bytes(self) -> u64 {
        u64::from(self.width)
            * u64::from(self.height)
            * u64::from(self.depth)
            * u64::from(RGBA8_BYTES)
    }
}

/// One uploaded 3D image: texture, view and sampler.
///
/// The volume counterpart of [`GpuTexture`](super::GpuTexture): `texture_3d`
/// is a different view dimension and image dimension, not a different format.
/// `size` is informational; the write reads the extent from the texture.
pub struct GpuTexture3d {
    /// Device texture holding the volume.
    pub texture: wgpu::Texture,
    /// `D3` view of [`Self::texture`].
    pub view: wgpu::TextureView,
    /// Filtering sampler (`LinearClamp`).
    pub sampler: wgpu::Sampler,
    /// Dimensions in texels.
    pub size: VolumeSize,
    /// Exact sum of uploaded payload bytes.
    pub payload_bytes: u64,
}

/// Checks `size` against `device`'s limits and `data`'s length.
fn validate_volume(
    device: &wgpu::Device,
    size: VolumeSize,
    data: &[u8],
) -> Result<(), TextureUploadError> {
    if size.width == 0 || size.height == 0 || size.depth == 0 {
        return Err(TextureUploadError::EmptyVolume {
            width: size.width,
            height: size.height,
            depth: size.depth,
        });
    }
    let limit = device.limits().max_texture_dimension_3d;
    if size.width > limit || size.height > limit || size.depth > limit {
        return Err(TextureUploadError::VolumeTooLarge {
            width: size.width,
            height: size.height,
            depth: size.depth,
            limit,
        });
    }
    let expected = size.payload_bytes();
    if data.len() as u64 != expected {
        return Err(TextureUploadError::PixelLengthMismatch {
            expected,
            actual: data.len() as u64,
        });
    }
    Ok(())
}

/// Uploads an RGBA8 volume of `size`.
///
/// `data` is row-major: `depth` slices, each `height` rows of `width` RGBA
/// texels. One `queue.write_texture` writes every slice: `rows_per_image` is
/// the row pitch and `size.depth_or_array_layers` is the depth (a texture
/// write needs no 256-byte row alignment).
///
/// # Errors
///
/// [`TextureUploadError`] when an axis is zero or above the device's
/// `max_texture_dimension_3d`, or when the payload length does not match.
pub fn upload_texture_3d(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    size: VolumeSize,
    data: &[u8],
) -> Result<GpuTexture3d, TextureUploadError> {
    validate_volume(device, size, data)?;
    let extent = wgpu::Extent3d {
        width: size.width,
        height: size.height,
        depth_or_array_layers: size.depth,
    };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("volume texture"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D3,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor {
        label: Some("volume view"),
        dimension: Some(wgpu::TextureViewDimension::D3),
        ..Default::default()
    });
    let sampler = device.create_sampler(&SamplerKind::LinearClamp.descriptor());
    let volume = GpuTexture3d {
        texture,
        view,
        sampler,
        size,
        payload_bytes: size.payload_bytes(),
    };
    write_volume(queue, &volume, data)?;
    Ok(volume)
}

/// Writes `data` into `volume` (the upload half of [`upload_texture_3d`],
/// split so a caller can own the texture pool).
///
/// The extent comes from the texture itself, so a caller editing
/// [`GpuTexture3d::size`] cannot change the write layout.
///
/// # Errors
///
/// [`TextureUploadError::PixelLengthMismatch`] when `data` does not match the
/// volume.
pub fn write_volume(
    queue: &wgpu::Queue,
    volume: &GpuTexture3d,
    data: &[u8],
) -> Result<(), TextureUploadError> {
    let extent = volume.texture.size();
    let expected = u64::from(extent.width)
        * u64::from(extent.height)
        * u64::from(extent.depth_or_array_layers)
        * u64::from(RGBA8_BYTES);
    if data.len() as u64 != expected {
        return Err(TextureUploadError::PixelLengthMismatch {
            expected,
            actual: data.len() as u64,
        });
    }
    queue.write_texture(
        volume.texture.as_image_copy(),
        data,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(extent.width * RGBA8_BYTES),
            rows_per_image: Some(extent.height),
        },
        extent,
    );
    Ok(())
}
