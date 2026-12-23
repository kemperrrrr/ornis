//! Bounded analytic collider set of the particle simulation.
//!
//! The physics world publishes its bodies as sphere, oriented box and
//! half-space colliders ([`ParticleCollider`]); this set validates them and
//! packs the `[f32]` words the simulate kernel walks. The budget is
//! [`MAX_COLLIDERS`]: further colliders are dropped and counted, so the
//! per-frame upload ([`ParticleColliders::upload_bytes`]) and the per-particle
//! query cost ([`ParticleColliders::query_budget`]) stay bounded no matter how
//! large the world grows.
//!
//! The test is world-space, not screen-space: a collider outside the camera
//! frustum or hidden behind another object still contacts a particle. The
//! bounded list is the broadphase (every uploaded collider is a candidate) and
//! the per-shape contact is the narrowphase; `MAX_COLLIDERS` bounds both.

use glam::Quat;
use glam::Vec3;
use ornis_gpu_abi::particles::COLLIDER_BOX;
use ornis_gpu_abi::particles::COLLIDER_CENTER;
use ornis_gpu_abi::particles::COLLIDER_EXTENT;
use ornis_gpu_abi::particles::COLLIDER_PLANE;
use ornis_gpu_abi::particles::COLLIDER_ROTATION;
use ornis_gpu_abi::particles::COLLIDER_SPHERE;
use ornis_gpu_abi::particles::COLLIDER_WORDS;
use ornis_gpu_abi::particles::MAX_COLLIDERS;
use ornis_gpu_abi::particles::MIN_JITTER_LEN2;

use super::finite_vec3;

/// Bytes of one `f32` collider word.
const WORD_BYTES: u64 = 4;

/// Shape of one analytic collider.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ParticleColliderShape {
    /// Sphere of `radius` around the collider position.
    Sphere {
        /// Distance from the centre to the surface.
        radius: f32,
    },
    /// Oriented box with half extents, turned by the collider rotation.
    Box {
        /// Half-size along each local axis.
        half_extents: Vec3,
    },
    /// Half-space: solid where `dot(x - position, normal) < 0`, free on the
    /// other side.
    Plane {
        /// Outward unit normal of the free side.
        normal: Vec3,
    },
}

/// One analytic collider in world space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParticleCollider {
    /// Collider primitive.
    pub shape: ParticleColliderShape,
    /// World-space centre (a point on the plane for a half-space).
    pub position: Vec3,
    /// World rotation of a box; the other shapes ignore it.
    pub rotation: Quat,
}

impl ParticleCollider {
    /// A sphere at `position`.
    pub fn sphere(position: Vec3, radius: f32) -> Self {
        Self {
            shape: ParticleColliderShape::Sphere { radius },
            position,
            rotation: Quat::IDENTITY,
        }
    }

    /// An oriented box at `position`.
    pub fn boxed(position: Vec3, half_extents: Vec3, rotation: Quat) -> Self {
        Self {
            shape: ParticleColliderShape::Box { half_extents },
            position,
            rotation,
        }
    }

    /// A half-space through `position` with outward `normal`.
    pub fn plane(position: Vec3, normal: Vec3) -> Self {
        Self {
            shape: ParticleColliderShape::Plane { normal },
            position,
            rotation: Quat::IDENTITY,
        }
    }

    /// A copy with finite values and a unit normal/rotation: a broken scene
    /// value degrades to the harmless default instead of poisoning the test.
    #[must_use]
    pub fn sanitized(self) -> Self {
        let position = finite_vec3(self.position, Vec3::ZERO);
        let rotation = sanitized_rotation(self.rotation);
        let shape = match self.shape {
            ParticleColliderShape::Sphere { radius } => ParticleColliderShape::Sphere {
                radius: finite_non_negative(radius),
            },
            ParticleColliderShape::Box { half_extents } => ParticleColliderShape::Box {
                half_extents: finite_vec3(half_extents, Vec3::ZERO).max(Vec3::ZERO),
            },
            ParticleColliderShape::Plane { normal } => ParticleColliderShape::Plane {
                normal: unit_or_y(normal),
            },
        };
        Self {
            shape,
            position,
            rotation,
        }
    }

    /// Collider kind id the kernel reads.
    fn kind(self) -> u32 {
        match self.shape {
            ParticleColliderShape::Sphere { .. } => COLLIDER_SPHERE,
            ParticleColliderShape::Box { .. } => COLLIDER_BOX,
            ParticleColliderShape::Plane { .. } => COLLIDER_PLANE,
        }
    }

    /// Appends this collider's [`COLLIDER_WORDS`] words to `out`, at the
    /// [`COLLIDER_CENTER`], [`COLLIDER_EXTENT`] and [`COLLIDER_ROTATION`]
    /// offsets the kernel reads.
    fn pack(self, out: &mut Vec<f32>) {
        let collider = self.sanitized();
        let (radius, extent) = match collider.shape {
            ParticleColliderShape::Sphere { radius } => (radius, Vec3::ZERO),
            ParticleColliderShape::Box { half_extents } => (0.0, half_extents),
            ParticleColliderShape::Plane { normal } => (0.0, normal),
        };
        let mut words = [0.0f32; COLLIDER_WORDS as usize];
        words[COLLIDER_CENTER as usize] = collider.position.x;
        words[COLLIDER_CENTER as usize + 1] = collider.position.y;
        words[COLLIDER_CENTER as usize + 2] = collider.position.z;
        words[COLLIDER_CENTER as usize + 3] = radius;
        words[COLLIDER_EXTENT as usize] = extent.x;
        words[COLLIDER_EXTENT as usize + 1] = extent.y;
        words[COLLIDER_EXTENT as usize + 2] = extent.z;
        words[COLLIDER_EXTENT as usize + 3] = collider.kind() as f32;
        words[COLLIDER_ROTATION as usize] = collider.rotation.x;
        words[COLLIDER_ROTATION as usize + 1] = collider.rotation.y;
        words[COLLIDER_ROTATION as usize + 2] = collider.rotation.z;
        words[COLLIDER_ROTATION as usize + 3] = collider.rotation.w;
        out.extend_from_slice(&words);
    }
}

/// A finite non-negative scalar (`0` otherwise).
fn finite_non_negative(value: f32) -> f32 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        0.0
    }
}

/// A unit normal, or `+Y` for a degenerate/non-finite input.
///
/// Mirrors the kernel's `unit_or`: the squared length must clear
/// [`MIN_JITTER_LEN2`], and a normalization that comes out zero (a squared
/// length that overflowed to infinity) falls back too.
fn unit_or_y(value: Vec3) -> Vec3 {
    let finite = finite_vec3(value, Vec3::ZERO);
    let length2 = finite.length_squared();
    if length2 > MIN_JITTER_LEN2 {
        let unit = finite / length2.sqrt();
        if unit.length_squared() > 0.0 {
            return unit;
        }
    }
    Vec3::Y
}

/// A unit rotation, or the identity for a degenerate/non-finite input.
fn sanitized_rotation(value: Quat) -> Quat {
    let finite = Quat::from_xyzw(value.x, value.y, value.z, value.w);
    let length2 = finite.length_squared();
    if length2.is_finite() && length2 > 0.0 {
        let unit = finite.normalize();
        if unit.is_finite() && unit.length_squared() > 0.0 {
            return unit;
        }
    }
    Quat::IDENTITY
}

/// Bounded collider work of one recorded frame.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ParticleColliderStats {
    /// Colliders in the set (uploaded by the next recording).
    pub colliders: u32,
    /// Colliders the budget dropped.
    pub dropped: u32,
    /// Packed payload one recording uploads: `COLLIDER_WORDS · 4` bytes per
    /// collider, `0` for an empty set.
    pub upload_bytes: u64,
    /// Upper bound of analytic tests of one simulate step over a full list:
    /// the list capacity times the collider count. The kernel tests once per
    /// live source particle, so the measured count never exceeds it.
    pub query_budget: u64,
}

/// At most [`MAX_COLLIDERS`] analytic colliders plus the count of the ones the
/// budget dropped.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParticleColliders {
    colliders: Vec<ParticleCollider>,
    dropped: u32,
}

impl ParticleColliders {
    /// An empty set.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Budget of colliders one frame can hold.
    #[must_use]
    pub fn capacity() -> usize {
        MAX_COLLIDERS as usize
    }

    /// Adds `collider` when the budget allows it; returns `false` (and counts
    /// a drop) when the set is full.
    pub fn push(&mut self, collider: ParticleCollider) -> bool {
        if self.colliders.len() >= MAX_COLLIDERS as usize {
            self.dropped = self.dropped.saturating_add(1);
            return false;
        }
        self.colliders.push(collider.sanitized());
        true
    }

    /// Adds every collider of `iter` until the budget is full, then counts
    /// `dropped` colliders the producer already left out (an unsupported
    /// shape or its own cap): the one bulk fill of a frame's set.
    pub fn extend_with_dropped(
        &mut self,
        iter: impl IntoIterator<Item = ParticleCollider>,
        dropped: u32,
    ) {
        for collider in iter {
            self.push(collider);
        }
        self.dropped = self.dropped.saturating_add(dropped);
    }

    /// Number of colliders in the set.
    #[must_use]
    pub fn len(&self) -> usize {
        self.colliders.len()
    }

    /// Whether the set is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.colliders.is_empty()
    }

    /// Bytes one recording uploads: the packed words of the active colliders
    /// (never more than `MAX_COLLIDERS · COLLIDER_WORDS · 4`, `0` when empty).
    #[must_use]
    pub fn upload_bytes(&self) -> u64 {
        self.colliders.len() as u64 * COLLIDER_WORDS as u64 * WORD_BYTES
    }

    /// Upper bound of analytic particle-collider tests one simulate step runs
    /// over a list of at most `particles` live particles.
    #[must_use]
    pub fn query_budget(&self, particles: u32) -> u64 {
        particles as u64 * self.colliders.len() as u64
    }

    /// The bounded work of one frame: colliders uploaded, budget drops,
    /// uploaded bytes and the worst-case query count over a `capacity` list.
    #[must_use]
    pub fn stats(&self, capacity: u32) -> ParticleColliderStats {
        ParticleColliderStats {
            colliders: self.colliders.len() as u32,
            dropped: self.dropped,
            upload_bytes: self.upload_bytes(),
            query_budget: self.query_budget(capacity),
        }
    }

    /// The packed words of the set: [`COLLIDER_WORDS`] `f32`s per collider,
    /// laid out as center + radius, extent + kind, rotation.
    #[must_use]
    pub fn words(&self) -> Vec<f32> {
        let mut out = Vec::with_capacity(self.colliders.len() * COLLIDER_WORDS as usize);
        for collider in &self.colliders {
            collider.pack(&mut out);
        }
        out
    }
}

impl<'a> IntoIterator for &'a ParticleColliders {
    type Item = &'a ParticleCollider;
    type IntoIter = std::slice::Iter<'a, ParticleCollider>;

    fn into_iter(self) -> Self::IntoIter {
        self.colliders.iter()
    }
}
