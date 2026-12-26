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
//!   slack (`cull_mode: Back`, `front_face: Ccw`). Only when the draw's
//!   colour pipelines cull back faces ([`BACKFACE_FIELD`]);
//! * **sub-pixel** — its screen bounding box, grown by the slack, holds no
//!   pixel centre on one axis. Only with single-sample targets: with MSAA a
//!   sample off the pixel centre can still be covered.
//!
//! Every test errs toward keeping. The screen tests run only when all three
//! vertices lie in front of the eye, and every test is widened by a slack
//! with two parts: [`SNAP_SLACK`] pixels for the rasterizer's sub-pixel
//! snapping, plus a per-vertex bound on the rounding gap between this
//! kernel's projection and the vertex stage's. That gap is a few ulps of
//! the largest *terms* of the sums, not of their result, so it grows with
//! the distance from the world origin: the bound is [`ROUNDING`] times the
//! sums of the terms' magnitudes (`|view_proj| · (|model| · |position|)`),
//! carried into pixels through the perspective divide. Near the origin it
//! is far below a pixel and changes nothing; far from it (10⁴–10⁵ m) the
//! screen tests keep more and more triangles instead of guessing. A
//! dropped triangle is thus one the hardware would not have rasterized
//! either, and the frame stays the frame of the unculled draw.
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

use ornis_gpu_shader::{
    GpuStruct, ReadOnly, ReadWrite, Storage, TYPE_TAG_U32, TYPE_TAG_VEC4, Uniform, abs, ceil,
    floor, gpu_entry,
};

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
/// the last two words pad it to a 16-byte multiple).
pub struct CullParams;

impl GpuStruct for CullParams {
    /// The per-draw uniform is struct 1.
    const ID: u32 = 1;
    /// [`PARAMS_WORDS`] `u32`s.
    const FIELD_TAGS: &'static [u8] = &[TYPE_TAG_U32; PARAMS_WORDS];
}

/// Words of one dispatch record: ten fields and two of padding.
pub const PARAMS_WORDS: usize = 12;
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
/// Field of the back-face switch: `1` when every colour pipeline drawing
/// the copy culls back faces (`cull_mode: Back`, `front_face: Ccw`), `0`
/// skips the test (a pipeline drawing both faces would lose them).
pub const BACKFACE_FIELD: usize = 9;
/// Reverse-Z switch: `1` when near is `w − z`, `0` when near is `z`.
pub const REVERSE_Z_FIELD: usize = 10;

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
/// Lower bound `w − error` of a clip `w` at or below which a vertex may
/// lie at or behind the eye: the screen tests keep such a triangle.
pub const MIN_W: f32 = 1.0e-6;
/// Slack in pixels by which every screen test is widened for the
/// rasterizer's sub-pixel snapping (1/256 pixel); the rounding bound of
/// the vertices comes on top.
pub const SNAP_SLACK: f32 = 0.0625;
/// Bound on the rounding gap between this kernel's projection and the
/// vertex stage's, per unit of the sums of the terms' magnitudes:
/// `16 · 2⁻²⁴`. Each side computes `view_proj · (model · position)`, two
/// chained 4-term dot products, which round within `2·γ₄ ≈ 8·2⁻²⁴` of
/// the magnitude sum of their terms per lane (correctly rounded `+` and
/// `·`, as WGSL requires; a fused multiply-add only rounds less).
pub const ROUNDING: f32 = 1.0 / 1_048_576.0;
/// The second-order term of a doubled area when each of the two edges'
/// coordinates moves by twice the slack: two products of `2·s_x · 2·s_y`.
const CROSS_SLACK: f32 = 8.0;
/// Slack of the near-plane test, relative to `|w|`.
const DEPTH_SLACK: f32 = 1.0 / 1024.0;

/// A clip-space position and the bound on its rounding gap.
#[derive(Clone, Copy)]
pub struct Clip {
    /// Clip `x`.
    pub x: f32,
    /// Clip `y`.
    pub y: f32,
    /// Clip `z`.
    pub z: f32,
    /// Homogeneous `w`.
    pub w: f32,
    /// Bound on the gap of `x`, `y`, `z` and `w` to the vertex stage's,
    /// and on that of a plane value `x + g·w` (see `project`).
    pub error: f32,
}

/// A screen position in pixels, `y` up, and the bound on its rounding gap.
#[derive(Clone, Copy)]
pub struct Pixel {
    /// Pixel `x`.
    x: f32,
    /// Pixel `y`.
    y: f32,
    /// Bound on the gap of `x` in pixels.
    error_x: f32,
    /// Bound on the gap of `y` in pixels.
    error_y: f32,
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

/// `m · (x, y, z, 1)` summed left to right — the vertex stage's order —
/// and the sum of its terms' magnitudes over `(|x|, |y|, |z|)` = `size`.
#[inline(always)]
pub fn dot_with_bound(
    (m0, m1, m2, m3): (f32, f32, f32, f32),
    ((x, y, z), (sx, sy, sz)): ((f32, f32, f32), (f32, f32, f32)),
) -> (f32, f32) {
    let size = abs(m0) * sx + abs(m1) * sy + abs(m2) * sz + abs(m3);
    (m0 * x + m1 * y + m2 * z + m3, size)
}

/// Row `LANE` of the model matrix of the record at `record` applied to
/// `point` (see [`dot_with_bound`]).
#[inline(always)]
pub fn world_lane<const LANE: u32>(
    objects: &Storage<f32, 0, 1, ReadOnly>,
    record: u32,
    point: ((f32, f32, f32), (f32, f32, f32)),
) -> (f32, f32) {
    let row = (
        objects.load(record + LANE),
        objects.load(record + COLUMN_WORDS + LANE),
        objects.load(record + THIRD_COLUMN_WORD + LANE),
        objects.load(record + TRANSLATION_WORD + LANE),
    );
    dot_with_bound(row, point)
}

/// Lane `LANE` of `view_proj` applied to the world `point` (see
/// [`dot_with_bound`]; the size there is the world lanes' magnitude sums,
/// so the bound covers every term behind the lane, both stages).
#[inline(always)]
fn clip_lane<const LANE: usize>(
    camera: &Uniform<Camera, 0, 0>,
    point: ((f32, f32, f32), (f32, f32, f32)),
) -> (f32, f32) {
    let row = (
        camera.vec4_lane::<COLUMN_X, LANE>(),
        camera.vec4_lane::<COLUMN_Y, LANE>(),
        camera.vec4_lane::<COLUMN_Z, LANE>(),
        camera.vec4_lane::<COLUMN_W, LANE>(),
    );
    dot_with_bound(row, point)
}

/// World position of the local point `(x, y, z)` under the record at
/// `record`, with the magnitude sums of each lane's terms (see
/// [`world_lane`]).
#[inline(always)]
pub fn world_point(
    objects: &Storage<f32, 0, 1, ReadOnly>,
    record: u32,
    (x, y, z): (f32, f32, f32),
) -> ((f32, f32, f32), (f32, f32, f32)) {
    let local = ((x, y, z), (abs(x), abs(y), abs(z)));
    let (wx, sx) = world_lane::<X_LANE>(objects, record, local);
    let (wy, sy) = world_lane::<Y_LANE>(objects, record, local);
    let (wz, sz) = world_lane::<Z_LANE>(objects, record, local);
    ((wx, wy, wz), (sx, sy, sz))
}

/// Clip position of vertex `index + base_vertex` of the draw (rows of
/// `stride` words, position first) under the record at `record`, with its
/// rounding bound: [`ROUNDING`] times the magnitude sums of the `x`, `y`
/// and `z` lanes plus twice the `w` lane's, which covers each lane and
/// every plane value `x + g·w` with `g ≤ 2` (the guard band, the near
/// plane's `|w|` term).
#[inline(always)]
fn project(
    (camera, objects): (&Uniform<Camera, 0, 0>, &Storage<f32, 0, 1, ReadOnly>),
    vertices: &Storage<f32, 1, 0, ReadOnly>,
    (record, stride, base_vertex): (u32, u32, u32),
    index: u32,
) -> Clip {
    let row = index.wrapping_add(base_vertex) * stride;
    let (x, y, z) = (
        vertices.load(row + X_LANE),
        vertices.load(row + Y_LANE),
        vertices.load(row + Z_LANE),
    );
    let world = world_point(objects, record, (x, y, z));
    let (x, ex) = clip_lane::<{ X_LANE as usize }>(camera, world);
    let (y, ey) = clip_lane::<{ Y_LANE as usize }>(camera, world);
    let (z, ez) = clip_lane::<{ Z_LANE as usize }>(camera, world);
    let (w, ew) = clip_lane::<{ COLUMN_W }>(camera, world);
    let error = ROUNDING * (ex + ey + ez + 2.0 * ew);
    Clip { x, y, z, w, error }
}

/// Whether all three vertices lie beyond one clip plane, each plane moved
/// outward by `guard_x`/`guard_y` (NDC units) and the near plane by
/// `DEPTH_SLACK`, every vertex's distances by its rounding bound. Linear
/// in clip space, so it holds for any `w`.
#[inline(always)]
pub fn outside_frustum(a: Clip, b: Clip, c: Clip, guard: (f32, f32), reverse_z: bool) -> bool {
    let (guard_x, guard_y) = guard;
    let left = greater(
        greater(a.x + a.w * guard_x + a.error, b.x + b.w * guard_x + b.error),
        c.x + c.w * guard_x + c.error,
    );
    let right = greater(
        greater(a.w * guard_x - a.x + a.error, b.w * guard_x - b.x + b.error),
        c.w * guard_x - c.x + c.error,
    );
    let bottom = greater(
        greater(a.y + a.w * guard_y + a.error, b.y + b.w * guard_y + b.error),
        c.y + c.w * guard_y + c.error,
    );
    let top = greater(
        greater(a.w * guard_y - a.y + a.error, b.w * guard_y - b.y + b.error),
        c.w * guard_y - c.y + c.error,
    );
    let (za, zb, zc) = if reverse_z {
        (a.w - a.z, b.w - b.z, c.w - c.z)
    } else {
        (a.z, b.z, c.z)
    };
    let near = greater(
        greater(
            za + abs(a.w) * DEPTH_SLACK + a.error,
            zb + abs(b.w) * DEPTH_SLACK + b.error,
        ),
        zc + abs(c.w) * DEPTH_SLACK + c.error,
    );
    // Each plane's value is the largest signed distance of the three
    // vertices: negative when all three lie beyond it. One such plane
    // suffices, so the triangle is outside when the smallest is negative.
    let closest = lesser(lesser(left, right), lesser(lesser(bottom, top), near));
    closest < 0.0
}

/// Screen position of a vertex with `w > error`, `y` up, with its rounding
/// bound in pixels: a gap of at most `error` in `x` and `w` moves `x / w`
/// by at most `error · (1 + |x / w|) / (w − error)` (the computed values
/// on the right).
#[inline(always)]
pub fn to_pixel(clip: Clip, (half_width, half_height): (f32, f32)) -> Pixel {
    let (ndc_x, ndc_y) = (clip.x / clip.w, clip.y / clip.w);
    let spread = clip.error / (clip.w - clip.error);
    Pixel {
        x: ndc_x * half_width + half_width,
        y: ndc_y * half_height + half_height,
        error_x: spread * (1.0 + abs(ndc_x)) * half_width,
        error_y: spread * (1.0 + abs(ndc_y)) * half_height,
    }
}

/// The triangle's slack on the `x` axis: [`SNAP_SLACK`] plus the largest
/// rounding bound of its vertices.
#[inline(always)]
fn slack_x(a: Pixel, b: Pixel, c: Pixel) -> f32 {
    SNAP_SLACK + greater(greater(a.error_x, b.error_x), c.error_x)
}

/// The triangle's slack on the `y` axis (see [`slack_x`]).
#[inline(always)]
fn slack_y(a: Pixel, b: Pixel, c: Pixel) -> f32 {
    SNAP_SLACK + greater(greater(a.error_y, b.error_y), c.error_y)
}

/// The triangle's facing margin: its doubled signed area (`y` up,
/// counter-clockwise front) plus the most that moving every vertex by its
/// axis's slack can add, negative only when it faces away by more than
/// the slack. Moving the vertices moves each edge coordinate by at most
/// twice the slack, so the area by at most
/// `2·s_y·(|ab_x| + |ac_x|) + 2·s_x·(|ab_y| + |ac_y|) + 8·s_x·s_y`.
#[inline(always)]
pub fn facing_margin(a: Pixel, b: Pixel, c: Pixel) -> f32 {
    let (sx, sy) = (slack_x(a, b, c), slack_y(a, b, c));
    let (ab_x, ab_y, ac_x, ac_y) = (b.x - a.x, b.y - a.y, c.x - a.x, c.y - a.y);
    let first = 2.0 * sy * (abs(ab_x) + abs(ac_x)) + 2.0 * sx * (abs(ab_y) + abs(ac_y));
    ab_x * ac_y - ab_y * ac_x + first + CROSS_SLACK * sx * sy
}

/// Whether the span `low..=high`, grown by `slack`, holds no pixel centre
/// `k + 1/2`.
#[inline(always)]
fn misses_centres(low: f32, high: f32, slack: f32) -> bool {
    ceil(low - slack - HALF) > floor(high + slack - HALF)
}

/// Whether the triangle's screen bounding box holds no pixel centre on
/// the `x` axis.
#[inline(always)]
pub fn misses_columns(a: Pixel, b: Pixel, c: Pixel) -> bool {
    misses_centres(
        lesser(lesser(a.x, b.x), c.x),
        greater(greater(a.x, b.x), c.x),
        slack_x(a, b, c),
    )
}

/// Whether the triangle's screen bounding box holds no pixel centre on
/// the `y` axis.
#[inline(always)]
pub fn misses_rows(a: Pixel, b: Pixel, c: Pixel) -> bool {
    misses_centres(
        lesser(lesser(a.y, b.y), c.y),
        greater(greater(a.y, b.y), c.y),
        slack_y(a, b, c),
    )
}

/// The frustum guard band in NDC units: [`SNAP_SLACK`] pixels of a
/// `width`×`height` target beyond each edge.
#[inline(always)]
pub fn guard_band((width, height): (f32, f32)) -> (f32, f32) {
    (
        1.0 + 2.0 * SNAP_SLACK / width,
        1.0 + 2.0 * SNAP_SLACK / height,
    )
}

/// The smallest lower bound `w − error` of the triangle's clip `w`s: the
/// screen tests need every vertex surely in front of the eye.
#[inline(always)]
pub fn nearest_w(a: Clip, b: Clip, c: Clip) -> f32 {
    lesser(lesser(a.w - a.error, b.w - b.error), c.w - c.error)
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
    let backface = params.field_u32::<BACKFACE_FIELD>() as f32;
    let reverse_z = params.field_u32::<REVERSE_Z_FIELD>() > 0;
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
    if i0 == i1 || i1 == i2 || i0 == i2 {
        return;
    }
    let bindings = (&camera, &objects);
    let a = project(bindings, &vertices, rows, i0);
    let b = project(bindings, &vertices, rows, i1);
    let c = project(bindings, &vertices, rows, i2);
    if outside_frustum(a, b, c, guard_band(size), reverse_z) {
        return;
    }
    if nearest_w(a, b, c) > MIN_W {
        let half = (size.0 * HALF, size.1 * HALF);
        let (a, b, c) = (to_pixel(a, half), to_pixel(b, half), to_pixel(c, half));
        // The switch scales the margin: `0` (both faces drawn) never drops.
        if facing_margin(a, b, c) * backface < 0.0 {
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
        Clip, Pixel, SNAP_SLACK, facing_margin, guard_band, misses_centres, misses_columns,
        misses_rows, nearest_w, outside_frustum, to_pixel,
    };

    /// Whether the triangle faces away by more than the slack.
    fn back_facing(a: Pixel, b: Pixel, c: Pixel) -> bool {
        facing_margin(a, b, c) < 0.0
    }

    /// A clip position with `w` = 1 (NDC = clip) and no rounding gap.
    fn ndc(x: f32, y: f32, z: f32) -> Clip {
        Clip {
            x,
            y,
            z,
            w: 1.0,
            error: 0.0,
        }
    }

    /// A screen position with no rounding gap.
    fn px(x: f32, y: f32) -> Pixel {
        Pixel {
            x,
            y,
            error_x: 0.0,
            error_y: 0.0,
        }
    }

    /// `pixel` with a rounding gap of `error` pixels on both axes.
    fn blurred(pixel: Pixel, error: f32) -> Pixel {
        Pixel {
            error_x: error,
            error_y: error,
            ..pixel
        }
    }

    /// A triangle wholly past one side plane is outside; one straddling the
    /// edge, or past different planes with each vertex, is not.
    #[test]
    fn frustum_drops_only_triangles_past_one_plane() {
        let guard = guard_band((64.0, 64.0));
        let right = (ndc(1.5, 0.0, 0.5), ndc(2.0, 0.5, 0.5), ndc(1.8, -0.5, 0.5));
        assert!(outside_frustum(right.0, right.1, right.2, guard, false));
        let straddle = (ndc(0.9, 0.0, 0.5), ndc(2.0, 0.5, 0.5), ndc(1.8, -0.5, 0.5));
        assert!(!outside_frustum(
            straddle.0, straddle.1, straddle.2, guard, false
        ));
        let corners = (ndc(1.5, 0.0, 0.5), ndc(0.0, 1.5, 0.5), ndc(-1.5, -1.5, 0.5));
        assert!(!outside_frustum(
            corners.0, corners.1, corners.2, guard, false
        ));
        let behind = (
            ndc(0.0, 0.0, -0.5),
            ndc(0.5, 0.0, -0.5),
            ndc(0.0, 0.5, -0.5),
        );
        assert!(outside_frustum(behind.0, behind.1, behind.2, guard, false));
        // Reverse-Z near is `w − z`: NDC 1.5 is closer than the near plane.
        let reverse_near = (ndc(0.0, 0.0, 1.5), ndc(0.5, 0.0, 1.5), ndc(0.0, 0.5, 1.5));
        assert!(outside_frustum(
            reverse_near.0,
            reverse_near.1,
            reverse_near.2,
            guard,
            true
        ));
        assert!(!outside_frustum(
            reverse_near.0,
            reverse_near.1,
            reverse_near.2,
            guard,
            false
        ));
    }

    /// A vertex's rounding bound widens every plane: a triangle just past
    /// the right edge stays when the bound reaches back across it.
    #[test]
    fn frustum_keeps_triangles_within_the_rounding_bound() {
        let guard = guard_band((64.0, 64.0));
        let past = (ndc(1.2, 0.0, 0.5), ndc(1.4, 0.5, 0.5), ndc(1.3, -0.5, 0.5));
        assert!(outside_frustum(past.0, past.1, past.2, guard, false));
        let unsure = Clip {
            error: 0.25,
            ..past.0
        };
        assert!(!outside_frustum(unsure, past.1, past.2, guard, false));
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
        assert!(!outside_frustum(edge.0, edge.1, edge.2, guard, false));
    }

    /// Counter-clockwise (y up) is front-facing, clockwise back-facing; a
    /// clockwise sliver thinner than the slack is kept.
    #[test]
    fn back_facing_follows_the_winding_with_slack() {
        let (a, b, c) = (px(0.0, 0.0), px(8.0, 0.0), px(0.0, 8.0));
        assert!(!back_facing(a, b, c));
        assert!(back_facing(a, c, b));
        let sliver = (px(0.0, 0.0), px(0.0, 8.0), px(SNAP_SLACK / 4.0, 4.0));
        assert!(!back_facing(sliver.0, sliver.1, sliver.2));
        let flat = (px(0.0, 0.0), px(0.0, 8.0), px(1.0, 4.0));
        assert!(back_facing(flat.0, flat.1, flat.2));
        assert!(!back_facing(blurred(flat.0, 0.5), flat.1, flat.2));
    }

    /// A span between two pixel centres misses; one reaching a centre, or
    /// coming within the slack of one, does not.
    #[test]
    fn pixel_centres_are_found_with_slack() {
        assert!(misses_centres(0.6, 1.4, SNAP_SLACK));
        assert!(!misses_centres(0.6, 1.6, SNAP_SLACK));
        assert!(!misses_centres(1.5 + SNAP_SLACK / 2.0, 2.3, SNAP_SLACK));
        assert!(!misses_centres(0.6, 1.5 - SNAP_SLACK / 2.0, SNAP_SLACK));
        let thin = (px(0.6, 0.0), px(1.4, 4.0), px(1.0, 8.0));
        assert!(misses_columns(thin.0, thin.1, thin.2));
        assert!(!misses_rows(thin.0, thin.1, thin.2));
        assert!(!misses_columns(blurred(thin.0, 0.25), thin.1, thin.2));
    }

    /// NDC maps onto pixels with the origin at the bottom-left corner, and
    /// the smallest `w` is the nearest vertex's.
    #[test]
    fn projection_helpers_map_ndc_and_pick_the_nearest_w() {
        let corner = to_pixel(ndc(-1.0, -1.0, 0.0), (32.0, 16.0));
        assert_eq!((corner.x, corner.y), (0.0, 0.0));
        let far = to_pixel(
            Clip {
                x: 2.5,
                y: 2.5,
                z: 0.0,
                w: 2.5,
                error: 0.5,
            },
            (32.0, 16.0),
        );
        assert_eq!((far.x, far.y), (64.0, 32.0));
        // 0.5 / (2.5 − 0.5) = 0.25 of NDC per unit of 1 + |ndc| = 2, in
        // half sizes.
        assert_eq!((far.error_x, far.error_y), (16.0, 8.0));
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
