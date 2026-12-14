//! Projected decals: oriented boxes that paint into the deferred g-buffer.
//!
//! [`Decal`](crate::decal::Decal) is the ECS component: half extents in the
//! entity's local space plus the material the box paints. Extraction places
//! it with the entity's world transform and packs
//! [`DecalInstance`](crate::decal::DecalInstance) values for the frame.
//!
//! [`DecalInstance`](crate::decal::DecalInstance) carries the CPU reference the
//! GPU shader mirrors: the world-to-local transform, the box test, the
//! footprint UV and the material mask. The pixel tests compare GPU output
//! against it.
//!
//! Only the textured deferred path shows decals: it is the path whose
//! lighting reads the g-buffer albedo and material parameters this pass
//! writes. The untextured deferred lighting shades from the material table,
//! and the forward path has no clustered decal list, so both ignore the
//! component.

use glam::Mat4;
use glam::Quat;
use glam::Vec2;
use glam::Vec3;
use glam::Vec4;
use ornis_macros::RegisterComponent;
use serde::Deserialize;
use serde::Serialize;

use ornis_gpu_abi::decal::COS_EPS;
use ornis_gpu_abi::decal::EDGE_FADE;

/// Decals one frame draws; the rest are dropped by priority.
pub const MAX_DECALS: usize = 64;

/// Maps decal-local `[-1, 1]` to footprint UV `[0, 1]`.
const LOCAL_TO_UV: f32 = 0.5;
/// Default half extents of a decal box.
const DEFAULT_HALF_EXTENTS: f32 = 0.5;
/// Default surface roughness of a decal material.
const DEFAULT_ROUGHNESS: f32 = 0.5;
/// Cubic coefficient of the Hermite fade.
const FADE_CUBIC: f32 = 3.0;
/// Quadratic coefficient of the Hermite fade.
const FADE_QUADRATIC: f32 = 2.0;
/// Smallest half extent of a decal box, in world units.
///
/// The shader inverts the box matrix, so a degenerate extent would turn into
/// `inf`/`NaN` after the inversion; a hundredth of a millimetre stays finite.
const MIN_HALF_EXTENT: f32 = 1.0e-4;

/// One projected decal in the ECS.
///
/// The entity's world transform places the box: local `[-1, 1]³` scaled by
/// [`Self::half_extents`], rotated and scaled again by the entity transform's
/// scale (a gizmo scale grows the box). The mesh, material and other render
/// components of the entity are irrelevant; decals are collected on their
/// own lane.
///
/// Serialized through the component registry as `Decal`, so a text scene can
/// author it and the inspector can edit it.
///
/// Applied by the textured deferred path only: untextured deferred lighting
/// shades from the material table and the forward path has no decal list,
/// so both ignore it.
///
/// Decals project onto everything the depth buffer holds inside the box,
/// including dynamic objects passing through it; [`Self::receiver_mask`]
/// narrows that to the layers named by an entity's
/// [`RenderLayer`](crate::extraction::RenderLayer). The entity's world pose is
/// its TRS (`translation`, `rotation`, `scale`); a sheared world matrix
/// (non-uniform parent scale under a rotated child) cannot be represented, so
/// the box will not match such a mesh exactly.
///
/// When the same entity also carries a
/// [`MaterialDesc`](ornis_assets::scene::MaterialDesc) and
/// [`MaterialImages`](ornis_assets::material_images::MaterialImages), the decal
/// samples those maps at the footprint UV (base color, metallic-roughness and
/// tangent-space normal); without them the neutral fallbacks apply.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, RegisterComponent)]
#[component(name = "Decal")]
pub struct Decal {
    /// Half extents of the projection box along its local axes, before the
    /// entity transform's scale.
    #[serde(with = "wire_vec3")]
    pub half_extents: Vec3,
    /// Base color painted into the albedo layer; alpha is the strongest mask.
    #[serde(with = "wire_vec4")]
    pub base_color: Vec4,
    /// Roughness painted into the specular lane.
    pub roughness: f32,
    /// Metalness painted into the base-parameter lane.
    pub metallic: f32,
    /// Largest angle, in radians, between the surface normal and the box's
    /// local Z axis for the decal to apply, clamped to `[0, π/2]`.
    ///
    /// The comparison uses the absolute dot product, so both faces of a
    /// surface count (a normal and its opposite: a thin wall is painted from
    /// either side). `0` accepts only surfaces whose normal is parallel to
    /// the axis, [`std::f32::consts::FRAC_PI_2`] accepts every surface (its
    /// cosine is ~0). The default is [`std::f32::consts::FRAC_PI_3`] (60°).
    /// Values above `π/2` mean the same as `π/2`. A small tolerance
    /// ([`COS_EPS`]) keeps the CPU reference and the GPU agreeing on the
    /// boundary. Non-finite values fall back to
    /// [`std::f32::consts::FRAC_PI_2`].
    pub normal_cutoff: f32,
    /// Higher priority wins when more than [`MAX_DECALS`] are present; ties
    /// keep lane order. Priority also orders the draws, so a higher-priority
    /// decal composites on top of a lower one where the boxes overlap. A
    /// decal on the cap boundary can pop in and out as the scene changes;
    /// raise the priority of important ones.
    pub priority: i32,
    /// Bit `n` lets the decal paint receivers on layer `n` (see
    /// [`RenderLayer`](crate::extraction::RenderLayer)); the default is every
    /// layer.
    pub receiver_mask: u16,
}

impl Default for Decal {
    fn default() -> Self {
        Self {
            half_extents: Vec3::splat(DEFAULT_HALF_EXTENTS),
            base_color: Vec4::ONE,
            roughness: DEFAULT_ROUGHNESS,
            metallic: 0.0,
            normal_cutoff: std::f32::consts::FRAC_PI_3,
            priority: 0,
            receiver_mask: u16::MAX,
        }
    }
}

/// Material parameters painted by one decal.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DecalParams {
    /// Roughness painted into the specular lane, `[0, 1]`.
    pub roughness: f32,
    /// Metalness painted into the base-parameter lane, `[0, 1]`.
    pub metallic: f32,
    /// Cosine of the normal cutoff (`>= 0` after clamping the angle).
    pub cutoff: f32,
    /// Tangent-space normal scale; `0` disables the normal map.
    pub normal_scale: f32,
}

impl DecalParams {
    /// GPU words of the parameter block: `x` roughness, `y` metalness,
    /// `z` cutoff cosine, `w` normal scale.
    pub fn to_array(self) -> [f32; 4] {
        [
            self.roughness,
            self.metallic,
            self.cutoff,
            self.normal_scale,
        ]
    }
}

/// One decal packed for the frame: world transform and material.
///
/// One matrix is the source of truth: [`Self::model`] places the box and
/// [`Self::pack_into`] derives the inverse the shader reads, so the two
/// cannot disagree.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DecalInstance {
    /// Decal-local → world space: the box is `[-1, 1]` on every axis.
    pub model: Mat4,
    /// Base color, clamped to `[0, 1]`; alpha is the strongest mask.
    pub base_color: Vec4,
    /// Material parameters, clamped to their domain.
    pub params: DecalParams,
    /// Bit `n` lets the decal paint receivers on layer `n`.
    pub receiver_mask: u16,
    /// Material slot whose maps the decal samples, from the entity's
    /// material images during extraction. `None` uses the neutral fallbacks.
    pub material: Option<crate::renderer::MaterialIdx>,
}

impl DecalInstance {
    /// Places `decal` at `translation` / `rotation`, unscaled.
    pub fn new(decal: &Decal, translation: Vec3, rotation: Quat) -> Self {
        Self::new_scaled(decal, translation, rotation, Vec3::ONE)
    }

    /// Places `decal` at `translation` / `rotation`, scaling the box by the
    /// entity transform's `scale`.
    ///
    /// Degenerate input is sanitized rather than propagated: half extents
    /// (after scaling) keep their magnitude and parity, are finite and at
    /// least `1e-4`; the material and alpha are clamped to `[0, 1]`; a
    /// non-finite cutoff becomes [`std::f32::consts::FRAC_PI_2`]. Non-finite
    /// material values are not clamped away (a `NaN` stays); [`Self::is_finite`]
    /// reports them and extraction drops such a decal.
    ///
    /// A mirrored transform keeps its reflection in [`Self::model`], so a
    /// textured decal can flip its UVs later.
    pub fn new_scaled(decal: &Decal, translation: Vec3, rotation: Quat, scale: Vec3) -> Self {
        let extent = |half: f32, scale: f32| {
            let value = half * scale;
            if value.is_finite() {
                // Mirroring (negative scale) must not collapse the box; the
                // sign is kept so the model matrix stays a reflection.
                value.abs().max(MIN_HALF_EXTENT).copysign(value)
            } else {
                MIN_HALF_EXTENT
            }
        };
        let half_extents = Vec3::new(
            extent(decal.half_extents.x, scale.x),
            extent(decal.half_extents.y, scale.y),
            extent(decal.half_extents.z, scale.z),
        );
        let cutoff = if decal.normal_cutoff.is_finite() {
            decal.normal_cutoff.clamp(0.0, std::f32::consts::FRAC_PI_2)
        } else {
            std::f32::consts::FRAC_PI_2
        };
        let model = Mat4::from_scale_rotation_translation(half_extents, rotation, translation);
        Self {
            model,
            // The blend factor of material params is this alpha and the
            // material-params target is a float texture: it does not clamp.
            base_color: Vec4::new(
                decal.base_color.x.clamp(0.0, 1.0),
                decal.base_color.y.clamp(0.0, 1.0),
                decal.base_color.z.clamp(0.0, 1.0),
                decal.base_color.w.clamp(0.0, 1.0),
            ),
            params: DecalParams {
                roughness: decal.roughness.clamp(0.0, 1.0),
                metallic: decal.metallic.clamp(0.0, 1.0),
                cutoff: cutoff.cos(),
                normal_scale: 0.0,
            },
            receiver_mask: decal.receiver_mask,
            material: None,
        }
    }

    /// `true` when every packed word is finite (a safe buffer write).
    ///
    /// [`Self::new_scaled`] already sanitizes the geometry and clamps the
    /// material; this guards values a caller can still set to `NaN`/`inf`.
    pub fn is_finite(&self) -> bool {
        self.model
            .to_cols_array()
            .iter()
            .chain(self.base_color.to_array().iter())
            .chain(self.params.to_array().iter())
            .all(|word| word.is_finite())
    }

    /// Number of `f32` words one instance occupies in the GPU buffer.
    ///
    /// `mat4` inverse model, `vec4` base color, `vec4` parameters. The
    /// shader reads the same offsets; both sides import them from
    /// [`ornis_gpu_abi::decal`] and the compile-time assert below pins the
    /// total.
    pub const WORDS: usize = ornis_gpu_abi::decal::DECAL_WORDS as usize;

    /// Appends this instance's GPU words to `words` (the inverse model, the
    /// colour and the parameters).
    pub fn pack_into(&self, words: &mut Vec<f32>) {
        words.extend_from_slice(&self.model.inverse().to_cols_array());
        words.extend_from_slice(&self.base_color.to_array());
        words.extend_from_slice(&self.params.to_array());
        words.extend_from_slice(&[self.receiver_mask as f32, 0.0, 0.0, 0.0]);
    }

    /// World direction of the box's local Z axis.
    pub fn axis(&self) -> Vec3 {
        self.model.z_axis.truncate().normalize_or_zero()
    }

    /// Decal-local coordinates of a world point.
    pub fn local(&self, world: Vec3) -> Vec3 {
        self.model.inverse().transform_point3(world)
    }

    /// Footprint UV (`[0, 1]` across the box) and decal-local coordinates of
    /// a world point, `None` outside the box.
    pub fn footprint(&self, world: Vec3) -> Option<(Vec2, Vec3)> {
        let local = self.local(world);
        (local.abs().max_element() <= 1.0).then(|| {
            (
                Vec2::new(local.x, local.y) * LOCAL_TO_UV + Vec2::splat(LOCAL_TO_UV),
                local,
            )
        })
    }

    /// Mask of the decal at a world point with surface `normal`.
    ///
    /// `0` outside the box, when the normal is outside
    /// [`Decal::normal_cutoff`](crate::decal::Decal::normal_cutoff), or when
    /// the material is fully transparent.
    ///
    /// Fades toward the box walls so a decal does not smear along a
    /// silhouette.
    pub fn mask(&self, world: Vec3, normal: Vec3) -> f32 {
        let Some((_, local)) = self.footprint(world) else {
            return 0.0;
        };
        let extent = local.abs().max_element();
        let alignment = normal.normalize_or_zero().dot(self.axis()).abs();
        if alignment + COS_EPS < self.params.cutoff {
            return 0.0;
        }
        let t = ((1.0 - extent) / EDGE_FADE).clamp(0.0, 1.0);
        let fade = t * t * (FADE_CUBIC - FADE_QUADRATIC * t);
        self.base_color.w * fade
    }
}

/// Serde for `Vec3` as `[x, y, z]` (glam's serde feature is off).
mod wire_vec3 {
    use glam::Vec3;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    // qual:allow(test_quality, untested) reason: "serde glue; the registry round-trip test in ornis-app covers it"
    pub(super) fn serialize<S: Serializer>(value: &Vec3, serializer: S) -> Result<S::Ok, S::Error> {
        value.to_array().serialize(serializer)
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Vec3, D::Error> {
        let (x, y, z) = <(f32, f32, f32)>::deserialize(deserializer)?;
        Ok(Vec3::new(x, y, z))
    }
}

/// Serde for `Vec4` as `[x, y, z, w]`.
mod wire_vec4 {
    use glam::Vec4;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    // qual:allow(test_quality, untested) reason: "serde glue; the registry round-trip test in ornis-app covers it"
    pub(super) fn serialize<S: Serializer>(value: &Vec4, serializer: S) -> Result<S::Ok, S::Error> {
        value.to_array().serialize(serializer)
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Vec4, D::Error> {
        let (x, y, z, w) = <(f32, f32, f32, f32)>::deserialize(deserializer)?;
        Ok(Vec4::new(x, y, z, w))
    }
}

#[cfg(test)]
mod tests {
    use super::Decal;
    use super::DecalInstance;
    use super::LOCAL_TO_UV;
    use glam::Quat;
    use glam::Vec3;
    use glam::Vec4;
    use ornis_gpu_abi::decal::COLOR_OFFSET;
    use ornis_gpu_abi::decal::MASK_OFFSET;
    use ornis_gpu_abi::decal::MODEL_WORDS;
    use ornis_gpu_abi::decal::PARAMS_OFFSET;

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
        let (uv, local) = decal.footprint(Vec3::new(1.0, 0.0, 0.0)).expect("inside");
        assert!((uv.x - 0.75).abs() < 1e-5, "{uv:?}");
        assert!((uv.y - LOCAL_TO_UV).abs() < 1e-5, "{uv:?}");
        assert!(local.z.abs() < 1e-5, "{local:?}");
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
                normal_cutoff: 0.0,
                ..Default::default()
            },
            Vec3::ZERO,
            Quat::IDENTITY,
        );
        assert_eq!(transparent.mask(Vec3::ZERO, Vec3::Y), 0.0);
    }

    #[test]
    fn packing_keeps_the_shader_word_offsets() {
        let instance = floor_decal();
        let mut words = Vec::new();
        instance.pack_into(&mut words);
        assert_eq!(words.len(), DecalInstance::WORDS);
        assert_eq!(
            &words[..MODEL_WORDS as usize],
            &instance.model.inverse().to_cols_array()
        );
        assert_eq!(
            &words[COLOR_OFFSET as usize..PARAMS_OFFSET as usize],
            &instance.base_color.to_array()
        );
        assert_eq!(
            &words[PARAMS_OFFSET as usize..MASK_OFFSET as usize],
            &instance.params.to_array()
        );
        assert_eq!(
            words[MASK_OFFSET as usize], instance.receiver_mask as f32,
            "the receiver mask is the first word after the parameters"
        );
        assert_eq!(
            instance.params.to_array()[2],
            instance.params.cutoff,
            "the cutoff lane is the third parameter"
        );
    }

    #[test]
    fn a_degenerate_box_stays_finite_and_invertible() {
        // Zero, negative and NaN extents all clamp to the minimum: the
        // inverse matrix is large but finite, never inf/NaN.
        for half_extents in [
            Vec3::ZERO,
            Vec3::splat(-1.0),
            Vec3::new(f32::NAN, 1.0, f32::INFINITY),
        ] {
            let instance = DecalInstance::new(
                &Decal {
                    half_extents,
                    ..Default::default()
                },
                Vec3::ZERO,
                Quat::IDENTITY,
            );
            assert!(instance.is_finite(), "{half_extents:?}");
            assert!(instance.params.cutoff.is_finite(), "{half_extents:?}");
        }
    }

    #[test]
    fn a_non_finite_cutoff_falls_back_to_a_hemisphere() {
        let instance = DecalInstance::new(
            &Decal {
                normal_cutoff: f32::NAN,
                ..Default::default()
            },
            Vec3::ZERO,
            Quat::IDENTITY,
        );
        assert!(
            (instance.params.cutoff - 0.0).abs() < 1e-6,
            "cos(FRAC_PI_2): {}",
            instance.params.cutoff
        );
    }

    #[test]
    fn a_mirrored_transform_keeps_the_box_size() {
        // A negative scale is the usual gizmo mirror: it must not collapse
        // the box to the minimum extent.
        let decal = Decal::default();
        let plain = DecalInstance::new(&decal, Vec3::ZERO, Quat::IDENTITY);
        let mirrored = DecalInstance::new_scaled(
            &decal,
            Vec3::ZERO,
            Quat::IDENTITY,
            Vec3::new(-1.0, 1.0, 1.0),
        );
        assert!((mirrored.model.x_axis.length() - plain.model.x_axis.length()).abs() < 1e-6);
        assert!((mirrored.model.z_axis.length() - plain.model.z_axis.length()).abs() < 1e-6);
        // The reflection survives in the model matrix, so a future textured
        // decal can mirror its UVs.
        assert!(mirrored.model.determinant() < 0.0);
        assert!(plain.model.determinant() > 0.0);
    }

    #[test]
    fn the_material_is_clamped_to_its_domain() {
        // The material-params target is a float texture: the blend factor and
        // the painted values must already be in range.
        let instance = DecalInstance::new(
            &Decal {
                base_color: Vec4::new(2.0, -1.0, 0.5, 2.0),
                roughness: 2.0,
                metallic: -1.0,
                ..Default::default()
            },
            Vec3::ZERO,
            Quat::IDENTITY,
        );
        assert_eq!(instance.base_color, Vec4::new(1.0, 0.0, 0.5, 1.0));
        assert_eq!(instance.params.roughness, 1.0);
        assert_eq!(instance.params.metallic, 0.0);
    }

    #[test]
    fn the_normal_cutoff_tolerates_rounding_at_the_axis() {
        // A normal a hair off the axis (1e-3 rad) has alignment 0.9999995:
        // the CPU comparison must still accept it at cutoff 0 (cos 0 = 1).
        let decal = floor_decal();
        let almost = Vec3::new(1.0e-3, 1.0, 0.0).normalize();
        assert!(decal.mask(Vec3::ZERO, almost) > 0.0);
    }
}
