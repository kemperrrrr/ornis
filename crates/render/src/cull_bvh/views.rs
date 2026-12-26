//! Shared visibility volumes queried against [`super::CullBvh`] and the
//! renderer shadow state those volumes are derived from.

use glam::{Mat4, Vec3};
use ornis_core::Meters;

use super::bounds::sphere_overlaps_query;
use crate::camera::Frustum;

/// Conservative world-space visibility volume queried against [`super::CullBvh`].
///
/// Covers camera view frustums, directional/spot/cube-face shadow frustums,
/// omni-directional point-light ranges, and spherical probe influence zones
/// with one typed value, so no mode flags are needed.
#[derive(Debug, Clone)]
pub enum VisibilityVolume {
    /// Six-plane view-projection frustum (`directx` `[0, 1]` depth convention).
    Frustum(Frustum),
    /// Closed world-space sphere `(center, radius)` in meters.
    Sphere {
        /// Sphere center in world space.
        center: Vec3,
        /// Sphere radius in meters.
        radius: f32,
    },
}

impl VisibilityVolume {
    /// Extracts a six-plane [`VisibilityVolume::Frustum`] from `view_proj`.
    #[must_use]
    pub fn from_view_proj(view_proj: &Mat4) -> Self {
        Self::Frustum(Frustum::from_view_proj(view_proj))
    }

    /// Builds a spherical [`VisibilityVolume::Sphere`] from `center` and `radius`.
    #[must_use]
    pub const fn sphere(center: Vec3, radius: Meters) -> Self {
        Self::Sphere {
            center,
            radius: radius.get(),
        }
    }

    /// Whether a query of this volume lists a slot bounded by the sphere
    /// `(center, radius)`: the exact leaf test of
    /// [`super::CullBvh::query_volume_into`], so a linear scan with it lists
    /// the same slots as the tree.
    #[must_use]
    pub fn lists_sphere(&self, center: Vec3, radius: f32) -> bool {
        match self {
            Self::Frustum(frustum) => frustum.sphere_visible(center, radius),
            Self::Sphere {
                center: query_center,
                radius: query_radius,
            } => sphere_overlaps_query(center, radius, *query_center, *query_radius),
        }
    }
}

/// Camera inputs of the renderer's cascaded shadow maps for one frame.
#[derive(Debug, Clone, Copy)]
pub struct CsmFrame {
    /// The camera `inv_view_proj` the renderer uploads this frame,
    /// including TAA jitter (the renderer fits cascades to it as-is).
    pub inv_view_proj: [[f32; 4]; 4],
    /// The value passed to `Renderer3D::set_csm_camera`.
    pub camera: crate::renderer::CsmCamera,
    /// Scene camera uses reverse-Z (`Greater`, clear `0`).
    pub reverse_z: bool,
    /// Perspective far plane is infinite (`ndc.z = near/depth`).
    pub infinite_far: bool,
}

/// Renderer shadow state that selects the directional shadow projection,
/// mirroring `Renderer3D::{set_shadow_bounds, set_csm_camera, set_csm_casters}`.
#[derive(Debug, Clone, Copy, Default)]
pub struct ShadowRig {
    /// Scene AABB `(min, max)` passed to `set_shadow_bounds`; `None` keeps
    /// the legacy origin box.
    pub scene_bounds: Option<([f32; 3], [f32; 3])>,
    /// CSM inputs; `None` when CSM is off.
    pub csm: Option<CsmFrame>,
    /// Explicit cascade depth box from `set_csm_casters`; falls back to the
    /// fitted scene cube like the renderer does.
    pub csm_casters: Option<([f32; 3], [f32; 3])>,
}

/// Shadow-caster visibility volumes of one shadowed light.
#[derive(Debug, Clone)]
pub enum LightShadowViews {
    /// Single orthographic map of a directional light (legacy or fitted box).
    Directional(Frustum),
    /// One orthographic frustum per cascade of the CSM owner light.
    Cascades(Box<[Frustum; crate::renderer::CSM_CASCADES]>),
    /// Spotlight cone frustum, or the range sphere when the cone is too wide
    /// for a perspective projection.
    Spot(VisibilityVolume),
    /// Spherical range pre-filter plus six 90° cube-face frustums for a point light.
    Point {
        /// Broad spherical range volume (`position`, `range`) covering all faces.
        range: VisibilityVolume,
        /// Per-face 90° perspective frustums ordered by [`crate::ibl::CubeFace::ALL`].
        faces: Box<[Frustum; 6]>,
    },
}
