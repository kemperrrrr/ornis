// qual:allow(srp, file_length=1167) reason: "one GPU broadphase+narrowphase kernel chain: the grid, candidate, distance and manifold stages share one word contract; splitting them would scatter the layout"
// qual:allow(srp, max_independent_clusters=15) reason: "the closest-point, SAT, feature-distance and manifold helpers are the stages of one broadphase kernel; they share the same storage and record layout"
//! GPU broadphase and narrowphase pair discovery for the AVBD solver.
//!
//! One submission replaces the host's sweep-and-prune plus per-pair distance
//! query for scenes whose geometry the device narrowphase expresses exactly
//! (spheres and oriented boxes). The host stages body/bounds/pin/existing-pair
//! records once, then the device runs:
//!
//! 1. [`cs_main_bp_init`]: grid origin, widest axis and cell width from the
//!    staged positions (no host round trip between stages).
//! 2. [`cs_main_bp_insert`]: atomic fixed-capacity binning of every body along
//!    that axis.
//! 3. [`cs_main_bp_candidates`]: canonical `(i, j)` candidate pairs from the
//!    overlapping bins, one emission per pair.
//! 4. [`cs_main_bp_narrow`]: exact `discover_pair` filters, distance/witness
//!    queries, contact normal, friction, manifold expansion and wake vote,
//!    compacted into a dense discovered-record buffer.
//! 5. [`cs_main_bp_sort_init`] / [`cs_main_bp_sort`]: bitonic sort of the
//!    `(ia, ib)` keys so the host merges discovered pairs in canonical order.
//!
//! Every capacity overflow sets `COUNTER_OVERFLOW`, which makes the host
//! discard the result and fall back to the CPU discovery with an observable
//! counter. All layout constants here are mirrored by assertions in
//! `ornis-physics-gpu-avbd`.
//!
//! Shared bind group layout (`group = 0`):
//!
//! | binding | type | buffer |
//! |---|---|---|
//! | 0 | uniform | [`BroadphaseParams`] |
//! | 1 | `array<atomic<u32>>` | counters + per-cell occupancy |
//! | 2 | `array<f32>` | staged body records |
//! | 3 | `array<u32>` | grid cell slots (body indices) |
//! | 4 | `array<u32>` | candidate pairs / bitonic sort keys |
//! | 5 | `array<u32>` | sorted pin-joint edges |
//! | 6 | `array<f32>` | sorted existing pairs |
//! | 7 | `array<f32>` | compacted discovered records |

use ornis_gpu_shader::AtomicU32;
use ornis_gpu_shader::GpuStruct;
use ornis_gpu_shader::ReadWrite;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::TYPE_TAG_U32;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::floor;
use ornis_gpu_shader::gpu_entry;
use ornis_gpu_shader::length3;

/// Word count of one staged body record.
pub const BODY_WORDS: u32 = 24;
/// World position `xyz`.
pub const BODY_POS: u32 = 0;
/// Conservative bounding radius (exact for spheres and boxes).
pub const BODY_RADIUS: u32 = 3;
/// Orientation quaternion `xyzw`.
pub const BODY_ROT: u32 = 4;
/// Linear velocity `xyz`.
pub const BODY_VEL: u32 = 8;
/// Shape kind: `0` = sphere, `1` = oriented box.
pub const BODY_SHAPE: u32 = 11;
/// Shape parameters: sphere radius, or box half-extents `xyz`.
pub const BODY_PARAM: u32 = 12;
/// Collision layer bits.
pub const BODY_LAYER: u32 = 15;
/// Collision mask bits.
pub const BODY_MASK: u32 = 16;
/// Nonzero for a trigger body.
pub const BODY_TRIGGER: u32 = 17;
/// Nonzero for a sleeping body.
pub const BODY_ASLEEP: u32 = 18;
/// Primary friction coefficient.
pub const BODY_FRICTION: u32 = 19;
/// Transverse friction coefficient (used when `BODY_FRICTION_DIR` is set).
pub const BODY_FRICTION_TRANSVERSE: u32 = 20;
/// Nonzero when the body has an anisotropic friction direction.
pub const BODY_FRICTION_DIR: u32 = 21;

/// Word count of one staged existing-pair record (stored endpoint order).
pub const EXISTING_WORDS: u32 = 8;
/// First endpoint of an existing pair.
pub const EXISTING_A: u32 = 0;
/// Second endpoint of an existing pair.
pub const EXISTING_B: u32 = 1;
/// Stored pair normal `xyz` (warmstart frame).
pub const EXISTING_N: u32 = 2;

/// Word count of one pin-joint edge record.
pub const PIN_EDGE_WORDS: u32 = 2;

/// Word count of one compacted discovered-pair record.
///
/// Header: `ia, ib, trigger, exists, wake_vote, point_count, mu1, mu2,
/// signed, pad, normal[3], pad[3]` (16 words), followed by up to
/// [`MAX_POINTS`] `(ra_local[3], rb_local[3])` contact levers (48 words).
pub const DISCOVERED_WORDS: u32 = 64;
/// Indices of the discovered header fields.
/// First endpoint index.
pub const D_IA: u32 = 0;
/// Second endpoint index.
pub const D_IB: u32 = 1;
/// Nonzero when the pair is a trigger overlap.
pub const D_TRIGGER: u32 = 2;
/// Nonzero when a persistent pair already exists.
pub const D_EXISTS: u32 = 3;
/// Nonzero when the pair votes to wake sleeping bodies.
pub const D_WAKE: u32 = 4;
/// Number of contact lever records in this discovery.
pub const D_POINTS: u32 = 5;
/// Primary friction coefficient.
pub const D_MU1: u32 = 6;
/// Transverse friction coefficient.
pub const D_MU2: u32 = 7;
/// Signed separation distance (negative on penetration).
pub const D_SIGNED: u32 = 8;
/// Contact normal `xyz` (B to A).
pub const D_NORMAL: u32 = 10;
/// First word of the contact lever records.
pub const D_POINTS_OFF: u32 = 16;

/// Maximum contact levers per discovered pair (CPU `MAX_POINTS`).
pub const MAX_POINTS: u32 = 8;
/// Default per-cell occupancy cap (overflow triggers CPU fallback).
pub const DEFAULT_SLOT_CAP: u32 = 16;
/// Minimum number of spatial bins.
pub const MIN_CELLS: u32 = 64;
/// Sentinel used for sort keys past the live discovered count.
pub const SORT_SENTINEL: u32 = u32::MAX;
/// Maximum body count whose `(ia, ib)` key fits in 16+16 bits.
pub const MAX_BODIES: u32 = 65535;

/// Atomic counter word: number of accepted discovered records.
pub const COUNTER_DISCOVERED: u32 = 0;
/// Atomic counter word: number of candidate pairs emitted.
pub const COUNTER_CANDIDATES: u32 = 1;
/// Atomic counter word: nonzero when any stage exceeded its capacity.
pub const COUNTER_OVERFLOW: u32 = 2;
/// Grid descriptor word: widest axis.
pub const COUNTER_AXIS: u32 = 3;
/// Grid descriptor word: `origin` along that axis (`f32` bits).
pub const COUNTER_ORIGIN: u32 = 4;
/// Grid descriptor word: `cell_width` (`f32` bits).
pub const COUNTER_CELL_WIDTH: u32 = 5;
/// Grid descriptor word: number of cells.
pub const COUNTER_CELLS: u32 = 6;
/// First word of the per-cell atomic occupancy counters.
pub const COUNTER_HEADER: u32 = 16;

/// Scalar discovery constants mirrored from `ornis-physics-avbd::rows`.
const HALF: f32 = 0.5;
const MARGIN: f32 = 0.01;
const GEN_MARGIN: f32 = 0.05;
const EXPAND_SLOP: f32 = 0.005;
const POINT_MATCH_DIST: f32 = 0.03;
const WAKE_IMPACT_SPEED: f32 = HALF;
const WAKE_PENETRATION: f32 = 0.01;
const AXIS_REST_LEN2: f32 = 1e-16;
const DEGENERATE_EPS: f32 = 1e-12;
const FACE_AXIS_EPS: f32 = 1e-6;
const DT_STEP: f32 = 1.0 / 60.0;

/// Broadphase uniform: eight `u32` words (32 B).
///
/// Field 7 packs `k_shift | (j_shift << 8)` for the bitonic sort stages.
pub struct BroadphaseParams;

impl GpuStruct for BroadphaseParams {
    /// The broadphase uniform is struct 3 in this shader module.
    const ID: u32 = 3;
    /// `[bodies, pin_edges, existing_pairs, cells, slot_cap,
    /// candidates_cap, sort_capacity, sort_shifts]`.
    const FIELD_TAGS: &'static [u8] = &[TYPE_TAG_U32; 8];
}

#[path = "broadphase_geom.rs"]
mod geom;
#[path = "broadphase_narrow.rs"]
mod narrow;
#[path = "broadphase_sat.rs"]
mod sat;

use geom::{
    WITNESS_WORDS, body_flag, body_param, body_pos, body_rot, body_vel, norm_or, v_dot, v_len2,
    v_neg, v_sub,
};
use narrow::expand_contact_points;
use sat::{box_box, separating_axis, sphere_obb, sphere_sphere};

/// Zero the counter header, bin counters, and derive the grid from staged
/// body positions in one lane.
// qual:api — wasm export declared by `#[gpu_entry]`.
#[gpu_entry(compute(threads(1)))]
// qual:allow(complexity, magic_numbers) reason: "staged body word offsets and counter slots read by grid init"
pub fn cs_main_bp_init(
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<BroadphaseParams>,
    #[gpu(storage_buffer, group = 0, binding = 1)] counters: Storage<AtomicU32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 2)] bodies: Storage<f32, ReadWrite>,
) {
    let cells = params.field_u32::<3>();
    let mut w = 0u32;
    while w < COUNTER_HEADER {
        let old = counters.atomic_add(w, 0u32);
        counters.atomic_add(w, 0u32.wrapping_sub(old));
        w += 1u32;
    }
    w = 0u32;
    while w < cells {
        let old = counters.atomic_add(COUNTER_HEADER + w, 0u32);
        counters.atomic_add(COUNTER_HEADER + w, 0u32.wrapping_sub(old));
        w += 1u32;
    }
    let n = params.field_u32::<0>();
    let mut lo0 = 3.4e38f32;
    let mut lo1 = 3.4e38f32;
    let mut lo2 = 3.4e38f32;
    let mut hi0 = -3.4e38f32;
    let mut hi1 = -3.4e38f32;
    let mut hi2 = -3.4e38f32;
    let mut max_reach = 0.0f32;
    let mut i = 0u32;
    while i < n {
        let at = i * BODY_WORDS + BODY_POS;
        let x = bodies.load(at);
        let y = bodies.load(at + 1u32);
        let z = bodies.load(at + 2u32);
        let reach = bodies.load(i * BODY_WORDS + BODY_RADIUS);
        lo0 = lo0.min(x);
        lo1 = lo1.min(y);
        lo2 = lo2.min(z);
        hi0 = hi0.max(x);
        hi1 = hi1.max(y);
        hi2 = hi2.max(z);
        max_reach = max_reach.max(reach);
        i += 1u32;
    }
    let span0 = hi0 - lo0;
    let span1 = hi1 - lo1;
    let span2 = hi2 - lo2;
    let mut axis = 0u32;
    let mut span = span0;
    let mut lo = lo0;
    if span1 > span {
        axis = 1u32;
        span = span1;
        lo = lo1;
    }
    if span2 > span {
        axis = 2u32;
        span = span2;
        lo = lo2;
    }
    let min_width = 2.0f32 * max_reach + GEN_MARGIN;
    let origin = lo - max_reach - GEN_MARGIN;
    let width = min_width.max((span + 2.0f32 * max_reach + GEN_MARGIN) / (cells as f32));
    counters.atomic_add(COUNTER_AXIS, axis);
    counters.atomic_add(COUNTER_ORIGIN, origin.to_bits());
    counters.atomic_add(COUNTER_CELL_WIDTH, width.to_bits());
    counters.atomic_add(COUNTER_CELLS, cells);
}

/// Cell index of world coordinate `coord`.
fn cell_of(coord: f32, origin: f32, width: f32, cells: u32) -> u32 {
    let raw = floor((coord - origin) / width) as u32;
    raw.min(cells - 1u32)
}

/// Insert every body into its 1D spatial bin with fixed per-bin capacity.
// qual:api — wasm export declared by `#[gpu_entry]`.
#[gpu_entry(compute(threads(64)))]
// qual:allow(complexity, magic_numbers) reason: "bin slot stride of the fixed-capacity grid cell"
pub fn cs_main_bp_insert(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<BroadphaseParams>,
    #[gpu(storage_buffer, group = 0, binding = 1)] counters: Storage<AtomicU32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 2)] bodies: Storage<f32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 3)] grid: Storage<u32, ReadWrite>,
) {
    let n = params.field_u32::<0>();
    if id >= n {
        return;
    }
    let axis = counters.atomic_add(COUNTER_AXIS, 0u32);
    let origin = f32::from_bits(counters.atomic_add(COUNTER_ORIGIN, 0u32));
    let width = f32::from_bits(counters.atomic_add(COUNTER_CELL_WIDTH, 0u32));
    let cells = counters.atomic_add(COUNTER_CELLS, 0u32);
    let slot_cap = params.field_u32::<4>();
    let p = body_pos(&bodies, id);
    let coord = if axis == 0u32 {
        p[0]
    } else if axis == 1u32 {
        p[1]
    } else {
        p[2]
    };
    let cell = cell_of(coord, origin, width, cells);
    let slot = counters.atomic_add(COUNTER_HEADER + cell, 1u32);
    if slot < slot_cap {
        grid.store(cell * slot_cap + slot, id);
    } else {
        counters.atomic_add(COUNTER_OVERFLOW, 1u32);
    }
}

/// Emit canonical `(i, j)` candidate pairs from overlapping bins.
// qual:api — wasm export declared by `#[gpu_entry]`.
#[gpu_entry(compute(threads(64)))]
// qual:allow(complexity, magic_numbers) reason: "neighbour offset and candidate record stride of the grid scan"
pub fn cs_main_bp_candidates(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<BroadphaseParams>,
    #[gpu(storage_buffer, group = 0, binding = 1)] counters: Storage<AtomicU32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 2)] bodies: Storage<f32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 3)] grid: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 4)] candidates: Storage<u32, ReadWrite>,
) {
    let n = params.field_u32::<0>();
    if id >= n {
        return;
    }
    let axis = counters.atomic_add(COUNTER_AXIS, 0u32);
    let origin = f32::from_bits(counters.atomic_add(COUNTER_ORIGIN, 0u32));
    let width = f32::from_bits(counters.atomic_add(COUNTER_CELL_WIDTH, 0u32));
    let cells = counters.atomic_add(COUNTER_CELLS, 0u32);
    let slot_cap = params.field_u32::<4>();
    let candidates_cap = params.field_u32::<5>();
    let p = body_pos(&bodies, id);
    let reach = bodies.load(id * BODY_WORDS + BODY_RADIUS);
    let coord = if axis == 0u32 {
        p[0]
    } else if axis == 1u32 {
        p[1]
    } else {
        p[2]
    };
    let lo = coord - reach - GEN_MARGIN * HALF;
    let hi = coord + reach + GEN_MARGIN * HALF;
    let c0 = cell_of(lo - width, origin, width, cells);
    let c1 = cell_of(hi + width, origin, width, cells);
    let mut c = c0;
    while c <= c1 {
        let occupied = counters.atomic_add(COUNTER_HEADER + c, 0u32).min(slot_cap);
        let mut s = 0u32;
        while s < occupied {
            let j = grid.load(c * slot_cap + s);
            if j > id {
                let slot = counters.atomic_add(COUNTER_CANDIDATES, 1u32);
                if slot < candidates_cap {
                    candidates.store(slot * 2u32, id);
                    candidates.store(slot * 2u32 + 1u32, j);
                } else {
                    counters.atomic_add(COUNTER_OVERFLOW, 1u32);
                }
            }
            s += 1u32;
        }
        if c == c1 {
            break;
        }
        c += 1u32;
    }
}

#[allow(clippy::too_many_arguments)]
/// Run exact narrowphase for one candidate and compact accepted discoveries.
// qual:api — wasm export declared by `#[gpu_entry]`.
#[gpu_entry(compute(threads(64)))]
// qual:allow(complexity, magic_numbers) reason: "discovered record word offsets and candidate slot bounds"
pub fn cs_main_bp_narrow(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<BroadphaseParams>,
    #[gpu(storage_buffer, group = 0, binding = 1)] counters: Storage<AtomicU32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 2)] bodies: Storage<f32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 4)] candidates: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 5)] pin_edges: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 6)] existing: Storage<f32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 7)] discovered: Storage<f32, ReadWrite>,
) {
    let candidate_count = counters
        .atomic_add(COUNTER_CANDIDATES, 0u32)
        .min(params.field_u32::<5>());
    if id < candidate_count {
        let ia = candidates.load(id * 2u32);
        let ib = candidates.load(id * 2u32 + 1u32);
        let at_a = ia * BODY_WORDS;
        let at_b = ib * BODY_WORDS;
        let pos_a = body_pos(&bodies, ia);
        let pos_b = body_pos(&bodies, ib);
        let rot_a = body_rot(&bodies, ia);
        let rot_b = body_rot(&bodies, ib);
        let vel_a = body_vel(&bodies, ia);
        let vel_b = body_vel(&bodies, ib);
        let ra = bodies.load(at_a + BODY_RADIUS);
        let rb = bodies.load(at_b + BODY_RADIUS);
        let shape_a = bodies.load(at_a + BODY_SHAPE).to_bits();
        let shape_b = bodies.load(at_b + BODY_SHAPE).to_bits();
        let half_a = body_param(&bodies, ia);
        let half_b = body_param(&bodies, ib);
        let layer_a = bodies.load(at_a + BODY_LAYER).to_bits();
        let mask_a = bodies.load(at_a + BODY_MASK).to_bits();
        let layer_b = bodies.load(at_b + BODY_LAYER).to_bits();
        let mask_b = bodies.load(at_b + BODY_MASK).to_bits();
        let trigger_a = body_flag(&bodies, at_a + BODY_TRIGGER);
        let trigger_b = body_flag(&bodies, at_b + BODY_TRIGGER);
        let trigger = trigger_a || trigger_b;
        let layers_ok = (layer_a & mask_b) != 0u32 && (layer_b & mask_a) != 0u32;
        let pin_count = params.field_u32::<1>();
        let mut pinned = 0u32;
        let mut p = 0u32;
        while p < pin_count {
            let ea = pin_edges.load(p * PIN_EDGE_WORDS);
            let eb = pin_edges.load(p * PIN_EDGE_WORDS + 1u32);
            if ea == ia && eb == ib {
                pinned = 1u32;
            }
            p += 1u32;
        }
        let delta_center = v_sub(pos_a, pos_b);
        let center_dist = length3(delta_center[0], delta_center[1], delta_center[2]);
        let within_reach = center_dist <= ra + rb + GEN_MARGIN;
        if layers_ok && (trigger || pinned == 0u32) && within_reach {
            let table_words = params.field_u32::<2>();
            let key = ia * (MAX_BODIES + 1u32) + ib;
            let hash = (key.wrapping_mul(0x9E3779B9u32)) ^ (key >> 16u32);
            let mut probe = 0u32;
            let mut existing_idx = u32::MAX;
            while probe < 8u32 {
                let slot = (hash.wrapping_add(probe)) & (table_words - 1u32);
                let at = slot * EXISTING_WORDS;
                let ea = existing.load(at + EXISTING_A).to_bits();
                let eb = existing.load(at + EXISTING_B).to_bits();
                if existing_idx == u32::MAX && ea == ia && eb == ib {
                    existing_idx = slot;
                }
                probe += 1u32;
            }
            let exists = existing_idx != u32::MAX;
            let both_boxes = shape_a == 1u32 && shape_b == 1u32;
            let scratch = params.field_u32::<6>() * DISCOVERED_WORDS + id * WITNESS_WORDS;
            let (box_signed, sat_normal) = separating_axis(
                &discovered,
                scratch,
                pos_a,
                rot_a,
                half_a,
                pos_b,
                rot_b,
                half_b,
            );
            let rel_vel = v_sub(vel_b, vel_a);
            let vel_len = length3(rel_vel[0], rel_vel[1], rel_vel[2]);
            let prefilter_ok =
                !both_boxes || trigger || exists || box_signed <= GEN_MARGIN + vel_len * DT_STEP;
            if prefilter_ok {
                let (dist, pa, pb) = if shape_a == 0u32 && shape_b == 0u32 {
                    sphere_sphere(pos_a, half_a[0], pos_b, half_b[0])
                } else if shape_a == 0u32 && shape_b == 1u32 {
                    sphere_obb(pos_a, half_a[0], pos_b, rot_b, half_b)
                } else if shape_a == 1u32 && shape_b == 0u32 {
                    let (d, x, y) = sphere_obb(pos_b, half_b[0], pos_a, rot_a, half_a);
                    (d, y, x)
                } else {
                    box_box(
                        &discovered,
                        scratch,
                        box_signed,
                        sat_normal,
                        pos_a,
                        rot_a,
                        half_a,
                        pos_b,
                        rot_b,
                        half_b,
                    )
                };
                let signed = if both_boxes { box_signed } else { dist };
                let cap = params.field_u32::<6>();
                if trigger {
                    let normal = [0.0f32, 1.0f32, 0.0f32];
                    let slot = counters.atomic_add(COUNTER_DISCOVERED, 1u32);
                    if slot >= cap {
                        counters.atomic_add(COUNTER_OVERFLOW, 1u32);
                    } else {
                        let base = slot * DISCOVERED_WORDS;
                        discovered.store(base + D_IA, ia as f32);
                        discovered.store(base + D_IB, ib as f32);
                        discovered.store(base + D_TRIGGER, 1.0f32);
                        discovered.store(base + D_EXISTS, 0.0f32);
                        discovered.store(base + D_WAKE, 0.0f32);
                        discovered.store(base + D_POINTS, 0.0f32);
                        discovered.store(base + D_MU1, 0.0f32);
                        discovered.store(base + D_MU2, 0.0f32);
                        discovered.store(base + D_SIGNED, signed);
                        discovered.store(base + D_NORMAL, normal[0]);
                        discovered.store(base + D_NORMAL + 1u32, normal[1]);
                        discovered.store(base + D_NORMAL + 2u32, normal[2]);
                    }
                } else {
                    let mut n = v_sub(pa, pb);
                    if dist < 0.0f32 {
                        n = v_neg(n);
                    }
                    if v_len2(n) < AXIS_REST_LEN2 {
                        n = delta_center;
                    }
                    let mut normal = norm_or(n, [0.0f32, 1.0f32, 0.0f32]);
                    if exists {
                        let at = existing_idx * EXISTING_WORDS + EXISTING_N;
                        let old = [
                            existing.load(at),
                            existing.load(at + 1u32),
                            existing.load(at + 2u32),
                        ];
                        if v_dot(normal, old) < 0.0f32 {
                            normal = v_neg(normal);
                        }
                    } else if v_dot(normal, delta_center) < 0.0f32 {
                        normal = v_neg(normal);
                    }
                    let approach = v_dot(rel_vel, normal).max(0.0f32);
                    let separated = signed > GEN_MARGIN + approach * DT_STEP;
                    if exists || !separated {
                        let dir_a = body_flag(&bodies, at_a + BODY_FRICTION_DIR);
                        let dir_b = body_flag(&bodies, at_b + BODY_FRICTION_DIR);
                        let fa = bodies.load(at_a + BODY_FRICTION);
                        let fa2 = if dir_a {
                            bodies.load(at_a + BODY_FRICTION_TRANSVERSE)
                        } else {
                            bodies.load(at_a + BODY_FRICTION)
                        };
                        let fb = bodies.load(at_b + BODY_FRICTION);
                        let fb2 = if dir_b {
                            bodies.load(at_b + BODY_FRICTION_TRANSVERSE)
                        } else {
                            bodies.load(at_b + BODY_FRICTION)
                        };
                        let mu1 = fa.max(fb).max(0.0f32);
                        let mu2 = fa2.max(fb2).max(0.0f32);
                        let asleep_a = body_flag(&bodies, at_a + BODY_ASLEEP);
                        let asleep_b = body_flag(&bodies, at_b + BODY_ASLEEP);
                        let slot = counters.atomic_add(COUNTER_DISCOVERED, 1u32);
                        if slot >= cap {
                            counters.atomic_add(COUNTER_OVERFLOW, 1u32);
                        } else {
                            let base = slot * DISCOVERED_WORDS;
                            discovered.store(base + D_POINTS, 0.0f32);
                            if !separated {
                                expand_contact_points(
                                    &discovered,
                                    base,
                                    pos_a,
                                    rot_a,
                                    shape_a,
                                    half_a,
                                    ra,
                                    pos_b,
                                    rot_b,
                                    shape_b,
                                    half_b,
                                    rb,
                                    pa,
                                    pb,
                                    normal,
                                    signed,
                                );
                            }
                            let wake = if exists {
                                if (asleep_a || asleep_b) && signed < -WAKE_PENETRATION {
                                    1u32
                                } else {
                                    0u32
                                }
                            } else if signed < -WAKE_PENETRATION {
                                1u32
                            } else {
                                let a_hit = asleep_a && v_dot(rel_vel, normal) > WAKE_IMPACT_SPEED;
                                let b_hit = asleep_b
                                    && v_dot(v_neg(rel_vel), v_neg(normal)) > WAKE_IMPACT_SPEED;
                                if a_hit || b_hit { 1u32 } else { 0u32 }
                            };
                            discovered.store(base + D_IA, ia as f32);
                            discovered.store(base + D_IB, ib as f32);
                            discovered.store(base + D_TRIGGER, 0.0f32);
                            discovered.store(base + D_EXISTS, if exists { 1.0f32 } else { 0.0f32 });
                            discovered.store(base + D_WAKE, wake as f32);
                            discovered.store(base + D_MU1, mu1);
                            discovered.store(base + D_MU2, mu2);
                            discovered.store(base + D_SIGNED, signed);
                            discovered.store(base + D_NORMAL, normal[0]);
                            discovered.store(base + D_NORMAL + 1u32, normal[1]);
                            discovered.store(base + D_NORMAL + 2u32, normal[2]);
                        }
                    }
                }
            }
        }
    }
}

/// Seed the bitonic sort key/origin slots from the compacted discoveries.
// qual:api — wasm export declared by `#[gpu_entry]`.
#[gpu_entry(compute(threads(64)))]
// qual:allow(complexity, magic_numbers) reason: "key record stride and sentinel of the sort buffer"
pub fn cs_main_bp_sort_init(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<BroadphaseParams>,
    #[gpu(storage_buffer, group = 0, binding = 1)] counters: Storage<AtomicU32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 4)] keys: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 7)] discovered: Storage<f32, ReadWrite>,
) {
    let cap = params.field_u32::<6>();
    let count = counters.atomic_add(COUNTER_DISCOVERED, 0u32);
    if id >= cap {
        return;
    }
    let (key, origin) = if id < count {
        let base = id * DISCOVERED_WORDS;
        let ia = discovered.load(base + D_IA) as u32;
        let ib = discovered.load(base + D_IB) as u32;
        (ia * (MAX_BODIES + 1u32) + ib, id)
    } else {
        (SORT_SENTINEL, id)
    };
    keys.store(id * 2u32, key);
    keys.store(id * 2u32 + 1u32, origin);
}

/// One bitonic compare-exchange stage over `[key, origin]` slots.
// qual:api — wasm export declared by `#[gpu_entry]`.
#[gpu_entry(compute(threads(64)))]
// qual:allow(complexity, magic_numbers) reason: "bitonic stage bit fields and key/origin word slots"
pub fn cs_main_bp_sort(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<BroadphaseParams>,
    #[gpu(storage_buffer, group = 0, binding = 4)] keys: Storage<u32, ReadWrite>,
) {
    let cap = params.field_u32::<6>();
    let shifts = params.field_u32::<7>();
    let k_shift = shifts & 0xFFu32;
    let j_shift = (shifts >> 8u32) & 0xFFu32;
    let k = 1u32 << k_shift;
    let j = 1u32 << j_shift;
    let half = cap / 2u32;
    if id >= half {
        return;
    }
    let i = ((id >> j_shift) << (j_shift + 1u32)) | (id & (j - 1u32));
    if i >= cap {
        return;
    }
    let partner = i ^ j;
    let first = i * 2u32;
    let second = partner * 2u32;
    let key_first = keys.load(first);
    let key_second = keys.load(second);
    let ascending = (i & k) == 0u32;
    let exchange = if ascending {
        key_first > key_second
    } else {
        key_first < key_second
    };
    if exchange {
        let orig_first = keys.load(first + 1u32);
        let orig_second = keys.load(second + 1u32);
        keys.store(first, key_second);
        keys.store(first + 1u32, orig_second);
        keys.store(second, key_first);
        keys.store(second + 1u32, orig_first);
    }
}
