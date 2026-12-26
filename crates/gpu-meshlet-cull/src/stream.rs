//! Per-triangle culling of the kept pairs into one triangle stream (#235).
//!
//! The meshlet test keeps or drops a pair of a listed instance and a
//! meshlet as a whole. With the stream on, the pairs it keeps are tested
//! triangle by triangle, and the triangles that can produce a fragment are
//! appended to one index stream the host draws with a single indexed
//! indirect draw:
//!
//! 1. `cs_main_meshlet_stream` is `cs_main_meshlet` that appends a kept pair
//!    to the stream's pairs ([`PAIR_WORDS`] words each: the `PerObject`
//!    index, then the meshlet), counted by the atomic word
//!    [`COUNT_WORD_FIELD`] of the draw buffer. A pair past the room
//!    ([`ROOM_FIELD`]) goes to its meshlet's list instead: the host's list
//!    draw still draws it whole.
//! 2. `cs_main_meshlet_stream_args` (one invocation) clamps the pair count
//!    to the room, stores it after the room's pairs, zeroes the counter for
//!    the next frame, resets the stream's draw record ([`DRAW_WORD_FIELD`]:
//!    no index yet, one instance) and sizes the triangle dispatch — one
//!    workgroup per pair, [`ROW_FIELD`] pairs per workgroup row — into
//!    dispatch record [`SLOT_FIELD`].
//! 3. `cs_main_meshlet_triangles` runs one invocation per triangle slot of
//!    a pair (a meshlet has at most [`WORKGROUP`] triangles). It projects
//!    the triangle's vertices as the g-buffer's vertex stage does and drops
//!    it with `ornis-gpu-triangle-cull`'s tests — degenerate, outside the
//!    frustum, back-facing ([`BACKFACE_FIELD`](crate::BACKFACE_FIELD)), or
//!    covering no pixel centre (with a target width,
//!    [`WIDTH_FIELD`](crate::WIDTH_FIELD)) — each erring toward keeping.
//!    A kept triangle takes three indices of the stream (an atomic add of
//!    three on the record's index count) and writes its corners there as
//!    `pair · MESHLET_VERTICES + corner`: the pair's slot and the corner's
//!    vertex within the meshlet, which the stream's vertex stage decodes.
//!
//! The order of the stream is not fixed (like the lists' instances). The
//! vertex rows ([`STRIDE_FIELD`] `f32` words each, the position first) and
//! the meshlets' topology are read as storage: per meshlet
//! [`TOPOLOGY_WORDS`] words (first vertex, first triangle, triangle count),
//! then from [`TRIANGLES_AT_FIELD`] the triangles (three 8-bit corners per
//! word), then from [`VERTICES_AT_FIELD`] each meshlet's vertices.
//!
//! The projection needs the vertex stage's view-projection
//! ([`VIEW_PROJ_FIELD`](crate::VIEW_PROJ_FIELD)), which the host sets only
//! with a pixel target: without one (a width of `0`, as for a multisampled
//! target) no projection test runs and every non-degenerate triangle of a
//! kept pair stays.
//!
//! A meshlet has at most [`MESHLET_VERTICES`] vertices and [`WORKGROUP`]
//! triangles, each corner below its vertex count; the host checks this
//! when it builds the topology (`meshlet_topology` returns `None`
//! otherwise), since a corner past it would decode to the next pair's
//! slot.
//!
//! # Bindings
//!
//! | group | binding | resource |
//! |---|---|---|
//! | 0 | 0 | [`MeshletParams`] uniform (the level record; the triangles read the first) |
//! | 0 | 1 | `PerObject` records, read as `f32` words |
//! | 0 | 2, 3, 5, 7 | as `cs_main_meshlet` (the stream entry only) |
//! | 0 | 4 | [`MeshletStream`] uniform |
//! | 0 | 6 | the draw buffer: the meshlets' records, the pair count, the stream's record |
//! | 0 | 8 | the args entry only: dispatch args |
//! | 0 | 11 | the stream's pairs, then their clamped count |
//! | 0 | 12 | the triangles only: the meshlets' topology |
//! | 0 | 13 | the triangles only: the vertex rows, read as `f32` words |
//! | 0 | 14 | the triangles only: the stream's indices |
//! | 0 | 15, 18, 22 | `cs_main_meshlet_pairs_stream` only: the walk's pair pass (see [`crate::walk`]) |

use ornis_gpu_shader::AtomicU32;
use ornis_gpu_shader::GpuStruct;
use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::ReadWrite;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::TYPE_TAG_U32;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::gpu_entry;
use ornis_gpu_triangle_cull::{
    Clip, MIN_W, dot_with_bound, facing_margin, guard_band, misses_columns, misses_rows, nearest_w,
    outside_frustum, to_pixel, world_point,
};

use crate::walk::MeshletWalk;
use crate::{
    DISPATCH_WORDS, HALF, MeshletParams, RECORD_WORDS, ROUNDING, W_LANE, WORKGROUP, X_LANE, Y_LANE,
    append, view_proj_row,
};

/// The stream uniform (struct 2, `32` bytes, laid out like the host
/// struct): [`STREAM_WORDS`] `u32`s.
pub struct MeshletStream;

impl GpuStruct for MeshletStream {
    /// The stream uniform is struct 2 (the level record is struct 0, the
    /// two-phase uniform struct 1).
    const ID: u32 = 2;
    /// [`STREAM_WORDS`] `u32`s.
    const FIELD_TAGS: &'static [u8] = &[TYPE_TAG_U32; STREAM_WORDS];
}

/// Words of the stream uniform.
pub const STREAM_WORDS: usize = 8;
/// Field of the pairs' room: a kept pair past it goes to its meshlet's list.
pub const ROOM_FIELD: usize = 0;
/// Field of the pair count's word in the draw buffer.
pub const COUNT_WORD_FIELD: usize = 1;
/// Field of the first word of the stream's draw record (a
/// `DrawIndexedIndirectArgs`) in the draw buffer.
pub const DRAW_WORD_FIELD: usize = 2;
/// Field of the dispatch record the args entry writes the triangle
/// dispatch to.
pub const SLOT_FIELD: usize = 3;
/// Field of the first triangle word in the topology.
pub const TRIANGLES_AT_FIELD: usize = 4;
/// Field of the first meshlet vertex in the topology.
pub const VERTICES_AT_FIELD: usize = 5;
/// Field of the vertex row width in `f32` words.
pub const STRIDE_FIELD: usize = 6;
/// Field of the pairs per workgroup row of the triangle dispatch (at most
/// the device's workgroup limit per dimension).
pub const ROW_FIELD: usize = 7;

/// Words of one stream pair: the `PerObject` index, then the meshlet.
pub const PAIR_WORDS: u32 = 2;
/// Words of one meshlet's topology: its first vertex, its first triangle
/// and its triangle count.
pub const TOPOLOGY_WORDS: u32 = 3;
/// Word of the first triangle in a meshlet's topology.
const TRIANGLE_OFFSET_WORD: u32 = 1;
/// Word of the triangle count in a meshlet's topology.
const TRIANGLE_COUNT_WORD: u32 = 2;
/// Vertex slots of one pair in the stream's indices: the most vertices a
/// meshlet has.
pub const MESHLET_VERTICES: u32 = 64;
/// Bits of one corner in a triangle word.
pub const CORNER_BITS: u32 = 8;
/// Mask of one corner in a triangle word.
const CORNER_MASK: u32 = (1 << CORNER_BITS) - 1;
/// Shift of the third corner in a triangle word.
const THIRD_CORNER_SHIFT: u32 = 2 * CORNER_BITS;
/// Indices of one triangle.
const TRIANGLE_INDICES: u32 = 3;
/// Word of the index count in a draw record.
pub const INDEX_COUNT_WORD: u32 = 0;
/// Word of the instance count in a draw record.
const INSTANCE_COUNT_WORD: u32 = 1;
/// Word of the first index in a draw record.
const FIRST_INDEX_WORD: u32 = 2;
/// Word of the base vertex in a draw record.
const BASE_VERTEX_WORD: u32 = 3;
/// Word of the first instance in a draw record.
const FIRST_INSTANCE_WORD: u32 = 4;
/// Lane of clip `z` in a view-projection column.
const Z_LANE: usize = 2;

/// `cs_main_meshlet` appending a kept pair to the stream's pairs while the
/// room has a slot, else to its meshlet's list.
///
/// Every uniform is read before the first branch, so no read is sunk into
/// one. Bindings: see the module docs.
#[gpu_entry(compute(threads(64)))]
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main_meshlet_stream")]`.
// qual:allow(srp, max_parameters=10) reason: "one parameter per pass binding; `#[gpu_entry]` strips the zero-sized resources, so the compiled entry is `cs_main_meshlet_stream(i32)`"
#[allow(clippy::too_many_arguments)]
pub fn cs_main_meshlet_stream(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<MeshletParams>,
    #[gpu(uniform, group = 0, binding = 4)] stream: Uniform<MeshletStream>,
    #[gpu(storage_buffer, group = 0, binding = 1, read_only)] objects: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 2, read_only)] visible: Storage<u32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 3, read_only)] counts: Storage<u32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 5, read_only)] bounds: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 6)] draw: Storage<AtomicU32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 7)] out: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 11)] pairs: Storage<u32, ReadWrite>,
) {
    let room = stream.field_u32::<ROOM_FIELD>();
    let count_word = stream.field_u32::<COUNT_WORD_FIELD>();
    let (object, meshlet, _, _, list_stride) =
        visible_pair!(id, params, (objects, visible, counts, bounds));
    let pair = (object, meshlet, list_stride);
    stream_or_append(StreamSinks { draw, out, pairs }, pair, (room, count_word));
}

/// Appends the kept pair `(object, meshlet, list_stride)` to the stream's
/// pairs while the room (`room` pairs, counted at word `count_word` of the
/// draw buffer) has a slot, else to its meshlet's list.
// qual:allow(test_quality, untested) reason: "writes GPU bindings; the device gate `tests/meshlet_cull_parity/stream.rs` runs it"
#[inline(always)]
fn stream_or_append(
    sinks: StreamSinks,
    (object, meshlet, list_stride): (u32, u32, u32),
    (room, count_word): (u32, u32),
) {
    // A pair past the room is drawn through its meshlet's list instead.
    let slot = sinks.draw.atomic_add(count_word, 1);
    if slot < room {
        sinks.pairs.store(slot * PAIR_WORDS, object);
        sinks.pairs.store(slot * PAIR_WORDS + 1, meshlet);
        return;
    }
    append((&sinks.draw, &sinks.out), (meshlet, object), list_stride);
}

/// The bindings a kept pair of the stream entries goes to: the draw
/// records (the instance counts, the pair count), the lists, the stream's
/// pairs.
#[derive(Clone, Copy)]
struct StreamSinks {
    /// The draw buffer.
    draw: Storage<AtomicU32, 0, 6, ReadWrite>,
    /// The instance lists.
    out: Storage<u32, 0, 7, ReadWrite>,
    /// The stream's pairs.
    pairs: Storage<u32, 0, 11, ReadWrite>,
}

/// `cs_main_meshlet_stream` over the pairs of the hierarchy walk
/// ([`crate::walk`]): culls walk pair `y · row · WORKGROUP + id` as
/// `cs_main_meshlet` culls a pair past its LOD test (which the walk
/// ran), then appends it to the stream's pairs or
/// its meshlet's list as the stream entry does.
///
/// Every uniform is read before the first branch, so no read is sunk into
/// one. Bindings: see the module docs.
#[gpu_entry(compute(threads(64)))]
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main_meshlet_pairs_stream")]`.
// qual:allow(srp, max_parameters=11) reason: "one parameter per pass binding; `#[gpu_entry]` strips the zero-sized resources, so the compiled entry is `cs_main_meshlet_pairs_stream(i32)`"
#[allow(clippy::too_many_arguments)]
pub fn cs_main_meshlet_pairs_stream(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<MeshletParams>,
    #[gpu(uniform, group = 0, binding = 4)] stream: Uniform<MeshletStream>,
    #[gpu(uniform, group = 0, binding = 15)] walk: Uniform<MeshletWalk>,
    #[gpu(storage_buffer, group = 0, binding = 1, read_only)] objects: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 5, read_only)] bounds: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 6)] draw: Storage<AtomicU32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 7)] out: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 11)] pairs: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 18)] walked: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 22, read_only)] counts: Storage<u32, ReadOnly>,
) {
    let room = stream.field_u32::<ROOM_FIELD>();
    let count_word = stream.field_u32::<COUNT_WORD_FIELD>();
    let (object, meshlet, _, _, list_stride) =
        walked_pair!(id, (params, walk), (objects, bounds, walked, counts));
    let pair = (object, meshlet, list_stride);
    stream_or_append(StreamSinks { draw, out, pairs }, pair, (room, count_word));
}

/// Sets word `at` of the draw buffer to `value`: an atomic add of `0`
/// reading it, then one of the difference (the binding is atomic, and the
/// SDK has no atomic store). Not atomic as a whole: only one invocation
/// may write `at` — the args entry runs one workgroup, and only its first
/// invocation writes.
// qual:allow(test_quality, untested) reason: "writes a GPU binding; the device gate `tests/meshlet_cull_parity/stream.rs` runs it"
#[inline(always)]
fn set_word(draw: &Storage<AtomicU32, 0, 6, ReadWrite>, at: u32, value: u32) {
    let old = draw.atomic_add(at, 0);
    draw.atomic_add(at, value.wrapping_sub(old));
}

/// The workgroups of the triangle dispatch over `pairs` pairs, `row`
/// pairs per row (at least one): `(x, y)`.
#[must_use]
pub fn triangle_groups(pairs: u32, row: u32) -> (u32, u32) {
    let row = if row > 0 { row } else { 1 };
    let x = if pairs < row { pairs } else { row };
    (x, pairs.div_ceil(row))
}

/// Clamps the pair count to the room, stores it after the room's pairs and
/// zeroes the counter, resets the stream's draw record (no index, one
/// instance, everything else `0`) and writes the triangle dispatch
/// ([`triangle_groups`]) into dispatch record [`SLOT_FIELD`]. The host
/// dispatches one workgroup; its first invocation does the work.
///
/// Every uniform is read before the first branch, so no read is sunk into
/// one.
#[gpu_entry(compute(threads(64)))]
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main_meshlet_stream_args")]`.
pub fn cs_main_meshlet_stream_args(
    local: u32,
    #[gpu(uniform, group = 0, binding = 4)] stream: Uniform<MeshletStream>,
    #[gpu(storage_buffer, group = 0, binding = 6)] draw: Storage<AtomicU32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 8)] dispatch: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 11)] pairs: Storage<u32, ReadWrite>,
) {
    let room = stream.field_u32::<ROOM_FIELD>();
    let count_word = stream.field_u32::<COUNT_WORD_FIELD>();
    let draw_word = stream.field_u32::<DRAW_WORD_FIELD>();
    let slot = stream.field_u32::<SLOT_FIELD>();
    let row = stream.field_u32::<ROW_FIELD>();
    if local == 0 {
        let count = draw.atomic_add(count_word, 0);
        draw.atomic_add(count_word, 0u32.wrapping_sub(count));
        let listed = if count < room { count } else { room };
        pairs.store(room * PAIR_WORDS, listed);
        set_word(&draw, draw_word + INDEX_COUNT_WORD, 0);
        set_word(&draw, draw_word + INSTANCE_COUNT_WORD, 1);
        set_word(&draw, draw_word + FIRST_INDEX_WORD, 0);
        set_word(&draw, draw_word + BASE_VERTEX_WORD, 0);
        set_word(&draw, draw_word + FIRST_INSTANCE_WORD, 0);
        let (x, y) = triangle_groups(listed, row);
        let at = slot * DISPATCH_WORDS;
        dispatch.store(at, x);
        dispatch.store(at + 1, y);
        dispatch.store(at + 2, 1);
    }
}

/// Clip position of vertex `vertex` (rows of `stride` words, position
/// first) under the record at `record` and the vertex stage's
/// view-projection, with `ornis-gpu-triangle-cull`'s rounding bound.
// qual:allow(test_quality, untested) reason: "reads GPU bindings; the device gate `tests/meshlet_cull_parity/stream.rs` runs it"
#[inline(always)]
fn project(
    (params, objects): (&Uniform<MeshletParams, 0, 0>, &Storage<f32, 0, 1, ReadOnly>),
    vertices: &Storage<f32, 0, 13, ReadOnly>,
    (record, stride): (u32, u32),
    vertex: u32,
) -> Clip {
    let row = vertex * stride;
    let (x, y, z) = (
        vertices.load(row),
        vertices.load(row + 1),
        vertices.load(row + 2),
    );
    let world = world_point(objects, record, (x, y, z));
    let (x, ex) = dot_with_bound(view_proj_row::<X_LANE>(params), world);
    let (y, ey) = dot_with_bound(view_proj_row::<Y_LANE>(params), world);
    let (z, ez) = dot_with_bound(view_proj_row::<Z_LANE>(params), world);
    let (w, ew) = dot_with_bound(view_proj_row::<W_LANE>(params), world);
    let error = ROUNDING * (ex + ey + ez + 2.0 * ew);
    Clip { x, y, z, w, error }
}

/// Culls triangle slot `x % WORKGROUP` of stream pair
/// `y · ROW_FIELD + x / WORKGROUP` and appends its corners to the stream
/// when it can produce a fragment.
///
/// Each test is its own `if` on one comparison, every one returning early
/// — no boolean is combined or carried across a branch, which the
/// translator cannot lower. Every uniform is read before the first branch,
/// so no read is sunk into one. Bindings: see the module docs.
#[gpu_entry(compute(threads(64)))]
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main_meshlet_triangles")]`.
// qual:allow(srp, max_parameters=9) reason: "one parameter per pass binding; `#[gpu_entry]` strips the zero-sized resources, so the compiled entry is `cs_main_meshlet_triangles(i32)`"
#[allow(clippy::too_many_arguments)]
pub fn cs_main_meshlet_triangles(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<MeshletParams>,
    #[gpu(uniform, group = 0, binding = 4)] stream: Uniform<MeshletStream>,
    #[gpu(storage_buffer, group = 0, binding = 1, read_only)] objects: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 6)] draw: Storage<AtomicU32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 11, read_only)] pairs: Storage<u32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 12, read_only)] topology: Storage<u32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 13, read_only)] vertices: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 14)] indices: Storage<u32, ReadWrite>,
) {
    let room = stream.field_u32::<ROOM_FIELD>();
    let draw_word = stream.field_u32::<DRAW_WORD_FIELD>();
    let triangles_at = stream.field_u32::<TRIANGLES_AT_FIELD>();
    let vertices_at = stream.field_u32::<VERTICES_AT_FIELD>();
    let stride = stream.field_u32::<STRIDE_FIELD>();
    let row = stream.field_u32::<ROW_FIELD>();
    let backface = params.field_u32::<{ crate::BACKFACE_FIELD }>() as f32;
    let width = params.field_u32::<{ crate::WIDTH_FIELD }>();
    let height = params.field_u32::<{ crate::HEIGHT_FIELD }>();
    let size = (width as f32, height as f32);
    let pair = ::ornis_gpu_shader::global_invocation_lane::<1>() * row + id / WORKGROUP;
    let local = id % WORKGROUP;
    if pair >= pairs.load(room * PAIR_WORDS) {
        return;
    }
    let info = pairs.load(pair * PAIR_WORDS + 1) * TOPOLOGY_WORDS;
    if local >= topology.load(info + TRIANGLE_COUNT_WORD) {
        return;
    }
    let corners = topology.load(triangles_at + topology.load(info + TRIANGLE_OFFSET_WORD) + local);
    let c0 = corners & CORNER_MASK;
    let c1 = (corners >> CORNER_BITS) & CORNER_MASK;
    if c0 == c1 {
        return;
    }
    let c2 = (corners >> THIRD_CORNER_SHIFT) & CORNER_MASK;
    if c1 == c2 {
        return;
    }
    if c0 == c2 {
        return;
    }
    // Without a target (a width of `0`) the view-projection is zero: no
    // projection test runs, so no inf or NaN decides a verdict, and every
    // non-degenerate triangle stays.
    if width > 0 {
        let first_vertex = vertices_at + topology.load(info);
        let rows = (pairs.load(pair * PAIR_WORDS) * RECORD_WORDS, stride);
        let bindings = (&params, &objects);
        let a = project(bindings, &vertices, rows, topology.load(first_vertex + c0));
        let b = project(bindings, &vertices, rows, topology.load(first_vertex + c1));
        let c = project(bindings, &vertices, rows, topology.load(first_vertex + c2));
        let reverse_z = params.field_u32::<{ crate::REVERSE_Z_FIELD }>() > 0;
        if outside_frustum(a, b, c, guard_band(size), reverse_z) {
            return;
        }
        if nearest_w(a, b, c) > MIN_W {
            let half = (size.0 * HALF, size.1 * HALF);
            let (a, b, c) = (to_pixel(a, half), to_pixel(b, half), to_pixel(c, half));
            // `0` (both faces drawn) scales the margin: it never drops.
            if facing_margin(a, b, c) * backface < 0.0 {
                return;
            }
            if misses_columns(a, b, c) {
                return;
            }
            if misses_rows(a, b, c) {
                return;
            }
        }
    }
    let at = draw.atomic_add(draw_word + INDEX_COUNT_WORD, TRIANGLE_INDICES);
    let base = pair * MESHLET_VERTICES;
    indices.store(at, base + c0);
    indices.store(at + 1, base + c1);
    indices.store(at + 2, base + c2);
}

#[cfg(test)]
mod tests;
