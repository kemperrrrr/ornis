//! Index-compaction cull kernel for the stable Rust → LLVM IR path.
//!
//! The crate is a normal `no_std` library: cargo checks it on the host, while
//! the renderer build compiles the same source for `wasm32-unknown-unknown`
//! with `--emit=llvm-ir` and feeds the IR to `ornis-llvm2gpu`. One invocation
//! per instance reads its bounding sphere (`vec4`: center, radius — the host
//! derives it from the model matrix when it writes the record, #127), runs
//! the sphere-vs-six-planes test, reserves a dense slot with the
//! indirect-args atomic, and stores the source index (`u32`). The vertex
//! stage resolves `per_objects[visible_indices[instance_index]]`.
//! A sphere that passes the planes also meets the distance and screen-size
//! test of the uniform's detail limits (#233), which a zero limit skips.
//!
//! Mesh LOD (#126): the args array holds one five-word record per detail
//! level, [`LEVEL_ARGS_WORDS`] apart, and the dense output one region of the
//! uniform's region size per level. A kept instance counts the uniform's LOD
//! boundaries its sphere lies beyond (each compared at its near or far limit
//! by the level the instance drew with last frame, read from the
//! per-instance level array), stores the new level there, and appends
//! itself to its level's region through that level's counter. With fewer
//! than two levels in the uniform every instance lands in level 0 and the
//! level array is never touched, the layout without LOD.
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
use ornis_gpu_shader::Sampler;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::Texture3d;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::gpu_entry;

/// `f32` words in one source sphere: the world-space center, then the
/// radius (16 bytes, against the 208 of the `PerObject` record it is
/// derived from — the pass is bound by the bytes it reads, #127).
pub const SPHERE_WORDS: u32 = 4;

/// Word offset of the radius inside a sphere.
const RADIUS: u32 = 3;
/// Word offset of the instance count inside one level's indirect args.
const ARGS_COUNT: u32 = 1;

/// Words between the indirect args of consecutive detail levels (#126):
/// 256 bytes, so each level's record and region start at an offset every
/// adapter accepts for an indirect draw and a storage binding.
pub const LEVEL_ARGS_WORDS: u32 = 64;

/// Field tag of a `vec4<f32>` in `ornis_gpu.types`.
const TAG_VEC4: u8 = ornis_gpu_shader::TYPE_TAG_VEC4;
/// Field tag of a `u32` in `ornis_gpu.types`.
const TAG_U32: u8 = ornis_gpu_shader::TYPE_TAG_U32;

/// Field index of the `u32` instance count in [`CullParams`].
pub const COUNT_FIELD: usize = 6;

/// Field index of the `u32` count of LOD levels the instances sort into in
/// [`CullParams`] (#126); `0` or `1` puts every instance in level 0.
pub const LEVELS_FIELD: usize = 7;

/// Field index of the `u32` region size in [`CullParams`] (#126): the dense
/// output slots of one level, level `L` starting at slot `L · region`.
pub const REGION_FIELD: usize = 8;

/// Field index of the world-space eye (`vec4`, `w` unused) in [`CullParams`].
pub const EYE_FIELD: usize = 9;

/// Field index of the detail limits in [`CullParams`]: the draw distance in
/// lane 0 and the size scale in lane 1, `0` switching a test off (#233).
pub const DETAIL_FIELD: usize = 10;

/// Field index of the near LOD limits in [`CullParams`] (#126): per boundary
/// (lanes 0–2), the eye distance per unit of radius within which an instance
/// that drew coarser than the boundary comes back; `+inf` for no boundary.
pub const LOD_NEAR_FIELD: usize = 11;

/// Field index of the far LOD limits in [`CullParams`] (#126): per boundary
/// (lanes 0–2), the eye distance per unit of radius beyond which an instance
/// that drew finer than the boundary leaves; `+inf` for no boundary.
pub const LOD_FAR_FIELD: usize = 12;

/// The packed `CullParams` uniform: six normalized frustum planes, the
/// source instance count, the LOD level count and region size (padded to
/// the 16-byte uniform stride), the eye, the detail limits, and the near
/// and far LOD limits, laid out exactly like the host `CullParams` (`176`
/// bytes).
pub struct CullParams;

impl GpuStruct for CullParams {
    const ID: u32 = 0;
    const FIELD_TAGS: &'static [u8] = &[
        TAG_VEC4, TAG_VEC4, TAG_VEC4, TAG_VEC4, TAG_VEC4, TAG_VEC4, TAG_U32, TAG_U32, TAG_U32,
        TAG_VEC4, TAG_VEC4, TAG_VEC4, TAG_VEC4,
    ];
}

/// One plane test; `$plane` is a literal field index, so the uniform access is
/// a constant and the tag check happens at compile time.
macro_rules! plane_test {
    ($params:expr, $plane:literal, $cx:expr, $cy:expr, $cz:expr, $radius:expr) => {{
        if $radius >= 0.0 {
            if $params.plane_distance::<$plane>($cx, $cy, $cz) < -$radius {
                return;
            }
        }
    }};
}

/// Six unrolled plane tests; each culled plane returns from the entry.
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
/// returns from the entry when its surface lies beyond the draw distance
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
                    return;
                }
            }
            let size_scale = $params.vec4_lane::<DETAIL_FIELD, 1>();
            if size_scale > 0.0 {
                let near = size_scale * $radius;
                if squared > near * near {
                    return;
                }
            }
        }
    }};
}

/// One LOD boundary (#126): adds one to `$level` when the sphere lies beyond
/// the boundary's limit (`d² > (scale · r)²`), the near limit when the
/// instance drew coarser than the boundary last frame (`$previous > $lane`),
/// the far one otherwise. The host reference (`LodView::level`) evaluates
/// the same products in the same order.
macro_rules! lod_boundary {
    ($params:expr, $lane:literal, $previous:expr, $squared:expr, $radius:expr, $level:ident) => {{
        // Both limits load unconditionally: a load per branch would let
        // LLVM sink the two uniform reads into one call over a selected
        // field index, which the translator cannot lower.
        let near = $params.vec4_lane::<LOD_NEAR_FIELD, $lane>();
        let far = $params.vec4_lane::<LOD_FAR_FIELD, $lane>();
        let scale = if $previous > $lane { near } else { far };
        let limit = scale * $radius;
        if $squared > limit * limit {
            $level += 1;
        }
    }};
}

/// Cull one instance and append its source index to the dense output.
///
/// Bindings: `0` padded `CullParams` uniform, `1` read-only `f32` view of
/// the instance spheres ([`SPHERE_WORDS`] each), `2` read-write compacted
/// `u32` indices (one region per level), `3` five-word indirect args per
/// level ([`LEVEL_ARGS_WORDS`] apart) with `instance_count` at word 1 of
/// each, `4` read-write per-instance levels (#126; read and written only
/// with more than one level).
///
/// A plain safe `fn`: `#[gpu_entry]` attaches the export name, and the resource
/// parameters are zero-sized, so the compiled entry is still `cs_main(i32)`.
#[gpu_entry(compute(threads(64)))]
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main")]`.
// qual:allow(srp, max_parameters=6) reason: "one parameter per pass binding; `#[gpu_entry]` strips the zero-sized resources, so the compiled entry is `cs_main(i32)`"
pub fn cs_main(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<CullParams>,
    #[gpu(storage_buffer, group = 0, binding = 1, read_only)] src: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 2)] dst: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 3)] args: Storage<AtomicU32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 4)] levels: Storage<u32, ReadWrite>,
) {
    let src_spheres = src.len() / SPHERE_WORDS;
    let dst_slots = dst.len();
    let lod_levels = params.field_u32::<LEVELS_FIELD>();
    let region = params.field_u32::<REGION_FIELD>();
    let count = params.field_u32::<COUNT_FIELD>();
    if id >= count {
        return;
    }
    if id >= src_spheres {
        return;
    }
    let base = id * SPHERE_WORDS;
    let cx = src.load(base);
    let cy = src.load(base + 1);
    let cz = src.load(base + 2);
    let radius = src.load(base + RADIUS);
    plane_tests!(params, cx, cy, cz, radius);
    detail_tests!(params, cx, cy, cz, radius);
    let mut level = 0;
    if lod_levels > 1 && id < levels.len() {
        let previous = levels.load(id);
        let dx = cx - params.vec4_lane::<EYE_FIELD, 0>();
        let dy = cy - params.vec4_lane::<EYE_FIELD, 1>();
        let dz = cz - params.vec4_lane::<EYE_FIELD, 2>();
        let squared = dx * dx + dy * dy + dz * dz;
        // A NaN or negative radius and a non-finite squared distance keep
        // level 0, like the host reference.
        if radius >= 0.0 && squared < f32::INFINITY {
            lod_boundary!(params, 0, previous, squared, radius, level);
            lod_boundary!(params, 1, previous, squared, radius, level);
            lod_boundary!(params, 2, previous, squared, radius, level);
        }
        if level >= lod_levels {
            level = lod_levels - 1;
        }
        levels.store(id, level);
    }
    let slot = args.atomic_add(level * LEVEL_ARGS_WORDS + ARGS_COUNT, 1);
    if slot >= region {
        return;
    }
    let at = level * region + slot;
    if at >= dst_slots {
        return;
    }
    dst.store(at, id);
}

/// Centre of a `[0, 1]` texture coordinate.
const VOLUME_CENTRE: f32 = 0.5;

/// 3D-texture probe: samples a filtered `texture_3d<f32>`, loads one texel
/// and reports the three axes.
///
/// Not part of the cull: it exists so the `texture_3d` path has a checked-in
/// translated artifact (registered in `xtask`). One invocation per thread
/// writes one word.
#[gpu_entry(compute(threads(4)))]
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main_texture_3d")]`.
pub fn cs_main_texture_3d(
    id: u32,
    #[gpu(texture_3d, group = 0, binding = 0)] volume: Texture3d,
    #[gpu(sampler, group = 0, binding = 1)] volume_sampler: Sampler,
    #[gpu(storage_buffer, group = 0, binding = 2)] output: Storage<f32, ReadWrite>,
) {
    if id >= output.len() {
        return;
    }
    let sampled =
        volume.sample_lane::<0, 1, 0>(volume_sampler, VOLUME_CENTRE, VOLUME_CENTRE, VOLUME_CENTRE);
    let texel = volume.load::<0>(id, 0, 0);
    let width = volume.width() as f32;
    let height = volume.height() as f32;
    let depth = volume.depth() as f32;
    output.store(id, sampled + texel + width + height + depth);
}
