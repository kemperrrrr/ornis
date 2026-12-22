//! Device-local upload and reuse of the material images carried by extraction.

use ornis_assets::material_images::MaterialImages;

use crate::render_targets::CameraTextureBindings;
use crate::textures::{MaterialTextureSet, TextureCache, TextureRole, TextureUploadError};

/// GPU texture cache for material-image payloads from scene extraction.
///
/// The cache belongs to one device and survives across frames. Identical
/// images in the same role reuse a handle, including deferred KTX2 payloads.
#[derive(Default)]
pub struct MaterialImageCache {
    cache: TextureCache,
}

impl MaterialImageCache {
    /// Creates an empty cache.
    pub fn new() -> Self {
        Self::default()
    }

    /// Cache owning the handles returned by [`Self::upload`].
    pub fn textures(&self) -> &TextureCache {
        &self.cache
    }

    /// Mutable cache, used to mark and evict images for one frame.
    pub fn textures_mut(&mut self) -> &mut TextureCache {
        &mut self.cache
    }

    /// Uploads an extracted material table without changing its index order.
    ///
    /// `targets` resolves camera output textures referenced by
    /// [`MaterialImages::render_targets`]; an unknown name leaves that slot
    /// unbound (neutral fallback), like a missing image.
    ///
    /// # Errors
    ///
    /// Returns an error when an image cannot be validated, transcoded or uploaded.
    pub fn upload_table(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        images: &[Option<MaterialImages>],
        targets: &CameraTextureBindings,
    ) -> Result<Vec<Option<MaterialTextureSet>>, TextureUploadError> {
        images
            .iter()
            .map(|entry| {
                entry
                    .as_ref()
                    .map(|images| self.upload(device, queue, images, targets))
                    .transpose()
            })
            .collect()
    }

    /// Uploads the images of one material and preserves its map factors.
    ///
    /// A missing role stays unbound and uses the renderer's neutral fallback.
    /// A role naming a camera output texture binds that texture instead of the
    /// CPU image.
    ///
    /// # Errors
    ///
    /// Returns an error when an image cannot be validated, transcoded or uploaded.
    pub fn upload(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        images: &MaterialImages,
        targets: &CameraTextureBindings,
    ) -> Result<MaterialTextureSet, TextureUploadError> {
        let mut textures = MaterialTextureSet {
            normal_scale: images.normal_scale,
            occlusion_strength: images.occlusion_strength,
            normal_format: images.normal_format,
            ..Default::default()
        };
        for (role, image) in [
            (TextureRole::BaseColor, &images.base_color),
            (TextureRole::MetallicRoughness, &images.metallic_roughness),
            (TextureRole::Emissive, &images.emissive),
            (TextureRole::Normal, &images.normal),
            (TextureRole::Occlusion, &images.occlusion),
        ] {
            if let Some(id) = images.render_targets.get(role) {
                if let Some(handle) = targets.handle(id) {
                    textures.set(role, handle);
                }
                continue;
            }
            if let Some(image) = image {
                let handle = if role == TextureRole::Normal
                    && images.normal_format
                        == ornis_assets::material_images::NormalMapFormat::TwoChannel
                    && let Some(rgba) = image.rgba8()
                {
                    textures.normal_format = crate::textures::NormalMapFormat::Rgb;
                    self.cache.upload_cached(
                        device,
                        queue,
                        &crate::textures::expand_two_channel_normal(rgba),
                        role,
                    )?
                } else {
                    self.cache.upload_image_cached(device, queue, image, role)?
                };
                textures.set(role, handle);
            }
        }
        Ok(textures)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ornis_texture::{CpuImage, TextureImage};

    #[test]
    fn uploads_each_role_and_reuses_identical_images() {
        let Some((device, queue)) = crate::try_headless_device() else {
            eprintln!("SKIP: no wgpu adapter");
            return;
        };
        let image =
            TextureImage::Rgba8(CpuImage::from_rgba8(1, 1, vec![128, 128, 255, 255]).unwrap());
        let images = MaterialImages {
            base_color: Some(image.clone()),
            normal: Some(image),
            normal_scale: 0.4,
            occlusion_strength: 0.7,
            ..Default::default()
        };
        let mut cache = MaterialImageCache::new();
        let none = crate::render_targets::CameraTextureBindings::default();
        let first = cache.upload(&device, &queue, &images, &none).unwrap();
        let second = cache.upload(&device, &queue, &images, &none).unwrap();
        assert_eq!(first, second);
        assert_eq!(cache.textures().len(), 2);
        assert_ne!(first.base_color, first.normal);
        assert_eq!((first.normal_scale, first.occlusion_strength), (0.4, 0.7));
        assert!(first.metallic_roughness.is_none());
        let table = cache
            .upload_table(&device, &queue, &[None, Some(images)], &none)
            .unwrap();
        assert_eq!(table, [None, Some(first)]);
    }
}
