//! The pixel test of the CPU reference (`pixel_gap` of the kernel's
//! geometry): the same bounds, summed in the same order.

use super::{ROUNDING, SNAP_SLACK, Sphere};
use crate::meshlet_cull::MeshletScreen;

/// Bound on a model row's `Σ |m|` per unit of its largest column length
/// (`ROW_REACH`).
const ROW_REACH: f32 = 3.0;
/// Lower bound of a clip `w` the pixel test projects past (`MIN_W`).
const MIN_W: f32 = 1.0e-6;
/// One half (`HALF`).
const HALF: f32 = 0.5;
/// Lanes of clip `x`, `y` and `w` in a view-projection column.
const SCREEN_LANES: [usize; 3] = [0, 1, 3];

/// Clip lane `row` of the sphere's centre, its spread over the sphere and
/// the magnitude sum of the vertex stage's terms (`clip_lane` of the
/// kernel).
fn clip_lane([r0, r1, r2, r3]: [f32; 4], sphere: Sphere) -> (f32, f32, f32) {
    let centre = sphere.centre;
    let value = r0 * centre.x + r1 * centre.y + r2 * centre.z + r3;
    let spread = sphere.reach * (r0 * r0 + r1 * r1 + r2 * r2).sqrt();
    let grown = ROW_REACH * sphere.reach;
    let [sx, sy, sz] = sphere.size;
    let terms =
        r0.abs() * (sx + grown) + r1.abs() * (sy + grown) + r2.abs() * (sz + grown) + r3.abs();
    (value, spread, terms)
}

/// How many pixel centres the span `[first, last]` misses by
/// (`centre_gap` of the kernel), its slack widened by `band` of its ends'
/// and the half size's magnitudes.
fn centre_gap((first, last): (f32, f32), half: f32, band: f32) -> f32 {
    let magnitude = first.abs() + last.abs();
    let slack = SNAP_SLACK + ROUNDING * magnitude + band * (magnitude + half);
    (first - slack - HALF).ceil() - (last + slack - HALF).floor()
}

/// The sphere's pixel gap on `screen` (`pixel_gap` of the kernel, its
/// `span` inlined per axis): positive when its screen rectangle holds no
/// pixel centre on one axis. A nonzero `band` widens the slack and raises
/// the depth bound by that share of the magnitudes (toward keeping when
/// positive).
pub(super) fn pixel_gap(sphere: Sphere, screen: &MeshletScreen, band: f32) -> f32 {
    let lanes = SCREEN_LANES
        .map(|lane| clip_lane(glam::Mat4::row(&screen.view_proj, lane).to_array(), sphere));
    let error = ROUNDING * (lanes[0].2 + lanes[1].2 + 2.0 * lanes[2].2);
    let (w, reach_w) = (lanes[2].0, lanes[2].1 + error);
    let (near, far) = (w - reach_w, w + reach_w);
    let halves = [screen.size.0, screen.size.1].map(|size| size as f32 * HALF);
    // Per axis, the extremes of `clip / w` over the rectangle's corners.
    let [columns, rows] = [0, 1].map(|axis| {
        let (centre, spread, _) = lanes[axis];
        let reach = spread + error;
        let (low, high, half) = (centre - reach, centre + reach, halves[axis]);
        let low_depth = if low < 0.0 { near } else { far };
        let high_depth = if high > 0.0 { near } else { far };
        let ends = (
            low / low_depth * half + half,
            high / high_depth * half + half,
        );
        centre_gap(ends, half, band)
    });
    let in_front = near > MIN_W + band * (w.abs() + reach_w);
    // The larger by the kernel's `greater`: a NaN `columns` stays.
    let gap = if rows > columns { rows } else { columns };
    if in_front { gap } else { 0.0 }
}
