//! Runtime-updatable 2D textures: one GPU texture the game rewrites in place.
//!
//! Fog of war, minimaps and procedural effects need to change a texture every
//! frame without reallocating it. [`TextureCache::create_dynamic`] allocates
//! one entry with `COPY_DST` usage and returns a [`DynamicTexture`] token;
//! [`TextureCache::write_dynamic`] uploads a whole image or a sub-rectangle
//! through `Queue::write_texture`, so the texture object, its view and its
//! bindings stay the same.
//!
//! The token is an ordinary cache handle: the entry resolves with
//! [`TextureCache::get`] and binds like any material texture
//! ([`crate::textures::MaterialTextureSet`]), which is what lets a dynamic
//! image feed a sprite or an overlay layer.

use std::sync::atomic::{AtomicU64, Ordering};

use crate::flags::AnisotropyLevel;

use super::{
    CpuImage, GpuTexture, TextureCache, TextureHandle, TextureRole, TextureUploadError,
    sampler_descriptor_for_role, texture_format_for_role,
};

/// Bytes per RGBA8 texel.
const BYTES_PER_PIXEL: u32 = 4;
/// Key-space tag separating dynamic entries from content hashes.
const DYNAMIC_KEY_TAG: u64 = 1 << 63;
/// Source of unique dynamic keys (entries are never deduplicated by content).
static NEXT_DYNAMIC_KEY: AtomicU64 = AtomicU64::new(0);

/// Rejected dynamic-texture creation or update.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum DynamicTextureError {
    /// Both axes must have texels.
    #[error("dynamic texture size {0:?} must be non-zero")]
    EmptySize([u32; 2]),
    /// The region leaves the texture.
    #[error("region {origin:?} + {size:?} leaves the {texture:?} texture")]
    OutOfBounds {
        /// Texture size.
        texture: [u32; 2],
        /// Region origin.
        origin: [u32; 2],
        /// Region size.
        size: [u32; 2],
    },
    /// A whole-texture write got an image of another size.
    #[error("image {image:?} does not cover the {texture:?} texture")]
    SizeMismatch {
        /// Texture size.
        texture: [u32; 2],
        /// Image size.
        image: [u32; 2],
    },
    /// The cache no longer holds the entry (it was evicted).
    #[error("dynamic texture {0:?} is no longer in the cache")]
    Unbound(TextureHandle),
    /// The image itself is invalid.
    #[error("invalid image: {0}")]
    Image(#[from] TextureUploadError),
}

/// Token of one dynamic texture in a [`TextureCache`].
///
/// Cheap to copy; the fields mirror the cache entry so updates can validate
/// their region before touching the GPU.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DynamicTexture {
    /// Cache entry holding the texture, view and sampler.
    pub handle: TextureHandle,
    /// Size in texels.
    pub size: [u32; 2],
    /// GPU format (from the role).
    pub format: wgpu::TextureFormat,
    /// Stable cache key, so the entry survives eviction while it is written.
    key: u64,
}

impl TextureCache {
    /// Allocates a `size` dynamic texture for `role`, sampled with `filter`.
    ///
    /// The entry has `TEXTURE_BINDING | COPY_DST | COPY_SRC` usage: it can be
    /// sampled, rewritten, and read back by tests.
    ///
    /// # Errors
    ///
    /// [`DynamicTextureError::EmptySize`] for a zero axis.
    pub fn create_dynamic(
        &mut self,
        device: &wgpu::Device,
        size: [u32; 2],
        role: TextureRole,
        filter: wgpu::FilterMode,
    ) -> Result<DynamicTexture, DynamicTextureError> {
        if size.contains(&0) {
            return Err(DynamicTextureError::EmptySize(size));
        }
        let format = texture_format_for_role(role);
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("dynamic texture"),
            size: wgpu::Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_DST
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut descriptor = sampler_descriptor_for_role(role, AnisotropyLevel::OFF);
        descriptor.label = Some("dynamic texture sampler");
        descriptor.mag_filter = filter;
        descriptor.min_filter = filter;
        descriptor.mipmap_filter = match filter {
            wgpu::FilterMode::Nearest => wgpu::MipmapFilterMode::Nearest,
            wgpu::FilterMode::Linear => wgpu::MipmapFilterMode::Linear,
        };
        let sampler = device.create_sampler(&descriptor);
        let entry = GpuTexture {
            texture,
            view,
            sampler,
            role,
            render_target: false,
            width: size[0],
            height: size[1],
            payload_bytes: 0,
        };
        let key = DYNAMIC_KEY_TAG | NEXT_DYNAMIC_KEY.fetch_add(1, Ordering::Relaxed);
        let handle = self.insert_keyed(key, entry);
        Ok(DynamicTexture {
            handle,
            size,
            format,
            key,
        })
    }

    /// Uploads `image` into `origin` of `texture`.
    ///
    /// Only the given rectangle is written; the rest of the texture keeps its
    /// contents. The entry is marked live for the frame, so a later
    /// [`TextureCache::evict_unused`] keeps it.
    ///
    /// # Errors
    ///
    /// [`DynamicTextureError::OutOfBounds`] when the image does not fit,
    /// [`DynamicTextureError::Image`] for an invalid image,
    /// [`DynamicTextureError::Unbound`] when the entry was evicted.
    pub fn write_dynamic(
        &mut self,
        queue: &wgpu::Queue,
        texture: DynamicTexture,
        origin: [u32; 2],
        image: &CpuImage,
    ) -> Result<(), DynamicTextureError> {
        image.validate()?;
        let size = [image.width, image.height];
        check_region(texture.size, origin, size)?;
        self.mark_key_used(texture.key);
        let entry = self
            .get(texture.handle)
            .ok_or(DynamicTextureError::Unbound(texture.handle))?;
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &entry.texture,
                mip_level: 0,
                origin: wgpu::Origin3d {
                    x: origin[0],
                    y: origin[1],
                    z: 0,
                },
                aspect: wgpu::TextureAspect::All,
            },
            image.pixels(),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(image.width * BYTES_PER_PIXEL),
                rows_per_image: Some(image.height),
            },
            wgpu::Extent3d {
                width: image.width,
                height: image.height,
                depth_or_array_layers: 1,
            },
        );
        Ok(())
    }

    /// Uploads `image` over the whole of `texture`.
    ///
    /// # Errors
    ///
    /// [`DynamicTextureError::SizeMismatch`] when the image does not cover the
    /// texture exactly, plus the errors of [`Self::write_dynamic`].
    pub fn write_dynamic_all(
        &mut self,
        queue: &wgpu::Queue,
        texture: DynamicTexture,
        image: &CpuImage,
    ) -> Result<(), DynamicTextureError> {
        let image_size = [image.width, image.height];
        if image_size != texture.size {
            return Err(DynamicTextureError::SizeMismatch {
                texture: texture.size,
                image: image_size,
            });
        }
        self.write_dynamic(queue, texture, [0, 0], image)
    }
}

/// True when `origin + size` stays inside `texture`.
fn check_region(
    texture: [u32; 2],
    origin: [u32; 2],
    size: [u32; 2],
) -> Result<(), DynamicTextureError> {
    let fits = origin[0]
        .checked_add(size[0])
        .is_some_and(|x| x <= texture[0])
        && origin[1]
            .checked_add(size[1])
            .is_some_and(|y| y <= texture[1]);
    if fits {
        Ok(())
    } else {
        Err(DynamicTextureError::OutOfBounds {
            texture,
            origin,
            size,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Opens a device or prints SKIP.
    fn with_device(gate: impl FnOnce(&wgpu::Device, &wgpu::Queue)) {
        if crate::gpu_test::adapter().is_err() {
            eprintln!("SKIP: no wgpu adapter");
            return;
        }
        let (device, queue) =
            crate::gpu_test::device(wgpu::Features::empty(), false).expect("device");
        gate(&device, &queue);
    }

    /// Reads an RGBA8 texture back as texels.
    fn read_back(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        texture: &wgpu::Texture,
        size: [u32; 2],
    ) -> Vec<[u8; 4]> {
        const ROW_ALIGN: u32 = 256;
        let unpadded = size[0] * BYTES_PER_PIXEL;
        let padded = unpadded.div_ceil(ROW_ALIGN) * ROW_ALIGN;
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("dynamic texture readback"),
            size: (padded * size[1]) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded),
                    rows_per_image: Some(size[1]),
                },
            },
            wgpu::Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: 1,
            },
        );
        queue.submit([encoder.finish()]);
        let slice = buffer.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("poll");
        let data = slice.get_mapped_range().expect("mapped");
        let mut texels = Vec::new();
        for y in 0..size[1] as usize {
            let row = &data[y * padded as usize..][..unpadded as usize];
            for texel in row.chunks_exact(BYTES_PER_PIXEL as usize) {
                texels.push([texel[0], texel[1], texel[2], texel[3]]);
            }
        }
        drop(data);
        buffer.unmap();
        texels
    }

    fn image(width: u32, height: u32, texel: [u8; 4]) -> CpuImage {
        let pixels: Vec<u8> = texel
            .iter()
            .copied()
            .cycle()
            .take((width * height * BYTES_PER_PIXEL) as usize)
            .collect();
        CpuImage::from_rgba8(width, height, pixels).expect("image")
    }

    #[test]
    fn partial_write_changes_only_the_region() {
        with_device(|device, queue| {
            let mut cache = TextureCache::new();
            let dynamic = cache
                .create_dynamic(
                    device,
                    [8, 8],
                    TextureRole::BaseColor,
                    wgpu::FilterMode::Nearest,
                )
                .expect("dynamic");
            let red = image(8, 8, [255, 0, 0, 255]);
            cache
                .write_dynamic_all(queue, dynamic, &red)
                .expect("full write");
            let green = image(2, 2, [0, 255, 0, 255]);
            cache
                .write_dynamic(queue, dynamic, [3, 2], &green)
                .expect("region write");
            let entry = cache.get(dynamic.handle).expect("entry");
            let texels = read_back(device, queue, &entry.texture, [8, 8]);
            assert_eq!(texels.len(), 64);
            for y in 0..8u32 {
                for x in 0..8u32 {
                    let inside = (3..5).contains(&x) && (2..4).contains(&y);
                    let expected = if inside {
                        [0, 255, 0, 255]
                    } else {
                        [255, 0, 0, 255]
                    };
                    assert_eq!(texels[(y * 8 + x) as usize], expected, "texel ({x}, {y})");
                }
            }
            // The token describes the entry.
            assert_eq!(dynamic.size, [8, 8]);
            assert_eq!(dynamic.format, wgpu::TextureFormat::Rgba8UnormSrgb);
        });
    }

    #[test]
    fn rejects_invalid_regions_and_sizes() {
        with_device(|device, queue| {
            let mut cache = TextureCache::new();
            assert_eq!(
                cache.create_dynamic(
                    device,
                    [0, 4],
                    TextureRole::BaseColor,
                    wgpu::FilterMode::Linear
                ),
                Err(DynamicTextureError::EmptySize([0, 4]))
            );
            let dynamic = cache
                .create_dynamic(
                    device,
                    [4, 4],
                    TextureRole::BaseColor,
                    wgpu::FilterMode::Linear,
                )
                .expect("dynamic");
            let big = image(3, 3, [1, 2, 3, 255]);
            assert_eq!(
                cache.write_dynamic(queue, dynamic, [2, 2], &big),
                Err(DynamicTextureError::OutOfBounds {
                    texture: [4, 4],
                    origin: [2, 2],
                    size: [3, 3],
                })
            );
            let small = image(2, 2, [1, 2, 3, 255]);
            assert_eq!(
                cache.write_dynamic_all(queue, dynamic, &small),
                Err(DynamicTextureError::SizeMismatch {
                    texture: [4, 4],
                    image: [2, 2],
                })
            );
            // Overflowing origin is out of bounds, not a wrap.
            assert!(matches!(
                cache.write_dynamic(queue, dynamic, [u32::MAX, 0], &small),
                Err(DynamicTextureError::OutOfBounds { .. })
            ));
        });
    }
}
