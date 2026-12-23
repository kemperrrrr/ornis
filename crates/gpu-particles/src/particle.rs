//! The particle record value type.
//!
//! [`Particle`] is one record of the list as the kernels move it (see
//! [`ornis_gpu_abi::particles`] for the word layout) and [`Flipbook`] is its
//! sprite-atlas playback state. Both are plain value types shared by the
//! shader and the host reference, so the curve helpers here are the single
//! implementation of the age-to-colour/size mapping.

use ornis_gpu_abi::particles::FLIPBOOK_LOOP;
use ornis_gpu_abi::particles::FLIPBOOK_ONCE;
use ornis_gpu_abi::particles::STREAM_FLIPBOOK;
use ornis_gpu_abi::particles::TRAIL_WORDS;
use ornis_gpu_shader::Vec3;
use ornis_gpu_shader::clamp;
use ornis_gpu_shader::floor;
use ornis_gpu_shader::fract;
use ornis_gpu_shader::mix;

use crate::ZERO;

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
    /// Trail length in segments (`0` keeps the point sprite).
    pub trail_segments: u32,
    /// Valid history entries, at most [`Self::trail_segments`].
    pub trail_count: u32,
    /// Ring index of the newest history entry.
    pub trail_head: u32,
    /// History ring of `(x, y, z, age)` entries (see
    /// [`ornis_gpu_abi::particles::TRAIL_BASE`]).
    pub trail: [f32; TRAIL_WORDS as usize],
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
        trail_segments: 0,
        trail_count: 0,
        trail_head: 0,
        trail: [0.0; TRAIL_WORDS as usize],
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
        self.curve_fraction(self.age)
    }

    /// Curve parameter `[0, 1]` at `age`: the age fraction of a history
    /// segment as well as of the particle itself.
    #[must_use]
    pub fn curve_fraction(&self, age: f32) -> f32 {
        if self.lifetime > 0.0 {
            clamp(age / self.lifetime, 0.0, 1.0)
        } else {
            1.0
        }
    }

    /// Billboard size at the current age.
    #[must_use]
    pub fn size(&self) -> f32 {
        self.size_at(self.age_fraction())
    }

    /// Billboard size at curve parameter `fraction`.
    #[must_use]
    pub fn size_at(&self, fraction: f32) -> f32 {
        mix(self.size_start, self.size_end, fraction)
    }

    /// Colour lane `LANE` at the current age.
    #[must_use]
    pub fn color_lane<const LANE: usize>(&self) -> f32 {
        self.color_lane_at::<LANE>(self.age_fraction())
    }

    /// Colour lane `LANE` at curve parameter `fraction`.
    #[must_use]
    pub fn color_lane_at<const LANE: usize>(&self, fraction: f32) -> f32 {
        if LANE == 0 {
            mix(self.start_red, self.end_red, fraction)
        } else if LANE == 1 {
            mix(self.start_green, self.end_green, fraction)
        } else if LANE == 2 {
            mix(self.start_blue, self.end_blue, fraction)
        } else {
            mix(self.start_alpha, self.end_alpha, fraction)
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
