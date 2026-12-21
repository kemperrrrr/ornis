use crate::lod::{
    LodBounds, LodView, Model, Sphere, error_margin, largest_scale, node_misses, selected,
};
use crate::walk::{dispatch_growth, walk_dispatch};
use crate::{DRAWN, KEEP_BAND, SKIPPED, WORKGROUP};

/// The parent error of a root in the GPU records (`GPU_ROOT_ERROR`).
const ROOT_PARENT: f32 = -1.0;

/// Pixels per unit at distance one over the threshold of the test views.
const LOD_SCALE: f32 = 100.0;

/// A model scaling by `scale`, then moving along `x` by `shift`.
fn uniform(scale: f32, shift: f32) -> Model {
    let zero = 0.0;
    Model {
        x: (scale, zero, zero),
        y: (zero, scale, zero),
        z: (zero, zero, scale),
        w: (shift, zero, zero),
    }
}

/// A sphere at the origin of radius `1` with `error`.
fn sphere(error: f32) -> Sphere {
    Sphere {
        center: (0.0, 0.0, 0.0),
        radius: 1.0,
        error,
    }
}

/// The margin of `sphere` under `model` seen from `eye`, leaning `lean`
/// toward showing.
fn leaning(model: Model, sphere: Sphere, eye: (f32, f32, f32), lean: f32) -> f32 {
    let view = LodView {
        eye,
        lod_scale: LOD_SCALE,
    };
    error_margin(model, sphere, view, largest_scale(model), lean)
}

/// The margin of `sphere` under `model` seen from `eye`, unleaning.
fn margin(model: Model, sphere: Sphere, eye: (f32, f32, f32)) -> f32 {
    leaning(model, sphere, eye, 0.0)
}

/// The test view from `(5, 0, 0)`.
fn from_five() -> LodView {
    LodView {
        eye: (5.0, 0.0, 0.0),
        lod_scale: LOD_SCALE,
    }
}

/// `value` moved by `ulps` representable `f32`s (both finite and positive).
fn nudged(value: f32, ulps: i32) -> f32 {
    f32::from_bits(value.to_bits().wrapping_add_signed(ulps))
}

/// The margin is the error in pixels over the threshold, in distance:
/// `0.01 · 100 = 1` against `5 − 1 = 4` units away.
#[test]
fn the_margin_weighs_the_error_against_the_distance() {
    let identity = uniform(1.0, 0.0);
    assert_eq!(margin(identity, sphere(0.01), (5.0, 0.0, 0.0)), 1.0 - 4.0);
    // Ten times the error at the same distance shows.
    assert_eq!(margin(identity, sphere(0.1), (5.0, 0.0, 0.0)), 10.0 - 4.0);
}

/// A uniform scale grows the error and the distance alike: the verdict
/// stays the object-space one. The translation moves the sphere.
#[test]
fn a_uniform_scale_keeps_the_verdict() {
    let moved = uniform(2.0, 10.0);
    assert_eq!(largest_scale(moved), 2.0);
    // Object space: the eye 5 from the centre; world: 10 from it.
    let world = margin(moved, sphere(0.01), (20.0, 0.0, 0.0));
    assert_eq!(world, 2.0 * (1.0 - 4.0));
}

/// A non-uniform scale takes its largest factor for the error and the
/// radius alike.
#[test]
fn a_non_uniform_scale_errs_toward_detail() {
    let squashed = Model {
        x: (1.0, 0.0, 0.0),
        y: (0.0, 3.0, 0.0),
        z: (0.0, 0.0, 0.5),
        w: (0.0, 0.0, 0.0),
    };
    assert_eq!(largest_scale(squashed), 3.0);
    // Eye 9 from the centre: distance 9 − 3 = 6, error 0.01 · 3 · 100 = 3.
    assert_eq!(margin(squashed, sphere(0.01), (9.0, 0.0, 0.0)), 3.0 - 6.0);
}

/// No error never shows, a root's parent always does, and an error seen
/// from inside its sphere shows.
#[test]
fn exact_root_and_inside_cases() {
    let identity = uniform(1.0, 0.0);
    assert!(margin(identity, sphere(0.0), (0.0, 0.0, 0.0)) < 0.0);
    assert!(margin(identity, sphere(-1.0), (1.0e6, 0.0, 0.0)) > 0.0);
    assert!(margin(identity, sphere(1.0e-6), (0.5, 0.0, 0.0)) > 0.0);
    // On the sphere: distance zero, any error shows.
    assert!(margin(identity, sphere(1.0e-6), (1.0, 0.0, 0.0)) > 0.0);
}

/// Spheres of one group: as the eye recedes, the margin falls through the
/// threshold once (the cut moves to coarser levels monotonically).
#[test]
fn the_margin_falls_as_the_eye_recedes() {
    let identity = uniform(1.0, 0.0);
    let mut previous = f32::INFINITY;
    for step in 1..64 {
        let eye = (step as f32, 0.0, 0.0);
        let now = margin(identity, sphere(0.05), eye);
        assert!(now < previous, "{step}: {now} after {previous}");
        previous = now;
    }
}

/// A cluster is drawn exactly when its own error does not show and its
/// parent's does: from 5 units, `0.01` stays under the threshold and
/// `0.1` passes it; the parent of a root always shows.
#[test]
fn a_cluster_is_drawn_between_its_own_and_its_parent_s_error() {
    let identity = uniform(1.0, 0.0);
    let view = from_five();
    let verdict = |own: f32, parent: f32| {
        let lod = LodBounds {
            own: sphere(own),
            parent: sphere(parent),
        };
        selected(identity, lod, view)
    };
    assert_eq!(verdict(0.01, 0.1), DRAWN, "the cut");
    assert_eq!(
        verdict(0.1, 0.2),
        SKIPPED,
        "too coarse: its own error shows"
    );
    assert_eq!(
        verdict(0.001, 0.01),
        SKIPPED,
        "too fine: its parent would do"
    );
    assert_eq!(verdict(0.0, ROOT_PARENT), DRAWN, "a lone leaf root");
    assert_eq!(
        verdict(0.1, ROOT_PARENT),
        SKIPPED,
        "a root whose own error shows"
    );
}

/// A group's sphere exactly on the threshold (`0.04 · 100 = 4` against
/// `5 − 1 = 4`): its siblings, which read it as their parent, and the
/// clusters it produced, which read it as their own, both draw — the
/// keep band overlaps the levels there instead of leaving the choice to
/// rounding.
#[test]
fn a_sphere_on_the_threshold_draws_both_levels() {
    let identity = uniform(1.0, 0.0);
    let view = from_five();
    let group = sphere(0.04);
    assert_eq!(margin(identity, group, view.eye), 0.0, "on the threshold");
    let sibling = LodBounds {
        own: sphere(0.001),
        parent: group,
    };
    let produced = LodBounds {
        own: group,
        parent: sphere(0.1),
    };
    assert_eq!(selected(identity, sibling, view), DRAWN, "the finer level");
    assert_eq!(
        selected(identity, produced, view),
        DRAWN,
        "the coarser level"
    );
}

/// Two evaluations of one sphere that round apart — here the eye moved by
/// up to 8 ulps between them, far from the origin where an ulp is about a
/// thousandth — never open a hole: no eye sees the sphere's error shown at
/// the produced clusters' site (own, leaning back) and not at the
/// siblings' (parent, leaning forward). Without the band they do.
#[test]
fn a_few_ulps_of_disagreement_never_open_a_hole() {
    const FAR: f32 = 1.0e4;
    const NUDGES: core::ops::RangeInclusive<i32> = -8..=8;
    let moved = uniform(1.0, FAR);
    let group = sphere(0.04);
    let holes = |lean: f32| {
        let mut holes = 0_usize;
        for step in -256..=256 {
            let eye = nudged(FAR + 5.0, step);
            for (own_at, parent_at) in NUDGES.flat_map(|a| NUDGES.map(move |b| (a, b))) {
                let own = leaning(moved, group, (nudged(eye, own_at), 0.0, 0.0), -lean);
                let parent = leaning(moved, group, (nudged(eye, parent_at), 0.0, 0.0), lean);
                holes += usize::from(own > 0.0 && parent <= 0.0);
            }
        }
        holes
    };
    assert_eq!(holes(KEEP_BAND), 0, "the band closes every hole");
    assert!(holes(0.0) > 0, "without it the rounding opens some");
}

/// A deterministic stream of `f32`s in `[0, 1)` (a 32-bit LCG).
struct Lcg(u32);

impl Lcg {
    /// The next value.
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / (1 << 24) as f32
    }

    /// The next value in `[low, high)`.
    fn within(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.next()
    }

    /// The next point in the cube of half width `half` around `center`.
    fn around(&mut self, center: (f32, f32, f32), half: f32) -> (f32, f32, f32) {
        (
            center.0 + self.within(-half, half),
            center.1 + self.within(-half, half),
            center.2 + self.within(-half, half),
        )
    }
}

/// A model rotating by `angle` about `z`, scaling the axes by `scales`,
/// then moving by `shift`.
fn placed(angle: f32, scales: (f32, f32, f32), shift: (f32, f32, f32)) -> Model {
    let (sin, cos) = angle.sin_cos();
    Model {
        x: (cos * scales.0, sin * scales.0, 0.0),
        y: (-sin * scales.1, cos * scales.1, 0.0),
        z: (0.0, 0.0, scales.2),
        w: shift,
    }
}

/// Whenever the cluster test's parent lean sees a group's error, a node
/// holding the group's sphere with at least its error is not skipped: over
/// groups at the brink of the threshold, inside nodes up to touching
/// them, under rotated, non-uniformly scaled instances near and far from
/// the origin.
#[test]
fn a_node_never_misses_a_group_the_cluster_test_draws() {
    let mut random = Lcg(7);
    let (mut shown, mut hidden) = (0_usize, 0_usize);
    for case in 0..20_000 {
        let far = if case % 2 == 0 { 0.0 } else { 1.0e4 };
        let model = placed(
            random.within(0.0, 6.0),
            (
                random.within(0.2, 3.0),
                random.within(0.2, 3.0),
                random.within(0.2, 3.0),
            ),
            random.around((far, 0.0, -far), 50.0),
        );
        let node = Sphere {
            center: random.around((0.0, 0.0, 0.0), 10.0),
            radius: random.within(0.1, 5.0),
            error: random.within(0.001, 0.1),
        };
        // A group inside the node, at most touching its surface: every
        // fourth one is the node's sphere, every third one has its error.
        let radius = node.radius * if case % 4 == 0 { 1.0 } else { random.next() };
        let reach = (node.radius - radius) / 3.0_f32.sqrt() * random.next();
        let share = if case % 3 == 0 {
            1.0
        } else {
            random.within(0.5, 1.0)
        };
        let mut group = node;
        group.center = random.around(node.center, reach);
        group.radius = radius;
        group.error *= share;
        // The eye where the group's error projects to the threshold, give
        // or take a few keep bands (or a tenth, every fifth case).
        let scale = largest_scale(model);
        let world = placed_point(model, group.center);
        let distance = (group.error * LOD_SCALE + radius) * scale;
        let spread = if case % 5 == 0 { 0.1 } else { 16.0 * KEEP_BAND };
        let eye = (
            world.0 + distance * random.within(1.0 - spread, 1.0 + spread),
            world.1,
            world.2,
        );
        let view = LodView {
            eye,
            lod_scale: LOD_SCALE,
        };
        if error_margin(model, group, view, scale, KEEP_BAND) > 0.0 {
            shown += 1;
            assert!(!node_misses(model, node, view), "case {case}");
        } else {
            hidden += 1;
        }
    }
    // The eyes straddle the threshold.
    assert!(
        shown > 1000 && hidden > 1000,
        "{shown} shown, {hidden} hidden"
    );
}

/// `model · point` with the translation.
fn placed_point(model: Model, (x, y, z): (f32, f32, f32)) -> (f32, f32, f32) {
    (
        model.x.0 * x + model.y.0 * y + model.z.0 * z + model.w.0,
        model.x.1 * x + model.y.1 * y + model.z.1 * z + model.w.1,
        model.x.2 * x + model.y.2 * y + model.z.2 * z + model.w.2,
    )
}

/// A node with a root below never misses, one without error always
/// does, and one whose error shows from afar is not skipped.
#[test]
fn nodes_with_roots_below_never_miss_and_flat_ones_always_do() {
    let identity = uniform(1.0, 0.0);
    let far = LodView {
        eye: (1.0e6, 0.0, 0.0),
        lod_scale: LOD_SCALE,
    };
    assert!(!node_misses(identity, sphere(ROOT_PARENT), far));
    assert!(node_misses(identity, sphere(0.0), from_five()));
    assert!(!node_misses(identity, sphere(0.1), from_five()));
    assert!(node_misses(identity, sphere(0.01), from_five()));
}

/// A pass's dispatch covers its entries in whole workgroups, at most
/// `row` per row, and nothing for no entries.
#[test]
fn a_walk_pass_dispatches_whole_workgroups_over_its_entries() {
    assert_eq!(walk_dispatch(0, 8), (0, 0));
    assert_eq!(walk_dispatch(1, 8), (1, 1));
    assert_eq!(walk_dispatch(64, 8), (1, 1));
    assert_eq!(walk_dispatch(65, 8), (2, 1));
    assert_eq!(walk_dispatch(64 * 8, 8), (8, 1));
    assert_eq!(walk_dispatch(64 * 8 + 1, 8), (8, 2));
    // A zero row reads as one: no division by zero on the device.
    assert_eq!(walk_dispatch(65, 0), walk_dispatch(65, 1));
    for count in [3, 640, 4_097, 100_000] {
        let (x, y) = walk_dispatch(count, 16);
        assert!(x * y * WORKGROUP >= count && x <= 16, "{count}");
        assert!((x * (y - 1)) * WORKGROUP < count, "{count}: no idle row");
    }
}

/// Ranges per test pass.
const RANGES: usize = 12;

/// Sums the [`dispatch_growth`] of consecutive ranges of `sizes` taken in
/// `order` (the ranges tile the slots from `0` as the atomic adds hand
/// them out; the order is that of the adds' arrival).
fn grown(
    sizes: &[u32; RANGES],
    order: &[usize; RANGES],
    (cap, row): (u32, u32),
) -> (u32, u32, u32) {
    let mut slots = [0; RANGES];
    for range in 1..RANGES {
        slots[range] = slots[range - 1] + sizes[range - 1];
    }
    order.iter().fold((0, 0, 0), |(x, y, z), &range| {
        let (dx, dy, dz) = dispatch_growth(slots[range], sizes[range], cap, row);
        (x + dx, y + dy, z + dz)
    })
}

/// The producers of a pass grow its dispatch record to exactly
/// `walk_dispatch` of its capped count, `z` one, whatever order their adds
/// land in — and leave it all zero for no entries.
#[test]
fn the_dispatch_growth_of_every_range_sums_to_the_pass_dispatch() {
    let sizes = [3, 0, 8, 64, 1, 1, 61, 129, 0, 5, 700, 2];
    let total: u32 = sizes.iter().sum();
    let forward = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
    let backward = [11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0];
    let shuffled = [7, 2, 10, 0, 5, 11, 3, 9, 1, 6, 4, 8];
    for (cap, row) in [(u32::MAX, 4), (total, 1), (200, 2), (64, 8), (1, 3), (0, 5)] {
        let capped = total.min(cap);
        let (x, y) = walk_dispatch(capped, row);
        let expected = (x, y, 1);
        for order in [&forward, &backward, &shuffled] {
            assert_eq!(
                grown(&sizes, order, (cap, row)),
                expected,
                "cap {cap}, row {row}"
            );
        }
    }
    assert_eq!(grown(&[0; RANGES], &shuffled, (u32::MAX, 4)), (0, 0, 0));
    // A range inside the workgroups opened before it adds nothing.
    assert_eq!(dispatch_growth(10, 5, u32::MAX, 4), (0, 0, 0));
    assert_eq!(dispatch_growth(60, 5, u32::MAX, 4), (1, 0, 0));
}
