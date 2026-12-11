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
//! * its index block: [`BLOCK_INDICES`] indices, `slot · MAX_VERTICES +
//!   local` for each corner of each triangle, the unused triangles of a
//!   short meshlet degenerate on its first vertex. The vertex stage splits
//!   an index back into the slot and the meshlet-local vertex, so corners a
//!   meshlet shares stay shared in the post-transform cache.
//!
//! Past [`CAPACITY_FIELD`] slots a kept pair is dropped and the draw does
//! not grow; the index count of the draw (word [`INDEX_COUNT_WORD`] of the
//! draw record) counts only written blocks.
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
use ornis_gpu_shader::abs;
use ornis_gpu_shader::global_invocation_lane;
use ornis_gpu_shader::gpu_entry;
use ornis_gpu_shader::sqrt;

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

/// `u32` words after the seven `vec4`s of [`MeshletParams`]: eight fields
/// and four of padding.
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
// qual:api — layout the vertex stage of stage 2b reads; the host tests pin it.
pub const VERTEX_WORD: u32 = 0;
/// Word of a meshlet record holding its vertex count.
// qual:api — layout the vertex stage of stage 2b reads; the host tests pin it.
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
/// `DrawIndexedIndirectArgs`, then the slot counter).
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
/// Indices of one block.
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

/// The upper 3×4 of a model matrix, column-major.
#[derive(Clone, Copy)]
struct Model {
    /// First column (`x` axis).
    x: (f32, f32, f32),
    /// Second column.
    y: (f32, f32, f32),
    /// Third column.
    z: (f32, f32, f32),
    /// Translation.
    w: (f32, f32, f32),
}

/// A meshlet's bounds in object space.
#[derive(Clone, Copy)]
struct Bounds {
    /// Sphere centre.
    center: (f32, f32, f32),
    /// Sphere radius.
    radius: f32,
    /// Normal cone axis.
    axis: (f32, f32, f32),
    /// Cone cutoff (`1` disables the test).
    cutoff: f32,
}

/// A world-space sphere grown by its rounding bound.
#[derive(Clone, Copy)]
struct Sphere {
    /// Centre `x`.
    x: f32,
    /// Centre `y`.
    y: f32,
    /// Centre `z`.
    z: f32,
    /// Radius plus slack: the distance beyond a plane past which the
    /// sphere surely lies outside.
    reach: f32,
}

/// The larger of two values.
#[inline(always)]
fn greater(a: f32, b: f32) -> f32 {
    if b > a { b } else { a }
}

/// The smaller of two values.
#[inline(always)]
fn lesser(a: f32, b: f32) -> f32 {
    if b < a { b } else { a }
}

/// `dot(a, b)` of two triples, summed left to right.
#[inline(always)]
fn dot((ax, ay, az): (f32, f32, f32), (bx, by, bz): (f32, f32, f32)) -> f32 {
    ax * bx + ay * by + az * bz
}

/// `a × b`.
#[inline(always)]
fn cross((ax, ay, az): (f32, f32, f32), (bx, by, bz): (f32, f32, f32)) -> (f32, f32, f32) {
    (ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx)
}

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

/// Row `(rx, ry, rz, rw)` of the model matrix applied to `point`, and the
/// sum of the terms' magnitudes.
#[inline(always)]
fn row_with_bound(
    (rx, ry, rz, rw): (f32, f32, f32, f32),
    (px, py, pz): (f32, f32, f32),
) -> (f32, f32) {
    let (a, b, c) = (rx * px, ry * py, rz * pz);
    (a + b + c + rw, abs(a) + abs(b) + abs(c) + abs(rw))
}

/// The meshlet's sphere in the world: centre `model · c`, radius `r`
/// times the largest column length, grown by [`SPHERE_SLACK`] and by
/// [`ROUNDING`] times the magnitudes of the centre's terms.
#[inline(always)]
fn world_sphere(model: Model, bounds: Bounds) -> Sphere {
    let ((x, size_x), (y, size_y), (z, size_z)) = (
        row_with_bound((model.x.0, model.y.0, model.z.0, model.w.0), bounds.center),
        row_with_bound((model.x.1, model.y.1, model.z.1, model.w.1), bounds.center),
        row_with_bound((model.x.2, model.y.2, model.z.2, model.w.2), bounds.center),
    );
    let scale = greater(
        greater(dot(model.x, model.x), dot(model.y, model.y)),
        dot(model.z, model.z),
    );
    let radius = bounds.radius * sqrt(scale);
    Sphere {
        x,
        y,
        z,
        reach: radius + radius * SPHERE_SLACK + ROUNDING * (size_x + size_y + size_z),
    }
}

/// How far the eye `eye` sees past the meshlet's normal cone: positive when
/// every triangle faces away by more than the margin, never positive for a
/// mirrored or singular model (whose winding the rasterizer sees flipped)
/// nor for a NaN.
///
/// The eye moves into object space through the inverse of the model's
/// upper 3×3 — the cofactor rows over the determinant — where the cone is
/// exact under any affine model.
#[inline(always)]
fn cone_margin(model: Model, bounds: Bounds, eye: (f32, f32, f32)) -> f32 {
    let from = (eye.0 - model.w.0, eye.1 - model.w.1, eye.2 - model.w.2);
    let (row_x, row_y, row_z) = (
        cross(model.y, model.z),
        cross(model.z, model.x),
        cross(model.x, model.y),
    );
    let determinant = dot(model.x, row_x);
    let upright = if determinant > 0.0 { 1.0 } else { 0.0 };
    // A mirrored or singular model scales the eye to the origin: finite
    // values, which the gate below then zeroes.
    let scale = upright / greater(determinant, f32::MIN_POSITIVE);
    let to_centre = (
        bounds.center.0 - dot(row_x, from) * scale,
        bounds.center.1 - dot(row_y, from) * scale,
        bounds.center.2 - dot(row_z, from) * scale,
    );
    let distance = sqrt(dot(to_centre, to_centre));
    let along = dot(to_centre, bounds.axis);
    let needed = bounds.cutoff * distance + bounds.radius;
    let margin = along - needed - CONE_SLACK * (distance + bounds.radius);
    lesser(margin * upright, margin)
}

/// Whether the meshlet's world sphere ([`world_sphere`]) lies wholly
/// beyond one of the six planes. Every plane is read unconditionally and
/// the six distances fold into one minimum: no boolean crosses a branch.
#[inline(always)]
fn outside_frustum(params: &Uniform<MeshletParams, 0, 0>, model: Model, bounds: Bounds) -> bool {
    let sphere = world_sphere(model, bounds);
    let at = |distance: f32, offset: f32| distance + sphere.reach + ROUNDING * abs(offset);
    let (x, y, z) = (sphere.x, sphere.y, sphere.z);
    let p0 = at(
        params.plane_distance::<0>(x, y, z),
        params.vec4_lane::<0, 3>(),
    );
    let p1 = at(
        params.plane_distance::<1>(x, y, z),
        params.vec4_lane::<1, 3>(),
    );
    let p2 = at(
        params.plane_distance::<2>(x, y, z),
        params.vec4_lane::<2, 3>(),
    );
    let p3 = at(
        params.plane_distance::<3>(x, y, z),
        params.vec4_lane::<3, 3>(),
    );
    let p4 = at(
        params.plane_distance::<4>(x, y, z),
        params.vec4_lane::<4, 3>(),
    );
    let p5 = at(
        params.plane_distance::<5>(x, y, z),
        params.vec4_lane::<5, 3>(),
    );
    lesser(lesser(lesser(p0, p1), lesser(p2, p3)), lesser(p4, p5)) < 0.0
}

/// Write the index block of the meshlet whose record starts at word `meta`
/// from output word `first_index`, numbering its vertices from
/// `first_vertex`; triangles past the meshlet's count are degenerate on
/// its first vertex.
// qual:allow(test_quality, untested) reason: "writes GPU bindings; the device gate `tests/meshlet_cull_parity.rs` checks every block"
#[inline(always)]
fn write_block(
    meshlets: &Storage<u32, 0, 4, ReadOnly>,
    out: &Storage<u32, 0, 7, ReadWrite>,
    meta: u32,
    (first_index, first_vertex): (u32, u32),
) {
    let triangle_word = meshlets.load(meta + TRIANGLE_WORD);
    let triangle_count = meshlets.load(meta + TRIANGLE_COUNT_WORD);
    let mut triangle = 0;
    while triangle < MAX_TRIANGLES {
        let packed = if triangle < triangle_count {
            meshlets.load(triangle_word + triangle)
        } else {
            0
        };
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
// attribute, not the macro's `#[unsafe(export_name = "cs_main")]`.
// qual:allow(srp, max_parameters=9) reason: "one parameter per pass binding; `#[gpu_entry]` strips the zero-sized resources, so the compiled entry is `cs_main(i32)`"
#[allow(clippy::too_many_arguments)]
pub fn cs_main(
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
    draw.atomic_add(INDEX_COUNT_WORD, BLOCK_INDICES);
    out.store(slot * SLOT_WORDS, object);
    out.store(slot * SLOT_WORDS + 1, meshlet);
    let block = (indices_first + slot * BLOCK_INDICES, slot * MAX_VERTICES);
    write_block(&meshlets, &out, meshlet * META_WORDS, block);
}

#[cfg(test)]
mod tests;
