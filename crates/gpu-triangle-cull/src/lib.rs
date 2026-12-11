//! Per-triangle culling of custom meshes (#235) for the stable Rust → LLVM
//! IR path.
//!
//! One invocation per triangle of one custom draw (one level of its index
//! buffer) projects the three vertices exactly like the g-buffer vertex
//! stage — `view_proj · (model · position)` — and decides whether the
//! rasterizer could produce a single fragment from it. A triangle that
//! cannot is replaced by a degenerate one; every other triangle is copied
//! unchanged. The output keeps the input's triangle order and length, so
//! the colour passes draw it with the same `draw_indexed` call and the same
//! base vertex: no indirect draw, no `first_instance` feature, no reorder
//! that could change which of two equal-depth fragments wins.
//!
//! A triangle is dropped when it is
//!
//! * **degenerate** — two of its indices are equal;
//! * **outside the frustum** — all three vertices lie beyond the same clip
//!   plane (left, right, bottom, top or near), the half-spaces widened by a
//!   guard band;
//! * **back-facing** — its signed screen area is negative by more than the
//!   snapping slack (`cull_mode: Back`, `front_face: Ccw`);
//! * **sub-pixel** — its screen bounding box, grown by the slack, holds no
//!   pixel centre on one axis. Only with single-sample targets: with MSAA a
//!   sample off the pixel centre can still be covered.
//!
//! Every test errs toward keeping. The screen tests run only when all three
//! vertices lie in front of the eye; the slack ([`SNAP_SLACK`] pixels) is
//! far wider than the rasterizer's sub-pixel snapping and the rounding gap
//! between this kernel and the vertex stage, so a dropped triangle is one
//! the hardware would not have rasterized either — the frame stays bit
//! for bit the frame of the unculled draw.
//!
//! A dropped triangle becomes `(s, s, s)` with `s` the first index of the
//! draw: one shared vertex, so the vertices only dropped triangles use are
//! never shaded.
//!
//! # Bindings
//!
//! | group | binding | resource |
//! |---|---|---|
//! | 0 | 0 | [`Camera`] uniform (the frame's `view_proj`) |
//! | 0 | 1 | `PerObject` records, read as `f32` words |
//! | 0 | 2 | output indices (read-write) |
//! | 0 | 3 | [`CullParams`] uniform (one record per draw, dynamic offset) |
//! | 1 | 0 | the draw's vertex rows, read as `f32` words |
//! | 1 | 1 | the draw's source indices |

#![no_std]
#![warn(missing_docs)]

use ornis_gpu_shader::GpuStruct;
use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::ReadWrite;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::TYPE_TAG_U32;
use ornis_gpu_shader::TYPE_TAG_VEC4;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::abs;
use ornis_gpu_shader::ceil;
use ornis_gpu_shader::floor;
use ornis_gpu_shader::gpu_entry;

/// The frame camera's view-projection: the first four `vec4` columns of the
/// host `CameraUniform` (the rest of the struct is not read; a binding may
/// be larger than the struct it backs).
pub struct Camera;

impl GpuStruct for Camera {
    /// The camera uniform is struct 0.
    const ID: u32 = 0;
    /// Four `vec4` columns.
    const FIELD_TAGS: &'static [u8] = &[TYPE_TAG_VEC4, TYPE_TAG_VEC4, TYPE_TAG_VEC4, TYPE_TAG_VEC4];
}

/// One draw's dispatch record (`48` bytes, laid out like the host struct;
/// the last three words pad it to a 16-byte multiple).
pub struct CullParams;

impl GpuStruct for CullParams {
    /// The per-draw uniform is struct 1.
    const ID: u32 = 1;
    /// Twelve `u32`s.
    const FIELD_TAGS: &'static [u8] = &[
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

/// Field of the draw's first source index (in indices).
pub const FIRST_INDEX_FIELD: usize = 0;
/// Field of the draw's triangle count (the dispatch size).
pub const TRIANGLES_FIELD: usize = 1;
/// Field of the first output index the draw writes.
pub const OUTPUT_FIELD: usize = 2;
/// Field of the draw's `PerObject` slot.
pub const SLOT_FIELD: usize = 3;
/// Field of the vertex row width in words.
pub const STRIDE_FIELD: usize = 4;
/// Field of the draw's base vertex (`draw_indexed`'s, added to every index
/// before the vertex rows are read; the output keeps the raw indices).
pub const BASE_VERTEX_FIELD: usize = 5;
/// Field of the colour target's width in pixels.
pub const WIDTH_FIELD: usize = 6;
/// Field of the colour target's height in pixels.
pub const HEIGHT_FIELD: usize = 7;
/// Field of the sub-pixel switch: `1` tests pixel centres (single-sample
/// targets), `0` skips the test (MSAA).
pub const SUBPIXEL_FIELD: usize = 8;

/// Field of the view-projection's first column in [`Camera`].
const COLUMN_X: usize = 0;
/// Field of the second column.
const COLUMN_Y: usize = 1;
/// Field of the third column.
const COLUMN_Z: usize = 2;
/// Field of the translation column.
const COLUMN_W: usize = 3;

/// Words of one `PerObject` record (208 bytes).
pub const RECORD_WORDS: u32 = 52;
/// Words per matrix column.
const COLUMN_WORDS: u32 = 4;
/// Word of the model matrix's third column.
const THIRD_COLUMN_WORD: u32 = 2 * COLUMN_WORDS;
/// Word of the model matrix's translation column.
const TRANSLATION_WORD: u32 = THIRD_COLUMN_WORD + COLUMN_WORDS;
/// Indices of one triangle.
pub const TRIANGLE_INDICES: u32 = 3;

/// Lane of `x` in a column.
const X_LANE: u32 = 0;
/// Lane of `y`.
const Y_LANE: u32 = 1;
/// Lane of `z`.
const Z_LANE: u32 = 2;

/// One half: maps NDC `[-1, 1]` onto `[0, size]` and puts pixel centres at
/// half-integers.
const HALF: f32 = 0.5;
/// Clip-space `w` at or below which a vertex counts as at or behind the
/// eye: the screen tests keep such a triangle.
const MIN_W: f32 = 1.0e-6;
/// Slack in pixels by which every screen test is widened (the rasterizer
/// snaps to 1/256 pixel; the projection here may round differently from
/// the vertex stage).
pub const SNAP_SLACK: f32 = 0.0625;
/// The slack's contribution to a signed doubled area: `4 · SNAP_SLACK²`,
/// the second-order term of moving every vertex by the slack.
const AREA_SLACK: f32 = 4.0 * SNAP_SLACK * SNAP_SLACK;
/// Slack of the near-plane test, relative to `|w|`.
const DEPTH_SLACK: f32 = 1.0 / 1024.0;

/// A clip-space position.
#[derive(Clone, Copy)]
struct Clip {
    /// Clip `x`.
    x: f32,
    /// Clip `y`.
    y: f32,
    /// Clip `z`.
    z: f32,
    /// Homogeneous `w`.
    w: f32,
}

/// A screen position in pixels, `y` up.
#[derive(Clone, Copy)]
struct Pixel {
    /// Pixel `x`.
    x: f32,
    /// Pixel `y`.
    y: f32,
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

/// Row `LANE` of the model matrix of the record at `record` applied to
/// `(x, y, z, 1)` — the sums of the g-buffer vertex stage, in its order.
// qual:allow(test_quality, untested) reason: "shader helper; the host parity gates run the generated WGSL, not this Rust function"
#[inline(always)]
fn world_lane<const LANE: u32>(
    objects: &Storage<f32, 0, 1, ReadOnly>,
    record: u32,
    (x, y, z): (f32, f32, f32),
) -> f32 {
    objects.load(record + LANE) * x
        + objects.load(record + COLUMN_WORDS + LANE) * y
        + objects.load(record + THIRD_COLUMN_WORD + LANE) * z
        + objects.load(record + TRANSLATION_WORD + LANE)
}

/// Lane `LANE` of `view_proj · (x, y, z, 1)`.
// qual:allow(test_quality, untested) reason: "reads the camera uniform; the host build has no uniform, and the triangle-cull device gates cover the projection"
#[inline(always)]
fn clip_lane<const LANE: usize>(camera: &Uniform<Camera, 0, 0>, (x, y, z): (f32, f32, f32)) -> f32 {
    camera.vec4_lane::<COLUMN_X, LANE>() * x
        + camera.vec4_lane::<COLUMN_Y, LANE>() * y
        + camera.vec4_lane::<COLUMN_Z, LANE>() * z
        + camera.vec4_lane::<COLUMN_W, LANE>()
}

/// Clip position of vertex `index + base_vertex` of the draw (rows of
/// `stride` words, position first) under the record at `record`.
// qual:allow(test_quality, untested) reason: "shader helper; the host parity gates run the generated WGSL, not this Rust function"
#[inline(always)]
fn project(
    (camera, objects): (&Uniform<Camera, 0, 0>, &Storage<f32, 0, 1, ReadOnly>),
    vertices: &Storage<f32, 1, 0, ReadOnly>,
    (record, stride, base_vertex): (u32, u32, u32),
    index: u32,
) -> Clip {
    let row = index.wrapping_add(base_vertex) * stride;
    let local = (
        vertices.load(row + X_LANE),
        vertices.load(row + Y_LANE),
        vertices.load(row + Z_LANE),
    );
    let world = (
        world_lane::<X_LANE>(objects, record, local),
        world_lane::<Y_LANE>(objects, record, local),
        world_lane::<Z_LANE>(objects, record, local),
    );
    Clip {
        x: clip_lane::<{ X_LANE as usize }>(camera, world),
        y: clip_lane::<{ Y_LANE as usize }>(camera, world),
        z: clip_lane::<{ Z_LANE as usize }>(camera, world),
        w: clip_lane::<{ COLUMN_W }>(camera, world),
    }
}

/// Whether all three vertices lie beyond one clip plane, each plane moved
/// outward by `guard_x`/`guard_y` (NDC units) and the near plane by
/// [`DEPTH_SLACK`]. Linear in clip space, so it holds for any `w`.
#[inline(always)]
fn outside_frustum(a: Clip, b: Clip, c: Clip, (guard_x, guard_y): (f32, f32)) -> bool {
    let left = greater(
        greater(a.x + a.w * guard_x, b.x + b.w * guard_x),
        c.x + c.w * guard_x,
    );
    let right = greater(
        greater(a.w * guard_x - a.x, b.w * guard_x - b.x),
        c.w * guard_x - c.x,
    );
    let bottom = greater(
        greater(a.y + a.w * guard_y, b.y + b.w * guard_y),
        c.y + c.w * guard_y,
    );
    let top = greater(
        greater(a.w * guard_y - a.y, b.w * guard_y - b.y),
        c.w * guard_y - c.y,
    );
    let near = greater(
        greater(a.z + abs(a.w) * DEPTH_SLACK, b.z + abs(b.w) * DEPTH_SLACK),
        c.z + abs(c.w) * DEPTH_SLACK,
    );
    // Each plane's value is the largest signed distance of the three
    // vertices: negative when all three lie beyond it. One such plane
    // suffices, so the triangle is outside when the smallest is negative.
    let closest = lesser(lesser(left, right), lesser(lesser(bottom, top), near));
    closest < 0.0
}

/// Screen position of a vertex in front of the eye, `y` up.
#[inline(always)]
fn to_pixel(clip: Clip, (half_width, half_height): (f32, f32)) -> Pixel {
    Pixel {
        x: clip.x / clip.w * half_width + half_width,
        y: clip.y / clip.w * half_height + half_height,
    }
}

/// Whether the triangle faces away by more than the snapping slack: its
/// doubled signed area (`y` up, counter-clockwise front) is negative even
/// after moving every vertex by [`SNAP_SLACK`] pixels.
#[inline(always)]
fn back_facing(a: Pixel, b: Pixel, c: Pixel) -> bool {
    let (ab_x, ab_y) = (b.x - a.x, b.y - a.y);
    let (ac_x, ac_y) = (c.x - a.x, c.y - a.y);
    let area = ab_x * ac_y - ab_y * ac_x;
    let extent = abs(ab_x) + abs(ab_y) + abs(ac_x) + abs(ac_y);
    area + 2.0 * SNAP_SLACK * extent + AREA_SLACK < 0.0
}

/// Whether the span `low..=high` (grown by the slack) holds no pixel
/// centre `k + 1/2`.
#[inline(always)]
fn misses_centres(low: f32, high: f32) -> bool {
    ceil(low - SNAP_SLACK - HALF) > floor(high + SNAP_SLACK - HALF)
}

/// Whether the triangle's screen bounding box holds no pixel centre on
/// the `x` axis.
#[inline(always)]
fn misses_columns(a: Pixel, b: Pixel, c: Pixel) -> bool {
    misses_centres(
        lesser(lesser(a.x, b.x), c.x),
        greater(greater(a.x, b.x), c.x),
    )
}

/// Whether the triangle's screen bounding box holds no pixel centre on
/// the `y` axis.
#[inline(always)]
fn misses_rows(a: Pixel, b: Pixel, c: Pixel) -> bool {
    misses_centres(
        lesser(lesser(a.y, b.y), c.y),
        greater(greater(a.y, b.y), c.y),
    )
}

/// The frustum guard band in NDC units: [`SNAP_SLACK`] pixels of a
/// `width`×`height` target beyond each edge.
#[inline(always)]
fn guard_band((width, height): (f32, f32)) -> (f32, f32) {
    (
        1.0 + 2.0 * SNAP_SLACK / width,
        1.0 + 2.0 * SNAP_SLACK / height,
    )
}

/// The smallest clip `w` of the triangle.
#[inline(always)]
fn nearest_w(a: Clip, b: Clip, c: Clip) -> f32 {
    lesser(lesser(a.w, b.w), c.w)
}

/// Cull triangle `id` of one draw: copy its three indices to the output, or
/// leave the degenerate `(s, s, s)` when it cannot produce a fragment.
///
/// The degenerate triangle is written first and every culling test returns
/// early; a surviving triangle overwrites it. Each test is its own `if` on
/// one comparison — no boolean is combined or carried across a branch,
/// which the translator cannot lower. Every uniform is read before the
/// first branch, so no read is sunk into one. Bindings: see the crate docs.
#[gpu_entry(compute(threads(64)))]
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main")]`.
// qual:allow(srp, max_parameters=7) reason: "one parameter per pass binding; `#[gpu_entry]` strips the zero-sized resources, so the compiled entry is `cs_main(i32)`"
#[allow(clippy::too_many_arguments)]
pub fn cs_main(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] camera: Uniform<Camera>,
    #[gpu(storage_buffer, group = 0, binding = 1, read_only)] objects: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 2)] out: Storage<u32, ReadWrite>,
    #[gpu(uniform, group = 0, binding = 3)] params: Uniform<CullParams>,
    #[gpu(storage_buffer, group = 1, binding = 0, read_only)] vertices: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 1, binding = 1, read_only)] indices: Storage<u32, ReadOnly>,
) {
    let first = params.field_u32::<FIRST_INDEX_FIELD>();
    let triangles = params.field_u32::<TRIANGLES_FIELD>();
    let output = params.field_u32::<OUTPUT_FIELD>();
    let record = params.field_u32::<SLOT_FIELD>() * RECORD_WORDS;
    let rows = (
        record,
        params.field_u32::<STRIDE_FIELD>(),
        params.field_u32::<BASE_VERTEX_FIELD>(),
    );
    let size = (
        params.field_u32::<WIDTH_FIELD>() as f32,
        params.field_u32::<HEIGHT_FIELD>() as f32,
    );
    let subpixel = params.field_u32::<SUBPIXEL_FIELD>();
    if id >= triangles {
        return;
    }
    let source = first + id * TRIANGLE_INDICES;
    let target = output + id * TRIANGLE_INDICES;
    let shared = indices.load(first);
    out.store(target, shared);
    out.store(target + 1, shared);
    out.store(target + 2, shared);
    let i0 = indices.load(source);
    let i1 = indices.load(source + 1);
    let i2 = indices.load(source + 2);
    if i0 == i1 {
        return;
    }
    if i1 == i2 {
        return;
    }
    if i0 == i2 {
        return;
    }
    let bindings = (&camera, &objects);
    let a = project(bindings, &vertices, rows, i0);
    let b = project(bindings, &vertices, rows, i1);
    let c = project(bindings, &vertices, rows, i2);
    if outside_frustum(a, b, c, guard_band(size)) {
        return;
    }
    if nearest_w(a, b, c) > MIN_W {
        let half = (size.0 * HALF, size.1 * HALF);
        let (a, b, c) = (to_pixel(a, half), to_pixel(b, half), to_pixel(c, half));
        if back_facing(a, b, c) {
            return;
        }
        if subpixel > 0 {
            if misses_columns(a, b, c) {
                return;
            }
            if misses_rows(a, b, c) {
                return;
            }
        }
    }
    out.store(target, i0);
    out.store(target + 1, i1);
    out.store(target + 2, i2);
}

#[cfg(test)]
mod tests {
    use super::{
        Clip, Pixel, SNAP_SLACK, back_facing, guard_band, misses_centres, misses_columns,
        misses_rows, nearest_w, outside_frustum, to_pixel,
    };

    /// A clip position with `w` = 1 (NDC = clip).
    fn ndc(x: f32, y: f32, z: f32) -> Clip {
        Clip { x, y, z, w: 1.0 }
    }

    /// A screen position.
    fn px(x: f32, y: f32) -> Pixel {
        Pixel { x, y }
    }

    /// A triangle wholly past one side plane is outside; one straddling the
    /// edge, or past different planes with each vertex, is not.
    #[test]
    fn frustum_drops_only_triangles_past_one_plane() {
        let guard = guard_band((64.0, 64.0));
        let right = (ndc(1.5, 0.0, 0.5), ndc(2.0, 0.5, 0.5), ndc(1.8, -0.5, 0.5));
        assert!(outside_frustum(right.0, right.1, right.2, guard));
        let straddle = (ndc(0.9, 0.0, 0.5), ndc(2.0, 0.5, 0.5), ndc(1.8, -0.5, 0.5));
        assert!(!outside_frustum(straddle.0, straddle.1, straddle.2, guard));
        let corners = (ndc(1.5, 0.0, 0.5), ndc(0.0, 1.5, 0.5), ndc(-1.5, -1.5, 0.5));
        assert!(!outside_frustum(corners.0, corners.1, corners.2, guard));
        let behind = (
            ndc(0.0, 0.0, -0.5),
            ndc(0.5, 0.0, -0.5),
            ndc(0.0, 0.5, -0.5),
        );
        assert!(outside_frustum(behind.0, behind.1, behind.2, guard));
    }

    /// The guard band keeps a triangle within the slack of the edge.
    #[test]
    fn guard_band_keeps_triangles_within_the_slack() {
        let size = 64.0;
        let guard = guard_band((size, size));
        let inside_slack = 1.0 + SNAP_SLACK / size;
        let edge = (
            ndc(inside_slack, 0.0, 0.5),
            ndc(inside_slack + 0.5, 0.5, 0.5),
            ndc(inside_slack + 0.5, -0.5, 0.5),
        );
        assert!(!outside_frustum(edge.0, edge.1, edge.2, guard));
    }

    /// Counter-clockwise (y up) is front-facing, clockwise back-facing; a
    /// clockwise sliver thinner than the slack is kept.
    #[test]
    fn back_facing_follows_the_winding_with_slack() {
        let (a, b, c) = (px(0.0, 0.0), px(8.0, 0.0), px(0.0, 8.0));
        assert!(!back_facing(a, b, c));
        assert!(back_facing(a, c, b));
        let sliver = (px(0.0, 0.0), px(0.0, 8.0), px(8.0, 8.0 + SNAP_SLACK / 4.0));
        assert!(!back_facing(sliver.0, sliver.1, sliver.2));
    }

    /// A span between two pixel centres misses; one reaching a centre, or
    /// coming within the slack of one, does not.
    #[test]
    fn pixel_centres_are_found_with_slack() {
        assert!(misses_centres(0.6, 1.4));
        assert!(!misses_centres(0.6, 1.6));
        assert!(!misses_centres(1.5 + SNAP_SLACK / 2.0, 2.3));
        assert!(!misses_centres(0.6, 1.5 - SNAP_SLACK / 2.0));
        let thin = (px(0.6, 0.0), px(1.4, 4.0), px(1.0, 8.0));
        assert!(misses_columns(thin.0, thin.1, thin.2));
        assert!(!misses_rows(thin.0, thin.1, thin.2));
    }

    /// NDC maps onto pixels with the origin at the bottom-left corner, and
    /// the smallest `w` is the nearest vertex's.
    #[test]
    fn projection_helpers_map_ndc_and_pick_the_nearest_w() {
        let corner = to_pixel(ndc(-1.0, -1.0, 0.0), (32.0, 16.0));
        assert_eq!((corner.x, corner.y), (0.0, 0.0));
        let far = to_pixel(
            Clip {
                x: 2.0,
                y: 2.0,
                z: 0.0,
                w: 2.0,
            },
            (32.0, 16.0),
        );
        assert_eq!((far.x, far.y), (64.0, 32.0));
        let near = Clip {
            w: 0.25,
            ..ndc(0.0, 0.0, 0.0)
        };
        assert_eq!(
            nearest_w(ndc(0.0, 0.0, 0.0), near, ndc(0.0, 0.0, 0.0)),
            0.25
        );
    }
}
