//! Cascaded shadow map (CSM) split computation, frustum slicing, and texel-snapped projections.

use super::math::{
    CSM_CASCADES, CSM_DIAMETER_QUANTUM, CSM_NEAR_PAD, CSM_SNAP_PAD_TEXELS, HALF,
    SHADOW_FIT_FAR_PAD, dir_shadow_vp, shadow_up,
};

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
pub fn cascade_splits(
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
/// Snaps a light-space coordinate down to an integer multiple of `texel`.
pub fn snap_down_to_texel(value: f32, texel: f32) -> f32 {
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
pub fn cascade_shadow_vp(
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
pub fn ndc_z_from_view_depth(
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
pub fn frustum_slice_corners(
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
pub fn frustum_slice_corners_ex(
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
