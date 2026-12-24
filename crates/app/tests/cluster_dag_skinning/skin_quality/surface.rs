//! Deterministic sampled point-to-triangle surface distances for diagnostics.
use std::ops::Range;

use glam::Vec3;

pub(super) type Triangle = [Vec3; 3];

fn segment_distance2(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    let ab = b - a;
    let denominator = ab.length_squared();
    let t = if denominator > 0.0 {
        ((p - a).dot(ab) / denominator).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p - (a + t * ab)).length_squared()
}

fn triangle_distance2(p: Vec3, [a, b, c]: Triangle) -> f32 {
    let ab = b - a;
    let ac = c - a;
    let ap = p - a;
    let d00 = ab.dot(ab);
    let d01 = ab.dot(ac);
    let d11 = ac.dot(ac);
    let d20 = ap.dot(ab);
    let d21 = ap.dot(ac);
    let denominator = d00 * d11 - d01 * d01;
    if denominator > 1e-20 {
        let v = (d11 * d20 - d01 * d21) / denominator;
        let w = (d00 * d21 - d01 * d20) / denominator;
        if v >= 0.0 && w >= 0.0 && v + w <= 1.0 {
            return (p - (a + v * ab + w * ac)).length_squared();
        }
    }
    segment_distance2(p, a, b)
        .min(segment_distance2(p, b, c))
        .min(segment_distance2(p, c, a))
}

#[derive(Clone, Copy)]
struct Bounds {
    min: Vec3,
    max: Vec3,
}

impl Bounds {
    fn from_triangles(triangles: &[Triangle], order: &[usize]) -> Self {
        let mut bounds = Self {
            min: Vec3::splat(f32::INFINITY),
            max: Vec3::splat(f32::NEG_INFINITY),
        };
        for &index in order {
            for point in triangles[index] {
                bounds.min = bounds.min.min(point);
                bounds.max = bounds.max.max(point);
            }
        }
        bounds
    }
    fn distance2(self, point: Vec3) -> f32 {
        (self.min - point).max(Vec3::ZERO).length_squared()
            + (point - self.max).max(Vec3::ZERO).length_squared()
    }
}

struct Node {
    bounds: Bounds,
    range: Range<usize>,
    children: Option<(Box<Node>, Box<Node>)>,
}

impl Node {
    fn build(triangles: &[Triangle], order: &mut [usize], start: usize) -> Self {
        let bounds = Bounds::from_triangles(triangles, order);
        let end = start + order.len();
        let children = if order.len() <= 8 {
            None
        } else {
            let extent = bounds.max - bounds.min;
            let axis = if extent.x >= extent.y && extent.x >= extent.z {
                0
            } else if extent.y >= extent.z {
                1
            } else {
                2
            };
            order.sort_unstable_by(|&a, &b| {
                let center = |i: usize| triangles[i].iter().map(|point| point[axis]).sum::<f32>();
                center(a).total_cmp(&center(b)).then(a.cmp(&b))
            });
            let middle = order.len() / 2;
            let (left, right) = order.split_at_mut(middle);
            Some((
                Box::new(Self::build(triangles, left, start)),
                Box::new(Self::build(triangles, right, start + middle)),
            ))
        };
        Self {
            bounds,
            range: start..end,
            children,
        }
    }
    fn nearest(
        &self,
        point: Vec3,
        triangles: &[Triangle],
        order: &[usize],
        best: &mut (f32, usize),
    ) {
        if self.bounds.distance2(point) > best.0 {
            return;
        }
        if let Some((left, right)) = &self.children {
            let (first, second) = if left.bounds.distance2(point) <= right.bounds.distance2(point) {
                (left, right)
            } else {
                (right, left)
            };
            first.nearest(point, triangles, order, best);
            second.nearest(point, triangles, order, best);
        } else {
            for &index in &order[self.range.clone()] {
                let distance = triangle_distance2(point, triangles[index]);
                if distance < best.0 || (distance == best.0 && index < best.1) {
                    *best = (distance, index);
                }
            }
        }
    }
}

pub(super) struct Surface {
    triangles: Vec<Triangle>,
    order: Vec<usize>,
    root: Node,
}

impl Surface {
    /// Refuse malformed or extreme inputs in the selection experiment. The
    /// coordinate limit keeps the f32 BVH intermediates away from overflow;
    /// it does not certify any floating-point error bound.
    pub(super) fn try_new(indices: &[[u32; 3]], positions: &[Vec3]) -> Option<Self> {
        if indices.is_empty()
            || indices.iter().flatten().any(|&index| {
                positions
                    .get(index as usize)
                    .is_none_or(|point| !point.is_finite() || point.abs().max_element() > 1e8)
            })
        {
            return None;
        }
        Some(Self::new(indices, positions))
    }
    pub(super) fn new(indices: &[[u32; 3]], positions: &[Vec3]) -> Self {
        let triangles: Vec<_> = indices
            .iter()
            .map(|triangle| triangle.map(|i| positions[i as usize]))
            .collect();
        assert!(!triangles.is_empty());
        assert!(triangles.iter().flatten().all(|p| p.is_finite()));
        let mut order: Vec<_> = (0..triangles.len()).collect();
        let root = Node::build(&triangles, &mut order, 0);
        Self {
            triangles,
            order,
            root,
        }
    }
    fn distance(&self, point: Vec3) -> f32 {
        let mut best = (f32::INFINITY, usize::MAX);
        self.root
            .nearest(point, &self.triangles, &self.order, &mut best);
        best.0.sqrt()
    }
    /// Nearest triangle by centroid query; the returned primitive is only a
    /// witness, not necessarily the best primitive for bounding a whole face.
    pub(super) fn nearest_triangle(&self, point: Vec3) -> Option<Triangle> {
        let mut best = (f32::INFINITY, usize::MAX);
        self.root
            .nearest(point, &self.triangles, &self.order, &mut best);
        self.triangles.get(best.1).copied()
    }
    pub(super) fn triangles(&self) -> &[Triangle] {
        &self.triangles
    }
    fn samples(&self) -> Vec<Vec3> {
        let count = self.triangles.len().min(128);
        (0..count)
            .flat_map(|i| {
                let [a, b, c] = self.triangles[i * self.triangles.len() / count];
                [(a + b + c) / 3.0, (a + b) * 0.5]
            })
            .collect()
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Distances {
    pub mean: f32,
    pub max: f32,
    pub count: usize,
}

pub(super) fn measure(source: &Surface, target: &Surface) -> Distances {
    let samples = source.samples();
    let distances: Vec<f32> = samples
        .iter()
        .map(|&point| target.distance(point))
        .collect();
    Distances {
        mean: distances.iter().sum::<f32>() / distances.len() as f32,
        max: distances.iter().copied().fold(0.0_f32, f32::max),
        count: distances.len(),
    }
}

#[test]
fn nearest_distance_and_acceleration_agree_with_brute_force() {
    let triangle = [Vec3::ZERO, Vec3::X, Vec3::Y];
    assert!((triangle_distance2(Vec3::new(0.25, 0.25, 2.0), triangle) - 4.0).abs() < 1e-6);
    assert!((triangle_distance2(Vec3::new(2.0, 0.0, 0.0), triangle) - 1.0).abs() < 1e-6);
    assert!((triangle_distance2(Vec3::Y, [Vec3::ZERO; 3]) - 1.0).abs() < 1e-6);
    let triangles: Vec<_> = (0..40)
        .map(|i| triangle.map(|p| p + Vec3::splat(i as f32)))
        .collect();
    let mut order: Vec<_> = (0..triangles.len()).collect();
    let root = Node::build(&triangles, &mut order, 0);
    for i in 0..31 {
        let p = Vec3::new(i as f32 * 0.77, 3.1, -2.0);
        let mut best = (f32::INFINITY, usize::MAX);
        root.nearest(p, &triangles, &order, &mut best);
        let brute = triangles
            .iter()
            .map(|&t| triangle_distance2(p, t))
            .fold(f32::INFINITY, f32::min);
        assert!((best.0 - brute).abs() < 1e-5);
    }
}

#[test]
fn sampled_surface_metric_detects_a_known_offset() {
    let positions = [Vec3::ZERO, Vec3::X, Vec3::Y];
    let shifted = positions.map(|point| point + Vec3::Z * 0.25);
    let original = Surface::new(&[[0, 1, 2]], &positions);
    let displaced = Surface::new(&[[0, 1, 2]], &shifted);
    let self_distance = measure(&original, &original);
    assert!(self_distance.max < 1e-6);
    let forward = measure(&original, &displaced);
    let reverse = measure(&displaced, &original);
    assert_eq!(forward.count, 2);
    assert!((forward.max - 0.25).abs() < 1e-6);
    assert!((reverse.mean - 0.25).abs() < 1e-6);
}
