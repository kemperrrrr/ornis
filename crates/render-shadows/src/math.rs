//! Pure shadow matrix math and constants (directional, CSM, spot, point cube).

//! Shadow mapping: 2D-layer and cube-face view matrices, shadow target and pipeline creation, the shadow pre-pass, and the directional fit bounds.
pub(crate) const HALF: f32 = 0.5;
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
pub(crate) const SHADOW_FIT_FAR_PAD: f32 = 10.0;

/// Quantization of a cascade sphere diameter before it is rounded up (m).
///
/// `2⁻⁶`. Unprojection noise from a camera yaw stays under half a quantum,
/// so the ceiled side — and the texel size — stays bit-identical under a
/// pure rotation. Bevy measures the same length in camera space for the
/// same reason (`calculate_cascade`).
pub(crate) const CSM_DIAMETER_QUANTUM: f32 = 0.015625;

/// Texels of slack added around the ceiled diameter (two on each side).
///
/// Flooring the sphere center onto the texel grid moves the box by less
/// than one texel; two texels of slack on each side still contain the slice.
pub(crate) const CSM_SNAP_PAD_TEXELS: f32 = 4.0;

/// Pull the cascade near plane this far toward the light past the closest
/// caster or frustum corner (m).
pub(crate) const CSM_NEAR_PAD: f32 = 1.0;

/// Absolute axis·Y above which the shadow look-at picks +X as up.
const SHADOW_UP_AXIS_DOT: f32 = 0.98;

/// Depth-bias pair for the shadow pre-pass (2D layers and cube faces
/// share it). The constant term is negligible on `Depth32Float`; the
/// slope term dominates on curved surfaces — large values erode small
/// occluder blobs in the map, small values risk acne (guarded by
/// `shadowed_directional_without_occluder_has_no_acne`).
pub const SHADOW_DEPTH_BIAS_CONSTANT: i32 = 2;

/// Slope-scaled depth bias applied when rendering shadow maps.
pub const SHADOW_DEPTH_BIAS_SLOPE: f32 = 1.0;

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
pub const CUBE_FACE_COUNT: usize = 6;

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
pub fn shadow_up(axis: glam::Vec3) -> glam::Vec3 {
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
pub fn dir_shadow_vp(to_light: glam::Vec3) -> [[f32; 4]; 4] {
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

pub use crate::csm::{
    cascade_shadow_vp, cascade_splits, frustum_slice_corners, frustum_slice_corners_ex,
    ndc_z_from_view_depth, snap_down_to_texel,
};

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
pub fn dir_shadow_vp_fitted(to_light: glam::Vec3, center: [f32; 3], half: f32) -> [[f32; 4]; 4] {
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
pub fn spot_shadow_vp(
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
pub fn point_cube_face_vp(position: [f32; 3], range: f32, face: usize) -> [[f32; 4]; 4] {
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
