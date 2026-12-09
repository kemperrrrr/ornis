//! Projected decals: oriented boxes that paint into the deferred g-buffer.
//!
//! [`Decal`] is the ECS component: half extents in the entity's local space
//! plus the material the box paints. Extraction places it with the entity's
//! world transform and packs [`DecalInstance`] values for the frame.
//!
//! [`DecalInstance`] carries the CPU reference the GPU shader mirrors: the
//! world-to-local transform, the box test, the footprint UV and the material
//! mask. The pixel tests compare GPU output against it.
//!
//! Only the deferred technique applies decals. The forward path has no
//! clustered decal list yet and ignores the component.

use glam::Mat4;
use glam::Quat;
use glam::Vec2;
use glam::Vec3;
use glam::Vec4;

/// Decals one frame draws; the rest are dropped by priority.
pub const MAX_DECALS: usize = 64;

/// Width of the mask fade at the box walls, in local units of `[-1, 1]`.
const EDGE_FADE: f32 = 0.15;

/// One projected decal in the ECS.
///
/// The entity's world transform places the box: local `[-1, 1]³` scaled by
/// [`Self::half_extents`] and rotated. The mesh, material and other render
/// components of the entity are irrelevant; decals are collected on their
/// own lane.
#[derive(Debug, Clone, PartialEq)]
pub struct Decal {
    /// Half extents of the projection box along its local axes.
    pub half_extents: Vec3,
    /// Base color painted into the albedo layer; alpha is the strongest mask.
    pub base_color: Vec4,
    /// Roughness painted into the specular lane.
    pub roughness: f32,
    /// Metalness painted into the base-parameter lane.
    pub metallic: f32,
    /// Largest angle, in radians, between the surface normal and the box's
    /// local Z axis for the decal to apply. `0` accepts only surfaces
    /// perpendicular to the axis, [`std::f32::consts::FRAC_PI_2`] accepts a
    /// hemisphere on either side; values above that accept the back side too.
    pub normal_cutoff: f32,
    /// Higher priority wins when more than [`MAX_DECALS`] are present; ties
    /// keep lane order.
    pub priority: i32,
}

impl Default for Decal {
    fn default() -> Self {
        Self {
            half_extents: Vec3::splat(0.5),
            base_color: Vec4::ONE,
            roughness: 0.5,
            metallic: 0.0,
            normal_cutoff: std::f32::consts::FRAC_PI_2,
            priority: 0,
        }
    }
}

/// One decal packed for the frame: world-to-local transform and material.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DecalInstance {
    /// World → decal-local space; the box is `[-1, 1]` on every axis.
    pub inverse_model: Mat4,
    /// Base color; alpha is the strongest mask.
    pub base_color: Vec4,
    /// `x` roughness, `y` metalness, `z` cosine of the normal cutoff.
    pub params: Vec4,
}

impl DecalInstance {
    /// Places `decal` at `translation` / `rotation`.
    pub fn new(decal: &Decal, translation: Vec3, rotation: Quat) -> Self {
        let model = Mat4::from_scale_rotation_translation(
            decal.half_extents.max(Vec3::splat(f32::MIN_POSITIVE)),
            rotation,
            translation,
        );
        Self {
            inverse_model: model.inverse(),
            base_color: decal.base_color,
            params: Vec4::new(
                decal.roughness,
                decal.metallic,
                decal.normal_cutoff.clamp(0.0, std::f32::consts::PI).cos(),
                0.0,
            ),
        }
    }

    /// World direction of the box's local Z axis.
    pub fn axis(&self) -> Vec3 {
        let row = self.inverse_model.row(2);
        Vec3::new(row.x, row.y, row.z).normalize_or_zero()
    }

    /// Decal-local coordinates of a world point.
    pub fn local(&self, world: Vec3) -> Vec3 {
        self.inverse_model.transform_point3(world)
    }

    /// Footprint UV (`[0, 1]` across the box) and local depth of a world
    /// point, `None` outside the box.
    pub fn footprint(&self, world: Vec3) -> Option<(Vec2, f32)> {
        let local = self.local(world);
        (local.abs().max_element() <= 1.0).then(|| {
            (
                Vec2::new(local.x, local.y) * 0.5 + Vec2::splat(0.5),
                local.z,
            )
        })
    }

    /// Mask of the decal at a world point with surface `normal`.
    ///
    /// `0` outside the box, when the normal is outside
    /// [`Decal::normal_cutoff`], or when the material is fully transparent.
    /// Fades toward the box walls so a decal does not smear along a
    /// silhouette.
    pub fn mask(&self, world: Vec3, normal: Vec3) -> f32 {
        let local = self.local(world);
        let extent = local.abs().max_element();
        if extent > 1.0 {
            return 0.0;
        }
        let alignment = normal.normalize_or_zero().dot(self.axis()).abs();
        if alignment < self.params.z {
            return 0.0;
        }
        let t = ((1.0 - extent) / EDGE_FADE).clamp(0.0, 1.0);
        let fade = t * t * (3.0 - 2.0 * t);
        self.base_color.w * fade
    }
}

#[cfg(test)]
mod tests {
    use super::Decal;
    use super::DecalInstance;
    use glam::Quat;
    use glam::Vec3;
    use glam::Vec4;

    fn floor_decal() -> DecalInstance {
        // A box centered above the origin, facing down the Y axis after a
        // quarter turn: local Z becomes world Y.
        let decal = Decal {
            half_extents: Vec3::new(2.0, 1.0, 1.0),
            base_color: Vec4::new(1.0, 0.0, 0.0, 1.0),
            normal_cutoff: 0.0,
            ..Default::default()
        };
        DecalInstance::new(
            &decal,
            Vec3::ZERO,
            Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
        )
    }

    #[test]
    fn a_world_point_projects_to_the_box_uv() {
        let decal = floor_decal();
        // Local X maps to world X, local Y to world -Z, local Z to world Y.
        let (uv, depth) = decal.footprint(Vec3::new(1.0, 0.0, 0.0)).expect("inside");
        assert!((uv.x - 0.75).abs() < 1e-5, "{uv:?}");
        assert!((uv.y - 0.5).abs() < 1e-5, "{uv:?}");
        assert!(depth.abs() < 1e-5, "{depth}");
        assert!(decal.footprint(Vec3::new(3.0, 0.0, 0.0)).is_none());
        assert!(decal.footprint(Vec3::new(0.0, 1.5, 0.0)).is_none());
    }

    #[test]
    fn the_normal_cutoff_drops_side_faces() {
        let decal = floor_decal();
        // A floor-like surface faces along the box axis: kept.
        assert!(decal.mask(Vec3::ZERO, Vec3::Y) > 0.0);
        // A wall-like normal is perpendicular to it: dropped at cutoff 0.
        assert_eq!(decal.mask(Vec3::ZERO, Vec3::X), 0.0);

        let permissive = DecalInstance::new(
            &Decal {
                normal_cutoff: std::f32::consts::FRAC_PI_2,
                ..Default::default()
            },
            Vec3::ZERO,
            Quat::IDENTITY,
        );
        assert!(permissive.mask(Vec3::ZERO, Vec3::X) > 0.0);
    }

    #[test]
    fn the_mask_fades_toward_the_walls_and_scales_with_alpha() {
        let decal = floor_decal();
        let center = decal.mask(Vec3::ZERO, Vec3::Y);
        let near_wall = decal.mask(Vec3::new(1.9, 0.0, 0.0), Vec3::Y);
        assert!(center > near_wall, "{center} > {near_wall}");
        assert!(near_wall > 0.0, "the fade is continuous, not a hard cut");

        let transparent = DecalInstance::new(
            &Decal {
                base_color: Vec4::new(1.0, 0.0, 0.0, 0.0),
                ..Default::default()
            },
            Vec3::ZERO,
            Quat::IDENTITY,
        );
        assert_eq!(transparent.mask(Vec3::ZERO, Vec3::Y), 0.0);
    }
}
