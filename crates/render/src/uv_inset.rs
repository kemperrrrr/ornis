//! Shared inset math of the normalized UV rectangles of sprite frames
//! ([`crate::sprite2d::atlas::UvRect`]) and tiles
//! ([`crate::tilemap::tileset::TileUv`]).

/// Half of a span: an inset never shrinks a rectangle past its centre.
const HALF: f32 = 0.5;

/// Corners of the rectangle `min`..`max` shrunk by `inset` per side,
/// each side clamped to half the extent (a negative `inset` grows it).
///
/// With `keep_flip`, an axis whose `min` is greater than its `max`
/// (a flipped sprite frame) keeps that orientation and shrinks inward;
/// without it, `min` and `max` are shrunk as given.
pub(crate) fn inset_rect(
    min: [f32; 2],
    max: [f32; 2],
    inset: [f32; 2],
    keep_flip: bool,
) -> ([f32; 2], [f32; 2]) {
    let shrink = |a: f32, b: f32, amount: f32| {
        let flipped = keep_flip && a > b;
        let (lo, hi) = if flipped { (b, a) } else { (a, b) };
        let amount = amount.min((hi - lo) * HALF);
        if flipped {
            (hi - amount, lo + amount)
        } else {
            (lo + amount, hi - amount)
        }
    };
    let (x0, x1) = shrink(min[0], max[0], inset[0]);
    let (y0, y1) = shrink(min[1], max[1], inset[1]);
    ([x0, y0], [x1, y1])
}
