//! Scene lighting upload: the `GpuLight` pack, the `LightingUniform` block built by `build_lighting_uniform`, and the `set_lights` entry points with their drop accounting.
use super::clusters::MAX_CLUSTERED_LIGHTS;
use super::shadows::{
    CUBE_FACE_COUNT, cascade_shadow_vp, cascade_splits, dir_shadow_vp, dir_shadow_vp_fitted,
    frustum_slice_corners_ex, point_cube_face_vp, spot_shadow_vp,
};
use super::*;
/// One GPU light: direction + color packed as `vec4`s.
///
/// Evaluation kind of a [`GpuLight`] entry: directional, point, spot,
/// rectangle or disk.
/// Float (not enum): the lighting walk (gpu-lighting `walk.rs`) branches on
/// the kind word with step thresholds, so the constants must keep the
/// `directional < point < spot < rectangle < disk` ordering the thresholds
/// encode.
pub(crate) const LIGHT_KIND_DIRECTIONAL: f32 = 0.0;

/// Evaluation kind of a [`GpuLight`] entry: point light.
pub(crate) const LIGHT_KIND_POINT: f32 = 1.0;

/// Evaluation kind of a [`GpuLight`] entry: spotlight.
pub(crate) const LIGHT_KIND_SPOT: f32 = 2.0;

/// Evaluation kind of a [`GpuLight`] entry: rectangular area light.
pub(crate) const LIGHT_KIND_RECTANGLE: f32 = 3.0;

/// Evaluation kind of a [`GpuLight`] entry: disk area light.
pub(crate) const LIGHT_KIND_DISK: f32 = 4.0;

/// Maximum lights uploaded per frame: the `LightingUniform` WGSL block
/// spells `array<Light, 8>`, and [`Renderer3D::set_lights`] uploads the
/// first eight entries of any kind. Excess lights are dropped and reported
/// in [`LightUploadStats::dropped_lights`] (never silently).
pub const MAX_LIGHTS: usize = 8;

/// Compile-time pin: the WGSL derive only accepts integer literals for
/// array lengths, so [`LightingUniform::lights`] spells `8` literally —
/// this assert keeps the spell and the limit in sync.
const _: [(); MAX_LIGHTS] = [(); 8];

/// Per-`set_lights` upload report: explicit counts for what the old
/// silent-truncate path dropped (excess lights, shadow requests without a
/// free layer/cube slot). Returned by
/// [`Renderer3D::set_lights_full`] and [`count_light_drops`], and published
/// for the last upload via [`Renderer3D::light_upload_stats`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LightUploadStats {
    /// Lights written into the uniform (`min(len, MAX_LIGHTS)`).
    pub uploaded: u32,
    /// Scene lights beyond [`MAX_LIGHTS`] that were not uploaded into
    /// the uniform window. With clustered lighting on, the point/spot
    /// lights among them are uploaded into the cluster storage instead
    /// (see [`Renderer3D::cluster_light_stats`]); only the directionals
    /// stay unrendered.
    pub dropped_lights: u32,
    /// Shadow requests (`shadow: ShadowCast::Enabled`) that received no map slot: 2D
    /// layers ([`SHADOW_LAYERS`]) for directional/spot lights and cube
    /// slots ([`POINT_SHADOW_CUBES`]) for point lights, including requests
    /// on dropped excess lights. While the atlas is on, lights that did
    /// not fit the atlas are included too. Area-light requests are always
    /// included: shape shadows are not implemented yet (#161). These
    /// lights render unshadowed.
    pub dropped_shadows: u32,
}

/// Floor for light range / attenuation denominators (m).
const LIGHT_RANGE_EPS: f32 = 1e-3;

/// GPU light entry: kind-selected evaluation in both fragment entries
/// (deferred lighting and forward PBR share the layer evaluators).
///
/// The WGSL `Light` declaration is generated from this layout
/// ([`GpuLight::WGSL_SOURCE`]). `align(16)` matches the WGSL struct alignment
/// so the derive's nested-layout check holds (cf. physics `GpuBodyState`).
///
/// Layout note: `kind` is a full vec4 (kind in `x`) rather than a scalar —
/// a bare `f32` ahead of the vec4s would insert implicit padding that
/// `bytemuck::Pod` rejects and the derive cannot spell.
#[repr(C, align(16))]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, WgslStruct)]
#[wgsl(name = "Light")]
pub(crate) struct GpuLight {
    /// Evaluation kind in `x`: 0.0 directional, 1.0 point, 2.0 spot,
    /// 3.0 rectangle, 4.0 disk. For area lights `yzw` carries the second
    /// emitter axis (rectangle) or the disk normal.
    pub(crate) kind: [f32; 4],
    /// Direction toward the light (directional) or spot axis from the
    /// light into the scene (spot); rectangle u axis for rectangles
    /// (`w = 0` for area lights); `[0, 0, 1, 0]` for points and disks.
    pub(crate) direction: [f32; 4],
    /// World-space position (point/spot) or emitter centre (area);
    /// unused by directionals.
    pub(crate) position: [f32; 4],
    /// Emission color RGB + radiometric intensity in alpha.
    pub(crate) color: [f32; 4],
    /// `(range, cos_inner, cos_outer, shadow_layer)` for point/spot;
    /// `(range, half_width, half_height, shadow_layer)` for rectangles;
    /// `(range, radius, 0, shadow_layer)` for disks.
    pub params: [f32; 4],
    /// Light-space clip matrix for the shadow map (`params.w` layer);
    /// identity when the light casts no shadow.
    pub shadow_vp: [[f32; 4]; 4],
}

/// Typed evaluation kind of a [`GpuLight`] entry (mirrors `LIGHT_KIND_*`
/// scalars carried in `kind.x`; the declaration order is the scalar order,
/// pinned by the layout test).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum GpuLightKind {
    /// Directional light (`0.0`).
    Directional,
    /// Point light (`1.0`).
    Point,
    /// Spotlight (`2.0`).
    Spot,
    /// Rectangular area light (`3.0`).
    Rectangle,
    /// Disk area light (`4.0`).
    Disk,
}

impl GpuLightKind {
    /// Raw kind scalar (`kind.x`).
    #[allow(dead_code)]
    pub(crate) fn as_scalar(self) -> f32 {
        self as u8 as f32
    }

    /// Classifies a raw kind scalar; `None` for unknown values.
    #[allow(dead_code)]
    pub(crate) fn from_scalar(v: f32) -> Option<Self> {
        if v == LIGHT_KIND_DIRECTIONAL {
            return Some(Self::Directional);
        }
        if v == LIGHT_KIND_POINT {
            return Some(Self::Point);
        }
        if v == LIGHT_KIND_SPOT {
            return Some(Self::Spot);
        }
        if v == LIGHT_KIND_RECTANGLE {
            return Some(Self::Rectangle);
        }
        if v == LIGHT_KIND_DISK {
            return Some(Self::Disk);
        }
        None
    }
}

impl GpuLight {
    /// Evaluation kind scalar carried in `kind.x` (0/1/2 =
    /// directional/point/spot, see `LIGHT_KIND_*`).
    #[allow(dead_code)]
    pub(crate) fn kind_scalar(&self) -> f32 {
        self.kind[0]
    }

    /// Typed evaluation kind from `kind.x`; `None` for unknown scalars.
    /// Prefer [`GpuLight::kind_scalar`] only for raw shader debugging.
    #[allow(dead_code)]
    pub(crate) fn kind_units(&self) -> Option<GpuLightKind> {
        GpuLightKind::from_scalar(self.kind[0])
    }

    /// Emission color (RGB, exposure-baked) plus radiometric intensity in
    /// alpha, as linear RGBA.
    #[allow(dead_code)]
    pub(crate) fn color_units(&self) -> ornis_core::units::LinearRgba {
        ornis_core::units::LinearRgba::new(self.color)
    }

    /// Range cutoff carried in `params.x` (point/spot).
    #[allow(dead_code)]
    pub(crate) fn range_cutoff(&self) -> f32 {
        self.params[0]
    }

    /// Range cutoff in meters (point/spot).
    #[allow(dead_code)]
    pub(crate) fn range_units(&self) -> ornis_core::units::Meters {
        ornis_core::units::Meters::new(self.params[0])
    }
}

/// Which term the deferred lighting pass writes.
///
/// [`ShadingDebug::Beauty`] is the default and leaves the image unchanged.
/// Other variants replace the lit color so a capture can show one lobe.
/// Forward draws ignore the selector. The id is the `debug_view` field of
/// the lighting uniform; [`Renderer3D::set_shading_debug`] stores it across
/// [`Renderer3D::set_lights`] calls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u32)]
pub enum ShadingDebug {
    /// Full lighting: ambient, direct, emission, IBL.
    #[default]
    Beauty = 0,
    /// Direct base specular lobe only (no diffuse, no IBL, no ambient).
    DirectSpecular = 1,
    /// Split-sum IBL specular only. Black when the IBL weight is 0.
    IblSpecular = 2,
    /// Direct diffuse plus ambient plus IBL diffuse.
    Diffuse = 3,
    /// Perceptual specular roughness in every channel (after geometric AA).
    Roughness = 4,
    /// Metalness in every channel.
    Metallic = 5,
    /// Shadow visibility in every channel. `1` when no light casts a map.
    Shadow = 6,
    /// Pre-tonemap heat: magenta if non-finite, red if luma exceeds 1,
    /// otherwise the beauty color.
    Heat = 7,
    /// Cluster occupancy: the number of point/spot lights in the pixel's
    /// cluster as a blue → green → yellow → red ramp (8 or more is red).
    /// The uniform-window lights are not part of the cluster span.
    ClusterHeat = 8,
}

/// One cascade light-space VP: mat4 wrapper so [`CsmBlock`] can spell an
/// array of VPs (the derive accepts structs with a WGSL layout, not
/// nested raw arrays, as array elements). `align(16)` satisfies the
/// derive's nested-struct precondition (cf. [`GpuLight`]).
#[repr(C, align(16))]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, WgslStruct)]
#[wgsl(name = "CsmVp")]
pub(crate) struct CsmVp {
    /// Column-major clip matrix.
    pub(super) cols: [[f32; 4]; 4],
}

/// Cascaded-shadow data for a single directional light (#121).
///
/// The WGSL `Csm` declaration is generated from this layout
/// ([`CsmBlock::WGSL_SOURCE`]); the field order keeps every `vec4` on a
/// 16-byte boundary (cf. [`GpuLight`]) and the trailing pad rounds the
/// block size up to a multiple of 16.
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, WgslStruct)]
#[wgsl(name = "Csm")]
pub(crate) struct CsmBlock {
    /// One light-space VP per cascade (index = CSM layer).
    #[wgsl(to = "CsmVp")]
    pub(super) vps: [CsmVp; 4],
    /// Camera view direction (`w` = 0): cascade select uses view depth.
    pub(super) view_fwd: [f32; 4],
    /// Slice boundaries as view depths: camera near, then the first three
    /// splits (spells `vec4f`; the far edge rides in [`split_far`](Self::split_far)).
    pub(super) splits_lo: [f32; 4],
    /// Far edge of the last cascade (camera far).
    pub(super) split_far: f32,
    /// Active cascade count (`0` = CSM off, legacy path).
    pub(super) cascade_count: u32,
    /// Trailing pad: keeps the block size (304 bytes) a multiple of 16.
    pub(super) _pad: [u32; 2],
}

/// Compile-time pin: the WGSL derive only accepts integer literals for
/// array lengths, so [`CsmBlock::vps`] spells `4` literally — this assert
/// keeps the spell and the limit in sync (cf. [`MAX_LIGHTS`]).
const _: [(); CSM_CASCADES] = [(); 4];

/// Camera description for CSM cascade fitting (#121), stored by
/// [`Renderer3D::set_csm_camera`](super::Renderer3D::set_csm_camera).
/// CSM stays off until the backend provides it, so scenes that never opt
/// in render pixel-identical to the legacy rig.
#[derive(Debug, Clone, Copy)]
pub struct CsmCamera {
    /// Near view depth in meters (> 0).
    pub near: f32,
    /// Far view depth in meters (> `near`).
    pub far: f32,
    /// Camera view direction in world space (normalized at use).
    pub forward: [f32; 3],
}

/// Lighting uniform block: ambient + fixed light array + count.
///
/// The WGSL `Lighting` declaration is generated from this layout
/// ([`LightingUniform::WGSL_SOURCE`]); the field list here is the single
/// source of truth for the buffer layout.
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, WgslStruct)]
#[wgsl(name = "Lighting")]
pub(crate) struct LightingUniform {
    pub(super) ambient_color: [f32; 4],
    /// Eight lights; spelled `array<Light, 8>` in WGSL (the inner struct's
    /// `name` override is not visible here, hence the explicit `to`).
    /// The evaluators iterate `0..light_count`, so directional-only scenes
    /// with ≤4 lights render pixel-identical to the old 4-wide block.
    #[wgsl(to = "Light")]
    pub(super) lights: [GpuLight; 8],
    pub(super) light_count: u32,
    /// Split-sum IBL weight. `0` (default) keeps the direct-light result.
    pub(super) ibl_weight: f32,
    /// Highest mip of the prefiltered specular cube (`0` when IBL is off).
    pub(super) ibl_max_mip: f32,
    /// [`ShadingDebug`] discriminant. `0` is beauty.
    pub(super) debug_view: u32,
    /// Cascaded shadow data for one directional light (#121); zeroed
    /// (inactive) unless [`Renderer3D::set_lights_full`] fits cascades.
    /// The evaluators take the CSM path only for the directional entry
    /// whose `params.x` carries the cascade count — everything else stays
    /// pixel-identical to the pre-CSM block.
    #[wgsl(to = "Csm")]
    pub(super) csm: CsmBlock,
}

/// Identity clip matrix for lights that cast no shadow.
const NO_SHADOW_VP: [[f32; 4]; 4] = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

/// Packs a linear RGB scene color plus radiometric intensity into the GPU
/// `vec4` (RGB exposure-scaled, intensity in alpha).
fn pack_light_color(color: [f32; 3], intensity: f32, exposure: f32) -> [f32; 4] {
    let rgb = ornis_core::units::LinearRgb::new(color).as_array();
    [
        rgb[0] * exposure,
        rgb[1] * exposure,
        rgb[2] * exposure,
        intensity,
    ]
}

/// Second emitter axis: `v` with its `u` component removed and normalized
/// (the shader trusts `u`/`v` to be orthonormal). Falls back to any axis
/// perpendicular to `u` when `v` is parallel to it.
fn orthonormal_axis(u: [f32; 3], v: [f32; 3]) -> [f32; 3] {
    let u = glam::Vec3::from_array(u)
        .try_normalize()
        .unwrap_or(glam::Vec3::Z);
    let v = glam::Vec3::from_array(v);
    (v - u * u.dot(v))
        .try_normalize()
        .unwrap_or_else(|| u.any_orthonormal_vector())
        .to_array()
}

/// Pure result of [`build_lighting_uniform`]: the uploadable uniform, the
/// shadow VPs the depth pre-pass publishes (layers in assignment order,
/// cube faces in slot-major order), and the upload report.
pub(super) struct BuiltLighting {
    pub(super) uniform: LightingUniform,
    pub(super) stats: LightUploadStats,
    shadow_layer_vps: Vec<[[f32; 4]; 4]>,
    cube_face_vps: Vec<[[f32; 4]; 4]>,
}

/// Pure [`LightingUniform`] construction shared by
/// [`Renderer3D::set_lights_full`] and [`count_light_drops`]: ambient RGB
/// scaled by `ambient_intensity`, light colors scaled by `exposure`
/// (CPU-baked IBL-minimum multipliers — no shader-layout change; 1.0 is
/// the exact no-op), the first [`MAX_LIGHTS`] entries uploaded, the rest
/// reported as dropped. Directional VPs use the legacy ±
/// [`SHADOW_ORTHO_HALF`] box when `fit` is `None` and the fitted box
/// otherwise. Shadow layer VPs are collected in assignment order (layer
/// `i` ↔ entry `i`). `csm_owner` (an index into `lights`, decided by
/// [`Renderer3D::set_lights_full` once cascades fit) marks the single
/// directional entry whose cascades ride in [`CsmBlock`]: it consumes no
/// generic layer and carries the cascade count in `params.x`.
#[allow(clippy::too_many_arguments)]
// qual:allow(srp, max_parameters=10) reason: "the light pack reads every field of the frame's lighting block and the per-light IES slots; a bundle would be the block itself"
pub(super) fn build_lighting_uniform(
    ambient: [f32; 3],
    ambient_intensity: f32,
    exposure: f32,
    lights: &[LightDesc],
    fit: Option<([f32; 3], f32)>,
    csm_owner: Option<usize>,
    ibl_weight: f32,
    ibl_max_mip: f32,
    debug_view: u32,
    ies_slots: &[u32],
) -> BuiltLighting {
    /// Normalize a direction, falling back to +Z on degenerate input.
    fn norm_dir(d: [f32; VEC3_COMPONENTS]) -> [f32; VEC4_COMPONENTS] {
        let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        if len > 0.0 {
            [d[0] / len, d[1] / len, d[2] / len, 0.0]
        } else {
            [0.0, 0.0, 1.0, 0.0]
        }
    }
    let count = lights.len().min(MAX_LIGHTS);
    let mut gpu_lights = [GpuLight {
        kind: [LIGHT_KIND_DIRECTIONAL, 0.0, 0.0, 0.0],
        direction: [0.0, 0.0, 1.0, 0.0],
        position: [0.0, 0.0, 0.0, 1.0],
        color: [0.0; VEC4_COMPONENTS],
        params: [0.0, 0.0, 0.0, -1.0],
        shadow_vp: NO_SHADOW_VP,
    }; MAX_LIGHTS];
    let mut shadow_count = 0u32;
    let mut cube_count = 0u32;
    let mut dropped_shadows = 0u32;
    let mut shadow_layer_vps: Vec<[[f32; VEC4_COMPONENTS]; VEC4_COMPONENTS]> = Vec::new();
    // (position, range, cube slot) for shadowed point lights, in
    // assignment order; face VPs are derived below.
    let mut cube_lights: Vec<([f32; VEC3_COMPONENTS], f32, usize)> = Vec::new();
    /// Assign the next shadow layer, or -1.0 when `wants` is false
    /// or the array is full. Returns `(layer, clip_matrix)`.
    macro_rules! shadow_layer {
        ($wants:expr, $vp:expr) => {{
            let wants: bool = $wants;
            if wants && (shadow_count as usize) < SHADOW_LAYERS {
                let layer = shadow_count;
                shadow_count += 1;
                (layer as f32, $vp)
            } else {
                (-1.0, NO_SHADOW_VP)
            }
        }};
    }
    for (i, light) in lights.iter().take(count).enumerate() {
        gpu_lights[i] = match light {
            LightDesc::Directional {
                direction,
                intensity,
                color,
                shadow,
            } => {
                // Typed descriptor fields → raw wire values for the GPU pack.
                // Already unit (normalized once on load/construction):
                // used as-is so results match the legacy `norm3(raw)`.
                let to_light = direction.get();
                // CSM owner (see `set_lights_full`): cascades ride in
                // `CsmBlock`, no generic layer is consumed.
                let csm = csm_owner == Some(i) && shadow.is_enabled();
                let vp = match fit {
                    None => dir_shadow_vp(to_light),
                    Some((center, half)) => dir_shadow_vp_fitted(to_light, center, half),
                };
                let (layer, vp) = shadow_layer!(shadow.is_enabled() && !csm, vp);
                if shadow.is_enabled() && !csm && layer < 0.0 {
                    dropped_shadows += 1;
                }
                if layer >= 0.0 {
                    shadow_layer_vps.push(vp);
                }
                GpuLight {
                    direction: norm_dir(direction.as_array()),
                    color: pack_light_color(*color, *intensity, exposure),
                    params: [if csm { CSM_CASCADES as f32 } else { 0.0 }, 0.0, 0.0, layer],
                    shadow_vp: vp,
                    ..gpu_lights[i]
                }
            }
            LightDesc::Point {
                position,
                intensity,
                color,
                range,
                shadow,
            } => {
                let (position, range) = (&position.to_array(), &range.get());
                // Cube slots live in a separate index space from the
                // 2D layers (the evaluator picks the pool by kind).
                let slot = if shadow.is_enabled() && (cube_count as usize) < POINT_SHADOW_CUBES {
                    let s = cube_count as usize;
                    cube_count += 1;
                    cube_lights.push((*position, *range, s));
                    s as f32
                } else {
                    -1.0
                };
                if shadow.is_enabled() && slot < 0.0 {
                    dropped_shadows += 1;
                }
                GpuLight {
                    kind: [LIGHT_KIND_POINT, 0.0, 0.0, 0.0],
                    position: [position[0], position[1], position[2], 1.0],
                    color: pack_light_color(*color, *intensity, exposure),
                    params: [range.max(LIGHT_RANGE_EPS), 0.0, 0.0, slot],
                    ..gpu_lights[i]
                }
            }
            LightDesc::Spot {
                position,
                direction,
                intensity,
                color,
                range,
                inner_angle,
                outer_angle,
                shadow,
            } => {
                let axis = direction.get();
                let (position, direction, range) =
                    (&position.to_array(), &direction.as_array(), &range.get());
                let (inner_angle, outer_angle) = (&inner_angle.get(), &outer_angle.get());
                // Cosine-ordered: inner must be the tighter cone.
                let ci = ornis_core::units::Degrees::new(*inner_angle)
                    .to_radians()
                    .get()
                    .cos();
                let co = ornis_core::units::Degrees::new(*outer_angle)
                    .to_radians()
                    .get()
                    .cos();
                let (layer, vp) = shadow_layer!(
                    shadow.is_enabled(),
                    spot_shadow_vp(*position, axis, *outer_angle, *range)
                );
                if shadow.is_enabled() && layer < 0.0 {
                    dropped_shadows += 1;
                }
                if layer >= 0.0 {
                    shadow_layer_vps.push(vp);
                }
                GpuLight {
                    kind: [LIGHT_KIND_SPOT, 0.0, 0.0, 0.0],
                    direction: norm_dir(*direction),
                    position: [position[0], position[1], position[2], 1.0],
                    color: pack_light_color(*color, *intensity, exposure),
                    params: [range.max(LIGHT_RANGE_EPS), ci.max(co), co.min(ci), layer],
                    shadow_vp: vp,
                }
            }
            LightDesc::Rectangle {
                position,
                u_axis,
                v_axis,
                half_width,
                half_height,
                intensity,
                color,
                range,
                shadow,
            } => {
                let u = u_axis.get();
                let v = orthonormal_axis(u.to_array(), v_axis.get().to_array());
                // Shape shadows are not in this slice (#161); the request is
                // reported, never silently ignored.
                if shadow.is_enabled() {
                    dropped_shadows += 1;
                }
                GpuLight {
                    kind: [LIGHT_KIND_RECTANGLE, v[0], v[1], v[2]],
                    // `w` stays 0: area lights do not use the IES slot (#305).
                    direction: [u.x, u.y, u.z, 0.0],
                    position: [position.x, position.y, position.z, 1.0],
                    color: pack_light_color(*color, *intensity, exposure),
                    params: [
                        range.get().max(LIGHT_RANGE_EPS),
                        half_width.get().max(0.0),
                        half_height.get().max(0.0),
                        -1.0,
                    ],
                    shadow_vp: NO_SHADOW_VP,
                }
            }
            LightDesc::Disk {
                position,
                normal,
                radius,
                intensity,
                color,
                range,
                shadow,
            } => {
                if shadow.is_enabled() {
                    dropped_shadows += 1;
                }
                let normal = normal.get();
                GpuLight {
                    kind: [LIGHT_KIND_DISK, normal.x, normal.y, normal.z],
                    direction: [0.0, 0.0, 1.0, 0.0],
                    position: [position.x, position.y, position.z, 1.0],
                    color: pack_light_color(*color, *intensity, exposure),
                    params: [
                        range.get().max(LIGHT_RANGE_EPS),
                        radius.get().max(0.0),
                        0.0,
                        -1.0,
                    ],
                    shadow_vp: NO_SHADOW_VP,
                }
            }
        };
        // `direction.w` is the IES atlas slot. Only point and spot lights
        // use a profile: directional lights keep 0, and so does any future
        // area kind (#304), whose `direction.w` is reserved as 0.
        gpu_lights[i].direction[3] = super::ies::ies_slot_for(light, i, ies_slots) as f32;
    }
    // Excess lights beyond the upload window never reach the GPU; a
    // shadow request on one is a dropped shadow too.
    let mut dropped_lights = 0u32;
    for light in lights.iter().skip(count) {
        dropped_lights += 1;
        if light.shadow_cast().is_enabled() {
            dropped_shadows += 1;
        }
    }
    let mut cube_face_vps = Vec::with_capacity(cube_lights.len() * CUBE_FACE_COUNT);
    for (position, range, _) in &cube_lights {
        for face in 0..CUBE_FACE_COUNT {
            cube_face_vps.push(point_cube_face_vp(*position, *range, face));
        }
    }
    BuiltLighting {
        uniform: LightingUniform {
            ambient_color: [
                ambient[0] * ambient_intensity,
                ambient[1] * ambient_intensity,
                ambient[2] * ambient_intensity,
                1.0,
            ],
            lights: gpu_lights,
            light_count: count as u32,
            ibl_weight,
            ibl_max_mip,
            debug_view,
            // Cascades patch in later (see `set_lights_full`); the pure
            // preview path keeps the zeroed (inactive) block.
            csm: bytemuck::Zeroable::zeroed(),
        },
        stats: LightUploadStats {
            uploaded: count as u32,
            dropped_lights,
            dropped_shadows,
        },
        shadow_layer_vps,
        cube_face_vps,
    }
}

/// Pack the point/spot lights beyond the uniform window into cluster
/// storage records (#130). Head lights (`lights[..head_count]`) already
/// live in the uniform window and are written to storage offset 0 by
/// [`Renderer3D::set_lights_full`] byte-identical; these records ride
/// after them and reach pixels only through the cluster lists.
/// Directionals beyond the window stay dropped (only positioned lights
/// cluster). Records start without a shadow slot; when the atlas is on,
/// [`paint_cluster_records`] stamps a packed tile onto each one. Returns
/// the records plus how many point/spot lights did not fit the storage
/// capacity.
pub(super) fn pack_cluster_light_records(
    lights: &[LightDesc],
    head_count: usize,
    exposure: f32,
    capacity: usize,
    ies_slots: &[u32],
) -> (Vec<GpuLight>, u32) {
    let mut records = Vec::new();
    let mut dropped = 0u32;
    for (index, light) in lights.iter().enumerate().skip(head_count) {
        // Profiles belong to point/spot only; a future area kind keeps 0
        // in `direction.w` (#304).
        let ies_slot = super::ies::ies_slot_for(light, index, ies_slots);
        let record = match light {
            LightDesc::Directional { .. } => None,
            LightDesc::Point {
                position,
                intensity,
                color,
                range,
                ..
            } => Some(cluster_record(
                [LIGHT_KIND_POINT, 0.0, 0.0, 0.0],
                [position.x, position.y, position.z, 1.0],
                [0.0, 0.0, 1.0, 0.0],
                [range.get().max(LIGHT_RANGE_EPS), 0.0, 0.0, -1.0],
                pack_light_color(*color, *intensity, exposure),
            )),
            LightDesc::Spot {
                position,
                direction,
                intensity,
                color,
                range,
                inner_angle,
                outer_angle,
                ..
            } => {
                // Cosine-ordered like the uniform window: inner is the
                // tighter cone (bigger cosine).
                let axis = direction.get();
                let ci = inner_angle.get().to_radians().cos();
                let co = outer_angle.get().to_radians().cos();
                Some(cluster_record(
                    [LIGHT_KIND_SPOT, 0.0, 0.0, 0.0],
                    [position.x, position.y, position.z, 1.0],
                    [axis.x, axis.y, axis.z, 0.0],
                    [
                        range.get().max(LIGHT_RANGE_EPS),
                        ci.max(co),
                        co.min(ci),
                        -1.0,
                    ],
                    pack_light_color(*color, *intensity, exposure),
                ))
            }
            LightDesc::Rectangle { .. } | LightDesc::Disk { .. } => {
                cluster_area_record(light, exposure)
            }
        };
        match record {
            Some(mut record) if records.len() < capacity => {
                // Same slot word as the uniform window.
                record.direction[3] = ies_slot as f32;
                records.push(record)
            }
            Some(_) => dropped += 1,
            None => {}
        }
    }
    (records, dropped)
}

/// Cluster record of an area light: the shape words in `kind.yzw`, the
/// centre, the range and the emitter extents (no shadow slot). `None` for
/// the punctual kinds, which [`pack_cluster_light_records`] packs itself.
fn cluster_area_record(light: &LightDesc, exposure: f32) -> Option<GpuLight> {
    match light {
        LightDesc::Rectangle {
            position,
            u_axis,
            v_axis,
            half_width,
            half_height,
            intensity,
            color,
            range,
            ..
        } => {
            let u = u_axis.get();
            let v = orthonormal_axis(u.to_array(), v_axis.get().to_array());
            Some(cluster_record(
                [LIGHT_KIND_RECTANGLE, v[0], v[1], v[2]],
                [position.x, position.y, position.z, 1.0],
                [u.x, u.y, u.z, 0.0],
                [
                    range.get().max(LIGHT_RANGE_EPS),
                    half_width.get().max(0.0),
                    half_height.get().max(0.0),
                    -1.0,
                ],
                pack_light_color(*color, *intensity, exposure),
            ))
        }
        LightDesc::Disk {
            position,
            normal,
            radius,
            intensity,
            color,
            range,
            ..
        } => {
            let normal = normal.get();
            Some(cluster_record(
                [LIGHT_KIND_DISK, normal.x, normal.y, normal.z],
                [position.x, position.y, position.z, 1.0],
                [0.0, 0.0, 1.0, 0.0],
                [
                    range.get().max(LIGHT_RANGE_EPS),
                    radius.get().max(0.0),
                    0.0,
                    -1.0,
                ],
                pack_light_color(*color, *intensity, exposure),
            ))
        }
        LightDesc::Directional { .. } | LightDesc::Point { .. } | LightDesc::Spot { .. } => None,
    }
}

/// Write the view-projection hash onto each request. A zero stamp is the
/// "always redraw" sentinel, so this runs only while the cache is on.
fn stamp_cached_requests(
    lights: &[LightDesc],
    requests: &mut [shadow_atlas::AtlasRequest],
    fit: Option<([f32; 3], f32)>,
    caster: u64,
) {
    for request in requests {
        request.static_stamp = cache_stamp(lights, request.id, fit, caster);
    }
}

fn cache_stamp(lights: &[LightDesc], id: u64, fit: Option<([f32; 3], f32)>, caster: u64) -> u64 {
    let Some(light) = lights.get(id as usize) else {
        return 1;
    };
    let faces = match light {
        LightDesc::Point { .. } => CUBE_FACE_COUNT,
        _ => 1,
    };
    let mut vps = [NO_SHADOW_VP; CUBE_FACE_COUNT];
    for (face, slot) in vps.iter_mut().enumerate().take(faces) {
        *slot = atlas_tile_vp(light, face, fit).0;
    }
    shadow_atlas::stamp_vps(&vps[..faces], caster)
}

/// Shadow view-projection for one atlas face, and whether the draw is mirrored.
fn atlas_tile_vp(
    light: &LightDesc,
    face: usize,
    fit: Option<([f32; 3], f32)>,
) -> ([[f32; 4]; 4], bool) {
    match light {
        LightDesc::Point {
            position, range, ..
        } => (
            point_cube_face_vp(position.to_array(), range.get(), face),
            true,
        ),
        LightDesc::Spot {
            position,
            direction,
            range,
            outer_angle,
            ..
        } => (
            spot_shadow_vp(
                position.to_array(),
                direction.get(),
                outer_angle.get(),
                range.get(),
            ),
            false,
        ),
        LightDesc::Directional { direction, .. } => {
            let to_light = direction.get();
            let vp = match fit {
                None => dir_shadow_vp(to_light),
                Some((center, half)) => dir_shadow_vp_fitted(to_light, center, half),
            };
            (vp, false)
        }
        // Area lights carry their shape axes in `kind.yzw`, which the atlas
        // tile packing also uses, and shape shadows are not in this slice
        // (#161): no atlas request is made for them (`atlas_pose` returns
        // `None`), so this arm is only a shape fallback.
        LightDesc::Rectangle { .. } | LightDesc::Disk { .. } => (NO_SHADOW_VP, false),
    }
}

fn paint_cluster_records(
    records: &mut [GpuLight],
    lights: &[LightDesc],
    head: usize,
    draws: &[shadow_atlas::AtlasGpuDraw],
    side: f32,
) {
    let mut slot = 0;
    for (index, light) in lights.iter().enumerate().skip(head) {
        if matches!(light, LightDesc::Directional { .. }) {
            continue;
        }
        if slot >= records.len() {
            break;
        }
        // Spots are the unmirrored draw. Points are six mirrored faces in
        // face order, so the first draw of that light is face 0, the origin
        // the shader steps along.
        if let Some(draw) = draws
            .iter()
            .find(|draw| draw.id == index as u64 && !draw.mirrored)
            .or_else(|| draws.iter().find(|draw| draw.id == index as u64))
        {
            paint_atlas_rect(&mut records[slot], draw.rect, side, draw.vp);
        }
        slot += 1;
    }
}

fn paint_atlas_rect(
    light: &mut GpuLight,
    rect: shadow_atlas::AtlasRect,
    side: f32,
    vp: [[f32; 4]; 4],
) {
    light.kind[1] = rect.x as f32 / side;
    light.kind[2] = rect.y as f32 / side;
    light.kind[3] = rect.size as f32 / side;
    // Face stride in UV, gutter included. The shader steps point faces by
    // this and insets the sample by half a texel so PCF stays inside the tile.
    light.params[3] = (rect.size + shadow_atlas::ATLAS_GUTTER) as f32 / side;
    light.shadow_vp = vp;
}

/// One cluster-storage record (#130) from the packed fields plus the
/// baked color; no shadow slot (`NO_SHADOW_VP`) — the tiny point/spot
/// shadow pools stay with the uniform window.
fn cluster_record(
    kind: [f32; 4],
    position: [f32; 4],
    direction: [f32; 4],
    params: [f32; 4],
    color: [f32; 4],
) -> GpuLight {
    GpuLight {
        kind,
        direction,
        position,
        color,
        params,
        shadow_vp: NO_SHADOW_VP,
    }
}

/// One shadow-space camera uniform: the shadow pipelines reuse the
/// gbuffer vertex shader, which only reads `view_proj`.
fn shadow_camera_uniform(vp: &[[f32; 4]; 4]) -> CameraUniform {
    CameraUniform {
        view_proj: *vp,
        inv_view_proj: NO_SHADOW_VP,
        camera_pos: [0.0, 0.0, 0.0, 1.0],
        previous_view_proj: *vp,
    }
}

/// Index of the first shadowed directional light in upload order, the
/// single entry eligible to own the CSM cascades (`None` when absent).
fn first_shadowed_directional_index(lights: &[LightDesc]) -> Option<usize> {
    lights.iter().take(MAX_LIGHTS).position(|light| {
        matches!(
            light,
            LightDesc::Directional { shadow, .. } if shadow.is_enabled()
        )
    })
}

/// CSM upload for one directional light, or `None` when the camera
/// description is degenerate (CSM stays off, legacy path applies).
///
/// Splits the `[near, far]` range (practical split), fits one snapped
/// ortho box per slice, and packs the VPs with the slice boundaries.
/// `casters` widens every cascade's depth to the scene AABB (same box
/// [`shadow_fit_for_bounds`](super::shadow_fit_for_bounds) describes).
#[cfg(test)]
pub(super) fn build_csm(
    inv_view_proj: [[f32; 4]; 4],
    camera: CsmCamera,
    to_light: glam::Vec3,
    casters: Option<([f32; 3], [f32; 3])>,
) -> Option<CsmBlock> {
    build_csm_ex(inv_view_proj, camera, to_light, casters, false, false)
}

/// [`build_csm`] under the scene depth convention. Reverse-Z remaps the
/// split depths before unprojection; infinite far uses `near/depth`.
pub(super) fn build_csm_ex(
    inv_view_proj: [[f32; 4]; 4],
    camera: CsmCamera,
    to_light: glam::Vec3,
    casters: Option<([f32; 3], [f32; 3])>,
    reverse_z: bool,
    infinite_far: bool,
) -> Option<CsmBlock> {
    if !(camera.near > 0.0 && camera.far > camera.near) {
        return None;
    }
    if !camera.near.is_finite() || !camera.far.is_finite() {
        return None;
    }
    let fwd = glam::Vec3::from_array(camera.forward);
    if !fwd.is_finite() || fwd.length_squared() <= f32::EPSILON {
        return None;
    }
    let splits = cascade_splits(camera.near, camera.far, CSM_CASCADES, CSM_SPLIT_LAMBDA);
    let frustum = frustum_slice_corners_ex(
        inv_view_proj,
        camera.near,
        camera.far,
        camera.near,
        camera.far,
        reverse_z,
        infinite_far,
    )?;
    let mut vps = [CsmVp { cols: NO_SHADOW_VP }; CSM_CASCADES];
    for (i, pair) in splits.windows(2).enumerate() {
        let corners = frustum_slice_corners_ex(
            inv_view_proj,
            camera.near,
            camera.far,
            pair[0],
            pair[1],
            reverse_z,
            infinite_far,
        )?;
        vps[i] = CsmVp {
            cols: cascade_shadow_vp(to_light, corners, frustum, casters, SHADOW_SIZE),
        };
    }
    let fwd = fwd.normalize();
    Some(CsmBlock {
        vps,
        view_fwd: [fwd.x, fwd.y, fwd.z, 0.0],
        splits_lo: [splits[0], splits[1], splits[2], splits[3]],
        split_far: splits[CSM_CASCADES],
        cascade_count: CSM_CASCADES as u32,
        _pad: [0; 2],
    })
}

/// Cascade view-projections exactly as [`build_csm`] uploads them, for CPU
/// caster queries (`cull_bvh::shadow_views::cascades`, #239).
#[cfg(test)]
pub(crate) fn csm_cascade_vps(
    inv_view_proj: [[f32; 4]; 4],
    camera: CsmCamera,
    to_light: glam::Vec3,
    casters: Option<([f32; 3], [f32; 3])>,
) -> Option<[[[f32; 4]; 4]; CSM_CASCADES]> {
    csm_cascade_vps_ex(inv_view_proj, camera, to_light, casters, false, false)
}

/// [`csm_cascade_vps`] under reverse-Z / infinite far.
pub(crate) fn csm_cascade_vps_ex(
    inv_view_proj: [[f32; 4]; 4],
    camera: CsmCamera,
    to_light: glam::Vec3,
    casters: Option<([f32; 3], [f32; 3])>,
    reverse_z: bool,
    infinite_far: bool,
) -> Option<[[[f32; 4]; 4]; CSM_CASCADES]> {
    let block = build_csm_ex(
        inv_view_proj,
        camera,
        to_light,
        casters,
        reverse_z,
        infinite_far,
    )?;
    Some(block.vps.map(|vp| vp.cols))
}

/// Pure preview of what [`Renderer3D::set_lights`] would drop for
/// `lights`: excess beyond [`MAX_LIGHTS`] plus shadow requests without a
/// free layer/cube slot. No GPU access — safe to call per frame; log on
/// scene change, not per frame.
pub fn count_light_drops(lights: &[LightDesc]) -> LightUploadStats {
    build_lighting_uniform(
        [0.0; VEC3_COMPONENTS],
        1.0,
        1.0,
        lights,
        None,
        None,
        0.0,
        0.0,
        0,
        &[],
    )
    .stats
}

impl Renderer3D {
    /// Upload ambient RGB plus up to eight scene lights of any kind
    /// ([`MAX_LIGHTS`]); excess lights are dropped and the drop is
    /// published via [`light_upload_stats`](Self::light_upload_stats),
    /// never silently. Directionals map exactly as before, so
    /// directional-only scenes render pixel-identical to the legacy rig.
    /// Identical to [`set_lights_full`](Self::set_lights_full) with
    /// `ambient_intensity = 1.0` and `exposure = [`exposure`](Self::exposure)
    /// (`1.0` by default — the exact no-op).
    ///
    /// Shadowed lights (directional/spot with `shadow: ShadowCast::Enabled`) are
    /// assigned map layers `0..shadow_count` (`params.w`); their
    /// light-space clip matrices go both into `GpuLight::shadow_vp`
    /// (sampled by the evaluators) and into the per-layer VP uniform
    /// buffers the depth pre-pass reuses through the gbuffer vertex
    /// shader's `camera` slot. Directional VPs use the legacy
    /// ±[`SHADOW_ORTHO_HALF`] box around the origin unless a scene fit
    /// was set via [`set_shadow_bounds`](Self::set_shadow_bounds).
    pub fn set_lights(&self, queue: &wgpu::Queue, ambient: [f32; 3], lights: &[LightDesc]) {
        self.set_lights_full(queue, ambient, 1.0, self.exposure, lights);
    }

    /// [`set_lights`](Self::set_lights) with one IES atlas slot per light
    /// (see [`set_lights_full_with_ies`](Self::set_lights_full_with_ies)):
    /// `ies_slots[i]` is the slot of `lights[i]`, `0` or missing means no
    /// profile.
    pub fn set_lights_with_ies(
        &self,
        queue: &wgpu::Queue,
        ambient: [f32; 3],
        lights: &[LightDesc],
        ies_slots: &[u32],
    ) -> LightUploadStats {
        self.set_lights_full_with_ies(queue, ambient, 1.0, self.exposure, lights, ies_slots)
    }

    /// Publish CSM cascade VPs for the depth pre-pass (as camera
    /// uniforms, like the 2D layers) and the active cascade count.
    fn publish_csm_buffers(&self, queue: &wgpu::Queue, block: CsmBlock) {
        for (layer, vp) in block.vps.iter().enumerate() {
            let uniform = CameraUniform {
                view_proj: vp.cols,
                inv_view_proj: NO_SHADOW_VP,
                camera_pos: [0.0, 0.0, 0.0, 1.0],
                previous_view_proj: vp.cols,
            };
            queue.write_buffer(&self.csm_vp_buffers[layer], 0, bytemuck::bytes_of(&uniform));
        }
        self.csm_count
            .store(CSM_CASCADES as u32, std::sync::atomic::Ordering::Relaxed);
        let cascades: Vec<_> = block.vps.iter().map(|vp| vp.cols).collect();
        self.publish_cull_cascade_vps(&cascades);
    }

    /// CSM upload for the first shadowed directional light, or `None`
    /// when the backend never called [`set_csm_camera`](Self::set_csm_camera)
    /// or the fit degenerates (CSM stays off, legacy path applies).
    fn csm_upload_for(&self, lights: &[LightDesc]) -> Option<(usize, CsmBlock)> {
        let camera = (*read_lock(&self.csm_camera))?;
        let inv_view_proj = read_lock(&self.camera_cpu).inv_view_proj;
        let index = first_shadowed_directional_index(lights)?;
        let LightDesc::Directional { direction, .. } = &lights[index] else {
            return None;
        };
        let casters = self.csm_caster_aabb().map(|(min, max)| {
            if self.camera_relative() {
                (
                    self.uploaded_point(glam::Vec3::from_array(min)).to_array(),
                    self.uploaded_point(glam::Vec3::from_array(max)).to_array(),
                )
            } else {
                (min, max)
            }
        });
        build_csm_ex(
            inv_view_proj,
            camera,
            direction.get(),
            casters,
            self.large_world.depth.is_reverse(),
            matches!(self.large_world.far, crate::large_world::FarPlane::Infinite),
        )
        .map(|block| (index, block))
    }

    /// [`set_lights`](Self::set_lights) with IBL-minimum multipliers and
    /// an explicit upload report. `ambient_intensity` scales the ambient
    /// RGB and `exposure` scales every light color; both are baked on the
    /// CPU (no shader-layout change) and both are the exact no-op at
    /// `1.0`. Returns the [`LightUploadStats`] for this upload and
    /// publishes it for [`light_upload_stats`](Self::light_upload_stats).
    pub fn set_lights_full(
        &self,
        queue: &wgpu::Queue,
        ambient: [f32; 3],
        ambient_intensity: f32,
        exposure: f32,
        lights: &[LightDesc],
    ) -> LightUploadStats {
        self.set_lights_full_with_ies(queue, ambient, ambient_intensity, exposure, lights, &[])
    }

    /// [`set_lights_full`](Self::set_lights_full) with one IES atlas slot per
    /// light: `ies_slots[i]` is the slot of `lights[i]`, `0` (or a missing
    /// entry) means no profile.
    ///
    /// Slots are validated against the profiles of the last
    /// [`set_ies_profiles`](Self::set_ies_profiles): a slot past them is
    /// rejected with a warning and falls back to `0`, never clamped into a
    /// neighbouring profile. Only point and spot lights read the profile; the
    /// slot value is written to `GpuLight::direction.w` for every kind.
    ///
    /// A point light's profile is oriented by its stored direction (the
    /// renderer stages `+Z`); a spot light's by its aim axis.
    // qual:allow(iosp) reason: "the frame's light upload: uniform pack, atlas plan, cluster tail and shadow publishing in one sequenced pass"
    // qual:allow(srp, max_parameters=6) reason: "the light list and its per-light IES slots are two parallel slices of one upload"
    pub fn set_lights_full_with_ies(
        &self,
        queue: &wgpu::Queue,
        ambient: [f32; 3],
        ambient_intensity: f32,
        exposure: f32,
        lights: &[LightDesc],
        ies_slots: &[u32],
    ) -> LightUploadStats {
        let accepted = self
            .ies_profile_count
            .load(std::sync::atomic::Ordering::Relaxed);
        let ies_slots = super::ies::resolve_ies_slots(ies_slots, lights.len(), accepted);
        let fit = *read_lock(&self.shadow_fit);
        let ibl_weight = f32::from_bits(
            self.ibl_weight_bits
                .load(std::sync::atomic::Ordering::Relaxed),
        );
        let ibl_max_mip = f32::from_bits(
            self.ibl_max_mip_bits
                .load(std::sync::atomic::Ordering::Relaxed),
        );
        let debug_view = self
            .shading_debug
            .load(std::sync::atomic::Ordering::Relaxed);
        // CSM first: the owner must be known before the pack assigns
        // generic layers (the owner consumes none). Without a fitted
        // block the pack keeps the legacy path exactly.
        let csm = self.csm_upload_for(lights);
        let csm_owner = csm.as_ref().map(|(index, _)| *index);
        self.record_cull_lights(lights);
        let mut built = build_lighting_uniform(
            ambient,
            ambient_intensity,
            exposure,
            lights,
            fit,
            csm_owner,
            ibl_weight,
            ibl_max_mip,
            debug_view,
            &ies_slots,
        );
        self.apply_camera_relative_lighting(&mut built);
        if let Some((_, block)) = csm {
            built.uniform.csm = block;
            self.publish_csm_buffers(queue, block);
        } else {
            self.csm_count
                .store(0, std::sync::atomic::Ordering::Relaxed);
        }
        self.latch_shadow_atlas();
        if self
            .atlas_latched
            .load(std::sync::atomic::Ordering::Relaxed)
        {
            self.install_atlas(queue, lights, &mut built, fit, csm_owner);
        } else {
            *write_lock(&self.atlas_stats) = shadow_atlas::AtlasStats::default();
            *write_lock(&self.atlas_draws) = Vec::new();
        }
        queue.write_buffer(&self.lighting_buffer, 0, bytemuck::bytes_of(&built.uniform));
        let head_count = built.uniform.light_count as usize;
        *write_lock(&self.last_cluster_stats) = self.upload_cluster_lights(
            queue,
            lights,
            &built.uniform.lights[..head_count],
            exposure,
            &ies_slots,
        );
        self.publish_shadow_uniforms(queue, &built);
        *write_lock(&self.last_light_stats) = built.stats;
        built.stats
    }

    /// Requests for lights a shader can sample, with the cache stamp filled in.
    fn atlas_requests(
        &self,
        lights: &[LightDesc],
        fit: Option<([f32; 3], f32)>,
        csm_owner: Option<usize>,
    ) -> Vec<shadow_atlas::AtlasRequest> {
        let camera = self.world_camera_eye().to_array();
        let head = lights.len().min(MAX_LIGHTS);
        let tail = self
            .clustered_enabled
            .load(std::sync::atomic::Ordering::Relaxed)
            .then_some((MAX_CLUSTERED_LIGHTS as usize).saturating_sub(head));
        let mut requests = shadow_atlas::requests_from_lights(
            lights,
            [camera[0], camera[1], camera[2]],
            self.height,
            csm_owner,
            (head, tail),
        );
        let caster = self
            .shadow_caster_stamp
            .load(std::sync::atomic::Ordering::Relaxed);
        // A zero caster stamp means the caller is not tracking movers.
        // Caching on the view-projection alone would freeze those casters.
        if self
            .atlas_cache_enabled
            .load(std::sync::atomic::Ordering::Relaxed)
            && caster != 0
        {
            stamp_cached_requests(lights, &mut requests, fit, caster);
        }
        requests
    }

    /// Pack point, spot and non-cascaded directional shadows into the atlas
    /// and stamp each light record with its tile so the shader can sample it.
    fn install_atlas(
        &self,
        queue: &wgpu::Queue,
        lights: &[LightDesc],
        built: &mut BuiltLighting,
        fit: Option<([f32; 3], f32)>,
        csm_owner: Option<usize>,
    ) {
        let requests = self.atlas_requests(lights, fit, csm_owner);
        // Plan against the last pass that ran. The result waits in
        // `atlas_pending` until that pass commits it, so a second
        // `set_lights` before the draw still asks for a redraw.
        let mut planned = read_lock(&self.atlas_memory).clone();
        let (tiles, stats) = shadow_atlas::plan_atlas_limited(
            &requests,
            self.atlas_side,
            &mut planned,
            shadow_atlas::MAX_ATLAS_DRAWS as u32,
        );
        *write_lock(&self.atlas_pending) = Some(planned);
        built.stats.dropped_shadows = built
            .stats
            .dropped_shadows
            .saturating_add(stats.dropped_lights);
        *write_lock(&self.atlas_stats) = stats;
        let side = self.atlas_side as f32;
        for (index, light) in lights.iter().take(MAX_LIGHTS).enumerate() {
            let directional = matches!(light, LightDesc::Directional { .. });
            let spot = matches!(light, LightDesc::Spot { .. });
            let point = matches!(light, LightDesc::Point { .. });
            if point || spot || (directional && csm_owner != Some(index)) {
                built.uniform.lights[index].params[3] = -1.0;
                built.uniform.lights[index].kind[1] = 0.0;
                built.uniform.lights[index].kind[2] = 0.0;
                built.uniform.lights[index].kind[3] = 0.0;
            }
        }
        let mut draws = Vec::new();
        for tile in &tiles {
            let Some(light) = lights.get(tile.id as usize) else {
                continue;
            };
            let (vp, mirrored) = atlas_tile_vp(light, tile.face as usize, fit);
            let vp = self
                .uploaded_view_proj(glam::Mat4::from_cols_array_2d(&vp))
                .to_cols_array_2d();
            if tile.face == 0
                && let Some(gpu) = built.uniform.lights.get_mut(tile.id as usize)
            {
                paint_atlas_rect(gpu, tile.rect, side, vp);
            }
            let slot = draws.len();
            if slot < self.atlas_vp_buffers.len() {
                queue.write_buffer(
                    &self.atlas_vp_buffers[slot],
                    0,
                    bytemuck::bytes_of(&shadow_camera_uniform(&vp)),
                );
            }
            draws.push(shadow_atlas::AtlasGpuDraw {
                id: tile.id,
                vp,
                rect: tile.rect,
                mirrored,
                redraw: tile.redraw,
            });
        }
        *write_lock(&self.atlas_draws) = draws;
    }

    /// Cluster-side upload (#130): the uniform-window records (`head`,
    /// byte-identical to `lighting.lights`) go to cluster storage
    /// offset 0 — the unified shading window reads them even while
    /// clustering is off, so the off path is value-identical to the
    /// legacy loop — and the clustered point/spot records ride after
    /// them. Returns the cluster-side upload report.
    fn upload_cluster_lights(
        &self,
        queue: &wgpu::Queue,
        lights: &[LightDesc],
        head: &[GpuLight],
        exposure: f32,
        ies_slots: &[u32],
    ) -> ClusterLightStats {
        let clustered_on = self
            .clustered_enabled
            .load(std::sync::atomic::Ordering::Relaxed);
        let capacity = (MAX_CLUSTERED_LIGHTS as usize).saturating_sub(head.len());
        let (mut cluster_records, dropped) = if clustered_on {
            pack_cluster_light_records(lights, head.len(), exposure, capacity, ies_slots)
        } else {
            (Vec::new(), 0)
        };
        if self
            .atlas_latched
            .load(std::sync::atomic::Ordering::Relaxed)
        {
            paint_cluster_records(
                &mut cluster_records,
                lights,
                head.len(),
                &read_lock(&self.atlas_draws),
                self.atlas_side as f32,
            );
        }
        if self.camera_relative() {
            for light in &mut cluster_records {
                let position = self.uploaded_point(glam::Vec3::new(
                    light.position[0],
                    light.position[1],
                    light.position[2],
                ));
                light.position[0] = position.x;
                light.position[1] = position.y;
                light.position[2] = position.z;
            }
        }
        let params = ClusterParams {
            light_count: head.len() as u32 + cluster_records.len() as u32,
            head_count: head.len() as u32,
            clustered: u32::from(clustered_on),
            _pad: 0,
        };
        self.clusters
            .write_frame(queue, &params, head, &cluster_records);
        ClusterLightStats {
            clustered: cluster_records.len() as u32,
            dropped,
            ..Default::default()
        }
    }

    /// Shifts light positions and shadow view-projections into the
    /// camera-relative frame so they match the uploaded instance models.
    fn apply_camera_relative_lighting(&self, built: &mut BuiltLighting) {
        if !self.camera_relative() {
            return;
        }
        for light in &mut built.uniform.lights {
            let position = self.uploaded_point(glam::Vec3::new(
                light.position[0],
                light.position[1],
                light.position[2],
            ));
            light.position[0] = position.x;
            light.position[1] = position.y;
            light.position[2] = position.z;
            let vp = self.uploaded_view_proj(glam::Mat4::from_cols_array_2d(&light.shadow_vp));
            light.shadow_vp = vp.to_cols_array_2d();
        }
        for vp in &mut built.shadow_layer_vps {
            *vp = self
                .uploaded_view_proj(glam::Mat4::from_cols_array_2d(vp))
                .to_cols_array_2d();
        }
        for vp in &mut built.cube_face_vps {
            *vp = self
                .uploaded_view_proj(glam::Mat4::from_cols_array_2d(vp))
                .to_cols_array_2d();
        }
    }

    /// Publish the light-space VPs for the depth pre-pass (as camera
    /// uniforms: the shadow pipeline reuses the gbuffer vertex shader,
    /// which only reads `view_proj`) and the active layer/cube counts.
    /// Layers publish in assignment order (layer `i` ↔ entry `i`).
    fn publish_shadow_uniforms(&self, queue: &wgpu::Queue, built: &BuiltLighting) {
        for (layer, vp) in built.shadow_layer_vps.iter().enumerate() {
            let uniform = shadow_camera_uniform(vp);
            queue.write_buffer(
                &self.shadow_vp_buffers[layer],
                0,
                bytemuck::bytes_of(&uniform),
            );
        }
        self.shadow_count.store(
            built.shadow_layer_vps.len() as u32,
            std::sync::atomic::Ordering::Relaxed,
        );
        // Cube-face VPs publish the same way (as camera uniforms); the
        // active cube count is the face count over six.
        for (index, vp) in built.cube_face_vps.iter().enumerate() {
            let uniform = shadow_camera_uniform(vp);
            queue.write_buffer(
                &self.shadow_cube_vp_buffers[index],
                0,
                bytemuck::bytes_of(&uniform),
            );
        }
        let cubes = if self
            .atlas_latched
            .load(std::sync::atomic::Ordering::Relaxed)
        {
            0
        } else {
            built.cube_face_vps.len() / CUBE_FACE_COUNT
        };
        self.point_shadow_count
            .store(cubes as u32, std::sync::atomic::Ordering::Relaxed);
        self.publish_cull_layer_vps(&built.shadow_layer_vps, &built.cube_face_vps);
    }

    /// Upload report of the last [`set_lights`](Self::set_lights) /
    /// [`set_lights_full`](Self::set_lights_full) call: what was uploaded
    /// and what was dropped (excess lights, shadow requests without a
    /// slot). Starts at zero before the first upload.
    pub fn light_upload_stats(&self) -> LightUploadStats {
        *read_lock(&self.last_light_stats)
    }

    /// Opt into (or out of) clustered point/spot lighting (#130).
    /// Takes effect at the next [`set_lights`](Self::set_lights) call,
    /// which moves point/spot lights beyond the uniform window
    /// ([`MAX_LIGHTS`]) into the cluster storage; every lit pass then
    /// dispatches the per-cluster assignment compute pass first. Off
    /// (the default) keeps every frame bit-identical to the legacy
    /// uniform window: the shading window multiplies the cluster span
    /// by this flag, so not even a stale grid can leak a light.
    pub fn set_clustered_lights(&self, enabled: bool) {
        self.clustered_enabled
            .store(enabled, std::sync::atomic::Ordering::Relaxed);
    }

    /// Whether clustered point/spot lighting is enabled (see
    /// [`set_clustered_lights`](Self::set_clustered_lights)).
    pub fn clustered_lights_enabled(&self) -> bool {
        self.clustered_enabled
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Opt into the budgeted point/spot shadow atlas (#161).
    ///
    /// Takes effect at the next [`set_lights`](Self::set_lights), which
    /// latches the flag for the shadow passes and the sample binding.
    /// A render between this call and `set_lights` keeps the previous
    /// mode, so light records and the texture stay paired. Off (the
    /// default) keeps every shadow in the legacy layer array and cube pool.
    pub fn set_shadow_atlas(&self, enabled: bool) {
        self.atlas_enabled
            .store(enabled, std::sync::atomic::Ordering::Relaxed);
    }

    /// Copy the requested atlas flag into the mode render uses.
    ///
    /// The falling edge drops the plan here, not in [`set_shadow_atlas`](Self::set_shadow_atlas),
    /// so a frame that has not uploaded lights yet still matches its records.
    fn latch_shadow_atlas(&self) {
        let requested = self
            .atlas_enabled
            .load(std::sync::atomic::Ordering::Relaxed);
        let was_on = self
            .atlas_latched
            .swap(requested, std::sync::atomic::Ordering::Relaxed);
        if was_on && !requested {
            self.forget_atlas_plan();
        }
    }

    /// Drop the plan so the next enable redraws every tile.
    ///
    /// The depth image stays allocated. Turning the atlas off, moving the
    /// scene, and turning it back on must not reuse a stamp from the
    /// previous session.
    fn forget_atlas_plan(&self) {
        *write_lock(&self.atlas_memory) = shadow_atlas::AtlasMemory::default();
        *write_lock(&self.atlas_pending) = None;
        self.atlas_initialized
            .store(false, std::sync::atomic::Ordering::Relaxed);
        *write_lock(&self.atlas_draws) = Vec::new();
        *write_lock(&self.atlas_stats) = shadow_atlas::AtlasStats::default();
    }

    /// Skip atlas tiles whose view-projection and caster stamp did not change.
    ///
    /// Off by default, so every tile is redrawn. On, a tile is skipped only
    /// when [`set_shadow_caster_stamp`](Self::set_shadow_caster_stamp) is
    /// non-zero and that stamp plus the view-projection still match the
    /// last pass. A zero stamp keeps redrawing, including moving and
    /// skinned casters.
    pub fn set_shadow_atlas_cache(&self, enabled: bool) {
        self.atlas_cache_enabled
            .store(enabled, std::sync::atomic::Ordering::Relaxed);
    }

    /// Whether the budgeted shadow atlas is enabled.
    // qual:api — public render API; in-tree callers are the atlas GPU tests.
    pub fn shadow_atlas_enabled(&self) -> bool {
        self.atlas_enabled
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Fill report of the last [`set_lights`](Self::set_lights) while the
    /// atlas is on. Zero while it is off.
    // qual:api — public render API; in-tree callers are the atlas GPU tests.
    pub fn shadow_atlas_stats(&self) -> shadow_atlas::AtlasStats {
        *read_lock(&self.atlas_stats)
    }

    /// Extra stamp mixed into the atlas cache. Change it when a caster moves.
    ///
    /// The cache ignores a zero stamp and redraws every tile, so moving
    /// casters stay current until the caller publishes a real stamp.
    // qual:api — public render API; in-tree callers are the atlas GPU tests.
    pub fn set_shadow_caster_stamp(&self, stamp: u64) {
        self.shadow_caster_stamp
            .store(stamp, std::sync::atomic::Ordering::Relaxed);
    }

    /// Cluster-side report: point/spot lights of the last
    /// [`set_lights`](Self::set_lights) call uploaded into the cluster
    /// storage beyond the uniform window, how many were dropped for
    /// storage capacity, and the occupancy of the last completed grid
    /// readback (max/mean lights per cluster, clusters at the cap).
    ///
    /// The occupancy fields lag the frame by at least one, are zero before
    /// the first readback lands, and are zeroed while clustering is off.
    pub fn cluster_light_stats(&self) -> ClusterLightStats {
        let mut stats = *read_lock(&self.last_cluster_stats);
        if self.clustered_lights_enabled() {
            let occupancy = self.clusters.occupancy();
            stats.max_per_cluster = occupancy.max_per_cluster;
            stats.mean_per_cluster = occupancy.mean_per_cluster;
            stats.overflowed_clusters = occupancy.overflowed_clusters;
        }
        stats
    }

    /// Reap the cluster occupancy readback for one frame: exactly one
    /// non-blocking device poll, no wait loop. Called by the frame entry
    /// points before any pass records; a slot whose map is not done yet
    /// stays pending until a later frame.
    pub(crate) fn poll_cluster_stats(&self, device: &wgpu::Device) {
        if self
            .clustered_enabled
            .load(std::sync::atomic::Ordering::Relaxed)
        {
            self.clusters.poll_readback(device);
        }
    }

    /// Test-only: cluster-stats reaps run so far, one per frame on the
    /// render path.
    #[cfg(test)]
    pub(crate) fn cluster_readback_polls(&self) -> u32 {
        self.clusters.readback_poll_count()
    }

    /// Record the cluster assignment pass on `encoder` while clustering
    /// is enabled; a no-op otherwise. Called by every lit pass — a frame
    /// that records both the deferred lighting and a forward pass
    /// dispatches twice; the second run rewrites identical results (the
    /// span cursor resets per dispatch), so no frame-state guard is
    /// needed.
    pub(super) fn dispatch_light_clusters(&self, encoder: &mut wgpu::CommandEncoder) {
        if self
            .clustered_enabled
            .load(std::sync::atomic::Ordering::Relaxed)
        {
            self.clusters.dispatch(encoder);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_util::*;
    use super::super::*;
    use super::*;
    #[test]
    fn lighting_uniform_spells_eight_lights() {
        // Multipliers stay CPU-baked. `debug_view` is the only added
        // shader-visible field; it occupies the former trailing pad.
        assert!(
            LightingUniform::WGSL_SOURCE.contains("array<Light, 8>"),
            "{}",
            LightingUniform::WGSL_SOURCE
        );
        assert!(LightingUniform::WGSL_SOURCE.contains("debug_view: u32"));
        assert!(LightingUniform::WGSL_SOURCE.contains("csm: Csm"));
        assert_eq!(
            LightingUniform::FIELD_NAMES,
            &[
                "ambient_color",
                "lights",
                "light_count",
                "ibl_weight",
                "ibl_max_mip",
                "debug_view",
                "csm"
            ]
        );
        assert_eq!(
            std::mem::offset_of!(LightingUniform, debug_view)
                - std::mem::offset_of!(LightingUniform, ibl_max_mip),
            4
        );
        assert_eq!(std::mem::size_of::<CsmBlock>(), 304);
        assert_eq!(std::mem::size_of::<CsmBlock>() % 16, 0);
        assert_eq!(std::mem::offset_of!(CsmBlock, view_fwd) % 16, 0);
        let built = build_lighting_uniform(
            [0.0; VEC3_COMPONENTS],
            1.0,
            1.0,
            &[],
            None,
            None,
            0.0,
            0.0,
            ShadingDebug::Shadow as u32,
            &[],
        );
        assert_eq!(built.uniform.debug_view, ShadingDebug::Shadow as u32);
        assert_eq!(ShadingDebug::Beauty as u32, 0);
        assert_eq!(ShadingDebug::ClusterHeat as u32, 8);
        assert_eq!(
            ShadingDebug::ClusterHeat as u32,
            ornis_gpu_openpbr::layers::debug_view::CLUSTER_HEAT,
            "the shader's debug-view copy must match the enum"
        );
        assert_eq!(built.uniform.csm.cascade_count, 0);
    }

    #[test]
    fn ten_lights_upload_eight_and_drop_two() {
        let lights: Vec<LightDesc> = (0..10)
            .map(|_| dir_probe([1.0, 1.0, 1.0], ornis_assets::scene::ShadowCast::Disabled))
            .collect();
        let built = build_lighting_uniform(
            [0.1, 0.1, 0.15],
            1.0,
            1.0,
            &lights,
            None,
            None,
            0.0,
            0.0,
            0,
            &[],
        );
        assert_eq!(
            built.stats,
            LightUploadStats {
                uploaded: 8,
                dropped_lights: 2,
                dropped_shadows: 0,
            }
        );
        assert_eq!(built.uniform.light_count, 8);
        // The public preview agrees with the upload path (single logic).
        assert_eq!(count_light_drops(&lights), built.stats);
    }

    /// One point light at `position`: shadowless, unit intensity.
    fn point_probe(position: glam::Vec3) -> LightDesc {
        LightDesc::Point {
            position,
            intensity: 1.0,
            color: [1.0; VEC3_COMPONENTS],
            range: ornis_core::units::Meters::new(5.0),
            shadow: ornis_assets::scene::ShadowCast::Disabled,
        }
    }

    #[test]
    fn ies_slots_ride_in_direction_w() {
        let lights = [
            point_probe(glam::Vec3::ZERO),
            LightDesc::Spot {
                position: glam::Vec3::new(1.0, 2.0, 0.0),
                direction: ornis_core::units::UnitVec3::Y,
                intensity: 1.0,
                color: [1.0; VEC3_COMPONENTS],
                range: ornis_core::units::Meters::new(5.0),
                inner_angle: ornis_core::units::Degrees::new(10.0),
                outer_angle: ornis_core::units::Degrees::new(20.0),
                shadow: ornis_assets::scene::ShadowCast::Disabled,
            },
            LightDesc::Rectangle {
                position: glam::Vec3::new(0.0, 3.0, 0.0),
                u_axis: ornis_core::units::UnitVec3::X,
                v_axis: ornis_core::units::UnitVec3::Z,
                half_width: ornis_core::units::Meters::new(0.5),
                half_height: ornis_core::units::Meters::new(0.2),
                intensity: 1.0,
                color: [1.0; VEC3_COMPONENTS],
                range: ornis_core::units::Meters::new(5.0),
                shadow: ornis_assets::scene::ShadowCast::Disabled,
            },
            LightDesc::Disk {
                position: glam::Vec3::new(0.0, 3.0, 1.0),
                normal: ornis_core::units::UnitVec3::Y,
                radius: ornis_core::units::Meters::new(0.3),
                intensity: 1.0,
                color: [1.0; VEC3_COMPONENTS],
                range: ornis_core::units::Meters::new(5.0),
                shadow: ornis_assets::scene::ShadowCast::Disabled,
            },
        ];
        let built = build_lighting_uniform(
            [0.0; VEC3_COMPONENTS],
            1.0,
            1.0,
            &lights,
            None,
            None,
            0.0,
            0.0,
            0,
            &[1, 2, 3, 4],
        );
        assert_eq!(built.uniform.lights[0].direction[3], 1.0);
        assert_eq!(built.uniform.lights[1].direction[3], 2.0);
        // Area kinds reserve `direction.w` as 0 (#304): a slot passed for
        // them is not written.
        assert_eq!(built.uniform.lights[2].direction[3], 0.0);
        assert_eq!(built.uniform.lights[3].direction[3], 0.0);
        // A short slot list leaves the remaining lights without a profile.
        let built = build_lighting_uniform(
            [0.0; VEC3_COMPONENTS],
            1.0,
            1.0,
            &lights,
            None,
            None,
            0.0,
            0.0,
            0,
            &[3],
        );
        assert_eq!(built.uniform.lights[0].direction[3], 3.0);
        assert_eq!(built.uniform.lights[1].direction[3], 0.0);
        assert_eq!(built.uniform.lights[2].direction[3], 0.0);
        assert_eq!(built.uniform.lights[3].direction[3], 0.0);
        // A directional light never carries a slot, even when one is passed:
        // `direction.w` stays 0 for non-punctual kinds (area lights too, #304).
        let directional = [dir_probe(
            [1.0, 1.0, 1.0],
            ornis_assets::scene::ShadowCast::Disabled,
        )];
        let built = build_lighting_uniform(
            [0.0; VEC3_COMPONENTS],
            1.0,
            1.0,
            &directional,
            None,
            None,
            0.0,
            0.0,
            0,
            &[5],
        );
        assert_eq!(built.uniform.lights[0].direction[3], 0.0);
    }

    #[test]
    fn cluster_tail_records_carry_their_global_ies_slot() {
        // Three lights: one in the uniform head, two clustered. Slots are
        // indexed by the global light index, not by the tail position.
        let lights = [
            point_probe(glam::Vec3::ZERO),
            point_probe(glam::Vec3::new(1.0, 0.0, 0.0)),
            point_probe(glam::Vec3::new(2.0, 0.0, 0.0)),
        ];
        let (records, dropped) = pack_cluster_light_records(&lights, 1, 1.0, 8, &[0, 3, 4]);
        assert_eq!(dropped, 0);
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].direction[3], 3.0);
        assert_eq!(records[1].direction[3], 4.0);
    }

    #[test]
    fn csm_owner_skips_generic_layer_and_flags_cascades() {
        let lights = [dir_probe(
            [1.0, 1.0, 1.0],
            ornis_assets::scene::ShadowCast::Enabled,
        )];
        let legacy = build_lighting_uniform(
            [0.1, 0.1, 0.15],
            1.0,
            1.0,
            &lights,
            None,
            None,
            0.0,
            0.0,
            0,
            &[],
        );
        assert_eq!(legacy.uniform.lights[0].params[3], 0.0);
        assert_eq!(legacy.stats.dropped_shadows, 0);
        let csm = build_lighting_uniform(
            [0.1, 0.1, 0.15],
            1.0,
            1.0,
            &lights,
            None,
            Some(0),
            0.0,
            0.0,
            0,
            &[],
        );
        assert_eq!(csm.uniform.lights[0].params[3], -1.0);
        assert_eq!(csm.uniform.lights[0].params[0], CSM_CASCADES as f32);
        assert_eq!(csm.stats.dropped_shadows, 0);
    }

    #[test]
    fn csm_cascade_vps_match_build_csm() {
        let view = glam::camera::rh::view::look_at_mat4(
            glam::Vec3::new(0.0, 3.0, 8.0),
            glam::Vec3::ZERO,
            glam::Vec3::Y,
        );
        let proj = glam::camera::rh::proj::directx::perspective(1.0, 1.5, 0.1, 120.0);
        let inv = (proj * view).inverse().to_cols_array_2d();
        let camera = CsmCamera {
            near: 0.1,
            far: 120.0,
            forward: [0.0, -0.35, -0.94],
        };
        let to_light = glam::Vec3::new(0.3, 0.9, 0.3).normalize();
        let casters = Some(([-40.0, -1.0, -40.0], [40.0, 6.0, 40.0]));
        let block = build_csm(inv, camera, to_light, casters).map(|b| b.vps.map(|vp| vp.cols));
        assert!(block.is_some());
        assert_eq!(csm_cascade_vps(inv, camera, to_light, casters), block);
        let degenerate = CsmCamera { far: 0.0, ..camera };
        assert_eq!(csm_cascade_vps(inv, degenerate, to_light, None), None);
    }

    #[test]
    fn build_csm_rejects_degenerate_camera() {
        let inv = glam::Mat4::IDENTITY.to_cols_array_2d();
        let to_light = glam::Vec3::Y;
        let ok = CsmCamera {
            near: 0.1,
            far: 100.0,
            forward: [0.0, 0.0, -1.0],
        };
        // Identity inverse VP still fits (all corners unproject validly).
        assert!(build_csm(inv, ok, to_light, None).is_some());
        assert!(build_csm(inv, CsmCamera { far: 0.1, ..ok }, to_light, None).is_none());
        assert!(
            build_csm(
                inv,
                CsmCamera {
                    forward: [0.0, 0.0, 0.0],
                    ..ok
                },
                to_light,
                None,
            )
            .is_none()
        );
    }

    /// The area kinds extend the record without growing it: every field
    /// keeps its offset and the struct stays 144 bytes (nine `vec4`s).
    #[test]
    fn gpu_light_layout_is_pinned() {
        assert_eq!(std::mem::size_of::<GpuLight>(), 144);
        assert_eq!(std::mem::offset_of!(GpuLight, kind), 0);
        assert_eq!(std::mem::offset_of!(GpuLight, direction), 16);
        assert_eq!(std::mem::offset_of!(GpuLight, position), 32);
        assert_eq!(std::mem::offset_of!(GpuLight, color), 48);
        assert_eq!(std::mem::offset_of!(GpuLight, params), 64);
        assert_eq!(std::mem::offset_of!(GpuLight, shadow_vp), 80);
        assert_eq!(
            GpuLight::FIELD_NAMES,
            &[
                "kind",
                "direction",
                "position",
                "color",
                "params",
                "shadow_vp"
            ]
        );
        assert_eq!(
            GpuLightKind::Directional.as_scalar(),
            LIGHT_KIND_DIRECTIONAL
        );
        assert_eq!(GpuLightKind::Point.as_scalar(), LIGHT_KIND_POINT);
        assert_eq!(GpuLightKind::Spot.as_scalar(), LIGHT_KIND_SPOT);
        assert_eq!(GpuLightKind::Rectangle.as_scalar(), LIGHT_KIND_RECTANGLE);
        assert_eq!(GpuLightKind::Disk.as_scalar(), LIGHT_KIND_DISK);
        for kind in [
            GpuLightKind::Directional,
            GpuLightKind::Point,
            GpuLightKind::Spot,
            GpuLightKind::Rectangle,
            GpuLightKind::Disk,
        ] {
            assert_eq!(GpuLightKind::from_scalar(kind.as_scalar()), Some(kind));
        }
        assert_eq!(GpuLightKind::from_scalar(2.5), None);
    }

    /// Rectangle and disk share the punctual record fields by re-purposing
    /// `kind.yzw` and `params.yz`; `direction.w` stays 0 for the IES slot
    /// (#305).
    #[test]
    fn area_lights_pack_without_growing_the_record() {
        let rectangle = LightDesc::Rectangle {
            position: glam::Vec3::new(1.0, 2.0, 3.0),
            u_axis: ornis_core::units::UnitVec3::X,
            v_axis: ornis_core::units::UnitVec3::Z,
            half_width: ornis_core::units::Meters::new(2.0),
            half_height: ornis_core::units::Meters::new(0.5),
            intensity: 4.0,
            color: [1.0, 1.0, 1.0],
            range: ornis_core::units::Meters::new(8.0),
            // Shape shadows are not in this slice: the request is
            // reported, never silently dropped.
            shadow: ornis_assets::scene::ShadowCast::Enabled,
        };
        let built = build_lighting_uniform(
            [0.0; VEC3_COMPONENTS],
            1.0,
            1.0,
            &[rectangle],
            None,
            None,
            0.0,
            0.0,
            0,
            &[],
        );
        assert_eq!(built.stats.dropped_shadows, 1);
        let gpu = built.uniform.lights[0];
        assert_eq!(gpu.kind, [LIGHT_KIND_RECTANGLE, 0.0, 0.0, 1.0]);
        assert_eq!(gpu.direction, [1.0, 0.0, 0.0, 0.0]);
        assert_eq!(gpu.position, [1.0, 2.0, 3.0, 1.0]);
        assert_eq!(gpu.params, [8.0, 2.0, 0.5, -1.0]);

        let disk = LightDesc::Disk {
            position: glam::Vec3::new(0.0, 1.0, 0.0),
            normal: ornis_core::units::UnitVec3::Y,
            radius: ornis_core::units::Meters::new(2.0),
            intensity: 3.0,
            color: [1.0, 1.0, 1.0],
            range: ornis_core::units::Meters::new(6.0),
            shadow: ornis_assets::scene::ShadowCast::Disabled,
        };
        let built = build_lighting_uniform(
            [0.0; VEC3_COMPONENTS],
            1.0,
            1.0,
            &[disk],
            None,
            None,
            0.0,
            0.0,
            0,
            &[],
        );
        let gpu = built.uniform.lights[0];
        assert_eq!(gpu.kind, [LIGHT_KIND_DISK, 0.0, 1.0, 0.0]);
        assert_eq!(gpu.direction, [0.0, 0.0, 1.0, 0.0]);
        assert_eq!(gpu.position, [0.0, 1.0, 0.0, 1.0]);
        assert_eq!(gpu.params, [6.0, 2.0, 0.0, -1.0]);
    }
}
