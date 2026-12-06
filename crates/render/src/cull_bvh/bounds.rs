//! Axis-aligned bounding boxes and conservative frustum/sphere predicates
//! used by [`super::CullBvh`].

use glam::{Vec3, Vec4};

/// Number of Gribb/Hartmann half-space planes in a [`crate::camera::Frustum`].
pub(crate) const FRUSTUM_PLANES: usize = 6;

/// Six-bit active-plane mask (`bits 0..6` set) at the root of a frustum walk.
pub(crate) const ALL_PLANES_MASK: u8 = 0b0011_1111;

/// Minimum world-space slack added around each leaf's tight bounding sphere
/// so small per-frame jitter updates in `O(1)` without tree rotations.
const MIN_FAT_MARGIN: f32 = 0.25;

/// Proportional world-space slack (`25%` of sphere radius) scaled for large
/// casters so fat AABBs stay proportional across scene scales.
const FAT_RADIUS_SCALE: f32 = 0.25;

/// Relative floating-point slack applied during plane-AABB classification so
/// grazing geometry is never false-culled or prematurely fast-accepted.
const PLANE_CLASSIFY_REL_EPS: f32 = 1.0e-5;

/// Largest absolute fat-AABB coordinate (m) the tree indexes. Beyond it the
/// SAH surface areas of unions could overflow to `inf`, so such spheres stay
/// unindexed and are tested exactly on every query instead (#239 R-10).
const MAX_INDEXED_COORD: f32 = 1.0e18;

/// Axis-aligned world-space bounding box stored at [`super::CullBvh`] nodes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CullAabb {
    /// Minimum `(x, y, z)` corner in world space.
    pub min: Vec3,
    /// Maximum `(x, y, z)` corner in world space.
    pub max: Vec3,
}

impl CullAabb {
    /// Tight axis-aligned box enclosing the sphere `(center, max(radius, 0))`.
    #[must_use]
    pub fn from_sphere_tight(center: Vec3, radius: f32) -> Self {
        let ext = Vec3::ONE * radius.max(0.0);
        Self {
            min: center - ext,
            max: center + ext,
        }
    }

    /// Expanded axis-aligned box enclosing `(center, radius)` plus a dynamic
    /// movement margin (`max(0.25, 0.25 * radius)`).
    #[must_use]
    pub fn from_sphere_fat(center: Vec3, radius: f32) -> Self {
        let clamped_r = radius.max(0.0);
        let margin = (clamped_r * FAT_RADIUS_SCALE).max(MIN_FAT_MARGIN);
        let ext = Vec3::ONE * (clamped_r + margin);
        Self {
            min: center - ext,
            max: center + ext,
        }
    }

    /// Smallest axis-aligned box enclosing both `self` and `other`.
    #[must_use]
    pub fn union(self, other: Self) -> Self {
        Self {
            min: self.min.min(other.min),
            max: self.max.max(other.max),
        }
    }

    /// Returns `true` when `inner` lies completely inside `self` on all axes.
    #[must_use]
    pub fn contains(&self, inner: &Self) -> bool {
        self.min.cmple(inner.min).all() && self.max.cmpge(inner.max).all()
    }

    /// Half of the box's surface area (`dx*dy + dy*dz + dz*dx`), used as the
    /// surface-area heuristic (SAH) cost metric during dynamic insertion.
    #[must_use]
    pub fn half_area(&self) -> f32 {
        let d = (self.max - self.min).max(Vec3::ZERO);
        d.x * d.y + d.y * d.z + d.z * d.x
    }

    /// Returns `true` when `self` intersects the closed sphere `(center, radius)`.
    #[must_use]
    pub fn overlaps_sphere(&self, center: Vec3, radius: f32) -> bool {
        let r = radius.max(0.0);
        center.distance_squared(center.clamp(self.min, self.max)) <= r * r
    }

    /// Returns `true` when every corner of `self` lies inside `(center, radius)`,
    /// allowing a sphere query to accept an entire BVH subtree without leaf tests.
    #[must_use]
    pub fn inside_sphere(&self, center: Vec3, radius: f32) -> bool {
        let far = (center - self.min).abs().max((self.max - center).abs());
        let r = radius.max(0.0);
        far.length_squared() <= r * r
    }

    /// Returns `true` when both corners are finite and inside
    /// `±MAX_INDEXED_COORD`, so SAH areas of any union stay finite.
    #[must_use]
    pub(crate) fn is_indexable(&self) -> bool {
        let limit = Vec3::ONE * MAX_INDEXED_COORD;
        self.min.cmpge(-limit).all() && self.max.cmple(limit).all()
    }
}

/// Fat AABB for `(center, radius)` when the tree may index it: finite
/// center, finite non-negative radius, and an indexable fat box. `None`
/// routes the slot to the exact per-query list (fail-open parity).
#[must_use]
pub(crate) fn indexable_fat_aabb(center: Vec3, radius: f32) -> Option<CullAabb> {
    let valid = center.is_finite() && radius.is_finite() && radius >= 0.0;
    let fat = CullAabb::from_sphere_fat(center, radius);
    (valid && fat.is_indexable()).then_some(fat)
}

/// Exact sphere-vs-sphere overlap test that fails open (`true`) whenever
/// either sphere carries non-finite coordinates or a negative radius.
#[must_use]
pub(crate) fn sphere_overlaps_query(
    center: Vec3,
    radius: f32,
    query_center: Vec3,
    query_radius: f32,
) -> bool {
    let valid = center.is_finite() && radius.is_finite() && radius >= 0.0;
    let query_valid = query_center.is_finite() && query_radius.is_finite() && query_radius >= 0.0;
    let sum = radius + query_radius;
    !(valid && query_valid) || center.distance_squared(query_center) <= sum * sum
}

/// Positive (`p`) and negative (`q`) vertices of `aabb` along `normal`; a
/// `-0.0` component selects like `>= 0.0` (IEEE `-0.0 == 0.0`).
fn support_vertices(aabb: &CullAabb, normal: Vec3) -> (Vec3, Vec3) {
    let positive = normal.cmpge(Vec3::ZERO);
    (
        Vec3::select(positive, aabb.max, aabb.min),
        Vec3::select(positive, aabb.min, aabb.max),
    )
}

/// Classifies `aabb` against the subset of frustum `planes` marked in `active_mask`.
///
/// Returns:
/// - `None` when `aabb` lies strictly outside at least one plane (prune subtree),
/// - `Some(0)` when `aabb` lies strictly inside all six planes (accept subtree),
/// - `Some(remaining_mask)` when `aabb` straddles only `remaining_mask` planes.
///
/// Degenerate or non-finite planes are treated as straddling (fail-open) so leaf
/// sphere checks match [`crate::camera::Frustum::sphere_visible`] bit-for-bit.
#[must_use]
pub(crate) fn classify_aabb_planes(
    aabb: &CullAabb,
    planes: &[Vec4; FRUSTUM_PLANES],
    active_mask: u8,
) -> Option<u8> {
    let box_scale = aabb.min.abs().max(aabb.max.abs()).max_element().max(1.0);
    let mut next_mask = active_mask;
    for (idx, plane) in planes.iter().enumerate() {
        let bit = 1_u8 << idx;
        let normal = plane.truncate();
        let normal_sq = normal.length_squared();
        let usable = normal_sq.is_finite() && plane.w.is_finite() && normal_sq > 0.0;
        if (active_mask & bit) == 0 || !usable {
            continue;
        }
        let eps = box_scale.max(plane.w.abs()) * PLANE_CLASSIFY_REL_EPS;
        let (p, q) = support_vertices(aabb, normal);
        if normal.x * p.x + normal.y * p.y + normal.z * p.z + plane.w < -eps {
            return None;
        }
        if normal.x * q.x + normal.y * q.y + normal.z * q.z + plane.w > eps {
            next_mask &= !bit;
        }
    }
    Some(next_mask)
}

/// Bitwise sphere comparison (`NaN`-safe so repeated `NaN` spheres stay `Unchanged`).
#[must_use]
pub(crate) fn same_sphere_bits(a: (Vec3, f32), b: (Vec3, f32)) -> bool {
    a.0.x.to_bits() == b.0.x.to_bits()
        && a.0.y.to_bits() == b.0.y.to_bits()
        && a.0.z.to_bits() == b.0.z.to_bits()
        && a.1.to_bits() == b.1.to_bits()
}
