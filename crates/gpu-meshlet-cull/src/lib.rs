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
//!   winding flipped);
//! * **is not in the LOD cut** — with a cluster DAG's LOD records
//!   ([`LOD_FIRST_FIELD`] nonzero), the meshlet is a cluster of
//!   `ornis_assets::cluster_dag::ClusterDag` and the pair is dropped
//!   unless the instance draws it for the eye: its own simplification
//!   error does not show and its parent's does (#385, the verdict of
//!   `ornis-gpu-cluster-lod`, its `cut_miss`). The meshlets of a DAG are
//!   all of its clusters in one level; the cut picks one of them per
//!   patch of surface. Both of its tests lean toward keeping by
//!   [`ornis_gpu_cluster_lod::KEEP_BAND`], so the siblings of a group and
//!   the clusters it produced, which test the same sphere at different
//!   call sites, overlap rather than open a hole where their rounding
//!   differs;
//! * **covers no pixel centre** — the screen rectangle of the world sphere
//!   under the vertex stage's view-projection ([`VIEW_PROJ_FIELD`]) holds
//!   no pixel centre `k + 1/2` on one axis, so no triangle of the meshlet
//!   can produce a fragment (sub-pixel and degenerate clusters: a meshlet
//!   far away, or an instance scaled to nothing). Only with single-sample
//!   targets ([`WIDTH_FIELD`] `0` skips it: with MSAA a sample off the
//!   centre can still be covered), and only when the whole sphere lies in
//!   front of the eye.
//!
//! Every test errs toward keeping: the sphere grows by [`SPHERE_SLACK`] of
//! its radius plus a bound on the rounding of its world position
//! ([`ROUNDING`] times the magnitudes of the summed terms), the cone test
//! needs a margin of [`CONE_SLACK`] of the distance, and the pixel test
//! widens the rectangle by the rounding gap between its projection and
//! the vertex stage's plus [`SNAP_SLACK`] pixels for the rasterizer's
//! snapping (see `geometry::pixel_gap`).
//!
//! A kept pair is appended to its meshlet's instance list: the meshlet's
//! draw record (a `DrawIndexedIndirectArgs`, the `meshlet`-th of
//! [`DRAW_WORDS`] words in the draw buffer) counts it in its instance count
//! (an atomic), and the instance's `PerObject` index goes to that place of
//! the meshlet's list (`meshlet · LIST_STRIDE_FIELD` words into the
//! output). The renderer then issues one indexed indirect draw per meshlet
//! over the meshlet's static triangles with its list bound as the visible
//! list of the g-buffer's indirect vertex entry — the same draw the
//! instance culler's levels use, at meshlet granularity. A list has room
//! for a whole region: a meshlet pairs with each listed instance at most
//! once, so no list overflows.
//!
//! # Dispatch size
//!
//! A region holds room for every instance, but a frame lists far fewer.
//! `cs_main_meshlet_args` sizes each record's dispatch from the level's
//! listed count on the GPU — [`listed_groups`] workgroups of instances
//! along `x`, the record's meshlets along `y` — into the dispatch buffer
//! the host then dispatches `cs_main_meshlet` from indirectly.
//!
//! It also resets the record's meshlets' instance counts (one invocation
//! per meshlet, [`WORKGROUP`] per workgroup), so a frame needs no copy of
//! the draw template before the culling: only the counts change between
//! frames. The reset reads each count with an atomic add of `0` and adds
//! its two's complement — the only writer of the counts until the culling
//! dispatch after it. The same invocation sets the meshlet's first
//! instance to `meshlet · BASE_STRIDE_FIELD` (the same atomic pair): with
//! the list stride there, the host binds all the lists at once and draws
//! every meshlet in one multi-draw, `first_instance` selecting its list
//! (`instance_index` starts there); with `0`, the host binds each list on
//! its own and draws it from instance `0`.
//!
//! # Two-phase occlusion
//!
//! With the Hi-Z pyramid of `ornis-gpu-hiz` (#235), the [`occlusion`]
//! entries run the culling in two phases. `cs_main_meshlet_early` is
//! `cs_main_meshlet` plus the pyramid's sphere test on the pair's world
//! sphere against the *previous* frame's pyramid: a hidden pair goes to
//! the deferred pairs instead of its meshlet's list. The host draws the
//! lists, rebuilds the pyramid from that depth, then runs
//! `cs_main_meshlet_late_args` (sizing the second dispatch from the
//! deferred count), the args dispatches again (resetting the counts) and
//! `cs_main_meshlet_late`, which tests each deferred pair against the
//! *new* pyramid and appends the visible ones to the same lists for a
//! second draw. See the module docs.
//!
//! # Hierarchy walk
//!
//! Over a cluster DAG's meshlets with its hierarchy, the [`walk`] entries
//! find the pairs of the LOD cut from the root of the DAG's hierarchy
//! down, a pass per depth, and the pair entries run the other tests on
//! those pairs only, instead of one invocation per listed instance and
//! cluster (#385). See the module docs.
//!
//! # Bindings
//!
//! | group | binding | resource |
//! |---|---|---|
//! | 0 | 0 | [`MeshletParams`] uniform (one record per level, dynamic offset) |
//! | 0 | 1 | `PerObject` records, read as `f32` words |
//! | 0 | 2 | the instance culler's visible slots |
//! | 0 | 3 | the instance culler's indirect args (the level's count) |
//! | 0 | 4 | the two-phase entries only: [`occlusion::MeshletOcclusion`] uniform |
//! | 0 | 5 | meshlet bounds: [`BOUNDS_WORDS`] `f32`s per meshlet, then (a cluster DAG) the LOD records from word [`LOD_FIRST_FIELD`] |
//! | 0 | 6 | one draw record per meshlet (atomic; `cs_main_meshlet_args` resets the counts), then the deferred count |
//! | 0 | 7 | output: one instance list per meshlet |
//! | 0 | 8 | the args entries only: dispatch args, [`DISPATCH_WORDS`] per record |
//! | 0 | 9 | the two-phase entries only: the deferred pairs, then their clamped count |
//! | 0 | 10 | the two-phase entries only: the Hi-Z pyramid |
//! | 0 | 11–14 | the stream entries only: see [`stream`] |
//! | 0 | 15–20, 22 | the walk and pair entries only: see [`walk`] |

#![no_std]
#![warn(missing_docs)]

use ornis_gpu_shader::AtomicU32;
use ornis_gpu_shader::GpuStruct;
use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::ReadWrite;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::TYPE_TAG_F32;
use ornis_gpu_shader::TYPE_TAG_U32;
use ornis_gpu_shader::TYPE_TAG_VEC4;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::gpu_entry;

mod geometry;

use geometry::{Bounds, Model, Screen};
use ornis_gpu_cluster_lod::{LOD_WORDS, LodView, cut_miss, load_lod};

/// Lane of clip `x` in a view-projection column.
const X_LANE: usize = 0;
/// Lane of clip `y`.
const Y_LANE: usize = 1;
/// Lane of clip `w`.
const W_LANE: usize = 3;
/// One half: a target's half size maps NDC `[-1, 1]` onto its pixels.
const HALF: f32 = 0.5;

/// One level's dispatch record (`240` bytes, laid out like the host struct):
/// six frustum planes and the eye as `vec4`s, [`PARAMS_WORDS`] scalar
/// fields (`u32`s but for the LOD scale, two of them padding), then the
/// vertex stage's view-projection as four `vec4` columns.
pub struct MeshletParams;

impl GpuStruct for MeshletParams {
    /// The per-level uniform is struct 0.
    const ID: u32 = 0;
    /// Seven `vec4`s, the scalar fields, then four `vec4` columns.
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
        TYPE_TAG_U32,
        TYPE_TAG_F32,
        TYPE_TAG_U32,
        TYPE_TAG_U32,
        TYPE_TAG_VEC4,
        TYPE_TAG_VEC4,
        TYPE_TAG_VEC4,
        TYPE_TAG_VEC4,
    ];
}

/// Scalar fields after the seven leading `vec4`s of [`MeshletParams`]
/// (the last two pad the view-projection to a `vec4` boundary).
pub const PARAMS_WORDS: usize = 16;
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
/// Field of the words between two meshlets' instance lists (at least a
/// region).
pub const LIST_STRIDE_FIELD: usize = 12;
/// Field of the back-face switch: `1` when every colour pipeline drawing
/// the meshlets culls back faces (and the projection is a perspective one),
/// `0` skips the cone test.
pub const BACKFACE_FIELD: usize = 13;
/// Field of the record's index: `cs_main_meshlet_args` writes its dispatch
/// args from word `record · DISPATCH_WORDS`.
pub const RECORD_FIELD: usize = 14;
/// Field of the device's workgroup limit per dispatch dimension.
pub const GROUP_LIMIT_FIELD: usize = 15;
/// Field of the words between two meshlets' first instances: the list
/// stride when the host draws every meshlet in one multi-draw over all the
/// lists, `0` when it binds each meshlet's list on its own.
pub const BASE_STRIDE_FIELD: usize = 16;
/// Field of the colour target's width in pixels: `0` skips the pixel test
/// (multisampled targets).
pub const WIDTH_FIELD: usize = 17;
/// Field of the colour target's height in pixels.
pub const HEIGHT_FIELD: usize = 18;
/// Field of the word of meshlet `0`'s LOD record in the bounds binding
/// (records of `ornis_gpu_cluster_lod::LOD_WORDS` `f32`s, meshlet after
/// meshlet, after the bounds): `0` skips the LOD test (meshlets that are
/// not a cluster DAG's).
pub const LOD_FIRST_FIELD: usize = 19;
/// Field of the LOD scale (`f32`): the pixels one world unit covers at
/// distance one over the largest error a drawn cluster may show, in pixels
/// (`ornis_gpu_cluster_lod::LOD_SCALE_FIELD`).
pub const LOD_SCALE_FIELD: usize = 20;
/// Field of the reverse-Z switch (`1` reverse, `0` standard). Occupies the
/// first padding word before the view-projection columns.
pub const REVERSE_Z_FIELD: usize = 21;
/// Field of the first of the four columns of the view-projection the
/// vertex stage draws the meshlets with (jittered when the frame is), which
/// the pixel test projects the world sphere through.
pub const VIEW_PROJ_FIELD: usize = 23;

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

/// `f32` words of one meshlet's bounds: the sphere centre and radius, then
/// the cone axis and cutoff.
pub const BOUNDS_WORDS: u32 = 8;
/// Word of the radius in a meshlet's bounds.
const RADIUS_WORD: u32 = 3;
/// Word of the cone axis in a meshlet's bounds.
const AXIS_WORD: u32 = 4;
/// Word of the cone cutoff in a meshlet's bounds.
const CUTOFF_WORD: u32 = 7;

/// Words of one draw record (a `DrawIndexedIndirectArgs`).
pub const DRAW_WORDS: u32 = 5;
/// Word of the instance count in a draw record.
pub const INSTANCE_COUNT_WORD: u32 = 1;
/// Word of the first instance in a draw record.
pub const FIRST_INSTANCE_WORD: u32 = 4;

/// Growth of a world sphere's radius for the rounding of the meshlet's
/// sphere and of the radius scale.
pub const SPHERE_SLACK: f32 = 1.0 / 256.0;
/// Bound on the rounding of a world position or a plane distance, per unit
/// of the magnitudes of the summed terms (`16 · 2⁻²⁴`).
pub const ROUNDING: f32 = 1.0 / 1_048_576.0;
/// Margin of the cone test, relative to the eye's distance plus the radius.
pub const CONE_SLACK: f32 = 1.0 / 128.0;
/// Slack in pixels by which the pixel test widens the sphere's screen
/// rectangle for the rasterizer's sub-pixel snapping (16 steps of a
/// 1/256-pixel grid), on top of the rounding bound.
pub const SNAP_SLACK: f32 = 0.0625;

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

/// Row `LANE` of the view-projection whose columns start at field
/// [`VIEW_PROJ_FIELD`].
// qual:allow(test_quality, untested) reason: "reads a GPU binding; the device gate `tests/meshlet_cull_parity.rs` runs it"
#[inline(always)]
fn view_proj_row<const LANE: usize>(params: &Uniform<MeshletParams, 0, 0>) -> (f32, f32, f32, f32) {
    (
        params.vec4_lane::<VIEW_PROJ_FIELD, LANE>(),
        params.vec4_lane::<{ VIEW_PROJ_FIELD + Y_COLUMN as usize }, LANE>(),
        params.vec4_lane::<{ VIEW_PROJ_FIELD + Z_COLUMN as usize }, LANE>(),
        params.vec4_lane::<{ VIEW_PROJ_FIELD + W_COLUMN as usize }, LANE>(),
    )
}

/// The record's screen — the view-projection's `x`, `y` and `w` rows and
/// the target's half size — and the pixel switch: `1` with a target width,
/// `0` without (the test is off).
// qual:allow(test_quality, untested) reason: "reads a GPU binding; the device gate `tests/meshlet_cull_parity.rs` runs it"
#[inline(always)]
fn load_screen(params: &Uniform<MeshletParams, 0, 0>) -> (Screen, f32) {
    let width = params.field_u32::<WIDTH_FIELD>();
    let height = params.field_u32::<HEIGHT_FIELD>();
    let screen = Screen {
        x: view_proj_row::<X_LANE>(params),
        y: view_proj_row::<Y_LANE>(params),
        w: view_proj_row::<W_LANE>(params),
        half: (width as f32 * HALF, height as f32 * HALF),
    };
    let subpixel = if width > 0 { 1.0 } else { 0.0 };
    (screen, subpixel)
}

/// Appends `object` to the list of `meshlet`, its lists `list_stride`
/// words apart, counting it in the meshlet's draw record.
#[inline(always)]
fn append(
    (draw, out): (
        &Storage<AtomicU32, 0, 6, ReadWrite>,
        &Storage<u32, 0, 7, ReadWrite>,
    ),
    (meshlet, object): (u32, u32),
    list_stride: u32,
) {
    let place = draw.atomic_add(meshlet * DRAW_WORDS + INSTANCE_COUNT_WORD, 1);
    out.store(meshlet * list_stride + place, object);
}

/// Reads the pair of listed instance `$id` and meshlet `y` of the level
/// record `$params` and returns from the enclosing entry unless it lies in
/// the record and survives the LOD, frustum, cone and pixel tests; else
/// evaluates to `(object, meshlet, model, bounds, list_stride)`. Every
/// uniform of the record is read before the first branch, so no read is
/// sunk into one. Early returns and nested `if`s only: a negated or
/// combined `bool` lowers to an `i1` `xor` llvm2gpu cannot translate yet
/// (#430).
macro_rules! visible_pair {
    ($id:expr, $params:expr, ($objects:expr, $visible:expr, $counts:expr, $bounds:expr)) => {{
        let region_first = $params.field_u32::<{ $crate::REGION_FIRST_FIELD }>();
        let count_word = $params.field_u32::<{ $crate::COUNT_WORD_FIELD }>();
        let region = $params.field_u32::<{ $crate::REGION_FIELD }>();
        let first_meshlet = $params.field_u32::<{ $crate::FIRST_MESHLET_FIELD }>();
        let meshlet_count = $params.field_u32::<{ $crate::MESHLETS_FIELD }>();
        let list_stride = $params.field_u32::<{ $crate::LIST_STRIDE_FIELD }>();
        let backface = $params.field_u32::<{ $crate::BACKFACE_FIELD }>() as f32;
        let eye = (
            $params.vec4_lane::<{ $crate::EYE_FIELD }, 0>(),
            $params.vec4_lane::<{ $crate::EYE_FIELD }, 1>(),
            $params.vec4_lane::<{ $crate::EYE_FIELD }, 2>(),
        );
        let (screen, subpixel) = $crate::load_screen(&$params);
        let lod_first = $params.field_u32::<{ $crate::LOD_FIRST_FIELD }>();
        let lod_scale = $params.field_f32::<{ $crate::LOD_SCALE_FIELD }>();
        let local = ::ornis_gpu_shader::global_invocation_lane::<1>();
        if local >= meshlet_count {
            return;
        }
        if $id >= $counts.load(count_word) {
            return;
        }
        if $id >= region {
            return;
        }
        let object = $visible.load(region_first + $id);
        let meshlet = first_meshlet + local;
        let model = $crate::load_model(&$objects, object * $crate::RECORD_WORDS);
        // Only with LOD records (a DAG's geometry): without them nothing
        // of the LOD test runs and no record is read. The arm only yields
        // the verdict, tested with the frustum's once the arms join: a
        // `return` inside it would make the function's exit the branch's
        // merge, and llvm2gpu would emit every later test once per arm. The
        // frustum work in the join also keeps LLVM from threading the
        // `0.0` arm past the test, which would bring that shape back.
        let lod_miss = if lod_first > 0 {
            let lod = $crate::load_lod(&$bounds, lod_first + meshlet * $crate::LOD_WORDS);
            let view = $crate::LodView { eye, lod_scale };
            $crate::cut_miss(model, lod, view)
        } else {
            0.0
        };
        let shape = $crate::load_bounds(&$bounds, meshlet * $crate::BOUNDS_WORDS);
        let outside = $crate::geometry::outside_frustum(&$params, model, shape);
        if outside || lod_miss > 0.0 {
            return;
        }
        // The switch scales the margin: `0` (both faces drawn) never drops.
        if $crate::geometry::cone_margin(model, shape, eye) * backface > 0.0 {
            return;
        }
        // So does the pixel switch: `0` (multisampled targets) never drops.
        let sphere = $crate::geometry::world_sphere(model, shape);
        if $crate::geometry::pixel_gap(sphere, screen) * subpixel > 0.0 {
            return;
        }
        (object, meshlet, model, shape, list_stride)
    }};
}

/// Reads walk pair `y · row · WORKGROUP + $id` of the pair pass `$walk`
/// (see [`walk`]) and returns from the enclosing entry unless it is one of
/// the pass's pairs (below the pair count in `$counts` and the pass's
/// cap) and survives the frustum, cone and pixel tests of
/// [`visible_pair!`] under the level record `$params` (the walk ran the
/// LOD test); else evaluates to `(object, meshlet, model, bounds,
/// list_stride)`. Every uniform is read before the first branch, so no
/// read is sunk into one.
macro_rules! walked_pair {
    (
        $id:expr,
        ($params:expr, $walk:expr),
        ($objects:expr, $bounds:expr, $walked:expr, $counts:expr)
    ) => {{
        let list_stride = $params.field_u32::<{ $crate::LIST_STRIDE_FIELD }>();
        let backface = $params.field_u32::<{ $crate::BACKFACE_FIELD }>() as f32;
        let eye = (
            $params.vec4_lane::<{ $crate::EYE_FIELD }, 0>(),
            $params.vec4_lane::<{ $crate::EYE_FIELD }, 1>(),
            $params.vec4_lane::<{ $crate::EYE_FIELD }, 2>(),
        );
        let (screen, subpixel) = $crate::load_screen(&$params);
        let row = $walk.field_u32::<{ $crate::walk::ROW_FIELD }>();
        let depth = $walk.field_u32::<{ $crate::walk::DEPTH_FIELD }>();
        let pairs_at = $walk.field_u32::<{ $crate::walk::PAIRS_AT_FIELD }>();
        let cap = $walk.field_u32::<{ $crate::walk::CAP_FIELD }>();
        let pair =
            ::ornis_gpu_shader::global_invocation_lane::<1>() * row * $crate::WORKGROUP + $id;
        let count = $counts.load(depth);
        if pair >= count || pair >= cap {
            return;
        }
        let at = pairs_at + pair * $crate::walk::ENTRY_WORDS;
        let object = $walked.load(at);
        let meshlet = $walked.load(at + 1);
        let model = $crate::load_model(&$objects, object * $crate::RECORD_WORDS);
        let shape = $crate::load_bounds(&$bounds, meshlet * $crate::BOUNDS_WORDS);
        if $crate::geometry::outside_frustum(&$params, model, shape) {
            return;
        }
        // The switch scales the margin: `0` (both faces drawn) never drops.
        if $crate::geometry::cone_margin(model, shape, eye) * backface > 0.0 {
            return;
        }
        // So does the pixel switch: `0` (multisampled targets) never drops.
        let sphere = $crate::geometry::world_sphere(model, shape);
        if $crate::geometry::pixel_gap(sphere, screen) * subpixel > 0.0 {
            return;
        }
        (object, meshlet, model, shape, list_stride)
    }};
}

pub mod occlusion;
pub mod stream;
pub mod walk;

/// Cull the pair of listed instance `id` and meshlet `y` of one level, and
/// append the instance to the meshlet's list when it stays.
///
/// Every uniform is read before the first branch, so no read is sunk into
/// one. Bindings: see the crate docs.
#[gpu_entry(compute(threads(64)))]
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main_meshlet")]`.
// qual:allow(srp, max_parameters=8) reason: "one parameter per pass binding; `#[gpu_entry]` strips the zero-sized resources, so the compiled entry is `cs_main_meshlet(i32)`"
#[allow(clippy::too_many_arguments)]
pub fn cs_main_meshlet(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<MeshletParams>,
    #[gpu(storage_buffer, group = 0, binding = 1, read_only)] objects: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 2, read_only)] visible: Storage<u32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 3, read_only)] counts: Storage<u32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 5, read_only)] bounds: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 6)] draw: Storage<AtomicU32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 7)] out: Storage<u32, ReadWrite>,
) {
    let (object, meshlet, _, _, list_stride) =
        visible_pair!(id, params, (objects, visible, counts, bounds));
    append((&draw, &out), (meshlet, object), list_stride);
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

/// Resets the instance count of meshlet `local` of one record and sets its
/// first instance to `meshlet · BASE_STRIDE_FIELD` and, in its first
/// invocation, sizes the record's `cs_main_meshlet` dispatch from
/// its level's listed count: [`listed_groups`] along `x`, the record's
/// meshlets along `y`. The host dispatches enough workgroups of
/// [`WORKGROUP`] per record to cover its meshlets, at least one.
///
/// Every uniform is read before the first branch, so no read is sunk into
/// one.
#[gpu_entry(compute(threads(64)))]
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main_meshlet_args")]`.
pub fn cs_main_meshlet_args(
    local: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<MeshletParams>,
    #[gpu(storage_buffer, group = 0, binding = 3, read_only)] counts: Storage<u32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 6)] draw: Storage<AtomicU32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 8)] dispatch: Storage<u32, ReadWrite>,
) {
    let count_word = params.field_u32::<COUNT_WORD_FIELD>();
    let region = params.field_u32::<REGION_FIELD>();
    let first_meshlet = params.field_u32::<FIRST_MESHLET_FIELD>();
    let meshlets = params.field_u32::<MESHLETS_FIELD>();
    let record = params.field_u32::<RECORD_FIELD>();
    let limit = params.field_u32::<GROUP_LIMIT_FIELD>();
    let base_stride = params.field_u32::<BASE_STRIDE_FIELD>();
    if local < meshlets {
        let meshlet = first_meshlet + local;
        let (count_at, first_at) = (
            meshlet * DRAW_WORDS + INSTANCE_COUNT_WORD,
            meshlet * DRAW_WORDS + FIRST_INSTANCE_WORD,
        );
        // Each word is set by an atomic add of `0` reading it, then one of
        // the difference (the binding is atomic, and atomics only add).
        let count = draw.atomic_add(count_at, 0);
        draw.atomic_add(count_at, 0u32.wrapping_sub(count));
        let first = draw.atomic_add(first_at, 0);
        draw.atomic_add(first_at, (meshlet * base_stride).wrapping_sub(first));
    }
    if local == 0 {
        let groups = listed_groups(counts.load(count_word), region, limit);
        let at = record * DISPATCH_WORDS;
        dispatch.store(at, groups);
        dispatch.store(at + 1, meshlets);
        dispatch.store(at + 2, 1);
    }
}

#[cfg(test)]
mod tests;
