// qual:allow(srp, file_length=678) reason: "one reference: the record mirror, the spawn hash, the field math, the bitonic network and the collision response of the GPU kernels"
// qual:allow(srp, max_independent_clusters=4) reason: "the field math, the bounce and the facing normal are independent helpers of one reference"
//! Deterministic CPU reference of the particle simulation.
//!
//! A plain Rust mirror of the shader arithmetic with the same shared constants
//! ([`ornis_gpu_abi::particles`]): the spawn hash, the semi-implicit Euler
//! step and the bitonic network. The GPU parity test runs the same frame
//! sequence on both sides and compares the records after sorting by birth id,
//! so a divergence in either implementation fails the gate.
//!
//! Depth collision is GPU-only (the reference has no depth buffer); [`collide`]
//! mirrors its response math for a known surface depth and normal. Analytic
//! physics colliders are mirrored fully ([`collider_contact`],
//! [`collide_bodies`]) because their world-space test needs no depth buffer.

use glam::Vec3;
use glam::Vec4;
use ornis_gpu_abi::particles::COLLISION_BOUNCE;
use ornis_gpu_abi::particles::COLLISION_KILL;
use ornis_gpu_abi::particles::COLLISION_NONE;
use ornis_gpu_abi::particles::FLIPBOOK_ONCE;
use ornis_gpu_abi::particles::HASH_MANTISSA_SHIFT;
use ornis_gpu_abi::particles::HASH_MUL_A;
use ornis_gpu_abi::particles::HASH_MUL_B;
use ornis_gpu_abi::particles::HASH_SHIFT_A;
use ornis_gpu_abi::particles::HASH_SHIFT_B;
use ornis_gpu_abi::particles::HASH_SHIFT_C;
use ornis_gpu_abi::particles::MAX_BOUNCE_CORRECTION;
use ornis_gpu_abi::particles::MIN_FIELD_DISTANCE2;
use ornis_gpu_abi::particles::MIN_JITTER_LEN2;
use ornis_gpu_abi::particles::MIN_NORMAL_LEN2;
use ornis_gpu_abi::particles::SENTINEL_KEY;
use ornis_gpu_abi::particles::STREAM_ANGLE;
use ornis_gpu_abi::particles::STREAM_ANGULAR_SPEED;
use ornis_gpu_abi::particles::STREAM_FLIPBOOK;
use ornis_gpu_abi::particles::STREAM_GOLDEN;
use ornis_gpu_abi::particles::STREAM_LIFETIME;
use ornis_gpu_abi::particles::STREAM_SHAPE_X;
use ornis_gpu_abi::particles::STREAM_SHAPE_Y;
use ornis_gpu_abi::particles::STREAM_SHAPE_Z;
use ornis_gpu_abi::particles::STREAM_SPEED;
use ornis_gpu_abi::particles::STREAMS_PER_BIRTH;
use ornis_gpu_abi::particles::TAU;
use ornis_gpu_abi::particles::UNIT_SCALE;

use crate::particles::EmitterRuntime;
use crate::particles::ParticleCollider;
use crate::particles::ParticleColliderShape;
use crate::particles::ParticleColliders;
use crate::particles::ParticleCollision;

use crate::particles::ParticleEmitter;
use crate::particles::ParticleField;
use crate::particles::ParticleSettings;

/// Flipbook playback state of one reference particle (the host mirror of the
/// shader record's flipbook words).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flipbook {
    /// Current frame index.
    pub frame: f32,
    /// Playback rate, frames per second.
    pub rate: f32,
    /// Frames in the atlas.
    pub count: f32,
    /// Mode: `FLIPBOOK_LOOP` or `FLIPBOOK_ONCE`.
    pub mode: f32,
    /// Atlas grid columns.
    pub columns: f32,
    /// Atlas grid rows.
    pub rows: f32,
}

impl Flipbook {
    /// The plain whole-texture frame: one cell, one frame.
    pub const NONE: Self = Self {
        frame: 0.0,
        rate: 0.0,
        count: 1.0,
        mode: ornis_gpu_abi::particles::FLIPBOOK_LOOP,
        columns: 1.0,
        rows: 1.0,
    };

    /// The playback state at `age`, mirroring the kernel's `Flipbook::at`.
    pub fn at(self, age: f32, birth: u32) -> Self {
        if self.count <= 1.0 {
            return self;
        }
        Self {
            frame: flipbook_frame(age, self.rate, self.count, self.mode, flipbook_phase(birth)),
            ..self
        }
    }
}

/// The frame index of a flipbook at `age`, in `[0, count)`: the host mirror of
/// the kernel's selection.
///
/// The cursor is `age · rate + phase` in frames; `once` clamps on the last
/// frame, the loop wraps through the fractional part. `count <= 1` is always
/// frame `0`.
pub fn flipbook_frame(age: f32, rate: f32, count: f32, mode: f32, phase: f32) -> f32 {
    if count <= 1.0 {
        return 0.0;
    }
    let cursor = age * rate + phase;
    if mode == FLIPBOOK_ONCE {
        return cursor.floor().min(count - 1.0);
    }
    let local = (cursor / count).fract() * count;
    local.floor().min(count - 1.0)
}

/// Random start phase of `birth`, in `[0, 1)`, mirroring the kernel.
pub fn flipbook_phase(birth: u32) -> f32 {
    hash_unit(birth, STREAM_FLIPBOOK)
}

/// One particle of the reference list (the host mirror of the shader record).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SimParticle {
    /// World-space position.
    pub position: Vec3,
    /// World-space velocity.
    pub velocity: Vec3,
    /// Age in seconds.
    pub age: f32,
    /// Lifetime in seconds.
    pub lifetime: f32,
    /// Billboard size at birth.
    pub size_start: f32,
    /// Billboard size at death.
    pub size_end: f32,
    /// Linear RGBA at birth.
    pub color_start: Vec4,
    /// Linear RGBA at death.
    pub color_end: Vec4,
    /// Birth id.
    pub birth: u32,
    /// Negated view depth.
    pub key: f32,
    /// `1` for alpha blending, `0` for additive.
    pub blend: f32,
    /// Draw style: `0` billboard, `1` mesh.
    pub style: f32,
    /// Rotation around the view axis, in radians.
    pub angle: f32,
    /// Rotation speed, in radians per second.
    pub angular_speed: f32,
    /// Flipbook playback state of the sprite atlas.
    pub flipbook: Flipbook,
    /// View forward axis the key is measured along; [`collide`] mirrors the
    /// kernel's response relative to it.
    pub forward: Vec3,
}

impl SimParticle {
    /// The padding record of the sort: greatest key, never drawn.
    pub fn sentinel() -> Self {
        Self {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            age: 0.0,
            lifetime: 0.0,
            size_start: 0.0,
            size_end: 0.0,
            color_start: Vec4::ZERO,
            color_end: Vec4::ZERO,
            birth: u32::MAX,
            key: SENTINEL_KEY,
            blend: 0.0,
            style: 0.0,
            angle: 0.0,
            angular_speed: 0.0,
            flipbook: Flipbook::NONE,
            forward: Vec3::ZERO,
        }
    }

    /// Age fraction in `[0, 1]`.
    pub fn age_fraction(&self) -> f32 {
        if self.lifetime > 0.0 {
            (self.age / self.lifetime).clamp(0.0, 1.0)
        } else {
            1.0
        }
    }

    /// Billboard size at the current age (the draw's interpolation).
    pub fn size(&self) -> f32 {
        mix(self.size_start, self.size_end, self.age_fraction())
    }

    /// Linear RGBA at the current age (the draw's interpolation).
    pub fn color(&self) -> Vec4 {
        let fraction = self.age_fraction();
        Vec4::new(
            mix(self.color_start.x, self.color_end.x, fraction),
            mix(self.color_start.y, self.color_end.y, fraction),
            mix(self.color_start.z, self.color_end.z, fraction),
            mix(self.color_start.w, self.color_end.w, fraction),
        )
    }
}

/// The hash finalizer of the spawn RNG (shared constants with the shader).
pub fn hash_u32(value: u32) -> u32 {
    let mut x = value;
    x ^= x >> HASH_SHIFT_A;
    x = x.wrapping_mul(HASH_MUL_A);
    x ^= x >> HASH_SHIFT_B;
    x = x.wrapping_mul(HASH_MUL_B);
    x ^= x >> HASH_SHIFT_C;
    x
}

/// Uniform in `[0, 1)` of `stream` for `seed`.
pub fn hash_unit(seed: u32, stream: u32) -> f32 {
    let stream_hash = hash_u32(stream.wrapping_add(STREAM_GOLDEN));
    let hash = hash_u32(seed ^ stream_hash);
    (hash >> HASH_MANTISSA_SHIFT) as f32 * UNIT_SCALE
}

/// `mix` of the shader: `start + (end - start) * factor`.
fn mix(start: f32, end: f32, factor: f32) -> f32 {
    start + (end - start) * factor
}

/// Unit vector of `value`, zero for a degenerate input (the shader's
/// `normalize` with the same guard).
fn normalize(value: Vec3) -> Vec3 {
    let length2 = value.x * value.x + value.y * value.y + value.z * value.z;
    if length2 > MIN_JITTER_LEN2 {
        let inverse = 1.0 / length2.sqrt();
        Vec3::new(value.x * inverse, value.y * inverse, value.z * inverse)
    } else {
        Vec3::ZERO
    }
}

/// Dot product in the shader's lane order.
fn dot(a: Vec3, b: Vec3) -> f32 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

/// Unit vector of `value`, or `fallback` when it is degenerate, mirroring the
/// kernel's `unit_or`: the squared length must clear [`MIN_JITTER_LEN2`], and a
/// normalization that comes out zero (an overflowed squared length) falls
/// back too.
fn unit_or(value: Vec3, fallback: Vec3) -> Vec3 {
    let length2 = dot(value, value);
    if length2 > MIN_JITTER_LEN2 {
        let unit = value / length2.sqrt();
        if dot(unit, unit) > 0.0 {
            return unit;
        }
    }
    fallback
}

/// The values a spawn reads, resolved from one emitter.
#[derive(Debug, Clone, Copy)]
pub struct SpawnInput {
    /// Emitter seed.
    pub seed: u32,
    /// World-space origin.
    pub origin: Vec3,
    /// Shape id (`0` point, `1` sphere, `2` box).
    pub shape: u32,
    /// Sphere radius or box half extents.
    pub extent: Vec3,
    /// Central direction.
    pub direction: Vec3,
    /// Cosine of the cone half angle.
    pub spread_cos: f32,
    /// Slowest speed.
    pub speed_min: f32,
    /// Fastest speed.
    pub speed_max: f32,
    /// Shortest lifetime.
    pub lifetime_min: f32,
    /// Longest lifetime.
    pub lifetime_max: f32,
    /// Billboard size at birth.
    pub size_start: f32,
    /// Billboard size at death.
    pub size_end: f32,
    /// Linear RGBA at birth.
    pub color_start: Vec4,
    /// Linear RGBA at death.
    pub color_end: Vec4,
    /// Blend flag (`0` additive, `1` alpha).
    pub blend: f32,
    /// Draw style flag (`0` billboard, `1` mesh).
    pub style: f32,
    /// Slowest rotation speed, radians per second.
    pub angular_speed_min: f32,
    /// Fastest rotation speed, radians per second.
    pub angular_speed_max: f32,
    /// Flipbook playback rate, frames per second.
    pub frame_rate: f32,
    /// Frames in the sprite atlas.
    pub frame_count: f32,
    /// Flipbook mode: loop or once.
    pub frame_mode: f32,
    /// Atlas grid columns.
    pub atlas_columns: f32,
    /// Atlas grid rows.
    pub atlas_rows: f32,
    /// Camera eye.
    pub camera: Vec3,
    /// Camera forward axis.
    pub forward: Vec3,
}

impl SpawnInput {
    /// Resolves the spawn values of `emitter` placed at `origin` looking along
    /// `direction`.
    pub fn new(
        emitter: &ParticleEmitter,
        origin: Vec3,
        direction: Vec3,
        camera: Vec3,
        forward: Vec3,
    ) -> Self {
        let flipbook = emitter.flipbook.sanitized();
        Self {
            seed: emitter.seed,
            origin,
            shape: emitter.shape.kernel_id(),
            extent: emitter.shape_extent,
            direction,
            spread_cos: emitter.spread_cos(),
            speed_min: emitter.speed[0],
            speed_max: emitter.speed[1],
            lifetime_min: emitter.lifetime[0],
            lifetime_max: emitter.lifetime[1],
            size_start: emitter.size[0],
            size_end: emitter.size[1],
            color_start: emitter.color_start,
            color_end: emitter.color_end,
            blend: emitter.blend.alpha_flag(),
            style: emitter.style.kernel_id() as f32,
            angular_speed_min: emitter.angular_speed[0],
            angular_speed_max: emitter.angular_speed[1],
            frame_rate: flipbook.frames_per_second,
            frame_count: flipbook.frame_count as f32,
            frame_mode: flipbook.mode.kernel_id() as f32,
            atlas_columns: flipbook.columns as f32,
            atlas_rows: flipbook.rows as f32,
            camera,
            forward,
        }
    }
}

/// The deterministic spawn of `birth`: the same record the GPU computes.
pub fn spawn(input: &SpawnInput, birth: u32) -> SimParticle {
    let stream = birth.wrapping_mul(STREAMS_PER_BIRTH);
    let u0 = hash_unit(input.seed, stream);
    let u1 = hash_unit(input.seed, stream.wrapping_add(1));
    let u2 = hash_unit(input.seed, stream.wrapping_add(2));
    let u3 = hash_unit(input.seed, stream.wrapping_add(STREAM_SHAPE_X));
    let u4 = hash_unit(input.seed, stream.wrapping_add(STREAM_SHAPE_Y));
    let u5 = hash_unit(input.seed, stream.wrapping_add(STREAM_SHAPE_Z));
    let u6 = hash_unit(input.seed, stream.wrapping_add(STREAM_SPEED));
    let u7 = hash_unit(input.seed, stream.wrapping_add(STREAM_LIFETIME));
    let u8 = hash_unit(input.seed, stream.wrapping_add(STREAM_ANGLE));
    let u9 = hash_unit(input.seed, stream.wrapping_add(STREAM_ANGULAR_SPEED));
    let offset = shape_offset(input.shape, input.extent, [u0, u1, u2, u3, u4, u5]);
    let jitter = Vec3::new(u0 * 2.0 - 1.0, u1 * 2.0 - 1.0, u2 * 2.0 - 1.0);
    let spread = 1.0 - input.spread_cos;
    let direction = normalize(input.direction + jitter * spread);
    let speed = mix(input.speed_min, input.speed_max, u6);
    let lifetime = mix(input.lifetime_min, input.lifetime_max, u7);
    let velocity = direction * speed;
    let position = input.origin + offset;
    // A zero angular-speed range spawns the unrotated frame (the initial
    // phase only matters when the particle turns), mirroring the kernel.
    let angle = if input.angular_speed_max > 0.0 {
        u8 * TAU
    } else {
        0.0
    };
    SimParticle {
        position,
        velocity,
        age: 0.0,
        lifetime,
        size_start: input.size_start,
        size_end: input.size_end,
        color_start: input.color_start,
        color_end: input.color_end,
        birth,
        key: -dot(position - input.camera, input.forward),
        blend: input.blend,
        style: input.style,
        angle,
        angular_speed: mix(input.angular_speed_min, input.angular_speed_max, u9),
        // Age 0 and a phase in `[0, 1)` select frame 0, like the kernel.
        flipbook: Flipbook {
            frame: 0.0,
            rate: input.frame_rate,
            count: input.frame_count,
            mode: input.frame_mode,
            columns: input.atlas_columns,
            rows: input.atlas_rows,
        },
        forward: input.forward,
    }
}

/// Offset inside the emitter shape (the shader's `shape_offset`).
fn shape_offset(shape: u32, extent: Vec3, u: [f32; 6]) -> Vec3 {
    if shape == 1 {
        let jitter = Vec3::new(u[0] * 2.0 - 1.0, u[1] * 2.0 - 1.0, u[2] * 2.0 - 1.0);
        normalize(jitter) * (extent.x * u[3])
    } else if shape == 2 {
        Vec3::new(
            (u[3] * 2.0 - 1.0) * extent.x,
            (u[4] * 2.0 - 1.0) * extent.y,
            (u[5] * 2.0 - 1.0) * extent.z,
        )
    } else {
        Vec3::ZERO
    }
}

/// The environment of one reference step.
#[derive(Debug, Clone, Copy)]
pub struct StepEnv {
    /// Frame delta.
    pub dt: f32,
    /// Gravity acceleration.
    pub gravity: Vec3,
    /// Wind acceleration.
    pub wind: Vec3,
    /// Linear drag.
    pub drag: f32,
    /// Force field evaluated at the particle position.
    pub field: ParticleField,
    /// Camera eye.
    pub camera: Vec3,
    /// Camera forward axis.
    pub forward: Vec3,
}

impl StepEnv {
    /// Environment of `settings` at the view.
    pub fn new(settings: ParticleSettings, camera: Vec3, forward: Vec3) -> Self {
        Self {
            dt: settings.dt,
            gravity: settings.gravity,
            wind: settings.wind,
            drag: settings.drag,
            field: settings.field,
            camera,
            forward,
        }
    }
}

/// Acceleration of `field` at `position`: the simulate kernel's field math.
///
/// [`ParticleField::None`] adds nothing; an attractor pulls toward its centre
/// with `strength / (1 + d²/radius²)` and turbulence swirls with three
/// phase-shifted sines damped by `1 / (1 + d²·frequency²)`.
pub fn field_acceleration(position: Vec3, field: ParticleField) -> Vec3 {
    match field.sanitized() {
        ParticleField::None => Vec3::ZERO,
        ParticleField::Attractor {
            center,
            strength,
            radius,
        } => attractor(position, center, strength, radius),
        ParticleField::Turbulence {
            center,
            strength,
            frequency,
            phase,
        } => turbulence(position, center, strength, frequency, phase),
    }
}

/// Attractor pull, mirroring the kernel's `attractor` helper: zero inside
/// [`MIN_FIELD_DISTANCE2`].
fn attractor(position: Vec3, center: Vec3, strength: f32, radius: f32) -> Vec3 {
    let offset = center - position;
    let distance2 = dot(offset, offset);
    if distance2 <= MIN_FIELD_DISTANCE2 {
        return Vec3::ZERO;
    }
    let radius2 = radius * radius;
    let falloff = 1.0 / (1.0 + distance2 / radius2);
    let inverse = 1.0 / distance2.sqrt();
    offset * (strength * falloff * inverse)
}

/// Turbulence swirl, mirroring the kernel's `turbulence` helper.
fn turbulence(position: Vec3, center: Vec3, strength: f32, frequency: f32, phase: f32) -> Vec3 {
    let offset = position - center;
    let distance2 = dot(offset, offset);
    let falloff = 1.0 / (1.0 + distance2 * frequency * frequency);
    let swirl = Vec3::new(
        (offset.y * frequency + phase).sin(),
        (offset.z * frequency + phase).sin(),
        (offset.x * frequency + phase).sin(),
    );
    swirl * (strength * falloff)
}

/// One semi-implicit Euler step, mirroring the simulate kernel.
pub fn integrate(particle: &mut SimParticle, env: &StepEnv) {
    let accel = env.gravity + env.wind + field_acceleration(particle.position, env.field);
    let vx = particle.velocity.x + (accel.x - particle.velocity.x * env.drag) * env.dt;
    let vy = particle.velocity.y + (accel.y - particle.velocity.y * env.drag) * env.dt;
    let vz = particle.velocity.z + (accel.z - particle.velocity.z * env.drag) * env.dt;
    particle.velocity = Vec3::new(vx, vy, vz);
    particle.position += particle.velocity * env.dt;
    particle.age += env.dt;
    particle.angle = wrap_angle(particle.angle + particle.angular_speed * env.dt);
    particle.flipbook = particle.flipbook.at(particle.age, particle.birth);
    particle.forward = env.forward;
    particle.key = -dot(particle.position - env.camera, env.forward);
}

/// Wraps `angle` into `[0, 2π)` through the fractional part (the kernel's
/// wrap): the rotation advances without bound otherwise.
fn wrap_angle(angle: f32) -> f32 {
    let turns = angle / TAU;
    (turns - turns.floor()) * TAU
}

/// Applies the kernel's collision response to `particle` against a surface at
/// `surface_depth` (a positive view depth) with `surface_normal`.
///
/// The depth read and the surface reconstruction need the frame's depth
/// buffer, which the CPU reference does not have: [`simulate`] stays
/// depth-free, and this mirrors only the response math given the surface. The
/// normal is the geometric normal of the surface, oriented toward the camera
/// (the visible side); a degenerate one falls back to the backward view axis,
/// like the kernel. [`ParticleCollision::None`] leaves the particle untouched;
/// [`Kill`] makes the survivor check drop it;
/// [`Bounce`](ParticleCollision::Bounce) pushes it out along the normal and
/// reflects its velocity.
///
/// [`Kill`]: ParticleCollision::Kill
pub fn collide(
    particle: &mut SimParticle,
    surface_depth: f32,
    surface_normal: Vec3,
    collision: ParticleCollision,
) {
    let depth = -particle.key;
    if depth <= surface_depth {
        return;
    }
    match collision.sanitized() {
        ParticleCollision::None => {}
        ParticleCollision::Kill => particle.lifetime = particle.age,
        ParticleCollision::Bounce {
            restitution,
            friction,
        } => bounce(
            particle,
            surface_depth,
            surface_normal,
            restitution,
            friction,
        ),
    }
}

/// Unit normal facing the camera, or the backward view axis when `normal` is
/// degenerate.
fn facing_normal(normal: Vec3, forward: Vec3) -> Vec3 {
    let length2 = normal.x * normal.x + normal.y * normal.y + normal.z * normal.z;
    if length2 <= MIN_NORMAL_LEN2 {
        return -forward;
    }
    let inverse = 1.0 / length2.sqrt();
    let unit = normal * inverse;
    if dot(unit, forward) > 0.0 {
        -unit
    } else {
        unit
    }
}

/// Bounce response: push the particle out along the surface normal by the
/// penetration projected on it (capped at [`MAX_BOUNCE_CORRECTION`]), reflect
/// its incoming normal speed by `restitution` and damp its tangential speed by
/// `friction`.
fn bounce(
    particle: &mut SimParticle,
    surface_depth: f32,
    surface_normal: Vec3,
    restitution: f32,
    friction: f32,
) {
    let forward = particle.forward;
    let depth = -particle.key;
    let normal = facing_normal(surface_normal, forward);
    // The particle and the surface point lie on one view ray, so the depth
    // excess is the normal separation projected through `cos`.
    let cos = dot(forward, normal);
    let signed = (depth - surface_depth) * cos;
    let penetration = if signed < 0.0 { -signed } else { 0.0 };
    let correction = penetration.min(MAX_BOUNCE_CORRECTION);
    particle.position += normal * correction;
    let along = dot(particle.velocity, normal);
    // Only the velocity into the surface reflects.
    let push = if along < 0.0 { along } else { 0.0 };
    let tangent = particle.velocity - normal * along;
    particle.velocity = tangent * (1.0 - friction) - normal * (push * restitution);
    particle.key -= cos * correction;
}

/// One contact of the particle sphere against an analytic collider (the host
/// mirror of the kernel's `Contact`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColliderContact {
    /// Whether the particle touches the collider.
    pub hit: bool,
    /// Outward unit normal of the contact.
    pub normal: Vec3,
    /// Overlap along the normal.
    pub penetration: f32,
}

/// A miss.
const NO_COLLIDER_CONTACT: ColliderContact = ColliderContact {
    hit: false,
    normal: Vec3::ZERO,
    penetration: 0.0,
};

impl ColliderContact {
    /// A contact of `normal` with `penetration`.
    fn hit(normal: Vec3, penetration: f32) -> Self {
        Self {
            hit: true,
            normal,
            penetration,
        }
    }
}

/// Contact of the sphere `(position, radius)` against `collider`: the host
/// mirror of the kernel's narrowphase (sphere, oriented box, half-space).
pub fn collider_contact(
    collider: &ParticleCollider,
    position: Vec3,
    radius: f32,
) -> ColliderContact {
    match collider.shape {
        ParticleColliderShape::Sphere { radius: sphere } => {
            let offset = position - collider.position;
            let distance2 = dot(offset, offset);
            let sum = sphere + radius;
            if distance2 < sum * sum {
                let distance = distance2.sqrt();
                ColliderContact::hit(unit_or(offset, Vec3::Y), sum - distance)
            } else {
                NO_COLLIDER_CONTACT
            }
        }
        ParticleColliderShape::Box { half_extents } => {
            box_contact(collider, half_extents, position, radius)
        }
        ParticleColliderShape::Plane { normal } => {
            // The kernel coerces the stored normal to a unit vector at the
            // contact (a defensive renormalization of host-sanitized data).
            let normal = unit_or(normal, Vec3::Y);
            let signed = dot(position - collider.position, normal);
            if signed < radius {
                ColliderContact::hit(normal, radius - signed)
            } else {
                NO_COLLIDER_CONTACT
            }
        }
    }
}

/// Box narrowphase of [`collider_contact`]: outside the closest point gives
/// the normal and separation; inside, the nearest face is the exit.
fn box_contact(
    collider: &ParticleCollider,
    half_extents: Vec3,
    position: Vec3,
    radius: f32,
) -> ColliderContact {
    let local = collider.rotation.inverse() * (position - collider.position);
    let closest = local.clamp(-half_extents, half_extents);
    let delta = local - closest;
    let distance2 = delta.length_squared();
    if distance2 > 0.0 {
        let distance = distance2.sqrt();
        if distance < radius {
            return ColliderContact::hit(collider.rotation * (delta / distance), radius - distance);
        }
        return NO_COLLIDER_CONTACT;
    }
    let gaps = half_extents - local.abs();
    // The kernel's sequential nearest-face walk, in the same order: a NaN gap
    // fails every strict comparison and keeps the starting axis 0 on both
    // sides (the contact then carries the NaN through, exactly like the GPU).
    let mut depth = gaps.x;
    let mut axis = 0;
    if gaps.y < depth {
        depth = gaps.y;
        axis = 1;
    }
    if gaps.z < depth {
        depth = gaps.z;
        axis = 2;
    }
    let sign = if axis == 0 {
        face_sign(local.x)
    } else if axis == 1 {
        face_sign(local.y)
    } else {
        face_sign(local.z)
    };
    let mut normal_local = Vec3::ZERO;
    match axis {
        0 => normal_local.x = sign,
        1 => normal_local.y = sign,
        _ => normal_local.z = sign,
    }
    ColliderContact::hit(collider.rotation * normal_local, depth + radius)
}

/// Outward sign of a face at `value`: `+1` on the positive side and on zero
/// (the kernel's `if value < 0.0`, which keeps `-0.0` positive).
fn face_sign(value: f32) -> f32 {
    if value < 0.0 { -1.0 } else { 1.0 }
}

/// Applies the frame's collision response against every active collider and
/// returns the number of collider tests run (the CPU query counter of this
/// call).
///
/// Mirrors the kernel's `collide_bodies`: one pass in set order, the particle
/// sphere is the billboard half extent ([`SimParticle::size`], the quad's half
/// size, so it matches the visible disc), and a bounce pushes it out along the
/// contact normal but reflects the velocity only when it moves into the
/// contact. An outward normal velocity is left untouched, so a depth bounce
/// off the same body is not cancelled. [`ParticleCollision`]
/// [`Kill`](ParticleCollision::Kill) makes the survivor check drop it.
///
/// The query count is per call: the GPU counter word accumulates one recording
/// and is zeroed by its clear dispatch, so a frame that records more than once
/// ends with the last recording's total.
pub fn collide_bodies(
    particle: &mut SimParticle,
    colliders: &ParticleColliders,
    collision: ParticleCollision,
) -> u32 {
    let (mode, restitution, friction) = collision.lanes();
    if mode == COLLISION_NONE as f32 || colliders.is_empty() {
        return 0;
    }
    let radius = particle.size();
    let mut tests = 0;
    for collider in colliders {
        tests += 1;
        let contact = collider_contact(collider, particle.position, radius);
        if !contact.hit {
            continue;
        }
        if mode == COLLISION_KILL as f32 {
            particle.lifetime = particle.age;
        }
        if mode == COLLISION_BOUNCE as f32 {
            let correction = contact.penetration.min(MAX_BOUNCE_CORRECTION);
            particle.position += contact.normal * correction;
            let along = dot(particle.velocity, contact.normal);
            if along < 0.0 {
                let tangent = particle.velocity - contact.normal * along;
                particle.velocity =
                    tangent * (1.0 - friction) - contact.normal * (along * restitution);
            }
            // The kernel recomputes the key exactly from the pushed position
            // (it has the camera); this reference tracks the same delta with
            // the forward axis only, which is the same value up to rounding.
            particle.key -= dot(contact.normal, particle.forward) * correction;
        }
    }
    tests
}

/// Runs `frames` frames of one emitter on the CPU and returns the live list.
///
/// The list is capped at `capacity` (the GPU list size) by slot, exactly like
/// the kernels: the survivors keep the first slots and a spawn is admitted
/// only when `survivors + spawn index` is inside the list. Past saturation the
/// kept set is therefore the deterministic prefix in (survivor, birth) order,
/// not an arbitrary subset of whichever reservations won an atomic race. The
/// birth ids keep advancing past the cap, exactly as the GPU reservation does.
/// It is depth-free (the reference has no depth buffer): [`collide`] mirrors
/// the collision response for a known surface depth and normal.
// qual:allow(srp, max_parameters=8) reason: "the reference takes the emitter and its placement, the frame settings and the view, then the list bounds: one argument per input the GPU reads from uniforms"
#[allow(clippy::too_many_arguments)]
pub fn simulate(
    emitter: &ParticleEmitter,
    origin: Vec3,
    direction: Vec3,
    settings: ParticleSettings,
    camera: Vec3,
    forward: Vec3,
    capacity: u32,
    frames: u32,
) -> Vec<SimParticle> {
    simulate_with_colliders(
        emitter,
        origin,
        direction,
        settings,
        camera,
        forward,
        capacity,
        frames,
        &ParticleColliders::new(),
    )
}

/// [`simulate`] with the frame's analytic colliders applied to every step
/// (the kernel's body collision; the reference has no depth buffer).
// qual:allow(srp, max_parameters=9) reason: "the reference takes the emitter and its placement, the frame settings and the view, the list bounds and the collider set"
#[allow(clippy::too_many_arguments)]
pub fn simulate_with_colliders(
    emitter: &ParticleEmitter,
    origin: Vec3,
    direction: Vec3,
    settings: ParticleSettings,
    camera: Vec3,
    forward: Vec3,
    capacity: u32,
    frames: u32,
    colliders: &ParticleColliders,
) -> Vec<SimParticle> {
    let emitter = emitter.sanitized();
    let settings = settings.sanitized();
    let spawn_input = SpawnInput::new(&emitter, origin, direction, camera, forward);
    let env = StepEnv::new(settings, camera, forward);
    let mut runtime = EmitterRuntime::default();
    let mut list: Vec<SimParticle> = Vec::new();
    for _ in 0..frames {
        let mut next: Vec<SimParticle> = Vec::with_capacity(list.len());
        for particle in &list {
            let mut stepped = *particle;
            integrate(&mut stepped, &env);
            collide_bodies(&mut stepped, colliders, settings.collision);
            if stepped.age < stepped.lifetime {
                next.push(stepped);
            }
        }
        let batch = runtime.advance(&emitter, settings.dt);
        let base = next.len() as u32;
        for index in 0..batch.count {
            // Slot `base + index`, the GPU's `base + offset + id` for one
            // emitter: a spawn past the capacity is dropped by slot, never
            // by "the list is full of new spawns".
            if index < capacity.saturating_sub(base) {
                next.push(spawn(&spawn_input, batch.first_birth.wrapping_add(index)));
            }
        }
        list = next;
    }
    list
}

/// Bitonic reference: sorts `list` far-to-near (ascending key) with the
/// sentinel padding the GPU kernel uses, then drops the padding.
// qual:test_helper
// qual:allow(complexity, max_nesting_depth=5) reason: "the bitonic network is three index loops around the compare-exchange"
pub fn sort_far_to_near(list: &mut Vec<SimParticle>) {
    let count = list.len();
    let padded = count.next_power_of_two().max(2);
    list.resize(padded, SimParticle::sentinel());
    let mut k = 2;
    while k <= padded {
        let mut j = k / 2;
        while j >= 1 {
            let mut i = 0;
            while i < padded {
                let partner = i ^ j;
                if partner > i {
                    let ascending = (i & k) == 0;
                    let exchange = if ascending {
                        list[i].key > list[partner].key
                    } else {
                        list[i].key < list[partner].key
                    };
                    if exchange {
                        list.swap(i, partner);
                    }
                }
                i += 1;
            }
            j /= 2;
        }
        k *= 2;
    }
    list.truncate(count);
}

/// Soft-particle fade of a sprite at `particle_depth` against a surface at
/// `surface_depth` (both positive view depths), over `soft` world units.
pub fn soft_fade(particle_depth: f32, surface_depth: f32, soft: f32) -> f32 {
    if soft > 0.0 {
        ((surface_depth - particle_depth) / soft).clamp(0.0, 1.0)
    } else if surface_depth > particle_depth {
        1.0
    } else {
        0.0
    }
}
