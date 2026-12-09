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

/// One plane test; `$plane` is a literal field index, so the uniform access is
/// a constant and the tag check happens at compile time.
macro_rules! plane_test {
    ($params:expr, $plane:literal, $cx:expr, $cy:expr, $cz:expr, $radius:expr) => {{
        if $radius >= 0.0 {
            if $params.plane_distance::<$plane>($cx, $cy, $cz) < -$radius {
                return 0;
            }
        }
    }};
}

/// Six unrolled plane tests; each culled plane returns `0` from
/// [`sphere_kept`].
macro_rules! plane_tests {
    ($params:expr, $cx:expr, $cy:expr, $cz:expr, $radius:expr) => {{
        plane_test!($params, 0, $cx, $cy, $cz, $radius);
        plane_test!($params, 1, $cx, $cy, $cz, $radius);
        plane_test!($params, 2, $cx, $cy, $cz, $radius);
        plane_test!($params, 3, $cx, $cy, $cz, $radius);
        plane_test!($params, 4, $cx, $cy, $cz, $radius);
        plane_test!($params, 5, $cx, $cy, $cz, $radius);
    }};
}

/// Distance and screen-size test (#233) of a sphere that passed the planes:
/// returns `0` from [`sphere_kept`] when its surface lies beyond the draw
/// distance
/// (`d² > (max + r)²`) or when it projects smaller than the minimum screen
/// size (`d² > (scale · r)²`). A zero limit switches its test off, and a
/// negative or NaN radius skips both, like the plane tests. The host
/// reference (`DetailView::keeps`) evaluates the same products in the same
/// order.
macro_rules! detail_tests {
    ($params:expr, $cx:expr, $cy:expr, $cz:expr, $radius:expr) => {{
        if $radius >= 0.0 {
            let dx = $cx - $params.vec4_lane::<EYE_FIELD, 0>();
            let dy = $cy - $params.vec4_lane::<EYE_FIELD, 1>();
            let dz = $cz - $params.vec4_lane::<EYE_FIELD, 2>();
            let squared = dx * dx + dy * dy + dz * dz;
            let max_distance = $params.vec4_lane::<DETAIL_FIELD, 0>();
            if max_distance > 0.0 {
                let far = max_distance + $radius;
                if squared > far * far {
                    return 0;
                }
            }
            let size_scale = $params.vec4_lane::<DETAIL_FIELD, 1>();
            if size_scale > 0.0 {
                let near = size_scale * $radius;
                if squared > near * near {
                    return 0;
                }
            }
        }
    }};
}

/// `1` when source instance `id` is one of the `count` staged instances,
/// has a sphere in `src`, and passes the plane and detail tests; `0`
/// otherwise. Invocations past the staged count still reach the entry's
/// barriers, so the tests return a flag instead of leaving the entry.
#[inline(always)]
fn sphere_kept(
    id: u32,
    params: Uniform<CullParams, 0, 0>,
    src: Storage<f32, 0, 1, ReadOnly>,
) -> u32 {
    if id >= params.field_u32::<COUNT_FIELD>() {
        return 0;
    }
    if id >= src.len() / SPHERE_WORDS {
        return 0;
    }
    let base = id * SPHERE_WORDS;
    let cx = src.load(base);
    let cy = src.load(base + 1);
    let cz = src.load(base + 2);
    let radius = src.load(base + RADIUS);
    plane_tests!(params, cx, cy, cz, radius);
    detail_tests!(params, cx, cy, cz, radius);
    1
}

/// Reserves the group's dense slots: invocation `0` adds the group's kept
/// count to the indirect-args counter (one global atomic per workgroup)
/// and publishes the first reserved slot to the group.
#[inline(always)]
fn reserve_group_slots(lane: u32, args: Storage<AtomicU32, 0, 3, ReadWrite>) {
    if lane == 0 {
        let kept = WorkgroupAtomicU32::load(GROUP_KEPT);
        let mut first = 0;
        if kept > 0 {
            first = args.atomic_add(ARGS_COUNT, kept);
        }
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
/// starts at zero, the kept instances take their ranks, invocation `0`
/// reserves the group's slots, and the kept instances store their index.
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
    let kept = sphere_kept(id, params, src);
    let mut rank = 0;
    if kept != 0 {
        rank = WorkgroupAtomicU32::add(GROUP_KEPT, 1);
    }
    workgroup_barrier();
    reserve_group_slots(lane, args);
    workgroup_barrier();
    if kept != 0 {
        let slot = WorkgroupU32::load(GROUP_FIRST) + rank;
        if slot < dst.len() {
            dst.store(slot, id);
        }
    }
}
