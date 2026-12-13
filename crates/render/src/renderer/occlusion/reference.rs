//! CPU reference of the `ornis-gpu-hiz` kernels (#160): the pyramid
//! reduction and the sphere test as pure functions over plain slices, step
//! for step like `cs_main_pyramid` and `cs_main_hiz` (the same level layout,
//! clamped edges, guard pixels, level walk, and every "keep" case). The
//! GPU parity test (`tests/occlusion_parity.rs`) checks the GPU pyramid and
//! both phases' verdicts against it, `tests/meshlet_cull_parity.rs` the
//! meshlet culling's two phases; the unit tests pin it on hand-made
//! depths.

use glam::{Mat4, Vec3};

use super::layout::{PyramidLevel, pyramid_levels};

/// One half: maps NDC `[-1, 1]` onto `[0, 1]`.
const HALF: f32 = 0.5;
/// Clip-space `w` at or below which a corner counts as at or behind the eye.
const MIN_W: f32 = 1.0e-6;
/// A depth past every real one: a read outside the pyramid keeps the sphere.
const UNBOUNDED: f32 = 3.0e38;
/// Pixels added on each side of the projected rectangle.
const GUARD_PIXELS: f32 = 1.0;
/// Largest texel span (`last - first`) the chosen level may leave per axis.
const MAX_SPAN: u32 = 3;
/// Bound on the kernel's level walk.
const MAX_LEVELS: u32 = 16;
/// Clip-space lane of `w`.
const W_LANE: usize = 3;
/// Corners of the bounding cube.
const CORNERS: u32 = 8;
/// Corner bit choosing `+radius` on `x`.
const X_BIT: u32 = 1;
/// Corner bit choosing `+radius` on `y`.
const Y_BIT: u32 = 2;
/// Corner bit choosing `+radius` on `z`.
const Z_BIT: u32 = 4;

/// The farther of two depths (the kernel's `farther`).
fn farther(a: f32, b: f32) -> f32 {
    if b > a { b } else { a }
}

/// `last + 1` while it is still inside a `size`-texel axis, else `last`.
fn clamped_next(last: u32, size: u32) -> u32 {
    if last + 1 < size { last + 1 } else { last }
}

/// One reduced level: each texel the farthest of the 2×2 texels below it in
/// the row-major `source` of `width × height`, clamped at an odd edge.
fn reduce(source: &[f32], (width, height): (u32, u32), level: &PyramidLevel) -> Vec<f32> {
    let at = |x: u32, y: u32| source[(y * width + x) as usize];
    let texel = |x: u32, y: u32| {
        let (left, top) = (x * 2, y * 2);
        let (right, bottom) = (clamped_next(left, width), clamped_next(top, height));
        farther(
            farther(at(left, top), at(right, top)),
            farther(at(left, bottom), at(right, bottom)),
        )
    };
    (0..level.height)
        .flat_map(|y| (0..level.width).map(move |x| texel(x, y)))
        .collect()
}

/// The Hi-Z pyramid of a row-major `width × height` depth: every level of
/// `pyramid_levels` back to back, level 0 halving the depth.
pub fn hiz_reference_pyramid(depth: &[f32], size: (u32, u32)) -> Vec<f32> {
    let start = (Vec::new(), (depth.to_vec(), size));
    let (pyramid, _) = pyramid_levels(size.0, size.1).iter().fold(
        start,
        |(mut pyramid, (below, below_size)), level| {
            let texels = reduce(&below, below_size, level);
            pyramid.extend_from_slice(&texels);
            (pyramid, (texels, (level.width, level.height)))
        },
    );
    pyramid
}

/// Whether the instance of `model` (the sphere its record bounds: the
/// translation, the longest axis column as radius) is occluded by the
/// `pyramid` of a `size` depth under `view_proj`. An empty pyramid (no
/// previous frame), a negative or NaN radius, a corner at or behind the
/// eye, and a corner nearer than the near plane keep it.
pub fn hiz_reference_occluded(
    view_proj: &Mat4,
    (pyramid, size): (&[f32], (u32, u32)),
    model: &Mat4,
) -> bool {
    let radius_of = |model: &Mat4| {
        let length = |column: glam::Vec4| column.truncate().length();
        let (x, y, z) = (model.x_axis, model.y_axis, model.z_axis);
        farther(farther(length(x), length(y)), length(z))
    };
    let sphere = (model.w_axis.truncate(), radius_of(model));
    hiz_reference_sphere_occluded(view_proj, (pyramid, size), sphere)
}

/// Whether the sphere at `center` of `radius` is occluded by the `pyramid`
/// of a `size` depth under `view_proj` (the test of `ornis-gpu-hiz`'s
/// `occluded`, which the meshlet culling's two phases run on a meshlet's
/// world sphere). An empty pyramid, a negative or NaN radius, a corner at
/// or behind the eye, and a corner nearer than the near plane keep it.
pub fn hiz_reference_sphere_occluded(
    view_proj: &Mat4,
    (pyramid, size): (&[f32], (u32, u32)),
    (center, radius): (Vec3, f32),
) -> bool {
    let behind = || behind_pyramid(view_proj, (pyramid, size), (center, radius));
    !pyramid.is_empty() && radius >= 0.0 && behind()
}

/// Lane `lane` of the clip position of `point`, summed column by column
/// like the kernel's `clip_lane`.
fn clip_lane(view_proj: &Mat4, point: Vec3, lane: usize) -> f32 {
    view_proj.x_axis[lane] * point.x
        + view_proj.y_axis[lane] * point.y
        + view_proj.z_axis[lane] * point.z
        + view_proj.w_axis[lane]
}

/// The NDC of `point`, or `None` at or behind the eye.
fn project(view_proj: &Mat4, point: Vec3) -> Option<Vec3> {
    let lane = |index| clip_lane(view_proj, point, index);
    let w = lane(W_LANE);
    let ndc = || Vec3::new(lane(0) / w, lane(1) / w, lane(2) / w);
    (w > MIN_W).then(ndc)
}

/// The NDC bounds (`low`, `high`) of the cube of `radius` around `center`,
/// or `None` when a corner is at or behind the eye. A NaN coordinate
/// leaves the bounds untouched, like the kernel's comparisons.
fn cube_bounds(view_proj: &Mat4, (center, radius): (Vec3, f32)) -> Option<(Vec3, Vec3)> {
    let corner = |index: u32| {
        let pick = |bit: u32| if index & bit == 0 { -radius } else { radius };
        project(
            view_proj,
            center + Vec3::new(pick(X_BIT), pick(Y_BIT), pick(Z_BIT)),
        )
    };
    let start = (Vec3::splat(UNBOUNDED), Vec3::splat(-UNBOUNDED));
    (0..CORNERS).try_fold(start, |(low, high), index| {
        corner(index).map(|ndc| (low.min(ndc), high.max(ndc)))
    })
}

/// The pixel at `position` (`0..1` across the axis) of a `size`-pixel axis,
/// moved by `offset` pixels and clamped onto the axis.
fn pixel(position: f32, offset: f32, size: f32) -> u32 {
    ((position * size).floor() + offset)
        .max(0.0)
        .min(size - 1.0) as u32
}

/// The guarded pixel rectangle (`columns`, `rows`) of the NDC bounds on a
/// `size` depth; `None` for empty bounds or a corner before the near plane.
fn screen_rect((low, high): (Vec3, Vec3), size: (u32, u32)) -> Option<[(u32, u32); 2]> {
    if low.z < 0.0 || low.x > high.x || low.y > high.y {
        return None;
    }
    let (width, height) = (size.0 as f32, size.1 as f32);
    let to_column = |ndc: f32, offset| pixel(ndc * HALF + HALF, offset, width);
    let to_row = |ndc: f32, offset| pixel(HALF - ndc * HALF, offset, height);
    Some([
        (
            to_column(low.x, -GUARD_PIXELS),
            to_column(high.x, GUARD_PIXELS),
        ),
        (to_row(high.y, -GUARD_PIXELS), to_row(low.y, GUARD_PIXELS)),
    ])
}

/// Whether the bounding cube of `sphere` has its nearest corner depth
/// behind every pyramid texel under its guarded screen rectangle.
fn behind_pyramid(
    view_proj: &Mat4,
    (pyramid, size): (&[f32], (u32, u32)),
    sphere: (Vec3, f32),
) -> bool {
    let verdict = |(low, high): (Vec3, Vec3)| {
        screen_rect((low, high), size)
            .is_some_and(|[columns, rows]| low.z > farthest((pyramid, size), columns, rows))
    };
    cube_bounds(view_proj, sphere).is_some_and(verdict)
}

/// The level of `levels` and the texel rectangle the kernel reads for
/// pixels `x0..=x1` × `y0..=y1`: the first level where the rectangle spans
/// at most `MAX_SPAN + 1` texels per axis, or the top one.
fn read_level(
    levels: &[PyramidLevel],
    (x0, x1): (u32, u32),
    (y0, y1): (u32, u32),
) -> (PyramidLevel, [u32; 4]) {
    let mut level = levels.first().copied().unwrap_or_default();
    let mut rect = [x0 / 2, x1 / 2, y0 / 2, y1 / 2];
    let mut index = 1;
    for _ in 0..MAX_LEVELS {
        let span = (rect[1] - rect[0]).max(rect[3] - rect[2]);
        if span > MAX_SPAN && index < levels.len() {
            level = levels[index];
            rect = rect.map(|texel| texel / 2);
            index += 1;
        }
    }
    (level, rect)
}

/// The farthest pyramid depth over pixels `x0..=x1` × `y0..=y1` at the
/// level [`read_level`] picks; a read past the pyramid counts as
/// [`UNBOUNDED`].
fn farthest((pyramid, size): (&[f32], (u32, u32)), columns: (u32, u32), rows: (u32, u32)) -> f32 {
    let levels = pyramid_levels(size.0, size.1);
    let (level, [first_x, last_x, first_y, last_y]) = read_level(&levels, columns, rows);
    let depth = |x: u32, y: u32| {
        let at = (level.offset + y * level.width + x) as usize;
        pyramid.get(at).copied().unwrap_or(UNBOUNDED)
    };
    (first_y..=last_y)
        .flat_map(|y| (first_x..=last_x).map(move |x| depth(x, y)))
        .fold(0.0, farther)
}
