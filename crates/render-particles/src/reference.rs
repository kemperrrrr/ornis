// qual:allow(srp, file_length=745) reason: "one reference: the record mirror, the spawn hash, the field math, the bitonic network and the collision response of the GPU kernels"
// qual:allow(srp, max_independent_clusters=4) reason: "the field math, the bounce, the facing normal and the trail ring are independent helpers of one reference"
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
use ornis_gpu_abi::particles::FLIPBOOK_ONCE;
use ornis_gpu_abi::particles::HASH_MANTISSA_SHIFT;
use ornis_gpu_abi::particles::HASH_MUL_A;
use ornis_gpu_abi::particles::HASH_MUL_B;
use ornis_gpu_abi::particles::HASH_SHIFT_A;
use ornis_gpu_abi::particles::HASH_SHIFT_B;
use ornis_gpu_abi::particles::HASH_SHIFT_C;
use ornis_gpu_abi::particles::MAX_TRAIL_POINTS;
use ornis_gpu_abi::particles::MIN_FIELD_DISTANCE2;
use ornis_gpu_abi::particles::MIN_JITTER_LEN2;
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
use ornis_gpu_abi::particles::TRAIL_WORDS;
use ornis_gpu_abi::particles::TRAIL_WORDS_PER_POINT;
use ornis_gpu_abi::particles::UNIT_SCALE;

use crate::{
    EmitterRuntime, LookCurve, ParticleColliders, ParticleCollision, ParticleCurveKey,
    ParticleEmitter, ParticleField, ParticleSettings,
};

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
    /// Interior keys of the size/colour curve.
    pub curve: LookCurve,
    /// Trail length in history points (`0` keeps the point sprite).
    pub trail_length: u32,
    /// Valid history entries, at most [`Self::trail_length`].
    pub trail_count: u32,
    /// Ring index of the newest history entry.
    pub trail_head: u32,
    /// History ring of `(x, y, z, age)` entries.
    pub trail: [f32; TRAIL_WORDS as usize],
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
            curve: LookCurve::NONE,
            trail_length: 0,
            trail_count: 0,
            trail_head: 0,
            trail: [0.0; TRAIL_WORDS as usize],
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

    /// Billboard size and linear RGBA at the current age: the draw's curve
    /// evaluation, mirrored from the kernel's `Particle::look`.
    pub fn look(&self) -> (f32, Vec4) {
        evaluate_look(
            self.age_fraction(),
            (self.size_start, self.size_end),
            (self.color_start, self.color_end),
            self.curve.keys(),
        )
    }

    /// Billboard size at the current age.
    pub fn size(&self) -> f32 {
        self.look().0
    }

    /// Linear RGBA at the current age.
    pub fn color(&self) -> Vec4 {
        self.look().1
    }
}

/// Size and linear RGBA at age fraction `t`: the host mirror of the shader's
/// curve evaluation.
///
/// `size` and `color` are the `(start, end)` endpoint pairs at times `0`/`1`.
/// The profile is piecewise linear through them and `keys` (ordered by time),
/// held constant outside the outer keys. With no keys the arithmetic is the
/// plain endpoint mix `start + (end - start) · t`, so a default emitter is
/// unchanged.
#[must_use]
pub fn evaluate_look(
    t: f32,
    size: (f32, f32),
    color: (Vec4, Vec4),
    keys: &[ParticleCurveKey],
) -> (f32, Vec4) {
    let (size_start, size_end) = size;
    let (color_start, color_end) = color;
    let mut time = 0.0;
    let mut size = size_start;
    let mut color = color_start;
    let mut index = 0;
    while index < keys.len() {
        let key = keys[index];
        if t <= key.time {
            let span = key.time - time;
            let local = if span > 0.0 {
                ((t - time) / span).clamp(0.0, 1.0)
            } else {
                1.0
            };
            size = mix(size, key.size, local);
            color = Vec4::new(
                mix(color.x, key.color.x, local),
                mix(color.y, key.color.y, local),
                mix(color.z, key.color.z, local),
                mix(color.w, key.color.w, local),
            );
        } else {
            size = key.size;
            color = key.color;
        }
        time = key.time;
        index += 1;
    }
    let tail = 1.0 - time;
    let local = if tail > 0.0 {
        ((t - time) / tail).clamp(0.0, 1.0)
    } else {
        1.0
    };
    (
        mix(size, size_end, local),
        Vec4::new(
            mix(color.x, color_end.x, local),
            mix(color.y, color_end.y, local),
            mix(color.z, color_end.z, local),
            mix(color.w, color_end.w, local),
        ),
    )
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

/// Tag of one event consumed by a sub-emitter: the parent birth, the child
/// owner, the event kind and the parent's age at the event, hashed (the
/// kernel's `event_tag`).
///
/// The age is what keeps the repeated events of one particle distinct: a
/// bounce that survives records a collision every frame, and the child of the
/// previous frame may still be alive. Every input is deterministic, so the
/// tag is too even though the ring order is not.
pub fn sub_emitter_event_tag(parent_birth: u32, child_owner: u32, kind: u32, age: f32) -> u32 {
    hash_u32(
        parent_birth
            ^ child_owner.wrapping_mul(STREAM_GOLDEN)
            ^ kind.wrapping_mul(STREAM_GOLDEN)
            ^ age.to_bits(),
    )
}

/// Birth id of child `index` of a parent event: the event tag offset by the
/// index (the kernel's `spawn_children`).
// qual:test_helper
pub fn sub_emitter_birth(
    parent_birth: u32,
    child_owner: u32,
    kind: u32,
    age: f32,
    index: u32,
) -> u32 {
    sub_emitter_event_tag(parent_birth, child_owner, kind, age).wrapping_add(index)
}

/// Seed of a child spawn: the child emitter's seed mixed with the event tag
/// (the kernel's `spawn_children`), so a child never reuses its parent's
/// randomness and the repeated events of one particle get fresh randomness.
// qual:test_helper
pub fn sub_emitter_seed(
    child_seed: u32,
    parent_birth: u32,
    child_owner: u32,
    kind: u32,
    age: f32,
) -> u32 {
    child_seed ^ sub_emitter_event_tag(parent_birth, child_owner, kind, age)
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
    /// Interior keys of the size/colour curve.
    pub curve: LookCurve,
    /// Trail length in history points (`0` keeps the point sprite).
    pub trail_length: u32,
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
            curve: LookCurve::from_keys(&emitter.curve),
            trail_length: emitter.trail_length.min(MAX_TRAIL_POINTS),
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
        curve: input.curve,
        trail_length: input.trail_length,
        trail_count: if input.trail_length > 0 { 1 } else { 0 },
        trail_head: 0,
        trail: initial_trail(position),
        forward: input.forward,
    }
}

/// The history ring of a spawn: entry 0 is `position` at age 0.
// qual:allow(dry, duplicate) reason: "the host reference mirrors the kernel's ring on purpose: a parity gate must not share the code it checks"
fn initial_trail(position: Vec3) -> [f32; TRAIL_WORDS as usize] {
    let mut trail = [0.0; TRAIL_WORDS as usize];
    trail[0] = position.x;
    trail[1] = position.y;
    trail[2] = position.z;
    trail[3] = 0.0;
    trail
}

/// Pushes the particle's current position and age into its history ring, if
/// it has a trail: the ring wraps at [`MAX_TRAIL_POINTS`] and the count
/// saturates at the trail length, so a long lifetime never grows it.
///
/// [`integrate`] does not call it: the simulate kernel pushes after the
/// collision response, so [`collide`] callers push after it too and the newest
/// entry is the drawn position.
pub fn push_trail(particle: &mut SimParticle) {
    if particle.trail_length == 0 {
        return;
    }
    let position = particle.position;
    let age = particle.age;
    let head = if particle.trail_head + 1 < MAX_TRAIL_POINTS {
        particle.trail_head + 1
    } else {
        0
    };
    particle.trail_head = head;
    let slot = (head * TRAIL_WORDS_PER_POINT) as usize;
    particle.trail[slot] = position.x;
    particle.trail[slot + 1] = position.y;
    particle.trail[slot + 2] = position.z;
    particle.trail[slot + 3] = age;
    if particle.trail_count < particle.trail_length {
        particle.trail_count += 1;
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
    /// Simulation time at the start of the step, in seconds, rounded to
    /// `f32`. The reference loop accumulates the same time in `f64` and
    /// splits the turbulence shift from that sum, mirroring the kernel.
    pub time: f32,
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
            time: 0.0,
            camera,
            forward,
        }
    }
}

/// Acceleration of `field` at `position` for `time = 0`: the shape the
/// kernel evaluates at simulation time zero.
// qual:test_helper
pub fn field_acceleration(position: Vec3, field: ParticleField) -> Vec3 {
    field_acceleration_at(position, field, 0.0)
}

/// Acceleration of `field` at `position` and simulation `time` (seconds
/// since the first step): the simulate kernel's field math.
///
/// [`ParticleField::None`] adds nothing; an attractor pulls toward its centre
/// with `strength / (1 + d²/radius²)` and turbulence curls a gradient-noise
/// potential damped by `1 / (1 + d²·frequency²)`.
pub fn field_acceleration_at(position: Vec3, field: ParticleField, time: f32) -> Vec3 {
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
            octaves,
            evolution,
        } => turbulence(
            position,
            center,
            strength,
            frequency,
            octaves,
            crate::params::EvolutionShift::new(evolution, f64::from(time)),
        ),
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

/// Curl-noise turbulence, mirroring the kernel's `turbulence` helper.
// qual:allow(srp, max_parameters=6) reason: "the field parameters plus the split evolution shift"
#[allow(clippy::too_many_arguments)]
fn turbulence(
    position: Vec3,
    center: Vec3,
    strength: f32,
    frequency: f32,
    octaves: u32,
    shift: crate::params::EvolutionShift,
) -> Vec3 {
    super::reference_curl::turbulence(
        position - center,
        strength,
        frequency,
        octaves,
        shift.fraction,
        shift.cell,
    )
}

/// One semi-implicit Euler step, mirroring the simulate kernel.
///
/// The history ring is not advanced here: push it with [`push_trail`] after
/// the step (and after [`collide`], when one runs), exactly like the kernel
/// does after its collision response.
pub fn integrate(particle: &mut SimParticle, env: &StepEnv) {
    integrate_at(particle, env, f64::from(env.time));
}

/// [`integrate`] at an `f64` simulation time, as the reference loop runs it.
fn integrate_at(particle: &mut SimParticle, env: &StepEnv, time: f64) {
    let force = match env.field.sanitized() {
        ParticleField::Turbulence {
            center,
            strength,
            frequency,
            octaves,
            evolution,
        } => turbulence(
            particle.position,
            center,
            strength,
            frequency,
            octaves,
            crate::params::EvolutionShift::new(evolution, time),
        ),
        _ => field_acceleration_at(particle.position, env.field, env.time),
    };
    let accel = env.gravity + env.wind + force;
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
/// `surface_depth` (a positive view depth) with `surface_normal`, returning
/// whether the particle hit.
///
/// The depth read and the surface reconstruction need the frame's depth
/// buffer, which the CPU reference does not have: [`simulate`] stays
/// depth-free, and this mirrors only the response math given the surface. The
/// normal is the geometric normal of the surface, oriented toward the camera
/// (the visible side); a degenerate one falls back to the backward view axis,
/// like the kernel. [`ParticleCollision::None`] leaves the particle untouched
/// and reports no hit; [`Kill`] makes the survivor check drop it;
/// [`Bounce`](ParticleCollision::Bounce) pushes it out along the normal and
/// reflects its velocity. The hit flag mirrors the kernel's
/// `collision_surface` probe: a particle in front of the surface (or with no
/// collision mode) does not hit.
///
/// [`Kill`]: ParticleCollision::Kill
pub fn collide(
    particle: &mut SimParticle,
    surface_depth: f32,
    surface_normal: Vec3,
    collision: ParticleCollision,
) -> bool {
    let depth = -particle.key;
    if depth <= surface_depth {
        return false;
    }
    match collision.sanitized() {
        ParticleCollision::None => false,
        ParticleCollision::Kill => {
            particle.lifetime = particle.age;
            true
        }
        ParticleCollision::Bounce {
            restitution,
            friction,
        } => {
            super::reference_colliders::bounce(
                particle,
                surface_depth,
                surface_normal,
                restitution,
                friction,
            );
            true
        }
    }
}

/// Kind of a particle event the ring records.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind {
    /// The particle died: its lifetime ran out.
    Death = 0,
    /// The particle hit the scene depth (killed or bounced).
    Collision = 1,
}

/// One event of the ring: the host mirror of the shader entry.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SimEvent {
    /// What happened.
    pub kind: EventKind,
    /// Birth id of the particle.
    pub birth: u32,
    /// Owner id of its emitter (0 for the single-emitter reference).
    pub owner: u32,
    /// World-space position at the event.
    pub position: Vec3,
}

/// Bounded event ring with an honest drop counter: the host mirror of the GPU
/// ring (the write cursor and the dropped count of the counter buffer).
///
/// Every pushed event advances the cursor; past the capacity the event is
/// counted as dropped instead of overwriting an unread one, so
/// `head = kept + dropped` always holds. A ring of capacity `0` records
/// nothing at all (no cursor, no drop), exactly like the shader when the
/// frame has no sub-emitters.
#[derive(Debug, Clone, PartialEq)]
pub struct EventRing {
    capacity: u32,
    /// The write cursor: every produced event, kept or dropped.
    pub head: u32,
    /// The events kept, in push order.
    pub events: Vec<SimEvent>,
    /// The events dropped past the capacity.
    pub dropped: u32,
}

impl EventRing {
    /// An empty ring holding at most `capacity` events.
    pub fn new(capacity: u32) -> Self {
        Self {
            capacity,
            head: 0,
            events: Vec::new(),
            dropped: 0,
        }
    }

    /// Appends `event`, or counts it as dropped when the ring is full.
    ///
    /// A zero-capacity ring is disabled: it records neither the event nor a
    /// drop, mirroring the shader's `ring_capacity > 0` guard.
    pub fn push(&mut self, event: SimEvent) {
        if self.capacity == 0 {
            return;
        }
        if self.head < self.capacity {
            self.events.push(event);
        } else {
            self.dropped += 1;
        }
        self.head = self.head.wrapping_add(1);
    }
}

pub use super::reference_colliders::{
    ColliderContact, collide_bodies, collider_contact, simulate_with_colliders,
};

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
    simulate_events(
        emitter,
        origin,
        direction,
        settings,
        camera,
        forward,
        capacity,
        frames,
        ornis_gpu_abi::particles::EVENT_CAPACITY,
    )
    .0
}

/// [`simulate`] that also mirrors the event accounting: every particle that
/// leaves the list pushes a [`EventKind::Death`] event into a ring of
/// `event_capacity` entries.
///
/// The depth-free reference never collides, so it records no collision
/// events; [`collide`] reports a hit for a caller that mirrors that path. Each
/// event carries the particle's birth id, its position and owner `0` (one
/// emitter).
// qual:allow(srp, max_parameters=9) reason: "simulate's inputs plus the event ring capacity; the ring itself is returned, not passed"
#[allow(clippy::too_many_arguments)]
pub fn simulate_events(
    emitter: &ParticleEmitter,
    origin: Vec3,
    direction: Vec3,
    settings: ParticleSettings,
    camera: Vec3,
    forward: Vec3,
    capacity: u32,
    frames: u32,
    event_capacity: u32,
) -> (Vec<SimParticle>, EventRing) {
    simulate_core(
        emitter,
        origin,
        direction,
        settings,
        camera,
        forward,
        capacity,
        frames,
        &ParticleColliders::new(),
        event_capacity,
    )
}

/// Shared reference loop for [`simulate_with_colliders`] and [`simulate_events`].
// qual:allow(srp, max_parameters=10) reason: "shared reference loop carrying the emitter placement, frame settings, view, capacity, colliders and event ring capacity"
#[allow(clippy::too_many_arguments)]
pub(super) fn simulate_core(
    emitter: &ParticleEmitter,
    origin: Vec3,
    direction: Vec3,
    settings: ParticleSettings,
    camera: Vec3,
    forward: Vec3,
    capacity: u32,
    frames: u32,
    colliders: &ParticleColliders,
    event_capacity: u32,
) -> (Vec<SimParticle>, EventRing) {
    let emitter = emitter.sanitized();
    let settings = settings.sanitized();
    let spawn_input = SpawnInput::new(&emitter, origin, direction, camera, forward);
    let mut env = StepEnv::new(settings, camera, forward);
    let mut runtime = EmitterRuntime::default();
    let mut list: Vec<SimParticle> = Vec::new();
    let mut events = EventRing::new(event_capacity);
    // `f64` like the renderer's clock: the shift is split from this sum, so
    // long runs do not lose the precision of a frame step.
    let mut time = 0.0_f64;
    for _ in 0..frames {
        let step_time = time;
        env.time = time as f32;
        time += f64::from(env.dt);
        events = EventRing::new(event_capacity);
        let mut next: Vec<SimParticle> = Vec::with_capacity(list.len());
        for particle in &list {
            let mut stepped = *particle;
            integrate_at(&mut stepped, &env, step_time);
            collide_bodies(&mut stepped, colliders, settings.collision);
            push_trail(&mut stepped);
            if stepped.age < stepped.lifetime {
                next.push(stepped);
            } else {
                events.push(SimEvent {
                    kind: EventKind::Death,
                    birth: stepped.birth,
                    owner: 0,
                    position: stepped.position,
                });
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
    (list, events)
}

/// One reference integration step at an `f64` simulation time, for the
/// late-time GPU parity test.
#[cfg(test)]
pub(crate) fn integrate_at_time(particle: &mut SimParticle, env: &StepEnv, time: f64) {
    integrate_at(particle, env, time);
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
