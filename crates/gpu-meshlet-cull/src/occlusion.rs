//! Two-phase Hi-Z occlusion of the meshlet culling (#235): the pairs the
//! frustum and cone tests keep are tested against the depth pyramid of
//! `ornis-gpu-hiz` ([`ornis_gpu_hiz::occluded`], on the pair's world sphere —
//! the one the frustum test uses, so the same slack keeps it).
//!
//! 1. `cs_main_meshlet_early` tests against the *previous* frame's pyramid
//!    (a guess: a frame old, possibly of another camera). A visible pair
//!    is appended to its meshlet's list as `cs_main_meshlet` appends it; a
//!    hidden one to the deferred pairs ([`PAIR_WORDS`] words each: the
//!    `PerObject` index, then the meshlet), counted by the atomic word
//!    [`DEFERRED_WORD_FIELD`] of the draw buffer (past the draw records; the
//!    host zeroes it before the phase). A pair past the deferred room
//!    ([`ROOM_FIELD`]) is drawn instead: it errs toward drawing.
//!    `cs_main_meshlet_pairs_early` does the same over the pairs of the
//!    hierarchy walk ([`crate::walk`], bindings 15, 18 and 22).
//! 2. The host draws the lists and rebuilds the pyramid from that depth.
//! 3. `cs_main_meshlet_late_args` (one invocation) clamps the deferred
//!    count to the room, stores it after the deferred pairs, and sizes the
//!    late dispatch ([`listed_groups`] along `x`) into
//!    dispatch record [`SLOT_FIELD`] — a buffer the late entry does not
//!    bind, so it can dispatch from it.
//! 4. The args dispatches reset the meshlets' instance counts, then
//!    `cs_main_meshlet_late` tests each deferred pair against the *new*
//!    pyramid and appends the visible ones to the lists, which the host
//!    draws a second time into the loaded targets.
//!
//! Step 4 is exact for what the first draw drew: a pair is dropped only
//! when this frame's depth hides it. A level count of `0` in the early
//! uniform (no previous pyramid) keeps every pair early.
//!
//! The host keeps the room at most [`WORKGROUP`](crate::WORKGROUP) times its
//! workgroup limit, so the late dispatch covers every deferred pair.

use ornis_gpu_hiz::occluded;
use ornis_gpu_shader::AtomicU32;
use ornis_gpu_shader::GpuStruct;
use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::ReadWrite;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::TYPE_TAG_U32;
use ornis_gpu_shader::TYPE_TAG_VEC4;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::gpu_entry;

use crate::geometry::{Sphere, world_sphere};
use crate::walk::MeshletWalk;
use crate::{
    BOUNDS_WORDS, DISPATCH_WORDS, MeshletParams, RECORD_WORDS, append, listed_groups, load_bounds,
    load_model,
};

/// The two-phase uniform (struct 1, `96` bytes, laid out like the host
/// struct): the leading fields of [`ornis_gpu_hiz::OcclusionParams`] — the
/// view-projection's four columns, the pyramid's base width, height and
/// level count — then the deferred pairs' room, the deferred count's word,
/// the list stride, the late dispatch's record and the workgroup limit.
pub struct MeshletOcclusion;

impl GpuStruct for MeshletOcclusion {
    /// The two-phase uniform is struct 1 (the level record is struct 0).
    const ID: u32 = 1;
    /// Four `vec4` columns and eight `u32`s.
    const FIELD_TAGS: &'static [u8] = &[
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
    ];
}

impl ornis_gpu_hiz::PyramidUniform for MeshletOcclusion {}

/// Fields of the pyramid's size, at `ornis-gpu-hiz`'s indices (the host
/// pins its struct against them).
pub use ornis_gpu_hiz::{HEIGHT_FIELD, LEVELS_FIELD, WIDTH_FIELD};

/// Field of the deferred pairs' room: a hidden pair past it is drawn early.
pub const ROOM_FIELD: usize = 7;
/// Field of the deferred count's word in the draw buffer (past the draw
/// records).
pub const DEFERRED_WORD_FIELD: usize = 8;
/// Field of the words between two meshlets' instance lists.
pub const STRIDE_FIELD: usize = 9;
/// Field of the dispatch record `cs_main_meshlet_late_args` writes the late
/// dispatch to.
pub const SLOT_FIELD: usize = 10;
/// Field of the device's workgroup limit per dispatch dimension.
pub const GROUP_LIMIT_FIELD: usize = 11;

/// Words of one deferred pair: the `PerObject` index, then the meshlet.
pub const PAIR_WORDS: u32 = 2;

/// `cs_main_meshlet` with the first phase's occlusion test: a pair the
/// frustum and cone tests keep goes to the deferred pairs when the
/// previous frame's pyramid hides its world sphere (and the room has a
/// slot), else to its meshlet's list.
///
/// Every uniform is read before the first branch, so no read is sunk into
/// one. Bindings: see the crate docs.
#[gpu_entry(compute(threads(64)))]
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main_meshlet_early")]`.
// qual:allow(srp, max_parameters=11) reason: "one parameter per pass binding; `#[gpu_entry]` strips the zero-sized resources, so the compiled entry is `cs_main_meshlet_early(i32)`"
#[allow(clippy::too_many_arguments)]
pub fn cs_main_meshlet_early(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<MeshletParams>,
    #[gpu(uniform, group = 0, binding = 4)] occlusion: Uniform<MeshletOcclusion>,
    #[gpu(storage_buffer, group = 0, binding = 1, read_only)] objects: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 2, read_only)] visible: Storage<u32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 3, read_only)] counts: Storage<u32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 5, read_only)] bounds: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 6)] draw: Storage<AtomicU32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 7)] out: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 9)] deferred: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 10, read_only)] pyramid: Storage<f32, ReadOnly>,
) {
    let room = occlusion.field_u32::<ROOM_FIELD>();
    let count_word = occlusion.field_u32::<DEFERRED_WORD_FIELD>();
    let (object, meshlet, model, shape, list_stride) =
        visible_pair!(id, params, (objects, visible, counts, bounds));
    let kept = Kept {
        pair: (object, meshlet),
        sphere: world_sphere(model, shape),
        list_stride,
    };
    defer_or_append(
        (occlusion, pyramid),
        Sinks {
            draw,
            out,
            deferred,
        },
        kept,
        (room, count_word),
    );
}

/// The bindings a kept pair of the first phase goes to: the draw records,
/// the lists, the deferred pairs.
#[derive(Clone, Copy)]
struct Sinks {
    /// The draw buffer (the instance counts, the deferred count).
    draw: Storage<AtomicU32, 0, 6, ReadWrite>,
    /// The instance lists.
    out: Storage<u32, 0, 7, ReadWrite>,
    /// The deferred pairs.
    deferred: Storage<u32, 0, 9, ReadWrite>,
}

/// A pair the frustum and cone tests kept.
#[derive(Clone, Copy)]
struct Kept {
    /// The `PerObject` index and the meshlet.
    pair: (u32, u32),
    /// The meshlet's world sphere.
    sphere: Sphere,
    /// Words between two meshlets' lists.
    list_stride: u32,
}

/// Defers `kept` when the previous frame's `pyramid` hides its sphere and
/// the deferred room (`room` pairs, counted at word `count_word` of the
/// draw buffer) has a slot, else appends it to its meshlet's list.
// qual:allow(test_quality, untested) reason: "writes GPU bindings; the device gate `tests/meshlet_cull_parity/occlusion.rs` runs it"
#[inline(always)]
fn defer_or_append(
    (occlusion, pyramid): (
        Uniform<MeshletOcclusion, 0, 4>,
        Storage<f32, 0, 10, ReadOnly>,
    ),
    sinks: Sinks,
    kept: Kept,
    (room, count_word): (u32, u32),
) {
    let (object, meshlet) = kept.pair;
    let sphere = kept.sphere;
    let center = (sphere.x, sphere.y, sphere.z);
    if occluded(occlusion, pyramid, center, sphere.reach) {
        // A pair past the room is drawn early instead.
        let slot = sinks.draw.atomic_add(count_word, 1);
        if slot < room {
            sinks.deferred.store(slot * PAIR_WORDS, object);
            sinks.deferred.store(slot * PAIR_WORDS + 1, meshlet);
            return;
        }
    }
    append(
        (&sinks.draw, &sinks.out),
        (meshlet, object),
        kept.list_stride,
    );
}

/// `cs_main_meshlet_early` over the pairs of the hierarchy walk
/// ([`crate::walk`]): culls walk pair `y · row · WORKGROUP + id` as
/// `cs_main_meshlet` culls a pair past its LOD test (which the walk
/// ran), then defers it or appends it to its
/// meshlet's list as the early entry does.
///
/// Every uniform is read before the first branch, so no read is sunk into
/// one. Bindings: see the crate docs.
#[gpu_entry(compute(threads(64)))]
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main_meshlet_pairs_early")]`.
// qual:allow(srp, max_parameters=12) reason: "one parameter per pass binding; `#[gpu_entry]` strips the zero-sized resources, so the compiled entry is `cs_main_meshlet_pairs_early(i32)`"
#[allow(clippy::too_many_arguments)]
pub fn cs_main_meshlet_pairs_early(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<MeshletParams>,
    #[gpu(uniform, group = 0, binding = 4)] occlusion: Uniform<MeshletOcclusion>,
    #[gpu(uniform, group = 0, binding = 15)] walk: Uniform<MeshletWalk>,
    #[gpu(storage_buffer, group = 0, binding = 1, read_only)] objects: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 5, read_only)] bounds: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 6)] draw: Storage<AtomicU32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 7)] out: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 9)] deferred: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 10, read_only)] pyramid: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 18)] walked: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 22, read_only)] counts: Storage<u32, ReadOnly>,
) {
    let room = occlusion.field_u32::<ROOM_FIELD>();
    let count_word = occlusion.field_u32::<DEFERRED_WORD_FIELD>();
    let (object, meshlet, model, shape, list_stride) =
        walked_pair!(id, (params, walk), (objects, bounds, walked, counts));
    let kept = Kept {
        pair: (object, meshlet),
        sphere: world_sphere(model, shape),
        list_stride,
    };
    defer_or_append(
        (occlusion, pyramid),
        Sinks {
            draw,
            out,
            deferred,
        },
        kept,
        (room, count_word),
    );
}

/// Clamps the deferred count to the room, stores it after the room's
/// pairs, and writes the late dispatch — [`listed_groups`] workgroups of
/// deferred pairs along `x` — into dispatch record [`SLOT_FIELD`]. The
/// host dispatches one workgroup; its first invocation does the work.
///
/// Every uniform is read before the first branch, so no read is sunk into
/// one.
#[gpu_entry(compute(threads(64)))]
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main_meshlet_late_args")]`.
pub fn cs_main_meshlet_late_args(
    local: u32,
    #[gpu(uniform, group = 0, binding = 4)] occlusion: Uniform<MeshletOcclusion>,
    #[gpu(storage_buffer, group = 0, binding = 6)] draw: Storage<AtomicU32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 8)] dispatch: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 9)] deferred: Storage<u32, ReadWrite>,
) {
    let room = occlusion.field_u32::<ROOM_FIELD>();
    let count_word = occlusion.field_u32::<DEFERRED_WORD_FIELD>();
    let slot = occlusion.field_u32::<SLOT_FIELD>();
    let limit = occlusion.field_u32::<GROUP_LIMIT_FIELD>();
    if local == 0 {
        let count = draw.atomic_add(count_word, 0);
        let listed = if count < room { count } else { room };
        deferred.store(room * PAIR_WORDS, listed);
        let at = slot * DISPATCH_WORDS;
        dispatch.store(at, listed_groups(count, room, limit));
        dispatch.store(at + 1, 1);
        dispatch.store(at + 2, 1);
    }
}

/// Tests deferred pair `id` against the new pyramid and appends it to its
/// meshlet's list when the pyramid does not hide it.
///
/// Every uniform is read before the first branch, so no read is sunk into
/// one. Bindings: see the crate docs.
#[gpu_entry(compute(threads(64)))]
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main_meshlet_late")]`.
// qual:allow(srp, max_parameters=8) reason: "one parameter per pass binding; `#[gpu_entry]` strips the zero-sized resources, so the compiled entry is `cs_main_meshlet_late(i32)`"
#[allow(clippy::too_many_arguments)]
pub fn cs_main_meshlet_late(
    id: u32,
    #[gpu(uniform, group = 0, binding = 4)] occlusion: Uniform<MeshletOcclusion>,
    #[gpu(storage_buffer, group = 0, binding = 1, read_only)] objects: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 5, read_only)] bounds: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 6)] draw: Storage<AtomicU32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 7)] out: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 9)] deferred: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 10, read_only)] pyramid: Storage<f32, ReadOnly>,
) {
    let room = occlusion.field_u32::<ROOM_FIELD>();
    let list_stride = occlusion.field_u32::<STRIDE_FIELD>();
    if id >= room {
        return;
    }
    if id >= deferred.load(room * PAIR_WORDS) {
        return;
    }
    let object = deferred.load(id * PAIR_WORDS);
    let meshlet = deferred.load(id * PAIR_WORDS + 1);
    let model = load_model(&objects, object * RECORD_WORDS);
    let shape = load_bounds(&bounds, meshlet * BOUNDS_WORDS);
    let sphere = world_sphere(model, shape);
    let center = (sphere.x, sphere.y, sphere.z);
    if occluded(occlusion, pyramid, center, sphere.reach) {
        return;
    }
    append((&draw, &out), (meshlet, object), list_stride);
}
