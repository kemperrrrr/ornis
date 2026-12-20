//! The hierarchy walk's frustum test of a node (`crate::walk`): a node
//! beyond a plane holds only meshlets the pair test drops and only
//! meshlets wholly beyond the plane in exact arithmetic, however far the
//! model moves them and however it scales, mirrors or shears them, and
//! whatever order the device sums the centre's and the plane's terms in.

extern crate std;

use ornis_gpu_shader::sqrt;

use crate::geometry::{Bounds, Model, Sphere, node_sphere, plane_reach, stretch, world_sphere};
use crate::{ROUNDING, SPHERE_SLACK};

/// Cases of each property test.
const CASES: usize = 20_000;

/// A small deterministic generator (64-bit LCG, the top 24 bits).
struct Lcg(u64);

impl Lcg {
    /// The next value in `[0, 1)`.
    fn unit(&mut self) -> f32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 40) as f32 / (1_u64 << 24) as f32
    }

    /// The next value in `[low, high)`.
    fn range(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.unit()
    }

    /// The next point of the cube `[-half, half)³`.
    fn point(&mut self, half: f32) -> (f32, f32, f32) {
        (
            self.range(-half, half),
            self.range(-half, half),
            self.range(-half, half),
        )
    }

    /// The next unit vector.
    fn direction(&mut self) -> (f32, f32, f32) {
        normalized(self.point(1.0))
    }
}

/// `v` scaled to length `1` (any vector for a zero one).
fn normalized((x, y, z): (f32, f32, f32)) -> (f32, f32, f32) {
    let length = sqrt(x * x + y * y + z * z).max(f32::MIN_POSITIVE);
    (x / length, y / length, z / length)
}

/// `dot(a, b)`.
fn dot(a: (f32, f32, f32), b: (f32, f32, f32)) -> f32 {
    a.0 * b.0 + a.1 * b.1 + a.2 * b.2
}

/// `a · s + b`.
fn add_scaled(a: (f32, f32, f32), s: f32, b: (f32, f32, f32)) -> (f32, f32, f32) {
    (a.0 * s + b.0, a.1 * s + b.1, a.2 * s + b.2)
}

/// The columns of a random rotation (a random unit quaternion's).
fn rotation(rng: &mut Lcg) -> [(f32, f32, f32); 3] {
    let (a, b, c) = rng.point(1.0);
    let d = rng.range(-1.0, 1.0);
    let length = sqrt(a * a + b * b + c * c + d * d).max(f32::MIN_POSITIVE);
    let (w, x, y, z) = (d / length, a / length, b / length, c / length);
    [
        (
            1.0 - 2.0 * (y * y + z * z),
            2.0 * (x * y + w * z),
            2.0 * (x * z - w * y),
        ),
        (
            2.0 * (x * y - w * z),
            1.0 - 2.0 * (x * x + z * z),
            2.0 * (y * z + w * x),
        ),
        (
            2.0 * (x * z + w * y),
            2.0 * (y * z - w * x),
            1.0 - 2.0 * (x * x + y * y),
        ),
    ]
}

/// What a random model does besides rotating.
#[derive(Clone, Copy)]
struct Shape {
    /// Scale of each axis.
    scale: (f32, f32, f32),
    /// Whether the first axis is mirrored.
    mirror: bool,
    /// Whether the model shears (an upper unit triangle of factors up to
    /// `1` before the rotation).
    shear: bool,
    /// How far the model may move the origin.
    reach: f32,
}

/// A random model of `shape`: `R · H · S`, the rotation `R`, the shear
/// `H` (or none) and the scale `S`, then a move.
fn model(rng: &mut Lcg, shape: Shape) -> Model {
    let [r0, r1, r2] = rotation(rng);
    let (a, b, c) = if shape.shear {
        rng.point(1.0)
    } else {
        (0.0, 0.0, 0.0)
    };
    let flip = if shape.mirror { -1.0 } else { 1.0 };
    let scaled = |(x, y, z): (f32, f32, f32), s: f32| (x * s, y * s, z * s);
    Model {
        x: scaled(r0, shape.scale.0 * flip),
        y: scaled(add_scaled(r0, a, r1), shape.scale.1),
        z: scaled(add_scaled(r0, b, add_scaled(r1, c, r2)), shape.scale.2),
        w: rng.point(shape.reach),
    }
}

/// A random shape: uniform or per-axis scales from `0.05` to `20`, near
/// the origin or `10⁴` away, sometimes mirrored, sheared when `shear`.
fn shape(rng: &mut Lcg, shear: bool) -> Shape {
    let uniform = rng.range(0.05, 20.0);
    let scale = if rng.unit() < 0.5 {
        (uniform, uniform, uniform)
    } else {
        (
            rng.range(0.05, 20.0),
            rng.range(0.05, 20.0),
            rng.range(0.05, 20.0),
        )
    };
    let reach = if rng.unit() < 0.5 { 1.0e4 } else { 10.0 };
    let mirror = rng.unit() < 0.25;
    Shape {
        scale,
        mirror,
        shear,
        reach,
    }
}

/// The orders a device may sum `a·x + b·y + c·z + w` in (the kernel's
/// left to right, reversed, fused into multiply-adds either way).
#[derive(Clone, Copy, Debug)]
enum Order {
    Kernel,
    Reversed,
    Fused,
    FusedReversed,
}

/// Every [`Order`].
const ORDERS: [Order; 4] = [
    Order::Kernel,
    Order::Reversed,
    Order::Fused,
    Order::FusedReversed,
];

/// `a·x + b·y + c·z + w` summed in `order`.
fn sum(order: Order, (a, b, c): (f32, f32, f32), (x, y, z): (f32, f32, f32), w: f32) -> f32 {
    match order {
        Order::Kernel => a * x + b * y + c * z + w,
        Order::Reversed => w + (c * z + (b * y + a * x)),
        Order::Fused => a.mul_add(x, b.mul_add(y, c.mul_add(z, w))),
        Order::FusedReversed => c.mul_add(z, b.mul_add(y, a * x)) + w,
    }
}

/// `model · point` summed in `order`.
fn moved(order: Order, model: Model, point: (f32, f32, f32)) -> (f32, f32, f32) {
    let row = |lane: fn((f32, f32, f32)) -> f32| {
        let terms = (lane(model.x), lane(model.y), lane(model.z));
        sum(order, terms, point, lane(model.w))
    };
    (row(|v| v.0), row(|v| v.1), row(|v| v.2))
}

/// A plane `normal · p + offset = 0` (the inner side positive).
#[derive(Clone, Copy)]
struct Plane {
    normal: (f32, f32, f32),
    offset: f32,
}

/// The plane reach of the sphere of `reach` about `model · center`, the
/// centre and the plane distance summed in `order`, as the kernel's
/// [`plane_reach`] adds them.
fn reach_in(
    order: Order,
    (model, center): (Model, (f32, f32, f32)),
    reach: f32,
    plane: Plane,
) -> f32 {
    let world = moved(order, model, center);
    let distance = sum(order, plane.normal, world, plane.offset);
    let sphere = Sphere {
        x: world.0,
        y: world.1,
        z: world.2,
        reach,
        size: (0.0, 0.0, 0.0),
    };
    plane_reach(sphere, distance, plane.offset)
}

/// The largest eigenvalue of the symmetric `g` (closed form).
fn largest_eigenvalue(g: [[f64; 3]; 3]) -> f64 {
    let off = g[0][1].powi(2) + g[0][2].powi(2) + g[1][2].powi(2);
    let q = (g[0][0] + g[1][1] + g[2][2]) / 3.0;
    let spread = (g[0][0] - q).powi(2) + (g[1][1] - q).powi(2) + (g[2][2] - q).powi(2) + 2.0 * off;
    let p = (spread / 6.0).sqrt();
    if p == 0.0 {
        return q;
    }
    let b = |i: usize, j: usize| (g[i][j] - if i == j { q } else { 0.0 }) / p;
    let det = b(0, 0) * (b(1, 1) * b(2, 2) - b(1, 2) * b(2, 1))
        - b(0, 1) * (b(1, 0) * b(2, 2) - b(1, 2) * b(2, 0))
        + b(0, 2) * (b(1, 0) * b(2, 1) - b(1, 1) * b(2, 0));
    let angle = (det / 2.0).clamp(-1.0, 1.0).acos() / 3.0;
    q + 2.0 * p * angle.cos()
}

/// The model's 3×3 columns in `f64`.
fn columns(model: Model) -> [[f64; 3]; 3] {
    let wide = |(x, y, z): (f32, f32, f32)| [f64::from(x), f64::from(y), f64::from(z)];
    [wide(model.x), wide(model.y), wide(model.z)]
}

/// The square of the model's largest singular value, in `f64`.
fn exact_stretch(model: Model) -> f64 {
    let m = columns(model);
    let gram = |i: usize, j: usize| (0..3).map(|k| m[i][k] * m[j][k]).sum::<f64>();
    largest_eigenvalue([
        [gram(0, 0), gram(0, 1), gram(0, 2)],
        [gram(1, 0), gram(1, 1), gram(1, 2)],
        [gram(2, 0), gram(2, 1), gram(2, 2)],
    ])
}

/// The oracle: how far the meshlet's exact world sphere (centre and plane
/// distance in `f64`, radius the exact stretch times its own) reaches to
/// the plane's inner side — negative when it lies wholly beyond.
fn exact_reach(model: Model, meshlet: Bounds, plane: Plane) -> f64 {
    let m = columns(model);
    let c = [meshlet.center.0, meshlet.center.1, meshlet.center.2].map(f64::from);
    let w = [model.w.0, model.w.1, model.w.2].map(f64::from);
    let world = |k: usize| m[0][k] * c[0] + m[1][k] * c[1] + m[2][k] * c[2] + w[k];
    let n = [plane.normal.0, plane.normal.1, plane.normal.2].map(f64::from);
    let distance = n[0] * world(0) + n[1] * world(1) + n[2] * world(2) + f64::from(plane.offset);
    let length = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    distance + length * exact_stretch(model).sqrt() * f64::from(meshlet.radius)
}

/// One case: a node, the meshlet inside it pushed to its edge toward the
/// plane's inner side, and the plane.
struct Case {
    model: Model,
    /// The node's bounds (object space).
    node: ((f32, f32, f32), f32),
    meshlet: Bounds,
    plane: Plane,
}

impl Case {
    /// A random case under a plane `gap` of the node's reach inside it
    /// (negative: beyond), sheared when `shear`. The meshlet touches the
    /// node's bounds from inside, as the assets crate's invariant allows
    /// at most.
    fn new(rng: &mut Lcg, gap: f32, shear: bool) -> Self {
        let shape = shape(rng, shear);
        let model = model(rng, shape);
        let normal = rng.direction();
        // The meshlet's centre moves toward the plane's inner side fastest
        // along the model's transpose of the normal.
        let toward = normalized((
            dot(model.x, normal),
            dot(model.y, normal),
            dot(model.z, normal),
        ));
        let center = rng.point(3.0);
        let radius = rng.range(1.0e-3, 3.0);
        let inner = radius * rng.range(0.01, 1.0);
        let meshlet = Bounds {
            center: add_scaled(toward, radius - inner, center),
            radius: inner,
            axis: (0.0, 0.0, 1.0),
            cutoff: 1.0,
        };
        let node = node_sphere(model, center, radius);
        let rough = -(dot(normal, (node.x, node.y, node.z)) + node.reach);
        let offset = rough - ROUNDING * rough.abs() + gap * node.reach;
        Self {
            model,
            node: (center, radius),
            meshlet,
            plane: Plane { normal, offset },
        }
    }

    /// The node's plane reach in `order`.
    fn grown_reach(&self, order: Order) -> f32 {
        let (center, radius) = self.node;
        let reach = node_sphere(self.model, center, radius).reach;
        reach_in(order, (self.model, center), reach, self.plane)
    }

    /// The meshlet's plane reach (the pair test's) in `order`.
    fn meshlet_reach(&self, order: Order) -> f32 {
        let reach = world_sphere(self.model, self.meshlet).reach;
        reach_in(order, (self.model, self.meshlet.center), reach, self.plane)
    }

    /// Asserts that a node some order drops holds a meshlet every order's
    /// pair test drops and the oracle puts wholly beyond the plane;
    /// whether the kernel's order drops the node.
    fn assert_sound(&self, index: usize) -> bool {
        let dropped = ORDERS.map(|order| self.grown_reach(order) < 0.0);
        if dropped.contains(&true) {
            for order in ORDERS {
                let meshlet = self.meshlet_reach(order);
                assert!(meshlet < 0.0, "case {index}, {order:?}: meshlet {meshlet}");
            }
            let exact = exact_reach(self.model, self.meshlet, self.plane);
            assert!(
                exact < 0.0,
                "case {index}: the exact meshlet reaches {exact}"
            );
        }
        dropped[0]
    }
}

/// Runs the property test over models sheared when `shear`: planes up to
/// a quarter of the node's reach beyond it, down to the rounding of the
/// plane offset; most nodes are dropped.
fn nodes_beyond_planes(seed: u64, shear: bool) {
    let mut rng = Lcg(seed);
    let mut dropped = 0;
    for index in 0..CASES {
        let gap = -rng.range(0.0, 0.25);
        if Case::new(&mut rng, gap, shear).assert_sound(index) {
            dropped += 1;
        }
    }
    assert!(dropped * 2 > CASES, "{dropped} of {CASES} nodes dropped");
}

#[test]
fn a_node_beyond_a_plane_holds_only_meshlets_beyond_it() {
    nodes_beyond_planes(0x5d_385, false);
}

/// A shear stretches the model past its longest column: the node's sphere
/// must still hold its meshlets' in the world.
#[test]
fn a_sheared_node_beyond_a_plane_holds_only_meshlets_beyond_it() {
    nodes_beyond_planes(0x5d_387, true);
}

/// A plane half the node's reach short of it keeps the node in every
/// order (the reach holds several ulps of the centre's terms, the
/// offset's rounding).
#[test]
fn a_node_inside_every_plane_stays() {
    let mut rng = Lcg(0x5d_386);
    for index in 0..CASES {
        let shear = rng.unit() < 0.5;
        let case = Case::new(&mut rng, 0.5, shear);
        for order in ORDERS {
            let node = case.grown_reach(order);
            assert!(node >= 0.0, "case {index}, {order:?}: {node}");
        }
    }
}

/// The stretch bounds the model's largest singular value, shear included,
/// and is the longest column's squared length without shear.
#[test]
fn the_stretch_bounds_the_largest_singular_value() {
    let mut rng = Lcg(0x5d_388);
    for index in 0..CASES {
        let shear = rng.unit() < 0.5;
        let shape = shape(&mut rng, shear);
        let model = model(&mut rng, shape);
        let bound = f64::from(stretch(model));
        let exact = exact_stretch(model);
        assert!(
            bound >= exact * (1.0 - 1.0e-6),
            "case {index}: {bound} < {exact}"
        );
        if !shear {
            let longest = columns(model)
                .map(|c| c.iter().map(|v| v * v).sum::<f64>())
                .into_iter()
                .fold(0.0, f64::max);
            assert!(
                bound <= longest * (1.0 + 1.0e-5),
                "case {index}: {bound} vs {longest}"
            );
        }
    }
}

/// The node's sphere grows the meshlet test's world sphere by its slack
/// and rounding bound once more: little for a sphere near the origin.
#[test]
fn the_node_sphere_grows_the_world_sphere_once_more() {
    let model = Model {
        x: (1.0, 0.0, 0.0),
        y: (0.0, 2.0, 0.0),
        z: (0.0, 0.0, 1.0),
        w: (3.0, 0.0, 0.0),
    };
    let bounds = Bounds {
        center: (0.0, 0.0, 0.0),
        radius: 0.5,
        axis: (0.0, 0.0, 1.0),
        cutoff: 1.0,
    };
    let world = world_sphere(model, bounds);
    let node = node_sphere(model, bounds.center, bounds.radius);
    assert_eq!((node.x, node.y, node.z), (world.x, world.y, world.z));
    let expected = world.reach + world.reach * SPHERE_SLACK + ROUNDING * 3.0;
    assert!((node.reach - expected).abs() < 1e-6, "{}", node.reach);
    assert!(
        node.reach < world.reach * 1.01,
        "{} {}",
        node.reach,
        world.reach
    );
}
