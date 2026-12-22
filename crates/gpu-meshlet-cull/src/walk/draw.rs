//! The drawing walk (#385 step 5h): the walk pass of a frame whose pairs go
//! to the lists. Its leaves test the members of their instance's cut as
//! `cs_main_meshlet` tests a pair (frustum, cone, pixel) and append the
//! instance to the lists of those they keep, so the walk needs no pair
//! pass, no pairs and no pair count to dispatch from (see the `walk`
//! module docs).

use ornis_gpu_cluster_lod::walk::Hierarchy;
use ornis_gpu_shader::AtomicU32;
use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::ReadWrite;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::gpu_entry;

use super::gather::{Share, member_hit};
use super::{MeshletWalk, Tree, hierarchy, load_pass, walk_pass};
use crate::geometry::{Model, Screen, cone_margin, outside_frustum, pixel_gap, world_sphere};
use crate::{
    BACKFACE_FIELD, BOUNDS_WORDS, EYE_FIELD, LIST_STRIDE_FIELD, MeshletParams, append, load_bounds,
    load_screen,
};

/// The uniforms of `cs_main_meshlet`'s pair test past its LOD test, read
/// before the pass's first branch.
#[derive(Clone, Copy)]
struct PairTest {
    /// The eye, for the cone test.
    eye: (f32, f32, f32),
    /// The cone switch: `0` (both faces drawn) never drops.
    backface: f32,
    /// The target, for the pixel test.
    screen: Screen,
    /// The pixel switch: `0` (multisampled targets) never drops.
    subpixel: f32,
    /// Words between two meshlets' lists.
    list_stride: u32,
}

/// Reads the pair test's uniforms from level record `params`.
#[inline(always)]
fn load_pair_test(params: &Uniform<MeshletParams, 0, 0>) -> PairTest {
    let (screen, subpixel) = load_screen(params);
    PairTest {
        eye: (
            params.vec4_lane::<EYE_FIELD, 0>(),
            params.vec4_lane::<EYE_FIELD, 1>(),
            params.vec4_lane::<EYE_FIELD, 2>(),
        ),
        backface: params.field_u32::<BACKFACE_FIELD>() as f32,
        screen,
        subpixel,
        list_stride: params.field_u32::<LIST_STRIDE_FIELD>(),
    }
}

/// Whether meshlet `meshlet` of an instance with model `model` survives
/// `cs_main_meshlet`'s frustum, cone and pixel tests. Early returns only:
/// a negated or combined `bool` lowers to an `i1` `xor` llvm2gpu cannot
/// translate yet (#430).
// qual:allow(test_quality, untested) reason: "reads GPU bindings; the device gate `tests/meshlet_cull_parity/dag_walk.rs` runs it"
#[inline(always)]
fn kept(
    (params, bounds): (&Uniform<MeshletParams, 0, 0>, &Storage<f32, 0, 5, ReadOnly>),
    test: PairTest,
    model: Model,
    meshlet: u32,
) -> bool {
    let shape = load_bounds(bounds, meshlet * BOUNDS_WORDS);
    if outside_frustum(params, model, shape) {
        return false;
    }
    if cone_margin(model, shape, test.eye) * test.backface > 0.0 {
        return false;
    }
    let sphere = world_sphere(model, shape);
    if pixel_gap(sphere, test.screen) * test.subpixel > 0.0 {
        return false;
    }
    true
}

/// Tests each member of the entry's leaf in its instance's cut
/// (`member_hit`) as `cs_main_meshlet` does past its LOD test, and
/// appends the instance to the list of each it keeps.
// qual:allow(test_quality, untested) reason: "reads and writes GPU bindings; the device gate `tests/meshlet_cull_parity/dag_walk.rs` runs it"
#[inline(always)]
fn draw_hits(
    share: Share,
    test: PairTest,
    (params, bounds, tree): (
        &Uniform<MeshletParams, 0, 0>,
        &Storage<f32, 0, 5, ReadOnly>,
        Tree<'_>,
    ),
    sink: (
        &Storage<AtomicU32, 0, 6, ReadWrite>,
        &Storage<u32, 0, 7, ReadWrite>,
    ),
) {
    if share.hit_count == 0 {
        return;
    }
    let mut member = 0;
    while member < share.members.count {
        let meshlet = tree.tree_word(share.members.first + member);
        if member_hit(share, bounds, member, meshlet) {
            let model = share.visit.model;
            if kept((params, bounds), test, model, meshlet) {
                let pair = (meshlet, share.visit.object);
                append(sink, pair, test.list_stride);
            }
        }
        member += 1;
    }
}

/// Visits entry `y · row · WORKGROUP + id` of pass `depth` (at most
/// `CAP_FIELD` of its count; see `walk_pass`), and for a leaf tests each
/// member of its instance's cut and appends the instance to the lists of
/// those it keeps. Every uniform is read before the first branch, so no
/// read is sunk into one. Bindings: see the `walk` module docs.
#[gpu_entry(compute(threads(64)))]
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main_meshlet_walk_draw")]`.
// qual:allow(srp, max_parameters=11) reason: "one parameter per pass binding; `#[gpu_entry]` strips the zero-sized resources, so the compiled entry is `cs_main_meshlet_walk_draw(i32)`"
#[allow(clippy::too_many_arguments)]
pub fn cs_main_meshlet_walk_draw(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<MeshletParams>,
    #[gpu(uniform, group = 0, binding = 15)] walk: Uniform<MeshletWalk>,
    #[gpu(storage_buffer, group = 0, binding = 1, read_only)] objects: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 2, read_only)] visible: Storage<u32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 5, read_only)] bounds: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 6)] draw: Storage<AtomicU32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 7)] out: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 18)] walked: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 19)] counts: Storage<AtomicU32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 20)] next: Storage<AtomicU32, ReadWrite>,
) {
    let pass = load_pass(&params, &walk, id);
    let test = load_pair_test(&params);
    let reads = (&params, &objects, &visible, &bounds);
    let (share, _) = walk_pass(pass, reads, (&walked, &counts, &next), false);
    let tree = hierarchy(&walked, pass.seeds_at);
    draw_hits(share, test, (&params, &bounds, tree), (&draw, &out));
}
