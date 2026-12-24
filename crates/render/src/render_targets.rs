//! Camera output textures: offscreen render targets shared with materials.
//!
//! A `CameraDesc` with `CameraTarget::Texture` renders its view into a
//! named texture instead of the window, and a `MaterialRenderTargets` slot
//! of a material samples that texture by the same name. This module owns the
//! GPU side of that link: `CameraTextures` keeps one texture per name in the
//! material [`TextureCache`](crate::textures::TextureCache) (so the existing
//! bind-group assembly resolves it like any uploaded image) and recreates it
//! on a size or format change *without* changing the name, which is what
//! keeps the material binding alive across a resize.
//!
//! Rendering order is the other half: `CameraPass::from_desc` turns a
//! texture camera into the view-projection of its own output size, and
//! `ordered` sorts the passes by `CameraDesc::order` so a camera showing
//! another camera's texture runs after it. The window camera always runs
//! last (see the submit system), so a texture camera can never sample its own
//! output in the same frame.

use glam::{Mat4, Vec3};
use ornis_assets::scene::{CameraDesc, CameraTextureDesc, RenderTextureFormat};

use crate::camera::{CameraView, camera_view_projection};
use crate::textures::{
    GpuTexture, TextureCache, TextureHandle, TextureRole, sampler_descriptor_for_role,
};

pub use ornis_assets::material_images::MaterialRenderTargets;
pub use ornis_assets::scene::{CameraLayers, RenderTextureId};

/// GPU format of every authored camera texture format.
///
/// A table instead of a `match`: the mapping is data, and a match of
/// enum-to-enum arms collapses with unrelated matches in the DRY analysis.
const CAMERA_TEXTURE_FORMATS: [(RenderTextureFormat, wgpu::TextureFormat); 3] = [
    (
        RenderTextureFormat::Rgba8UnormSrgb,
        wgpu::TextureFormat::Rgba8UnormSrgb,
    ),
    (
        RenderTextureFormat::Rgba8Unorm,
        wgpu::TextureFormat::Rgba8Unorm,
    ),
    (
        RenderTextureFormat::Rgba16Float,
        wgpu::TextureFormat::Rgba16Float,
    ),
];

/// GPU format for an authored camera texture format.
pub fn texture_format(format: RenderTextureFormat) -> wgpu::TextureFormat {
    CAMERA_TEXTURE_FORMATS
        .iter()
        .find_map(|(authored, gpu)| (*authored == format).then_some(*gpu))
        .unwrap_or(wgpu::TextureFormat::Rgba8UnormSrgb)
}

/// Cache key of the camera texture named `id`.
///
/// Distinct from every image content key: render targets are identified by
/// name only, so their entry survives uploads and evictions as long as the
/// camera exists.
pub fn render_target_key(id: &RenderTextureId) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    "camera-render-target".hash(&mut hasher);
    id.hash(&mut hasher);
    hasher.finish()
}

/// One camera output texture tracked by name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CameraTexture {
    /// Name shared with material image slots.
    pub id: RenderTextureId,
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// GPU format.
    pub format: wgpu::TextureFormat,
    /// Bindable entry in the material texture cache.
    pub handle: TextureHandle,
}

/// Set of camera output textures living in one material [`TextureCache`].
///
/// Entries are keyed by [`RenderTextureId`]; [`Self::ensure`] reuses a texture
/// while its authored size and format stay the same and replaces the GPU
/// texture in place when they change. Handles may be renumbered by
/// `TextureCache::evict_unused`, so callers resolve through
/// [`Self::handle`] after eviction instead of storing handles.
#[derive(Debug, Default)]
pub struct CameraTextures {
    textures: Vec<CameraTexture>,
}

impl CameraTextures {
    /// Creates an empty set.
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of tracked textures.
    pub fn len(&self) -> usize {
        self.textures.len()
    }

    /// True when no camera texture is tracked.
    pub fn is_empty(&self) -> bool {
        self.textures.is_empty()
    }

    /// Makes the texture described by `desc` exist in `cache` and returns its
    /// live handle.
    ///
    /// A same-size, same-format entry is reused (just marked live for this
    /// frame). A changed descriptor replaces the GPU texture under the same
    /// name so materials bound to it re-resolve to the new image. `None` when
    /// the extent is zero or beyond the device limit.
    pub fn ensure(
        &mut self,
        device: &wgpu::Device,
        cache: &mut TextureCache,
        desc: &CameraTextureDesc,
    ) -> Option<TextureHandle> {
        let format = texture_format(desc.format);
        if desc.width == 0
            || desc.height == 0
            || desc.width > device.limits().max_texture_dimension_2d
            || desc.height > device.limits().max_texture_dimension_2d
        {
            return None;
        }
        let key = render_target_key(&desc.id);
        let existing = self.textures.iter().position(|entry| entry.id == desc.id);
        if let Some(index) = existing {
            let entry = &self.textures[index];
            let unchanged =
                entry.width == desc.width && entry.height == desc.height && entry.format == format;
            if unchanged && let Some(handle) = cache.handle_of_key(key) {
                // Eviction may have renumbered the entry; the name is the
                // stable identity, so refresh the stored handle.
                cache.mark_key_used(key);
                self.textures[index].handle = handle;
                return Some(handle);
            }
            let handle = cache.insert_keyed(
                key,
                create_render_target(device, desc.width, desc.height, format),
            );
            let entry = &mut self.textures[index];
            entry.width = desc.width;
            entry.height = desc.height;
            entry.format = format;
            entry.handle = handle;
            return Some(handle);
        }
        let handle = cache.insert_keyed(
            key,
            create_render_target(device, desc.width, desc.height, format),
        );
        self.textures.push(CameraTexture {
            id: desc.id.clone(),
            width: desc.width,
            height: desc.height,
            format,
            handle,
        });
        Some(handle)
    }

    /// Drops textures whose cameras disappeared this frame.
    ///
    /// `keep` is the set of names the frame's cameras render into. Their
    /// cache entries age out through the normal `evict_unused` cycle.
    pub fn retain(&mut self, keep: impl Fn(&RenderTextureId) -> bool) {
        self.textures.retain(|entry| keep(&entry.id));
    }

    /// Live handle of the texture named `id`, if tracked and not renumbered
    /// away.
    pub fn handle(&self, cache: &TextureCache, id: &RenderTextureId) -> Option<TextureHandle> {
        self.textures
            .iter()
            .find(|entry| entry.id == *id)
            .and_then(|_| cache.handle_of_key(render_target_key(id)))
    }

    /// Bindings for one material upload: every tracked name resolved to its
    /// current cache handle.
    ///
    /// Owned on purpose: the material cache that will bind these handles is
    /// borrowed mutably during the upload, so the bindings cannot hold a
    /// second borrow of its texture cache.
    pub fn bindings(&self, cache: &TextureCache) -> CameraTextureBindings {
        CameraTextureBindings {
            entries: self
                .textures
                .iter()
                .filter_map(|entry| {
                    Some((
                        entry.id.clone(),
                        cache.handle_of_key(render_target_key(&entry.id))?,
                    ))
                })
                .collect(),
        }
    }
}

/// Resolved name → handle map handed to the material upload.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct CameraTextureBindings {
    entries: Vec<(RenderTextureId, TextureHandle)>,
}

impl CameraTextureBindings {
    /// Cache handle named `id`, if the texture exists.
    pub fn handle(&self, id: &RenderTextureId) -> Option<TextureHandle> {
        self.entries
            .iter()
            .find(|(name, _)| name == id)
            .map(|(_, handle)| *handle)
    }

    /// Adds the texture named `id` unless a camera texture already owns that
    /// name (a camera output wins over a dynamic texture of the same name).
    pub(crate) fn insert_if_absent(&mut self, id: RenderTextureId, handle: TextureHandle) {
        if self.handle(&id).is_none() {
            self.entries.push((id, handle));
        }
    }

    /// True when no camera texture is bound.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// One `Rgba8Unorm*`/`Rgba16Float` texture a camera renders into, with the
/// default view and sampler the material pass binds.
fn create_render_target(
    device: &wgpu::Device,
    width: u32,
    height: u32,
    format: wgpu::TextureFormat,
) -> GpuTexture {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("camera render target"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        // `COPY_SRC` lets a host (or a gate) read the camera image back for
        // screenshots and video (#493).
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let sampler = device.create_sampler(&sampler_descriptor_for_role(
        TextureRole::BaseColor,
        crate::flags::AnisotropyLevel::DEFAULT,
    ));
    GpuTexture {
        texture,
        view,
        sampler,
        role: TextureRole::BaseColor,
        render_target: true,
        width,
        height,
        payload_bytes: 0,
    }
}

/// One camera that renders into a texture before the window view.
#[derive(Debug, Clone, PartialEq)]
pub struct CameraPass {
    /// Authored output texture (name, extent, format).
    pub texture: CameraTextureDesc,
    /// Object layers the camera draws.
    pub layers: u16,
    /// Authored draw order (lower first).
    pub order: i32,
    /// View-projection for the output's aspect ratio.
    pub view_proj: Mat4,
    /// Eye position in world units.
    pub eye: Vec3,
    /// Source entity index, for a deterministic tie-break of equal orders.
    pub entity_index: u32,
}

impl CameraPass {
    /// Camera pass of a texture-target camera, `None` for a window camera.
    pub fn from_desc(desc: &CameraDesc, entity_index: u32) -> Option<Self> {
        let texture = desc.output.texture()?;
        if texture.width == 0 || texture.height == 0 {
            return None;
        }
        let view = CameraView {
            eye: desc.position,
            target: desc.target,
            up: desc.up.get(),
            projection: desc.projection,
            fov: desc.fov,
            near: desc.near,
            far: desc.far,
        };
        let (view_proj, eye) = camera_view_projection(&view, (texture.width, texture.height));
        Some(Self {
            texture,
            layers: desc.layers.mask(),
            order: desc.order,
            view_proj,
            eye,
            entity_index,
        })
    }

    /// Output texture name.
    pub fn id(&self) -> &RenderTextureId {
        &self.texture.id
    }

    /// GPU format of the output.
    pub fn gpu_format(&self) -> wgpu::TextureFormat {
        texture_format(self.texture.format)
    }

    /// Whether this camera draws an object on layer `index`.
    pub fn sees(&self, index: u8) -> bool {
        index <= crate::extraction::RenderLayer::MAX && (self.layers & (1 << index)) != 0
    }
}

/// Passes in draw order: ascending [`CameraPass::order`], entity order on
/// ties. Cameras writing the same texture stay in this order too (the last
/// one wins), which mirrors overlapping window views of #490.
pub fn ordered(mut passes: Vec<CameraPass>) -> Vec<CameraPass> {
    passes.sort_by_key(|pass| (pass.order, pass.entity_index));
    passes
}

#[cfg(test)]
mod tests {
    use super::*;
    use ornis_assets::scene::CameraTextureDesc;

    fn desc(order: i32, id: &str, layers: u16) -> CameraDesc {
        use ornis_assets::scene::CameraTarget;
        CameraDesc {
            output: CameraTarget::Texture {
                id: RenderTextureId::new(id).unwrap(),
                width: 64,
                height: 32,
                format: RenderTextureFormat::Rgba8UnormSrgb,
            },
            order,
            layers: CameraLayers::from_mask(layers),
            ..CameraDesc::default()
        }
    }

    #[test]
    fn pass_uses_the_output_aspect_and_authored_layers() {
        use ornis_assets::scene::CameraTarget;
        let pass = CameraPass::from_desc(&desc(0, "screen", 0b10), 0).unwrap();
        assert_eq!((pass.texture.width, pass.texture.height), (64, 32));
        assert_eq!(pass.gpu_format(), wgpu::TextureFormat::Rgba8UnormSrgb);
        assert!(pass.sees(1));
        assert!(!pass.sees(0));
        assert!(!pass.sees(16), "out-of-range layers are never seen");
        let mut square_desc = desc(0, "screen", u16::MAX);
        square_desc.output = CameraTarget::Texture {
            id: RenderTextureId::new("screen").unwrap(),
            width: 32,
            height: 32,
            format: RenderTextureFormat::Rgba8UnormSrgb,
        };
        let square = CameraPass::from_desc(&square_desc, 0).unwrap();
        assert_ne!(
            pass.view_proj, square.view_proj,
            "aspect reaches the projection"
        );
    }

    #[test]
    fn window_cameras_have_no_pass() {
        assert!(CameraPass::from_desc(&CameraDesc::default(), 0).is_none());
    }

    #[test]
    fn ordering_is_by_order_then_entity() {
        let passes = vec![
            CameraPass::from_desc(&desc(2, "c", u16::MAX), 5).unwrap(),
            CameraPass::from_desc(&desc(-1, "a", u16::MAX), 9).unwrap(),
            CameraPass::from_desc(&desc(2, "b", u16::MAX), 1).unwrap(),
        ];
        let ordered_passes = ordered(passes);
        let ids: Vec<&str> = ordered_passes
            .iter()
            .map(|pass| pass.id().as_str())
            .collect();
        assert_eq!(ids, ["a", "b", "c"]);
    }

    #[test]
    fn format_maps_to_the_gpu_enum() {
        assert_eq!(
            texture_format(RenderTextureFormat::Rgba8UnormSrgb),
            wgpu::TextureFormat::Rgba8UnormSrgb
        );
        assert_eq!(
            texture_format(RenderTextureFormat::Rgba8Unorm),
            wgpu::TextureFormat::Rgba8Unorm
        );
        assert_eq!(
            texture_format(RenderTextureFormat::Rgba16Float),
            wgpu::TextureFormat::Rgba16Float
        );
    }

    #[test]
    fn resize_replaces_the_texture_but_keeps_the_name_bound() {
        let Some((device, _queue)) = crate::try_headless_device() else {
            eprintln!("SKIP: no wgpu adapter");
            return;
        };
        let mut cache = TextureCache::new();
        let mut cameras = CameraTextures::new();
        let desc = |width, height| {
            CameraTextureDesc::new(
                RenderTextureId::new("screen").unwrap(),
                width,
                height,
                RenderTextureFormat::Rgba8UnormSrgb,
            )
            .unwrap()
        };
        let first = cameras.ensure(&device, &mut cache, &desc(64, 32)).unwrap();
        assert_eq!(cameras.len(), 1);
        {
            let texture = cache.get(first).unwrap();
            assert!(texture.render_target);
            assert_eq!((texture.width, texture.height), (64, 32));
            assert_eq!(
                texture.texture.format(),
                wgpu::TextureFormat::Rgba8UnormSrgb
            );
            assert_eq!(
                texture.texture.usage(),
                wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING
                    | wgpu::TextureUsages::COPY_SRC
            );
        }
        // Same descriptor: the handle is reused and the texture is one.
        assert_eq!(
            cameras.ensure(&device, &mut cache, &desc(64, 32)).unwrap(),
            first
        );
        // Resize: the name still resolves, now to the new extent.
        let resized = cameras.ensure(&device, &mut cache, &desc(32, 16)).unwrap();
        let texture = cache.get(resized).unwrap();
        assert_eq!((texture.width, texture.height), (32, 16));
        let bindings = cameras.bindings(&cache);
        assert!(!bindings.is_empty());
        assert_eq!(
            bindings.handle(&RenderTextureId::new("screen").unwrap()),
            Some(resized)
        );
        // A degenerate extent is refused and changes nothing.
        let mut zero = desc(8, 8);
        zero.width = 0;
        assert!(cameras.ensure(&device, &mut cache, &zero).is_none());
        // A camera that disappears drops its texture from the set.
        cameras.retain(|_| false);
        assert!(cameras.is_empty());
    }
}
