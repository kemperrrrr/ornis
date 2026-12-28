//! Pixel gate for the immediate-mode debug draw overlay (#163): a line
//! through the screen center draws the expected pixels, the depth-tested
//! half is hidden behind the opaque scene while the over-everything half
//! stays visible, and a disabled queue leaves the frame bit-for-bit
//! unchanged. Runs headless — on CI via lavapipe, locally on any adapter;
//! skipped when no adapter is found.

#[allow(dead_code)]
use super::common;

use glam::Vec3;
use ornis_render::{DebugDepth, DebugDraw, DebugLifetime, DebugStyle};

/// Opaque red, written straight into the target by the debug fragment.
const RED: [f32; 4] = [1.0, 0.0, 0.0, 1.0];
/// The line spans the screen horizontally at the center row.
const LEFT: Vec3 = Vec3::new(-1.0, 0.0, 0.0);
/// Mirror point of [`LEFT`].
const RIGHT: Vec3 = Vec3::new(1.0, 0.0, 0.0);
/// Depth of a line between the camera (z = 3) and the cube (front z = 1).
const FRONT: f32 = 2.0;
/// Depth of a line behind the cube (back z = -1).
const BEHIND: f32 = -2.0;

/// One frame of the shared lit scene with `mesh`.
fn render(scene: &common::HeadlessScene, mesh: &ornis_render::Mesh) -> Vec<u8> {
    common::render_frame_pixels(scene, |plan, context| {
        plan.render(context, &scene.renderer, mesh, 1);
    })
}

/// A one-frame style with `depth`.
fn style(depth: DebugDepth) -> DebugStyle {
    DebugStyle::new(RED)
        .with_lifetime(DebugLifetime::Frame)
        .with_depth(depth)
}

/// Whether a red debug pixel covers the screen center (a small
/// neighbourhood, since a one-pixel line may land on either side of the
/// exact center row).
fn center_is_red(pixels: &[u8]) -> bool {
    let size = common::SIZE as usize;
    let center = size / 2;
    (center - 1..=center + 1).any(|y| {
        (center - 1..=center + 1).any(|x| {
            let pixel = &pixels[(y * size + x) * 4..(y * size + x) * 4 + 4];
            pixel[0] > 200 && pixel[1] < 60 && pixel[2] < 60
        })
    })
}

#[test]
fn debug_lines_respect_depth_and_disabled_frames_are_unchanged() {
    let Some(scene) = common::HeadlessScene::new() else {
        return;
    };
    let draw = DebugDraw::new();
    // The built-ins would draw the frustum/AABBs of the scene; this gate
    // samples the center, so keep only the lines it queues.
    draw.set_camera_frustum(false);
    draw.set_csm_cascades(false);
    draw.set_cull_aabbs(false);
    scene.renderer.set_debug_draw(draw.clone());
    // A cube, not the shared sphere: its front face is the opaque depth the
    // tested line has to lose against.
    let cube = ornis_render::create_box(&scene.device, [2.0; 3]);

    let baseline = render(&scene, &cube);
    assert!(
        !center_is_red(&baseline),
        "the lit scene has no red debug line"
    );

    // Enabled but empty: no pass is recorded, the frame stays identical.
    draw.set_enabled(true);
    assert_eq!(
        render(&scene, &cube),
        baseline,
        "an empty queue draws nothing"
    );

    // In front of the cube: the depth test passes.
    draw.line(
        LEFT.with_z(FRONT),
        RIGHT.with_z(FRONT),
        style(DebugDepth::Tested),
    );
    assert!(
        center_is_red(&render(&scene, &cube)),
        "a line in front draws through the depth test"
    );

    // Behind the cube: the depth test hides it, the overlay does not.
    draw.clear();
    draw.line(
        LEFT.with_z(BEHIND),
        RIGHT.with_z(BEHIND),
        style(DebugDepth::Tested),
    );
    assert!(
        !center_is_red(&render(&scene, &cube)),
        "the depth test hides a line behind the cube"
    );
    draw.clear();
    draw.line(
        LEFT.with_z(BEHIND),
        RIGHT.with_z(BEHIND),
        style(DebugDepth::Always),
    );
    assert!(
        center_is_red(&render(&scene, &cube)),
        "the over-everything half ignores depth"
    );

    // Disabling clears the queue and restores the exact baseline frame.
    draw.set_enabled(false);
    assert_eq!(
        render(&scene, &cube),
        baseline,
        "disabling restores the frame"
    );
}
