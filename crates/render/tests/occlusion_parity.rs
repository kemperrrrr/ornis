//! Headless GPU pixel gates for the two-phase Hi-Z occlusion culling of
//! the indirect batch (#233, [`Renderer3D::set_occlusion_culling`]).
//!
//! Two renderers run the same frames over the GPU compaction
//! (`set_indirect_draw`), one with occlusion culling on, and every frame
//! must render bit-identical pixels:
//!
//! 1. The first frame has no previous pyramid: every candidate is drawn
//!    early and nothing is culled.
//! 2. The second frame's previous pyramid hides the spheres behind the
//!    near occluder; the second phase confirms them against this frame's
//!    early depth and culls them.
//! 3. The third frame moves the occluder aside. The stale pyramid still
//!    defers the spheres, and the second phase must bring them back as
//!    the late list: a first-phase guess never drops an instance.
//!
//! `render_scene` runs the hybrid chain, so the gates also pin that the
//! forward pass draws the early and the late list (drawing the culler's
//! whole list there would be invisible here, the culled spheres failing
//! the depth test; dropping the late list would not). The lights cast no
//! shadows, which take every caster on the CPU path.

#![cfg(feature = "test-util")]

#[allow(dead_code)]
mod common;

use common::cull_scene::{camera_vp, frame_spec, gray_material, make_instance, on_screen};
use glam::Vec3;
use ornis_assets::scene::{LightDesc, ShadowCast};
use ornis_core::units::UnitVec3;
use ornis_render::{
    InstanceData, Mesh, OcclusionCounts, Renderer3D, SINGLE_SAMPLE_COUNT, create_sphere,
};

/// Spheres hidden behind the occluder in [`Occluder::InFront`].
const HIDDEN: u32 = 3;
/// Spheres beside the occluder, visible in every frame.
const BESIDE: u32 = 2;

/// Where the near occluder stands.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Occluder {
    /// On the view axis, 5 m out, hiding the far spheres.
    InFront,
    /// Low in the bottom-left corner, hiding nothing.
    Aside,
}

/// The occluder, the spheres beside it, then the [`HIDDEN`] small spheres
/// 20 m out on the view axis.
fn scene(occluder: Occluder) -> Vec<InstanceData> {
    let near = match occluder {
        Occluder::InFront => on_screen(0.0, 0.0, 5.0),
        Occluder::Aside => on_screen(-0.85, -0.8, 12.0),
    };
    let mut instances = vec![
        make_instance(near, 1.5),
        make_instance(on_screen(-0.8, 0.5, 10.0), 0.8),
        make_instance(on_screen(0.8, 0.5, 10.0), 0.8),
    ];
    for offset in [-1.0_f32, 0.0, 1.0] {
        let far = on_screen(0.0, 0.0, 20.0) + Vec3::new(offset, offset * 0.5, 0.0);
        instances.push(make_instance(far, 0.3));
    }
    instances
}

/// An unshadowed key light.
fn lights() -> [LightDesc; 1] {
    [LightDesc::Directional {
        direction: UnitVec3::normalize(Vec3::new(0.42, 0.84, 0.3)).expect("non-zero axis"),
        intensity: 1.2,
        color: [1.0, 1.0, 1.0],
        shadow: ShadowCast::Disabled,
    }]
}

/// A renderer on the GPU compaction, with occlusion culling per `occlusion`.
fn renderer(device: &wgpu::Device, queue: &wgpu::Queue, occlusion: bool) -> Renderer3D {
    let renderer = Renderer3D::new(device, &frame_spec().surface_config(), SINGLE_SAMPLE_COUNT);
    renderer.upload_materials(device, queue, &[gray_material()]);
    renderer.set_indirect_draw(true);
    renderer.set_occlusion_culling(occlusion);
    assert_eq!(renderer.occlusion_culling(), occlusion);
    renderer
}

/// Stages and renders one frame of `occluder`'s scene; returns the pixels.
fn frame(
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    renderer: &Renderer3D,
    mesh: &Mesh,
    occluder: Occluder,
) -> Vec<u8> {
    let instances = scene(occluder);
    renderer.upload_instances(device, queue, &instances);
    let dirty: Vec<u32> = (0..instances.len() as u32).collect();
    let indirect = (dirty.as_slice(), mesh.num_indices);
    let armed = renderer.profile_prepare_indirect(device, queue, camera_vp(), indirect);
    assert!(armed, "the compaction is armed");
    common::cull_scene::render_batch(device, queue, renderer, (&instances, mesh, &lights()))
}

/// The expected counts of a frame whose first phase draws `early` and
/// defers `deferred`, of which the second phase keeps `late`.
fn counts(early: u32, deferred: u32, late: u32) -> OcclusionCounts {
    OcclusionCounts {
        early,
        deferred,
        late,
        culled: deferred - late,
    }
}

#[test]
fn gpu_parity_occlusion_culling_renders_bit_identical_pixels_across_phases() {
    let Some((_, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let gpu = (&device, &queue);
    let mesh = create_sphere(&device, 1.0, 24, 16);
    let reference = renderer(&device, &queue, false);
    let culled = renderer(&device, &queue, true);
    let all = 1 + BESIDE + HIDDEN;
    let steps = [
        (Occluder::InFront, counts(all, 0, 0)),
        (Occluder::InFront, counts(1 + BESIDE, HIDDEN, 0)),
        (Occluder::Aside, counts(1 + BESIDE, HIDDEN, HIDDEN)),
    ];
    for (step, (occluder, expected)) in steps.into_iter().enumerate() {
        let unculled = frame(gpu, &reference, &mesh, occluder);
        let pixels = frame(gpu, &culled, &mesh, occluder);
        let read = culled.read_occlusion_counts(&device, &queue);
        assert_eq!(read, Some(expected), "frame {step}: {occluder:?}");
        assert!(pixels == unculled, "frame {step}: pixels differ");
    }
    assert_eq!(
        reference.read_occlusion_counts(&device, &queue),
        None,
        "occlusion culling off records nothing"
    );
}

#[test]
fn gpu_parity_occlusion_culling_without_indirect_draw_keeps_the_frame() {
    let Some((_, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let mesh = create_sphere(&device, 1.0, 24, 16);
    let instances = scene(Occluder::InFront);
    let lights = lights();
    let batch = (instances.as_slice(), &mesh, lights.as_slice());
    let mut pixels = Vec::new();
    for occlusion in [false, true] {
        let direct = renderer(&device, &queue, occlusion);
        direct.set_indirect_draw(false);
        pixels.push(common::cull_scene::render_batch(
            &device, &queue, &direct, batch,
        ));
        assert_eq!(direct.read_occlusion_counts(&device, &queue), None);
    }
    assert!(pixels[0] == pixels[1], "the direct path ignores the switch");
}
