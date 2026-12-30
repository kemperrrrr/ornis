// qual:allow(srp, file_length=335) reason: "one kernel crate root: the parameter struct, the shared vector helpers and the spawn/integrate/trail math the host reference calls"
//! GPU particle system kernels for the stable Rust → LLVM IR → WGSL path.
//!
//! One ping-pong list of self-contained particle records is advanced every
//! frame: the simulate kernel integrates the live list and appends the
//! survivors through the destination counter, the spawn kernel places new
//! particles after them at deterministic slots (the survivor base plus a
//! per-emitter offset), the optional bitonic sort orders the list far-to-near
//! for premultiplied-alpha blending, and the args kernel publishes the live
//! count as a draw-indirect record. The billboard vertex/fragment pair draws
//! that list and fades each sprite against the scene depth (soft particles).
//!
//! The simulate pass also appends a particle death or depth hit to a bounded
//! event ring ([`events`]), and the sub-emitter pass consumes it in the same
//! frame: a child emitter spawns at the event position with a seed mixed from
//! its parent's. The ring counts what it cannot keep instead of losing it
//! silently.
//!
//! The kernel crate is also the CPU reference: [`rng`], [`spawn_particle`] and
//! [`integrate_particle`] are plain safe functions over scalar data, so the
//! host tests call exactly the arithmetic the shader runs instead of
//! reimplementing it.
//!
//! The record layout and the parameter columns are shared with the host
//! through [`ornis_gpu_abi::particles`].

#![no_std]
#![warn(missing_docs)]

use ornis_gpu_abi::particles::MAX_TRAIL_POINTS;
use ornis_gpu_abi::particles::MIN_JITTER_LEN2;
use ornis_gpu_abi::particles::PARAM_COLUMNS;
use ornis_gpu_abi::particles::STREAM_ANGLE;
use ornis_gpu_abi::particles::STREAM_ANGULAR_SPEED;
use ornis_gpu_abi::particles::STREAM_LIFETIME;
use ornis_gpu_abi::particles::STREAM_SHAPE_X;
use ornis_gpu_abi::particles::STREAM_SHAPE_Y;
use ornis_gpu_abi::particles::STREAM_SHAPE_Z;
use ornis_gpu_abi::particles::STREAM_SPEED;
use ornis_gpu_abi::particles::STREAMS_PER_BIRTH;
use ornis_gpu_abi::particles::TAU;
use ornis_gpu_abi::particles::TRAIL_WORDS_PER_POINT;
use ornis_gpu_shader::GpuStruct;
use ornis_gpu_shader::TYPE_TAG_VEC4;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::Vec3;
use ornis_gpu_shader::cross_lane;
use ornis_gpu_shader::dot3;
use ornis_gpu_shader::fract;
use ornis_gpu_shader::mix;
use ornis_gpu_shader::normalize_lane;

pub mod collide;
mod curl_noise;
pub mod draw;
pub mod events;
mod particle;
pub mod record;
pub mod rng;
pub mod simulate;
pub mod sort;

pub use particle::Curve;
pub use particle::CurveKey;
pub use particle::Flipbook;
pub use particle::Particle;
pub use particle::flipbook_frame;
pub use particle::flipbook_phase;

use particle::initial_trail;

/// The zero vector: `Vec3` has no constant of its own.
pub const ZERO: Vec3 = Vec3::new(0.0, 0.0, 0.0);

/// Host uniform of the particle kernels.
///
/// Every column is a `vec4<f32>`; the host packs scalars four per column
/// (see [`ornis_gpu_abi::particles`]) and the kernels unpack them with
/// [`column()`]. One struct serves every dispatch: fields a kernel does not
/// read are simply not lowered for it.
pub struct ParticleParams;

impl GpuStruct for ParticleParams {
    /// The particle uniform is struct 0.
    const ID: u32 = 0;
    /// One `vec4<f32>` per column.
    const FIELD_TAGS: &'static [u8] = &[TYPE_TAG_VEC4; PARAM_COLUMNS];
}

/// The particle parameter uniform at group 0, binding 0.
pub type Params = Uniform<ParticleParams, 0, 0>;

/// The four lanes of column `C`, unpacked.
#[inline(always)]
pub fn column<const C: usize>(params: Params) -> (f32, f32, f32, f32) {
    (
        params.vec4_lane::<C, 0>(),
        params.vec4_lane::<C, 1>(),
        params.vec4_lane::<C, 2>(),
        params.vec4_lane::<C, 3>(),
    )
}

/// Add two vectors lane by lane.
#[inline(always)]
pub fn vec_add(a: Vec3, b: Vec3) -> Vec3 {
    Vec3::new(a.x + b.x, a.y + b.y, a.z + b.z)
}

/// Subtract `b` from `a` lane by lane.
#[inline(always)]
pub fn vec_sub(a: Vec3, b: Vec3) -> Vec3 {
    Vec3::new(a.x - b.x, a.y - b.y, a.z - b.z)
}

/// Scale every lane of `a` by `s`.
#[inline(always)]
pub fn vec_scale(a: Vec3, s: f32) -> Vec3 {
    Vec3::new(a.x * s, a.y * s, a.z * s)
}

/// Dot product through the order-preserving SDK intrinsic.
#[inline(always)]
pub fn vec_dot(a: Vec3, b: Vec3) -> f32 {
    dot3(a.x, a.y, a.z, b.x, b.y, b.z)
}

/// Cross product of two vectors through the SDK intrinsic.
#[inline(always)]
// qual:allow(dry, duplicate) reason: "two kernel crates each need the three-lane cross; the shader SDK exposes only cross_lane and gpu-particles must not depend on gpu-decal"
pub fn vec_cross(a: Vec3, b: Vec3) -> Vec3 {
    Vec3::new(
        cross_lane::<0>(a.x, a.y, a.z, b.x, b.y, b.z),
        cross_lane::<1>(a.x, a.y, a.z, b.x, b.y, b.z),
        cross_lane::<2>(a.x, a.y, a.z, b.x, b.y, b.z),
    )
}

/// Unit vector of `a`, or zero for a degenerate input.
#[inline(always)]
pub fn vec_normalize(a: Vec3) -> Vec3 {
    vec_unit_or(a, ZERO)
}

/// Unit vector of `a`, or `fallback` when `a` is degenerate.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper: it runs only in the GPU module; the device gate in ornis-render executes the lowered WGSL"
pub fn vec_unit_or(a: Vec3, fallback: Vec3) -> Vec3 {
    let length2 = a.x * a.x + a.y * a.y + a.z * a.z;
    if length2 > MIN_JITTER_LEN2 {
        Vec3::new(
            normalize_lane::<0>(a.x, a.y, a.z),
            normalize_lane::<1>(a.x, a.y, a.z),
            normalize_lane::<2>(a.x, a.y, a.z),
        )
    } else {
        fallback
    }
}

/// Negated view-space depth of `position`: the ascending sort key that puts
/// the farthest particle first (back-to-front for alpha blending).
#[inline(always)]
pub fn view_key(position: Vec3, camera: Vec3, forward: Vec3) -> f32 {
    -vec_dot(vec_sub(position, camera), forward)
}

/// The emitter fields the spawn kernel needs, as plain scalars.
///
/// Built from the uniform in the shader and from the ECS component on the
/// host, so [`spawn_particle`] is the single spawn implementation.
#[derive(Clone, Copy)]
pub struct SpawnDesc {
    /// Per-emitter hash seed.
    pub seed: u32,
    /// World-space emitter origin.
    pub origin: Vec3,
    /// Shape kind: `0` point, `1` sphere, `2` box.
    pub shape: u32,
    /// Sphere radius or box half extents.
    pub extent: Vec3,
    /// Central spawn direction (normalized by the spawn).
    pub direction: Vec3,
    /// Cosine of the emission cone half angle (`1` emits straight along
    /// [`Self::direction`]).
    pub spread_cos: f32,
    /// Slowest initial speed.
    pub speed_min: f32,
    /// Fastest initial speed.
    pub speed_max: f32,
    /// Shortest lifetime.
    pub lifetime_min: f32,
    /// Longest lifetime.
    pub lifetime_max: f32,
    /// Billboard size at spawn.
    pub size_start: f32,
    /// Billboard size at death.
    pub size_end: f32,
    /// Linear RGBA at spawn.
    pub color_start: (f32, f32, f32, f32),
    /// Linear RGBA at death.
    pub color_end: (f32, f32, f32, f32),
    /// `1.0` for premultiplied-alpha blending, `0.0` for additive.
    pub blend: f32,
    /// Draw style of the spawns (see [`Particle::style`]).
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
    /// Stable atlas slot of the emitter that spawned this particle.
    pub tile_slot: u32,
    /// Interior keys of the size/colour curve.
    pub curve: Curve,
    /// Trail length in history points (`0` keeps the point sprite).
    pub trail_length: u32,
    /// Camera eye, for the initial sort key.
    pub camera: Vec3,
    /// Camera forward axis, for the initial sort key.
    pub forward: Vec3,
    /// Owner id of the emitter, stamped into the record.
    pub owner: u32,
}

/// One deterministic spawn: the particle of `birth`, hashed from the
/// emitter's seed only (no frame state), so the host reference and the GPU
/// compute the same record for the same id.
#[must_use]
// qual:allow(test_quality, untested) reason: "shader helper: it runs only in the GPU module; the device gate in ornis-render executes the lowered WGSL"
pub fn spawn_particle(desc: SpawnDesc, birth: u32) -> Particle {
    let seed = desc.seed;
    let stream = birth.wrapping_mul(STREAMS_PER_BIRTH);
    let u0 = rng::hash_unit(seed, stream);
    let u1 = rng::hash_unit(seed, stream.wrapping_add(1));
    let u2 = rng::hash_unit(seed, stream.wrapping_add(2));
    let u3 = rng::hash_unit(seed, stream.wrapping_add(STREAM_SHAPE_X));
    let u4 = rng::hash_unit(seed, stream.wrapping_add(STREAM_SHAPE_Y));
    let u5 = rng::hash_unit(seed, stream.wrapping_add(STREAM_SHAPE_Z));
    let u6 = rng::hash_unit(seed, stream.wrapping_add(STREAM_SPEED));
    let u7 = rng::hash_unit(seed, stream.wrapping_add(STREAM_LIFETIME));
    let u8 = rng::hash_unit(seed, stream.wrapping_add(STREAM_ANGLE));
    let u9 = rng::hash_unit(seed, stream.wrapping_add(STREAM_ANGULAR_SPEED));
    let offset = shape_offset(desc.shape, desc.extent, u0, u1, u2, u3, u4, u5);
    let jitter = Vec3::new(u0 * 2.0 - 1.0, u1 * 2.0 - 1.0, u2 * 2.0 - 1.0);
    let spread = 1.0 - desc.spread_cos;
    let direction = vec_normalize(vec_add(desc.direction, vec_scale(jitter, spread)));
    let speed = mix(desc.speed_min, desc.speed_max, u6);
    let lifetime = mix(desc.lifetime_min, desc.lifetime_max, u7);
    // A zero angular-speed range spawns the unrotated frame: the initial
    // phase only matters when the particle actually turns.
    let angle = if desc.angular_speed_max > 0.0 {
        u8 * TAU
    } else {
        0.0
    };
    let position = vec_add(desc.origin, offset);
    Particle {
        position,
        velocity: vec_scale(direction, speed),
        age: 0.0,
        lifetime,
        size_start: desc.size_start,
        size_end: desc.size_end,
        start_red: desc.color_start.0,
        start_green: desc.color_start.1,
        start_blue: desc.color_start.2,
        start_alpha: desc.color_start.3,
        end_red: desc.color_end.0,
        end_green: desc.color_end.1,
        end_blue: desc.color_end.2,
        end_alpha: desc.color_end.3,
        birth,
        key: view_key(position, desc.camera, desc.forward),
        blend: desc.blend,
        style: desc.style,
        angle,
        angular_speed: mix(desc.angular_speed_min, desc.angular_speed_max, u9),
        // Age 0 and a phase in `[0, 1)` select frame 0.
        flipbook: Flipbook {
            frame: 0.0,
            rate: desc.frame_rate,
            count: desc.frame_count,
            mode: desc.frame_mode,
            columns: desc.atlas_columns,
            rows: desc.atlas_rows,
            tile_slot: desc.tile_slot,
        },
        owner: desc.owner,
        curve: desc.curve,
        trail_length: desc.trail_length,
        trail_count: if desc.trail_length > 0 { 1 } else { 0 },
        trail_head: 0,
        // Entry 0 is the spawn point at age 0; the ring only advances while
        // the particle has a trail.
        trail: initial_trail(position),
    }
}

/// Offset inside the emitter shape for the six uniforms `u0..u5`.
#[inline(always)]
// qual:allow(srp, max_parameters=8) reason: "one scalar per uniform the shape reads; grouping them would add a struct the shader does not need"
#[allow(clippy::too_many_arguments)]
fn shape_offset(
    shape: u32,
    extent: Vec3,
    u0: f32,
    u1: f32,
    u2: f32,
    u3: f32,
    u4: f32,
    u5: f32,
) -> Vec3 {
    if shape == 1 {
        let jitter = Vec3::new(u0 * 2.0 - 1.0, u1 * 2.0 - 1.0, u2 * 2.0 - 1.0);
        vec_scale(vec_normalize(jitter), extent.x * u3)
    } else if shape == 2 {
        Vec3::new(
            (u3 * 2.0 - 1.0) * extent.x,
            (u4 * 2.0 - 1.0) * extent.y,
            (u5 * 2.0 - 1.0) * extent.z,
        )
    } else {
        ZERO
    }
}

/// The environment of one integration step, as plain scalars.
#[derive(Clone, Copy)]
pub struct StepDesc {
    /// Frame delta in seconds.
    pub dt: f32,
    /// Constant acceleration (gravity).
    pub gravity: Vec3,
    /// Constant wind acceleration.
    pub wind: Vec3,
    /// Linear drag coefficient (per second).
    pub drag: f32,
    /// Force field evaluated at the particle position.
    pub field: crate::simulate::FieldDesc,
    /// Fractional part, in `0..1`, of the evolution shift `evolution · time`,
    /// where `time` is the simulation time at the start of this step. The
    /// whole lattice cells are in [`crate::simulate::FieldDesc::evolution_cell`].
    /// Every particle of the step sees the same field.
    pub evolution_fraction: f32,
    /// Camera eye, for the sort key.
    pub camera: Vec3,
    /// Camera forward axis, for the sort key.
    pub forward: Vec3,
}

/// One semi-implicit Euler step of `particle`: velocity first (gravity, wind,
/// the force field at the particle position and linear drag), then position
/// with the new velocity, then age, the refreshed sort key and the flipbook
/// frame selected from the new age.
///
/// The history ring is not advanced here: the simulate kernel calls
/// [`push_trail`] after the collision response, so the newest entry is the
/// position the particle is drawn at. The same function runs in the simulate
/// kernel and in the host reference.
#[must_use]
// qual:allow(test_quality, untested) reason: "shader helper: it runs only in the GPU module; the device gate in ornis-render executes the lowered WGSL"
pub fn integrate_particle(particle: Particle, step: StepDesc) -> Particle {
    let field = crate::simulate::field_acceleration_at(
        particle.position,
        step.field,
        step.evolution_fraction,
    );
    let accel = vec_add(vec_add(step.gravity, step.wind), field);
    let velocity = Vec3::new(
        integrate_velocity(particle.velocity.x, accel.x, step.drag, step.dt),
        integrate_velocity(particle.velocity.y, accel.y, step.drag, step.dt),
        integrate_velocity(particle.velocity.z, accel.z, step.drag, step.dt),
    );
    let position = vec_add(particle.position, vec_scale(velocity, step.dt));
    let age = particle.age + step.dt;
    Particle {
        position,
        velocity,
        age,
        lifetime: particle.lifetime,
        size_start: particle.size_start,
        size_end: particle.size_end,
        start_red: particle.start_red,
        start_green: particle.start_green,
        start_blue: particle.start_blue,
        start_alpha: particle.start_alpha,
        end_red: particle.end_red,
        end_green: particle.end_green,
        end_blue: particle.end_blue,
        end_alpha: particle.end_alpha,
        birth: particle.birth,
        key: view_key(position, step.camera, step.forward),
        blend: particle.blend,
        style: particle.style,
        angle: wrap_angle(particle.angle + particle.angular_speed * step.dt),
        angular_speed: particle.angular_speed,
        flipbook: particle.flipbook.at(age, particle.birth),
        owner: particle.owner,
        curve: particle.curve,
        trail_length: particle.trail_length,
        trail_count: particle.trail_count,
        trail_head: particle.trail_head,
        trail: particle.trail,
    }
}

/// Appends the particle's current position and age to its history ring.
///
/// Called after the collision response (so the newest entry is the drawn
/// position), no-op without a trail. The ring wraps at [`MAX_TRAIL_POINTS`]
/// and the count saturates at the trail length: a particle keeps at most
/// `trail_length` points whatever its lifetime.
#[must_use]
pub fn push_trail(particle: Particle) -> Particle {
    let mut trail = particle.trail;
    let mut trail_count = particle.trail_count;
    let mut trail_head = particle.trail_head;
    if particle.trail_length > 0 {
        trail_head = if trail_head + 1 < MAX_TRAIL_POINTS {
            trail_head + 1
        } else {
            0
        };
        let slot = trail_head * TRAIL_WORDS_PER_POINT;
        trail[slot as usize] = particle.position.x;
        trail[slot as usize + 1] = particle.position.y;
        trail[slot as usize + 2] = particle.position.z;
        trail[slot as usize + 3] = particle.age;
        if trail_count < particle.trail_length {
            trail_count += 1;
        }
    }
    Particle {
        position: particle.position,
        velocity: particle.velocity,
        age: particle.age,
        lifetime: particle.lifetime,
        size_start: particle.size_start,
        size_end: particle.size_end,
        start_red: particle.start_red,
        start_green: particle.start_green,
        start_blue: particle.start_blue,
        start_alpha: particle.start_alpha,
        end_red: particle.end_red,
        end_green: particle.end_green,
        end_blue: particle.end_blue,
        end_alpha: particle.end_alpha,
        birth: particle.birth,
        key: particle.key,
        blend: particle.blend,
        style: particle.style,
        angle: particle.angle,
        angular_speed: particle.angular_speed,
        flipbook: particle.flipbook,
        owner: particle.owner,
        curve: particle.curve,
        trail_length: particle.trail_length,
        trail_count,
        trail_head,
        trail,
    }
}

/// Wraps `angle` into `[0, 2π)` ([`TAU`]) through the fractional part.
///
/// The angle advances every step, so it is wrapped (not clamped) to stay
/// bounded and keep the draw's `sin`/`cos` accurate for any lifetime. `fract`
/// is floor-based, so even a negative input lands in the range.
#[inline(always)]
fn wrap_angle(angle: f32) -> f32 {
    fract(angle / TAU) * TAU
}

/// One velocity lane of the step: `v + (accel - v·drag)·dt`.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper: it runs only in the GPU module; the device gate in ornis-render executes the lowered WGSL"
pub fn integrate_velocity(velocity: f32, accel: f32, drag: f32, dt: f32) -> f32 {
    velocity + (accel - velocity * drag) * dt
}
