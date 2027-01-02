// qual:allow(srp, file_length=486) reason: "one GPU broadphase+narrowphase kernel chain: the grid, distance and manifold stages share one word contract; splitting them would scatter the layout"
//! GPU broadphase and narrowphase pair discovery for the AVBD solver.
//!
//! One submission replaces the host's sweep-and-prune plus per-pair distance
//! query for scenes whose geometry the device narrowphase expresses exactly
//! (spheres and oriented boxes). The host stages body/bounds/pin/existing-pair
//! records and, in the same pass over the bodies, the grid descriptor (origin,
//! cell width and per-axis cell counts) that goes into the uniform; the device
//! runs three kernels in one compute pass:
//!
//! 1. [`cs_main_bp_clear`]: zero the counters and per-cell occupancy.
//! 2. [`cs_main_bp_insert`]: atomic fixed-capacity binning of every body into
//!    its 3D cell.
//! 3. [`cs_main_bp_narrow`]: per-body scan of the overlapping cells plus the
//!    exact narrowphase filters, distance/witness queries, contact normal,
//!    friction, manifold expansion and wake vote for every canonical
//!    `(id, j)` neighbour, compacted into a dense discovered-record buffer.
//!    The host applies the canonical `(ia, ib)` ordering to the compacted
//!    records, like the CPU reference does after its own discovery pass.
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
//! | 1 | `array<atomic<u32>>` | counters (discovered, candidates, overflow) |
//! | 2 | `array<f32>` | staged body records |
//! | 3 | `array<u32>` | grid cell slots (body indices) |
//! | 4 | `array<u32>` | sorted pin-joint edges |
//! | 5 | `array<f32>` | staged existing pairs |
//! | 6 | `array<f32>` | compacted discovered records |
//! | 7 | `array<u32>` / `array<atomic<u32>>` | per-cell occupancy counters |

use ornis_gpu_shader::AtomicU32;
use ornis_gpu_shader::GpuStruct;
use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::ReadWrite;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::TYPE_TAG_U32;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::clamp;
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
/// Minimum number of spatial cells allocated for the 3D grid.
pub const MIN_CELLS: u32 = 64;
/// Maximum body count whose `(ia, ib)` key fits in 16+16 bits.
pub const MAX_BODIES: u32 = 65535;

/// Atomic counter word: number of accepted discovered records.
pub const COUNTER_DISCOVERED: u32 = 0;
/// Atomic counter word: number of candidate pairs examined.
pub const COUNTER_CANDIDATES: u32 = 1;
/// Atomic counter word: nonzero when any stage exceeded its capacity.
pub const COUNTER_OVERFLOW: u32 = 2;
/// Word count of the counter header (copied back to the host, only the first
/// three words are meaningful: discovered, candidates, overflow).
pub const COUNTER_HEADER: u32 = 16;

/// Scalar discovery constants mirrored from `ornis-physics-avbd::rows`.
const HALF: f32 = 0.5;
const MARGIN: f32 = 0.01;
/// Margin added around the grid bounds and to the contact generation reach.
pub const GEN_MARGIN: f32 = 0.05;
const EXPAND_SLOP: f32 = 0.005;
const POINT_MATCH_DIST: f32 = 0.03;
const WAKE_IMPACT_SPEED: f32 = HALF;
const WAKE_PENETRATION: f32 = 0.01;
const AXIS_REST_LEN2: f32 = 1e-16;
const DEGENERATE_EPS: f32 = 1e-12;
const FACE_AXIS_EPS: f32 = 1e-6;
const DT_STEP: f32 = 1.0 / 60.0;

/// Word count of the broadphase uniform block (16 `u32`).
pub const UNIFORM_WORDS: usize = 16;
/// Uniform field: body count.
pub const P_BODIES: usize = 0;
/// Uniform field: pin-joint edge count.
pub const P_PIN_EDGES: usize = 1;
/// Uniform field: existing-pair hash-table word count.
pub const P_TABLE_WORDS: usize = 2;
/// Uniform field: grid origin X (`f32` bits).
pub const P_ORIGIN_X: usize = 3;
/// Uniform field: grid origin Y (`f32` bits).
pub const P_ORIGIN_Y: usize = 4;
/// Uniform field: grid origin Z (`f32` bits).
pub const P_ORIGIN_Z: usize = 5;
/// Uniform field: allocated grid cell count (occupancy words zeroed by clear).
pub const P_CELLS: usize = 6;
/// Uniform field: per-cell occupancy cap.
pub const P_SLOT_CAP: usize = 7;
/// Uniform field: largest bounding radius over all staged bodies (`f32` bits).
pub const P_MAX_REACH: usize = 8;
/// Uniform field: discovered-pair capacity.
pub const P_DISCOVERED_CAP: usize = 9;
/// Uniform field: grid cell width (`f32` bits).
pub const P_CELL_WIDTH: usize = 10;
/// Uniform field: grid cell count along X.
pub const P_DIM_X: usize = 11;
/// Uniform field: grid cell count along Y.
pub const P_DIM_Y: usize = 12;
/// Uniform field: grid cell count along Z.
pub const P_DIM_Z: usize = 13;

/// Broadphase uniform: sixteen `u32` words (64 B).
pub struct BroadphaseParams;

impl GpuStruct for BroadphaseParams {
    /// The broadphase uniform is struct 3 in this shader module.
    const ID: u32 = 3;
    /// `[bodies, pin_edges, table_words, origin_x, origin_y, origin_z, cells,
    /// slot_cap, max_reach, discovered_cap, cell_width, dim_x, dim_y, dim_z,
    /// 0, 0]`.
    const FIELD_TAGS: &'static [u8] = &[TYPE_TAG_U32; UNIFORM_WORDS];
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

/// Cell coordinate of world coordinate `coord` along one axis, clamped to
/// `[0, dim - 1]`. The float clamp keeps negative coordinates from relying on
/// a float-to-uint cast of a negative value.
fn cell_coord(coord: f32, origin: f32, width: f32, dim: u32) -> u32 {
    let last = (dim - 1u32) as f32;
    let raw = clamp(floor((coord - origin) / width), 0.0f32, last);
    raw as u32
}

/// Linear index of cell `(ix, iy, iz)` in the dense 3D grid.
fn cell_index(ix: u32, iy: u32, iz: u32, dim_x: u32, dim_y: u32) -> u32 {
    (iz * dim_y + iy) * dim_x + ix
}

/// Zero the grid counters and per-cell occupancy before a discovery pass.
///
/// Runs as the first dispatch of the compute pass, so the host never uploads
/// zeroed counter or occupancy buffers.
// qual:api — wasm export declared by `#[gpu_entry]`.
#[gpu_entry(compute(threads(64)))]
pub fn cs_main_bp_clear(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<BroadphaseParams>,
    #[gpu(storage_buffer, group = 0, binding = 1)] counters: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 7)] occupancy: Storage<u32, ReadWrite>,
) {
    let cells = params.field_u32::<P_CELLS>();
    if id < COUNTER_HEADER {
        counters.store(id, 0u32);
    } else {
        let cell = id - COUNTER_HEADER;
        if cell < cells {
            occupancy.store(cell, 0u32);
        }
    }
}

/// Insert every body into its 3D spatial cell with fixed per-cell capacity.
// qual:api — wasm export declared by `#[gpu_entry]`.
#[gpu_entry(compute(threads(64)))]
pub fn cs_main_bp_insert(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<BroadphaseParams>,
    #[gpu(storage_buffer, group = 0, binding = 1)] counters: Storage<AtomicU32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 2, read_only)] bodies: Storage<f32>,
    #[gpu(storage_buffer, group = 0, binding = 3)] grid: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 7)] occupancy: Storage<AtomicU32, ReadWrite>,
) {
    let n = params.field_u32::<P_BODIES>();
    if id >= n {
        return;
    }
    let ox = f32::from_bits(params.field_u32::<P_ORIGIN_X>());
    let oy = f32::from_bits(params.field_u32::<P_ORIGIN_Y>());
    let oz = f32::from_bits(params.field_u32::<P_ORIGIN_Z>());
    let width = f32::from_bits(params.field_u32::<P_CELL_WIDTH>());
    let dim_x = params.field_u32::<P_DIM_X>();
    let dim_y = params.field_u32::<P_DIM_Y>();
    let dim_z = params.field_u32::<P_DIM_Z>();
    let slot_cap = params.field_u32::<P_SLOT_CAP>();
    let p = body_pos(&bodies, id);
    let ix = cell_coord(p[0], ox, width, dim_x);
    let iy = cell_coord(p[1], oy, width, dim_y);
    let iz = cell_coord(p[2], oz, width, dim_z);
    let cell = cell_index(ix, iy, iz, dim_x, dim_y);
    let slot = occupancy.atomic_add(cell, 1u32);
    if slot < slot_cap {
        grid.store(cell * slot_cap + slot, id);
    } else {
        counters.atomic_add(COUNTER_OVERFLOW, 1u32);
    }
}

/// Whether `(ia, ib)` (canonical `ia < ib`) is a staged pin-joint edge.
///
/// Edges are sorted by `(a, b)`, so a lower-bound binary search lands on the
/// first edge with `a >= ia` and only edges with `a == ia` can match.
fn pin_edge_exists(pin_edges: &Storage<u32, 0, 4, ReadOnly>, count: u32, ia: u32, ib: u32) -> bool {
    let mut lo = 0u32;
    let mut hi = count;
    while lo < hi {
        let mid = (lo + hi) / 2u32;
        if pin_edges.load(mid * PIN_EDGE_WORDS) < ia {
            lo = mid + 1u32;
        } else {
            hi = mid;
        }
    }
    let mut i = lo;
    while i < count {
        if pin_edges.load(i * PIN_EDGE_WORDS) != ia {
            return false;
        }
        if pin_edges.load(i * PIN_EDGE_WORDS + 1u32) == ib {
            return true;
        }
        i += 1u32;
    }
    false
}

#[allow(clippy::too_many_arguments)]
/// Scan overlapping cells and run exact narrowphase on every canonical
/// `(i, j)` neighbour, compacting accepted discoveries.
///
/// Candidate generation and narrowphase share one kernel: each lane owns one
/// body, scans its overlapping cells, counts the candidates it examines and
/// emits accepted discoveries directly, so no candidate list is materialised
/// between stages.
// qual:api — wasm export declared by `#[gpu_entry]`.
#[gpu_entry(compute(threads(64)))]
// qual:allow(complexity, magic_numbers) reason: "discovered record word offsets, bin stride and candidate bounds of the fused scan"
pub fn cs_main_bp_narrow(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<BroadphaseParams>,
    #[gpu(storage_buffer, group = 0, binding = 1)] counters: Storage<AtomicU32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 2, read_only)] bodies: Storage<f32>,
    #[gpu(storage_buffer, group = 0, binding = 3, read_only)] grid: Storage<u32>,
    #[gpu(storage_buffer, group = 0, binding = 4, read_only)] pin_edges: Storage<u32>,
    #[gpu(storage_buffer, group = 0, binding = 5, read_only)] existing: Storage<f32>,
    #[gpu(storage_buffer, group = 0, binding = 6)] discovered: Storage<f32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 7, read_only)] occupancy: Storage<u32>,
) {
    let n = params.field_u32::<P_BODIES>();
    let body = id;
    let mut local_candidates = 0u32;
    if body < n {
        let ox = f32::from_bits(params.field_u32::<P_ORIGIN_X>());
        let oy = f32::from_bits(params.field_u32::<P_ORIGIN_Y>());
        let oz = f32::from_bits(params.field_u32::<P_ORIGIN_Z>());
        let width = f32::from_bits(params.field_u32::<P_CELL_WIDTH>());
        let dim_x = params.field_u32::<P_DIM_X>();
        let dim_y = params.field_u32::<P_DIM_Y>();
        let dim_z = params.field_u32::<P_DIM_Z>();
        let slot_cap = params.field_u32::<P_SLOT_CAP>();
        let max_reach = f32::from_bits(params.field_u32::<P_MAX_REACH>());
        let p = body_pos(&bodies, body);
        let reach = bodies.load(body * BODY_WORDS + BODY_RADIUS);
        // A neighbour within reach satisfies
        // `|coord_b - coord| <= reach + reach_b + GEN_MARGIN <= reach + max_reach + GEN_MARGIN`
        // on every axis, and bodies are binned by their centre coordinate, so
        // this cell box covers every candidate exactly.
        let span = reach + max_reach + GEN_MARGIN;
        let ix0 = cell_coord(p[0] - span, ox, width, dim_x);
        let ix1 = cell_coord(p[0] + span, ox, width, dim_x);
        let iy0 = cell_coord(p[1] - span, oy, width, dim_y);
        let iy1 = cell_coord(p[1] + span, oy, width, dim_y);
        let iz0 = cell_coord(p[2] - span, oz, width, dim_z);
        let iz1 = cell_coord(p[2] + span, oz, width, dim_z);
        let ia = body;
        let at_a = ia * BODY_WORDS;
        let mut iz = iz0;
        while iz <= iz1 {
            let mut iy = iy0;
            while iy <= iy1 {
                let mut ix = ix0;
                while ix <= ix1 {
                    let c = cell_index(ix, iy, iz, dim_x, dim_y);
                    let occupied = occupancy.load(c).min(slot_cap);
                    let mut s = 0u32;
                    while s < occupied {
                        let ib = grid.load(c * slot_cap + s);
                        if ib > body {
                            local_candidates += 1u32;
                            let at_b = ib * BODY_WORDS;
                            let pos_b = body_pos(&bodies, ib);
                            let rb = bodies.load(at_b + BODY_RADIUS);
                            let delta_center = v_sub(p, pos_b);
                            let center_dist =
                                length3(delta_center[0], delta_center[1], delta_center[2]);
                            if center_dist <= reach + rb + GEN_MARGIN {
                                let layer_a = bodies.load(at_a + BODY_LAYER).to_bits();
                                let mask_a = bodies.load(at_a + BODY_MASK).to_bits();
                                let layer_b = bodies.load(at_b + BODY_LAYER).to_bits();
                                let mask_b = bodies.load(at_b + BODY_MASK).to_bits();
                                let trigger = body_flag(&bodies, at_a + BODY_TRIGGER)
                                    || body_flag(&bodies, at_b + BODY_TRIGGER);
                                let layers_ok =
                                    (layer_a & mask_b) != 0u32 && (layer_b & mask_a) != 0u32;
                                let pinned = pin_edge_exists(
                                    &pin_edges,
                                    params.field_u32::<P_PIN_EDGES>(),
                                    ia,
                                    ib,
                                );
                                if layers_ok && (trigger || !pinned) {
                                    let pos_a = p;
                                    let rot_a = body_rot(&bodies, ia);
                                    let rot_b = body_rot(&bodies, ib);
                                    let vel_a = body_vel(&bodies, ia);
                                    let vel_b = body_vel(&bodies, ib);
                                    let ra = reach;
                                    let shape_a = bodies.load(at_a + BODY_SHAPE).to_bits();
                                    let shape_b = bodies.load(at_b + BODY_SHAPE).to_bits();
                                    let half_a = body_param(&bodies, ia);
                                    let half_b = body_param(&bodies, ib);
                                    let table_words = params.field_u32::<P_TABLE_WORDS>();
                                    let key = ia * (MAX_BODIES + 1u32) + ib;
                                    let hash = (key.wrapping_mul(0x9E3779B9u32)) ^ (key >> 16u32);
                                    // Linear probing: the first empty slot ends the chain, and a match
                                    // is unique, so a hit or an empty slot stops the probe early.
                                    let mut probe = 0u32;
                                    let mut existing_idx = u32::MAX;
                                    while probe < 8u32 {
                                        let slot =
                                            (hash.wrapping_add(probe)) & (table_words - 1u32);
                                        let at = slot * EXISTING_WORDS;
                                        let ea = existing.load(at + EXISTING_A).to_bits();
                                        if ea == u32::MAX {
                                            break;
                                        }
                                        let eb = existing.load(at + EXISTING_B).to_bits();
                                        if ea == ia && eb == ib {
                                            existing_idx = slot;
                                            break;
                                        }
                                        probe += 1u32;
                                    }
                                    let exists = existing_idx != u32::MAX;
                                    let both_boxes = shape_a == 1u32 && shape_b == 1u32;
                                    let scratch = params.field_u32::<P_DISCOVERED_CAP>()
                                        * DISCOVERED_WORDS
                                        + id * WITNESS_WORDS;
                                    // Only box-box pairs need the SAT gap and axis; sphere-involving
                                    // pairs use the exact sphere query below and the SAT is skipped.
                                    let (box_signed, sat_normal) = if both_boxes {
                                        separating_axis(
                                            &discovered,
                                            scratch,
                                            pos_a,
                                            rot_a,
                                            half_a,
                                            pos_b,
                                            rot_b,
                                            half_b,
                                        )
                                    } else {
                                        (0.0f32, [0.0f32, 0.0f32, 0.0f32])
                                    };
                                    let rel_vel = v_sub(vel_b, vel_a);
                                    let vel_len = length3(rel_vel[0], rel_vel[1], rel_vel[2]);
                                    let prefilter_ok = !both_boxes
                                        || trigger
                                        || exists
                                        || box_signed <= GEN_MARGIN + vel_len * DT_STEP;
                                    if prefilter_ok {
                                        let (dist, pa, pb) = if shape_a == 0u32 && shape_b == 0u32 {
                                            sphere_sphere(pos_a, half_a[0], pos_b, half_b[0])
                                        } else if shape_a == 1u32 && shape_b == 1u32 {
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
                                        } else {
                                            // Single sphere-vs-OBB call site: keeps one inlined copy
                                            // of the query and lets the warp evaluate both argument
                                            // orders together instead of serially.
                                            let a_sphere = shape_a == 0u32;
                                            let (sp_pos, sp_r, bx_pos, bx_rot, bx_half) =
                                                if a_sphere {
                                                    (pos_a, half_a[0], pos_b, rot_b, half_b)
                                                } else {
                                                    (pos_b, half_b[0], pos_a, rot_a, half_a)
                                                };
                                            let (d, sp_p, bx_p) =
                                                sphere_obb(sp_pos, sp_r, bx_pos, bx_rot, bx_half);
                                            if a_sphere {
                                                (d, sp_p, bx_p)
                                            } else {
                                                (d, bx_p, sp_p)
                                            }
                                        };
                                        let signed = if both_boxes { box_signed } else { dist };
                                        let cap = params.field_u32::<P_DISCOVERED_CAP>();
                                        if trigger {
                                            let normal = [0.0f32, 1.0f32, 0.0f32];
                                            let slot =
                                                counters.atomic_add(COUNTER_DISCOVERED, 1u32);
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
                                            let separated =
                                                signed > GEN_MARGIN + approach * DT_STEP;
                                            if exists || !separated {
                                                let dir_a =
                                                    body_flag(&bodies, at_a + BODY_FRICTION_DIR);
                                                let dir_b =
                                                    body_flag(&bodies, at_b + BODY_FRICTION_DIR);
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
                                                let asleep_a =
                                                    body_flag(&bodies, at_a + BODY_ASLEEP);
                                                let asleep_b =
                                                    body_flag(&bodies, at_b + BODY_ASLEEP);
                                                let slot =
                                                    counters.atomic_add(COUNTER_DISCOVERED, 1u32);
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
                                                        if (asleep_a || asleep_b)
                                                            && signed < -WAKE_PENETRATION
                                                        {
                                                            1u32
                                                        } else {
                                                            0u32
                                                        }
                                                    } else if signed < -WAKE_PENETRATION {
                                                        1u32
                                                    } else {
                                                        let a_hit = asleep_a
                                                            && v_dot(rel_vel, normal)
                                                                > WAKE_IMPACT_SPEED;
                                                        let b_hit = asleep_b
                                                            && v_dot(v_neg(rel_vel), v_neg(normal))
                                                                > WAKE_IMPACT_SPEED;
                                                        if a_hit || b_hit { 1u32 } else { 0u32 }
                                                    };
                                                    discovered.store(base + D_IA, ia as f32);
                                                    discovered.store(base + D_IB, ib as f32);
                                                    discovered.store(base + D_TRIGGER, 0.0f32);
                                                    discovered.store(
                                                        base + D_EXISTS,
                                                        if exists { 1.0f32 } else { 0.0f32 },
                                                    );
                                                    discovered.store(base + D_WAKE, wake as f32);
                                                    discovered.store(base + D_MU1, mu1);
                                                    discovered.store(base + D_MU2, mu2);
                                                    discovered.store(base + D_SIGNED, signed);
                                                    discovered.store(base + D_NORMAL, normal[0]);
                                                    discovered
                                                        .store(base + D_NORMAL + 1u32, normal[1]);
                                                    discovered
                                                        .store(base + D_NORMAL + 2u32, normal[2]);
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        s += 1u32;
                    }
                    ix += 1u32;
                }
                iy += 1u32;
            }
            iz += 1u32;
        }
        if local_candidates > 0u32 {
            counters.atomic_add(COUNTER_CANDIDATES, local_candidates);
        }
    }
}
