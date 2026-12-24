//! Runtime-updatable 2D textures: one GPU texture the game rewrites in place.
//!
//! Fog of war, minimaps and procedural effects need to change a texture every
//! frame without reallocating it. [`TextureCache::create_dynamic`] allocates
//! one entry with `COPY_DST` usage and returns a [`DynamicTexture`] token;
//! [`TextureCache::write_dynamic`] uploads a whole image or a sub-rectangle
//! through `Queue::write_texture`, so the texture object, its view and its
//! bindings stay the same.
//!
//! A dynamic texture belongs to the game, not to the frame's material set:
//! the cache keeps it through eviction until
//! [`TextureCache::remove_dynamic`] releases it. Eviction renumbers the
//! handles of the surviving entries, so the token does not store a handle.
//! The current handle comes from [`TextureCache::dynamic_handle`] and
//! resolves with [`TextureCache::get`]; it binds like any material texture
//! ([`crate::textures::MaterialTextureSet`]), which is what lets a dynamic
//! image feed a sprite or an overlay layer.

use std::sync::atomic::{AtomicU64, Ordering};

use crate::flags::AnisotropyLevel;

use super::{
    CpuImage, GpuTexture, MAX_TEXTURE_EDGE, TextureCache, TextureHandle, TextureRole,
    TextureUploadError, sampler_descriptor_for_role, texture_format_for_role,
};

/// Bytes per RGBA8 texel.
const BYTES_PER_PIXEL: u32 = 4;
/// Source of unique dynamic ids (entries are never deduplicated by content).
static NEXT_DYNAMIC_ID: AtomicU64 = AtomicU64::new(0);

/// Rejected dynamic-texture creation, update or release.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DynamicTextureError {
    /// Both axes must have texels.
    #[error("dynamic texture size {0:?} must be non-zero")]
    EmptySize([u32; 2]),
    /// An edge exceeds the device limit or [`MAX_TEXTURE_EDGE`].
    #[error("dynamic texture size {size:?} exceeds the {limit}-texel edge limit")]
    TooLarge {
        /// Requested size.
        size: [u32; 2],
        /// Largest allowed edge.
        limit: u32,
    },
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
    /// The cache no longer holds the entry: it was released, or the token
    /// belongs to another cache.
    #[error("dynamic texture #{0} is not in the cache")]
    Unbound(u64),
    /// The image itself is invalid.
    #[error("invalid image: {0}")]
    Image(#[from] TextureUploadError),
    /// Another dynamic texture of the renderer already has this name.
    #[error("dynamic texture name {0} is already used")]
    NameTaken(crate::render_targets::RenderTextureId),
    /// No dynamic texture of the renderer has this name.
    #[error("no dynamic texture named {0}")]
    UnknownName(crate::render_targets::RenderTextureId),
}

/// Token of one dynamic texture in a [`TextureCache`].
///
/// Cheap to copy. It holds a stable id, not a cache handle: handles are
/// renumbered whenever eviction drops another entry, while the id keeps
/// naming the same texture for as long as it lives. Resolve the current
/// handle with [`TextureCache::dynamic_handle`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DynamicTexture {
    /// Stable id inside the cache that created the texture.
    pub id: u64,
    /// Size in texels.
    pub size: [u32; 2],
    /// GPU format (from the role).
    pub format: wgpu::TextureFormat,
}

/// Uploads tightly packed RGBA8 `pixels` (`size[0] * size[1]` texels) into
/// `origin` of mip 0 of `texture`.
fn write_rgba8(
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
    origin: [u32; 2],
    size: [u32; 2],
    pixels: &[u8],
) {
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d {
                x: origin[0],
                y: origin[1],
                z: 0,
            },
            aspect: wgpu::TextureAspect::All,
        },
        pixels,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(size[0] * BYTES_PER_PIXEL),
            rows_per_image: Some(size[1]),
        },
        wgpu::Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: 1,
        },
    );
}

/// Largest edge a dynamic texture may have on `device`.
fn edge_limit(device: &wgpu::Device) -> u32 {
    device
        .limits()
        .max_texture_dimension_2d
        .min(MAX_TEXTURE_EDGE)
}

/// Cache key of the dynamic texture with stable id `id`.
///
/// Keys of one kind carry a literal prefix inside the hashed bytes
/// (`"KTX2"`, `"camera-render-target"`), so a dynamic key hashes
/// `"dynamic-texture"` plus the id and never aliases an image content key
/// unless the 64-bit hashes collide.
fn dynamic_key(id: u64) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    "dynamic-texture".hash(&mut hasher);
    id.hash(&mut hasher);
    hasher.finish()
}

impl TextureCache {
    /// Allocates a `size` dynamic texture for `role`, sampled with `filter`.
    ///
    /// The entry has `TEXTURE_BINDING | COPY_DST | COPY_SRC` usage: it can be
    /// sampled, rewritten, and read back by tests. Its texels start as
    /// transparent black. The texture stays in the
    /// cache through eviction until [`Self::remove_dynamic`] releases it.
    ///
    /// # Errors
    ///
    /// [`DynamicTextureError::EmptySize`] for a zero axis,
    /// [`DynamicTextureError::TooLarge`] when an edge exceeds the device
    /// limit or [`MAX_TEXTURE_EDGE`].
    pub fn create_dynamic(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        size: [u32; 2],
        role: TextureRole,
        filter: wgpu::FilterMode,
    ) -> Result<DynamicTexture, DynamicTextureError> {
        if size.contains(&0) {
            return Err(DynamicTextureError::EmptySize(size));
        }
        let limit = edge_limit(device);
        if size[0] > limit || size[1] > limit {
            return Err(DynamicTextureError::TooLarge { size, limit });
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
        // A new texture has undefined contents; clear it so a texture that is
        // sampled before its first write shows transparent black.
        let zeros = vec![0u8; size[0] as usize * size[1] as usize * BYTES_PER_PIXEL as usize];
        write_rgba8(queue, &texture, [0, 0], size, &zeros);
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
            payload_bytes: u64::from(size[0]) * u64::from(size[1]) * u64::from(BYTES_PER_PIXEL),
        };
        let id = NEXT_DYNAMIC_ID.fetch_add(1, Ordering::Relaxed);
        let key = dynamic_key(id);
        self.insert_keyed(key, entry);
        self.pinned.insert(key);
        Ok(DynamicTexture { id, size, format })
    }

    /// Uploads `image` into `origin` of `texture`.
    ///
    /// Only the given rectangle is written; the rest of the texture keeps its
    /// contents. The entry is found by the token's stable id, so writes stay
    /// correct after eviction renumbered the cache handles.
    ///
    /// # Errors
    ///
    /// [`DynamicTextureError::OutOfBounds`] when the image does not fit,
    /// [`DynamicTextureError::Image`] for an invalid image,
    /// [`DynamicTextureError::Unbound`] when the texture was released.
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
        let handle = self
            .dynamic_handle(texture)
            .ok_or(DynamicTextureError::Unbound(texture.id))?;
        let entry = self
            .get(handle)
            .ok_or(DynamicTextureError::Unbound(texture.id))?;
        write_rgba8(queue, &entry.texture, origin, size, image.pixels());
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

    /// Current cache handle of `texture`, for [`Self::get`] and
    /// [`crate::textures::MaterialTextureSet`].
    ///
    /// The handle is valid until the next eviction that drops another entry,
    /// which renumbers handles; resolve it again before binding. `None` when
    /// the texture was released or belongs to another cache.
    pub fn dynamic_handle(&self, texture: DynamicTexture) -> Option<TextureHandle> {
        let key = dynamic_key(texture.id);
        if !self.pinned.contains(&key) {
            return None;
        }
        self.handle_of_key(key)
    }

    /// Releases `texture`: drops its GPU texture and forgets its id.
    ///
    /// Like eviction, this renumbers the handles of the entries after it.
    /// Later writes through the token fail with
    /// [`DynamicTextureError::Unbound`].
    ///
    /// # Errors
    ///
    /// [`DynamicTextureError::Unbound`] when the texture was already released
    /// or belongs to another cache.
    pub fn remove_dynamic(&mut self, texture: DynamicTexture) -> Result<(), DynamicTextureError> {
        let unbound = DynamicTextureError::Unbound(texture.id);
        let handle = self.dynamic_handle(texture).ok_or(unbound)?;
        let key = dynamic_key(texture.id);
        self.pinned.remove(&key);
        self.used.remove(&key);
        self.index.remove(&key);
        self.entries.remove(handle.index());
        for stored in self.index.values_mut() {
            if stored.index() > handle.index() {
                *stored = TextureHandle::from(stored.index() - 1);
            }
        }
        Ok(())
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

/// Dynamic textures of one renderer, registered under material texture names.
///
/// A material samples a dynamic texture the same way it samples a camera
/// output: its [`MaterialRenderTargets`] slot names the texture
/// ([`RenderTextureId`]). The registry keeps the stable token, never a cache
/// handle, so every frame resolves the current handle again through
/// [`TextureCache::dynamic_handle`] after eviction renumbered the cache.
///
/// [`MaterialRenderTargets`]: ornis_assets::material_images::MaterialRenderTargets
/// [`RenderTextureId`]: crate::render_targets::RenderTextureId
#[derive(Debug, Default)]
pub(crate) struct NamedDynamicTextures {
    entries: Vec<(crate::render_targets::RenderTextureId, DynamicTexture)>,
}

impl NamedDynamicTextures {
    /// Token registered under `name`, if any.
    fn token(&self, name: &crate::render_targets::RenderTextureId) -> Option<DynamicTexture> {
        self.entries
            .iter()
            .find(|(known, _)| known == name)
            .map(|(_, texture)| *texture)
    }

    /// Fails when `name` is already registered.
    ///
    /// # Errors
    ///
    /// [`DynamicTextureError::NameTaken`] when `name` is already registered.
    pub(crate) fn ensure_free(
        &self,
        name: &crate::render_targets::RenderTextureId,
    ) -> Result<(), DynamicTextureError> {
        if self.token(name).is_some() {
            return Err(DynamicTextureError::NameTaken(name.clone()));
        }
        Ok(())
    }

    /// Registers an already created `texture` under `name`.
    pub(crate) fn insert(
        &mut self,
        name: crate::render_targets::RenderTextureId,
        texture: DynamicTexture,
    ) {
        self.entries.push((name, texture));
    }

    /// Token registered under `name`.
    ///
    /// # Errors
    ///
    /// [`DynamicTextureError::UnknownName`] when no texture has `name`.
    pub(crate) fn get(
        &self,
        name: &crate::render_targets::RenderTextureId,
    ) -> Result<DynamicTexture, DynamicTextureError> {
        self.token(name)
            .ok_or_else(|| DynamicTextureError::UnknownName(name.clone()))
    }

    /// Releases the texture registered under `name` and forgets the name.
    ///
    /// # Errors
    ///
    /// [`DynamicTextureError::UnknownName`] when no texture has `name`.
    pub(crate) fn remove(
        &mut self,
        cache: &mut TextureCache,
        name: &crate::render_targets::RenderTextureId,
    ) -> Result<(), DynamicTextureError> {
        let texture = self.get(name)?;
        self.entries.retain(|(known, _)| known != name);
        cache.remove_dynamic(texture)
    }

    /// Adds every live named texture to the material `bindings`, resolved to
    /// its current handle. A name a camera texture already binds is kept.
    pub(crate) fn bind(
        &self,
        cache: &TextureCache,
        bindings: &mut crate::render_targets::CameraTextureBindings,
    ) {
        for (name, texture) in &self.entries {
            if let Some(handle) = cache.dynamic_handle(*texture) {
                bindings.insert_if_absent(name.clone(), handle);
            }
        }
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
                    queue,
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
            let entry = cache
                .get(cache.dynamic_handle(dynamic).expect("handle"))
                .expect("entry");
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
                    queue,
                    [0, 4],
                    TextureRole::BaseColor,
                    wgpu::FilterMode::Linear
                ),
                Err(DynamicTextureError::EmptySize([0, 4]))
            );
            let dynamic = cache
                .create_dynamic(
                    device,
                    queue,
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

    /// Uploads a plain cached image so eviction has something to drop.
    fn upload_plain(cache: &mut TextureCache, device: &wgpu::Device, queue: &wgpu::Queue) {
        cache
            .upload_cached(
                device,
                queue,
                &image(2, 2, [9, 9, 9, 255]),
                TextureRole::Normal,
            )
            .expect("upload");
    }

    #[test]
    fn survives_eviction_and_follows_renumbered_handles() {
        with_device(|device, queue| {
            let mut cache = TextureCache::new();
            // A plain image in front of the dynamic texture: dropping it
            // renumbers the dynamic entry from 1 to 0.
            upload_plain(&mut cache, device, queue);
            let dynamic = cache
                .create_dynamic(
                    device,
                    queue,
                    [4, 4],
                    TextureRole::BaseColor,
                    wgpu::FilterMode::Nearest,
                )
                .expect("dynamic");
            let red = image(4, 4, [255, 0, 0, 255]);
            cache
                .write_dynamic_all(queue, dynamic, &red)
                .expect("full write");
            assert_eq!(
                cache.dynamic_handle(dynamic),
                Some(TextureHandle::from_raw(1))
            );

            // Next frame: nothing requests the plain image, and the dynamic
            // texture is not written either.
            cache.begin_use();
            assert!(cache.evict_unused());
            assert_eq!(cache.len(), 1, "only the plain image is evicted");
            let handle = cache.dynamic_handle(dynamic).expect("kept");
            assert_eq!(handle, TextureHandle::from_raw(0));

            // The write lands in the dynamic texture, not in a stale slot.
            let green = image(2, 2, [0, 255, 0, 255]);
            cache
                .write_dynamic(queue, dynamic, [1, 1], &green)
                .expect("region write after eviction");
            let entry = cache.get(handle).expect("entry");
            let texels = read_back(device, queue, &entry.texture, [4, 4]);
            for y in 0..4u32 {
                for x in 0..4u32 {
                    let inside = (1..3).contains(&x) && (1..3).contains(&y);
                    let expected = if inside {
                        [0, 255, 0, 255]
                    } else {
                        [255, 0, 0, 255]
                    };
                    assert_eq!(texels[(y * 4 + x) as usize], expected, "texel ({x}, {y})");
                }
            }
        });
    }

    #[test]
    fn starts_cleared_and_release_unbinds_the_token() {
        with_device(|device, queue| {
            let mut cache = TextureCache::new();
            let dynamic = cache
                .create_dynamic(
                    device,
                    queue,
                    [2, 2],
                    TextureRole::Emissive,
                    wgpu::FilterMode::Linear,
                )
                .expect("dynamic");
            let handle = cache.dynamic_handle(dynamic).expect("handle");
            let entry = cache.get(handle).expect("entry");
            assert_eq!(
                read_back(device, queue, &entry.texture, [2, 2]),
                vec![[0; 4]; 4]
            );
            upload_plain(&mut cache, device, queue);
            assert_eq!(cache.len(), 2);

            cache.remove_dynamic(dynamic).expect("release");
            assert_eq!(cache.len(), 1);
            assert_eq!(cache.dynamic_handle(dynamic), None);
            // The entry behind the released one moved down to its slot.
            assert!(cache.get(TextureHandle::from_raw(0)).is_some());
            let pixel = image(1, 1, [1, 1, 1, 255]);
            assert_eq!(
                cache.write_dynamic(queue, dynamic, [0, 0], &pixel),
                Err(DynamicTextureError::Unbound(dynamic.id))
            );
            assert_eq!(
                cache.remove_dynamic(dynamic),
                Err(DynamicTextureError::Unbound(dynamic.id))
            );
        });
    }

    #[test]
    fn rejects_edges_above_the_device_limit() {
        with_device(|device, queue| {
            let mut cache = TextureCache::new();
            let limit = edge_limit(device);
            let size = [limit + 1, 4];
            assert_eq!(
                cache.create_dynamic(
                    device,
                    queue,
                    size,
                    TextureRole::BaseColor,
                    wgpu::FilterMode::Nearest
                ),
                Err(DynamicTextureError::TooLarge { size, limit })
            );
            assert!(cache.is_empty());
        });
    }

    #[test]
    fn region_check_rejects_overflow_without_a_device() {
        assert_eq!(check_region([4, 4], [1, 1], [3, 3]), Ok(()));
        assert_eq!(
            check_region([4, 4], [2, 0], [3, 1]),
            Err(DynamicTextureError::OutOfBounds {
                texture: [4, 4],
                origin: [2, 0],
                size: [3, 1],
            })
        );
        assert!(check_region([4, 4], [u32::MAX, 0], [1, 1]).is_err());
        assert!(check_region([4, 4], [0, 1], [1, u32::MAX]).is_err());
    }

    #[test]
    fn dynamic_keys_differ_per_id() {
        assert_ne!(dynamic_key(0), dynamic_key(1));
    }
}
