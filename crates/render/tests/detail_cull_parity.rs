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
//! The lights cast no shadows here: a sphere dropped from the camera keeps
//! casting its shadow, which the scene without it would not.

#[allow(dead_code)]
mod common;

use common::cull_scene::{EYE, TARGET, frame_spec, gray_material, make_instance, render_batch};
use glam::Vec3;
use ornis_assets::scene::{LightDesc, ShadowCast};
use ornis_core::units::{Meters, UnitVec3};
use ornis_render::{
    DetailCulling, FrameCullStats, FrameCulling, InstanceData, Renderer3D, SINGLE_SAMPLE_COUNT,
    create_sphere,
};

/// Draw distance of the culling arm: the far spheres sit 70–90 m out.
const MAX_DISTANCE: f32 = 50.0;
/// Minimum screen size of the culling arm: about `1.92 · r / 0.01 = 192 · r`
/// metres of reach at the 55° field of view, so a 0.02 m sphere leaves
/// past 3.8 m and the near spheres (9 m, `r ≥ 0.6`) stay.
const MIN_SCREEN_SIZE: f32 = 0.01;

/// Which spheres a frame holds.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Spheres {
    /// The near spheres only.
    Near,
    /// The near, far, and tiny spheres.
    All,
}

/// The near spheres, then (for [`Spheres::All`]) large spheres 70–90 m
/// down the view axis and small ones 10–14 m out, all inside the frustum.
fn scene(spheres: Spheres) -> Vec<InstanceData> {
    let mut instances = vec![
        make_instance(Vec3::ZERO, 1.5),
        make_instance(Vec3::new(2.5, 0.5, -1.0), 1.0),
        make_instance(Vec3::new(-2.0, 0.6, 1.5), 0.6),
    ];
    if spheres == Spheres::All {
        let eye = Vec3::from_array(EYE);
        let axis = (Vec3::from_array(TARGET) - eye).normalize();
        for (index, depth) in [70.0_f32, 80.0, 90.0].into_iter().enumerate() {
            let side = Vec3::X * (index as f32 * 6.0 - 6.0);
            instances.push(make_instance(eye + axis * depth + side, 3.0));
        }
        for (index, depth) in [10.0_f32, 12.0, 14.0].into_iter().enumerate() {
            let side = Vec3::new(index as f32 * 0.8 - 0.8, 0.9, 0.0);
            instances.push(make_instance(eye + axis * depth + side, 0.02));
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
