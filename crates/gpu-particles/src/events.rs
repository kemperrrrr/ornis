//! Event ring and the sub-emitter spawn kernel.
//!
//! The simulate kernel appends one entry per particle death or depth hit to a
//! bounded ring ([`push_event`]): the entry carries the kind, the birth id of
//! the particle, the owner id of its emitter, its position and its age. The
//! ring lives in a storage buffer, its write cursor and dropped count in the
//! counter buffer; the frame's clear resets both, so the ring holds one
//! frame's events.
//!
//! The sub-emitter kernel consumes the ring in the same frame, as a second
//! pass after the regular spawns: each thread owns one ring slot, keeps the
//! events of its parent emitter and of the configured kinds, and spawns
//! `children per event` particles at the event position. A child's birth id
//! and seed are hashed from the event tag (parent birth, child owner, kind and
//! the parent's age at the event), so they are deterministic even though the
//! ring order is not: two events of one particle, even a bounce that repeats
//! every frame, never produce the same child ids while an earlier child may
//! still be alive.
//!
//! The ring is shared by every sub-emitter of the frame: a parent that
//! produces more events than the ring holds can fill it and starve another
//! parent's events. The overflow is never silent (the drop counter counts
//! every event past the capacity), but a busy effect can lose children of a
//! quiet one.
//!
//! The children reserve slots from the same destination counter the simulate
//! pass left: their slots are `survivors + total_spawns + reservation`, so the
//! args kernel's `min(counter + total_spawns, capacity)` still covers them.

use ornis_gpu_abi::particles::COL_EVENT;
use ornis_gpu_abi::particles::COL_EVENT_CHILD;
use ornis_gpu_abi::particles::COL_FRAME;
use ornis_gpu_abi::particles::COL_LIST;
use ornis_gpu_abi::particles::COL_SPAWN;
use ornis_gpu_abi::particles::EVENT_AGE;
use ornis_gpu_abi::particles::EVENT_BIRTH;
use ornis_gpu_abi::particles::EVENT_DROPS;
use ornis_gpu_abi::particles::EVENT_HEAD;
use ornis_gpu_abi::particles::EVENT_KIND;
use ornis_gpu_abi::particles::EVENT_OWNER;
use ornis_gpu_abi::particles::EVENT_POSITION;
use ornis_gpu_abi::particles::EVENT_RESERVED;
use ornis_gpu_abi::particles::EVENT_WORDS;
use ornis_gpu_abi::particles::RECORD_WORDS;
use ornis_gpu_abi::particles::STREAM_GOLDEN;
use ornis_gpu_shader::AtomicU32;
use ornis_gpu_shader::ReadWrite;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::Vec3;
use ornis_gpu_shader::gpu_entry;

use crate::Params;
use crate::Particle;
use crate::ParticleParams;
use crate::column;
use crate::record::DstList;
use crate::record::store_dst;
use crate::rng::hash_u32;
use crate::simulate::spawn_desc;
use crate::spawn_particle;
use ornis_gpu_shader::Uniform;

/// Event ring of one recording (group 0, binding 9).
pub type EventList = Storage<f32, 0, 9, ReadWrite>;
/// Counter words of the list and the event ring (group 0, binding 3).
pub type CounterList = Storage<AtomicU32, 0, 3, ReadWrite>;

/// Bits of a `u32` shift operand: the event kind is masked with it before the
/// mask bit is built.
const SHIFT_MASK: u32 = 31;

/// The destination counter word of the ping-pong pair.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper: it runs only in the GPU module; the device gate in ornis-render executes the lowered WGSL"
fn write_word(params: Params) -> u32 {
    let (_, counter_write, _, _) = column::<{ COL_LIST }>(params);
    counter_write as u32
}

/// List capacity in records.
#[inline(always)]
fn capacity(params: Params) -> u32 {
    let (capacity, _, _, _) = column::<{ COL_LIST }>(params);
    capacity as u32
}

/// Appends one event of `kind` for `particle` to the ring.
///
/// Every produced event reserves one cursor slot; past the ring capacity the
/// entry is not written (it would clobber an unread one) and the drop counter
/// is bumped instead, so `head = kept + dropped` always holds and the overflow
/// is visible, never silent. A ring capacity of `0` (a frame without
/// sub-emitters) writes nothing at all.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper: it runs only in the GPU module; the device gate in ornis-render executes the lowered WGSL"
pub fn push_event(
    kind: u32,
    particle: Particle,
    params: Params,
    events: EventList,
    counters: CounterList,
) {
    let (_, _, _, capacity_lane) = column::<{ COL_EVENT }>(params);
    // The capacity is a small count stored numerically (not a bitcast).
    let ring_capacity = capacity_lane as u32;
    if ring_capacity > 0 {
        let slot = counters.atomic_add(EVENT_HEAD, 1);
        if slot < ring_capacity {
            let base = slot * EVENT_WORDS;
            events.store(base + EVENT_KIND, kind as f32);
            events.store(base + EVENT_BIRTH, f32::from_bits(particle.birth));
            // Owner ids are small: a numeric conversion avoids the denormal
            // bit patterns of the low ids (a bitcast `1` is a subnormal a GPU
            // may flush).
            events.store(base + EVENT_OWNER, particle.owner as f32);
            events.store(base + EVENT_POSITION, particle.position.x);
            events.store(base + EVENT_POSITION + 1, particle.position.y);
            events.store(base + EVENT_POSITION + 2, particle.position.z);
            // The age separates the repeated events of one particle: a bounce
            // that survives records a collision every frame at a later age.
            events.store(base + EVENT_AGE, particle.age);
            events.store(base + EVENT_RESERVED, 0.0);
        } else {
            counters.atomic_add(EVENT_DROPS, 1);
        }
    }
}

/// Identity of one event consumed by a sub-emitter: the parent birth, the
/// child owner, the event kind and the parent's age at the event, hashed.
///
/// The tag is the birth base of the event's children and the mix into their
/// seed. The age keeps the repeated events of one particle distinct (a bounce
/// that survives records a collision every frame, and the child of the
/// previous frame may still be alive), and every input is deterministic, so
/// the tag is too even though the ring order is not.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper: it runs only in the GPU module; the device gate in ornis-render executes the lowered WGSL"
fn event_tag(birth: u32, child_owner: u32, kind: u32, age_bits: u32) -> u32 {
    hash_u32(
        birth
            ^ child_owner.wrapping_mul(STREAM_GOLDEN)
            ^ kind.wrapping_mul(STREAM_GOLDEN)
            ^ age_bits,
    )
}

/// Spawns the children of one event: `count` particles at `position`, with
/// birth ids and seed derived from the event `tag`.
///
/// The child reserves its slot from the destination counter (`base + index`
/// after the simulate pass) and adds the frame's regular spawn reservation, so
/// its slot continues after every regular spawn. A slot past the capacity is
/// dropped, exactly like a regular spawn.
#[inline(always)]
// qual:allow(srp, max_parameters=7) reason: "one argument per value the children read: the block, both buffers, the event tag/position, the child owner and the count"
// qual:allow(test_quality, untested) reason: "shader helper: it runs only in the GPU module; the device gate in ornis-render executes the lowered WGSL"
fn spawn_children(
    params: Params,
    dst: DstList,
    counters: CounterList,
    tag: u32,
    position: Vec3,
    child_owner: u32,
    count: u32,
) {
    let (_, total_spawns_lane, _, _) = column::<{ COL_SPAWN }>(params);
    let total_spawns = f32::to_bits(total_spawns_lane);
    let (_, _, _, seed_lane) = column::<{ COL_FRAME }>(params);
    let seed = f32::to_bits(seed_lane) ^ tag;
    let limit = capacity(params);
    let mut index = 0;
    while index < count {
        let reserved = counters.atomic_add(write_word(params), 1);
        let slot = reserved + total_spawns;
        if slot < limit {
            let desc = spawn_desc(params, position, seed, child_owner);
            store_dst(
                dst,
                slot * RECORD_WORDS,
                spawn_particle(desc, tag.wrapping_add(index)),
            );
        }
        index += 1;
    }
}

/// Spawns children from the event ring: thread `id` owns ring slot `id` and
/// spawns the configured children when the event belongs to this
/// sub-emitter's parent and its kind is in the mask.
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source attribute, not the macro's export name.
#[gpu_entry(compute(threads(64)))]
pub fn cs_main_subevents(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<ParticleParams>,
    #[gpu(storage_buffer, group = 0, binding = 2)] dst: Storage<f32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 3)] counters: Storage<AtomicU32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 9)] events: Storage<f32, ReadWrite>,
) {
    let (parent_lane, kinds_lane, count_lane, capacity_lane) = column::<{ COL_EVENT }>(params);
    let (child_owner_lane, _, _, _) = column::<{ COL_EVENT_CHILD }>(params);
    // The capacity is a small count stored numerically (not a bitcast).
    let ring_capacity = capacity_lane as u32;
    let head = counters.atomic_add(EVENT_HEAD, 0);
    let live = if head < ring_capacity {
        head
    } else {
        ring_capacity
    };
    if id < live {
        let base = id * EVENT_WORDS;
        let kind = events.load(base + EVENT_KIND) as u32;
        let owner = events.load(base + EVENT_OWNER) as u32;
        let birth = events.load(base + EVENT_BIRTH).to_bits();
        let age_bits = events.load(base + EVENT_AGE).to_bits();
        let position = Vec3::new(
            events.load(base + EVENT_POSITION),
            events.load(base + EVENT_POSITION + 1),
            events.load(base + EVENT_POSITION + 2),
        );
        let parent = parent_lane as u32;
        let kinds = kinds_lane as u32;
        let count = count_lane as u32;
        let owner_id = child_owner_lane as u32;
        if owner == parent {
            let bit = 1u32 << (kind & SHIFT_MASK);
            if (bit & kinds) != 0 {
                let tag = event_tag(birth, owner_id, kind, age_bits);
                spawn_children(params, dst, counters, tag, position, owner_id, count);
            }
        }
    }
}
