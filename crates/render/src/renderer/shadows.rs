//! Shadow mapping: 2D-layer and cube-face view matrices, shadow target and pipeline creation, the shadow pre-pass, and the directional fit bounds.
use super::*;
/// Shadow-map layers (one per light slot).
pub const SHADOW_LAYERS: usize = 4;

/// Cascades per directional light for CSM (#121).
pub const CSM_CASCADES: usize = 4;

/// Default practical-split blend: 0 = uniform, 1 = logarithmic.
pub const CSM_SPLIT_LAMBDA: f32 = 0.5;

/// Shadow-map resolution in pixels (square).
///
/// Depth is `Depth32Float`; 1024² × 4 layers ≈ 16 MiB, allocated once
/// at construction. Only lights with `shadow: ShadowCast::Enabled` render into a
/// layer; the rest of the array stays cleared and is never sampled
/// (`params.w = -1.0` skips the lookup branchlessly).
pub const SHADOW_SIZE: u32 = 1024;

/// Directional shadow ortho box: ±half-extent around the origin, light
/// eye at `SHADOW_DIR_DIST` along the to-light direction.
pub const SHADOW_ORTHO_HALF: f32 = 12.0;

const SHADOW_DIR_DIST: f32 = 30.0;

/// Near/far depth margin beyond the directional shadow box (m).
const SHADOW_DIR_DEPTH_MARGIN: f32 = 20.0;

/// Extra far-plane padding for fitted directional shadows (m).
const SHADOW_FIT_FAR_PAD: f32 = 10.0;

/// Quantization of a cascade sphere diameter before it is rounded up (m).
///
/// `2⁻⁶`. Unprojection noise from a camera yaw stays under half a quantum,
/// so the ceiled side — and the texel size — stays bit-identical under a
/// pure rotation. Bevy measures the same length in camera space for the
/// same reason (`calculate_cascade`).
const CSM_DIAMETER_QUANTUM: f32 = 0.015625;

/// Texels of slack added around the ceiled diameter (two on each side).
///
/// Flooring the sphere center onto the texel grid moves the box by less
/// than one texel; two texels of slack on each side still contain the slice.
const CSM_SNAP_PAD_TEXELS: f32 = 4.0;

/// Pull the cascade near plane this far toward the light past the closest
/// caster or frustum corner (m).
const CSM_NEAR_PAD: f32 = 1.0;

/// Absolute axis·Y above which the shadow look-at picks +X as up.
const SHADOW_UP_AXIS_DOT: f32 = 0.98;

/// Depth-bias pair for the shadow pre-pass (2D layers and cube faces
/// share it). The constant term is negligible on `Depth32Float`; the
/// slope term dominates on curved surfaces — large values erode small
/// occluder blobs in the map, small values risk acne (guarded by
/// `shadowed_directional_without_occluder_has_no_acne`).
const SHADOW_DEPTH_BIAS_CONSTANT: i32 = 2;

const SHADOW_DEPTH_BIAS_SLOPE: f32 = 1.0;

/// Point-light shadow cubes (one depth cube per slot) and resolution.
///
/// 512² × 6 faces × 2 cubes ≈ 12 MiB. Sampling is analytic: the
/// hardware picks the face from the fragment→light vector's major
/// axis, and the reference depth uses the same 90° perspective
/// formula as the face renders (near plane [`SHADOW_CUBE_NEAR`], far
/// plane = light range, so no new uniforms are needed).
pub const POINT_SHADOW_CUBES: usize = 2;

/// Face resolution of one point-shadow cube.
pub const SHADOW_CUBE_SIZE: u32 = 512;

/// Near plane shared by the cube-face renders and the analytic
/// sampling formula — change both together.
pub const SHADOW_CUBE_NEAR: f32 = 0.1;

/// Faces on a cube-map shadow (must match [`CUBE_FACES`]).
pub(super) const CUBE_FACE_COUNT: usize = 6;

/// Cube-face axes (direction from the light) with the ups that reproduce
/// the hardware cube-sampling frame (OpenGL/Metal convention: +X: (−z,−y),
/// −X: (+z,−y), +Y: (+x,+z), −Y: (+x,−z), +Z: (+x,−y), −Z: (−x,−y)).
/// The U direction matches by construction; the V match needs the
/// projection Y-mirror in [`point_cube_face_vp`] (rasterization puts
/// NDC y+1 at texture row 0, the sampler reads v=0 from the top).
/// Keep both together: correct depths at mirrored texels are what the
/// sampler then misses (all-lit point shadows).
const CUBE_FACES: [([f32; 3], [f32; 3]); CUBE_FACE_COUNT] = [
    ([1.0, 0.0, 0.0], [0.0, -1.0, 0.0]),
    ([-1.0, 0.0, 0.0], [0.0, -1.0, 0.0]),
    ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
    ([0.0, -1.0, 0.0], [0.0, 0.0, -1.0]),
    ([0.0, 0.0, 1.0], [0.0, -1.0, 0.0]),
    ([0.0, 0.0, -1.0], [0.0, -1.0, 0.0]),
];

/// Pick an up vector non-parallel to the given shadow axis.
pub(super) fn shadow_up(axis: glam::Vec3) -> glam::Vec3 {
    if axis.y.abs() > SHADOW_UP_AXIS_DOT {
        glam::Vec3::X
    } else {
        glam::Vec3::Y
    }
}

/// Light-space clip matrix for a shadowed directional light: ortho box
/// ±[`SHADOW_ORTHO_HALF`] around the origin, eye on the light side.
/// Same `directx` depth convention as the main camera, so stored
/// depths compare directly in the evaluator.
pub(crate) fn dir_shadow_vp(to_light: glam::Vec3) -> [[f32; 4]; 4] {
    let view = glam::camera::rh::view::look_at_mat4(
        to_light * SHADOW_DIR_DIST,
        glam::Vec3::ZERO,
        shadow_up(to_light),
    );
    let proj = glam::camera::rh::proj::directx::orthographic(
        -SHADOW_ORTHO_HALF,
        SHADOW_ORTHO_HALF,
        -SHADOW_ORTHO_HALF,
        SHADOW_ORTHO_HALF,
        SHADOW_DIR_DIST - SHADOW_DIR_DEPTH_MARGIN,
        SHADOW_DIR_DIST + SHADOW_DIR_DEPTH_MARGIN,
    );
    (proj * view).to_cols_array_2d()
}

/// Uniform split at fraction `t` of the camera range.
fn uniform_split(near: f32, far: f32, t: f32) -> f32 {
    near + (far - near) * t
}

/// Logarithmic split at fraction `t`: geometric progression from `near` to `far`.
fn log_split(near: f32, far: f32, t: f32) -> f32 {
    near * (far / near).powf(t)
}

/// Cascade boundaries for a directional light (practical split blend, #121).
///
/// Returns `CSM_CASCADES + 1` distances from `near` to `far`; entries beyond
/// `num_cascades` repeat `far` so the layout stays DSL-friendly (fixed
/// `array<f32>`). `lambda` blends logarithmic (`1`) and uniform (`0`);
/// degenerate ranges fall back to `near`/`far` without NaN.
pub(super) fn cascade_splits(
    near: f32,
    far: f32,
    num_cascades: usize,
    lambda: f32,
) -> [f32; CSM_CASCADES + 1] {
    // facade: validate inputs, blend the per-fraction helpers below.
    let count = num_cascades.clamp(1, CSM_CASCADES);
    let clamped = lambda.clamp(0.0, 1.0);
    if !(near.is_finite() && far.is_finite() && near > 0.0 && far > near) {
        return fallback_splits(near, far);
    }
    let mut splits = [far; CSM_CASCADES + 1];
    splits[0] = near;
    for (i, slot) in splits.iter_mut().enumerate().take(count).skip(1) {
        let t = i as f32 / count as f32;
        *slot = clamped * log_split(near, far, t) + (1.0 - clamped) * uniform_split(near, far, t);
    }
    splits
}

/// Degenerate-range fallback: first entry `near`, the rest `far`.
fn fallback_splits(near: f32, far: f32) -> [f32; CSM_CASCADES + 1] {
    let mut splits = [far; CSM_CASCADES + 1];
    splits[0] = near;
    splits
}

/// Bounding sphere of the slice corners, or `None` for non-finite input.
fn slice_bounding_sphere(corners: &[[f32; 3]; 8]) -> Option<(glam::Vec3, f32)> {
    let mut center = glam::Vec3::ZERO;
    for corner in corners {
        let p = glam::Vec3::from_array(*corner);
        if !p.is_finite() {
            return None;
        }
        center += p;
    }
    let center = center / corners.len() as f32;
    let radius = bounding_radius(center, corners);
    (radius > 0.0 && radius.is_finite()).then_some((center, radius))
}

/// Max distance from `center` to the corners.
fn bounding_radius(center: glam::Vec3, corners: &[[f32; 3]; 8]) -> f32 {
    corners
        .iter()
        .map(|c| center.distance(glam::Vec3::from_array(*c)))
        .fold(0.0, f32::max)
}

/// Light-space AABB of world-space frustum-slice corners under `view`.
fn light_space_aabb(view: glam::Mat4, corners: &[[f32; 3]; 8]) -> (glam::Vec3, glam::Vec3) {
    let mut min = glam::Vec3::splat(f32::INFINITY);
    let mut max = glam::Vec3::splat(f32::NEG_INFINITY);
    for corner in corners {
        let p = view.transform_point3(glam::Vec3::from_array(*corner));
        min = min.min(p);
        max = max.max(p);
    }
    (min, max)
}

/// Snap one coordinate down onto the texel grid.
fn snap_down_to_texel(value: f32, texel: f32) -> f32 {
    (value / texel).floor() * texel
}

/// Rotation-only light view anchored at the world origin.
///
/// Directional lights have no position. A view built from the moving
/// slice center drags the texel grid with the camera, and snapping in
/// that frame does not stabilize anything (Bevy keeps `world_from_light`
/// orthonormal with zero translation for the same reason).
fn csm_light_view(to_light: glam::Vec3) -> glam::Mat4 {
    glam::camera::rh::view::look_at_mat4(glam::Vec3::ZERO, -to_light, shadow_up(to_light))
}

/// Map side in world units: ceiled diameter of the slice sphere, plus
/// [`CSM_SNAP_PAD_TEXELS`] of slack. `None` when the slice or the
/// resolution is degenerate.
fn cascade_map_side(corners: &[[f32; 3]; 8], resolution: u32) -> Option<f32> {
    let (_, radius) = slice_bounding_sphere(corners)?;
    if resolution == 0 || !radius.is_finite() {
        return None;
    }
    let diameter = (radius * 2.0 / CSM_DIAMETER_QUANTUM).round() * CSM_DIAMETER_QUANTUM;
    let raw = diameter.ceil();
    if !(raw > 0.0 && raw.is_finite()) {
        return None;
    }
    let side = (raw + CSM_SNAP_PAD_TEXELS * raw / resolution as f32).ceil();
    (side > 0.0 && side.is_finite()).then_some(side)
}

/// Which corner of an AABB each slot picks: `0` is min, `1` is max, per axis.
const AABB_CORNER_SIGN: [[u8; 3]; 8] = [
    [0, 0, 0],
    [1, 0, 0],
    [0, 1, 0],
    [1, 1, 0],
    [0, 0, 1],
    [1, 0, 1],
    [0, 1, 1],
    [1, 1, 1],
];

/// Eight corners of an axis-aligned box.
fn aabb_corners(min: [f32; 3], max: [f32; 3]) -> [[f32; 3]; 8] {
    AABB_CORNER_SIGN.map(|sign| {
        [
            if sign[0] == 0 { min[0] } else { max[0] },
            if sign[1] == 0 { min[1] } else { max[1] },
            if sign[2] == 0 { min[2] } else { max[2] },
        ]
    })
}

/// Widen a light-space z range so it also covers `corners`.
fn include_z(view: glam::Mat4, corners: &[[f32; 3]; 8], z: (f32, f32)) -> (f32, f32) {
    let (min, max) = light_space_aabb(view, corners);
    (z.0.min(min.z), z.1.max(max.z))
}

/// Cascade view-projection for one camera-frustum slice (CSM, #121).
///
/// The light view is rotation-only ([`csm_light_view`]). The map side is
/// the ceiled diameter of the slice's bounding sphere, and the sphere
/// center is floored onto that texel grid — the stable-CSM fit from
/// Bevy's `calculate_cascade`. Depth covers `depth_world` (the whole
/// camera frustum) and, when `casters` is set, the scene AABB as well,
/// so a caster outside the slice or behind the camera still reaches the
/// map. Degenerate input falls back to [`dir_shadow_vp`].
pub(super) fn cascade_shadow_vp(
    to_light: glam::Vec3,
    corners_world: [[f32; 3]; 8],
    depth_world: [[f32; 3]; 8],
    casters: Option<([f32; 3], [f32; 3])>,
    resolution: u32,
) -> [[f32; 4]; 4] {
    // facade: sphere side, origin-anchored view, snap, depth union.
    let Some((center, _)) = slice_bounding_sphere(&corners_world) else {
        return dir_shadow_vp(to_light);
    };
    let Some(side) = cascade_map_side(&corners_world, resolution) else {
        return dir_shadow_vp(to_light);
    };
    let view = csm_light_view(to_light);
    let texel = side / resolution as f32;
    let center_ls = view.transform_point3(center);
    let snapped_x = snap_down_to_texel(center_ls.x, texel);
    let snapped_y = snap_down_to_texel(center_ls.y, texel);
    let half = side * HALF;
    let mut z = {
        let (min, max) = light_space_aabb(view, &depth_world);
        (min.z, max.z)
    };
    if let Some((min, max)) = casters {
        z = include_z(view, &aabb_corners(min, max), z);
    }
    let proj = glam::camera::rh::proj::directx::orthographic(
        snapped_x - half,
        snapped_x + half,
        snapped_y - half,
        snapped_y + half,
        -z.1 - CSM_NEAR_PAD,
        -z.0 + SHADOW_FIT_FAR_PAD,
    );
    (proj * view).to_cols_array_2d()
}

/// Unproject one NDC point to world space, or `None` at/behind the camera.
fn unproject_ndc(inv_view_proj: glam::Mat4, ndc: [f32; 3]) -> Option<[f32; 3]> {
    let world = inv_view_proj * glam::Vec4::new(ndc[0], ndc[1], ndc[2], 1.0);
    if world.w <= 0.0 || !world.is_finite() {
        return None;
    }
    Some((world.truncate() / world.w).to_array())
}

/// Components of one frustum-slice corner (`x`, `y`, `z`).
const CORNER_LANES: usize = 3;

/// Corners of a frustum slice: the near square and the far square.
const FRUSTUM_CORNERS: usize = 8;

/// NDC z of a positive view `depth` under the scene camera convention.
///
/// Standard DirectX: `far/range - near·far/(range·depth)`. Reverse-Z finite
/// is `1` minus that. Infinite reverse-Z is `near/depth`.
pub(super) fn ndc_z_from_view_depth(
    near: f32,
    far: f32,
    depth: f32,
    reverse_z: bool,
    infinite_far: bool,
) -> f32 {
    if reverse_z && infinite_far {
        return near / depth;
    }
    let range = far - near;
    let standard = far / range - near * far / range / depth;
    if reverse_z { 1.0 - standard } else { standard }
}

/// World-space corners of a camera-frustum slice (CSM, #121).
///
/// Unprojects the NDC square at the view depths `split_near`/`split_far`
/// through `inv_view_proj` (directx depth convention, like the main
/// camera). Split bounds clamp into `[near, far]`; degenerate ranges
/// return `None` so callers fall back to the legacy shadow box.
#[cfg(test)]
pub(super) fn frustum_slice_corners(
    inv_view_proj: [[f32; 4]; 4],
    near: f32,
    far: f32,
    split_near: f32,
    split_far: f32,
) -> Option<[[f32; CORNER_LANES]; FRUSTUM_CORNERS]> {
    frustum_slice_corners_ex(
        inv_view_proj,
        near,
        far,
        split_near,
        split_far,
        false,
        false,
    )
}

/// [`frustum_slice_corners`] under reverse-Z and optional infinite far.
pub(super) fn frustum_slice_corners_ex(
    inv_view_proj: [[f32; 4]; 4],
    near: f32,
    far: f32,
    split_near: f32,
    split_far: f32,
    reverse_z: bool,
    infinite_far: bool,
) -> Option<[[f32; CORNER_LANES]; FRUSTUM_CORNERS]> {
    // facade: validate the range, map depths to NDC, unproject the slice.
    if !(near > 0.0 && far > near && near.is_finite() && far.is_finite()) {
        return None;
    }
    let inv = glam::Mat4::from_cols_array_2d(&inv_view_proj);
    if !inv.is_finite() {
        return None;
    }
    let lo = split_near.clamp(near, far);
    let hi = split_far.clamp(near, far);
    if lo >= hi {
        return None;
    }
    let mut corners = [[0.0; CORNER_LANES]; FRUSTUM_CORNERS];
    let mut idx = 0;
    for depth in [lo, hi] {
        let z = ndc_z_from_view_depth(near, far, depth, reverse_z, infinite_far);
        for xy in [[-1.0, -1.0], [1.0, -1.0], [-1.0, 1.0], [1.0, 1.0]] {
            corners[idx] = unproject_ndc(inv, [xy[0], xy[1], z])?;
            idx += 1;
        }
    }
    Some(corners)
}

/// Scene fit for one directional shadow map: `(center, half-extent)` from
/// a scene AABB (`min`/`max` corners, e.g. over instance translations and
/// custom-geometry points). The half-extent never shrinks below
/// [`SHADOW_ORTHO_HALF`], so small scenes keep the legacy box exactly;
/// non-finite inputs fall back to the origin default instead of poisoning
/// the projection.
pub fn shadow_fit_for_bounds(min: [f32; 3], max: [f32; 3]) -> ([f32; 3], f32) {
    let center = [
        (min[0] + max[0]) * HALF,
        (min[1] + max[1]) * HALF,
        (min[2] + max[2]) * HALF,
    ];
    let half = ((max[0] - min[0]) * HALF)
        .max((max[1] - min[1]) * HALF)
        .max((max[2] - min[2]) * HALF)
        .max(SHADOW_ORTHO_HALF);
    if center.iter().all(|v| v.is_finite()) && half.is_finite() {
        (center, half)
    } else {
        ([0.0, 0.0, 0.0], SHADOW_ORTHO_HALF)
    }
}

/// Light-space clip matrix for a shadowed directional light fitted to the
/// scene: ortho box ±`half` around `center`, eye at `half + 20` along the
/// to-light direction, depth range covering the box diameter plus margin.
/// Same `directx` depth convention as [`dir_shadow_vp`]; only used when a
/// scene fit was set via [`Renderer3D::set_shadow_bounds`].
pub(crate) fn dir_shadow_vp_fitted(
    to_light: glam::Vec3,
    center: [f32; 3],
    half: f32,
) -> [[f32; 4]; 4] {
    let dist = half + SHADOW_DIR_DEPTH_MARGIN;
    let c = glam::Vec3::from_array(center);
    let view = glam::camera::rh::view::look_at_mat4(c + to_light * dist, c, shadow_up(to_light));
    let proj = glam::camera::rh::proj::directx::orthographic(
        -half,
        half,
        -half,
        half,
        1.0,
        dist + half + SHADOW_FIT_FAR_PAD,
    );
    (proj * view).to_cols_array_2d()
}

/// Light-space clip matrix for a shadowed spotlight: perspective cone
/// (`2 × outer_angle`, aspect 1) from the light position along the
/// emission axis, far plane at the light range.
pub(crate) fn spot_shadow_vp(
    position: [f32; 3],
    axis: glam::Vec3,
    outer_angle_deg: f32,
    range: f32,
) -> [[f32; 4]; 4] {
    let eye = glam::Vec3::from_array(position);
    let view = glam::camera::rh::view::look_at_mat4(eye, eye + axis, shadow_up(axis));
    let proj = glam::camera::rh::proj::directx::perspective(
        outer_angle_deg.to_radians() * 2.0,
        1.0,
        HALF,
        range.max(1.0),
    );
    (proj * view).to_cols_array_2d()
}

/// Light-space clip matrix for one cube face of a shadowed point
/// light: 90° perspective (aspect 1) from the light position along
/// the face axis, far plane at the light range. Matches the analytic
/// sampling formula (`SHADOW_CUBE_NEAR`, `range.max(1.0)`).
///
/// The Y row of the projection is negated: rasterization maps NDC y+1
/// to texture row 0 (top), while the hardware cube-sampling frame
/// reads v=0 from the top with the GL axis convention (`CUBE_FACES`),
/// so an unmirrored render lands V-flipped versus the sampler (small
/// centered occluders vanish, large blobs only partly overlap). The
/// negation is a reflection — winding flips, so cube faces render
/// through the mirrored shadow pipeline (`front_face: Cw`).
pub(crate) fn point_cube_face_vp(position: [f32; 3], range: f32, face: usize) -> [[f32; 4]; 4] {
    let (dir, up) = CUBE_FACES[face % CUBE_FACE_COUNT];
    let eye = glam::Vec3::from_array(position);
    let view = glam::camera::rh::view::look_at_mat4(
        eye,
        eye + glam::Vec3::from_array(dir),
        glam::Vec3::from_array(up),
    );
    let proj = glam::camera::rh::proj::directx::perspective(
        std::f32::consts::FRAC_PI_2,
        1.0,
        SHADOW_CUBE_NEAR,
        range.max(1.0),
    );
    let mut vp = (proj * view).to_cols_array_2d();
    // Mirror NDC y (whole row 1 — a single element would distort,
    // not reflect).
    for col in vp.iter_mut() {
        col[1] = -col[1];
    }
    vp
}

/// Labels for one depth-array pool (texture, layer view, array view, VP buffer).
struct DepthPoolLabels {
    texture: &'static str,
    layer: &'static str,
    array: &'static str,
    buffer: &'static str,
}

/// Layers of the point-shadow cube array (cubes × faces).
const POINT_SHADOW_FACE_LAYERS: usize = POINT_SHADOW_CUBES * CUBE_FACE_COUNT;

/// Depth-array pool shared by the legacy shadow maps, the CSM cascades,
/// and the point-light cube faces: one square depth texture, a 2D view
/// per layer, one sampling view, and a VP uniform per layer.
#[allow(clippy::type_complexity)]
fn create_depth_array_pool<const LAYERS: usize>(
    device: &wgpu::Device,
    labels: DepthPoolLabels,
    size: u32,
    array_dim: wgpu::TextureViewDimension,
) -> (
    wgpu::Texture,
    [wgpu::TextureView; LAYERS],
    wgpu::TextureView,
    [wgpu::Buffer; LAYERS],
) {
    let maps = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(labels.texture),
        size: wgpu::Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: LAYERS as u32,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let views = std::array::from_fn(|layer| {
        maps.create_view(&wgpu::TextureViewDescriptor {
            label: Some(labels.layer),
            dimension: Some(wgpu::TextureViewDimension::D2),
            base_array_layer: layer as u32,
            array_layer_count: Some(1),
            ..Default::default()
        })
    });
    let array_view = maps.create_view(&wgpu::TextureViewDescriptor {
        label: Some(labels.array),
        dimension: Some(array_dim),
        ..Default::default()
    });
    let vp_buffers = std::array::from_fn(|_| {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(labels.buffer),
            size: std::mem::size_of::<CameraUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    });
    (maps, views, array_view, vp_buffers)
}

/// Where one shadow draw lands, and whether that pass clears first.
#[derive(Clone, Copy)]
struct TileViewport {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    clear: bool,
    /// Draw the depth-1 triangle into this rect before the casters.
    reset: bool,
}

/// The atlas depth image and the two views that sample and rasterize it.
pub(super) struct AtlasImages {
    /// Depth attachment. Allocated on the first frame that enables the atlas.
    pub(super) maps: wgpu::Texture,
    /// `D2Array` view the lighting pass samples.
    pub(super) view: wgpu::TextureView,
    /// `D2` view tiles are rasterized into.
    pub(super) render_view: wgpu::TextureView,
}

pub(super) fn create_atlas_images(device: &wgpu::Device, side: u32) -> AtlasImages {
    let maps = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("shadow atlas"),
        size: wgpu::Extent3d {
            width: side,
            height: side,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = maps.create_view(&wgpu::TextureViewDescriptor {
        label: Some("shadow atlas sample"),
        dimension: Some(wgpu::TextureViewDimension::D2Array),
        ..Default::default()
    });
    let render_view = maps.create_view(&wgpu::TextureViewDescriptor {
        label: Some("shadow atlas render"),
        dimension: Some(wgpu::TextureViewDimension::D2),
        ..Default::default()
    });
    AtlasImages {
        maps,
        view,
        render_view,
    }
}

pub(super) fn create_atlas_vp_buffers(device: &wgpu::Device) -> Vec<wgpu::Buffer> {
    (0..shadow_atlas::MAX_ATLAS_DRAWS)
        .map(|_| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("shadow atlas VP"),
                size: std::mem::size_of::<CameraUniform>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        })
        .collect()
}

impl Renderer3D {
    /// Depth-only skinned pipeline for the shadow pre-pass: the same
    /// palette-blend vertex stage over the skinned bind-group layout, no
    /// fragment stage (varyings are discarded, like the classic shadow
    /// pipeline).
    ///
    /// `mirror_y` selects the cube-face variant (`front_face: Cw`), same
    /// convention as [`create_shadow_pipeline`](Self::create_shadow_pipeline).
    pub(super) fn create_skinned_shadow_pipeline(
        device: &wgpu::Device,
        skinned_bind_group_layout: &wgpu::BindGroupLayout,
        mirror_y: bool,
    ) -> wgpu::RenderPipeline {
        let vs_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("skinned shadow vertex"),
            source: wgpu::ShaderSource::Wgsl(Cow::Owned(wgsl_vertex_source_skinned())),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("skinned shadow pipeline layout"),
            bind_group_layouts: &[Some(skinned_bind_group_layout)],
            immediate_size: 0,
        });
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("skinned shadow pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &vs_module,
                entry_point: Some(skinned_entry_point()),
                buffers: &[Some(SkinnedVertex::desc())],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            // Depth-only: no color targets, varyings are discarded.
            fragment: None,
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: if mirror_y {
                    wgpu::FrontFace::Cw
                } else {
                    wgpu::FrontFace::Ccw
                },
                cull_mode: Some(wgpu::Face::Back),
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState {
                    constant: SHADOW_DEPTH_BIAS_CONSTANT,
                    slope_scale: SHADOW_DEPTH_BIAS_SLOPE,
                    clamp: 0.0,
                },
            }),
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview_mask: None,
            cache: None,
        })
    }

    /// Allocate the shadow-map array, per-layer views, the sampling
    /// array view, VP uniform buffers and the comparison sampler.
    #[allow(clippy::type_complexity)]
    pub(super) fn create_shadow_targets(
        device: &wgpu::Device,
    ) -> (
        wgpu::Texture,
        [wgpu::TextureView; SHADOW_LAYERS],
        wgpu::TextureView,
        [wgpu::Buffer; SHADOW_LAYERS],
        wgpu::Sampler,
    ) {
        let (shadow_maps, shadow_views, shadow_array_view, shadow_vp_buffers) =
            create_depth_array_pool::<SHADOW_LAYERS>(
                device,
                DepthPoolLabels {
                    texture: "shadow maps",
                    layer: "shadow map layer",
                    array: "shadow map array",
                    buffer: "shadow VP buffer",
                },
                SHADOW_SIZE,
                wgpu::TextureViewDimension::D2Array,
            );
        let shadow_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("shadow comparison sampler"),
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..crate::flags::SamplerKind::LinearClamp.descriptor()
        });
        (
            shadow_maps,
            shadow_views,
            shadow_array_view,
            shadow_vp_buffers,
            shadow_sampler,
        )
    }

    /// Allocate the CSM depth pool: one layer per cascade with per-layer
    /// views, the sampling array view, and VP uniform buffers (#121).
    /// Shares the depth-only pipelines and the comparison sampler with
    /// the legacy pool (same format, same bias).
    pub(super) fn create_csm_targets(
        device: &wgpu::Device,
    ) -> (
        wgpu::Texture,
        [wgpu::TextureView; CSM_CASCADES],
        wgpu::TextureView,
        [wgpu::Buffer; CSM_CASCADES],
    ) {
        create_depth_array_pool::<CSM_CASCADES>(
            device,
            DepthPoolLabels {
                texture: "csm maps",
                layer: "csm map layer",
                array: "csm map array",
                buffer: "csm VP buffer",
            },
            SHADOW_SIZE,
            wgpu::TextureViewDimension::D2Array,
        )
    }

    /// Depth-only pipeline for the shadow pre-pass. It reuses the
    /// gbuffer vertex shader (and its bind group layout): each layer
    /// binds its light-space VP buffer into the `camera` slot, so no
    /// new shader or layout is needed. A depth bias (constant + slope)
    /// fights acne; the evaluator adds a small reference bias on top.
    ///
    /// `mirror_y` selects the cube-face variant (`front_face: Cw`):
    /// cube VPs mirror NDC y (see [`point_cube_face_vp`]), which flips
    /// winding, so faces must cull the mirrored side.
    pub(super) fn create_shadow_pipeline(
        device: &wgpu::Device,
        gbuffer_bind_group_layout: &wgpu::BindGroupLayout,
        mirror_y: bool,
    ) -> wgpu::RenderPipeline {
        let layouts = [Some(gbuffer_bind_group_layout)];
        let entry = shaders::gbuffer_generated::VS_ENTRY;
        Self::build_shadow_pipeline(device, &layouts, entry, mirror_y)
    }

    /// [`Self::create_shadow_pipeline`] on the indirect vertex entry, which
    /// reads each drawn slot from a group-1 list (#337 caster culling): the
    /// same shader module, matrices, and raster state.
    pub(super) fn create_listed_shadow_pipeline(
        device: &wgpu::Device,
        gbuffer_bind_group_layout: &wgpu::BindGroupLayout,
        indices_bind_group_layout: &wgpu::BindGroupLayout,
        mirror_y: bool,
    ) -> wgpu::RenderPipeline {
        let layouts = [
            Some(gbuffer_bind_group_layout),
            Some(indices_bind_group_layout),
        ];
        let entry = shaders::gbuffer_generated::VS_INDIRECT_ENTRY;
        Self::build_shadow_pipeline(device, &layouts, entry, mirror_y)
    }

    /// Depth-only shadow pipeline over `layouts` with vertex `entry`.
    fn build_shadow_pipeline(
        device: &wgpu::Device,
        layouts: &[Option<&wgpu::BindGroupLayout>],
        entry: &str,
        mirror_y: bool,
    ) -> wgpu::RenderPipeline {
        let vs_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("shadow vertex"),
            source: wgpu::ShaderSource::Wgsl(Cow::Owned(shaders::gbuffer_vertex())),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("shadow pipeline layout"),
            bind_group_layouts: layouts,
            immediate_size: 0,
        });
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("shadow pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &vs_module,
                entry_point: Some(entry),
                buffers: &[Some(Vertex::desc())],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            // Depth-only: no color targets, varyings are discarded.
            fragment: None,
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: if mirror_y {
                    wgpu::FrontFace::Cw
                } else {
                    wgpu::FrontFace::Ccw
                },
                cull_mode: Some(wgpu::Face::Back),
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState {
                    constant: SHADOW_DEPTH_BIAS_CONSTANT,
                    slope_scale: SHADOW_DEPTH_BIAS_SLOPE,
                    clamp: 0.0,
                },
            }),
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview_mask: None,
            cache: None,
        })
    }

    /// Allocate the point-shadow cube array, per-face views, the
    /// sampling cube-array view and per-face VP uniform buffers.
    /// Rendering reuses the depth-only shadow pipeline (same gbuffer
    /// vertex layout); only the bound VP buffer and target view change
    /// per face.
    #[allow(clippy::type_complexity)]
    pub(super) fn create_shadow_cube_targets(
        device: &wgpu::Device,
    ) -> (
        wgpu::Texture,
        [wgpu::TextureView; POINT_SHADOW_CUBES * CUBE_FACE_COUNT],
        wgpu::TextureView,
        [wgpu::Buffer; POINT_SHADOW_CUBES * CUBE_FACE_COUNT],
    ) {
        create_depth_array_pool::<POINT_SHADOW_FACE_LAYERS>(
            device,
            DepthPoolLabels {
                texture: "point shadow cubes",
                layer: "point shadow cube face",
                array: "point shadow cube array",
                buffer: "point shadow face VP buffer",
            },
            SHADOW_CUBE_SIZE,
            wgpu::TextureViewDimension::CubeArray,
        )
    }

    /// Render depth pre-passes for the `0..shadow_count` layers assigned
    /// by [`set_lights`](Self::set_lights); a no-op without shadowed
    /// lights. Runs before lighting/forward in every frame path
    /// (legacy `render_scene` and the `LightingPass` plan pass call it
    /// explicitly).
    pub fn render_shadows(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        mesh: &Mesh,
        instance_count: u32,
    ) {
        self.render_shadows_with_custom(device, encoder, mesh, instance_count, &[]);
    }

    /// Depth pre-pass with per-entity custom draws: the same layers and
    /// cube faces [`render_shadows`](Self::render_shadows) covers, one
    /// render pass per layer/face cleared once.
    ///
    /// The shared `mesh` batch draws first, then each entry of `customs`
    /// in order: [`SkinnedDraw::Cpu`] entries (from
    /// [`CustomGbufferDraw::shadow`]) draw through the classic depth
    /// pipeline from their per-object slot, [`SkinnedDraw::Gpu`] entries
    /// through the skinned depth pipeline with their palette slot — never
    /// bind-pose depth for a GPU claim. A stale handle records no commands
    /// for that entry. With empty `customs` the command stream matches
    /// [`render_shadows`](Self::render_shadows) exactly. A no-op without
    /// shadowed lights, or when both the batch and `customs` are empty.
    pub fn render_shadows_with_custom(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        mesh: &Mesh,
        instance_count: u32,
        customs: &[CustomGbufferDraw<'_>],
    ) {
        self.render_shadows_batch(device, encoder, mesh, instance_count, customs);
    }

    /// Render shared, legacy custom and textured static meshes into the same
    /// shadow maps. Textured ranges use the existing opaque depth-only
    /// pipeline; texture alpha is not sampled. Includes atlas and cube faces.
    ///
    /// When atlas caching is enabled the caller's caster stamp must also
    /// change when textured casters or their transforms change.
    ///
    /// # Errors
    /// Returns the first textured range that overflows `u32`. The shared
    /// batch, the custom casters and the other textured casters are still drawn.
    #[allow(clippy::too_many_arguments)]
    // qual:allow(srp, max_parameters=6) reason: "the shared mesh, the custom casters and the textured casters share one shadow pass"
    pub fn render_shadows_with_textured(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        mesh: &Mesh,
        instance_count: u32,
        customs: &[CustomGbufferDraw<'_>],
        textured: &[TexturedGbufferDraw<'_>],
    ) -> Result<(), crate::frame_exec::TexturedFrameError> {
        if textured.is_empty() {
            self.render_shadows_with_custom(device, encoder, mesh, instance_count, customs);
            return Ok(());
        }
        let (ranges, error) = textured_shadow_ranges(
            &textured
                .iter()
                .map(|draw| (draw.instance_offset, draw.instance_count))
                .collect::<Vec<_>>(),
        );
        let mut draws = customs.to_vec();
        for (draw, range) in textured.iter().zip(ranges) {
            let Some(range) = range else {
                continue;
            };
            draws.extend(range.map(|instance_slot| CustomGbufferDraw {
                mesh: draw.mesh,
                instance_slot,
                draw: SkinnedDraw::Cpu,
                shadow: SkinnedDraw::Cpu,
                morph: None,
                ik: None,
                lod: 0,
            }));
        }
        self.render_shadows_batch(device, encoder, mesh, instance_count, &draws);
        match error {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    /// Layer/cube loop of the depth pre-pass over the staged range.
    ///
    /// Shadows never reuse the camera-compacted batch: the pre-pass must
    /// cover every caster whose shadow can reach the frame, including
    /// casters outside the camera frustum. With frame culling on (#337),
    /// each layer, cascade, cube face, and atlas tile instead draws its own
    /// caster list, culled against that view's own light-space matrix.
    fn render_shadows_batch(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        mesh: &Mesh,
        instance_count: u32,
        customs: &[CustomGbufferDraw<'_>],
    ) {
        if instance_count == 0 && customs.is_empty() {
            return;
        }
        let views = self.shadow_view_set();
        self.sync_shadow_sample(device);
        if views.is_empty() {
            return;
        }
        let lists = self.shadow_caster_lists(device, mesh, instance_count, views);
        let draw = ShadowDraw {
            mesh,
            customs,
            lod: self.shadow_lod(),
            lists: lists.as_ref(),
            instance_count,
        };
        for layer in 0..views.layers {
            self.render_shadow_view_batch(
                device,
                encoder,
                &draw,
                ShadowView::Layer(layer),
                &self.shadow_vp_buffers[layer],
                &self.shadow_views[layer],
                None,
            );
        }
        for layer in 0..views.cascades {
            self.render_shadow_view_batch(
                device,
                encoder,
                &draw,
                ShadowView::Cascade(layer),
                &self.csm_vp_buffers[layer],
                &self.csm_views[layer],
                None,
            );
        }
        // Cubes stay closed while the atlas is on (`cube_faces` is `0`). A
        // point that did not fit is dropped whole, never half-drawn.
        for face in 0..views.cube_faces {
            self.render_shadow_view_batch(
                device,
                encoder,
                &draw,
                ShadowView::CubeFace(face),
                &self.shadow_cube_vp_buffers[face],
                &self.shadow_cube_views[face],
                None,
            );
        }
        if views.atlas {
            self.render_atlas_draws(device, encoder, &draw);
        }
    }

    /// Shadow views of this frame's depth pre-pass, from the published
    /// layer, cube, and cascade counts and the latched atlas mode.
    fn shadow_view_set(&self) -> ShadowViewSet {
        let relaxed = std::sync::atomic::Ordering::Relaxed;
        let atlas = self.atlas_latched.load(relaxed);
        let legacy = usize::from(!atlas);
        let layers = self.shadow_count.load(relaxed).min(SHADOW_LAYERS as u32);
        let cubes = self.point_shadow_count.load(relaxed);
        let cubes = cubes.min(POINT_SHADOW_CUBES as u32) as usize;
        let cascades = self.csm_count.load(relaxed).min(CSM_CASCADES as u32);
        ShadowViewSet {
            layers: legacy * layers as usize,
            cascades: cascades as usize,
            cube_faces: legacy * cubes * CUBE_FACE_COUNT,
            atlas,
        }
    }

    /// One depth-only draw set into a shadow view: the shared batch (all
    /// slots, or the view's caster list) plus the custom entries through
    /// the classic pipeline, then the GPU-skinned entries through the
    /// skinned pipeline — a single pass with one clear. Shared by 2D
    /// layers, cascades, cube faces, and atlas tiles (same layouts,
    /// mirrored pipelines for faces).
    #[allow(clippy::too_many_arguments)]
    fn render_shadow_view_batch(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        draw: &ShadowDraw<'_>,
        view_kind: ShadowView,
        vp_buffer: &wgpu::Buffer,
        view: &wgpu::TextureView,
        viewport: Option<TileViewport>,
    ) {
        let (classic_pipeline, skinned_pipeline) = match view_kind.mirrored() {
            true => (
                &self.shadow_cube_pipeline,
                &self.skinned_shadow_cube_pipeline,
            ),
            false => (&self.shadow_pipeline, &self.skinned_shadow_pipeline),
        };
        let ShadowDraw {
            mesh, customs, lod, ..
        } = *draw;
        let per_object = read_lock(&self.per_object_buffer);
        let material = read_lock(&self.material_buffer);
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("shadow bind group"),
            layout: &self.gbuffer_bind_group_layout,
            entries: &shaders::bind_group_entries(
                &shaders::gbuffer_generated::GBUFFER_RESOURCES,
                |r| match r.name {
                    "camera" => Some(vp_buffer.as_entire_binding()),
                    "per_objects" => Some(per_object.as_entire_binding()),
                    "materials" => Some(material.as_entire_binding()),
                    _ => None,
                },
            )
            .unwrap_or_default(),
        });
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("shadow pass"),
            color_attachments: &[],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view,
                depth_ops: Some(wgpu::Operations {
                    load: if viewport.is_none_or(|tile| tile.clear) {
                        wgpu::LoadOp::Clear(1.0)
                    } else {
                        wgpu::LoadOp::Load
                    },
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        if let Some(tile) = viewport {
            pass.set_viewport(tile.x, tile.y, tile.width, tile.height, 0.0, 1.0);
            // The viewport maps NDC into the tile. The scissor is what stops
            // the triangle from writing the gutter or the next tile.
            pass.set_scissor_rect(
                tile.x as u32,
                tile.y as u32,
                tile.width as u32,
                tile.height as u32,
            );
            if tile.reset {
                pass.set_pipeline(&self.atlas_clear_pipeline);
                pass.draw(0..Self::ATLAS_CLEAR_VERTICES, 0..1);
            }
        }
        draw.batch(view_kind)
            .record(&mut pass, mesh, classic_pipeline, &bind_group);
        pass.set_pipeline(classic_pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        for custom in customs {
            match custom.shadow {
                SkinnedDraw::Cpu => {
                    pass.set_vertex_buffer(0, custom.mesh.vertex_buffer.slice(..));
                    pass.set_index_buffer(
                        custom.mesh.index_buffer.slice(..),
                        wgpu::IndexFormat::Uint32,
                    );
                    let level = custom.shadow_level(lod);
                    pass.draw_indexed(
                        level.indices(),
                        level.base_vertex,
                        custom.instance_slot..custom.instance_slot + 1,
                    );
                }
                SkinnedDraw::Gpu(handle) => {
                    if handle.index()
                        >= self
                            .palette_count
                            .load(std::sync::atomic::Ordering::Relaxed)
                            as usize
                    {
                        continue;
                    }
                    let palette = read_lock(&self.palette_buffer);
                    let previous_palette = read_lock(&self.previous_palette_buffer);
                    let skinned_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                        label: Some("skinned shadow bind group"),
                        layout: &self.skinned_bind_group_layout,
                        entries: &shaders::bind_group_entries(&GBUFFER_SKINNED_RESOURCES, |r| {
                            match r.name {
                                "camera" => Some(vp_buffer.as_entire_binding()),
                                "per_objects" => Some(per_object.as_entire_binding()),
                                "materials" => Some(material.as_entire_binding()),
                                "palette" => {
                                    Some(wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                                        buffer: &palette,
                                        offset: handle.byte_offset(),
                                        size: std::num::NonZeroU64::new(PALETTE_BYTE_SIZE as u64),
                                    }))
                                }
                                "previous_palette" => {
                                    Some(wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                                        buffer: &previous_palette,
                                        offset: handle.byte_offset(),
                                        size: std::num::NonZeroU64::new(PALETTE_BYTE_SIZE as u64),
                                    }))
                                }
                                _ => None,
                            }
                        })
                        .unwrap_or_default(),
                    });
                    pass.set_pipeline(skinned_pipeline);
                    pass.set_bind_group(0, &skinned_bind_group, &[]);
                    pass.set_vertex_buffer(0, custom.mesh.vertex_buffer.slice(..));
                    pass.set_index_buffer(
                        custom.mesh.index_buffer.slice(..),
                        wgpu::IndexFormat::Uint32,
                    );
                    let level = custom.shadow_level(lod);
                    pass.draw_indexed(
                        level.indices(),
                        level.base_vertex,
                        custom.instance_slot..custom.instance_slot + 1,
                    );
                    pass.set_pipeline(classic_pipeline);
                    pass.set_bind_group(0, &bind_group, &[]);
                }
            }
        }
    }

    /// Vertices of the two triangles that cover a tile's viewport.
    const ATLAS_CLEAR_VERTICES: u32 = 6;
    /// No color target: the atlas passes write depth only.
    const NO_COLOR: &'static [Option<wgpu::RenderPassColorAttachment<'static>>] = &[];

    /// Far-depth reset of one atlas rect.
    ///
    /// A render-pass clear covers the whole attachment, so a tile that has
    /// to be redrawn is painted back to depth 1 with this triangle. The
    /// coordinates are only −1 and 1: the quad fills clip space.
    const ATLAS_TILE_CLEAR_WGSL: &str = r#"
@vertex
fn vs_clear(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    let x = select(-1.0, 1.0, index == 1u || index == 3u || index == 4u);
    let y = select(-1.0, 1.0, index == 2u || index >= 4u);
    return vec4<f32>(x, y, 1.0, 1.0);
}
"#;

    /// Depth-only pipeline that writes the clear value into a viewport.
    pub(super) fn create_atlas_clear_pipeline(device: &wgpu::Device) -> wgpu::RenderPipeline {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("shadow atlas tile reset"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(Self::ATLAS_TILE_CLEAR_WGSL)),
        });
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("shadow atlas tile reset"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_clear"),
                buffers: &[],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: None,
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Always),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        })
    }

    /// Draw every atlas tile into its rect.
    ///
    /// The first frame clears the attachment, because it has never been
    /// stored. Later frames leave cached tiles alone and reset only the
    /// rects whose stamp changed: a pass clear would wipe those too, and
    /// `Depth32Float` rejects a partial copy. Each tile is its own pass
    /// with load and store of the whole 4096² image, up to
    /// [`shadow_atlas::MAX_ATLAS_DRAWS`] passes. That cost on a tile-based
    /// GPU is #162; the atlas stays off unless the caller opts in.
    fn render_atlas_draws(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        draw: &ShadowDraw<'_>,
    ) {
        self.commit_atlas_plan();
        let draws = read_lock(&self.atlas_draws);
        if draws.is_empty() {
            return;
        }
        let first = !self
            .atlas_initialized
            .swap(true, std::sync::atomic::Ordering::Relaxed);
        let render_view = self.ensure_atlas_images(device).render_view.clone();
        if first {
            self.clear_atlas_attachment(encoder, &render_view);
        }
        for (index, tile) in draws.iter().enumerate() {
            if index >= self.atlas_vp_buffers.len() {
                break;
            }
            if !first && !tile.redraw {
                continue;
            }
            let viewport = TileViewport {
                x: tile.rect.x as f32,
                y: tile.rect.y as f32,
                width: tile.rect.size as f32,
                height: tile.rect.size as f32,
                clear: false,
                reset: !first,
            };
            self.render_shadow_view_batch(
                device,
                encoder,
                draw,
                ShadowView::Atlas(index, tile.mirrored),
                &self.atlas_vp_buffers[index],
                &render_view,
                Some(viewport),
            );
        }
    }

    /// Clear the whole atlas. Used once, before any tile has been stored.
    fn clear_atlas_attachment(&self, encoder: &mut wgpu::CommandEncoder, view: &wgpu::TextureView) {
        let pass = self.atlas_depth_pass("shadow atlas clear", true, view);
        let _clear = encoder.begin_render_pass(&pass);
        drop(_clear);
    }

    fn atlas_depth_pass<'a>(
        &'a self,
        label: &'static str,
        clear: bool,
        view: &'a wgpu::TextureView,
    ) -> wgpu::RenderPassDescriptor<'a> {
        wgpu::RenderPassDescriptor {
            label: Some(label),
            color_attachments: Self::NO_COLOR,
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view,
                depth_ops: Some(wgpu::Operations {
                    load: if clear {
                        wgpu::LoadOp::Clear(1.0)
                    } else {
                        wgpu::LoadOp::Load
                    },
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        }
    }

    /// Allocate the atlas on the first enable, and rebuild the forward
    /// shadow binding only when that flag changes.
    /// Store the plan from the latest `set_lights` now that a pass is running.
    fn commit_atlas_plan(&self) {
        let planned = write_lock(&self.atlas_pending).take();
        if let Some(plan) = planned {
            *write_lock(&self.atlas_memory) = plan;
        }
    }

    fn sync_shadow_sample(&self, device: &wgpu::Device) {
        let atlas = self
            .atlas_latched
            .load(std::sync::atomic::Ordering::Relaxed);
        if atlas {
            self.ensure_atlas_images(device);
        }
        if self.atlas_bound.load(std::sync::atomic::Ordering::Relaxed) != atlas {
            self.rebind_shadow_view(device);
            self.atlas_bound
                .store(atlas, std::sync::atomic::Ordering::Relaxed);
        }
    }

    fn ensure_atlas_images(&self, device: &wgpu::Device) -> &AtlasImages {
        self.atlas_images
            .get_or_init(|| create_atlas_images(device, self.atlas_side))
    }

    /// The depth array the lighting pass samples: the legacy layers, or the
    /// single-layer atlas when that path is on and its image exists.
    fn rebind_shadow_view(&self, device: &wgpu::Device) {
        let per_object = read_lock(&self.per_object_buffer);
        let material = read_lock(&self.material_buffer);
        let view = self.shadow_sample_view();
        *write_lock(&self.forward_pass.bind_group) =
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("forward bind group (atlas)"),
                layout: &self.forward_pass.bind_group_layout,
                entries: &super::forward::forward_ibl_entries(
                    &self.camera_buffer,
                    &per_object,
                    &material,
                    &self.lighting_buffer,
                    view,
                    &self.shadow_sampler,
                    &self.shadow_cube_array_view,
                    &self.csm_array_view,
                    &self.ibl,
                    &self.clusters,
                ),
            });
    }

    pub(super) fn shadow_sample_view(&self) -> &wgpu::TextureView {
        if self
            .atlas_latched
            .load(std::sync::atomic::Ordering::Relaxed)
            && let Some(images) = self.atlas_images.get()
        {
            &images.view
        } else {
            &self.shadow_array_view
        }
    }

    /// Upload the camera uniform: view-projection, its inverse (computed here)
    /// and eye position. Call once per frame before rendering.
    /// Test-only readback of one 2D shadow layer as row-major depths
    /// (row 0 first): regression pin for the raster↔sampler V convention.
    #[cfg(test)]
    pub(crate) fn read_shadow_layer_for_tests(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layer: u32,
    ) -> Vec<f32> {
        read_depth_layer(device, queue, &self.shadow_maps, layer)
    }

    /// Centre depth of every atlas draw, in draw order.
    ///
    /// One full-image copy serves every centre. `Depth32Float` rejects a
    /// partial copy, and a copy per tile is a 64 MiB staging buffer each.
    #[cfg(test)]
    pub(crate) fn atlas_center_depths_for_tests(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> Vec<f32> {
        let centers: Vec<(u32, u32)> = read_lock(&self.atlas_draws)
            .iter()
            .map(|draw| {
                (
                    draw.rect.x + draw.rect.size / 2,
                    draw.rect.y + draw.rect.size / 2,
                )
            })
            .collect();
        let Some(images) = self.atlas_images.get() else {
            return vec![1.0; centers.len()];
        };
        sample_depth_points(device, queue, &images.maps, self.atlas_side, &centers)
    }

    /// Depth at the centre of atlas draw `index` after the pre-pass.
    ///
    /// `1` is the clear value (nothing rasterized into that tile).
    #[cfg(test)]
    pub(crate) fn atlas_tile_depth_for_tests(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        index: usize,
    ) -> f32 {
        let draws = read_lock(&self.atlas_draws);
        let Some(draw) = draws.get(index) else {
            return 1.0;
        };
        let x = draw.rect.x + draw.rect.size / 2;
        let y = draw.rect.y + draw.rect.size / 2;
        self.read_atlas_rect_for_tests(
            device,
            queue,
            AtlasRectRead {
                x,
                y,
                width: 1,
                height: 1,
            },
        )
        .first()
        .copied()
        .unwrap_or(1.0)
    }

    /// Depths of atlas draw `index`, row-major, or empty when it is missing.
    ///
    /// The GPU copy is the whole layer (`Depth32Float` rejects a partial
    /// one); only this tile is kept.
    #[cfg(test)]
    pub(crate) fn read_atlas_tile_for_tests(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        index: usize,
    ) -> Vec<f32> {
        let Some(draw) = read_lock(&self.atlas_draws).get(index).copied() else {
            return Vec::new();
        };
        self.read_atlas_rect_for_tests(
            device,
            queue,
            AtlasRectRead {
                x: draw.rect.x,
                y: draw.rect.y,
                width: draw.rect.size,
                height: draw.rect.size,
            },
        )
    }

    /// Row-major depths of one rectangle inside the atlas.
    #[cfg(test)]
    fn read_atlas_rect_for_tests(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        rect: AtlasRectRead,
    ) -> Vec<f32> {
        let Some(images) = self.atlas_images.get() else {
            return Vec::new();
        };
        read_depth_rect(device, queue, &images.maps, self.atlas_side, rect)
    }

    /// Test-only readback of one CSM cascade layer as row-major depths.
    #[cfg(test)]
    pub(crate) fn read_csm_layer_for_tests(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layer: u32,
    ) -> Vec<f32> {
        read_depth_layer(device, queue, &self.csm_maps, layer)
    }

    /// Test-only: replace one cascade layer with a constant depth.
    ///
    /// `0` compares as shadowed and `1` as lit for a receiver whose
    /// light-space depth sits inside the map, so a probe can mark which
    /// layer the shader sampled.
    #[cfg(test)]
    pub(crate) fn clear_csm_layer_for_tests(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        layer: u32,
        depth: f32,
    ) {
        let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("csm cascade marker"),
            color_attachments: &[],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &self.csm_views[layer as usize],
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(depth),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
    }

    /// Fit the directional shadow frustum to a scene AABB (`min`/`max`
    /// corners over instance translations and custom-geometry points).
    /// The ortho half-extent grows from the ±[`SHADOW_ORTHO_HALF`]
    /// default to cover the box (see [`shadow_fit_for_bounds`]); pass the
    /// scene bounds once per scene, not per frame.
    pub fn set_shadow_bounds(&self, min: [f32; 3], max: [f32; 3]) {
        *write_lock(&self.shadow_fit) = Some(shadow_fit_for_bounds(min, max));
    }

    /// Drop the scene fit and return to the legacy ±[`SHADOW_ORTHO_HALF`]
    /// box around the origin.
    pub fn clear_shadow_bounds(&self) {
        *write_lock(&self.shadow_fit) = None;
    }

    /// Current directional-shadow ortho half-extent: the fitted value
    /// after [`set_shadow_bounds`](Self::set_shadow_bounds), else the
    /// ±[`SHADOW_ORTHO_HALF`] default.
    pub fn shadow_half_extent(&self) -> f32 {
        read_lock(&self.shadow_fit).map_or(SHADOW_ORTHO_HALF, |(_, half)| half)
    }
}

/// One slot range per textured caster. `None` is an overflow of the `u32`
/// range arithmetic; the other casters are still drawn.
fn textured_shadow_ranges(
    ranges: &[(u32, u32)],
) -> (
    Vec<Option<std::ops::Range<u32>>>,
    Option<crate::frame_exec::TexturedFrameError>,
) {
    let mut out = Vec::with_capacity(ranges.len());
    let mut error = None;
    for &(offset, count) in ranges {
        match offset.checked_add(count) {
            Some(end) => out.push(Some(offset..end)),
            None => {
                error.get_or_insert(crate::frame_exec::TexturedFrameError::InstanceRange);
                out.push(None);
            }
        }
    }
    (out, error)
}

#[cfg(test)]
mod textured_shadow_range_tests {
    use super::textured_shadow_ranges;
    use crate::frame_exec::TexturedFrameError;

    #[test]
    fn one_overflowing_range_keeps_the_other_casters() {
        let (ranges, error) = textured_shadow_ranges(&[(u32::MAX, 1), (1, 2)]);
        assert_eq!(error, Some(TexturedFrameError::InstanceRange));
        assert!(ranges[0].is_none());
        assert_eq!(ranges[1].clone().unwrap().collect::<Vec<_>>(), vec![1, 2]);
    }
}

/// Rectangle to lift out of a square depth image.
#[cfg(test)]
struct AtlasRectRead {
    x: u32,
    y: u32,
    width: u32,
    height: u32,
}

/// Depths of one rectangle, row-major.
///
/// The GPU copy is the whole image: `Depth32Float` rejects a partial
/// rectangle. Only the rectangle is kept. Empty when the map fails.
#[cfg(test)]
fn read_depth_rect(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
    side: u32,
    rect: AtlasRectRead,
) -> Vec<f32> {
    const DEPTH_TEXEL_BYTES: usize = 4;
    let side = side as usize;
    let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT as usize;
    let row_bytes = (side * DEPTH_TEXEL_BYTES).div_ceil(align) * align;
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("atlas layer readback"),
        size: (row_bytes * side) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("atlas layer readback"),
    });
    enc.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::DepthOnly,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buf,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row_bytes as u32),
                rows_per_image: Some(side as u32),
            },
        },
        wgpu::Extent3d {
            width: side as u32,
            height: side as u32,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(std::iter::once(enc.finish()));
    let slice = buf.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = tx.send(result);
    });
    if device.poll(wgpu::PollType::wait_indefinitely()).is_err() {
        return Vec::new();
    }
    if rx.recv().ok().and_then(Result::ok).is_none() {
        return Vec::new();
    }
    let Ok(data) = slice.get_mapped_range() else {
        return Vec::new();
    };
    let mut out = Vec::with_capacity(rect.width as usize * rect.height as usize);
    let mut complete = true;
    'rows: for row in 0..rect.height as usize {
        let start = (rect.y as usize + row) * row_bytes + rect.x as usize * DEPTH_TEXEL_BYTES;
        for texel in 0..rect.width as usize {
            let offset = start + texel * DEPTH_TEXEL_BYTES;
            let Some(bytes) = data.get(offset..offset + DEPTH_TEXEL_BYTES) else {
                complete = false;
                break 'rows;
            };
            let mut packed = [0u8; DEPTH_TEXEL_BYTES];
            packed.copy_from_slice(bytes);
            out.push(f32::from_ne_bytes(packed));
        }
    }
    drop(data);
    buf.unmap();
    if complete { out } else { Vec::new() }
}

/// One depth per point, from a single full-image copy.
///
/// Missing or out-of-range points come back as the clear value `1`.
#[cfg(test)]
fn sample_depth_points(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
    side: u32,
    points: &[(u32, u32)],
) -> Vec<f32> {
    const DEPTH_TEXEL_BYTES: usize = 4;
    let side_px = side as usize;
    let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT as usize;
    let row_bytes = (side_px * DEPTH_TEXEL_BYTES).div_ceil(align) * align;
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("atlas point readback"),
        size: (row_bytes * side_px) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("atlas point readback"),
    });
    enc.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::DepthOnly,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buf,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row_bytes as u32),
                rows_per_image: Some(side),
            },
        },
        wgpu::Extent3d {
            width: side,
            height: side,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(std::iter::once(enc.finish()));
    let slice = buf.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = tx.send(result);
    });
    if device.poll(wgpu::PollType::wait_indefinitely()).is_err()
        || rx.recv().ok().and_then(Result::ok).is_none()
    {
        return vec![1.0; points.len()];
    }
    let Ok(data) = slice.get_mapped_range() else {
        return vec![1.0; points.len()];
    };
    let depths = points
        .iter()
        .map(|(x, y)| {
            let offset = *y as usize * row_bytes + *x as usize * DEPTH_TEXEL_BYTES;
            let Some(bytes) = data.get(offset..offset + DEPTH_TEXEL_BYTES) else {
                return 1.0;
            };
            let mut packed = [0u8; DEPTH_TEXEL_BYTES];
            packed.copy_from_slice(bytes);
            f32::from_ne_bytes(packed)
        })
        .collect();
    drop(data);
    buf.unmap();
    depths
}

/// Row-major Depth32Float readback of one array layer. Empty when the map fails.
#[cfg(test)]
fn read_depth_layer(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
    layer: u32,
) -> Vec<f32> {
    /// Bytes per Depth32Float texel.
    const DEPTH32_BYTES: u32 = 4;
    let size = SHADOW_SIZE;
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("test depth layer readback"),
        size: (size * size * DEPTH32_BYTES) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("test depth layer readback"),
    });
    enc.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d {
                x: 0,
                y: 0,
                z: layer,
            },
            aspect: wgpu::TextureAspect::DepthOnly,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buf,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(size * DEPTH32_BYTES),
                rows_per_image: Some(size),
            },
        },
        wgpu::Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(std::iter::once(enc.finish()));
    let slice = buf.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |r| {
        let _ = tx.send(r);
    });
    if device.poll(wgpu::PollType::wait_indefinitely()).is_err() {
        return Vec::new();
    }
    let Ok(Ok(())) = rx.recv() else {
        return Vec::new();
    };
    let Ok(data) = slice.get_mapped_range() else {
        return Vec::new();
    };
    let out: Vec<f32> = bytemuck::cast_slice(&data).to_vec();
    drop(data);
    buf.unmap();
    out
}

#[cfg(test)]
mod tests {
    use super::super::lights::build_lighting_uniform;
    use super::super::test_util::*;
    use super::super::*;
    use super::*;
    use crate::render_backend::tests::yawed_eye;
    use ornis_assets::scene::ShadowCast;

    #[test]
    // qual:allow(complexity, max_function_lines=243) reason: "one mixed frame checks atlas and cube shadows for the textured caster"
    fn textured_static_caster_shadows_mixed_frame() {
        let Some((device, queue)) = try_device() else {
            return;
        };
        const W: u32 = 160;
        const H: u32 = 90;
        let format = wgpu::TextureFormat::Rgba8UnormSrgb;
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: W,
            height: H,
            present_mode: wgpu::PresentMode::AutoNoVsync,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            color_space: wgpu::SurfaceColorSpace::Auto,
        };
        let mut renderer = Renderer3D::new(&device, &config, 1);
        renderer.ensure_textured_gbuffer(&device, &queue);
        let mesh = crate::mesh::create_sphere(&device, 1.0, 24, 16);
        let mut material = ornis_core::material::OpenPBRMaterial::dielectric();
        material.base.color_rgb([0.8; 3]);
        material.specular.roughness(0.5);
        renderer.upload_materials(&device, &queue, &[material]);
        let place = |translation: [f32; 3], scale: f32| {
            let model = glam::Mat4::from_scale_rotation_translation(
                glam::Vec3::splat(scale),
                glam::Quat::IDENTITY,
                glam::Vec3::from_array(translation),
            );
            InstanceData {
                model_matrix: model,
                normal_matrix: model.inverse().transpose(),
                material_index: MaterialIdx::from_raw(0),
            }
        };
        renderer.upload_instances(
            &device,
            &queue,
            &[
                place([0.0, 0.0, 0.0], 2.0),
                place([-5.0, 0.0, 0.0], 0.8),
                place([1.5, 2.9, 1.05], 0.9),
            ],
        );
        let eye = glam::Vec3::new(0.0, 3.0, 10.0);
        let view = glam::camera::rh::view::look_at_mat4(eye, glam::Vec3::Y, glam::Vec3::Y);
        let proj = glam::camera::rh::proj::directx::perspective(
            55.0f32.to_radians(),
            W as f32 / H as f32,
            0.1,
            100.0,
        );
        renderer.set_camera(&queue, &(proj * view).to_cols_array_2d(), eye.to_array());
        let textures = crate::textures::MaterialTextureSet::default();
        let cache = crate::textures::TextureCache::new();
        let textured = [TexturedGbufferDraw {
            mesh: &mesh,
            instance_offset: 2,
            instance_count: 1,
            textures: &textures,
            cache: &cache,
        }];
        let customs = [CustomGbufferDraw {
            mesh: &mesh,
            instance_slot: 1,
            draw: SkinnedDraw::Cpu,
            shadow: SkinnedDraw::Cpu,
            morph: None,
            ik: None,
            lod: 0,
        }];
        let (target, target_view) = offscreen_target(&device, W, H);
        let mut plan = crate::frame_exec::RenderFrame3D::new_textured(
            format,
            (W, H),
            crate::flags::Bloom::Off,
        );
        let render = |plan: &mut crate::frame_exec::RenderFrame3D, shadow| {
            renderer.set_lights(
                &queue,
                [0.05, 0.05, 0.08],
                &[dir_probe([0.42, 0.84, 0.3], shadow)],
            );
            let mut encoder = device.create_command_encoder(&Default::default());
            plan.render_textured(
                crate::render_backend::RenderContext {
                    device: &device,
                    queue: &queue,
                    encoder: &mut encoder,
                    target: &target_view,
                },
                &renderer,
                &mesh,
                1,
                &customs,
                &textured,
            )
            .expect("textured frame");
            queue.submit([encoder.finish()]);
            readback_rgba8(&device, &queue, &target, W, H)
        };
        let on = render(&mut plan, ShadowCast::Enabled);
        // The separate legacy custom caster survives the textured draw in
        // the same depth map.
        let depths = renderer.read_shadow_layer_for_tests(&device, &queue, 0);
        let vp = dir_shadow_vp(glam::Vec3::new(0.42, 0.84, 0.3).normalize());
        let texel = shadow_texel(vp, [-5.0, 0.0, 0.0]);
        let index = texel[1] as usize * SHADOW_SIZE as usize + texel[0] as usize;
        assert!(depths[index] < 1.0, "legacy custom caster disappeared");
        let mut encoder = device.create_command_encoder(&Default::default());
        renderer.render_shadows_with_custom(&device, &mut encoder, &mesh, 1, &customs);
        queue.submit([encoder.finish()]);
        let legacy_depths = renderer.read_shadow_layer_for_tests(&device, &queue, 0);
        let added = depths
            .iter()
            .zip(&legacy_depths)
            .filter(|(mixed, legacy)| **mixed + 0.0001 < **legacy)
            .count();
        assert!(
            added > 100,
            "textured caster wrote no extra shadow depth: {added}"
        );
        assert!(
            (depths[index] - legacy_depths[index]).abs() < 1e-6,
            "textured draw erased legacy custom depth"
        );
        let ao = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("shadow test material AO"),
            size: wgpu::Extent3d {
                width: W,
                height: H,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rg8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let ao_view = ao.create_view(&Default::default());
        let g = GbufferTargets {
            albedo: &renderer.gbuffer.albedo_view,
            normal: &renderer.gbuffer.normal_view,
            material_id: &renderer.gbuffer.material_id_view,
            world_position: &renderer.gbuffer.world_position_view,
            material_params: &renderer.gbuffer.material_params_view,
            depth: &renderer.gbuffer.depth_view,
            motion: None,
            previous_depth: None,
        };
        // Keep geometry and light identical while switching only the textured
        // caster in the shadow pass, so receiver darkening cannot be confused
        // with receiver self-shadowing.
        let shade = |include_textured: bool| {
            let mut encoder = device.create_command_encoder(&Default::default());
            renderer
                .render_gbuffer_mixed(
                    &device,
                    &mut encoder,
                    &g,
                    &ao_view,
                    &mesh,
                    1,
                    &customs,
                    &textured,
                )
                .unwrap();
            renderer
                .render_shadows_with_textured(
                    &device,
                    &mut encoder,
                    &mesh,
                    1,
                    &customs,
                    if include_textured { &textured } else { &[] },
                )
                .unwrap();
            renderer
                .render_lighting_textured(
                    &device,
                    &mut encoder,
                    &g,
                    &renderer.pbr_texture_view,
                    Some(&ao_view),
                )
                .unwrap();
            renderer.render_composite(
                &device,
                &queue,
                &mut encoder,
                CompositeInputs {
                    target: &target_view,
                    hdr: &renderer.pbr_texture_view,
                    hdr_fwd: &renderer.pbr_texture_view,
                    bloom: &renderer.pbr_texture_view,
                    bloom_intensity: 0.0,
                    mode: 0,
                    depth: Some(g.depth),
                },
                0.0,
            );
            queue.submit([encoder.finish()]);
            readback_rgba8(&device, &queue, &target, W, H)
        };
        let with_caster = shade(true);
        let without_caster = shade(false);
        let caused_by_textured = with_caster
            .chunks_exact(4)
            .zip(without_caster.chunks_exact(4))
            .filter(|(a, b)| (0..3).map(|i| b[i] as i32 - a[i] as i32).sum::<i32>() > 9)
            .count();
        assert!(
            caused_by_textured > 20,
            "textured caster did not darken receiver: {caused_by_textured}"
        );
        let off = render(&mut plan, ShadowCast::Disabled);
        let darker = on
            .chunks_exact(4)
            .zip(off.chunks_exact(4))
            .filter(|(a, b)| (0..3).map(|i| b[i] as i32 - a[i] as i32).sum::<i32>() > 9)
            .count();
        assert!(
            darker > 20,
            "textured caster should visibly shadow receiver: {darker} pixels"
        );
    }

    #[test]
    fn dir_shadow_vp_centers_origin_with_light_depth_order() {
        // Light above: to-light = +Y, eye at +Y·30 looking at origin.
        let vp = dir_shadow_vp(glam::Vec3::Y);
        let center = ndc_of(vp, [0.0, 0.0, 0.0]);
        assert!(center[0].abs() < 1e-5 && center[1].abs() < 1e-5);
        assert!((0.0..=1.0).contains(&center[2]));
        // Nearer the light (higher Y) = smaller depth.
        let hi = ndc_of(vp, [0.0, 5.0, 0.0])[2];
        let lo = ndc_of(vp, [0.0, -5.0, 0.0])[2];
        assert!(hi < center[2] && center[2] < lo, "{hi} {center:?} {lo}");
        // Box rim stays inside the frustum.
        for p in [
            [12.0, 0.0, 0.0],
            [-12.0, 0.0, 0.0],
            [0.0, 0.0, 12.0],
            [0.0, 0.0, -12.0],
        ] {
            let n = ndc_of(vp, p);
            assert!(
                n[0].abs() <= 1.0 + 1e-4 && n[1].abs() <= 1.0 + 1e-4,
                "{p:?} -> {n:?}"
            );
        }
    }

    #[test]
    fn spot_shadow_vp_points_down_its_axis() {
        let vp = spot_shadow_vp([0.0, 6.0, 0.0], glam::Vec3::NEG_Y, 35.0, 40.0);
        let hit = ndc_of(vp, [0.0, 0.0, 0.0]);
        assert!(hit[0].abs() < 1e-4 && hit[1].abs() < 1e-4);
        assert!((0.0..=1.0).contains(&hit[2]));
        // Behind the light has negative clip w (mirrored projection).
        assert!(clip_of(vp, [0.0, 8.0, 0.0]).w < 0.0);
        // Off-axis outside the 35° cone (half-width ≈ 4.2 at depth 6;
        // the shadow frame maps world X onto NDC Y here).
        let side = ndc_of(vp, [5.0, 0.0, 0.0]);
        assert!(side[0].abs().max(side[1].abs()) > 1.0, "{side:?}");
    }

    #[test]
    fn point_cube_face_vp_centers_its_axis() {
        // Light at origin-ish, range 20: each face centers its axis
        // with directx depth order (nearer = smaller).
        let pos = [2.0, 3.0, 4.0];
        let axes = [
            [1.0, 0.0, 0.0],
            [-1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, -1.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.0, 0.0, -1.0],
        ];
        for (face, axis) in axes.iter().enumerate() {
            let vp = point_cube_face_vp(pos, 20.0, face);
            let target = [
                pos[0] + axis[0] * 5.0,
                pos[1] + axis[1] * 5.0,
                pos[2] + axis[2] * 5.0,
            ];
            let hit = ndc_of(vp, target);
            assert!(
                hit[0].abs() < 1e-4 && hit[1].abs() < 1e-4,
                "face {face}: {hit:?}"
            );
            assert!((0.0..=1.0).contains(&hit[2]), "face {face}: {hit:?}");
            // Nearer along the axis = smaller depth (matches the
            // analytic sampling formula's monotonicity).
            let near = ndc_of(
                vp,
                [
                    pos[0] + axis[0] * 2.0,
                    pos[1] + axis[1] * 2.0,
                    pos[2] + axis[2] * 2.0,
                ],
            )[2];
            let far = ndc_of(
                vp,
                [
                    pos[0] + axis[0] * 10.0,
                    pos[1] + axis[1] * 10.0,
                    pos[2] + axis[2] * 10.0,
                ],
            )[2];
            assert!(
                near < hit[2] && hit[2] < far,
                "face {face}: {near} {hit:?} {far}"
            );
        }
    }

    #[test]
    fn point_cube_face_vp_matches_sampler_frame() {
        // Texel placement must match the hardware cube-sampling frame
        // (GL convention: +X: (−z,−y), −X: (+z,−y), +Y: (+x,+z),
        // −Y: (+x,−z), +Z: (+x,−y), −Z: (−x,−y)). Rasterization maps
        // NDC y+1 onto texture row 0 while the sampler reads v=0 from
        // the top, so a +u-source offset lands at positive NDC x and a
        // +v-source offset at NEGATIVE NDC y (the V-mirror in
        // `point_cube_face_vp`). Regression pin: without the mirror
        // the sampler reads mirrored texels (all-lit point shadows).
        let pos = [2.0, 3.0, 4.0];
        let axes: [[[f32; 3]; 2]; 6] = [
            [[0.0, 0.0, -1.0], [0.0, -1.0, 0.0]],
            [[0.0, 0.0, 1.0], [0.0, -1.0, 0.0]],
            [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
            [[1.0, 0.0, 0.0], [0.0, 0.0, -1.0]],
            [[1.0, 0.0, 0.0], [0.0, -1.0, 0.0]],
            [[-1.0, 0.0, 0.0], [0.0, -1.0, 0.0]],
        ];
        let face_axis = [
            [1.0, 0.0, 0.0],
            [-1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, -1.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.0, 0.0, -1.0],
        ];
        for (face, ([u, v], axis)) in axes.iter().zip(face_axis.iter()).enumerate() {
            let vp = point_cube_face_vp(pos, 20.0, face);
            let base = [
                pos[0] + axis[0] * 5.0,
                pos[1] + axis[1] * 5.0,
                pos[2] + axis[2] * 5.0,
            ];
            let pu = [base[0] + u[0], base[1] + u[1], base[2] + u[2]];
            let pv = [base[0] + v[0], base[1] + v[1], base[2] + v[2]];
            let nu = ndc_of(vp, pu);
            let nv = ndc_of(vp, pv);
            assert!(nu[0] > 0.05, "face {face}: +u offset -> {nu:?}");
            assert!(nv[1] < -0.05, "face {face}: +v offset -> {nv:?}");
        }
    }

    #[test]
    fn shadow_overflow_counts_dropped_shadows() {
        // Five shadowed directionals over four 2D layers.
        let dirs: Vec<LightDesc> = (0..5)
            .map(|_| dir_probe([0.0, 1.0, 0.0], ornis_assets::scene::ShadowCast::Enabled))
            .collect();
        let stats = count_light_drops(&dirs);
        assert_eq!(stats.uploaded, 5);
        assert_eq!(stats.dropped_lights, 0);
        assert_eq!(stats.dropped_shadows, 1, "{stats:?}");
        // Three shadowed points over two cubes.
        let points: Vec<LightDesc> = (0..3)
            .map(|i| LightDesc::Point {
                position: glam::Vec3::new(i as f32, 4.0, 6.0),
                intensity: 100.0,
                color: [1.0, 1.0, 1.0],
                range: ornis_core::units::Meters::new(30.0),
                shadow: ShadowCast::Enabled,
            })
            .collect();
        let stats = count_light_drops(&points);
        assert_eq!(stats.dropped_shadows, 1, "{stats:?}");
        // A shadow request on a dropped excess light counts too.
        let mut lights: Vec<LightDesc> = (0..8)
            .map(|_| dir_probe([1.0, 1.0, 1.0], ornis_assets::scene::ShadowCast::Disabled))
            .collect();
        lights.push(dir_probe(
            [0.0, 1.0, 0.0],
            ornis_assets::scene::ShadowCast::Enabled,
        ));
        lights.push(dir_probe(
            [0.0, 1.0, 0.0],
            ornis_assets::scene::ShadowCast::Enabled,
        ));
        let stats = count_light_drops(&lights);
        assert_eq!(stats.dropped_lights, 2, "{stats:?}");
        assert_eq!(stats.dropped_shadows, 2, "{stats:?}");
    }

    #[test]
    fn legacy_shadow_path_matches_dir_shadow_vp() {
        // `fit: None` must reproduce the legacy matrix bit-for-bit:

        // directional-only scenes stay pixel-identical.
        let light = dir_probe([1.0, 1.0, 1.0], ornis_assets::scene::ShadowCast::Enabled);
        let built = build_lighting_uniform(
            [0.1, 0.1, 0.15],
            1.0,
            1.0,
            &[light],
            None,
            None,
            0.0,
            0.0,
            0,
            &[],
        );
        let v = glam::Vec3::new(1.0, 1.0, 1.0).normalize();
        assert_eq!(built.uniform.lights[0].shadow_vp, dir_shadow_vp(v));
        assert_eq!(built.uniform.lights[0].params[3], 0.0);
    }

    #[test]
    fn fitted_shadow_covers_radius_50_scene() {
        let (center, half) = shadow_fit_for_bounds([-50.0; 3], [50.0; 3]);
        assert_eq!(center, [0.0, 0.0, 0.0]);
        assert!((half - 50.0).abs() < 1e-6, "{half}");
        let vp = dir_shadow_vp_fitted(glam::Vec3::Y, center, half);
        for x in [-50.0, 50.0] {
            for y in [-50.0, 50.0] {
                for z in [-50.0, 50.0] {
                    let n = ndc_of(vp, [x, y, z]);
                    assert!(
                        n[0].abs() <= 1.0 + 1e-3 && n[1].abs() <= 1.0 + 1e-3,
                        "{x},{y},{z} -> {n:?}"
                    );
                    assert!((0.0..=1.0).contains(&n[2]), "{x},{y},{z} -> {n:?}");
                }
            }
        }
    }

    #[test]
    fn default_fit_keeps_legacy_box() {
        assert_eq!(
            shadow_fit_for_bounds([-1.0; 3], [1.0; 3]),
            ([0.0; 3], SHADOW_ORTHO_HALF)
        );
        assert_eq!(SHADOW_ORTHO_HALF, 12.0);
        assert_eq!(
            shadow_fit_for_bounds([f32::NAN; 3], [0.0; 3]),
            ([0.0; 3], SHADOW_ORTHO_HALF)
        );
    }

    #[test]
    fn cascade_splits_span_near_to_far_monotonic() {
        let splits = cascade_splits(1.0, 101.0, CSM_CASCADES, CSM_SPLIT_LAMBDA);
        assert!((splits[0] - 1.0).abs() < 1e-6, "{splits:?}");
        assert!((splits[CSM_CASCADES] - 101.0).abs() < 1e-6, "{splits:?}");
        for pair in splits.windows(2) {
            assert!(pair[0] < pair[1], "{splits:?}");
        }
    }

    #[test]
    fn cascade_splits_lambda_extremes_match_uniform_and_log() {
        let uniform = cascade_splits(1.0, 101.0, CSM_CASCADES, 0.0);
        assert!((uniform[2] - 51.0).abs() < 1e-4, "{uniform:?}");
        let log = cascade_splits(1.0, 101.0, CSM_CASCADES, 1.0);
        let expected = 101.0f32.powf(0.5);
        assert!((log[2] - expected).abs() < 1e-3, "{log:?}");
    }

    #[test]
    fn cascade_splits_unused_tail_repeats_far() {
        let splits = cascade_splits(0.5, 60.0, 2, CSM_SPLIT_LAMBDA);
        assert!((splits[0] - 0.5).abs() < 1e-6, "{splits:?}");
        assert!(splits[1] > splits[0] && splits[1] < 60.0, "{splits:?}");
        for tail in splits.iter().skip(2) {
            assert!((*tail - 60.0).abs() < 1e-6, "{splits:?}");
        }
    }

    #[test]
    fn cascade_splits_degenerate_range_falls_back() {
        let splits = cascade_splits(10.0, 5.0, CSM_CASCADES, CSM_SPLIT_LAMBDA);
        assert!((splits[0] - 10.0).abs() < 1e-6, "{splits:?}");
        for tail in splits.iter().skip(1) {
            assert!((*tail - 5.0).abs() < 1e-6, "{splits:?}");
        }
    }

    fn box_corners(center: [f32; 3], half: f32) -> [[f32; 3]; 8] {
        let mut corners = [[0.0; 3]; 8];
        for (i, corner) in corners.iter_mut().enumerate() {
            corner[0] = center[0] + if i & 1 == 0 { -half } else { half };
            corner[1] = center[1] + if i & 2 == 0 { -half } else { half };
            corner[2] = center[2] + if i & 4 == 0 { -half } else { half };
        }
        corners
    }

    #[test]
    fn cascade_shadow_vp_contains_its_slice() {
        let to_light = glam::Vec3::new(0.42, 0.84, 0.3).normalize();
        let corners = box_corners([0.0, 0.0, 25.0], 5.0);
        let vp = cascade_shadow_vp(to_light, corners, corners, None, SHADOW_SIZE);
        for c in corners {
            let n = ndc_of(vp, c);
            assert!(
                n[0].abs() <= 1.0 + 1e-3 && n[1].abs() <= 1.0 + 1e-3,
                "{c:?} -> {n:?}"
            );
            assert!((0.0..=1.0).contains(&n[2]), "{c:?} -> {n:?}");
        }
    }

    #[test]
    fn cascade_texel_snap_stays_on_grid_and_contains() {
        let min = glam::Vec2::new(2.5, -1.75);
        let max = glam::Vec2::new(9.5, 4.25);
        let texel = (max.x - min.x).max(max.y - min.y) / SHADOW_SIZE as f32;
        let snapped = glam::Vec2::new(
            snap_down_to_texel(min.x, texel),
            snap_down_to_texel(min.y, texel),
        );
        assert!(snapped.x <= min.x && snapped.y <= min.y);
        for v in [snapped.x / texel, snapped.y / texel] {
            assert!((v.round() - v).abs() < 1e-3, "{v}");
        }
    }

    #[test]
    fn cascade_shadow_vp_moves_with_its_slice() {
        let to_light = glam::Vec3::new(0.42, 0.84, 0.3).normalize();
        let base = box_corners([0.0, 0.0, 25.0], 5.0);
        let vp = cascade_shadow_vp(to_light, base, base, None, SHADOW_SIZE);
        assert_eq!(
            vp,
            cascade_shadow_vp(to_light, base, base, None, SHADOW_SIZE)
        );
        let shifted = box_corners([40.0, 0.0, 25.0], 5.0);
        assert_ne!(
            vp,
            cascade_shadow_vp(to_light, shifted, shifted, None, SHADOW_SIZE)
        );
    }

    #[test]
    fn cascade_shadow_vp_degenerate_falls_back_to_legacy() {
        let to_light = glam::Vec3::Y;
        assert_eq!(
            cascade_shadow_vp(
                to_light,
                [[1.0, 2.0, 3.0]; 8],
                [[1.0, 2.0, 3.0]; 8],
                None,
                SHADOW_SIZE
            ),
            dir_shadow_vp(to_light)
        );
        assert_eq!(
            cascade_shadow_vp(
                to_light,
                box_corners([0.0, 0.0, 0.0], 1.0),
                box_corners([0.0, 0.0, 0.0], 1.0),
                None,
                0
            ),
            dir_shadow_vp(to_light)
        );
    }

    fn probe_camera() -> ([[f32; 4]; 4], glam::Vec3, glam::Vec3) {
        let eye = glam::Vec3::new(0.0, 3.0, 10.0);
        let fwd = (glam::Vec3::new(0.0, 1.0, 0.0) - eye).normalize();
        let view = glam::camera::rh::view::look_at_mat4(
            eye,
            glam::Vec3::new(0.0, 1.0, 0.0),
            glam::Vec3::Y,
        );
        let proj = glam::camera::rh::proj::directx::perspective(
            55.0f32.to_radians(),
            16.0 / 9.0,
            0.1,
            100.0,
        );
        let inv = (proj * view).inverse().to_cols_array_2d();
        (inv, eye, fwd)
    }

    #[test]
    fn frustum_slice_corners_match_ndc_faces() {
        let (inv, _, _) = probe_camera();
        let full = frustum_slice_corners(inv, 0.1, 100.0, 0.1, 100.0).expect("valid range");
        let vp = glam::Mat4::from_cols_array_2d(&inv)
            .inverse()
            .to_cols_array_2d();
        for (i, c) in full.iter().enumerate() {
            let n = ndc_of(vp, *c);
            assert!(n[0].abs() > 0.99 && n[0].abs() < 1.01, "{c:?} -> {n:?}");
            assert!(n[1].abs() > 0.99 && n[1].abs() < 1.01, "{c:?} -> {n:?}");
            let face = if i < 4 { 0.0 } else { 1.0 };
            assert!((n[2] - face).abs() < 1e-3, "{c:?} -> {n:?}");
        }
    }

    #[test]
    fn frustum_slice_corners_split_stays_inside() {
        let (inv, eye, fwd) = probe_camera();
        let splits = cascade_splits(0.1, 100.0, CSM_CASCADES, CSM_SPLIT_LAMBDA);
        for pair in splits.windows(2) {
            let corners =
                frustum_slice_corners(inv, 0.1, 100.0, pair[0], pair[1]).expect("valid split");
            for c in corners {
                let p = glam::Vec3::from_array(c);
                let depth = (p - eye).dot(fwd);
                assert!(
                    depth >= pair[0] - 0.05 && depth <= pair[1] + 0.05,
                    "{c:?} depth {depth} outside {:?}",
                    pair
                );
            }
        }
    }

    #[test]
    fn frustum_slice_corners_clamps_and_rejects() {
        let (inv, _, _) = probe_camera();
        let full = frustum_slice_corners(inv, 0.1, 100.0, 0.1, 100.0).expect("valid");
        assert_eq!(
            frustum_slice_corners(inv, 0.1, 100.0, -5.0, 500.0),
            Some(full)
        );
        assert!(frustum_slice_corners(inv, 0.1, 100.0, 50.0, 50.0).is_none());
        assert!(frustum_slice_corners(inv, 100.0, 0.1, 0.1, 100.0).is_none());
        assert!(frustum_slice_corners(inv, -1.0, 100.0, 0.1, 50.0).is_none());
    }

    #[test]
    fn reverse_z_slice_corners_match_standard_world_points() {
        let eye = glam::Vec3::new(0.0, 0.0, 5.0);
        let view = glam::camera::rh::view::look_at_mat4(eye, glam::Vec3::ZERO, glam::Vec3::Y);
        let standard =
            glam::camera::rh::proj::directx::perspective(55.0f32.to_radians(), 1.0, 0.1, 100.0);
        let reverse = crate::large_world::reverse_z_projection(standard);
        let std_corners = frustum_slice_corners(
            (standard * view).inverse().to_cols_array_2d(),
            0.1,
            100.0,
            0.1,
            100.0,
        )
        .expect("standard slice");
        let rev_corners = frustum_slice_corners_ex(
            (reverse * view).inverse().to_cols_array_2d(),
            0.1,
            100.0,
            0.1,
            100.0,
            true,
            false,
        )
        .expect("reverse-Z slice");
        for (a, b) in std_corners.iter().zip(rev_corners.iter()) {
            let delta = (glam::Vec3::from_array(*a) - glam::Vec3::from_array(*b)).length();
            assert!(delta < 0.02, "{a:?} vs {b:?} delta {delta}");
        }
        let infinite =
            crate::large_world::perspective_infinite_reverse_z(55.0f32.to_radians(), 1.0, 0.1);
        let inf_corners = frustum_slice_corners_ex(
            (infinite * view).inverse().to_cols_array_2d(),
            0.1,
            100.0,
            10.0,
            20.0,
            true,
            true,
        )
        .expect("infinite reverse-Z slice");
        assert!(inf_corners.iter().all(|c| c.iter().all(|v| v.is_finite())));
    }

    #[test]
    fn build_csm_covers_golden_probe_frustum() {
        use super::super::lights::{CsmCamera, build_csm};
        // Exact replica of the golden CSM probe camera (200 m far plane).
        let eye = glam::Vec3::new(0.0, 10.0, 20.0);
        let target = glam::Vec3::new(0.0, 2.0, -60.0);
        let fwd = (target - eye).normalize();
        let view = glam::camera::rh::view::look_at_mat4(eye, target, glam::Vec3::Y);
        let proj = glam::camera::rh::proj::directx::perspective(
            55.0f32.to_radians(),
            320.0 / 180.0,
            0.1,
            200.0,
        );
        let inv = (proj * view).inverse().to_cols_array_2d();
        let to_light = glam::Vec3::new(0.42, 0.84, 0.3).normalize();
        let block = build_csm(
            inv,
            CsmCamera {
                near: 0.1,
                far: 200.0,
                forward: fwd.to_array(),
            },
            to_light,
            None,
        )
        .expect("golden probe fit must succeed");
        assert_eq!(block.cascade_count, CSM_CASCADES as u32);
        let splits = [
            block.splits_lo[0],
            block.splits_lo[1],
            block.splits_lo[2],
            block.splits_lo[3],
            block.split_far,
        ];
        assert!((splits[0] - 0.1).abs() < 1e-6, "{splits:?}");
        assert!((splits[CSM_CASCADES] - 200.0).abs() < 1e-3, "{splits:?}");
        for (i, pair) in splits.windows(2).enumerate() {
            let corners =
                frustum_slice_corners(inv, 0.1, 200.0, pair[0], pair[1]).expect("valid split");
            let vp = block.vps[i].cols;
            for c in corners {
                let n = ndc_of(vp, c);
                assert!(
                    n[0].abs() <= 1.0 + 1e-3 && n[1].abs() <= 1.0 + 1e-3,
                    "cascade {i} {c:?} -> {n:?}"
                );
                assert!((0.0..=1.0).contains(&n[2]), "cascade {i} {c:?} -> {n:?}");
            }
        }
        // The golden probe's occluder sits in front of the last slice:
        // its depth must still fall inside that cascade's range (#121).
        let receiver = glam::Vec3::new(0.0, 0.0, -70.0);
        let occluder = receiver + to_light * 10.0;
        for p in [receiver, occluder] {
            let n = ndc_of(block.vps[3].cols, p.to_array());
            assert!((0.0..=1.0).contains(&n[2]), "{p:?} -> {n:?}");
        }
    }

    /// Shadow-map texel of a world point (same UV the evaluator builds).
    fn shadow_texel(vp: [[f32; 4]; 4], world: [f32; 3]) -> [f32; 2] {
        let n = ndc_of(vp, world);
        [
            (n[0] * HALF + HALF) * SHADOW_SIZE as f32,
            (HALF - n[1] * HALF) * SHADOW_SIZE as f32,
        ]
    }

    /// Absolute distance of `b - a` from the nearest integer.
    fn fractional_shift(a: f32, b: f32) -> f32 {
        let delta = b - a;
        (delta - delta.round()).abs()
    }

    /// World size of one shadow texel, from the ortho scale of `vp`.
    fn texel_world(vp: [[f32; 4]; 4]) -> f32 {
        let row = glam::Vec3::new(vp[0][0], vp[1][0], vp[2][0]);
        (2.0 / row.length()) / SHADOW_SIZE as f32
    }

    /// A sub-texel slice translation moves a fixed world point by a whole
    /// number of texels. Dropping the snap (or anchoring the light view on
    /// the moving slice center) leaves a fractional drift.
    #[test]
    fn cascade_subtexel_shift_moves_texels_by_integers() {
        let to_light = glam::Vec3::new(0.42, 0.84, 0.3).normalize();
        let base = box_corners([0.0, 0.0, 25.0], 5.0);
        let vp = cascade_shadow_vp(to_light, base, base, None, SHADOW_SIZE);
        let probe = [1.0, 0.0, 25.0];
        let before = shadow_texel(vp, probe);
        let shift = texel_world(vp) * 0.3;
        let mut moved = base;
        for corner in &mut moved {
            corner[0] += shift;
        }
        let after = shadow_texel(
            cascade_shadow_vp(to_light, moved, moved, None, SHADOW_SIZE),
            probe,
        );
        assert!(
            fractional_shift(before[0], after[0]) < 1e-3,
            "{before:?} -> {after:?}"
        );
        assert!(
            fractional_shift(before[1], after[1]) < 1e-3,
            "{before:?} -> {after:?}"
        );
    }

    fn cascade_texel_bits(eye: glam::Vec3, target: glam::Vec3) -> [u32; CSM_CASCADES] {
        use super::super::lights::{CsmCamera, build_csm};
        let fwd = (target - eye).normalize();
        let view = glam::camera::rh::view::look_at_mat4(eye, target, glam::Vec3::Y);
        let proj = glam::camera::rh::proj::directx::perspective(
            55.0f32.to_radians(),
            320.0 / 180.0,
            0.1,
            200.0,
        );
        let block = build_csm(
            (proj * view).inverse().to_cols_array_2d(),
            CsmCamera {
                near: 0.1,
                far: 200.0,
                forward: fwd.to_array(),
            },
            glam::Vec3::new(0.42, 0.84, 0.3).normalize(),
            None,
        )
        .expect("yaw fit");
        std::array::from_fn(|i| texel_world(block.vps[i].cols).to_bits())
    }

    /// Yaw does not change the texel size: the map side is the sphere
    /// diameter, not the light-space AABB. An AABB fit changes it.
    #[test]
    fn cascade_texel_size_is_bit_identical_under_camera_yaw() {
        let eye = glam::Vec3::new(0.0, 10.0, 20.0);
        let target = glam::Vec3::new(0.0, 2.0, -60.0);
        let base = cascade_texel_bits(eye, target);
        for degrees in [1.0_f32, 5.0] {
            let yawed = cascade_texel_bits(yawed_eye(eye, target, degrees.to_radians()), target);
            assert_eq!(base, yawed, "yaw {degrees}° changed the texel size");
        }
    }

    fn cascade_zero_vp(eye: glam::Vec3, target: glam::Vec3) -> [[f32; 4]; 4] {
        use super::super::lights::{CsmCamera, build_csm};
        let fwd = (target - eye).normalize();
        let view = glam::camera::rh::view::look_at_mat4(eye, target, glam::Vec3::Y);
        let proj = glam::camera::rh::proj::directx::perspective(
            55.0f32.to_radians(),
            320.0 / 180.0,
            0.1,
            200.0,
        );
        build_csm(
            (proj * view).inverse().to_cols_array_2d(),
            CsmCamera {
                near: 0.1,
                far: 200.0,
                forward: fwd.to_array(),
            },
            glam::Vec3::new(0.42, 0.84, 0.3).normalize(),
            None,
        )
        .expect("yaw fit")
        .vps[0]
            .cols
    }

    /// A camera yaw moves a fixed world point by a whole number of texels.
    /// A light view anchored on the slice center leaves a fractional drift.
    #[test]
    fn cascade_yaw_shifts_texels_by_integers() {
        let eye = glam::Vec3::new(0.0, 10.0, 20.0);
        let target = glam::Vec3::new(0.0, 2.0, -60.0);
        let probe = target.to_array();
        let before = shadow_texel(cascade_zero_vp(eye, target), probe);
        for degrees in [1.0_f32, 5.0] {
            let yawed = yawed_eye(eye, target, degrees.to_radians());
            let after = shadow_texel(cascade_zero_vp(yawed, target), probe);
            assert!(
                fractional_shift(before[0], after[0]) < 1e-3
                    && fractional_shift(before[1], after[1]) < 1e-3,
                "yaw {degrees}° fractional drift {before:?} -> {after:?}"
            );
        }
    }

    /// A caster outside the camera box is inside the depth range only when
    /// its AABB is passed. Depth taken from the slice alone clips it.
    #[test]
    fn cascade_depth_includes_casters_outside_the_slice() {
        let to_light = glam::Vec3::Y;
        let slice = box_corners([0.0, 0.0, 0.0], 5.0);
        let caster = [0.0, 40.0, 0.0];
        let casters = Some(([-1.0, 39.0, -1.0], [1.0, 41.0, 1.0]));
        let covered = ndc_of(
            cascade_shadow_vp(to_light, slice, slice, casters, SHADOW_SIZE),
            caster,
        );
        assert!(
            (0.0..=1.0).contains(&covered[2]),
            "caster AABB must extend the near plane, got {covered:?}"
        );
        let clipped = ndc_of(
            cascade_shadow_vp(to_light, slice, slice, None, SHADOW_SIZE),
            caster,
        );
        assert!(
            !(0.0..=1.0).contains(&clipped[2]),
            "slice-only depth must clip a caster 40 m toward the light, got {clipped:?}"
        );
    }

    /// A point that sits in the full frustum but outside this slice stays
    /// in range. Passing the slice as the depth bounds clips it.
    #[test]
    fn cascade_depth_covers_a_neighboring_slice() {
        let to_light = glam::Vec3::Y;
        let slice = box_corners([0.0, 0.0, 0.0], 4.0);
        // The neighbor sits 30 m toward the light: inside the full frustum
        // box, far outside this slice's depth plus the 1 m near pad.
        let frustum = box_corners([0.0, 15.0, 0.0], 20.0);
        let neighbor = [0.0, 30.0, 0.0];
        let covered = ndc_of(
            cascade_shadow_vp(to_light, slice, frustum, None, SHADOW_SIZE),
            neighbor,
        );
        assert!(
            (0.0..=1.0).contains(&covered[2]),
            "full-frustum depth must include the neighbor, got {covered:?}"
        );
        let clipped = ndc_of(
            cascade_shadow_vp(to_light, slice, slice, None, SHADOW_SIZE),
            neighbor,
        );
        assert!(
            !(0.0..=1.0).contains(&clipped[2]),
            "slice-only depth must clip the neighbor, got {clipped:?}"
        );
    }

    /// `splits_lo` for λ = 0.5 matches the practical-split formula, and it
    /// is not the uniform split. `CSM_SPLIT_LAMBDA = 0` fails this.
    #[test]
    fn build_csm_splits_match_practical_lambda() {
        use super::super::lights::{CsmCamera, build_csm};
        let near = 0.1;
        let far = 200.0;
        let eye = glam::Vec3::new(0.0, 8.0, 12.0);
        let target = glam::Vec3::new(0.0, 0.0, -40.0);
        let fwd = (target - eye).normalize();
        let view = glam::camera::rh::view::look_at_mat4(eye, target, glam::Vec3::Y);
        let proj = glam::camera::rh::proj::directx::perspective(
            55.0f32.to_radians(),
            16.0 / 9.0,
            near,
            far,
        );
        let block = build_csm(
            (proj * view).inverse().to_cols_array_2d(),
            CsmCamera {
                near,
                far,
                forward: fwd.to_array(),
            },
            glam::Vec3::Y,
            None,
        )
        .expect("fit");
        let mut expected = [far; CSM_CASCADES + 1];
        expected[0] = near;
        for (i, slot) in expected[1..CSM_CASCADES].iter_mut().enumerate() {
            let t = (i + 1) as f32 / CSM_CASCADES as f32;
            let uniform = near + (far - near) * t;
            let log = near * (far / near).powf(t);
            *slot = HALF * log + (1.0 - HALF) * uniform;
        }
        let got = [
            block.splits_lo[0],
            block.splits_lo[1],
            block.splits_lo[2],
            block.splits_lo[3],
            block.split_far,
        ];
        for (i, (got, want)) in got.iter().zip(expected).enumerate() {
            assert!((got - want).abs() < 1e-3, "split {i}: {got} != {want}");
        }
        let uniform_mid = near + (far - near) * HALF;
        assert!(
            (got[2] - uniform_mid).abs() > 10.0,
            "λ = 0.5 must not collapse to the uniform split ({got:?} vs {uniform_mid})"
        );
    }
}
