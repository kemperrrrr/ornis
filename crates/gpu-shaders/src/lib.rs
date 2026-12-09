//! Index-compaction cull kernel for the stable Rust → LLVM IR path.
//!
//! The crate is a normal `no_std` library: cargo checks it on the host, while
//! the renderer build compiles the same source for `wasm32-unknown-unknown`
//! with `--emit=llvm-ir` and feeds the IR to `ornis-llvm2gpu`. One invocation
//! per instance reads its bounding sphere (`vec4`: center, radius — the host
//! derives it from the model matrix when it writes the record, #127) and
//! runs the sphere-vs-six-planes test. The kept instances of a workgroup
//! rank themselves on a workgroup atomic, one invocation reserves the
//! group's dense slots with a single indirect-args atomic, and each kept
//! instance stores its source index (`u32`) at the group's first slot plus
//! its rank — one global atomic per workgroup instead of one per visible
//! instance (#127). The vertex stage resolves
//! `per_objects[visible_indices[instance_index]]`.
//! A sphere that passes the planes also meets the distance and screen-size
//! test of the uniform's detail limits (#233), which a zero limit skips.
//!
//! The body touches no raw `ornis_gpu` import: `#[gpu_entry]` binds the
//! `#[gpu(…)]` parameters to typed [`Storage`]/[`Uniform`] values that carry
//! their binding in the type, [`CullParams`] publishes its own field tags
//! through [`GpuStruct`], and the workgroup size comes from the attribute. The
//! translator reads the entry, the workgroup, and the uniform tags back out of
//! the emitted LLVM IR. The translated WGSL is unchanged from the version that
//! called the imports by hand — the typed methods inline to the same calls.

#![no_std]
#![warn(missing_docs)]

use ornis_gpu_shader::AtomicU32;
use ornis_gpu_shader::GpuStruct;
use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::ReadWrite;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::WorkgroupAtomicU32;
use ornis_gpu_shader::WorkgroupU32;
use ornis_gpu_shader::gpu_entry;
use ornis_gpu_shader::local_invocation_index;
use ornis_gpu_shader::workgroup_barrier;

/// `f32` words in one source sphere: the world-space center, then the
/// radius (16 bytes, against the 208 of the `PerObject` record it is
/// derived from — the pass is bound by the bytes it reads, #127).
pub const SPHERE_WORDS: u32 = 4;

/// Word offset of the radius inside a sphere.
const RADIUS: u32 = 3;
/// Word offset of the source index word inside the indirect-args array.
const ARGS_COUNT: u32 = 1;
/// Word of the workgroup atomic array counting the group's kept instances.
const GROUP_KEPT: u32 = 0;
/// Word of the workgroup array holding the group's first dense slot.
const GROUP_FIRST: u32 = 0;
/// First word of the per-invocation ranks in the workgroup array (one word
/// per invocation of the 64-wide group, after [`GROUP_FIRST`]).
const GROUP_RANKS: u32 = 1;
/// Rank word of an invocation whose instance is culled.
const CULLED: u32 = u32::MAX;

/// Field tag of a `vec4<f32>` in `ornis_gpu.types`.
const TAG_VEC4: u8 = ornis_gpu_shader::TYPE_TAG_VEC4;
/// Field tag of a `u32` in `ornis_gpu.types`.
const TAG_U32: u8 = ornis_gpu_shader::TYPE_TAG_U32;

/// Field index of the `u32` instance count in [`CullParams`].
pub const COUNT_FIELD: usize = 6;

/// Field index of the world-space eye (`vec4`, `w` unused) in [`CullParams`].
pub const EYE_FIELD: usize = 7;

/// Field index of the detail limits in [`CullParams`]: the draw distance in
/// lane 0 and the size scale in lane 1, `0` switching a test off (#233).
pub const DETAIL_FIELD: usize = 8;

/// The packed `CullParams` uniform: six normalized frustum planes, the
/// source instance count (padded to the 16-byte uniform stride), the eye,
/// and the detail limits, laid out exactly like the host `CullParams`
/// (`144` bytes).
pub struct CullParams;

impl GpuStruct for CullParams {
    const ID: u32 = 0;
    const FIELD_TAGS: &'static [u8] = &[
        TAG_VEC4, TAG_VEC4, TAG_VEC4, TAG_VEC4, TAG_VEC4, TAG_VEC4, TAG_U32, TAG_VEC4, TAG_VEC4,
    ];
}

/// `0` when the sphere `(cx, cy, cz, radius)` lies fully outside one of the
/// six planes, or (#233) when its surface lies beyond the draw distance
/// (`d² > (max + r)²`) or it projects smaller than the minimum screen size
/// (`d² > (scale · r)²`); `kept` otherwise. A zero detail limit switches its
/// test off, and a negative or NaN radius skips every test (fails open). The
/// host reference (`DetailView::keeps`, `Frustum::sphere_visible`) evaluates
/// the same products in the same order.
///
/// Branch-free on purpose: every uniform read happens up front and the tests
/// only pick between `kept` and `0`, so the optimizer lowers them to selects
/// and the entry's barriers stay in uniform control flow (the translator
/// rejects a barrier behind a divergent merge).
#[inline(always)]
// qual:allow(complexity, magic_numbers) reason: "`0`..`5` are the six frustum-plane fields of `CullParams`"
fn sphere_tests(
    kept: u32,
    params: Uniform<CullParams, 0, 0>,
    (cx, cy, cz): (f32, f32, f32),
    radius: f32,
) -> u32 {
    let d0 = params.plane_distance::<0>(cx, cy, cz);
    let d1 = params.plane_distance::<1>(cx, cy, cz);
    let d2 = params.plane_distance::<2>(cx, cy, cz);
    let d3 = params.plane_distance::<3>(cx, cy, cz);
    let d4 = params.plane_distance::<4>(cx, cy, cz);
    let d5 = params.plane_distance::<5>(cx, cy, cz);
    let dx = cx - params.vec4_lane::<EYE_FIELD, 0>();
    let dy = cy - params.vec4_lane::<EYE_FIELD, 1>();
    let dz = cz - params.vec4_lane::<EYE_FIELD, 2>();
    let squared = dx * dx + dy * dy + dz * dz;
    let max_distance = params.vec4_lane::<DETAIL_FIELD, 0>();
    let size_scale = params.vec4_lane::<DETAIL_FIELD, 1>();
    let far = max_distance + radius;
    let near = size_scale * radius;
    let mut result = kept;
    if radius >= 0.0 {
        let reach = -radius;
        let outside_lo = (d0 < reach) | (d1 < reach) | (d2 < reach);
        let outside_hi = (d3 < reach) | (d4 < reach) | (d5 < reach);
        let too_far = (max_distance > 0.0) & (squared > far * far);
        let too_small = (size_scale > 0.0) & (squared > near * near);
        if outside_lo | outside_hi | too_far | too_small {
            result = 0;
        }
    }
    result
}

/// `1` when source instance `id` is one of the `count` staged instances,
/// has a sphere in `src`, and passes [`sphere_tests`]; `0` otherwise.
/// Invocations past the staged count still reach the entry's barriers, so
/// they read sphere `0` (a valid index) and drop the result instead of
/// leaving the entry.
#[inline(always)]
fn sphere_kept(
    id: u32,
    params: Uniform<CullParams, 0, 0>,
    src: Storage<f32, 0, 1, ReadOnly>,
) -> u32 {
    let mut kept = 1;
    if id >= params.field_u32::<COUNT_FIELD>() {
        kept = 0;
    }
    if id >= src.len() / SPHERE_WORDS {
        kept = 0;
    }
    let base = kept * id * SPHERE_WORDS;
    let center = (src.load(base), src.load(base + 1), src.load(base + 2));
    sphere_tests(kept, params, center, src.load(base + RADIUS))
}

/// Reserves the group's dense slots: invocation `0` adds the group's kept
/// count to the indirect-args counter (one global atomic per workgroup,
/// adding `0` when the group keeps nothing) and publishes the first
/// reserved slot to the group. One plain `if`: a nested branch would leave
/// the next barrier behind a merge the translator cannot prove uniform.
#[inline(always)]
fn reserve_group_slots(lane: u32, args: Storage<AtomicU32, 0, 3, ReadWrite>) {
    if lane == 0 {
        let kept = WorkgroupAtomicU32::load(GROUP_KEPT);
        let first = args.atomic_add(ARGS_COUNT, kept);
        WorkgroupU32::store(GROUP_FIRST, first);
    }
}

/// Cull one instance and append its source index to the dense output.
///
/// Bindings: `0` padded `CullParams` uniform, `1` read-only `f32` view of
/// the instance spheres ([`SPHERE_WORDS`] each), `2` read-write compacted
/// `u32` indices, `3` five-word indirect args with `instance_count` at
/// word 1.
///
/// Every invocation reaches the three barriers: the group's kept count
/// starts at zero, the kept instances take their ranks (published in
/// workgroup memory, `u32::MAX` for the others), invocation `0` reserves
/// the group's slots, and the kept instances store their index.
/// The compacted order stays dispatch order across groups and rank order
/// within one — nondeterministic, as before.
///
/// A plain safe `fn`: `#[gpu_entry]` attaches the export name, and the resource
/// parameters are zero-sized, so the compiled entry is still `cs_main(i32)`.
#[gpu_entry(compute(threads(64)))]
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main")]`.
pub fn cs_main(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<CullParams>,
    #[gpu(storage_buffer, group = 0, binding = 1, read_only)] src: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 2)] dst: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 3)] args: Storage<AtomicU32, ReadWrite>,
) {
    let lane = local_invocation_index();
    if lane == 0 {
        WorkgroupAtomicU32::store(GROUP_KEPT, 0);
    }
    workgroup_barrier();
    let mut rank = CULLED;
    if sphere_kept(id, params, src) != 0 {
        rank = WorkgroupAtomicU32::add(GROUP_KEPT, 1);
    }
    // The rank goes through workgroup memory rather than staying in a
    // register: the store after the barriers then tests a value the
    // optimizer cannot correlate with the branch above, so it never
    // duplicates the barriers into the two arms of that branch.
    WorkgroupU32::store(GROUP_RANKS + lane, rank);
    workgroup_barrier();
    reserve_group_slots(lane, args);
    workgroup_barrier();
    let rank = WorkgroupU32::load(GROUP_RANKS + lane);
    if rank != CULLED {
        let slot = WorkgroupU32::load(GROUP_FIRST) + rank;
        if slot < dst.len() {
            dst.store(slot, id);
        }
    }
}
