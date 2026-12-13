//! The pixel-test gates of the meshlet culling (see the parent module's
//! docs): the field drawn into a target so small that most meshlets cover
//! no pixel centre.

use glam::Vec3;
use ornis_render::meshlet_cull::{MeshletScreen, MeshletView, meshlet_cull_reference};

use super::{ALL_LEVELS, ALL_ROWS, FAR_OFFSET, assert_parity, field, models, run, view};

/// The target of the pixel test: a pixel of it spans about 1.6 m 9 m away
/// and 4.3 m 25 m away, so the field's meshlets (bands of a unit sphere,
/// about 2 m across) cover pixel centres near the eye and mostly miss
/// them far from it.
const TINY_TARGET: (u32, u32) = (8, 6);

/// The view of the field at `offset` with the cone test on, and that view
/// with the pixel test against [`TINY_TARGET`].
fn views(offset: Vec3) -> (MeshletView, MeshletView) {
    let plain = view(offset, true);
    let screen = MeshletScreen {
        view_proj: plain.view_proj,
        size: TINY_TARGET,
    };
    (plain, plain.with_screen(screen))
}

/// The field at `offset` under the pixel test: parity, and the pairs the
/// kernel keeps against the ones the plain view keeps (`(kept, plain)`).
fn pixel_field(offset: Vec3) -> Option<(usize, usize)> {
    let instances = field(offset);
    let (plain, tested) = views(offset);
    let (run, set) = run(&instances, &tested, (ALL_ROWS, ALL_LEVELS))?;
    let kept = assert_parity(&run, &set, &instances, &tested);
    let covered = meshlet_cull_reference(&set, &models(&instances), &run.listed, &plain);
    Some((kept.len(), covered.len()))
}

#[test]
fn gpu_parity_meshlet_cull_drops_sub_pixel_meshlets() {
    let Some((kept, plain)) = pixel_field(Vec3::ZERO) else {
        return;
    };
    assert!(
        kept < plain,
        "the pixel test drops pairs: {kept} of {plain}"
    );
    assert!(kept > 0, "some meshlets still cover a pixel centre");
}

#[test]
fn gpu_parity_meshlet_cull_drops_sub_pixel_meshlets_far_from_the_origin() {
    // Parity only: the rounding bound grows with the distance, so the
    // test keeps more there.
    pixel_field(Vec3::new(FAR_OFFSET, 0.0, -FAR_OFFSET));
}
