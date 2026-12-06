//! Deterministic scene shared by the `cull_bvh` bench cells, the F8 cells
//! (`f8.rs`, also behind `benches/cull_bvh_iai.rs`), and the frame-time
//! series in `tests/cull_bvh_frames.rs` and `tests/cull_bvh_scenes.rs`: a
//! cubic cloud of instances, a seeded generator, and a camera bisected to
//! a visible share.

use glam::{Mat4, Quat, Vec3};
use ornis_render::extraction::instance_sphere;
use ornis_render::{InstanceData, MaterialIdx, compact_visible_indices};

/// Half extent (m) of the cubic sphere cloud centred at the origin.
const CLOUD_HALF: f32 = 200.0;
/// Smallest sphere radius (m).
const RADIUS_MIN: f32 = 0.3;
/// Radius span (m) above [`RADIUS_MIN`].
const RADIUS_SPAN: f32 = 2.5;
/// One mover per this many instances (1 %).
pub(crate) const MOVER_STRIDE: usize = 100;
/// Camera distance from the cloud centre, in cloud half extents.
const EYE_DISTANCE_HALVES: f32 = 2.0;
/// Far plane, in cloud half extents (covers the far cloud face).
const FAR_HALVES: f32 = 4.0;
/// Near plane (m).
const NEAR: f32 = 0.1;
/// Frame aspect (16:9).
const ASPECT: f32 = 16.0 / 9.0;
/// Field-of-view search interval (radians).
const FOV_RANGE: (f32, f32) = (1.0e-4, 3.1);
/// Bisection steps for the field of view.
const FOV_STEPS: usize = 32;
/// Seed of the deterministic scene generator.
pub(crate) const SEED: u64 = 0x9E37_79B9_7F4A_7C15;
/// xorshift64* output multiplier.
const XORSHIFT_MUL: u64 = 0x2545_F491_4F6C_DD1D;
/// Low bits dropped when mapping a random word to `[0, 1)` (keeps 24).
const UNIT_SHIFT: u32 = 40;
/// xorshift64* shift triple.
const XORSHIFT: (u32, u32, u32) = (12, 25, 27);
/// Percent scale.
pub(crate) const PERCENT: usize = 100;

/// Deterministic xorshift64* generator.
pub(crate) struct Rng(pub(crate) u64);

impl Rng {
    /// Next value in `[0, 1)`.
    fn unit(&mut self) -> f32 {
        self.0 ^= self.0 >> XORSHIFT.0;
        self.0 ^= self.0 << XORSHIFT.1;
        self.0 ^= self.0 >> XORSHIFT.2;
        let word = self.0.wrapping_mul(XORSHIFT_MUL) >> UNIT_SHIFT;
        word as f32 / (1_u64 << (u64::BITS - UNIT_SHIFT)) as f32
    }

    /// Point uniformly inside the cloud cube.
    pub(crate) fn point(&mut self) -> Vec3 {
        let unit = Vec3::new(self.unit(), self.unit(), self.unit());
        unit * (2.0 * CLOUD_HALF) - Vec3::ONE * CLOUD_HALF
    }
}

/// Instance whose [`instance_sphere`] is `(center, radius)`.
fn instance(center: Vec3, radius: f32) -> InstanceData {
    let scale = Vec3::ONE * radius;
    InstanceData {
        model_matrix: Mat4::from_scale_rotation_translation(scale, Quat::IDENTITY, center),
        normal_matrix: Mat4::IDENTITY,
        material_index: MaterialIdx::from_raw(0),
    }
}

/// Instance at a random spot of the cloud with a random radius.
pub(crate) fn random_instance(rng: &mut Rng) -> InstanceData {
    let center = rng.point();
    instance(center, RADIUS_MIN + RADIUS_SPAN * rng.unit())
}

/// `count` instances scattered through the cloud.
pub(crate) fn cloud(count: usize, rng: &mut Rng) -> Vec<InstanceData> {
    (0..count).map(|_| random_instance(rng)).collect()
}

/// Camera view-projection looking at the cloud centre with `fov` radians.
fn camera(fov: f32) -> Mat4 {
    let eye = Vec3::new(0.0, 0.0, CLOUD_HALF * EYE_DISTANCE_HALVES);
    let view = glam::camera::rh::view::look_at_mat4(eye, Vec3::ZERO, Vec3::Y);
    let proj =
        glam::camera::rh::proj::directx::perspective(fov, ASPECT, NEAR, CLOUD_HALF * FAR_HALVES);
    proj * view
}

/// Smallest field of view whose frustum keeps at least `percent` % of
/// `instances` (bisection over [`FOV_RANGE`]).
pub(crate) fn camera_for_share(instances: &[InstanceData], percent: usize) -> Mat4 {
    let wanted = (instances.len() * percent).div_ceil(PERCENT);
    let (mut lo, mut hi) = FOV_RANGE;
    for _ in 0..FOV_STEPS {
        let mid = (lo + hi) / 2.0;
        if compact_visible_indices(instances, &camera(mid)).len() >= wanted {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    camera(hi)
}

/// Bounding spheres of `instances`.
pub(crate) fn spheres_of(instances: &[InstanceData]) -> Vec<(Vec3, f32)> {
    instances.iter().map(instance_sphere).collect()
}
