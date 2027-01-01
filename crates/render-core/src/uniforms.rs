//! Shared GPU uniform and storage-buffer record layouts (`#[derive(WgslStruct)]`)
//! and pass-mode selectors shared across render subcrates.

use ornis_macros::WgslStruct;

use crate::MaterialIdx;

/// Which occlusion kernel the raw AO pass runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AoMethod {
    /// Horizon-search occlusion (quality default on desktop GPUs).
    #[default]
    Gtao,
    /// Classic hemisphere sampling (cheap fallback for weak adapters).
    Ssao,
}

impl AoMethod {
    /// `true` for the classic hemisphere kernel.
    pub fn is_ssao(self) -> bool {
        matches!(self, Self::Ssao)
    }
}

/// Frame-global camera uniform (binding shared by every pass).
///
/// The WGSL `Camera` declaration is generated from this layout
/// ([`CameraUniform::WGSL_SOURCE`]); the field list here is the single source
/// of truth for the buffer layout.
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, WgslStruct)]
#[wgsl(name = "Camera")]
pub struct CameraUniform {
    /// View-projection matrix of the frame being rendered (jittered in TAA).
    pub view_proj: [[f32; 4]; 4],
    /// Its inverse: reconstructs world position from depth in the lighting pass.
    pub inv_view_proj: [[f32; 4]; 4],
    /// World-space eye position (`w` = 1) for specular falloff.
    pub camera_pos: [f32; 4],
    /// Previous frame's view-projection matrix (jittered in TAA): paired
    /// with the previous object transform to write the G-buffer motion
    /// vector, including camera motion.
    pub previous_view_proj: [[f32; 4]; 4],
}

/// GPU per-instance record with padding to 16 bytes.
///
/// The WGSL `PerObject` declaration is generated from this layout
/// ([`PerObjectGpu::WGSL_SOURCE`]); the field list here is the single source
/// of truth for the buffer layout.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable, WgslStruct)]
#[wgsl(name = "PerObject")]
pub struct PerObjectGpu {
    /// Local-to-world matrix.
    pub model: [[f32; 4]; 4],
    /// Inverse-transpose model matrix (normal transform).
    pub normal_matrix: [[f32; 4]; 4],
    /// Previous frame's local-to-world matrix: paired with the previous
    /// camera and skin palette to write object motion into the g-buffer.
    pub previous_model: [[f32; 4]; 4],
    /// Index into the material buffer uploaded by `upload_materials`.
    pub material_index: MaterialIdx,
    /// Whether the previous vertex position is trustworthy for temporal reprojection.
    pub motion_valid: u32,
    /// Aligns the record to 16-byte stride (padding: not shader-visible).
    #[wgsl(skip)]
    _padding: [u32; 2],
}

impl PerObjectGpu {
    /// Builds a zero-padded per-instance GPU record.
    pub const fn new(
        model: [[f32; 4]; 4],
        normal_matrix: [[f32; 4]; 4],
        previous_model: [[f32; 4]; 4],
        material_index: MaterialIdx,
        motion_valid: u32,
    ) -> Self {
        Self {
            model,
            normal_matrix,
            previous_model,
            material_index,
            motion_valid,
            _padding: [0; 2],
        }
    }
}

/// Per-frame parameters of the anti-aliasing passes.
///
/// The WGSL `AaParams` declaration is generated from this layout
/// ([`AaUniform::WGSL_SOURCE`]); the field list here is the single source
/// of truth for the buffer layout.
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, WgslStruct)]
#[wgsl(name = "AaParams")]
pub struct AaUniform {
    /// Weight of the history in the temporal blend.
    pub feedback: f32,
    /// Luma range below which a pixel is not filtered.
    pub threshold: f32,
    /// Radius of the temporal neighbourhood clamp, in pixels.
    pub clamp_radius: f32,
    /// `1.0` when a valid history buffer exists.
    pub history_valid: f32,
    /// Which edge filter the post-process pass runs: 0 = FXAA, 1 = SMAA.
    pub mode: u32,
    /// Trailing pad (padding: not shader-visible).
    #[wgsl(skip)]
    pub _pad: [f32; 3],
}

/// Per-frame AO parameters for the raw and blur passes.
///
/// The WGSL `AoParams` declaration is generated from this layout
/// ([`AoUniform::WGSL_SOURCE`]); the field list here is the single source
/// of truth for the buffer layout.
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, WgslStruct)]
#[wgsl(name = "AoParams")]
pub struct AoUniform {
    /// Sample radius in meters.
    pub radius: f32,
    /// Occlusion strength in `[0, 1]`.
    pub intensity: f32,
    /// Depth bias in meters (SSAO only; GTAO ignores it).
    pub bias: f32,
    /// Bilateral depth sigma in meters (blur only).
    pub blur_sigma: f32,
}

/// Bloom and composite-mode uniform parameters.
///
/// `intensity` scales the bloom contribution in the composite pass.
/// `mode` (composite only) picks the layer mix: 0 = deferred-only,
/// 1 = forward-only, 2 = hybrid.
///
/// The WGSL `BloomParams` declaration is generated from this layout
/// ([`BloomUniform::WGSL_SOURCE`]).
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, WgslStruct)]
#[wgsl(name = "BloomParams")]
pub struct BloomUniform {
    /// Brightness threshold for bloom extraction.
    pub threshold: f32,
    /// Multiplier for the bloom contribution in composite.
    pub intensity: f32,
    /// Composite layer mix selector (0 = deferred, 1 = forward, 2 = hybrid).
    pub mode: u32,
    /// Trailing pad (padding: not shader-visible).
    #[wgsl(skip)]
    pub _pad: f32,
}

impl Default for BloomUniform {
    fn default() -> Self {
        Self {
            threshold: 0.0,
            intensity: 1.0,
            mode: 0,
            _pad: 0.0,
        }
    }
}

/// Per-frame fog parameters for the opt-in atmospheric fog pass (#165).
///
/// The WGSL `FogParams` declaration is generated from this layout
/// ([`FogUniform::WGSL_SOURCE`]); the field list here is the single source
/// of truth for the buffer layout.
///
/// Slot 0 holds base linear colour and density (compatible with classic
/// distance fog when slots 1..3 are zeroed). Slot 1 packs
/// `[height_falloff, base_height, inscatter_intensity, inscatter_anisotropy]`.
/// Slots 2 and 3 carry the directional sun vector (toward the sun) and linear
/// sun inscattering colour.
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, WgslStruct)]
#[wgsl(name = "FogParams")]
pub struct FogUniform {
    /// Linear-space fog color.
    pub color: [f32; 3],
    /// Base exponential density at `base_height` (1/m, `> 0`).
    pub density: f32,
    /// Height fog and phase parameters:
    /// `[height_falloff, base_height, inscatter_intensity, inscatter_anisotropy]`.
    pub height_params: [f32; 4],
    /// Unit direction toward the directional sun (`xyz`) + padding (`w`).
    pub sun_dir: [f32; 4],
    /// Linear-space directional sun inscattering colour (`rgb`) + padding (`w`).
    pub sun_color: [f32; 4],
}

/// Per-frame parameters of the froxel grid.
///
/// The tile counts follow the render resolution, so they cannot be compile
/// time constants; the slice distribution is fixed in the shader crate.
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, WgslStruct)]
#[wgsl(name = "FroxelParams")]
pub struct FroxelUniform {
    /// Froxel tiles along x: the width of the render target in tiles.
    pub tiles_x: u32,
    /// Froxel tiles along y: the height of the render target in tiles.
    pub tiles_y: u32,
    /// `1` while the cascades are rendered, so the froxels carry shadows.
    pub csm_enabled: u32,
    /// Trailing word, reserved for the next grid parameter.
    pub reserved: u32,
}

impl FroxelUniform {
    /// The grid of `width` by `height` pixels, cut into tiles of
    /// `tile_pixels` pixels.
    pub fn new(width: u32, height: u32, tile_pixels: u32, csm_enabled: bool) -> Self {
        let tiles_x = width.div_ceil(tile_pixels).max(1);
        let tiles_y = height.div_ceil(tile_pixels).max(1);
        Self::from_tiles(tiles_x, tiles_y, csm_enabled)
    }

    /// The grid of `tiles_x` by `tiles_y` tiles.
    ///
    /// The counts come from the render target, so the host knows them before
    /// the grid is built and does not have to go through the pixel size.
    pub fn from_tiles(tiles_x: u32, tiles_y: u32, csm_enabled: bool) -> Self {
        Self {
            tiles_x,
            tiles_y,
            csm_enabled: if csm_enabled { 1 } else { 0 },
            reserved: 0,
        }
    }
}

impl FogUniform {
    /// Packs classic uniform distance fog (zero height falloff, no sun
    /// inscattering).
    pub const fn pack(color: [f32; 3], density: f32) -> Self {
        Self {
            color,
            density,
            height_params: [0.0; 4],
            sun_dir: [0.0; 4],
            sun_color: [0.0; 4],
        }
    }

    /// Packs exponential height fog with optional directional sun inscattering.
    ///
    /// `height_params` is `[height_falloff, base_height, inscatter_intensity, inscatter_anisotropy]`.
    pub const fn pack_height(
        color: [f32; 3],
        density: f32,
        height_params: [f32; 4],
        sun_dir: [f32; 3],
        sun_color: [f32; 3],
    ) -> Self {
        Self {
            color,
            density,
            height_params,
            sun_dir: [sun_dir[0], sun_dir[1], sun_dir[2], 0.0],
            sun_color: [sun_color[0], sun_color[1], sun_color[2], 0.0],
        }
    }
}

/// Single GPU light record.
///
/// The WGSL `Light` declaration is generated from this layout
/// ([`GpuLight::WGSL_SOURCE`]). `align(16)` matches the WGSL struct alignment.
#[repr(C, align(16))]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, WgslStruct)]
#[wgsl(name = "Light")]
pub struct GpuLight {
    /// Evaluation kind in `x`: 0.0 directional, 1.0 point, 2.0 spot,
    /// 3.0 rectangle, 4.0 disk. For area lights `yzw` carries the second
    /// emitter axis (rectangle) or the disk normal.
    pub kind: [f32; 4],
    /// Direction toward the light (directional) or spot axis from the
    /// light into the scene (spot); rectangle u axis for rectangles
    /// (`w = 0` for area lights); `[0, 0, 1, 0]` for points and disks.
    pub direction: [f32; 4],
    /// World-space position (point/spot) or emitter centre (area);
    /// unused by directionals.
    pub position: [f32; 4],
    /// Emission color RGB + radiometric intensity in alpha.
    pub color: [f32; 4],
    /// `(range, cos_inner, cos_outer, shadow_layer)` for point/spot;
    /// `(range, half_width, half_height, shadow_layer)` for rectangles;
    /// `(range, radius, 0, shadow_layer)` for disks.
    pub params: [f32; 4],
    /// Light-space clip matrix for the shadow map (`params.w` layer);
    /// identity when the light casts no shadow.
    pub shadow_vp: [[f32; 4]; 4],
}

/// One CSM cascade light-space view-projection matrix.
#[repr(C, align(16))]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, WgslStruct)]
#[wgsl(name = "CsmVp")]
pub struct CsmVp {
    /// Column-major clip matrix.
    pub cols: [[f32; 4]; 4],
}

/// Cascaded-shadow data for a single directional light (#121).
///
/// The WGSL `Csm` declaration is generated from this layout
/// ([`CsmBlock::WGSL_SOURCE`]).
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, WgslStruct)]
#[wgsl(name = "Csm")]
pub struct CsmBlock {
    /// One light-space VP per cascade (index = CSM layer).
    #[wgsl(to = "CsmVp")]
    pub vps: [CsmVp; 4],
    /// Camera view direction (`w` = 0): cascade select uses view depth.
    pub view_fwd: [f32; 4],
    /// Slice boundaries as view depths: camera near, then the first three
    /// splits (spells `vec4f`; the far edge rides in [`split_far`](Self::split_far)).
    pub splits_lo: [f32; 4],
    /// Far edge of the last cascade (camera far).
    pub split_far: f32,
    /// Active cascade count (`0` = CSM off, legacy path).
    pub cascade_count: u32,
    /// Trailing pad: keeps the block size (304 bytes) a multiple of 16.
    pub _pad: [u32; 2],
}

/// Lighting uniform block: ambient + fixed light array + count.
///
/// The WGSL `Lighting` declaration is generated from this layout
/// ([`LightingUniform::WGSL_SOURCE`]); the field list here is the single
/// source of truth for the buffer layout.
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, WgslStruct)]
#[wgsl(name = "Lighting")]
pub struct LightingUniform {
    /// Ambient RGB radiance (pre-scaled by ambient intensity) + alpha.
    pub ambient_color: [f32; 4],
    /// Eight lights; spelled `array<Light, 8>` in WGSL.
    #[wgsl(to = "Light")]
    pub lights: [GpuLight; 8],
    /// Active light count in `lights`.
    pub light_count: u32,
    /// Split-sum IBL weight. `0` (default) keeps the direct-light result.
    pub ibl_weight: f32,
    /// Highest mip of the prefiltered specular cube (`0` when IBL is off).
    pub ibl_max_mip: f32,
    /// Shading debug view discriminant. `0` is beauty.
    pub debug_view: u32,
    /// Cascaded shadow data for one directional light (#121).
    #[wgsl(to = "Csm")]
    pub csm: CsmBlock,
}

/// One cluster's slice into the shared light index list (#130): the
/// `grid` storage buffer is `array<ClusterSpan>`.
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, WgslStruct)]
#[wgsl(name = "ClusterSpan")]
pub struct ClusterSpan {
    /// First word of the span in `cluster_light_indices`.
    pub offset: u32,
    /// Words in the span (intersecting lights, ascending storage order).
    pub count: u32,
}

/// Cluster-assignment parameters bound in every lit stage plus the compute pass.
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, WgslStruct)]
#[wgsl(name = "ClusterParams")]
pub struct ClusterParams {
    /// Total light records in the cluster storage (head + clustered).
    pub light_count: u32,
    /// Head size: the uniform-window records every pixel evaluates
    /// before the cluster slots (equals `lighting.light_count`).
    pub head_count: u32,
    /// 1 while clustered lighting is enabled, 0 otherwise.
    pub clustered: u32,
    /// Tail pad keeping the uniform block 16 bytes.
    pub _pad: u32,
}
