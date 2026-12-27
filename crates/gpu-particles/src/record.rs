//! Record load/store over the typed storage bindings.
//!
//! The particle list is an `array<f32>` of [`RECORD_WORDS`]-word records, so a
//! record is loaded and stored word by word through the SDK. Each binding is
//! a distinct type (`Storage<f32, 0, B, A>`), and the translator has no
//! generics, so the helpers are per binding instead of one generic function.
//! The field offsets come from [`ornis_gpu_abi::particles`], shared with the
//! host that packs the same words; the birth id travels through a `f32` word as
//! a bitcast, so ids past `2^24` stay exact.

use ornis_gpu_abi::particles::AGE;
use ornis_gpu_abi::particles::ANGLE;
use ornis_gpu_abi::particles::ANGULAR_SPEED;
use ornis_gpu_abi::particles::ATLAS_COLUMNS;
use ornis_gpu_abi::particles::ATLAS_ROWS;
use ornis_gpu_abi::particles::BIRTH;
use ornis_gpu_abi::particles::BLEND;
use ornis_gpu_abi::particles::COLOR_END;
use ornis_gpu_abi::particles::COLOR_START;
use ornis_gpu_abi::particles::CURVE_COUNT;
use ornis_gpu_abi::particles::CURVE_KEY_COLOR;
use ornis_gpu_abi::particles::CURVE_KEY_SIZE;
use ornis_gpu_abi::particles::CURVE_KEY_TIME;
use ornis_gpu_abi::particles::CURVE_KEY_WORDS;
use ornis_gpu_abi::particles::CURVE_KEYS;
use ornis_gpu_abi::particles::FLIPBOOK_COUNT;
use ornis_gpu_abi::particles::FLIPBOOK_FRAME;
use ornis_gpu_abi::particles::FLIPBOOK_MODE;
use ornis_gpu_abi::particles::FLIPBOOK_RATE;
use ornis_gpu_abi::particles::KEY;
use ornis_gpu_abi::particles::LANE_W;

/// Alpha lane of a colour as a record word offset.
const ALPHA_LANE: u32 = LANE_W as u32;
use ornis_gpu_abi::particles::LIFETIME;
use ornis_gpu_abi::particles::OWNER;
use ornis_gpu_abi::particles::POSITION;
use ornis_gpu_abi::particles::RECORD_WORDS;
use ornis_gpu_abi::particles::SIZE_END;
use ornis_gpu_abi::particles::SIZE_START;
use ornis_gpu_abi::particles::STYLE;
use ornis_gpu_abi::particles::TILE_SLOT;
use ornis_gpu_abi::particles::TRAIL_BASE;
use ornis_gpu_abi::particles::TRAIL_COUNT;
use ornis_gpu_abi::particles::TRAIL_HEAD;
use ornis_gpu_abi::particles::TRAIL_LENGTH;
use ornis_gpu_abi::particles::TRAIL_WORDS;
use ornis_gpu_abi::particles::VELOCITY;
use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::ReadWrite;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::Vec3;

use crate::Curve;
use crate::CurveKey;
use crate::Flipbook;
use crate::Particle;

/// Source list of the simulate kernel (group 0, binding 1).
pub type SrcList = Storage<f32, 0, 1, ReadOnly>;
/// Destination list (group 0, binding 2): simulated, spawned and sorted.
pub type DstList = Storage<f32, 0, 2, ReadWrite>;
/// Particle list the billboard vertex stage reads (group 0, binding 5).
pub type DrawList = Storage<f32, 0, 5, ReadOnly>;

/// Word offset of the second interior curve key from [`CURVE_KEYS`].
const KEY1: u32 = CURVE_KEY_WORDS;
/// Word offset of the third interior curve key from [`CURVE_KEYS`].
const KEY2: u32 = KEY1 + CURVE_KEY_WORDS;
/// Word offset of the fourth interior curve key from [`CURVE_KEYS`].
const KEY3: u32 = KEY2 + CURVE_KEY_WORDS;

/// Load the record at word `base` of the source list.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper: it runs only in the GPU module; the device gate in ornis-render executes the lowered WGSL"
pub fn load_src(list: SrcList, base: u32) -> Particle {
    let mut trail = [0.0; TRAIL_WORDS as usize];
    let mut word = 0;
    while word < TRAIL_WORDS {
        trail[word as usize] = list.load(base + TRAIL_BASE + word);
        word += 1;
    }
    Particle {
        position: Vec3::new(
            list.load(base + POSITION),
            list.load(base + POSITION + 1),
            list.load(base + POSITION + 2),
        ),
        velocity: Vec3::new(
            list.load(base + VELOCITY),
            list.load(base + VELOCITY + 1),
            list.load(base + VELOCITY + 2),
        ),
        age: list.load(base + AGE),
        lifetime: list.load(base + LIFETIME),
        size_start: list.load(base + SIZE_START),
        size_end: list.load(base + SIZE_END),
        start_red: list.load(base + COLOR_START),
        start_green: list.load(base + COLOR_START + 1),
        start_blue: list.load(base + COLOR_START + 2),
        start_alpha: list.load(base + COLOR_START + ALPHA_LANE),
        end_red: list.load(base + COLOR_END),
        end_green: list.load(base + COLOR_END + 1),
        end_blue: list.load(base + COLOR_END + 2),
        end_alpha: list.load(base + COLOR_END + ALPHA_LANE),
        birth: list.load(base + BIRTH).to_bits(),
        key: list.load(base + KEY),
        blend: list.load(base + BLEND),
        style: list.load(base + STYLE),
        angle: list.load(base + ANGLE),
        angular_speed: list.load(base + ANGULAR_SPEED),
        flipbook: Flipbook {
            frame: list.load(base + FLIPBOOK_FRAME),
            rate: list.load(base + FLIPBOOK_RATE),
            count: list.load(base + FLIPBOOK_COUNT),
            mode: list.load(base + FLIPBOOK_MODE),
            columns: list.load(base + ATLAS_COLUMNS),
            rows: list.load(base + ATLAS_ROWS),
            tile_slot: list.load(base + TILE_SLOT) as u32,
        },
        owner: list.load(base + OWNER) as u32,
        curve: load_curve_src(list, base),
        trail_length: list.load(base + TRAIL_LENGTH) as u32,
        trail_count: list.load(base + TRAIL_COUNT) as u32,
        trail_head: list.load(base + TRAIL_HEAD) as u32,
        trail,
    }
}

/// Load one interior curve key at word `base` of the source list.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper: it runs only in the GPU module; the device gate in ornis-render executes the lowered WGSL"
// qual:allow(dry, duplicate) reason: "the three list views are distinct storage types; the translator has no generics to fold them into one loader"
fn load_key_src(list: SrcList, base: u32) -> CurveKey {
    CurveKey {
        time: list.load(base + CURVE_KEY_TIME),
        size: list.load(base + CURVE_KEY_SIZE),
        red: list.load(base + CURVE_KEY_COLOR),
        green: list.load(base + CURVE_KEY_COLOR + 1),
        blue: list.load(base + CURVE_KEY_COLOR + 2),
        alpha: list.load(base + CURVE_KEY_COLOR + ALPHA_LANE),
    }
}

/// Load the interior curve keys at word `base` of the source list.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper: it runs only in the GPU module; the device gate in ornis-render executes the lowered WGSL"
fn load_curve_src(list: SrcList, base: u32) -> Curve {
    Curve {
        count: list.load(base + CURVE_COUNT),
        key0: load_key_src(list, base + CURVE_KEYS),
        key1: load_key_src(list, base + CURVE_KEYS + KEY1),
        key2: load_key_src(list, base + CURVE_KEYS + KEY2),
        key3: load_key_src(list, base + CURVE_KEYS + KEY3),
    }
}

/// Store `particle` at word `base` of the destination list.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper: it runs only in the GPU module; the device gate in ornis-render executes the lowered WGSL"
pub fn store_dst(list: DstList, base: u32, particle: Particle) {
    list.store(base + POSITION, particle.position.x);
    list.store(base + POSITION + 1, particle.position.y);
    list.store(base + POSITION + 2, particle.position.z);
    list.store(base + VELOCITY, particle.velocity.x);
    list.store(base + VELOCITY + 1, particle.velocity.y);
    list.store(base + VELOCITY + 2, particle.velocity.z);
    list.store(base + AGE, particle.age);
    list.store(base + LIFETIME, particle.lifetime);
    list.store(base + SIZE_START, particle.size_start);
    list.store(base + SIZE_END, particle.size_end);
    list.store(base + COLOR_START, particle.start_red);
    list.store(base + COLOR_START + 1, particle.start_green);
    list.store(base + COLOR_START + 2, particle.start_blue);
    list.store(base + COLOR_START + ALPHA_LANE, particle.start_alpha);
    list.store(base + COLOR_END, particle.end_red);
    list.store(base + COLOR_END + 1, particle.end_green);
    list.store(base + COLOR_END + 2, particle.end_blue);
    list.store(base + COLOR_END + ALPHA_LANE, particle.end_alpha);
    list.store(base + BIRTH, f32::from_bits(particle.birth));
    list.store(base + KEY, particle.key);
    list.store(base + BLEND, particle.blend);
    list.store(base + STYLE, particle.style);
    list.store(base + ANGLE, particle.angle);
    list.store(base + ANGULAR_SPEED, particle.angular_speed);
    list.store(base + FLIPBOOK_FRAME, particle.flipbook.frame);
    list.store(base + FLIPBOOK_RATE, particle.flipbook.rate);
    list.store(base + FLIPBOOK_COUNT, particle.flipbook.count);
    list.store(base + FLIPBOOK_MODE, particle.flipbook.mode);
    list.store(base + ATLAS_COLUMNS, particle.flipbook.columns);
    list.store(base + ATLAS_ROWS, particle.flipbook.rows);
    list.store(base + TILE_SLOT, particle.flipbook.tile_slot as f32);
    // Owner ids are small: a numeric conversion avoids the denormal bit
    // patterns of the low ids (a bitcast `1` is a subnormal a GPU may flush).
    list.store(base + OWNER, particle.owner as f32);
    store_curve_dst(list, base, particle.curve);
    list.store(base + TRAIL_LENGTH, particle.trail_length as f32);
    list.store(base + TRAIL_COUNT, particle.trail_count as f32);
    list.store(base + TRAIL_HEAD, particle.trail_head as f32);
    let mut word = 0;
    while word < TRAIL_WORDS {
        list.store(base + TRAIL_BASE + word, particle.trail[word as usize]);
        word += 1;
    }
}

/// Store one interior curve key at word `base` of the destination list.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper: it runs only in the GPU module; the device gate in ornis-render executes the lowered WGSL"
fn store_key_dst(list: DstList, base: u32, key: CurveKey) {
    list.store(base + CURVE_KEY_TIME, key.time);
    list.store(base + CURVE_KEY_SIZE, key.size);
    list.store(base + CURVE_KEY_COLOR, key.red);
    list.store(base + CURVE_KEY_COLOR + 1, key.green);
    list.store(base + CURVE_KEY_COLOR + 2, key.blue);
    list.store(base + CURVE_KEY_COLOR + ALPHA_LANE, key.alpha);
}

/// Store the interior curve keys at word `base` of the destination list.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper: it runs only in the GPU module; the device gate in ornis-render executes the lowered WGSL"
fn store_curve_dst(list: DstList, base: u32, curve: Curve) {
    list.store(base + CURVE_COUNT, curve.count);
    store_key_dst(list, base + CURVE_KEYS, curve.key0);
    store_key_dst(list, base + CURVE_KEYS + KEY1, curve.key1);
    store_key_dst(list, base + CURVE_KEYS + KEY2, curve.key2);
    store_key_dst(list, base + CURVE_KEYS + KEY3, curve.key3);
}

/// Load the record at word `base` of the draw list.
///
/// The history ring is left zeroed: only the ribbon stage reads it, and it
/// loads the ring with [`load_trail`]. Loading it here left an empty
/// 32-iteration loop in the billboard and mesh stages (the loads were dead
/// but the loop survived).
#[inline(always)]
pub fn load_draw(list: DrawList, base: u32) -> Particle {
    Particle {
        position: Vec3::new(
            list.load(base + POSITION),
            list.load(base + POSITION + 1),
            list.load(base + POSITION + 2),
        ),
        velocity: Vec3::new(
            list.load(base + VELOCITY),
            list.load(base + VELOCITY + 1),
            list.load(base + VELOCITY + 2),
        ),
        age: list.load(base + AGE),
        lifetime: list.load(base + LIFETIME),
        size_start: list.load(base + SIZE_START),
        size_end: list.load(base + SIZE_END),
        start_red: list.load(base + COLOR_START),
        start_green: list.load(base + COLOR_START + 1),
        start_blue: list.load(base + COLOR_START + 2),
        start_alpha: list.load(base + COLOR_START + ALPHA_LANE),
        end_red: list.load(base + COLOR_END),
        end_green: list.load(base + COLOR_END + 1),
        end_blue: list.load(base + COLOR_END + 2),
        end_alpha: list.load(base + COLOR_END + ALPHA_LANE),
        birth: list.load(base + BIRTH).to_bits(),
        key: list.load(base + KEY),
        blend: list.load(base + BLEND),
        style: list.load(base + STYLE),
        angle: list.load(base + ANGLE),
        angular_speed: list.load(base + ANGULAR_SPEED),
        flipbook: Flipbook {
            frame: list.load(base + FLIPBOOK_FRAME),
            rate: list.load(base + FLIPBOOK_RATE),
            count: list.load(base + FLIPBOOK_COUNT),
            mode: list.load(base + FLIPBOOK_MODE),
            columns: list.load(base + ATLAS_COLUMNS),
            rows: list.load(base + ATLAS_ROWS),
            tile_slot: list.load(base + TILE_SLOT) as u32,
        },
        owner: list.load(base + OWNER) as u32,
        curve: load_curve_draw(list, base),
        trail_length: list.load(base + TRAIL_LENGTH) as u32,
        trail_count: list.load(base + TRAIL_COUNT) as u32,
        trail_head: list.load(base + TRAIL_HEAD) as u32,
        trail: [0.0; TRAIL_WORDS as usize],
    }
}

/// Load one interior curve key at word `base` of the draw list.
#[inline(always)]
// qual:allow(dry, duplicate) reason: "the draw list is a distinct storage type; the translator has no generics to fold it into the source loader"
fn load_key_draw(list: DrawList, base: u32) -> CurveKey {
    CurveKey {
        time: list.load(base + CURVE_KEY_TIME),
        size: list.load(base + CURVE_KEY_SIZE),
        red: list.load(base + CURVE_KEY_COLOR),
        green: list.load(base + CURVE_KEY_COLOR + 1),
        blue: list.load(base + CURVE_KEY_COLOR + 2),
        alpha: list.load(base + CURVE_KEY_COLOR + ALPHA_LANE),
    }
}

/// Load the interior curve keys at word `base` of the draw list.
#[inline(always)]
fn load_curve_draw(list: DrawList, base: u32) -> Curve {
    Curve {
        count: list.load(base + CURVE_COUNT),
        key0: load_key_draw(list, base + CURVE_KEYS),
        key1: load_key_draw(list, base + CURVE_KEYS + KEY1),
        key2: load_key_draw(list, base + CURVE_KEYS + KEY2),
        key3: load_key_draw(list, base + CURVE_KEYS + KEY3),
    }
}

/// Load the history ring of the record at word `base` of the draw list.
///
/// The ribbon stage is the only draw stage that reads the ring; keeping it
/// out of [`load_draw`] keeps the billboard and mesh stages free of it.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper: it runs only in the GPU module; the device gate in ornis-render executes the lowered WGSL"
pub fn load_trail(list: DrawList, base: u32) -> [f32; TRAIL_WORDS as usize] {
    let mut trail = [0.0; TRAIL_WORDS as usize];
    let mut word = 0;
    while word < TRAIL_WORDS {
        trail[word as usize] = list.load(base + TRAIL_BASE + word);
        word += 1;
    }
    trail
}

/// Exchange the [`RECORD_WORDS`] words of the records at `first` and
/// `second` in the destination list.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper: it runs only in the GPU module; the device gate in ornis-render executes the lowered WGSL"
pub fn swap_dst(list: DstList, first: u32, second: u32) {
    let mut word = 0;
    while word < RECORD_WORDS {
        let a = list.load(first + word);
        let b = list.load(second + word);
        list.store(first + word, b);
        list.store(second + word, a);
        word += 1;
    }
}
