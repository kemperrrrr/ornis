//! The hierarchy walk's frustum test of a node (`crate::walk`): a node
//! beyond a plane holds only meshlets the pair test drops, as computed in
//! `f32`, however far the model moves them or however it scales them.

use ornis_gpu_shader::sqrt;

use crate::geometry::{Bounds, Model, Sphere, node_sphere, plane_reach, world_sphere};
use crate::{ROUNDING, SPHERE_SLACK};

/// Growth of a node's bounds in `ornis-assets` (`2⁻¹⁸` of its radius and
/// the magnitudes of its centre): the margin the hierarchy's build leaves
/// around the spheres it merges.
const PAD: f32 = 1.0 / 262_144.0;
/// Cases of the property test.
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

/// A model rotating by a random unit quaternion, scaling each axis by
/// `scale` (one axis mirrored with `mirror`) and moving by up to `reach`.
fn model(rng: &mut Lcg, scale: (f32, f32, f32), mirror: bool, reach: f32) -> Model {
    let (a, b, c) = rng.point(1.0);
    let d = rng.range(-1.0, 1.0);
    let length = sqrt(a * a + b * b + c * c + d * d).max(f32::MIN_POSITIVE);
    let (w, x, y, z) = (d / length, a / length, b / length, c / length);
    let flip = if mirror { -1.0 } else { 1.0 };
    let column = |(cx, cy, cz): (f32, f32, f32), s: f32| (cx * s, cy * s, cz * s);
    Model {
        x: column(
            (
                1.0 - 2.0 * (y * y + z * z),
                2.0 * (x * y + w * z),
                2.0 * (x * z - w * y),
            ),
            scale.0 * flip,
        ),
        y: column(
            (
                2.0 * (x * y - w * z),
                1.0 - 2.0 * (x * x + z * z),
                2.0 * (y * z + w * x),
            ),
            scale.1,
        ),
        z: column(
            (
                2.0 * (x * z + w * y),
                2.0 * (y * z - w * x),
                1.0 - 2.0 * (x * x + y * y),
            ),
            scale.2,
        ),
        w: rng.point(reach),
    }
}

/// The plane distance of `sphere`'s centre from the plane `normal · p +
/// offset = 0`, summed as the kernel's plane dot sums it.
fn distance(sphere: Sphere, normal: (f32, f32, f32), offset: f32) -> f32 {
    dot(normal, (sphere.x, sphere.y, sphere.z)) + offset
}

/// One case: a node, the meshlet inside it pushed to its edge toward the
/// plane's inner side, and a plane just short of dropping the node (`gap`
/// of its reach inside it, negative: beyond). The node's and the meshlet's
/// plane reaches.
fn case(rng: &mut Lcg, gap: f32) -> (f32, f32) {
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
    let far = if rng.unit() < 0.5 { 1.0e4 } else { 10.0 };
    let mirror = rng.unit() < 0.25;
    let model = model(rng, scale, mirror, far);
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
    let step = radius - inner;
    let meshlet = Bounds {
        center: (
            center.0 + toward.0 * step,
            center.1 + toward.1 * step,
            center.2 + toward.2 * step,
        ),
        radius: inner,
        axis: (0.0, 0.0, 1.0),
        cutoff: 1.0,
    };
    let magnitude = radius + center.0.abs() + center.1.abs() + center.2.abs();
    let node = node_sphere(model, center, radius + PAD * magnitude);
    let rough = -(dot(normal, (node.x, node.y, node.z)) + node.reach);
    let offset = rough - ROUNDING * rough.abs() + gap * node.reach;
    let meshlet = world_sphere(model, meshlet);
    (
        plane_reach(node, distance(node, normal, offset), offset),
        plane_reach(meshlet, distance(meshlet, normal, offset), offset),
    )
}

/// Planes up to a quarter of the node's reach beyond it, down to the
/// rounding of the plane offset: every node they drop holds a meshlet the
/// pair test drops too, and most of them are dropped.
#[test]
fn a_node_beyond_a_plane_holds_only_meshlets_beyond_it() {
    let mut rng = Lcg(0x5d_385);
    let mut dropped = 0;
    for index in 0..CASES {
        let gap = -rng.range(0.0, 0.25);
        let (node, meshlet) = case(&mut rng, gap);
        if node < 0.0 {
            dropped += 1;
            assert!(
                meshlet < 0.0,
                "case {index}: node {node}, meshlet {meshlet}"
            );
        }
    }
    assert!(dropped * 2 > CASES, "{dropped} of {CASES} nodes dropped");
}

/// A plane half the node's reach short of it keeps the node (the reach
/// holds several ulps of the centre's terms, the offset's rounding).
#[test]
fn a_node_inside_every_plane_stays() {
    let mut rng = Lcg(0x5d_386);
    for index in 0..CASES {
        let (node, _) = case(&mut rng, 0.5);
        assert!(node >= 0.0, "case {index}: {node}");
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
