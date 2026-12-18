//! The selection test in pure arithmetic: an LOD sphere carried into the
//! world by the instance's model matrix, how far its projected error lies
//! past the threshold, and the verdict on a cluster from its two spheres.
//! Nothing here touches a binding, so the unit tests run it on the host;
//! `ornis-gpu-meshlet-cull` runs the same verdict in its pair test.
//!
//! The inputs are finite: the host uploads a finite eye and LOD scale and
//! the DAG's finite spheres. Nothing here promises a result for a NaN or
//! an infinity (WGSL lets an implementation assume there are none).

use ornis_gpu_shader::abs;
use ornis_gpu_shader::sqrt;

use crate::walk::NODE_BAND;
use crate::{DRAWN, KEEP_BAND, SKIPPED};

/// The upper 3×4 of a model matrix, column-major.
#[derive(Clone, Copy)]
pub struct Model {
    /// First column (`x` axis).
    pub x: (f32, f32, f32),
    /// Second column.
    pub y: (f32, f32, f32),
    /// Third column.
    pub z: (f32, f32, f32),
    /// Translation.
    pub w: (f32, f32, f32),
}

/// One LOD sphere of a cluster in object space (see
/// `ornis_assets::cluster_dag::LodSphere`).
#[derive(Clone, Copy)]
pub struct Sphere {
    /// Centre.
    pub center: (f32, f32, f32),
    /// Radius.
    pub radius: f32,
    /// Simplification error in object units; negative for the parent of a
    /// root (no group simplified the cluster).
    pub error: f32,
}

/// A cluster's two LOD spheres: its own, and its parent's (the sphere of
/// the group that simplified it into the next level).
#[derive(Clone, Copy)]
pub struct LodBounds {
    /// The cluster's own sphere and error.
    pub own: Sphere,
    /// Its parent's sphere and error.
    pub parent: Sphere,
}

/// The view an LOD cut is taken for.
#[derive(Clone, Copy)]
pub struct LodView {
    /// World-space eye.
    pub eye: (f32, f32, f32),
    /// The pixels one world unit covers at distance one over the largest
    /// error a drawn cluster may show, in pixels.
    pub lod_scale: f32,
}

/// The larger of two values.
#[inline(always)]
fn greater(a: f32, b: f32) -> f32 {
    if b > a { b } else { a }
}

/// `dot(a, b)` of two triples, summed left to right.
#[inline(always)]
fn dot((ax, ay, az): (f32, f32, f32), (bx, by, bz): (f32, f32, f32)) -> f32 {
    ax * bx + ay * by + az * bz
}

/// The largest column length of `model`: what a length in object space
/// grows to at most in the world.
#[inline(always)]
pub(crate) fn largest_scale(model: Model) -> f32 {
    let squared = greater(
        greater(dot(model.x, model.x), dot(model.y, model.y)),
        dot(model.z, model.z),
    );
    sqrt(squared)
}

/// One row of `model · c − eye` summed left to right, the eye last, and
/// the magnitude of its terms.
#[inline(always)]
fn row(
    (mx, my, mz, mw): (f32, f32, f32, f32),
    (cx, cy, cz): (f32, f32, f32),
    eye: f32,
) -> (f32, f32) {
    let (a, b, c) = (mx * cx, my * cy, mz * cz);
    (
        a + b + c + mw - eye,
        abs(a) + abs(b) + abs(c) + abs(mw) + abs(eye),
    )
}

/// How far the projected error of `sphere` lies past the threshold, in
/// world units of distance, leaning `lean` toward showing: `reach −
/// distance + lean · terms`, where `reach = error · scale · lod_scale`
/// (`lod_scale` of `view`: the pixels one unit covers at distance one over
/// the threshold in pixels), `distance` is the eye's distance from the
/// world sphere (centre `model · c`, radius `r · scale`) and `terms` the
/// magnitude of everything the sum rounds: the reach, the length, the
/// radius and every term of `model · c − eye`. The reach leans as
/// `reach · (1 + lean)`, so an unbounded LOD scale (an infinite reach)
/// stays infinite instead of meeting `∞ − ∞`. Positive when the error
/// shows (the eye inside the sphere included), zero or negative when it
/// does not. A sphere without error never shows (`−1`), the parent of a
/// root always does (`1`).
///
/// `scale` is [`largest_scale`]: with a non-uniform scale the error grows
/// and the distance shrinks by the largest factor, which errs toward
/// detail.
///
/// Branch-free: the distance is computed for every sphere and the cases
/// are picked by value (`select`s in the WGSL). Early returns here, merged
/// into a verdict the caller branches on, let LLVM's jump threading copy
/// the caller's later tests once per return.
#[inline(always)]
pub(crate) fn error_margin(
    model: Model,
    sphere: Sphere,
    view: LodView,
    scale: f32,
    lean: f32,
) -> f32 {
    let LodView { eye, lod_scale } = view;
    let (x, size_x) = row(
        (model.x.0, model.y.0, model.z.0, model.w.0),
        sphere.center,
        eye.0,
    );
    let (y, size_y) = row(
        (model.x.1, model.y.1, model.z.1, model.w.1),
        sphere.center,
        eye.1,
    );
    let (z, size_z) = row(
        (model.x.2, model.y.2, model.z.2, model.w.2),
        sphere.center,
        eye.2,
    );
    let length = sqrt(dot((x, y, z), (x, y, z)));
    let radius = sphere.radius * scale;
    let reach = sphere.error * scale * lod_scale;
    let rest = length + radius + size_x + size_y + size_z;
    let shown = reach * (1.0 + lean) - (length - radius) + lean * rest;
    let positive = if sphere.error > 0.0 { shown } else { -1.0 };
    if sphere.error < 0.0 { 1.0 } else { positive }
}

/// How far a cluster of LOD bounds `lod` lies off the cut of `view` for
/// an instance placed by `model` (see `error_margin`): `0` when its own
/// error does not show and its parent's does (the cluster is drawn),
/// positive otherwise — `1` per failed condition. A pair test drops the
/// pair when it is positive.
///
/// Both tests lean toward keeping by [`KEEP_BAND`]: the own error shows
/// a band later, the parent's a band earlier. The siblings of a group read
/// its sphere as their parent, the clusters it produced as their own, and
/// nothing makes the two evaluations round alike — WGSL lets a compiler
/// fuse a multiply and an add or inline a call differently at each site,
/// and its `sqrt` is only accurate to a few ulps. The band is several
/// times the worst rounding of the sum, so for a sphere within rounding of
/// the threshold the group may draw at both levels (an overlap below a
/// pixel's error), never at neither (a hole).
///
/// Branch-free (see `error_margin`). The two conditions are counted as
/// `f32`s rather than combined as `bool`s: a negated or combined `bool`
/// lowers to an `i1` `xor` llvm2gpu cannot translate yet (#430).
#[inline(always)]
pub fn cut_miss(model: Model, lod: LodBounds, view: LodView) -> f32 {
    let scale = largest_scale(model);
    let too_coarse = if error_margin(model, lod.own, view, scale, -KEEP_BAND) > 0.0 {
        1.0
    } else {
        0.0
    };
    let too_fine = if error_margin(model, lod.parent, view, scale, KEEP_BAND) > 0.0 {
        0.0
    } else {
        1.0
    };
    too_coarse + too_fine
}

/// The verdict on a cluster (see [`cut_miss`]): [`DRAWN`] when its own
/// error does not show and its parent's does, else [`SKIPPED`].
#[inline(always)]
pub(crate) fn selected(model: Model, lod: LodBounds, view: LodView) -> u32 {
    if cut_miss(model, lod, view) > 0.0 {
        SKIPPED
    } else {
        DRAWN
    }
}

/// Whether a hierarchy node whose LOD sphere is `lod` surely holds nothing
/// the view draws for an instance placed by `model`: its error does not
/// show even leaning toward showing by [`NODE_BAND`] (see
/// `error_margin`). A node's sphere holds the parent sphere of every group
/// below with at least their error, so when it misses, the parent test of
/// [`cut_miss`] fails for every cluster below. A node with a root below
/// (a negative error) never misses, one without error always does.
#[inline(always)]
pub(crate) fn node_misses(model: Model, lod: Sphere, view: LodView) -> bool {
    let margin = || error_margin(model, lod, view, largest_scale(model), NODE_BAND);
    margin() <= 0.0
}
