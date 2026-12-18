//! The LOD cut through a cluster DAG (#385) for the stable Rust → LLVM IR
//! path: which clusters of `ornis_assets::cluster_dag::ClusterDag` an
//! instance draws for one view.
//!
//! One invocation per pair of a cluster (`x`) and an instance (`y`). The
//! pair is selected when the cluster's own error does not show and its
//! parent's does — the CPU reference is `ClusterDag::select`, with the
//! instance's model matrix taking the place of the object-space eye:
//!
//! * both LOD spheres of the cluster (the [`LOD_WORDS`] words of its
//!   record) are carried into the world by the model matrix, the radius
//!   and the error scaled by its largest column length (a non-uniform
//!   scale errs toward detail);
//! * an error shows when it covers more than the threshold in pixels at
//!   the eye's distance from the sphere, or when the eye lies inside the
//!   sphere. The test is `error · scale · lod_scale > distance`, with
//!   [`LOD_SCALE_FIELD`] the pixels one unit covers at distance one over
//!   the threshold (no division, so no infinity: the parent of a root is
//!   a negative error, which always shows).
//!
//! The siblings of a group read its sphere as their parent, the clusters
//! the group produced as their own, and nothing in WGSL makes those two
//! evaluations round alike (a compiler may fuse or inline differently at
//! each site). Both tests therefore lean toward keeping by [`KEEP_BAND`],
//! several times the worst rounding of the margin: a sphere within
//! rounding of the threshold may draw its group at both levels (an
//! overlap below a pixel's error), never at neither (a hole). The verdict
//! differs from the CPU reference only within that band of the threshold.
//!
//! The verdict goes to the pair's word of the output (`1` drawn, `0` not),
//! `instance · clusters + cluster`: a dense map the parity gates read back
//! and the meshlet culling's lists will fold in (#385, next step).
//!
//! # Bindings
//!
//! | group | binding | resource |
//! |---|---|---|
//! | 0 | 0 | [`ClusterLodParams`] uniform |
//! | 0 | 1 | `PerObject` records, read as `f32` words ([`RECORD_WORDS`] each) |
//! | 0 | 2 | LOD records: [`LOD_WORDS`] `f32`s per cluster |
//! | 0 | 3 | output: one word per pair |
//!
//! # The walk
//!
//! [`walk`] finds the same cut from the root of the DAG's hierarchy down,
//! one pass per depth ([`walk::cs_main_dag_walk_args`] and
//! [`walk::cs_main_dag_walk`]), testing only the clusters of the groups
//! whose parent error may show.

#![no_std]
#![warn(missing_docs)]

use ornis_gpu_shader::GpuStruct;
use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::ReadWrite;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::TYPE_TAG_F32;
use ornis_gpu_shader::TYPE_TAG_U32;
use ornis_gpu_shader::TYPE_TAG_VEC4;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::gpu_entry;

mod lod;
pub mod walk;

use lod::selected;
// The pair test of `ornis-gpu-meshlet-cull` runs the same verdict: these
// are shared kernel arithmetic, not an API of the crate.
#[doc(hidden)]
pub use lod::{LodBounds, LodView, Model, Sphere, cut_miss, node_misses};

/// The dispatch record (`32` bytes, laid out like the host struct): the
/// eye as a `vec4`, the LOD scale, then [`PARAMS_WORDS`] `u32`s.
pub struct ClusterLodParams;

impl GpuStruct for ClusterLodParams {
    /// The dispatch record is struct 0.
    const ID: u32 = 0;
    /// One `vec4`, one `f32`, then the `u32` fields.
    const FIELD_TAGS: &'static [u8] = &[
        TYPE_TAG_VEC4,
        TYPE_TAG_F32,
        TYPE_TAG_U32,
        TYPE_TAG_U32,
        TYPE_TAG_U32,
    ];
}

/// `u32` fields after the eye and the LOD scale of [`ClusterLodParams`].
pub const PARAMS_WORDS: usize = 3;
/// Field of the world-space eye (`vec4`, `w` unused).
pub const EYE_FIELD: usize = 0;
/// Field of the LOD scale: the pixels one world unit covers at distance
/// one (the viewport height over `2 · tan(fov_y / 2)`) over the largest
/// error a drawn cluster may show, in pixels.
pub const LOD_SCALE_FIELD: usize = 1;
/// Field of the first cluster's record in the LOD records.
pub const FIRST_CLUSTER_FIELD: usize = 2;
/// Field of the cluster count (the dispatch's `x` extent).
pub const CLUSTERS_FIELD: usize = 3;
/// Field of the instance count (the dispatch's `y` extent): instance `y`
/// is the `y`-th `PerObject` record.
pub const INSTANCES_FIELD: usize = 4;

/// Invocations of one workgroup (along `x`, clusters).
pub const WORKGROUP: u32 = 64;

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

/// `f32` words of one cluster's LOD record: its own sphere (centre,
/// radius), its parent's sphere, its own error, its parent's error
/// (negative for a root), two words of padding.
pub const LOD_WORDS: u32 = 12;
/// Word of the own sphere's centre.
pub const OWN_CENTER_WORD: u32 = 0;
/// Word of the own sphere's radius.
pub const OWN_RADIUS_WORD: u32 = 3;
/// Word of the parent sphere's centre.
pub const PARENT_CENTER_WORD: u32 = 4;
/// Word of the parent sphere's radius.
pub const PARENT_RADIUS_WORD: u32 = 7;
/// Word of the own error.
pub const OWN_ERROR_WORD: u32 = 8;
/// Word of the parent's error.
pub const PARENT_ERROR_WORD: u32 = 9;

/// Share of the magnitudes a margin sums by which both LOD tests lean
/// toward keeping a cluster (`2⁻¹⁸`, 64 `f32` ulps of them): the own
/// error shows that much later, the parent's that much earlier. The
/// margin rounds by about 20 ulps of its terms at worst (`sqrt` taken at
/// WGSL's accuracy), so two evaluations of one sphere never disagree past
/// the band, and the cut overlaps instead of opening a hole.
pub const KEEP_BAND: f32 = 1.0 / 262_144.0;

/// The output word of a selected pair.
pub const DRAWN: u32 = 1;
/// The output word of a pair left out.
pub const SKIPPED: u32 = 0;

/// The upper three rows of column `COLUMN` of the model matrix of the
/// record at word `record`.
// qual:allow(test_quality, untested) reason: "reads a GPU binding; the device gate `tests/cluster_lod_parity.rs` runs it"
#[inline(always)]
fn load_column<const COLUMN: u32>(
    objects: &Storage<f32, 0, 1, ReadOnly>,
    record: u32,
) -> (f32, f32, f32) {
    let at = record + COLUMN * COLUMN_WORDS;
    (objects.load(at), objects.load(at + 1), objects.load(at + 2))
}

/// The model matrix of the `PerObject` record of `instance`.
// qual:allow(test_quality, untested) reason: "reads a GPU binding; the device gate `tests/cluster_lod_parity.rs` runs it"
#[inline(always)]
pub(crate) fn load_model(objects: &Storage<f32, 0, 1, ReadOnly>, instance: u32) -> Model {
    let record = instance * RECORD_WORDS;
    Model {
        x: load_column::<X_COLUMN>(objects, record),
        y: load_column::<Y_COLUMN>(objects, record),
        z: load_column::<Z_COLUMN>(objects, record),
        w: load_column::<W_COLUMN>(objects, record),
    }
}

/// The LOD bounds of the record at word `base` of `lods` (any binding:
/// `ornis-gpu-meshlet-cull` reads the records after its meshlet bounds).
// qual:allow(test_quality, untested) reason: "reads a GPU binding; the device gates `tests/cluster_lod_parity.rs` and `tests/meshlet_cull_parity.rs` run it"
#[inline(always)]
pub fn load_lod<const GROUP: u32, const BINDING: u32>(
    lods: &Storage<f32, GROUP, BINDING, ReadOnly>,
    base: u32,
) -> LodBounds {
    let sphere = |center: u32, radius: u32, error: u32| Sphere {
        center: (
            lods.load(center),
            lods.load(center + 1),
            lods.load(center + 2),
        ),
        radius: lods.load(radius),
        error: lods.load(error),
    };
    LodBounds {
        own: sphere(
            base + OWN_CENTER_WORD,
            base + OWN_RADIUS_WORD,
            base + OWN_ERROR_WORD,
        ),
        parent: sphere(
            base + PARENT_CENTER_WORD,
            base + PARENT_RADIUS_WORD,
            base + PARENT_ERROR_WORD,
        ),
    }
}

/// Select or skip the pair of cluster `id` and instance `y`: [`DRAWN`] to
/// its output word when the cluster's own error does not show and its
/// parent's does, else [`SKIPPED`].
///
/// Every uniform is read before the first branch, so no read is sunk into
/// one. Early returns only: a negated or combined `bool` lowers to an `i1`
/// `xor` llvm2gpu cannot translate yet (#430). Bindings: see the crate
/// docs.
#[gpu_entry(compute(threads(64)))]
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main_cluster_lod")]`.
pub fn cs_main_cluster_lod(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<ClusterLodParams>,
    #[gpu(storage_buffer, group = 0, binding = 1, read_only)] objects: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 2, read_only)] lods: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 3)] out: Storage<u32, ReadWrite>,
) {
    let eye = (
        params.vec4_lane::<EYE_FIELD, 0>(),
        params.vec4_lane::<EYE_FIELD, 1>(),
        params.vec4_lane::<EYE_FIELD, 2>(),
    );
    let lod_scale = params.field_f32::<LOD_SCALE_FIELD>();
    let first_cluster = params.field_u32::<FIRST_CLUSTER_FIELD>();
    let clusters = params.field_u32::<CLUSTERS_FIELD>();
    let instances = params.field_u32::<INSTANCES_FIELD>();
    let instance = ornis_gpu_shader::global_invocation_lane::<1>();
    if id >= clusters {
        return;
    }
    if instance >= instances {
        return;
    }
    let at = instance * clusters + id;
    let model = load_model(&objects, instance);
    let base = (first_cluster + id) * LOD_WORDS;
    let view = LodView { eye, lod_scale };
    out.store(at, selected(model, load_lod(&lods, base), view));
}

#[cfg(test)]
mod tests;
