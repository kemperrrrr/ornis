//! GPU gate for area lights (#304): a rectangle and a disk must shade the
//! same sphere differently from a point light at the same centre (the emitter
//! has size, so the highlight softens), and must match it bit for bit at zero
//! size (a zero-size emitter is a point).
//!
//! Headless: lavapipe on CI, any adapter locally; skipped when no adapter is
//! found (`ORNIS_REQUIRE_GPU=1` turns the skip into a failure).

// The harness is shared across the gate binaries; this gate uses only the
// device, the frame driver and the pixel comparator.
#[allow(dead_code)]
use super::common;

use common::HeadlessScene;
use common::with_headless_scene;
use ornis_assets::scene::LightDesc;
use ornis_assets::scene::ShadowCast;
use ornis_core::units::LinearRgb;
use ornis_core::units::Meters;
use ornis_core::units::UnitVec3;

/// Common intensity of every probe light (the same for all kinds, so only
/// the shape can change the image).
const INTENSITY: f32 = 6.0;
/// Range wide enough to cover the sphere from the probe position.
const RANGE: f32 = 10.0;
/// Probe centre, off the sphere axis so the emitter is seen obliquely.
const CENTER: [f32; 3] = [1.2, 1.0, 1.8];
/// Half width / disk radius of the sized probe (large enough that the
/// described sphere spans a visible solid angle).
const SIZE: f32 = 0.8;
/// Rectangle half height: a non-square panel.
const HALF_HEIGHT: f32 = 0.4;
/// Dim ambient so the light term dominates.
const AMBIENT: [f32; 3] = [0.02, 0.02, 0.02];

fn point() -> LightDesc {
    LightDesc::Point {
        position: glam::Vec3::from_array(CENTER),
        intensity: INTENSITY,
        color: LinearRgb::WHITE.as_array(),
        range: Meters::new(RANGE),
        shadow: ShadowCast::Disabled,
    }
}

fn rectangle(half_width: f32, half_height: f32) -> LightDesc {
    LightDesc::Rectangle {
        position: glam::Vec3::from_array(CENTER),
        u_axis: UnitVec3::X,
        v_axis: UnitVec3::Z,
        half_width: Meters::new(half_width),
        half_height: Meters::new(half_height),
        intensity: INTENSITY,
        color: LinearRgb::WHITE.as_array(),
        range: Meters::new(RANGE),
        shadow: ShadowCast::Disabled,
    }
}

fn disk(radius: f32) -> LightDesc {
    LightDesc::Disk {
        position: glam::Vec3::from_array(CENTER),
        normal: UnitVec3::Y,
        radius: Meters::new(radius),
        intensity: INTENSITY,
        color: LinearRgb::WHITE.as_array(),
        range: Meters::new(RANGE),
        shadow: ShadowCast::Disabled,
    }
}

/// One frame with exactly `lights` in the uniform window.
fn render(scene: &HeadlessScene, lights: &[LightDesc]) -> Vec<u8> {
    common::render_frame_pixels(scene, |plan, context| {
        scene.renderer.set_lights(context.queue, AMBIENT, lights);
        plan.render(context, &scene.renderer, &scene.mesh, 1);
    })
}

#[test]
fn area_light_size_softens_the_highlight_and_zero_size_is_a_point() {
    with_headless_scene(|scene| {
        let point_px = render(scene, &[point()]);

        // Zero extents: the record shades exactly like the point light.
        assert_eq!(
            render(scene, &[rectangle(0.0, 0.0)]),
            point_px,
            "a zero-size rectangle must be bit-identical to a point light"
        );
        assert_eq!(
            render(scene, &[disk(0.0)]),
            point_px,
            "a zero-radius disk must be bit-identical to a point light"
        );

        // Sized emitters: the closest-point direction and the widened
        // specular lobe change the highlight.
        for (name, light) in [
            ("rectangle", rectangle(SIZE, HALF_HEIGHT)),
            ("disk", disk(SIZE)),
        ] {
            let sized = render(scene, &[light]);
            assert!(
                common::parity::mismatched_pixels(&point_px, &sized) > 0,
                "{name}: a sized area light must differ from the point at its centre"
            );
        }
    });
}
