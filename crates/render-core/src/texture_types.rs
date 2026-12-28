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

/// Upper mip LOD clamp matching wgpu's default sampler descriptor.
const LOD_MAX_CLAMP: f32 = 32.0;

/// Maximum anisotropic sample count supported by WebGPU / wgpu (16x).
const ANISOTROPY_MAX_CLAMP: u16 = 16;

/// Anisotropic filtering level for material samplers (`1..=16`, `#122`).
///
/// `1` ([AnisotropyLevel::OFF]) is isotropic trilinear filtering: grazing
/// surfaces (floors, roads, walls viewed obliquely) blur quickly as mipmaps drop
/// out. `2..=16` let the filter take up to that many samples along the longest
/// axis and size the mip level by the shortest one, which is what keeps those
/// surfaces sharp into the distance.
///
/// Shadow and post-process samplers are [`SamplerKind::LinearClamp`] and have
/// no level at all — their fullscreen quads never magnify a grazing surface.
///
/// `wgpu` requires linear `mag`/`min`/`mipmap` filtering for any level above
/// `1` (every material sampler here has it) and silently degrades to `1` on an
/// adapter without `DownlevelFlags::ANISOTROPIC_FILTERING`, so a level is safe
/// to request on every backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AnisotropyLevel(u16);

impl AnisotropyLevel {
    /// Isotropic trilinear filtering: anisotropy disabled (what every
    /// sampler of this crate used before `#122`).
    pub const OFF: Self = Self(1);

    /// Project default for material samplers: the driver ceiling, `16`.
    pub const DEFAULT: Self = Self(ANISOTROPY_MAX_CLAMP);

    /// Clamping constructor for a requested level.
    ///
    /// Nothing weaker than [`AnisotropyLevel::OFF`] (a `0` from a settings
    /// file, say) maps to it, and anything above [`AnisotropyLevel::DEFAULT`]
    /// saturates at the driver ceiling, so a caller needs no range check of
    /// its own.
    // qual:api — public settings constructor; in-tree callers are the unit tests.
    pub const fn new(requested: u16) -> Self {
        if requested < Self::OFF.0 {
            Self::OFF
        } else if requested > ANISOTROPY_MAX_CLAMP {
            Self::DEFAULT
        } else {
            Self(requested)
        }
    }

    /// Raw `anisotropy_clamp` handed to `wgpu`, in `1..=16`.
    pub const fn get(self) -> u16 {
        self.0
    }
}

/// Sampler selection for frame/upload textures (typed replacement for
/// inline `wgpu::SamplerDescriptor` literals scattered across the
/// composite, renderer and texture-upload paths).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SamplerKind {
    /// Linear `mag`/`min`, nearest `mipmap`, clamp-to-edge on every axis:
    /// fullscreen blits (composite, HDR layers, shadow maps). Always
    /// isotropic ([`AnisotropyLevel::OFF`]).
    #[default]
    LinearClamp,
    /// Linear `mag`/`min`/`mipmap`, repeat on every axis (the glTF
    /// default — the import carries no wrap mode): color/data textures, at
    /// the carried [`AnisotropyLevel`].
    LinearRepeat(AnisotropyLevel),
}

impl SamplerKind {
    /// The `wgpu` descriptor for this sampler (label is `None` so the
    /// value stays `'static` and comparable in tests).
    pub fn descriptor(self) -> wgpu::SamplerDescriptor<'static> {
        match self {
            Self::LinearClamp => wgpu::SamplerDescriptor {
                label: None,
                address_mode_u: wgpu::AddressMode::ClampToEdge,
                address_mode_v: wgpu::AddressMode::ClampToEdge,
                address_mode_w: wgpu::AddressMode::ClampToEdge,
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                mipmap_filter: wgpu::MipmapFilterMode::Nearest,
                lod_min_clamp: 0.0,
                lod_max_clamp: LOD_MAX_CLAMP,
                compare: None,
                anisotropy_clamp: AnisotropyLevel::OFF.get(),
                border_color: None,
            },
            Self::LinearRepeat(anisotropy) => wgpu::SamplerDescriptor {
                label: None,
                address_mode_u: wgpu::AddressMode::Repeat,
                address_mode_v: wgpu::AddressMode::Repeat,
                address_mode_w: wgpu::AddressMode::Repeat,
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                mipmap_filter: wgpu::MipmapFilterMode::Linear,
                lod_min_clamp: 0.0,
                lod_max_clamp: LOD_MAX_CLAMP,
                compare: None,
                anisotropy_clamp: anisotropy.get(),
                border_color: None,
            },
        }
    }
}
