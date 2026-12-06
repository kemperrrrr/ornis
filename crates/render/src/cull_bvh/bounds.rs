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
        let clamped_r = radius.max(0.0);
        let ext = Vec3::ONE * clamped_r;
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
        self.min.x <= inner.min.x
            && self.min.y <= inner.min.y
            && self.min.z <= inner.min.z
            && self.max.x >= inner.max.x
            && self.max.y >= inner.max.y
            && self.max.z >= inner.max.z
    }

    /// Half of the box's surface area (`dx*dy + dy*dz + dz*dx`), used as the
    /// surface-area heuristic (SAH) cost metric during dynamic insertion.
    #[must_use]
    pub fn half_area(&self) -> f32 {
        let dx = (self.max.x - self.min.x).max(0.0);
        let dy = (self.max.y - self.min.y).max(0.0);
        let dz = (self.max.z - self.min.z).max(0.0);
        dx * dy + dy * dz + dz * dx
    }

    /// Returns `true` when `self` intersects the closed sphere `(center, radius)`.
    #[must_use]
    pub fn overlaps_sphere(&self, center: Vec3, radius: f32) -> bool {
        let clamped = center.clamp(self.min, self.max);
        let diff = center - clamped;
        let r = radius.max(0.0);
        Vec3::dot(diff, diff) <= r * r
    }

    /// Returns `true` when every corner of `self` lies inside `(center, radius)`,
    /// allowing a sphere query to accept an entire BVH subtree without leaf tests.
    #[must_use]
    pub fn inside_sphere(&self, center: Vec3, radius: f32) -> bool {
        let d_min = (center - self.min).abs();
        let d_max = (self.max - center).abs();
        let far = d_min.max(d_max);
        let r = radius.max(0.0);
        Vec3::dot(far, far) <= r * r
    }
}

/// Returns `true` when `(center, radius)` has finite coordinates and a
/// non-negative finite radius, making it safe to index inside the bounded BVH.
#[must_use]
pub(crate) fn is_bounded_sphere(center: Vec3, radius: f32) -> bool {
    center.is_finite() && radius.is_finite() && radius >= 0.0
}

/// Conservative exact sphere-vs-sphere overlap test that fails open (`true`)
/// whenever either sphere carries non-finite coordinates or a negative radius.
#[must_use]
pub(crate) fn sphere_overlaps_query(
    center: Vec3,
    radius: f32,
    query_center: Vec3,
    query_radius: f32,
) -> bool {
    if !center.is_finite()
        || !radius.is_finite()
        || radius < 0.0
        || !query_center.is_finite()
        || !query_radius.is_finite()
        || query_radius < 0.0
    {
        return true;
    }
    let diff = center - query_center;
    let sum = radius + query_radius;
    Vec3::dot(diff, diff) <= sum * sum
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
    // Positive (`p`) / negative (`q`) box vertices along a plane normal; a
    // `-0.0` component selects like `>= 0.0` (IEEE `-0.0 == 0.0`).
    let support_corners = |normal: Vec3| {
        let positive = normal.cmpge(Vec3::ZERO);
        (
            Vec3::select(positive, aabb.max, aabb.min),
            Vec3::select(positive, aabb.min, aabb.max),
        )
    };
    let mut next_mask = active_mask;
    for (idx, plane) in planes.iter().enumerate() {
        let bit = 1_u8 << idx;
        if (active_mask & bit) == 0 {
            continue;
        }
        let nx = plane.x;
        let ny = plane.y;
        let nz = plane.z;
        let pw = plane.w;
        let normal_sq = nx * nx + ny * ny + nz * nz;
        if !normal_sq.is_finite() || !pw.is_finite() || normal_sq <= 0.0 {
            continue;
        }
        let scale = box_scale.max(pw.abs());
        let eps = scale * PLANE_CLASSIFY_REL_EPS;
        let (p, q) = support_corners(plane.truncate());
        if nx * p.x + ny * p.y + nz * p.z + pw < -eps {
            return None;
        }
        if nx * q.x + ny * q.y + nz * q.z + pw > eps {
            next_mask &= !bit;
        }
    }
    Some(next_mask)
}

/// Bitwise sphere comparison (`NaN`-safe so repeated `NaN` spheres stay `Unchanged`).
#[must_use]
pub(super) fn same_sphere_bits(a: (Vec3, f32), b: (Vec3, f32)) -> bool {
    a.0.x.to_bits() == b.0.x.to_bits()
        && a.0.y.to_bits() == b.0.y.to_bits()
        && a.0.z.to_bits() == b.0.z.to_bits()
        && a.1.to_bits() == b.1.to_bits()
}

/// Inserts `slot` into sorted unique `list`.
pub(super) fn insert_sorted_unique(list: &mut Vec<u32>, slot: u32) {
    if let Err(pos) = list.binary_search(&slot) {
        list.insert(pos, slot);
    }
}

/// Removes `slot` from sorted unique `list` if present.
pub(super) fn remove_sorted(list: &mut Vec<u32>, slot: u32) {
    if let Ok(pos) = list.binary_search(&slot) {
        list.remove(pos);
    }
}
