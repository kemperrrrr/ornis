//! Hi-Z occlusion kernels (#233) for the stable Rust → LLVM IR path.
//!
//! Two entries, translated into two WGSL modules (`xtask build-shaders
//! --entry`):
//!
//! * [`cs_main_pyramid`] reduces one level of the depth pyramid: level 0
//!   from the g-buffer depth texture, every later level from the level
//!   before it. A texel holds the farthest (largest) depth of the 2×2
//!   texels below it, clamped at an odd edge, so level `m` texel `(x, y)`
//!   bounds every pixel of the block `2^(m+1)` wide at
//!   `(x · 2^(m+1), y · 2^(m+1))`. Every level lives in one `f32` storage
//!   buffer, level after level, rows tightly packed.
//! * [`cs_main`] tests one candidate — a dense source index the frustum
//!   compaction wrote — against the pyramid. The instance's bounding cube
//!   is projected through the uniform's view-projection; the screen
//!   rectangle of its corners, grown by a guard pixel, picks the level at
//!   which it spans at most four texels per axis, and the instance is
//!   occluded when the nearest corner depth lies behind the farthest depth
//!   of those texels. Kept indices and occluded indices go to two dense
//!   lists, counted by two indirect-args records of one atomic buffer.
//!
//! The test errs toward keeping: a corner at or behind the eye, a corner
//! nearer than the near plane, a negative or NaN radius, a pyramid read outside
//! the buffer and a uniform announcing no levels all keep the instance.
//! The host runs the test twice per frame (two-phase occlusion): once
//! against the previous frame's pyramid, whose verdict is only a guess, and
//! once against the pyramid of the instances the first phase kept, whose
//! verdict is exact; see the renderer's `occlusion` module.
//!
//! Depth follows the renderer's convention: `0` at the near plane, `1` at
//! the far plane, the g-buffer cleared to `1` and tested with `Less`.

#![no_std]
#![warn(missing_docs)]

use ornis_gpu_shader::AtomicU32;
use ornis_gpu_shader::DepthTexture2d;
use ornis_gpu_shader::GpuStruct;
use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::ReadWrite;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::TYPE_TAG_U32;
use ornis_gpu_shader::TYPE_TAG_VEC4;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::clamp;
use ornis_gpu_shader::floor;
use ornis_gpu_shader::global_invocation_lane;
use ornis_gpu_shader::gpu_entry;

/// `f32` words in one source record (the 52-word `PerObject` layout).
pub const RECORD_WORDS: u32 = 52;
/// Word offset of the model matrix's second column.
const ROW_Y: u32 = 4;
/// Word offset of the model matrix's third column.
const ROW_Z: u32 = 8;
/// Word offset of the record's translation column.
const TRANSLATION: u32 = 12;

/// Words of one `draw_indexed_indirect` args record.
pub const ARGS_WORDS: u32 = 5;
/// Word of the instance count inside an args record.
pub const ARGS_COUNT: u32 = 1;

/// Field index of the view-projection's first column (`x` axis) in
/// [`OcclusionParams`].
pub const COLUMN_X: usize = 0;
/// Field index of the view-projection's second column (`y` axis).
pub const COLUMN_Y: usize = 1;
/// Field index of the view-projection's third column (`z` axis).
pub const COLUMN_Z: usize = 2;
/// Field index of the view-projection's translation column.
pub const COLUMN_W: usize = 3;
/// Field index of the pyramid's base width in pixels (the depth texture's
/// width; level 0 is half of it, rounded up).
pub const WIDTH_FIELD: usize = 4;
/// Field index of the pyramid's base height in pixels.
pub const HEIGHT_FIELD: usize = 5;
/// Field index of the pyramid's level count; `0` keeps every candidate.
pub const LEVELS_FIELD: usize = 6;
/// Field index of the word of the candidate args buffer holding the
/// candidate count.
pub const COUNT_WORD_FIELD: usize = 7;

/// The occlusion test's uniform: the view-projection's four columns, then
/// the pyramid's base width, base height and level count, and the
/// candidate-count word (`80` bytes, laid out like the host struct).
pub struct OcclusionParams;

impl GpuStruct for OcclusionParams {
    /// The occlusion uniform is struct 0.
    const ID: u32 = 0;
    /// Four `vec4` columns and four `u32`s.
    const FIELD_TAGS: &'static [u8] = &[
        TYPE_TAG_VEC4,
        TYPE_TAG_VEC4,
        TYPE_TAG_VEC4,
        TYPE_TAG_VEC4,
        TYPE_TAG_U32,
        TYPE_TAG_U32,
        TYPE_TAG_U32,
        TYPE_TAG_U32,
    ];
}

/// Field index of the source level's first word in [`PyramidParams`].
pub const SRC_OFFSET_FIELD: usize = 0;
/// Field index of the source level's width in texels.
pub const SRC_WIDTH_FIELD: usize = 1;
/// Field index of the source level's height in texels.
pub const SRC_HEIGHT_FIELD: usize = 2;
/// Field index of the written level's first word.
pub const DST_OFFSET_FIELD: usize = 3;
/// Field index of the written level's width in texels.
pub const DST_WIDTH_FIELD: usize = 4;
/// Field index of the written level's height in texels.
pub const DST_HEIGHT_FIELD: usize = 5;
/// Field index of the source switch: non-zero reads the depth texture
/// (level 0), zero reads the source level of the pyramid buffer.
pub const FROM_DEPTH_FIELD: usize = 6;

/// `u32` fields of [`PyramidParams`]: seven values and a pad word.
pub const PYRAMID_FIELDS: usize = 8;

/// One reduction step's uniform: source and written level (offset, width,
/// height), the depth-texture switch, and a pad word (`32` bytes).
pub struct PyramidParams;

impl GpuStruct for PyramidParams {
    /// The reduction uniform is struct 1.
    const ID: u32 = 1;
    /// Eight `u32`s, the last one padding.
    const FIELD_TAGS: &'static [u8] = &[TYPE_TAG_U32; PYRAMID_FIELDS];
}

/// One half: maps NDC `[-1, 1]` onto `[0, 1]`.
const HALF: f32 = 0.5;
/// Clip-space `w` at or below which a corner counts as at or behind the eye.
const MIN_W: f32 = 1.0e-6;
/// Starting value of the projected bounds: beyond any NDC coordinate.
const UNBOUNDED: f32 = 3.0e38;
/// Pixels added on each side of the projected rectangle, so a camera
/// jittered by up to a pixel (TAA) cannot reach outside the tested texels.
const GUARD_PIXELS: f32 = 1.0;
/// Largest texel span (`last - first`) the chosen level may leave per axis.
const MAX_SPAN: u32 = 3;
/// Bound on the level walk: 16 levels cover a 131072-pixel axis.
const MAX_LEVELS: u32 = 16;

/// Lane `LANE` of the clip position of world point `(x, y, z)`.
#[inline(always)]
fn clip_lane<const LANE: usize>(
    params: Uniform<OcclusionParams, 0, 0>,
    x: f32,
    y: f32,
    z: f32,
) -> f32 {
    params.vec4_lane::<COLUMN_X, LANE>() * x
        + params.vec4_lane::<COLUMN_Y, LANE>() * y
        + params.vec4_lane::<COLUMN_Z, LANE>() * z
        + params.vec4_lane::<COLUMN_W, LANE>()
}

/// Projects one corner of the bounding cube and grows the NDC bounds and
/// the nearest depth; a corner at or behind the eye returns `false`
/// (keeps the candidate) from the enclosing function. Early returns and
/// nested `if`s only: a negated or combined `bool` lowers to an `i1` `xor`
/// WGSL cannot express.
macro_rules! project_corner {
    ($params:expr, ($x:expr, $y:expr, $z:expr), $min_x:ident, $max_x:ident, $min_y:ident, $max_y:ident, $near:ident) => {{
        let w = clip_lane::<COLUMN_W>($params, $x, $y, $z);
        if w > MIN_W {
            let ndc_x = clip_lane::<COLUMN_X>($params, $x, $y, $z) / w;
            let ndc_y = clip_lane::<COLUMN_Y>($params, $x, $y, $z) / w;
            let ndc_z = clip_lane::<COLUMN_Z>($params, $x, $y, $z) / w;
            if ndc_x < $min_x {
                $min_x = ndc_x;
            }
            if ndc_x > $max_x {
                $max_x = ndc_x;
            }
            if ndc_y < $min_y {
                $min_y = ndc_y;
            }
            if ndc_y > $max_y {
                $max_y = ndc_y;
            }
            if ndc_z < $near {
                $near = ndc_z;
            }
        } else {
            return false;
        }
    }};
}

/// The pixel at `position` (`0..1` across the axis) of a `size`-pixel axis,
/// moved by `offset` pixels and clamped onto the axis.
#[inline(always)]
fn pixel(position: f32, offset: f32, size: f32) -> u32 {
    clamp(floor(position * size) + offset, 0.0, size - 1.0) as u32
}

/// The farther of two depths.
#[inline(always)]
fn farther(a: f32, b: f32) -> f32 {
    if b > a { b } else { a }
}

/// The larger of two texel spans.
#[inline(always)]
fn wider(a: u32, b: u32) -> u32 {
    if b > a { b } else { a }
}

/// `next` when it is still inside a `size`-texel axis, else `last`.
#[inline(always)]
fn clamped_next(last: u32, size: u32) -> u32 {
    if last + 1 < size { last + 1 } else { last }
}

/// The farthest pyramid depth over the pixel rectangle `x0..=x1` ×
/// `y0..=y1`, read at the first level where it spans at most
/// `MAX_SPAN + 1` texels per axis; a read past the buffer returns
/// [`UNBOUNDED`] (keeps the candidate).
#[inline(always)]
fn farthest(
    params: Uniform<OcclusionParams, 0, 0>,
    pyramid: Storage<f32, 0, 4, ReadOnly>,
    (x0, x1): (u32, u32),
    (y0, y1): (u32, u32),
) -> f32 {
    let levels = params.field_u32::<LEVELS_FIELD>();
    let mut width = params.field_u32::<WIDTH_FIELD>().div_ceil(2);
    let mut height = params.field_u32::<HEIGHT_FIELD>().div_ceil(2);
    let mut offset = 0;
    let mut level = 1;
    let mut first_x = x0 / 2;
    let mut last_x = x1 / 2;
    let mut first_y = y0 / 2;
    let mut last_y = y1 / 2;
    let mut step = 0;
    while step < MAX_LEVELS {
        let span = wider(last_x - first_x, last_y - first_y);
        if span > MAX_SPAN && level < levels {
            offset += width * height;
            width = width.div_ceil(2);
            height = height.div_ceil(2);
            first_x /= 2;
            last_x /= 2;
            first_y /= 2;
            last_y /= 2;
            level += 1;
        }
        step += 1;
    }
    let texels = pyramid.len();
    let mut far = 0.0;
    let mut ty = first_y;
    while ty <= last_y {
        let row = offset + ty * width;
        let mut tx = first_x;
        while tx <= last_x {
            let depth = if row + tx < texels {
                pyramid.load(row + tx)
            } else {
                UNBOUNDED
            };
            far = farther(far, depth);
            tx += 1;
        }
        ty += 1;
    }
    far
}

/// Whether the sphere at `(cx, cy, cz)` of `radius` lies wholly behind the
/// pyramid's depths. A negative (or NaN) radius and a uniform announcing
/// no levels keep it.
#[inline(always)]
fn occluded(
    params: Uniform<OcclusionParams, 0, 0>,
    pyramid: Storage<f32, 0, 4, ReadOnly>,
    center: (f32, f32, f32),
    radius: f32,
) -> bool {
    if radius >= 0.0 && params.field_u32::<LEVELS_FIELD>() > 0 {
        return behind_pyramid(params, pyramid, center, radius);
    }
    false
}

/// Whether the bounding cube of the sphere at `(cx, cy, cz)` of `radius`
/// has its nearest corner depth farther than every pyramid texel under its
/// screen rectangle. Every doubtful case keeps it (see the crate docs).
#[inline(always)]
fn behind_pyramid(
    params: Uniform<OcclusionParams, 0, 0>,
    pyramid: Storage<f32, 0, 4, ReadOnly>,
    (cx, cy, cz): (f32, f32, f32),
    radius: f32,
) -> bool {
    let (lo_x, hi_x) = (cx - radius, cx + radius);
    let (lo_y, hi_y) = (cy - radius, cy + radius);
    let (lo_z, hi_z) = (cz - radius, cz + radius);
    let mut min_x = UNBOUNDED;
    let mut max_x = -UNBOUNDED;
    let mut min_y = UNBOUNDED;
    let mut max_y = -UNBOUNDED;
    let mut near = UNBOUNDED;
    project_corner!(params, (lo_x, lo_y, lo_z), min_x, max_x, min_y, max_y, near);
    project_corner!(params, (hi_x, lo_y, lo_z), min_x, max_x, min_y, max_y, near);
    project_corner!(params, (lo_x, hi_y, lo_z), min_x, max_x, min_y, max_y, near);
    project_corner!(params, (hi_x, hi_y, lo_z), min_x, max_x, min_y, max_y, near);
    project_corner!(params, (lo_x, lo_y, hi_z), min_x, max_x, min_y, max_y, near);
    project_corner!(params, (hi_x, lo_y, hi_z), min_x, max_x, min_y, max_y, near);
    project_corner!(params, (lo_x, hi_y, hi_z), min_x, max_x, min_y, max_y, near);
    project_corner!(params, (hi_x, hi_y, hi_z), min_x, max_x, min_y, max_y, near);
    if near < 0.0 {
        return false;
    }
    if min_x > max_x {
        return false;
    }
    if min_y > max_y {
        return false;
    }
    let width = params.field_u32::<WIDTH_FIELD>() as f32;
    let height = params.field_u32::<HEIGHT_FIELD>() as f32;
    let columns = (
        pixel(min_x * HALF + HALF, -GUARD_PIXELS, width),
        pixel(max_x * HALF + HALF, GUARD_PIXELS, width),
    );
    let rows = (
        pixel(HALF - max_y * HALF, -GUARD_PIXELS, height),
        pixel(HALF - min_y * HALF, GUARD_PIXELS, height),
    );
    near > farthest(params, pyramid, columns, rows)
}

/// Reduce one pyramid texel: the farthest depth of the 2×2 source texels
/// below it (the depth texture for level 0, the previous level otherwise).
///
/// Bindings: `0` [`PyramidParams`] uniform, `1` the g-buffer depth texture,
/// `2` the read-write pyramid buffer. One invocation per written texel.
#[gpu_entry(compute(threads(8, 8)))]
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main_pyramid")]`.
pub fn cs_main_pyramid(
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<PyramidParams>,
    #[gpu(depth_texture_2d, group = 0, binding = 1)] depth: DepthTexture2d,
    #[gpu(storage_buffer, group = 0, binding = 2)] pyramid: Storage<f32, ReadWrite>,
) {
    let x = global_invocation_lane::<0>();
    let y = global_invocation_lane::<1>();
    let dst_width = params.field_u32::<DST_WIDTH_FIELD>();
    if x >= dst_width {
        return;
    }
    if y >= params.field_u32::<DST_HEIGHT_FIELD>() {
        return;
    }
    let src_width = params.field_u32::<SRC_WIDTH_FIELD>();
    let left = x * 2;
    let top = y * 2;
    let right = clamped_next(left, src_width);
    let bottom = clamped_next(top, params.field_u32::<SRC_HEIGHT_FIELD>());
    let far = if params.field_u32::<FROM_DEPTH_FIELD>() == 0 {
        let upper = params.field_u32::<SRC_OFFSET_FIELD>() + top * src_width;
        let lower = params.field_u32::<SRC_OFFSET_FIELD>() + bottom * src_width;
        farther(
            farther(pyramid.load(upper + left), pyramid.load(upper + right)),
            farther(pyramid.load(lower + left), pyramid.load(lower + right)),
        )
    } else {
        farther(
            farther(depth.load(left, top), depth.load(right, top)),
            farther(depth.load(left, bottom), depth.load(right, bottom)),
        )
    };
    pyramid.store(
        params.field_u32::<DST_OFFSET_FIELD>() + y * dst_width + x,
        far,
    );
}

/// Test one candidate against the pyramid and append its source index to
/// the kept or the occluded list.
///
/// Bindings: `0` [`OcclusionParams`] uniform, `1` read-only `f32` view of
/// the `PerObject` records, `2` the candidates (dense source indices), `3`
/// the candidates' args buffer (count at the uniform's word), `4` the
/// pyramid, `5` the kept list, `6` the occluded list, `7` two args records
/// (kept count at word 1, occluded count at word 6).
#[gpu_entry(compute(threads(64)))]
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main")]`.
// qual:allow(srp, max_parameters=9) reason: "one parameter per pass binding; `#[gpu_entry]` strips the zero-sized resources, so the compiled entry is `cs_main(i32)`"
#[allow(clippy::too_many_arguments)]
pub fn cs_main(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<OcclusionParams>,
    #[gpu(storage_buffer, group = 0, binding = 1, read_only)] src: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 2, read_only)] candidates: Storage<u32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 3, read_only)] candidate_args: Storage<
        u32,
        ReadOnly,
    >,
    #[gpu(storage_buffer, group = 0, binding = 4, read_only)] pyramid: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 5)] kept: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 6)] hidden: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 7)] args: Storage<AtomicU32, ReadWrite>,
) {
    let count = candidate_args.load(params.field_u32::<COUNT_WORD_FIELD>());
    if id >= count {
        return;
    }
    if id >= candidates.len() {
        return;
    }
    let index = candidates.load(id);
    let base = index * RECORD_WORDS;
    let rx = length3(src.load(base), src.load(base + 1), src.load(base + 2));
    let ry = length3(
        src.load(base + ROW_Y),
        src.load(base + ROW_Y + 1),
        src.load(base + ROW_Y + 2),
    );
    let rz = length3(
        src.load(base + ROW_Z),
        src.load(base + ROW_Z + 1),
        src.load(base + ROW_Z + 2),
    );
    let radius = farther(farther(rx, ry), rz);
    let center = (
        src.load(base + TRANSLATION),
        src.load(base + TRANSLATION + 1),
        src.load(base + TRANSLATION + 2),
    );
    if occluded(params, pyramid, center, radius) {
        let slot = args.atomic_add(ARGS_WORDS + ARGS_COUNT, 1);
        if slot < hidden.len() {
            hidden.store(slot, index);
        }
    } else {
        let slot = args.atomic_add(ARGS_COUNT, 1);
        if slot < kept.len() {
            kept.store(slot, index);
        }
    }
}

/// Length of `(x, y, z)`: one WGSL `length`, like the cull kernel's radius.
#[inline(always)]
fn length3(x: f32, y: f32, z: f32) -> f32 {
    ornis_gpu_shader::Vec3::new(x, y, z).length()
}
