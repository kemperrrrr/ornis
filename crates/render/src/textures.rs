// qual:allow(srp, file_length=472) reason: "upload, reuse and eviction are one GPU image cache"
//! GPU upload of glTF texture images (`LoadedImage` → `wgpu` texture).
//!
//! CPU images and material roles are shared with glTF through `ornis-texture`.
//! [`CpuImage`] keeps the RGBA8 API; [`TextureCache::upload_image_cached`]
//! accepts either decoded pixels or deferred KTX2 including authored mips.
//! Sampler parameters and `texCoord` sets are intentionally not carried:
//! import ignores them and upload uses its own defaults.
//!
//! # Storage and lifetime
//!
//! [`GpuTexture`] owns one uploaded image (texture + view + sampler).
//! [`TextureCache`] owns the set: the caller keeps it next to `Renderer3D`
//! (e.g. inside `GpuFrameState`) and hands out `u32` handles. Identical
//! uploads (same role, size and pixels) deduplicate to one entry. There is no
//! snapshot system: like `RenderSubmit`, callers read the component lanes
//! directly (`extract_render_data` canon) and feed images here per frame.
//!
//! # Sampler defaults and the sRGB decision
//!
//! Filtering is trilinear over a full role-aware mip chain; wrapping is `Repeat` on every
//! axis (the glTF default; the import carries no wrap mode), LOD clamps are
//! the full `0.0..=32.0` range, and there is no depth comparison. Each upload
//! stores a sampler at [`AnisotropyLevel::DEFAULT`]. Textured draws do not
//! bind it: they use one shared material sampler owned by the renderer
//! ([`crate::renderer::Renderer3D::material_anisotropy`]). A gate that needs
//! another level creates that sampler itself. The cache key is the image and
//! its role. Shadow and post-process samplers are
//! [`SamplerKind::LinearClamp`] and stay isotropic.
//! Color roles
//! ([`TextureRole::BaseColor`], [`TextureRole::Emissive`]) upload as
//! `Rgba8UnormSrgb`, so the hardware decodes sRGB to linear on sample and the
//! render stays in linear light
//! (the same convention as the composite pass color inputs). The data role
//! ([`TextureRole::MetallicRoughness`], green holds roughness, blue holds
//! metallic) uploads as `Rgba8Unorm`: linear data that must never be
//! decoded. CPU mirrors of both conversions live here
//! ([`sample_albedo_linear`](crate::textures::sample_albedo_linear), [`sample_metallic_roughness`](crate::textures::sample_metallic_roughness)) so tests pin
//! the convention without an adapter.
//!
//! # What this module does not do
//!
//! The scalar `is_metallic` switch is untouched: a bound
//! metallic-roughness texture does not move it, the future shader path
//! samples the texture at runtime instead (UVs already vary through the
//! g-buffer as `input.uv`, so sampling needs only new bindings — no vertex
//! change). Skeleton work needs nothing from textures: texture binds are
//! per-material data, independent of skinning.
//!
//! `KHR_texture_transform` and WebP stay out of scope (the import rejects
//! WebP before decode).

use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};

use crate::flags::{AnisotropyLevel, SamplerKind};

/// Scale from an 8-bit channel to unit float.
const U8_TO_UNIT: f32 = 255.0;
/// sRGB IEC 61966-2-1 linear/power junction (normalized channel).
const SRGB_LINEAR_THRESHOLD: f32 = 0.04045;
/// Reciprocal of the sRGB linear-segment slope.
const SRGB_LINEAR_SLOPE: f32 = 12.92;
/// sRGB power-segment offset (numerator).
const SRGB_POWER_OFFSET: f32 = 0.055;
/// sRGB power-segment scale (denominator).
const SRGB_POWER_SCALE: f32 = 1.055;
/// sRGB power-segment exponent.
const SRGB_POWER_GAMMA: f32 = 2.4;

pub use ornis_texture::{CpuImage, MAX_TEXTURE_EDGE, TextureRole, TextureUploadError};

/// GPU format for `role`: sRGB for color roles, linear for the data role.
///
/// [`TextureRole::BaseColor`] and [`TextureRole::Emissive`] are sRGB-encoded
/// color, so they upload as `Rgba8UnormSrgb` and the hardware decodes to
/// linear on sample. [`TextureRole::MetallicRoughness`] is linear
/// roughness/metallic data, so it uploads as `Rgba8Unorm` and is never
/// decoded. Pure (no GPU access).
pub fn texture_format_for_role(role: TextureRole) -> wgpu::TextureFormat {
    match role {
        TextureRole::BaseColor | TextureRole::Emissive => wgpu::TextureFormat::Rgba8UnormSrgb,
        TextureRole::MetallicRoughness | TextureRole::Normal | TextureRole::Occlusion => {
            wgpu::TextureFormat::Rgba8Unorm
        }
    }
}

/// Upload sampler for `role` at `anisotropy` (all roles share the defaults
/// today).
///
/// Linear `mag`/`min` and mip filtering, `Repeat` wrapping on every axis (the
/// glTF default — the import carries no wrap mode), full LOD range, the
/// requested [`AnisotropyLevel`] (`2` or more requires the linear filters
/// above — they are always set), no depth comparison. Pure (no GPU access);
/// the label is `None` so the descriptor is `'static`.
pub fn sampler_descriptor_for_role(
    role: TextureRole,
    anisotropy: AnisotropyLevel,
) -> wgpu::SamplerDescriptor<'static> {
    let _ = role;
    SamplerKind::LinearRepeat(anisotropy).descriptor()
}

/// Decodes one sRGB-encoded channel byte to linear light.
///
/// This is what the hardware does on sample for the sRGB formats above
/// (exact transfer function, not the `pow(c, 2.2)` approximation): below the
/// `0.04045` junction the curve is linear (`c / 12.92`), above it is the
/// `((c + 0.055) / 1.055) ^ 2.4` power. Pure CPU mirror for tests.
pub fn srgb_channel_to_linear(byte: u8) -> f32 {
    let c = f32::from(byte) / U8_TO_UNIT;
    if c <= SRGB_LINEAR_THRESHOLD {
        c / SRGB_LINEAR_SLOPE
    } else {
        ((c + SRGB_POWER_OFFSET) / SRGB_POWER_SCALE).powf(SRGB_POWER_GAMMA)
    }
}

/// Samples one albedo/emissive texel as linear RGBA.
///
/// RGB channels decode via [`srgb_channel_to_linear`] (what the `Srgb`
/// format does in hardware); alpha is linear (`a / 255`). Pure CPU mirror
/// of texel-center `Nearest` sampling.
pub fn sample_albedo_linear(texel: [u8; 4]) -> [f32; 4] {
    [
        srgb_channel_to_linear(texel[0]),
        srgb_channel_to_linear(texel[1]),
        srgb_channel_to_linear(texel[2]),
        f32::from(texel[3]) / U8_TO_UNIT,
    ]
}

/// Samples one metallic-roughness texel as `(roughness, metallic)`.
///
/// Green holds roughness, blue holds metallic; both are linear data, so the
/// channels scale by `1/255` with no sRGB decode (red/alpha are ignored).
/// Pure CPU mirror of texel-center `Nearest` sampling.
pub fn sample_metallic_roughness(texel: [u8; 4]) -> (f32, f32) {
    (
        f32::from(texel[1]) / U8_TO_UNIT,
        f32::from(texel[2]) / U8_TO_UNIT,
    )
}

/// Deterministic content key of one upload (role + size + pixels).
///
/// Dedup key for [`TextureCache::upload_cached`]: identical images under the
/// same role share one GPU entry (a color image and a data image with equal
/// bytes must not alias — their formats differ). Anisotropy is a renderer
/// setting, not part of this key. Same hashing discipline as
/// `mesh_upload::soup_hash`.
pub fn texture_cache_key(image: &CpuImage, role: TextureRole) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    role.hash(&mut hasher);
    image.width.hash(&mut hasher);
    image.height.hash(&mut hasher);
    image.content_id().hash(&mut hasher);
    hasher.finish()
}

/// One uploaded image: texture plus its view and sampler.
///
/// The view and sampler are created from the texture at upload; all three
/// live and die together with this owner (see the module docs for the
/// cache-level lifetime).
pub struct GpuTexture {
    /// Device texture holding the image bytes.
    pub texture: wgpu::Texture,
    /// Default view of [`GpuTexture::texture`].
    pub view: wgpu::TextureView,
    /// Sampler built from [`sampler_descriptor_for_role`] at
    /// [`AnisotropyLevel::DEFAULT`]. The textured-forward pass does not bind
    /// it; a test that needs another level creates its own sampler.
    pub sampler: wgpu::Sampler,
    /// Role the image was uploaded under (selects format and binding).
    pub role: TextureRole,
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Exact sum of uploaded mip payloads, excluding driver allocation overhead.
    pub payload_bytes: u64,
}

/// Uploads `image` under `role`: texture + view + sampler.
///
/// The texture uses [`texture_format_for_role`] with `TEXTURE_BINDING |
/// `COPY_DST` usage and a complete mip chain. Queue writes use tight rows
/// (unlike buffer copies, they need no 256-byte alignment). The sampler is
/// [`sampler_descriptor_for_role`] at [`AnisotropyLevel::DEFAULT`].
///
/// # Errors
///
/// Returns [`TextureUploadError`] when `image` fails validation — no GPU
/// object is created.
pub fn upload_texture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    image: &CpuImage,
    role: TextureRole,
) -> Result<GpuTexture, TextureUploadError> {
    let levels = ornis_texture::TextureLevels::from_rgba8(image, role)?;
    crate::texture_upload::upload_levels(device, queue, &levels, role)
}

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
/// The volume counterpart of [`GpuTexture`]: `texture_3d` is a different view
/// dimension and image dimension, not a different format.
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

/// Bytes per RGBA8 texel.
const RGBA8_BYTES: u32 = 4;

/// Checks `size` against `device`'s limits and `data`'s length.
fn validate_volume(
    device: &wgpu::Device,
    size: VolumeSize,
    data: &[u8],
) -> Result<(), TextureUploadError> {
    if size.width == 0 || size.height == 0 || size.depth == 0 {
        return Err(TextureUploadError::EmptyDimensions {
            width: size.width,
            height: size.height,
        });
    }
    let limit = device.limits().max_texture_dimension_3d;
    if size.width > limit || size.height > limit || size.depth > limit {
        return Err(TextureUploadError::ImageTooLarge {
            width: size.width,
            height: size.height,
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
/// # Errors
///
/// [`TextureUploadError::PixelLengthMismatch`] when `data` does not match the
/// volume.
pub fn write_volume(
    queue: &wgpu::Queue,
    volume: &GpuTexture3d,
    data: &[u8],
) -> Result<(), TextureUploadError> {
    let expected = volume.size.payload_bytes();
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
            bytes_per_row: Some(volume.size.width * RGBA8_BYTES),
            rows_per_image: Some(volume.size.height),
        },
        wgpu::Extent3d {
            width: volume.size.width,
            height: volume.size.height,
            depth_or_array_layers: volume.size.depth,
        },
    );
    Ok(())
}

/// Handle of one uploaded image in [`TextureCache`]: entry index.
///
/// Newtype over `u32` so texture handles never mix with material indices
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

/// Owner of the frame's uploaded images, with content dedup.
///
/// The caller (e.g. next to `Renderer3D` in `GpuFrameState`) owns one cache;
/// entries live as long as it does. Handles are entry indices. Uploads go
/// through [`TextureCache::upload_cached`] so identical images share one
/// GPU texture; [`TextureCache::get`] resolves a handle for bind-group
/// assembly. No snapshot system is involved — callers feed lane-read images
/// (the `RenderSubmit` direct-read canon) straight in.
#[derive(Default)]
pub struct TextureCache {
    /// Uploaded entries, in upload order (the handle is the index).
    entries: Vec<GpuTexture>,
    /// Content key ([`texture_cache_key`]) to entry index.
    index: HashMap<u64, TextureHandle>,
    /// Keys requested since [`Self::begin_use`].
    used: HashSet<u64>,
}

impl TextureCache {
    /// Creates an empty cache.
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            index: HashMap::new(),
            used: HashSet::new(),
        }
    }

    /// Starts a frame's set of live images. Call [`Self::evict_unused`] after uploads.
    ///
    /// Crate-internal: [`Self::evict_unused`] renumbers handles, so an
    /// external holder of a [`TextureHandle`] could resolve a stale index to
    /// a different image.
    pub(crate) fn begin_use(&mut self) {
        self.used.clear();
    }

    /// Drops GPU images that this frame did not request.
    ///
    /// Returns whether handles were renumbered. Survivors keep their relative
    /// order, so the new indices do not depend on `HashMap` iteration.
    /// A key is live only after a successful upload, so a failed upload cannot
    /// hide an unused entry by padding the used-set length. There is no
    /// hysteresis: an image that disappears for one frame is dropped and
    /// re-uploaded when it returns.
    pub(crate) fn evict_unused(&mut self) -> bool {
        if self.index.keys().all(|key| self.used.contains(key)) {
            return false;
        }
        let old = std::mem::take(&mut self.entries);
        let old_index = std::mem::take(&mut self.index);
        let mut slots: Vec<Option<GpuTexture>> = old.into_iter().map(Some).collect();
        let mut kept = Vec::new();
        for (key, handle) in old_index {
            if !self.used.contains(&key) {
                continue;
            }
            let Some(entry) = slots.get_mut(handle.index()).and_then(Option::take) else {
                continue;
            };
            kept.push((handle.index(), key, entry));
        }
        kept.sort_by_key(|(index, _, _)| *index);
        let mut entries = Vec::new();
        let mut index = HashMap::new();
        for (_, key, entry) in kept {
            let new_handle = TextureHandle::from(entries.len());
            entries.push(entry);
            index.insert(key, new_handle);
        }
        self.entries = entries;
        self.index = index;
        true
    }

    /// Number of uploaded entries.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// True when no entry has been uploaded yet.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Resolves a handle from [`TextureCache::upload_cached`], if live.
    pub fn get(&self, handle: TextureHandle) -> Option<&GpuTexture> {
        self.entries.get(handle.index())
    }

    /// Uploads `image` under `role`, or reuses the identical entry.
    ///
    /// On a content hit ([`texture_cache_key`]) no GPU work happens and the
    /// existing handle returns; on a miss the image uploads via
    /// [`upload_texture`] and the new handle returns. The frame samples with
    /// the renderer's material sampler, not [`GpuTexture::sampler`].
    ///
    /// # Errors
    ///
    /// Returns [`TextureUploadError`] when `image` fails validation —
    /// failures never populate the cache, so a retry re-attempts the upload.
    pub fn upload_cached(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        image: &CpuImage,
        role: TextureRole,
    ) -> Result<TextureHandle, TextureUploadError> {
        image.validate()?;
        let key = texture_cache_key(image, role);
        if let Some(handle) = self.index.get(&key) {
            self.used.insert(key);
            return Ok(*handle);
        }
        let entry = upload_texture(device, queue, image, role)?;
        let handle = TextureHandle::from(self.entries.len());
        self.entries.push(entry);
        self.index.insert(key, handle);
        self.used.insert(key);
        Ok(handle)
    }

    /// Uploads a glTF image without losing KTX2 mips or eagerly expanding Basis data.
    /// Content and role determine identity. Repeated calls do not transcode
    /// again. Like RGBA uploads, a cache belongs to one device.
    ///
    /// # Errors
    /// Failed validation/transcoding/uploads never insert a cache entry.
    pub fn upload_image_cached(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        image: &ornis_texture::TextureImage,
        role: TextureRole,
    ) -> Result<TextureHandle, TextureUploadError> {
        if let Some(image) = image.rgba8() {
            return self.upload_cached(device, queue, image, role);
        }
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        // Separate encoded container keys from legacy RGBA content keys.
        "KTX2".hash(&mut hasher);
        role.hash(&mut hasher);
        image.hash(&mut hasher);
        let key = hasher.finish();
        if let Some(handle) = self.index.get(&key) {
            self.used.insert(key);
            return Ok(*handle);
        }
        let entry = crate::texture_upload::upload_image(device, queue, image, role)?;
        let handle = TextureHandle::from(self.entries.len());
        self.entries.push(entry);
        self.index.insert(key, handle);
        self.used.insert(key);
        Ok(handle)
    }
}

/// Tangent-space normal layout. One definition, shared with scene files.
pub use ornis_assets::material_images::NormalMapFormat;

/// Decodes a linear sampled texel using the same scale and format as the shaders.
// qual:api — CPU reference for the shader; the normal-map tests are the gate
pub fn decode_normal_format(
    format: NormalMapFormat,
    texel: [f32; 3],
    normal_scale: f32,
) -> [f32; 3] {
    if format == NormalMapFormat::TwoChannel {
        let x = texel[0] * 2.0 - 1.0;
        let y = texel[1] * 2.0 - 1.0;
        let z = (1.0 - x * x - y * y).max(0.0).sqrt();
        return normalize_tangent([x * normal_scale, y * normal_scale, z]);
    }
    ornis_texture::decode_normal_map(texel, normal_scale)
}

fn normal_shader_flag(format: NormalMapFormat) -> f32 {
    match format {
        NormalMapFormat::Rgb => 0.0,
        NormalMapFormat::TwoChannel => 1.0,
    }
}

/// Writes reconstructed Z into an RGBA8 two-channel normal before RGB mips.
pub(crate) fn expand_two_channel_normal(
    image: &ornis_texture::CpuImage,
) -> ornis_texture::CpuImage {
    const BYTE_MAX: f32 = 255.0;
    const RGBA_BYTES: usize = 4;
    const UNORM_HALF: f32 = 0.5;
    let mut pixels = image.pixels().to_vec();
    for texel in pixels.chunks_exact_mut(RGBA_BYTES) {
        let x = texel[0] as f32 / BYTE_MAX * 2.0 - 1.0;
        let y = texel[1] as f32 / BYTE_MAX * 2.0 - 1.0;
        let z = (1.0 - x * x - y * y).max(0.0).sqrt();
        texel[2] = ((z * UNORM_HALF + UNORM_HALF) * BYTE_MAX).round() as u8;
        texel[3] = BYTE_MAX as u8;
    }
    ornis_texture::CpuImage::new(image.width, image.height, pixels)
        .with_source_channels(image.source_channels)
}

fn normalize_tangent(value: [f32; 3]) -> [f32; 3] {
    let len = (value[0] * value[0] + value[1] * value[1] + value[2] * value[2]).sqrt();
    if len <= f32::EPSILON {
        return [0.0, 0.0, 1.0];
    }
    [value[0] / len, value[1] / len, value[2] / len]
}

/// Per-material texture bind: optional cache handle per [`TextureRole`].
///
/// Pairs with one `OpenPBRMaterial` table entry: `None` means the slot is
/// unbound and the scalar factor stands alone (legacy path, pixel-identical
/// — textured materials are new paths only). The metallic-roughness handle,
/// when set, is sampled by the shader at runtime; it never moves the scalar
/// `is_metallic` switch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialTextureSet {
    /// Handle of the albedo image ([`TextureRole::BaseColor`]), if bound.
    pub base_color: Option<TextureHandle>,
    /// Handle of the roughness/metallic image
    /// ([`TextureRole::MetallicRoughness`]), if bound.
    pub metallic_roughness: Option<TextureHandle>,
    /// Handle of the emission image ([`TextureRole::Emissive`]), if bound.
    pub emissive: Option<TextureHandle>,
    /// Tangent-space normal map ([`TextureRole::Normal`]), if bound.
    pub normal: Option<TextureHandle>,
    /// Encoding of the normal map; glTF maps use [`NormalMapFormat::Rgb`].
    pub normal_format: NormalMapFormat,
    /// Occlusion map ([`TextureRole::Occlusion`]), if bound. Red channel.
    pub occlusion: Option<TextureHandle>,
    /// glTF `normalScale`. Ignored when [`Self::normal`] is unbound (the
    /// pass then uses scale `0`, which is an exact geometric normal).
    pub normal_scale: f32,
    /// glTF `occlusionTexture.strength`. A white fallback or strength `0`
    /// leaves ambient and IBL unchanged.
    pub occlusion_strength: f32,
}

impl MaterialTextureSet {
    /// Binds `handle` to the `role` slot, replacing any previous bind.
    pub fn set(&mut self, role: TextureRole, handle: TextureHandle) {
        match role {
            TextureRole::BaseColor => self.base_color = Some(handle),
            TextureRole::MetallicRoughness => self.metallic_roughness = Some(handle),
            TextureRole::Emissive => self.emissive = Some(handle),
            TextureRole::Normal => self.normal = Some(handle),
            TextureRole::Occlusion => self.occlusion = Some(handle),
        }
    }

    /// Returns the handle bound to the `role` slot, if any.
    pub fn binding(&self, role: TextureRole) -> Option<TextureHandle> {
        match role {
            TextureRole::BaseColor => self.base_color,
            TextureRole::MetallicRoughness => self.metallic_roughness,
            TextureRole::Emissive => self.emissive,
            TextureRole::Normal => self.normal,
            TextureRole::Occlusion => self.occlusion,
        }
    }

    /// True when no slot is bound (legacy scalar-only material).
    pub fn is_empty(&self) -> bool {
        self.base_color.is_none()
            && self.metallic_roughness.is_none()
            && self.emissive.is_none()
            && self.normal.is_none()
            && self.occlusion.is_none()
    }

    /// Scale, occlusion strength, normal format flag and a reserved lane.
    /// A missing cache entry uses the same neutral factors as an unbound slot.
    pub(crate) fn map_factors(&self, cache: &TextureCache) -> [f32; 4] {
        let live = |role| {
            self.binding(role)
                .and_then(|handle| cache.get(handle))
                .is_some_and(|texture| texture.role == role)
        };
        [
            if live(TextureRole::Normal) {
                self.normal_scale
            } else {
                0.0
            },
            if live(TextureRole::Occlusion) {
                self.occlusion_strength
            } else {
                0.0
            },
            if live(TextureRole::Normal) {
                normal_shader_flag(self.normal_format)
            } else {
                0.0
            },
            0.0,
        ]
    }
}

impl Default for MaterialTextureSet {
    /// No images. Scale and strength are the glTF defaults (`1`); an unbound
    /// normal slot still shades with scale `0` so the geometric normal is exact.
    fn default() -> Self {
        Self {
            base_color: None,
            metallic_roughness: None,
            emissive: None,
            normal: None,
            normal_format: NormalMapFormat::default(),
            occlusion: None,
            normal_scale: 1.0,
            occlusion_strength: 1.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid_image(width: u32, height: u32, texel: [u8; 4]) -> CpuImage {
        CpuImage::new(
            width,
            height,
            texel
                .iter()
                .cycle()
                .take(width as usize * height as usize * 4)
                .copied()
                .collect::<Vec<_>>(),
        )
    }

    #[test]
    fn rejects_empty_oversize_and_mismatched_images() {
        assert!(matches!(
            CpuImage::from_rgba8(0, 4, Vec::new()),
            Err(TextureUploadError::EmptyDimensions { .. })
        ));
        assert!(matches!(
            CpuImage::from_rgba8(4, 0, Vec::new()),
            Err(TextureUploadError::EmptyDimensions { .. })
        ));
        assert!(matches!(
            CpuImage::from_rgba8(MAX_TEXTURE_EDGE + 1, 1, vec![0; 4]),
            Err(TextureUploadError::ImageTooLarge { .. })
        ));
        assert!(matches!(
            CpuImage::from_rgba8(2, 2, vec![0; 15]),
            Err(TextureUploadError::PixelLengthMismatch { .. })
        ));
        assert!(matches!(
            CpuImage::from_rgba8(2, 2, vec![0; 17]),
            Err(TextureUploadError::PixelLengthMismatch { .. })
        ));
        // Exact fit validates.
        assert!(CpuImage::from_rgba8(2, 2, vec![9; 16]).is_ok());
        // Display strings carry the mismatched sizes.
        let error = TextureUploadError::PixelLengthMismatch {
            expected: 16,
            actual: 15,
        };
        assert_eq!(
            error.to_string(),
            "texture pixel length mismatch: expected 16, got 15"
        );
    }

    #[test]
    fn format_decision_color_is_srgb_data_is_linear() {
        // Albedo and emission are sRGB color: hardware decodes to linear.
        assert_eq!(
            texture_format_for_role(TextureRole::BaseColor),
            wgpu::TextureFormat::Rgba8UnormSrgb
        );
        assert_eq!(
            texture_format_for_role(TextureRole::Emissive),
            wgpu::TextureFormat::Rgba8UnormSrgb
        );
        // Roughness/metallic is linear data: uploading it as sRGB would
        // corrupt both channels on sample, so it stays `Unorm`.
        assert_eq!(
            texture_format_for_role(TextureRole::MetallicRoughness),
            wgpu::TextureFormat::Rgba8Unorm
        );
    }

    #[test]
    fn sampler_defaults_are_linear_repeat() {
        // All roles share the upload defaults today (glTF samplers and
        // `texCoord` sets are ignored on import by design).
        for role in [
            TextureRole::BaseColor,
            TextureRole::MetallicRoughness,
            TextureRole::Emissive,
        ] {
            let sampler = sampler_descriptor_for_role(role, AnisotropyLevel::DEFAULT);
            assert_eq!(sampler.mag_filter, wgpu::FilterMode::Linear);
            assert_eq!(sampler.min_filter, wgpu::FilterMode::Linear);
            assert_eq!(sampler.mipmap_filter, wgpu::MipmapFilterMode::Linear);
            assert_eq!(sampler.address_mode_u, wgpu::AddressMode::Repeat);
            assert_eq!(sampler.address_mode_v, wgpu::AddressMode::Repeat);
            assert_eq!(sampler.address_mode_w, wgpu::AddressMode::Repeat);
            assert_eq!(sampler.lod_min_clamp, 0.0);
            assert_eq!(sampler.lod_max_clamp, 32.0);
            assert_eq!(sampler.compare, None);
            assert_eq!(sampler.anisotropy_clamp, AnisotropyLevel::DEFAULT.get());
        }
    }

    #[test]
    fn anisotropy_level_clamps_and_clamp_kinds_stay_isotropic() {
        // Requests saturate instead of failing, so a settings value needs no
        // range check of its own (`0` is off, overshoot is the ceiling).
        assert_eq!(AnisotropyLevel::new(0), AnisotropyLevel::OFF);
        assert_eq!(AnisotropyLevel::new(1), AnisotropyLevel::OFF);
        assert_eq!(AnisotropyLevel::new(8).get(), 8);
        // The ceiling is 16: 16 stays, 17 saturates. A threshold mutated
        // from 16 to anything above 17 would let 17 through.
        assert_eq!(AnisotropyLevel::new(16), AnisotropyLevel::DEFAULT);
        assert_eq!(AnisotropyLevel::new(16).get(), 16);
        assert_eq!(AnisotropyLevel::new(17), AnisotropyLevel::DEFAULT);
        assert_eq!(AnisotropyLevel::new(17).get(), 16);
        assert_eq!(AnisotropyLevel::new(u16::MAX), AnisotropyLevel::DEFAULT);
        assert_eq!(AnisotropyLevel::DEFAULT.get(), 16);
        // The requested level reaches the descriptor, and every filter stays
        // linear: `wgpu` rejects anisotropy above 1 with a nearest filter.
        let requested = SamplerKind::LinearRepeat(AnisotropyLevel::new(8)).descriptor();
        assert_eq!(requested.anisotropy_clamp, 8);
        for sampler in [
            requested,
            SamplerKind::LinearRepeat(AnisotropyLevel::OFF).descriptor(),
        ] {
            assert_eq!(sampler.mag_filter, wgpu::FilterMode::Linear);
            assert_eq!(sampler.min_filter, wgpu::FilterMode::Linear);
            assert_eq!(sampler.mipmap_filter, wgpu::MipmapFilterMode::Linear);
        }
        // Post/shadows keep the isotropic clamp kind (no level to carry).
        assert_eq!(
            SamplerKind::LinearClamp.descriptor().anisotropy_clamp,
            AnisotropyLevel::OFF.get()
        );
    }

    #[test]
    fn srgb_to_linear_spot_values() {
        // Junction points of the exact transfer function.
        assert_eq!(srgb_channel_to_linear(0), 0.0);
        assert_eq!(srgb_channel_to_linear(255), 1.0);
        // Linear segment just below the junction (`10/255 ≈ 0.039 < 0.04045`).
        let low = srgb_channel_to_linear(10);
        assert!((low - (10.0 / 255.0) / 12.92).abs() < 1e-6, "{low}");
        // Power segment: mid-gray lands near 0.214, never near the
        // `pow(c, 2.2)` approximation drift for dark values (black stays 0).
        let mid = srgb_channel_to_linear(128);
        assert!((mid - 0.2159).abs() < 1e-3, "{mid}");
        assert!(srgb_channel_to_linear(1) > 0.0, "dark values stay nonzero");
    }

    #[test]
    fn metallic_roughness_samples_green_blue_linear() {
        // (G, B) = (roughness, metallic); red/alpha ignored, no sRGB decode.
        assert_eq!(
            sample_metallic_roughness([9, 255, 0, 200]),
            (1.0, 0.0),
            "full roughness, dielectric"
        );
        assert_eq!(
            sample_metallic_roughness([9, 0, 255, 200]),
            (0.0, 1.0),
            "smooth metal"
        );
        let (roughness, metallic) = sample_metallic_roughness([0, 128, 64, 255]);
        assert!((roughness - 128.0 / 255.0).abs() < 1e-6);
        assert!((metallic - 64.0 / 255.0).abs() < 1e-6);
    }

    #[test]
    fn albedo_samples_decode_srgb_to_linear() {
        // Pure red: R decodes to 1, G/B stay 0, alpha stays linear.
        assert_eq!(sample_albedo_linear([255, 0, 0, 255]), [1.0, 0.0, 0.0, 1.0]);
        // Half alpha is linear (never sRGB-decoded).
        let sampled = sample_albedo_linear([255, 255, 255, 128]);
        assert_eq!(sampled[..3], [1.0, 1.0, 1.0]);
        assert!((sampled[3] - 128.0 / 255.0).abs() < 1e-6);
        // Mid-gray decodes through the power segment, not `c/255`.
        let gray = sample_albedo_linear([128, 128, 128, 255]);
        assert!((gray[0] - 0.2159).abs() < 1e-3, "{gray:?}");
    }

    #[test]
    fn upload_path_validates_then_samples_without_adapter() {
        // Adapter-free upload→sample round trip: a 2×2 RGBA8 image (the
        // `LoadedImage` contract) validates, then every texel samples
        // through the same mirrors the GPU path uses — albedo through the
        // sRGB decode, metallic-roughness through the linear (G, B) pick.
        let rgba: Vec<u8> = vec![
            255, 0, 0, 255, //
            0, 255, 0, 255, //
            0, 0, 255, 255, //
            18, 128, 64, 128,
        ];
        let image = CpuImage::from_rgba8(2, 2, rgba).expect("valid 2x2");
        assert_eq!(image.texel(0, 0), Some([255, 0, 0, 255]));
        assert_eq!(image.texel(1, 1), Some([18, 128, 64, 128]));
        assert_eq!(image.texel(2, 0), None, "out of bounds");
        // Albedo role: red texel decodes to linear red.
        let red = sample_albedo_linear(image.texel(0, 0).expect("red"));
        assert_eq!(red, [1.0, 0.0, 0.0, 1.0]);
        // Data role: (G, B) = (128/255 roughness, 64/255 metallic), linear.
        let (roughness, metallic) = sample_metallic_roughness(image.texel(1, 1).expect("data"));
        assert!((roughness - 128.0 / 255.0).abs() < 1e-6);
        assert!((metallic - 64.0 / 255.0).abs() < 1e-6);
        // The GPU formats/staging behind this path stay pinned above, so a
        // future adapter run samples the same values the CPU mirrors give.
        assert_eq!(
            texture_format_for_role(TextureRole::BaseColor),
            wgpu::TextureFormat::Rgba8UnormSrgb
        );
        assert_eq!(
            texture_format_for_role(TextureRole::MetallicRoughness),
            wgpu::TextureFormat::Rgba8Unorm
        );
    }

    #[test]
    fn source_channels_does_not_split_identical_uploads() {
        // The cache stores uploaded RGBA bytes; a two-channel source that
        // expanded to the same RGBA is the same GPU texture. `source_channels`
        // only selects the normal decode format in `MaterialTextureSet`, so it
        // must not create a second cache entry.
        let rgba = solid_image(2, 2, [10, 20, 30, 40]);
        let two_channel = rgba.clone().with_source_channels(2);
        assert_ne!(rgba, two_channel, "the metadata still distinguishes them");
        assert_eq!(
            texture_cache_key(&rgba, TextureRole::Normal),
            texture_cache_key(&two_channel, TextureRole::Normal)
        );
    }

    #[test]
    fn cache_key_is_stable_and_role_sensitive() {
        let image = solid_image(2, 2, [10, 20, 30, 40]);
        let role = TextureRole::BaseColor;
        assert_eq!(
            texture_cache_key(&image, role),
            texture_cache_key(&image, role),
            "stable across calls"
        );
        assert_ne!(
            texture_cache_key(&image, role),
            texture_cache_key(&image, TextureRole::MetallicRoughness),
            "same bytes under another role must not alias (formats differ)"
        );
        assert_ne!(
            texture_cache_key(&image, role),
            texture_cache_key(&solid_image(2, 2, [11, 20, 30, 40]), role),
            "one byte flips the key"
        );
    }

    #[test]
    fn material_set_binds_per_role_and_starts_empty() {
        let mut set = MaterialTextureSet::default();
        assert!(set.is_empty(), "untextured materials bind nothing");
        assert_eq!(set.binding(TextureRole::BaseColor), None);
        set.set(TextureRole::BaseColor, TextureHandle::from_raw(0));
        set.set(TextureRole::MetallicRoughness, TextureHandle::from_raw(2));
        set.set(TextureRole::Emissive, TextureHandle::from_raw(5));
        assert!(!set.is_empty());
        assert_eq!(
            set.binding(TextureRole::BaseColor),
            Some(TextureHandle::from_raw(0))
        );
        assert_eq!(
            set.binding(TextureRole::MetallicRoughness),
            Some(TextureHandle::from_raw(2))
        );
        assert_eq!(
            set.binding(TextureRole::Emissive),
            Some(TextureHandle::from_raw(5))
        );
        // Rebinding replaces (one slot per role, never a list).
        set.set(TextureRole::BaseColor, TextureHandle::from_raw(7));
        assert_eq!(
            set.binding(TextureRole::BaseColor),
            Some(TextureHandle::from_raw(7))
        );
    }

    #[test]
    fn empty_cache_resolves_nothing() {
        let cache = TextureCache::new();
        assert!(cache.is_empty());
        assert_eq!(cache.len(), 0);
        assert!(cache.get(TextureHandle::from_raw(0)).is_none());
    }

    #[test]
    fn missing_map_handles_have_neutral_factors() {
        let cache = TextureCache::new();
        let textures = MaterialTextureSet {
            normal: Some(TextureHandle::from_raw(1)),
            occlusion: Some(TextureHandle::from_raw(2)),
            normal_scale: 2.0,
            normal_format: NormalMapFormat::TwoChannel,
            occlusion_strength: 0.5,
            ..Default::default()
        };
        assert_eq!(textures.map_factors(&cache), [0.0; 4]);
    }

    #[test]
    fn normal_formats_decode_explicitly() {
        assert_eq!(NormalMapFormat::default(), NormalMapFormat::Rgb);
        assert_eq!(
            decode_normal_format(NormalMapFormat::Rgb, [0.5, 0.5, 0.0], 1.0),
            [0.0, 0.0, -1.0]
        );
        assert_eq!(
            decode_normal_format(NormalMapFormat::TwoChannel, [0.5, 0.5, 0.0], 1.0),
            [0.0, 0.0, 1.0]
        );
        let xy = decode_normal_format(NormalMapFormat::TwoChannel, [0.8, 0.5, 1.0], 1.0);
        assert!((xy[0] - 0.6).abs() < 1e-6 && (xy[2] - 0.8).abs() < 1e-6);
        assert_eq!(
            decode_normal_format(NormalMapFormat::TwoChannel, [1.0, 0.5, 0.0], 0.0),
            [0.0, 0.0, 1.0]
        );
        assert_eq!(
            decode_normal_format(NormalMapFormat::Rgb, [1.0, 1.0, 1.0], 0.0),
            [0.0, 0.0, 1.0]
        );
    }

    #[test]
    fn gpu_upload_roundtrip_skips_without_adapter() {
        // Real `upload_texture` + `upload_cached` dedup when an adapter
        // exists; a loud skip otherwise (same contract as the pixel-parity
        // harness — CI provides lavapipe, adapter-less machines stay green).
        let Some((device, queue)) = try_device() else {
            eprintln!("SKIP: no wgpu adapter (CI runs this on lavapipe)");
            return;
        };
        // Narrow, non-square rows exercise tightly packed queue writes.
        let image = solid_image(2, 3, [200, 128, 64, 255]);
        let uploaded =
            upload_texture(&device, &queue, &image, TextureRole::BaseColor).expect("2x3 uploads");
        assert_eq!(uploaded.width, 2);
        assert_eq!(uploaded.height, 3);
        assert_eq!(uploaded.role, TextureRole::BaseColor);
        assert_eq!(
            uploaded.texture.format(),
            wgpu::TextureFormat::Rgba8UnormSrgb
        );
        assert_eq!(uploaded.texture.size().width, 2);
        assert_eq!(uploaded.texture.size().height, 3);
        assert_eq!(uploaded.texture.mip_level_count(), 2);
        assert_eq!(uploaded.payload_bytes, 28);

        let mut cache = TextureCache::new();
        let first = cache
            .upload_cached(&device, &queue, &image, TextureRole::BaseColor)
            .expect("first upload");
        let second = cache
            .upload_cached(&device, &queue, &image, TextureRole::BaseColor)
            .expect("identical reuses");
        assert_eq!(
            (first, second),
            (TextureHandle::from_raw(0), TextureHandle::from_raw(0)),
            "identical images deduplicate"
        );
        assert_eq!(cache.len(), 1);
        assert!(cache.get(TextureHandle::from_raw(0)).is_some());
        assert!(cache.get(TextureHandle::from_raw(1)).is_none());
        // Same bytes under the data role must not alias the color entry.
        let data_handle = cache
            .upload_cached(&device, &queue, &image, TextureRole::MetallicRoughness)
            .expect("data role uploads separately");
        assert_eq!(data_handle, TextureHandle::from_raw(1));
        assert_eq!(cache.len(), 2);
        let mut maps = MaterialTextureSet {
            normal: Some(data_handle),
            occlusion: Some(TextureHandle::from_raw(42)),
            normal_scale: 2.0,
            normal_format: NormalMapFormat::TwoChannel,
            occlusion_strength: 0.5,
            ..Default::default()
        };
        assert_eq!(maps.map_factors(&cache), [0.0; 4]);
        maps.normal_format = NormalMapFormat::Rgb;
        maps.normal = Some(
            cache
                .upload_cached(&device, &queue, &image, TextureRole::Normal)
                .expect("normal uploads"),
        );
        maps.occlusion = Some(
            cache
                .upload_cached(&device, &queue, &image, TextureRole::Occlusion)
                .expect("occlusion uploads"),
        );
        assert_eq!(maps.map_factors(&cache), [2.0, 0.5, 0.0, 0.0]);
        maps.normal_format = NormalMapFormat::TwoChannel;
        assert_eq!(maps.map_factors(&cache), [2.0, 0.5, 1.0, 0.0]);
        maps.normal = None;
        assert_eq!(maps.map_factors(&cache), [0.0, 0.5, 0.0, 0.0]);
        assert_eq!(
            cache
                .get(TextureHandle::from_raw(1))
                .expect("data entry")
                .texture
                .format(),
            wgpu::TextureFormat::Rgba8Unorm
        );
        // Validation failures never populate the cache.
        let bad = CpuImage::new(2, 2, vec![0; 15]);
        let failed = cache.upload_cached(&device, &queue, &bad, TextureRole::BaseColor);
        assert!(failed.is_err());
        assert_eq!(cache.len(), 4, "failures are not cached");
    }

    #[test]
    fn gpu_eviction_drops_unused_images_and_keeps_survivors() {
        let Some((device, queue)) = try_device() else {
            eprintln!("SKIP: no wgpu adapter (CI runs this on lavapipe)");
            return;
        };
        let mut cache = TextureCache::new();
        let a = solid_image(2, 2, [1, 2, 3, 255]);
        let b = solid_image(3, 1, [4, 5, 6, 255]);
        let c = solid_image(1, 3, [7, 8, 9, 255]);
        let upload = |cache: &mut TextureCache, image: &CpuImage| {
            cache
                .upload_cached(&device, &queue, image, TextureRole::BaseColor)
                .expect("valid image uploads")
        };
        assert_eq!(upload(&mut cache, &a), TextureHandle::from_raw(0));
        assert_eq!(upload(&mut cache, &b), TextureHandle::from_raw(1));
        assert_eq!(upload(&mut cache, &c), TextureHandle::from_raw(2));

        // Second frame: only `a` and `c` are requested, `b` drops out.
        cache.begin_use();
        let _ = upload(&mut cache, &a);
        let _ = upload(&mut cache, &c);
        assert!(cache.evict_unused());
        assert_eq!(cache.len(), 2);

        // Handles taken before eviction are stale: survivors were
        // renumbered in their old relative order. Resolving again through
        // the content key returns the live indices.
        assert_eq!(upload(&mut cache, &a), TextureHandle::from_raw(0));
        assert_eq!(upload(&mut cache, &c), TextureHandle::from_raw(1));
        let survivor = |handle| {
            let entry = cache.get(handle).expect("survivor resolves");
            (entry.width, entry.height)
        };
        assert_eq!(survivor(TextureHandle::from_raw(0)), (2, 2), "a survived");
        assert_eq!(survivor(TextureHandle::from_raw(1)), (1, 3), "c survived");

        // Nothing dropped: eviction reports no renumbering.
        cache.begin_use();
        let _ = upload(&mut cache, &a);
        let _ = upload(&mut cache, &c);
        assert!(!cache.evict_unused());
    }

    /// Adapter handle, or `None` on headless hosts without a GPU — the
    /// shared bootstrap [`crate::try_headless_device`].
    fn try_device() -> Option<(wgpu::Device, wgpu::Queue)> {
        crate::try_headless_device()
    }
}
