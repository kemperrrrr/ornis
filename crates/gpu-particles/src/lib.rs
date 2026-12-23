// qual:allow(srp, file_length=489) reason: "one kernel library: the shared record type, the spawn hash and the integration step the host reference mirrors"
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
//! The kernel crate is also the CPU reference: [`rng`], [`spawn_particle`] and
//! [`integrate_particle`] are plain safe functions over scalar data, so the
//! host tests call exactly the arithmetic the shader runs instead of
//! reimplementing it.
//!
//! The record layout and the parameter columns are shared with the host
//! through [`ornis_gpu_abi::particles`].

#![no_std]
#![warn(missing_docs)]

use ornis_gpu_abi::particles::FLIPBOOK_LOOP;
use ornis_gpu_abi::particles::FLIPBOOK_ONCE;
use ornis_gpu_abi::particles::MAX_CURVE_KEYS;
use ornis_gpu_abi::particles::MIN_JITTER_LEN2;
use ornis_gpu_abi::particles::PARAM_COLUMNS;
use ornis_gpu_abi::particles::STREAM_ANGLE;
use ornis_gpu_abi::particles::STREAM_ANGULAR_SPEED;
use ornis_gpu_abi::particles::STREAM_FLIPBOOK;
use ornis_gpu_abi::particles::STREAM_LIFETIME;
use ornis_gpu_abi::particles::STREAM_SHAPE_X;
use ornis_gpu_abi::particles::STREAM_SHAPE_Y;
use ornis_gpu_abi::particles::STREAM_SHAPE_Z;
use ornis_gpu_abi::particles::STREAM_SPEED;
use ornis_gpu_abi::particles::STREAMS_PER_BIRTH;
use ornis_gpu_abi::particles::TAU;
use ornis_gpu_shader::GpuStruct;
use ornis_gpu_shader::TYPE_TAG_VEC4;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::Vec3;
use ornis_gpu_shader::clamp;
use ornis_gpu_shader::cross_lane;
use ornis_gpu_shader::dot3;
use ornis_gpu_shader::floor;
use ornis_gpu_shader::fract;
use ornis_gpu_shader::mix;
use ornis_gpu_shader::normalize_lane;

pub mod draw;
pub mod record;
pub mod rng;
pub mod simulate;
pub mod sort;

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

/// Flipbook playback state of one particle.
///
/// The record carries the whole state, so the shared simulate pass can advance
/// the frame without the emitter's uniform: the settings are copied in at
/// spawn and the selected frame is re-derived from the age every step.
#[derive(Clone, Copy)]
pub struct Flipbook {
    /// Current frame index the draw samples.
    pub frame: f32,
    /// Playback rate, frames per second.
    pub rate: f32,
    /// Frames in the sprite atlas.
    pub count: f32,
    /// Mode: [`FLIPBOOK_LOOP`] or
    /// [`FLIPBOOK_ONCE`].
    pub mode: f32,
    /// Atlas grid columns.
    pub columns: f32,
    /// Atlas grid rows.
    pub rows: f32,
}

impl Flipbook {
    /// The empty playback state, used as the padding value of the sort.
    pub const EMPTY: Self = Self {
        frame: 0.0,
        rate: 0.0,
        count: 1.0,
        mode: FLIPBOOK_LOOP,
        columns: 1.0,
        rows: 1.0,
    };

    /// The playback state at `age`: the frame selected from the age and the
    /// particle's random phase, the settings kept.
    ///
    /// A single-frame flipbook returns unchanged (no hash, frame stays `0`),
    /// so the default 1x1 path is the identity.
    #[inline(always)]
    pub fn at(self, age: f32, birth: u32) -> Self {
        if self.count <= 1.0 {
            return self;
        }
        Self {
            frame: flipbook_frame(age, self.rate, self.count, self.mode, flipbook_phase(birth)),
            rate: self.rate,
            count: self.count,
            mode: self.mode,
            columns: self.columns,
            rows: self.rows,
        }
    }
}

/// The frame index of a flipbook at `age`, in `[0, count)`.
///
/// The cursor is `age · rate + phase` in frames (the phase, in `[0, 1)`,
/// offsets the start so equal-age particles do not animate in lockstep).
/// [`FLIPBOOK_ONCE`] clamps on the
/// last frame; the loop mode wraps through `fract`, which stays exact for any
/// age instead of a cursor that grows without bound. `count <= 1` is always
/// frame `0`.
#[inline(always)]
pub fn flipbook_frame(age: f32, rate: f32, count: f32, mode: f32, phase: f32) -> f32 {
    if count <= 1.0 {
        return 0.0;
    }
    let cursor = age * rate + phase;
    if mode == FLIPBOOK_ONCE {
        return f32::min(floor(cursor), count - 1.0);
    }
    let local = fract(cursor / count) * count;
    f32::min(floor(local), count - 1.0)
}

/// Random start phase of `birth`, in `[0, 1)`.
#[inline(always)]
pub fn flipbook_phase(birth: u32) -> f32 {
    crate::rng::hash_unit(birth, STREAM_FLIPBOOK)
}

/// One interior key of the size/colour curve: the look at an age fraction
/// between the record's two endpoints.
#[derive(Clone, Copy)]
pub struct CurveKey {
    /// Age fraction of the key, in `(0, 1)`.
    pub time: f32,
    /// Billboard size at the key.
    pub size: f32,
    /// Red lane of the linear colour at the key.
    pub red: f32,
    /// Green lane of the linear colour at the key.
    pub green: f32,
    /// Blue lane of the linear colour at the key.
    pub blue: f32,
    /// Alpha lane of the linear colour at the key.
    pub alpha: f32,
}

impl CurveKey {
    /// The neutral key: zero time and zero look.
    pub const EMPTY: Self = Self {
        time: 0.0,
        size: 0.0,
        red: 0.0,
        green: 0.0,
        blue: 0.0,
        alpha: 0.0,
    };
}

/// Interior keys of one particle's size/colour curve.
///
/// The endpoints stay in the record's own words: the curve is the piecewise
/// linear profile through the endpoint at time `0`, the keys (ordered by
/// time) and the endpoint at time `1`. A count of zero is the plain 2-key
/// linear pair of a default emitter.
#[derive(Clone, Copy)]
pub struct Curve {
    /// Number of keys in force (`0..=MAX_CURVE_KEYS`).
    pub count: f32,
    /// First interior key.
    pub key0: CurveKey,
    /// Second interior key (empty past the count).
    pub key1: CurveKey,
    /// Third interior key.
    pub key2: CurveKey,
    /// Fourth interior key.
    pub key3: CurveKey,
}

impl Curve {
    /// No interior keys: the linear endpoint pair.
    pub const EMPTY: Self = Self {
        count: 0.0,
        key0: CurveKey::EMPTY,
        key1: CurveKey::EMPTY,
        key2: CurveKey::EMPTY,
        key3: CurveKey::EMPTY,
    };

    /// The key field at `index`, or `None` past the last field.
    ///
    /// One arm per field of the struct: the assertion below walks this to tie
    /// [`MAX_CURVE_KEYS`] to the fields the record and the uniform carry.
    const fn field(index: u32) -> Option<CurveKey> {
        let curve = Self::EMPTY;
        match index {
            0 => Some(curve.key0),
            1 => Some(curve.key1),
            2 => Some(curve.key2),
            3 => Some(curve.key3),
            _ => None,
        }
    }

    /// Number of concrete key fields of the struct.
    const KEY_FIELDS: u32 = {
        let mut count = 0;
        while Self::field(count).is_some() {
            count += 1;
        }
        count
    };

    /// The key at `index` (`0..count`).
    ///
    /// The shader has no arrays, so the four keys are selected with an
    /// if-chain; the loop only ever asks for an index below the count.
    #[inline(always)]
    // qual:allow(test_quality, untested) reason: "shader helper: it runs only in the GPU module; the device gate in ornis-render executes the lowered WGSL"
    fn key(&self, index: u32) -> CurveKey {
        if index == 0 {
            self.key0
        } else if index == 1 {
            self.key1
        } else if index == 2 {
            self.key2
        } else {
            self.key3
        }
    }
}

// The record stores and the uniform packs one slot per key field of `Curve`:
// raising MAX_CURVE_KEYS without adding a field would drop keys silently.
const _: () = assert!(MAX_CURVE_KEYS == Curve::KEY_FIELDS);

/// One particle, as the record stores it (see [`ornis_gpu_abi::particles`]).
///
/// A plain value type: the simulation helpers take and return it by value, so
/// the same functions run in the shader and in the host reference.
#[derive(Clone, Copy)]
pub struct Particle {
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
    /// Red lane of the colour at birth.
    pub start_red: f32,
    /// Green lane of the colour at birth.
    pub start_green: f32,
    /// Blue lane of the colour at birth.
    pub start_blue: f32,
    /// Alpha lane of the colour at birth.
    pub start_alpha: f32,
    /// Red lane of the colour at death.
    pub end_red: f32,
    /// Green lane of the colour at death.
    pub end_green: f32,
    /// Blue lane of the colour at death.
    pub end_blue: f32,
    /// Alpha lane of the colour at death.
    pub end_alpha: f32,
    /// Monotonic id of the spawn that created the particle.
    pub birth: u32,
    /// Sort key: negated view-space depth (ascending sorts far to near).
    pub key: f32,
    /// `1.0` for premultiplied-alpha blending, `0.0` for pure additive.
    pub blend: f32,
    /// Draw style: [`STYLE_BILLBOARD`](ornis_gpu_abi::particles::STYLE_BILLBOARD)
    /// or [`STYLE_MESH`](ornis_gpu_abi::particles::STYLE_MESH).
    pub style: f32,
    /// Rotation around the view axis, in radians.
    pub angle: f32,
    /// Rotation speed, in radians per second.
    pub angular_speed: f32,
    /// Flipbook playback state of the sprite atlas.
    pub flipbook: Flipbook,
    /// Interior keys of the size/colour curve.
    pub curve: Curve,
}

impl Particle {
    /// An empty record, used as the padding value of the sort.
    pub const EMPTY: Self = Self {
        position: ZERO,
        velocity: ZERO,
        age: 0.0,
        lifetime: 0.0,
        size_start: 0.0,
        size_end: 0.0,
        start_red: 0.0,
        start_green: 0.0,
        start_blue: 0.0,
        start_alpha: 0.0,
        end_red: 0.0,
        end_green: 0.0,
        end_blue: 0.0,
        end_alpha: 0.0,
        birth: 0,
        key: 0.0,
        blend: 0.0,
        style: 0.0,
        angle: 0.0,
        angular_speed: 0.0,
        flipbook: Flipbook::EMPTY,
        curve: Curve::EMPTY,
    };

    /// The record with the sentinel key the sort pads with.
    pub fn sentinel() -> Self {
        let mut sentinel = Self::EMPTY;
        sentinel.key = ornis_gpu_abi::particles::SENTINEL_KEY;
        sentinel.birth = ornis_gpu_abi::particles::SENTINEL_BIRTH as u32;
        sentinel
    }

    /// Age fraction in `[0, 1]`, the curve parameter of colour and size.
    #[must_use]
    pub fn age_fraction(&self) -> f32 {
        if self.lifetime > 0.0 {
            clamp(self.age / self.lifetime, 0.0, 1.0)
        } else {
            1.0
        }
    }

    /// Billboard size and linear RGBA at the current age: the draw's curve
    /// evaluation, returned as `(size, red, green, blue, alpha)`.
    ///
    /// The profile is piecewise linear through the endpoint at time `0`, the
    /// interior keys and the endpoint at time `1` (see [`Curve`]). With no
    /// interior keys the arithmetic is the plain endpoint mix
    /// `start + (end - start) · t`, so a default emitter is unchanged.
    #[must_use]
    // qual:allow(test_quality, untested) reason: "shader helper: it runs only in the GPU module; the device gate in ornis-render executes the lowered WGSL"
    pub fn look(&self) -> (f32, f32, f32, f32, f32) {
        let t = self.age_fraction();
        let count = self.curve.count as u32;
        let mut time = 0.0;
        let mut size = self.size_start;
        let mut red = self.start_red;
        let mut green = self.start_green;
        let mut blue = self.start_blue;
        let mut alpha = self.start_alpha;
        let mut index = 0u32;
        while index < count {
            let key = self.curve.key(index);
            if t <= key.time {
                let span = key.time - time;
                let local = if span > 0.0 {
                    clamp((t - time) / span, 0.0, 1.0)
                } else {
                    1.0
                };
                size = mix(size, key.size, local);
                red = mix(red, key.red, local);
                green = mix(green, key.green, local);
                blue = mix(blue, key.blue, local);
                alpha = mix(alpha, key.alpha, local);
            } else {
                size = key.size;
                red = key.red;
                green = key.green;
                blue = key.blue;
                alpha = key.alpha;
            }
            time = key.time;
            index += 1;
        }
        let tail = 1.0 - time;
        let local = if tail > 0.0 {
            clamp((t - time) / tail, 0.0, 1.0)
        } else {
            1.0
        };
        (
            mix(size, self.size_end, local),
            mix(red, self.end_red, local),
            mix(green, self.end_green, local),
            mix(blue, self.end_blue, local),
            mix(alpha, self.end_alpha, local),
        )
    }

    /// Billboard size at the current age.
    #[must_use]
    pub fn size(&self) -> f32 {
        self.look().0
    }
}

/// Add two vectors lane by lane.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper: it runs only in the GPU module; the device gate in ornis-render executes the lowered WGSL"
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
    let length2 = a.x * a.x + a.y * a.y + a.z * a.z;
    if length2 > MIN_JITTER_LEN2 {
        Vec3::new(
            normalize_lane::<0>(a.x, a.y, a.z),
            normalize_lane::<1>(a.x, a.y, a.z),
            normalize_lane::<2>(a.x, a.y, a.z),
        )
    } else {
        ZERO
    }
}

/// Negated view-space depth of `position`: the ascending sort key that puts
/// the farthest particle first (back-to-front for alpha blending).
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper: it runs only in the GPU module; the device gate in ornis-render executes the lowered WGSL"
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
    /// Interior keys of the size/colour curve.
    pub curve: Curve,
    /// Camera eye, for the initial sort key.
    pub camera: Vec3,
    /// Camera forward axis, for the initial sort key.
    pub forward: Vec3,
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
        },
        curve: desc.curve,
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
/// The same function runs in the simulate kernel and in the host reference.
#[must_use]
// qual:allow(test_quality, untested) reason: "shader helper: it runs only in the GPU module; the device gate in ornis-render executes the lowered WGSL"
pub fn integrate_particle(particle: Particle, step: StepDesc) -> Particle {
    let field = crate::simulate::field_acceleration(particle.position, step.field);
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
        curve: particle.curve,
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
