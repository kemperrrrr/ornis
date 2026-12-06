//! #337 F11: property test of the incremental rebalancing (F2). Random
//! long edit series — teleports, jitters, and multi-slot dirty syncs over
//! scenes of different sizes — must keep the tree valid, answer frustum
//! queries exactly like a linear scan, never fall back to a rebuild, and
//! stay within a fixed quality threshold of a fresh bulk build:
//! SAH cost at most [`SAH_BOUND`] times and depth at most twice plus
//! [`DEPTH_SLACK`].
//!
//! The case count follows `PROPTEST_CASES` (default [`DEFAULT_CASES`]); the
//! nightly workflow raises it for the long run.

use glam::Vec3;
use ornis_render::camera::Frustum;
use ornis_render::{CullBvh, CullBvhError, CullSyncMode};
use proptest::prelude::*;

/// Cases per run without `PROPTEST_CASES`.
const DEFAULT_CASES: u32 = 12;
/// SAH threshold against a fresh bulk build of the same spheres. Looser
/// than the 1.25 of the deterministic churn test: arbitrary series include
/// clustered teleports the greedy insertion handles worst.
const SAH_BOUND: f32 = 1.6;
/// Extra depth levels allowed on top of twice the bulk depth.
const DEPTH_SLACK: usize = 2;
/// Edits between two quality checks.
const CHECK_EVERY: usize = 100;

/// Case count: `PROPTEST_CASES` when set, else [`DEFAULT_CASES`].
fn cases() -> u32 {
    std::env::var("PROPTEST_CASES")
        .ok()
        .and_then(|cases| cases.parse().ok())
        .unwrap_or(DEFAULT_CASES)
}

/// One edit of the series.
#[derive(Debug, Clone)]
enum Edit {
    /// Moves `slot` to a new centre and radius anywhere in the scene.
    Teleport(usize, [f32; 3], f32),
    /// Nudges `slot` by a small offset (usually inside its fat box).
    Jitter(usize, [f32; 3]),
    /// Shifts several slots at once through one dirty sync.
    Batch(Vec<usize>, [f32; 3]),
}

fn edit_strategy() -> impl Strategy<Value = Edit> {
    prop_oneof![
        4 => (any::<usize>(), prop::array::uniform3(-80.0_f32..80.0), 0.05_f32..4.0)
            .prop_map(|(slot, at, radius)| Edit::Teleport(slot, at, radius)),
        3 => (any::<usize>(), prop::array::uniform3(-0.4_f32..0.4))
            .prop_map(|(slot, delta)| Edit::Jitter(slot, delta)),
        1 => (
            prop::collection::vec(any::<usize>(), 1..12),
            prop::array::uniform3(-20.0_f32..20.0)
        )
            .prop_map(|(slots, delta)| Edit::Batch(slots, delta)),
    ]
}

/// Applies `edit` to `spheres` and returns the ascending dirty slots.
fn apply(spheres: &mut [(Vec3, f32)], edit: &Edit) -> Vec<u32> {
    let len = spheres.len();
    let mut dirty: Vec<u32> = match edit {
        Edit::Teleport(slot, at, radius) => {
            spheres[slot % len] = (Vec3::from_array(*at), *radius);
            vec![(slot % len) as u32]
        }
        Edit::Jitter(slot, delta) => {
            spheres[slot % len].0 += Vec3::from_array(*delta);
            vec![(slot % len) as u32]
        }
        Edit::Batch(slots, _) => slots.iter().map(|slot| (slot % len) as u32).collect(),
    };
    dirty.sort_unstable();
    dirty.dedup();
    if let Edit::Batch(_, delta) = edit {
        for &slot in &dirty {
            spheres[slot as usize].0 += Vec3::from_array(*delta);
        }
    }
    dirty
}

/// Ascending slots a linear scan keeps in `frustum`.
fn linear(spheres: &[(Vec3, f32)], frustum: &Frustum) -> Vec<u32> {
    (0..spheres.len())
        .filter(|&slot| frustum.sphere_visible(spheres[slot].0, spheres[slot].1))
        .map(|slot| slot as u32)
        .collect()
}

/// A camera frustum over the middle of the scene.
fn camera(yaw: f32) -> Frustum {
    let eye = Vec3::new(yaw.sin() * 90.0, 25.0, yaw.cos() * 90.0);
    let view = glam::camera::rh::view::look_at_mat4(eye, Vec3::ZERO, Vec3::Y);
    let proj = glam::camera::rh::proj::directx::perspective(1.0, 16.0 / 9.0, 0.1, 400.0);
    Frustum::from_view_proj(&(proj * view))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(cases()))]

    #[test]
    fn long_edit_series_stay_valid_exact_and_near_bulk_quality(
        initial in prop::collection::vec(
            (prop::array::uniform3(-80.0_f32..80.0), 0.05_f32..4.0),
            64..512
        ),
        edits in prop::collection::vec(edit_strategy(), 300..900),
        yaw in -std::f32::consts::PI..std::f32::consts::PI,
    ) {
        let mut spheres: Vec<(Vec3, f32)> =
            initial.iter().map(|&(at, radius)| (Vec3::from_array(at), radius)).collect();
        let mut bvh = CullBvh::from_spheres(&spheres);
        let frustum = camera(yaw);
        for (index, edit) in edits.iter().enumerate() {
            let dirty = apply(&mut spheres, edit);
            let stats = bvh.sync_spheres_changed(&spheres, &dirty);
            prop_assert_eq!(stats.mode, CullSyncMode::Incremental, "edit {}", index);
            let last = index + 1 == edits.len();
            if index % CHECK_EVERY != CHECK_EVERY - 1 && !last {
                continue;
            }
            let shape = bvh.validate().map_err(|error: CullBvhError| {
                TestCaseError::fail(format!("edit {index}: {error:?}"))
            })?;
            prop_assert_eq!(bvh.query_frustum(&frustum), linear(&spheres, &frustum));
            let bulk = CullBvh::from_spheres(&spheres).validate().expect("bulk tree validates");
            prop_assert!(
                shape.sah_cost <= SAH_BOUND * bulk.sah_cost,
                "edit {}: {:?} vs {:?}", index, shape, bulk
            );
            prop_assert!(
                shape.depth <= 2 * bulk.depth + DEPTH_SLACK,
                "edit {}: {:?} vs {:?}", index, shape, bulk
            );
        }
    }
}
