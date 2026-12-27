//! The particle record value type.
//!
//! [`Particle`] is one record of the list as the kernels move it (see
//! [`ornis_gpu_abi::particles`] for the word layout), [`Curve`]/[`CurveKey`]
//! carry its interior size/colour keys and [`Flipbook`] is its sprite-atlas
//! playback state. All are plain value types shared by the shader and the host
//! reference, so the curve helpers here are the single implementation of the
//! age-to-colour/size mapping.

use ornis_gpu_abi::particles::FLIPBOOK_ONCE;
use ornis_gpu_abi::particles::MAX_CURVE_KEYS;
use ornis_gpu_abi::particles::STREAM_FLIPBOOK;
use ornis_gpu_abi::particles::TRAIL_WORDS;
use ornis_gpu_shader::Vec3;
use ornis_gpu_shader::clamp;
use ornis_gpu_shader::floor;
use ornis_gpu_shader::fract;
use ornis_gpu_shader::mix;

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
    /// Mode: [`FLIPBOOK_LOOP`](ornis_gpu_abi::particles::FLIPBOOK_LOOP) or
    /// [`FLIPBOOK_ONCE`].
    pub mode: f32,
    /// Atlas grid columns.
    pub columns: f32,
    /// Atlas grid rows.
    pub rows: f32,
    /// Stable atlas slot of the emitter that spawned the particle.
    ///
    /// The draw resolves it against the current frame's tile table, so an
    /// atlas rebuild never invalidates a live particle's UVs.
    pub tile_slot: u32,
}

impl Flipbook {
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
            tile_slot: self.tile_slot,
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
    /// Owner id of the emitter that spawned the particle: the tag an event
    /// carries so a sub-emitter consumes only its parent's events.
    pub owner: u32,
    /// Interior keys of the size/colour curve.
    pub curve: Curve,
    /// Trail length in history points (`0` keeps the point sprite).
    pub trail_length: u32,
    /// Valid history entries, at most [`Self::trail_length`].
    pub trail_count: u32,
    /// Ring index of the newest history entry.
    pub trail_head: u32,
    /// History ring of `(x, y, z, age)` entries (see
    /// [`ornis_gpu_abi::particles::TRAIL_BASE`]).
    ///
    /// The draw loader leaves it zeroed: only the ribbon stage reads the
    /// ring, and [`crate::record::load_trail`] loads it there.
    pub trail: [f32; TRAIL_WORDS as usize],
}

impl Particle {
    /// Age fraction in `[0, 1]`, the curve parameter of colour and size.
    #[must_use]
    pub fn age_fraction(&self) -> f32 {
        self.curve_fraction(self.age)
    }

    /// Curve parameter `[0, 1]` at `age`: the age fraction of a history
    /// point as well as of the particle itself.
    #[must_use]
    pub fn curve_fraction(&self, age: f32) -> f32 {
        if self.lifetime > 0.0 {
            clamp(age / self.lifetime, 0.0, 1.0)
        } else {
            1.0
        }
    }

    /// Billboard size and linear RGBA at curve parameter `t` in `[0, 1]`,
    /// returned as `(size, red, green, blue, alpha)`.
    ///
    /// The profile is piecewise linear through the endpoint at time `0`, the
    /// interior keys and the endpoint at time `1` (see [`Curve`]). With no
    /// interior keys the arithmetic is the plain endpoint mix
    /// `start + (end - start) · t`, so a default emitter is unchanged.
    #[must_use]
    pub fn look_at(&self, t: f32) -> (f32, f32, f32, f32, f32) {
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

    /// Billboard size and linear RGBA at the current age: the draw's curve
    /// evaluation, returned as `(size, red, green, blue, alpha)`.
    #[must_use]
    pub fn look(&self) -> (f32, f32, f32, f32, f32) {
        self.look_at(self.age_fraction())
    }

    /// Billboard size at the current age.
    #[must_use]
    pub fn size(&self) -> f32 {
        self.look().0
    }

    /// The record with a replaced motion state; curves, trail and ids are kept.
    #[inline(always)]
    #[must_use]
    pub fn with_motion(self, position: Vec3, velocity: Vec3, lifetime: f32, key: f32) -> Self {
        Self {
            position,
            velocity,
            age: self.age,
            lifetime,
            size_start: self.size_start,
            size_end: self.size_end,
            start_red: self.start_red,
            start_green: self.start_green,
            start_blue: self.start_blue,
            start_alpha: self.start_alpha,
            end_red: self.end_red,
            end_green: self.end_green,
            end_blue: self.end_blue,
            end_alpha: self.end_alpha,
            birth: self.birth,
            key,
            blend: self.blend,
            style: self.style,
            angle: self.angle,
            angular_speed: self.angular_speed,
            flipbook: self.flipbook,
            owner: self.owner,
            curve: self.curve,
            trail_length: self.trail_length,
            trail_count: self.trail_count,
            trail_head: self.trail_head,
            trail: self.trail,
        }
    }
}

/// The history ring of a spawn: entry 0 is `position` at age 0, every other
/// entry unused.
#[inline(always)]
pub(crate) fn initial_trail(position: Vec3) -> [f32; TRAIL_WORDS as usize] {
    let mut trail = [0.0; TRAIL_WORDS as usize];
    trail[0] = position.x;
    trail[1] = position.y;
    trail[2] = position.z;
    trail[3] = 0.0;
    trail
}
