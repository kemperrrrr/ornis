//! Meshlet culling of the shared mesh batch (#235, stage 2) for the stable
//! Rust → LLVM IR path.
//!
//! The instance culler (`ornis-gpu-shaders`) leaves, per detail level, a
//! region of visible instance slots and their count. This kernel takes one
//! level: one invocation per pair of a listed instance (`x`) and a meshlet
//! of the level (`y`, one workgroup row per meshlet). A pair is dropped when
//! its meshlet
//!
//! * **lies outside the frustum** — the meshlet's bounding sphere, carried
//!   into the world by the instance's model matrix (radius times the
//!   largest column length), lies wholly beyond one of the six planes;
//! * **faces away** — every triangle of the meshlet faces away from the
//!   eye by its normal cone (`dot(c − e, axis) ≥ cutoff · |c − e| + r`,
//!   meshoptimizer's form, evaluated in object space with the eye carried
//!   back through the inverse model matrix). Only when the level's colour
//!   pipelines cull back faces ([`BACKFACE_FIELD`]), and never for a
//!   mirrored instance (negative determinant: the rasterizer sees its
//!   winding flipped).
//!
//! Both tests err toward keeping: the sphere grows by [`SPHERE_SLACK`] of
//! its radius plus a bound on the rounding of its world position
//! ([`ROUNDING`] times the magnitudes of the summed terms), and the cone
//! test needs a margin of [`CONE_SLACK`] of the distance.
//!
//! A kept pair takes the next output slot (one atomic counter shared by
//! every level, so one draw covers them all) and writes
//!
//! * its slot record: the instance's `PerObject` index and the meshlet's
//!   index ([`SLOT_WORDS`] words);
//! * its index block: three indices per triangle of the meshlet (at most
//!   [`BLOCK_INDICES`]), `slot · MAX_VERTICES + local` for each corner,
//!   at the next free index (a second atomic counter, the draw's index
//!   count, word [`INDEX_COUNT_WORD`] of the draw record). The blocks lie
//!   back to back in no fixed order, and the draw covers exactly the
//!   meshlets' triangles. The vertex stage splits an index back into the
//!   slot and the meshlet-local vertex, so corners a meshlet shares stay
//!   shared in the post-transform cache.
//!
//! Past [`CAPACITY_FIELD`] slots a kept pair is dropped and the draw does
//! not grow: the index count counts only written blocks.
//!
//! # Dispatch size
//!
//! A region holds room for every instance, but a frame lists far fewer.
//! `cs_main_meshlet_args` (one invocation per record) sizes each record's dispatch from
//! the level's listed count on the GPU — [`listed_groups`] workgroups of
//! instances along `x`, the record's meshlets along `y` — into the
//! dispatch buffer the host then dispatches `cs_main_meshlet` from indirectly.
//!
//! # Bindings
//!
//! | group | binding | resource |
//! |---|---|---|
//! | 0 | 0 | [`MeshletParams`] uniform (one record per level, dynamic offset) |
//! | 0 | 1 | `PerObject` records, read as `f32` words |
//! | 0 | 2 | the instance culler's visible slots |
//! | 0 | 3 | the instance culler's indirect args (the level's count) |
//! | 0 | 4 | meshlet words: [`META_WORDS`] per meshlet, then the packed triangles and the vertex indices |
//! | 0 | 5 | meshlet bounds: [`BOUNDS_WORDS`] `f32`s per meshlet |
//! | 0 | 6 | the draw record and the slot counter (atomic) |
//! | 0 | 7 | output: the slot records, then the index blocks |
//! | 0 | 8 | `cs_main_meshlet_args` only: the indirect dispatch args, [`DISPATCH_WORDS`] per record |

#![no_std]
#![warn(missing_docs)]

use ornis_gpu_shader::AtomicU32;
use ornis_gpu_shader::GpuStruct;
use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::ReadWrite;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::TYPE_TAG_U32;
use ornis_gpu_shader::TYPE_TAG_VEC4;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::global_invocation_lane;
use ornis_gpu_shader::gpu_entry;

mod geometry;

use geometry::{Bounds, Model, cone_margin, outside_frustum};

/// One level's dispatch record (`160` bytes, laid out like the host struct):
/// six frustum planes and the eye as `vec4`s, then [`PARAMS_WORDS`] `u32`s.
pub struct MeshletParams;

impl GpuStruct for MeshletParams {
    /// The per-level uniform is struct 0.
    const ID: u32 = 0;
    /// Seven `vec4`s, then the `u32` fields and their padding.
    const FIELD_TAGS: &'static [u8] = &[
        TYPE_TAG_VEC4,
        TYPE_TAG_VEC4,
        TYPE_TAG_VEC4,
        TYPE_TAG_VEC4,
        TYPE_TAG_VEC4,
        TYPE_TAG_VEC4,
        TYPE_TAG_VEC4,
        TYPE_TAG_U32,
        TYPE_TAG_U32,
        TYPE_TAG_U32,
        TYPE_TAG_U32,
        TYPE_TAG_U32,
        TYPE_TAG_U32,
        TYPE_TAG_U32,
        TYPE_TAG_U32,
        TYPE_TAG_U32,
        TYPE_TAG_U32,
        TYPE_TAG_U32,
        TYPE_TAG_U32,
    ];
}

/// `u32` words after the seven `vec4`s of [`MeshletParams`]: ten fields
/// and two of padding.
pub const PARAMS_WORDS: usize = 12;
/// Field of the world-space eye (`vec4`, `w` unused); fields `0..6` are the
/// normalized frustum planes (`xyz` normal, `w` distance).
pub const EYE_FIELD: usize = 6;
/// Field of the level's first slot in the visible list.
pub const REGION_FIRST_FIELD: usize = 7;
/// Field of the word of the level's instance count in the culler's args.
pub const COUNT_WORD_FIELD: usize = 8;
/// Field of the region size: a count past it is clamped (the culler counts
/// the instances it could not store too).
pub const REGION_FIELD: usize = 9;
/// Field of the level's first meshlet.
pub const FIRST_MESHLET_FIELD: usize = 10;
/// Field of the level's meshlet count (the dispatch's `y` size).
pub const MESHLETS_FIELD: usize = 11;
/// Field of the output's slot capacity.
pub const CAPACITY_FIELD: usize = 12;
/// Field of the back-face switch: `1` when every colour pipeline drawing
/// the meshlets culls back faces (and the projection is a perspective one),
/// `0` skips the cone test.
pub const BACKFACE_FIELD: usize = 13;
/// Field of the output word where the index blocks start.
pub const INDICES_FIELD: usize = 14;
/// Field of the record's index: `cs_main_meshlet_args` writes its dispatch args from
/// word `record · DISPATCH_WORDS`.
pub const RECORD_FIELD: usize = 15;
/// Field of the device's workgroup limit per dispatch dimension.
pub const GROUP_LIMIT_FIELD: usize = 16;

/// Invocations of one `cs_main_meshlet` workgroup (along `x`, listed instances).
pub const WORKGROUP: u32 = 64;
/// Words of one indirect dispatch: the workgroups along `x`, `y`, `z`.
pub const DISPATCH_WORDS: u32 = 3;

/// Words of one `PerObject` record (208 bytes).
pub const RECORD_WORDS: u32 = 52;
/// Words per matrix column.
const COLUMN_WORDS: u32 = 4;
/// Column of the model matrix's `x` axis.
const X_COLUMN: u32 = 0;
/// Column of the `y` axis.
const Y_COLUMN: u32 = 1;
/// Column of the `z` axis.
const Z_COLUMN: u32 = 2;
/// Column of the translation.
const W_COLUMN: u32 = 3;

/// Words of one meshlet's record at the front of the meshlet words.
pub const META_WORDS: u32 = 4;
/// Word of a meshlet record holding the first word of its vertex indices.
// qual:api — layout the g-buffer's meshlet vertex entry reads (a separate
// shader crate); the renderer's host tests pin the two against each other.
pub const VERTEX_WORD: u32 = 0;
/// Word of a meshlet record holding its vertex count.
// qual:api — part of the record layout the renderer writes; no shader reads it.
pub const VERTEX_COUNT_WORD: u32 = 1;
/// Word of a meshlet record holding the first word of its triangles.
pub const TRIANGLE_WORD: u32 = 2;
/// Word of a meshlet record holding its triangle count.
pub const TRIANGLE_COUNT_WORD: u32 = 3;
/// Bits of one local index inside a packed triangle word
/// (`a | b << 8 | c << 16`).
pub const LOCAL_BITS: u32 = 8;
/// Mask of one local index.
const LOCAL_MASK: u32 = (1 << LOCAL_BITS) - 1;

/// `f32` words of one meshlet's bounds: the sphere centre and radius, then
/// the cone axis and cutoff.
pub const BOUNDS_WORDS: u32 = 8;
/// Word of the radius in a meshlet's bounds.
const RADIUS_WORD: u32 = 3;
/// Word of the cone axis in a meshlet's bounds.
const AXIS_WORD: u32 = 4;
/// Word of the cone cutoff in a meshlet's bounds.
const CUTOFF_WORD: u32 = 7;

/// Word of the draw's index count in the draw record (a
/// `DrawIndexedIndirectArgs`, then the slot counter): also the counter
/// the index blocks are allocated from.
pub const INDEX_COUNT_WORD: u32 = 0;
/// Word of the slot counter after the draw record.
pub const SLOT_COUNTER_WORD: u32 = 5;
/// Words of one slot record: the `PerObject` index, then the meshlet.
pub const SLOT_WORDS: u32 = 2;

/// Triangles of one index block (a meshlet holds at most this many).
pub const MAX_TRIANGLES: u32 = 64;
/// Vertex numbers one slot owns in the index space (a meshlet references
/// at most this many vertices).
pub const MAX_VERTICES: u32 = 64;
/// Indices of the longest block (a meshlet of [`MAX_TRIANGLES`]).
// qual:api — the host sizes the output's index room by it; the renderer's
// host tests pin the two against each other.
pub const BLOCK_INDICES: u32 = MAX_TRIANGLES * TRIANGLE_CORNERS;
/// Corners of one triangle.
const TRIANGLE_CORNERS: u32 = 3;

/// Growth of a world sphere's radius for the rounding of the meshlet's
/// sphere and of the radius scale.
pub const SPHERE_SLACK: f32 = 1.0 / 256.0;
/// Bound on the rounding of a world position or a plane distance, per unit
/// of the magnitudes of the summed terms (`16 · 2⁻²⁴`).
pub const ROUNDING: f32 = 1.0 / 1_048_576.0;
/// Margin of the cone test, relative to the eye's distance plus the radius.
pub const CONE_SLACK: f32 = 1.0 / 128.0;

/// The model matrix of the record at word `record`.
// qual:allow(test_quality, untested) reason: "reads a GPU binding; the device gate `tests/meshlet_cull_parity.rs` runs it"
#[inline(always)]
fn load_model(objects: &Storage<f32, 0, 1, ReadOnly>, record: u32) -> Model {
    let column = |index: u32| {
        let at = record + index * COLUMN_WORDS;
        (objects.load(at), objects.load(at + 1), objects.load(at + 2))
    };
    Model {
        x: column(X_COLUMN),
        y: column(Y_COLUMN),
        z: column(Z_COLUMN),
        w: column(W_COLUMN),
    }
}

/// The bounds of the meshlet whose bounds start at word `base`.
// qual:allow(test_quality, untested) reason: "reads a GPU binding; the device gate `tests/meshlet_cull_parity.rs` runs it"
#[inline(always)]
fn load_bounds(bounds: &Storage<f32, 0, 5, ReadOnly>, base: u32) -> Bounds {
    let triple = |at: u32| (bounds.load(at), bounds.load(at + 1), bounds.load(at + 2));
    Bounds {
        center: triple(base),
        radius: bounds.load(base + RADIUS_WORD),
        axis: triple(base + AXIS_WORD),
        cutoff: bounds.load(base + CUTOFF_WORD),
    }
}

/// Write the `triangle_count` triangles of the meshlet whose triangles
/// start at word `triangle_word` from output word `first_index`,
/// numbering its vertices from `first_vertex`.
// qual:allow(test_quality, untested) reason: "writes GPU bindings; the device gate `tests/meshlet_cull_parity.rs` checks every block"
#[inline(always)]
fn write_block(
    meshlets: &Storage<u32, 0, 4, ReadOnly>,
    out: &Storage<u32, 0, 7, ReadWrite>,
    (triangle_word, triangle_count): (u32, u32),
    (first_index, first_vertex): (u32, u32),
) {
    let mut triangle = 0;
    while triangle < triangle_count {
        let packed = meshlets.load(triangle_word + triangle);
        let at = first_index + triangle * TRIANGLE_CORNERS;
        out.store(at, first_vertex + (packed & LOCAL_MASK));
        out.store(at + 1, first_vertex + ((packed >> LOCAL_BITS) & LOCAL_MASK));
        out.store(
            at + 2,
            first_vertex + ((packed >> (2 * LOCAL_BITS)) & LOCAL_MASK),
        );
        triangle += 1;
    }
}

/// Cull the pair of listed instance `id` and meshlet `y` of one level, and
/// append its slot record and index block when it stays.
///
/// Every uniform is read before the first branch, so no read is sunk into
/// one. Bindings: see the crate docs.
#[gpu_entry(compute(threads(64)))]
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main_meshlet")]`.
// qual:allow(srp, max_parameters=9) reason: "one parameter per pass binding; `#[gpu_entry]` strips the zero-sized resources, so the compiled entry is `cs_main_meshlet(i32)`"
#[allow(clippy::too_many_arguments)]
pub fn cs_main_meshlet(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<MeshletParams>,
    #[gpu(storage_buffer, group = 0, binding = 1, read_only)] objects: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 2, read_only)] visible: Storage<u32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 3, read_only)] counts: Storage<u32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 4, read_only)] meshlets: Storage<u32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 5, read_only)] bounds: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 6)] draw: Storage<AtomicU32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 7)] out: Storage<u32, ReadWrite>,
) {
    let region_first = params.field_u32::<REGION_FIRST_FIELD>();
    let count_word = params.field_u32::<COUNT_WORD_FIELD>();
    let region = params.field_u32::<REGION_FIELD>();
    let first_meshlet = params.field_u32::<FIRST_MESHLET_FIELD>();
    let meshlet_count = params.field_u32::<MESHLETS_FIELD>();
    let capacity = params.field_u32::<CAPACITY_FIELD>();
    let backface = params.field_u32::<BACKFACE_FIELD>() as f32;
    let indices_first = params.field_u32::<INDICES_FIELD>();
    let eye = (
        params.vec4_lane::<EYE_FIELD, 0>(),
        params.vec4_lane::<EYE_FIELD, 1>(),
        params.vec4_lane::<EYE_FIELD, 2>(),
    );
    let local = global_invocation_lane::<1>();
    if local >= meshlet_count {
        return;
    }
    if id >= counts.load(count_word) {
        return;
    }
    if id >= region {
        return;
    }
    let object = visible.load(region_first + id);
    let meshlet = first_meshlet + local;
    let model = load_model(&objects, object * RECORD_WORDS);
    let shape = load_bounds(&bounds, meshlet * BOUNDS_WORDS);
    if outside_frustum(&params, model, shape) {
        return;
    }
    // The switch scales the margin: `0` (both faces drawn) never drops.
    if cone_margin(model, shape, eye) * backface > 0.0 {
        return;
    }
    let slot = draw.atomic_add(SLOT_COUNTER_WORD, 1);
    if slot >= capacity {
        return;
    }
    let meta = meshlet * META_WORDS;
    let triangles = (
        meshlets.load(meta + TRIANGLE_WORD),
        meshlets.load(meta + TRIANGLE_COUNT_WORD),
    );
    let first_index = draw.atomic_add(INDEX_COUNT_WORD, triangles.1 * TRIANGLE_CORNERS);
    out.store(slot * SLOT_WORDS, object);
    out.store(slot * SLOT_WORDS + 1, meshlet);
    let block = (indices_first + first_index, slot * MAX_VERTICES);
    write_block(&meshlets, &out, triangles, block);
}

/// Workgroups of [`WORKGROUP`] invocations along `x` that cover `count`
/// listed instances of a region of `region` slots (the instance culler
/// counts the ones it could not store too), at most `limit`.
#[must_use]
pub fn listed_groups(count: u32, region: u32, limit: u32) -> u32 {
    let listed = if count < region { count } else { region };
    let groups = listed.div_ceil(WORKGROUP);
    if groups < limit { groups } else { limit }
}

/// Sizes one record's `cs_main_meshlet` dispatch from its level's listed count:
/// [`listed_groups`] along `x`, the record's meshlets along `y`. One
/// invocation per record (the host dispatches one workgroup each).
#[gpu_entry(compute(threads(1)))]
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main_meshlet_args")]`.
pub fn cs_main_meshlet_args(
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<MeshletParams>,
    #[gpu(storage_buffer, group = 0, binding = 3, read_only)] counts: Storage<u32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 8)] dispatch: Storage<u32, ReadWrite>,
) {
    let count_word = params.field_u32::<COUNT_WORD_FIELD>();
    let region = params.field_u32::<REGION_FIELD>();
    let meshlets = params.field_u32::<MESHLETS_FIELD>();
    let record = params.field_u32::<RECORD_FIELD>();
    let limit = params.field_u32::<GROUP_LIMIT_FIELD>();
    let groups = listed_groups(counts.load(count_word), region, limit);
    let at = record * DISPATCH_WORDS;
    dispatch.store(at, groups);
    dispatch.store(at + 1, meshlets);
    dispatch.store(at + 2, 1);
}

#[cfg(test)]
mod tests;
