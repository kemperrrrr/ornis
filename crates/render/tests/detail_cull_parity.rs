//! Headless GPU pixel gates for the distance and screen-size culling of
//! the camera view (#233, [`Renderer3D::set_detail_culling`]).
//!
//! * Thresholds that reject nothing, and the default
//!   [`DetailCulling::OFF`], render bit-identical pixels to the unculled
//!   frame.
//! * Thresholds that reject the far and the tiny spheres render
//!   bit-identical pixels to an unculled frame of the scene without those
//!   spheres, in every CPU culling mode, and report them in
//!   [`FrameCullStats::detail_culled`].
//!
//! * The opt-in GPU compaction (`set_indirect_draw`) with the same
//!   thresholds renders the same pixels.
//!
//! `render_scene` runs the hybrid chain, so the gates also pin that the
//! forward pass draws the g-buffer's camera list (or, on the indirect
//! path, the compacted indices): drawing every instance there brought the
//! dropped spheres back over the empty g-buffer depth.
//!
//! The lights cast no shadows here: a sphere dropped from the camera keeps
//! casting its shadow, which the scene without it would not.

#[allow(dead_code)]
mod common;

use common::cull_scene::{
    EYE, FRAME_H, FRAME_W, TARGET, frame_spec, gray_material, make_instance, render_batch,
};
use glam::Vec3;
use ornis_assets::scene::{LightDesc, ShadowCast};
use ornis_core::units::{Meters, UnitVec3};
use ornis_render::{
    DetailCulling, FrameCullStats, FrameCulling, InstanceData, Renderer3D, SINGLE_SAMPLE_COUNT,
    create_sphere,
};

/// Vertical field of view of `common::cull_scene::camera_vp`.
const FOV_Y_DEGREES: f32 = 55.0;
/// Draw distance of the culling arm: the far spheres sit 70–90 m out.
const MAX_DISTANCE: f32 = 50.0;
/// Minimum screen size of the culling arm: about `1.92 · r / 0.01 = 192 · r`
/// metres of reach at the 55° field of view, so a 0.02 m sphere leaves
/// past 3.8 m and the near spheres (about 9 m out, `r ≥ 0.6`) stay.
const MIN_SCREEN_SIZE: f32 = 0.01;

/// Which spheres a frame holds.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Spheres {
    /// The near spheres only.
    Near,
    /// The near, far, and tiny spheres.
    All,
}

/// The point `depth` metres down the view axis that projects to
/// `(ndc_x, ndc_y)`.
fn on_screen(ndc_x: f32, ndc_y: f32, depth: f32) -> Vec3 {
    let eye = Vec3::from_array(EYE);
    let axis = (Vec3::from_array(TARGET) - eye).normalize();
    let right = axis.cross(Vec3::Y).normalize();
    let up = right.cross(axis);
    let half_height = depth * (FOV_Y_DEGREES / 2.0).to_radians().tan();
    let half_width = half_height * FRAME_W as f32 / FRAME_H as f32;
    eye + axis * depth + right * (ndc_x * half_width) + up * (ndc_y * half_height)
}

/// The near spheres (inside `|ndc y| < 0.35`), then for [`Spheres::All`]
/// large spheres 70–90 m out across the top of the frame and small ones
/// 10–14 m out across the bottom, clear of the near spheres.
fn scene(spheres: Spheres) -> Vec<InstanceData> {
    let mut instances = vec![
        make_instance(Vec3::ZERO, 1.5),
        make_instance(Vec3::new(2.5, 0.5, -1.0), 1.0),
        make_instance(Vec3::new(-2.0, 0.6, 1.5), 0.6),
    ];
    if spheres == Spheres::All {
        let columns = [-0.6_f32, 0.0, 0.6];
        for (ndc_x, depth) in columns.into_iter().zip([70.0, 80.0, 90.0]) {
            instances.push(make_instance(on_screen(ndc_x, 0.65, depth), 3.0));
        }
        for (ndc_x, depth) in columns.into_iter().zip([10.0, 12.0, 14.0]) {
            instances.push(make_instance(on_screen(ndc_x, -0.65, depth), 0.02));
        }
    }
    instances
}

/// Spheres [`Spheres::All`] adds to [`Spheres::Near`].
fn extra_spheres() -> usize {
    scene(Spheres::All).len() - scene(Spheres::Near).len()
}

/// An unshadowed key light and an unshadowed point fill.
fn lights() -> [LightDesc; 2] {
    let unit = |v: Vec3| UnitVec3::normalize(v).expect("non-zero axis");
    [
        LightDesc::Directional {
            direction: unit(Vec3::new(0.42, 0.84, 0.3)),
            intensity: 1.2,
            color: [1.0, 1.0, 1.0],
            shadow: ShadowCast::Disabled,
        },
        LightDesc::Point {
            position: Vec3::new(1.5, 3.0, 2.5),
            intensity: 40.0,
            color: [0.8, 0.9, 1.0],
            range: Meters::new(15.0),
            shadow: ShadowCast::Disabled,
        },
    ]
}

/// Renders `spheres` once under `mode` and `detail`.
fn render(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    (mode, detail): (FrameCulling, DetailCulling),
    spheres: Spheres,
) -> (Vec<u8>, FrameCullStats) {
    let mesh = create_sphere(device, 1.0, 24, 16);
    let renderer = Renderer3D::new(device, &frame_spec().surface_config(), SINGLE_SAMPLE_COUNT);
    renderer.upload_materials(device, queue, &[gray_material()]);
    renderer.set_detail_culling(detail);
    renderer.set_frame_culling(mode);
    assert_eq!(renderer.detail_culling(), detail);
    let pixels = render_batch(
        device,
        queue,
        &renderer,
        (&scene(spheres), &mesh, &lights()),
    );
    (pixels, renderer.frame_cull_stats())
}

fn culling() -> DetailCulling {
    DetailCulling {
        max_distance: MAX_DISTANCE,
        min_screen_size: MIN_SCREEN_SIZE,
    }
}

#[test]
fn gpu_parity_detail_culling_that_rejects_nothing_renders_bit_identical_pixels() {
    let Some((_, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let off = (FrameCulling::Off, DetailCulling::OFF);
    let (unculled, _) = render(&device, &queue, off, Spheres::All);
    let lenient = DetailCulling {
        max_distance: 1.0e3,
        min_screen_size: 1.0e-5,
    };
    for detail in [DetailCulling::OFF, lenient] {
        let (culled, stats) = render(&device, &queue, (FrameCulling::Auto, detail), Spheres::All);
        assert_eq!(stats.detail_culled, 0, "{detail:?}: {stats:?}");
        assert!(culled == unculled, "{detail:?}: pixels differ");
    }
}

#[test]
fn gpu_parity_detail_culling_renders_the_scene_without_the_far_and_tiny_spheres() {
    let Some((_, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let off = (FrameCulling::Off, DetailCulling::OFF);
    let (everything, _) = render(&device, &queue, off, Spheres::All);
    let (near_only, _) = render(&device, &queue, off, Spheres::Near);
    assert!(
        everything != near_only,
        "premise: the far spheres reach pixels"
    );
    for mode in [FrameCulling::Linear, FrameCulling::Auto, FrameCulling::Bvh] {
        let (culled, stats) = render(&device, &queue, (mode, culling()), Spheres::All);
        assert_eq!(stats.detail_culled, extra_spheres(), "{mode:?}: {stats:?}");
        assert!(culled == near_only, "{mode:?}: pixels differ");
    }
    let (unculled, stats) = render(
        &device,
        &queue,
        (FrameCulling::Off, culling()),
        Spheres::All,
    );
    assert_eq!(stats, FrameCullStats::default(), "off mode lists nothing");
    assert!(unculled == everything, "off mode draws every instance");
}

/// Needs the test-util indirect staging hook; the GPU stage builds with it.
#[cfg(feature = "test-util")]
#[test]
fn gpu_parity_detail_compaction_renders_the_scene_without_the_far_and_tiny_spheres() {
    let Some((_, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let off = (FrameCulling::Off, DetailCulling::OFF);
    let (near_only, _) = render(&device, &queue, off, Spheres::Near);
    let mesh = create_sphere(&device, 1.0, 24, 16);
    let renderer = Renderer3D::new(&device, &frame_spec().surface_config(), SINGLE_SAMPLE_COUNT);
    renderer.upload_materials(&device, &queue, &[gray_material()]);
    renderer.set_detail_culling(culling());
    renderer.set_indirect_draw(true);
    let instances = scene(Spheres::All);
    renderer.upload_instances(&device, &queue, &instances);
    let dirty: Vec<u32> = (0..instances.len() as u32).collect();
    let indirect = (dirty.as_slice(), mesh.num_indices);
    let armed = renderer.profile_prepare_indirect(
        &device,
        &queue,
        common::cull_scene::camera_vp(),
        indirect,
    );
    assert!(armed, "the compaction is armed");
    let pixels = render_batch(&device, &queue, &renderer, (&instances, &mesh, &lights()));
    assert!(
        pixels == near_only,
        "the g-buffer and the forward pass drop the same spheres"
    );
}
