// qual:allow(srp, file_length=420) reason: "one Hi-Z kernel: the shared ABI, the pyramid reduce, the sphere test and the two-phase entries"
//! Hi-Z occlusion kernels (#233) for the stable Rust → LLVM IR path.
//!
//! Three entries, translated into three WGSL modules (`xtask build-shaders
//! --entry`):
//!
//! * [`pyramid::cs_main_pyramid`] reduces one level of the depth pyramid: level 0
//!   from the g-buffer depth texture, every later level from the level
//!   before it. A texel holds the farthest (largest) depth of the 2×2
//!   texels below it, clamped at an odd edge, so level `m` texel `(x, y)`
//!   bounds every pixel of the block `2^(m+1)` wide at
//!   `(x · 2^(m+1), y · 2^(m+1))`. Every level lives in one `f32` storage
//!   buffer, level after level, rows tightly packed.
//! * [`cs_main_hiz`] tests one candidate — a dense source index the frustum
//!   compaction wrote — against the pyramid. The instance's bounding cube
//!   is projected through the uniform's view-projection; the screen
//!   rectangle of its corners, grown by a guard pixel, picks the level at
//!   which it spans at most four texels per axis, and the instance is
//!   occluded when the nearest corner depth lies behind the farthest depth
//!   of those texels. Kept indices and occluded indices go to two dense
//!   lists, counted by two indirect-args records of one atomic buffer.
//!
//! * [`args::cs_main_hiz_args`] sizes each LOD level's test dispatch from
//!   its candidate count, so a phase covers the listed candidates rather
//!   than every slot of the culler's regions.
//!
//! The test errs toward keeping: a corner at or behind the eye, a corner
//! nearer than the near plane, a negative or NaN radius, a pyramid read outside
//! the buffer and a uniform announcing no levels all keep the instance.
//! The host runs the test twice per frame (two-phase occlusion): once
//! against the previous frame's pyramid, whose verdict is only a guess, and
//! once against the pyramid of the instances the first phase kept, whose
//! verdict is exact; see the renderer's `occlusion` module.
//!
//! Depth follows the renderer's convention. Compatibility is standard-Z:
//! `0` at the near plane, `1` at the far plane, the g-buffer cleared to `1`.
//! Reverse-Z flips that (`1` near, `0` far, clear `0`); the host packs the
//! flag in the high bit of the level count and in `PyramidParams.pad`.
//!
//! The sphere test itself, [`occluded`], is public for other kernels that
//! test against the same pyramid (the meshlet culling's two phases, #235):
//! it reads any uniform whose leading fields are [`OcclusionParams`]'s
//! ([`PyramidUniform`]) and a pyramid at any binding.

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
use ornis_gpu_shader::clamp;
use ornis_gpu_shader::floor;
use ornis_gpu_shader::gpu_entry;

pub mod args;
pub mod pyramid;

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

/// High bit of the packed Hi-Z level count: reverse-Z pyramid.
pub const REVERSE_Z_LEVEL_FLAG: u32 = 1 << 16;
/// Bits of the packed level count that hold the real level total.
pub const LEVEL_COUNT_MASK: u32 = 0xffff;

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

/// A uniform whose leading fields are those [`occluded`] reads, laid out
/// like [`OcclusionParams`]'s: the view-projection's four columns
/// ([`COLUMN_X`] to [`COLUMN_W`], `vec4`s), then the pyramid's base width,
/// base height and level count ([`WIDTH_FIELD`], [`HEIGHT_FIELD`],
/// [`LEVELS_FIELD`], `u32`s). The field reads check the tags at build time.
pub trait PyramidUniform: GpuStruct {}

impl PyramidUniform for OcclusionParams {}

/// What the sphere test reads of its uniform: the clip position of a world
/// point and the pyramid's size.
pub trait PyramidView: Copy {
    /// Lane `LANE` of the clip position of world point `(x, y, z)`.
    fn clip_lane<const LANE: usize>(self, x: f32, y: f32, z: f32) -> f32;
    /// The pyramid's base width in pixels.
    fn pyramid_width(self) -> u32;
    /// The pyramid's base height in pixels.
    fn pyramid_height(self) -> u32;
    /// The pyramid's level count; `0` keeps every sphere.
    fn pyramid_levels(self) -> u32;
    /// `true` when the pyramid stores reverse-Z depths (near `1`, far `0`).
    fn reverse_z(self) -> bool;
}

impl<T: PyramidUniform, const G: u32, const B: u32> PyramidView for Uniform<T, G, B> {
    #[inline(always)]
    fn clip_lane<const LANE: usize>(self, x: f32, y: f32, z: f32) -> f32 {
        self.vec4_lane::<COLUMN_X, LANE>() * x
            + self.vec4_lane::<COLUMN_Y, LANE>() * y
            + self.vec4_lane::<COLUMN_Z, LANE>() * z
            + self.vec4_lane::<COLUMN_W, LANE>()
    }

    #[inline(always)]
    fn pyramid_width(self) -> u32 {
        self.field_u32::<WIDTH_FIELD>()
    }

    #[inline(always)]
    fn pyramid_height(self) -> u32 {
        self.field_u32::<HEIGHT_FIELD>()
    }

    #[inline(always)]
    fn pyramid_levels(self) -> u32 {
        self.field_u32::<LEVELS_FIELD>() & LEVEL_COUNT_MASK
    }

    #[inline(always)]
    fn reverse_z(self) -> bool {
        self.field_u32::<LEVELS_FIELD>() & REVERSE_Z_LEVEL_FLAG != 0
    }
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

/// Projects one corner of the bounding cube and grows the NDC bounds and
/// the nearest depth; a corner at or behind the eye returns `false`
/// (keeps the candidate) from the enclosing function. Early returns and
/// nested `if`s only: a negated or combined `bool` lowers to an `i1` `xor`
/// WGSL cannot express.
macro_rules! project_corner {
    ($params:expr, ($x:expr, $y:expr, $z:expr), $min_x:ident, $max_x:ident, $min_y:ident, $max_y:ident, $near_min:ident, $near_max:ident) => {{
        let w = $params.clip_lane::<COLUMN_W>($x, $y, $z);
        if w > MIN_W {
            let ndc_x = $params.clip_lane::<COLUMN_X>($x, $y, $z) / w;
            let ndc_y = $params.clip_lane::<COLUMN_Y>($x, $y, $z) / w;
            let ndc_z = $params.clip_lane::<COLUMN_Z>($x, $y, $z) / w;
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
            if ndc_z < $near_min {
                $near_min = ndc_z;
            }
            if ndc_z > $near_max {
                $near_max = ndc_z;
            }
        } else {
            return false;
        }
    }};
}

/// Project the eight corners of an axis-aligned cube onto the screen.
macro_rules! project_box {
    ($params:expr, $lo_x:expr, $hi_x:expr, $lo_y:expr, $hi_y:expr, $lo_z:expr, $hi_z:expr, $min_x:ident, $max_x:ident, $min_y:ident, $max_y:ident, $near_min:ident, $near_max:ident) => {{
        project_corner!(
            $params,
            ($lo_x, $lo_y, $lo_z),
            $min_x,
            $max_x,
            $min_y,
            $max_y,
            $near_min,
            $near_max
        );
        project_corner!(
            $params,
            ($hi_x, $lo_y, $lo_z),
            $min_x,
            $max_x,
            $min_y,
            $max_y,
            $near_min,
            $near_max
        );
        project_corner!(
            $params,
            ($lo_x, $hi_y, $lo_z),
            $min_x,
            $max_x,
            $min_y,
            $max_y,
            $near_min,
            $near_max
        );
        project_corner!(
            $params,
            ($hi_x, $hi_y, $lo_z),
            $min_x,
            $max_x,
            $min_y,
            $max_y,
            $near_min,
            $near_max
        );
        project_corner!(
            $params,
            ($lo_x, $lo_y, $hi_z),
            $min_x,
            $max_x,
            $min_y,
            $max_y,
            $near_min,
            $near_max
        );
        project_corner!(
            $params,
            ($hi_x, $lo_y, $hi_z),
            $min_x,
            $max_x,
            $min_y,
            $max_y,
            $near_min,
            $near_max
        );
        project_corner!(
            $params,
            ($lo_x, $hi_y, $hi_z),
            $min_x,
            $max_x,
            $min_y,
            $max_y,
            $near_min,
            $near_max
        );
        project_corner!(
            $params,
            ($hi_x, $hi_y, $hi_z),
            $min_x,
            $max_x,
            $min_y,
            $max_y,
            $near_min,
            $near_max
        );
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
pub(crate) fn farther(a: f32, b: f32) -> f32 {
    if b > a { b } else { a }
}

/// The nearer of two depths.
#[inline(always)]
pub(crate) fn nearer(a: f32, b: f32) -> f32 {
    if b < a { b } else { a }
}

/// Pyramid reduction of two depths: farthest on standard-Z, nearest on reverse-Z.
#[inline(always)]
pub(crate) fn occluder(a: f32, b: f32, reverse: bool) -> f32 {
    if reverse { nearer(a, b) } else { farther(a, b) }
}

/// The larger of two texel spans.
#[inline(always)]
fn wider(a: u32, b: u32) -> u32 {
    if b > a { b } else { a }
}

/// The farthest pyramid depth over the pixel rectangle `x0..=x1` ×
/// `y0..=y1`, read at the first level where it spans at most
/// `MAX_SPAN + 1` texels per axis; a read past the buffer returns
/// [`UNBOUNDED`] (keeps the candidate).
#[inline(always)]
fn farthest<V: PyramidView, const G: u32, const B: u32>(
    params: V,
    pyramid: Storage<f32, G, B, ReadOnly>,
    (x0, x1): (u32, u32),
    (y0, y1): (u32, u32),
) -> f32 {
    let levels = params.pyramid_levels();
    let mut width = params.pyramid_width().div_ceil(2);
    let mut height = params.pyramid_height().div_ceil(2);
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
    let reverse = params.reverse_z();
    let mut far = if reverse { UNBOUNDED } else { 0.0 };
    let mut ty = first_y;
    while ty <= last_y {
        let row = offset + ty * width;
        let mut tx = first_x;
        while tx <= last_x {
            let depth = if row + tx < texels {
                pyramid.load(row + tx)
            } else if reverse {
                0.0
            } else {
                UNBOUNDED
            };
            far = occluder(far, depth, reverse);
            tx += 1;
        }
        ty += 1;
    }
    far
}

/// Whether the sphere at `(cx, cy, cz)` of `radius` lies wholly behind the
/// pyramid's depths. A negative (or NaN) radius and a uniform announcing
/// no levels keep it; so does every doubtful case (see the crate docs).
///
/// `params` is any [`PyramidUniform`] binding, `pyramid` the levels at any
/// binding, so another kernel can run the same test.
#[inline(always)]
pub fn occluded<V: PyramidView, const G: u32, const B: u32>(
    params: V,
    pyramid: Storage<f32, G, B, ReadOnly>,
    center: (f32, f32, f32),
    radius: f32,
) -> bool {
    if radius >= 0.0 && params.pyramid_levels() > 0 {
        return behind_pyramid(params, pyramid, center, radius);
    }
    false
}

/// Whether the bounding cube of the sphere at `(cx, cy, cz)` of `radius`
/// has its nearest corner depth farther than every pyramid texel under its
/// screen rectangle. Every doubtful case keeps it (see the crate docs).
#[inline(always)]
fn behind_pyramid<V: PyramidView, const G: u32, const B: u32>(
    params: V,
    pyramid: Storage<f32, G, B, ReadOnly>,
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
    let mut near_min = UNBOUNDED;
    let mut near_max = -UNBOUNDED;
    project_box!(
        params, lo_x, hi_x, lo_y, hi_y, lo_z, hi_z, min_x, max_x, min_y, max_y, near_min, near_max
    );
    let reverse = params.reverse_z();
    let near = if reverse { near_max } else { near_min };
    if reverse {
        if near > 1.0 {
            return false;
        }
    } else if near < 0.0 {
        return false;
    }
    if min_x > max_x {
        return false;
    }
    if min_y > max_y {
        return false;
    }
    let width = params.pyramid_width() as f32;
    let height = params.pyramid_height() as f32;
    let columns = (
        pixel(min_x * HALF + HALF, -GUARD_PIXELS, width),
        pixel(max_x * HALF + HALF, GUARD_PIXELS, width),
    );
    let rows = (
        pixel(HALF - max_y * HALF, -GUARD_PIXELS, height),
        pixel(HALF - min_y * HALF, GUARD_PIXELS, height),
    );
    let occluder_depth = farthest(params, pyramid, columns, rows);
    if reverse {
        near < occluder_depth
    } else {
        near > occluder_depth
    }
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
// attribute, not the macro's `#[unsafe(export_name = "cs_main_hiz")]`.
// Not `cs_main`: a crate linking this one natively (the meshlet culling)
// also links others exporting `cs_main`.
// qual:allow(srp, max_parameters=9) reason: "one parameter per pass binding; `#[gpu_entry]` strips the zero-sized resources, so the compiled entry is `cs_main_hiz(i32)`"
#[allow(clippy::too_many_arguments)]
pub fn cs_main_hiz(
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
