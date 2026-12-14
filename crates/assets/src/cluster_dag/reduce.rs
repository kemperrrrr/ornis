//! One group's simplification and the bounds of its clusters.

use ornis_meshopt::simplify::{SimplificationOptions, simplify_with_attributes};

use super::{LodSphere, Point, STUCK_RATIO};

/// Corners in one triangle.
const TRIANGLE_CORNERS: usize = 3;

/// Triangles the simplification aims to keep per triangle of the group.
const TARGET_RATIO: usize = 2;

/// The triangle list `indices` over `positions` simplified to about half,
/// the `locked` vertices kept in place, and the error it took (object
/// units); [`None`] when it kept more than [`STUCK_RATIO`] of the
/// triangles.
pub(super) fn simplify(
    positions: &[[f32; 3]],
    indices: &[u32],
    locked: &[bool],
) -> Option<(Vec<u32>, f32)> {
    let triangles = indices.len() / TRIANGLE_CORNERS;
    let target = triangles / TARGET_RATIO * TRIANGLE_CORNERS;
    let mut destination = vec![0; indices.len()];
    let mut error = 0.0;
    // Sparse: the group is a small part of the mesh; absolute: errors of
    // different groups compare in object units.
    let options =
        SimplificationOptions::SimplifySparse | SimplificationOptions::SimplifyErrorAbsolute;
    let count = simplify_with_attributes::<Point, 0>(
        &mut destination,
        indices,
        positions,
        &[],
        Some(locked),
        target,
        f32::MAX,
        options,
        Some(&mut error),
    );
    destination.truncate(count);
    let kept = count as f32 / indices.len().max(1) as f32;
    (count > 0 && kept <= STUCK_RATIO).then_some((destination, error))
}

/// The sphere bounding every sphere of `spheres`, with their largest
/// error; the default for none.
pub(super) fn merge(spheres: impl Iterator<Item = LodSphere>) -> LodSphere {
    spheres.reduce(merge_pair).unwrap_or_default()
}

/// The sphere bounding `a` and `b`, with the larger error.
fn merge_pair(a: LodSphere, b: LodSphere) -> LodSphere {
    let error = a.error.max(b.error);
    let offset: Point = std::array::from_fn(|lane| b.center[lane] - a.center[lane]);
    let distance = offset.iter().map(|lane| lane * lane).sum::<f32>().sqrt();
    if distance + b.radius <= a.radius {
        return LodSphere { error, ..a };
    }
    if distance + a.radius <= b.radius {
        return LodSphere { error, ..b };
    }
    let radius = (distance + a.radius + b.radius) / 2.0;
    let along = (radius - a.radius) / distance;
    LodSphere {
        center: std::array::from_fn(|lane| a.center[lane] + offset[lane] * along),
        radius,
        error,
    }
}

#[cfg(test)]
mod tests {
    use super::{LodSphere, merge};

    /// A sphere's radius.
    const RADIUS: f32 = 0.5;
    /// The second sphere's distance from the first.
    const DISTANCE: f32 = 3.0;
    /// The two spheres' errors.
    const ERRORS: [f32; 2] = [0.25, 0.125];

    #[test]
    fn the_merged_sphere_bounds_both_with_the_larger_error() {
        let a = LodSphere {
            center: [0.0; 3],
            radius: RADIUS,
            error: ERRORS[0],
        };
        let b = LodSphere {
            center: [DISTANCE, 0.0, 0.0],
            radius: RADIUS,
            error: ERRORS[1],
        };
        let merged = merge([a, b].into_iter());
        assert_eq!(merged.radius, (DISTANCE + RADIUS + RADIUS) / 2.0);
        assert_eq!(merged.center, [DISTANCE / 2.0, 0.0, 0.0]);
        assert_eq!(merged.error, ERRORS[0]);
        let inner = LodSphere { radius: 0.0, ..b };
        let outer = LodSphere {
            radius: DISTANCE,
            ..b
        };
        assert_eq!(merge([inner, outer].into_iter()).center, outer.center);
        assert_eq!(merge(std::iter::empty()), LodSphere::default());
    }
}
