//! Distance and screen-size culling (#233) of the GPU compaction: the
//! uniform packing and CPU/GPU parity of the kept set.

use glam::Vec3;

use super::*;

/// Draw distance of the parity scene: the `r = 1` spheres up to 50 m stay,
/// those from 70 m leave.
const MAX_DISTANCE: f32 = 60.0;
/// Minimum screen size of the parity scene: about `86.6 · r` metres of
/// reach (`1 / tan 30° / 0.02`), so the `r = 0.05` spheres stay up to 3 m
/// and the `r = 0.3` spheres up to 22 m.
const MIN_SCREEN_SIZE: f32 = 0.02;
/// Eye distances of the parity spheres, each well clear of a threshold.
const DEPTHS: [f32; 9] = [3.0, 8.0, 15.0, 22.0, 30.0, 40.0, 50.0, 70.0, 90.0];
/// Radii of the parity spheres.
const RADII: [f32; 3] = [0.05, 0.3, 1.0];

fn thresholds() -> DetailCulling {
    DetailCulling {
        max_distance: MAX_DISTANCE,
        min_screen_size: MIN_SCREEN_SIZE,
    }
}

/// Spheres of every radius at every depth of [`DEPTHS`] along a ray inside
/// the view (each radius nudged sideways so no two share a translation),
/// then a row outside the frustum.
fn detail_scene() -> (Vec<InstanceData>, Mat4) {
    let view = perspective_view();
    let (view_proj, _) = crate::camera::camera_view_projection(&view, (160, 90));
    let ray = (Vec3::new(0.5, 0.0, 0.0) - view.eye).normalize();
    let mut instances = Vec::new();
    for (lane, radius) in RADII.into_iter().enumerate() {
        for depth in DEPTHS {
            let at = view.eye + ray * depth + Vec3::X * (lane as f32 * 1e-3);
            instances.push(InstanceData {
                model_matrix: Mat4::from_scale_rotation_translation(
                    Vec3::splat(radius),
                    glam::Quat::IDENTITY,
                    at,
                ),
                normal_matrix: Mat4::IDENTITY,
                material_index: MaterialIdx::from_raw(0),
            });
        }
    }
    instances.extend((0..4).map(|index| test_instance(100.0 + index as f32)));
    (instances, view_proj)
}

#[test]
fn detail_params_pack_the_eye_and_both_limits_after_the_frustum_block() {
    assert_eq!(std::mem::offset_of!(CullParams, eye), 112);
    assert_eq!(std::mem::offset_of!(CullParams, detail), 128);
    let (_, view_proj) = detail_scene();
    let off = cull_params(&view_proj, 7);
    assert_eq!((off.eye, off.detail), ([0.0; 4], [0.0; 4]));
    let packed = cull_params_with_detail(&view_proj, 7, thresholds());
    let view = DetailView::of(thresholds(), &view_proj).expect("perspective");
    assert_eq!(packed.count, 7);
    assert_eq!(packed.planes, off.planes);
    assert_eq!(packed.eye, view.eye().extend(0.0).to_array());
    assert_eq!(packed.detail, [MAX_DISTANCE, view.size_scale(), 0.0, 0.0]);
    assert!(view.eye().distance(perspective_view().eye) < 1e-4);
}

#[test]
fn cpu_reference_drops_the_far_and_the_small_spheres() {
    let (instances, view_proj) = detail_scene();
    let frustum = compact_visible_indices(&instances, &view_proj);
    let kept = compact_visible_indices_with_detail(&instances, &view_proj, thresholds());
    assert_eq!(
        frustum.len(),
        RADII.len() * DEPTHS.len(),
        "the row outside leaves"
    );
    // r = 0.05: 3 m; r = 0.3: 3–22 m; r = 1: 3–50 m.
    assert_eq!(kept, vec![0, 9, 10, 11, 12, 18, 19, 20, 21, 22, 23, 24]);
    let off = compact_visible_indices_with_detail(&instances, &view_proj, DetailCulling::OFF);
    assert_eq!(off, frustum);
}

#[test]
fn gpu_parity_detail_compaction_matches_the_cpu_reference_with_and_without_thresholds() {
    let Some((device, queue)) = try_device() else {
        return;
    };
    let (instances, view_proj) = detail_scene();
    let culler = Culler::try_new(&device, instances.len() as u32).expect("capacity above zero");
    for detail in [thresholds(), DetailCulling::OFF, thresholds()] {
        culler.set_detail_culling(detail);
        let expected: Vec<[f32; 4]> =
            compact_visible_indices_with_detail(&instances, &view_proj, detail)
                .iter()
                .map(|&index| instances[index as usize].model_matrix.w_axis.to_array())
                .collect();
        cull_test_compact(&device, &queue, &culler, &view_proj, &instances);
        let args = read_args(&culler, &device, &queue);
        assert_eq!(args.instance_count, expected.len() as u32, "{detail:?}");
        assert_visible_indices_match(&device, &queue, &culler, &instances, &expected);
    }
}
