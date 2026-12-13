//! Headless GPU pixel gates for the two-phase Hi-Z occlusion culling of
//! the indirect batch (#233, [`Renderer3D::set_occlusion_culling`]).
//!
//! Two renderers run the same frames through the frame plan over the GPU
//! compaction (`set_indirect_draw`), one with occlusion culling on, and
//! every frame must render bit-identical pixels:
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
//! The plan runs the hybrid chain, so the gates also pin that the forward
//! pass draws the early and the late list (drawing the culler's
//! whole list there would be invisible here, the culled spheres failing
//! the depth test; dropping the late list would not). The lights cast no
//! shadows, which take every caster on the CPU path.
//!
//! With the meshlet culling on as well (#235) the meshlets take the two
//! phases over in the g-buffer, and the same frames must render the same
//! pixels: the second frame defers the hidden spheres' meshlets and the
//! second phase drops them, the third brings them back.
//!
//! The same frames also pin the kernels against their CPU reference
//! (#160, [`hiz_reference_pyramid`], [`hiz_reference_occluded`]): the GPU
//! pyramid is the reference pyramid of the read-back depth, and every
//! index either phase kept or culled gets the same verdict from the
//! reference test against the same pyramid.

#![cfg(feature = "test-util")]

#[allow(dead_code)]
mod common;

use common::cull_scene::{
    AMBIENT, EYE, FORMAT, FRAME_H, FRAME_W, camera_vp, frame_spec, gray_material, make_instance,
    on_screen,
};
use common::sized::render_and_readback;
use glam::{Mat4, Vec3};
use ornis_assets::scene::{LightDesc, ShadowCast};
use ornis_core::units::UnitVec3;
use ornis_render::{
    InstanceData, Mesh, MeshletDrawStatus, OcclusionCounts, OcclusionSnapshot, RenderContext,
    RenderFrame3D, Renderer3D, SINGLE_SAMPLE_COUNT, create_sphere, create_sphere_lods,
    hiz_reference_occluded, hiz_reference_pyramid, sphere_lod_meshlets,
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

/// A renderer on the GPU compaction, with occlusion culling per
/// `occlusion`, and the frame plan it renders through: the plan's g-buffer
/// pass takes the armed indirect batch (`render_scene` always draws the
/// g-buffer directly).
fn renderer(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    occlusion: bool,
) -> (Renderer3D, RenderFrame3D) {
    let renderer = Renderer3D::new(device, &frame_spec().surface_config(), SINGLE_SAMPLE_COUNT);
    renderer.upload_materials(device, queue, &[gray_material()]);
    renderer.set_indirect_draw(true);
    renderer.set_occlusion_culling(occlusion);
    assert_eq!(renderer.occlusion_culling(), occlusion);
    (renderer, RenderFrame3D::new(FORMAT, (FRAME_W, FRAME_H)))
}

/// Stages and renders one frame of `occluder`'s scene through `plan`;
/// returns the pixels.
fn frame(
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    (renderer, plan): (&Renderer3D, &mut RenderFrame3D),
    mesh: &Mesh,
    occluder: Occluder,
) -> Vec<u8> {
    let instances = scene(occluder);
    let count = instances.len() as u32;
    renderer.upload_instances(device, queue, &instances);
    renderer.set_camera(queue, &camera_vp().to_cols_array_2d(), EYE);
    renderer.set_lights(queue, AMBIENT, &lights());
    let indirect = (instances.len(), mesh.num_indices);
    let armed = renderer.profile_prepare_indirect(device, queue, camera_vp(), indirect);
    assert!(armed, "the compaction is armed");
    render_and_readback(device, queue, &frame_spec(), |encoder, target| {
        let context = RenderContext {
            device,
            queue,
            encoder,
            target,
        };
        plan.render(context, renderer, mesh, count);
    })
}

/// The test device, or `None` to skip, with the sphere every instance draws.
fn gpu_and_sphere() -> Option<(wgpu::Device, wgpu::Queue, Mesh)> {
    let (_, device, queue) = common::adapter_or_skip()?;
    let mesh = create_sphere(&device, 1.0, 24, 16);
    Some((device, queue, mesh))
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
    let Some((device, queue, mesh)) = gpu_and_sphere() else {
        return;
    };
    let gpu = (&device, &queue);
    let (reference, mut reference_plan) = renderer(&device, &queue, false);
    let (culled, mut culled_plan) = renderer(&device, &queue, true);
    let all = 1 + BESIDE + HIDDEN;
    let steps = [
        (Occluder::InFront, counts(all, 0, 0)),
        (Occluder::InFront, counts(1 + BESIDE, HIDDEN, 0)),
        (Occluder::Aside, counts(1 + BESIDE, HIDDEN, HIDDEN)),
    ];
    for (step, (occluder, expected)) in steps.into_iter().enumerate() {
        let unculled = frame(gpu, (&reference, &mut reference_plan), &mesh, occluder);
        let pixels = frame(gpu, (&culled, &mut culled_plan), &mesh, occluder);
        let read = culled.read_occlusion_counts(&device, &queue);
        assert_eq!(read, Some(expected), "frame {step}: {occluder:?}");
        assert!(pixels == unculled, "frame {step}: pixels differ");
    }
    culled.set_occlusion_culling(false);
    frame(gpu, (&culled, &mut culled_plan), &mesh, Occluder::InFront);
    assert_eq!(
        culled.read_occlusion_counts(&device, &queue),
        None,
        "a frame without the test reads no stale counts"
    );
    assert_eq!(
        reference.read_occlusion_counts(&device, &queue),
        None,
        "occlusion culling off records nothing"
    );
}

#[test]
fn gpu_parity_meshlet_occlusion_renders_bit_identical_pixels_across_phases() {
    let Some((device, queue, _)) = gpu_and_sphere() else {
        return;
    };
    let gpu = (&device, &queue);
    let chain = [(24, 16)];
    let mesh = create_sphere_lods(&device, 1.0, &chain);
    let (reference, mut reference_plan) = renderer(&device, &queue, false);
    let (culled, mut culled_plan) = renderer(&device, &queue, true);
    culled.set_meshlet_culling(true);
    let meshlets = sphere_lod_meshlets(1.0, &chain);
    assert!(
        culled.set_shared_meshlets(&device, &mesh, &meshlets),
        "the sphere splits"
    );
    // Per frame: whether the first meshlet phase defers meshlets, whether
    // the second lists some of them, and the instance test's counts (the
    // forward pass draws its lists).
    let all = 1 + BESIDE + HIDDEN;
    let steps = [
        (Occluder::InFront, (false, false), counts(all, 0, 0)),
        (
            Occluder::InFront,
            (true, false),
            counts(1 + BESIDE, HIDDEN, 0),
        ),
        (
            Occluder::Aside,
            (true, true),
            counts(1 + BESIDE, HIDDEN, HIDDEN),
        ),
    ];
    for (step, (occluder, (deferred, late), expected)) in steps.into_iter().enumerate() {
        let unculled = frame(gpu, (&reference, &mut reference_plan), &mesh, occluder);
        let pixels = frame(gpu, (&culled, &mut culled_plan), &mesh, occluder);
        let status = culled.meshlet_draw_status();
        assert_eq!(status, MeshletDrawStatus::Drawn, "frame {step}");
        let read = culled.read_occlusion_counts(&device, &queue);
        assert_eq!(read, Some(expected), "frame {step}: {occluder:?}");
        let snapshot = culled
            .read_meshlet_snapshot(&device, &queue)
            .expect("the culling ran");
        let ran = (!snapshot.deferred.is_empty(), !snapshot.pairs.is_empty());
        assert_eq!(ran, (deferred, late), "frame {step}: {occluder:?}");
        assert!(pixels == unculled, "frame {step}: pixels differ");
    }
}

/// Asserts that the GPU pyramid is the reference pyramid of the frame's
/// depth: equal when the late pass drew nothing; otherwise the late draws
/// only brought the depth nearer, so the reference is nowhere farther.
fn assert_pyramid(snapshot: &OcclusionSnapshot, step: usize) {
    let reference = hiz_reference_pyramid(&snapshot.depth, snapshot.size);
    assert_eq!(reference.len(), snapshot.pyramid.len(), "frame {step}");
    let pairs = || reference.iter().zip(&snapshot.pyramid);
    let mismatched = if snapshot.late.is_empty() {
        pairs().filter(|(cpu, gpu)| cpu != gpu).count()
    } else {
        pairs().filter(|(cpu, gpu)| cpu > gpu).count()
    };
    assert_eq!(
        mismatched, 0,
        "frame {step}: pyramid texels off the reference"
    );
}

/// Asserts that the reference test against `pyramid` keeps every index of
/// `kept` and culls every index of `culled`, as one phase of the GPU did.
fn assert_verdicts(
    models: &[Mat4],
    pyramid: (&[f32], (u32, u32)),
    (kept, culled): (&[u32], &[u32]),
    phase: &str,
) {
    let occluded =
        |index: u32| hiz_reference_occluded(&camera_vp(), pyramid, &models[index as usize]);
    for &index in kept {
        assert!(
            !occluded(index),
            "{phase}: the GPU kept {index}, the reference culls it"
        );
    }
    for &index in culled {
        assert!(
            occluded(index),
            "{phase}: the GPU culled {index}, the reference keeps it"
        );
    }
}

#[test]
fn gpu_parity_occlusion_kernels_match_the_cpu_reference() {
    let Some((device, queue, mesh)) = gpu_and_sphere() else {
        return;
    };
    let (culled, mut plan) = renderer(&device, &queue, true);
    let mut previous: Vec<f32> = Vec::new();
    let mut hidden = 0;
    let occluders = [Occluder::InFront, Occluder::InFront, Occluder::Aside];
    for (step, occluder) in occluders.into_iter().enumerate() {
        frame((&device, &queue), (&culled, &mut plan), &mesh, occluder);
        let snapshot = culled
            .read_occlusion_snapshot(&device, &queue)
            .expect("the frame ran both phases");
        assert_pyramid(&snapshot, step);
        let models: Vec<Mat4> = scene(occluder)
            .iter()
            .map(|instance| instance.model_matrix)
            .collect();
        let first = (snapshot.early.as_slice(), snapshot.deferred.as_slice());
        let second = (snapshot.late.as_slice(), snapshot.hidden.as_slice());
        assert_verdicts(&models, (&previous, snapshot.size), first, "first phase");
        assert_verdicts(
            &models,
            (&snapshot.pyramid, snapshot.size),
            second,
            "second phase",
        );
        let mut split: Vec<u32> = [snapshot.late.as_slice(), snapshot.hidden.as_slice()].concat();
        let mut deferred = snapshot.deferred.clone();
        split.sort_unstable();
        deferred.sort_unstable();
        assert_eq!(
            split, deferred,
            "frame {step}: the second phase splits the deferred"
        );
        hidden += snapshot.hidden.len();
        previous = snapshot.pyramid;
    }
    assert!(hidden > 0, "the frames exercise a culled verdict");
}

#[test]
fn gpu_parity_occlusion_culling_without_indirect_draw_keeps_the_frame() {
    let Some((device, queue, mesh)) = gpu_and_sphere() else {
        return;
    };
    let instances = scene(Occluder::InFront);
    let lights = lights();
    let batch = (instances.as_slice(), &mesh, lights.as_slice());
    let mut pixels = Vec::new();
    for occlusion in [false, true] {
        let (direct, _) = renderer(&device, &queue, occlusion);
        direct.set_indirect_draw(false);
        pixels.push(common::cull_scene::render_batch(
            &device, &queue, &direct, batch,
        ));
        assert_eq!(direct.read_occlusion_counts(&device, &queue), None);
    }
    assert!(pixels[0] == pixels[1], "the direct path ignores the switch");
}

/// Pixels of `pixels` (RGBA8) close to the overlay colour `[r, g, b]`
/// after the sRGB encode of the target.
fn overlay_pixels(pixels: &[u8], [r, g, b]: [std::ops::RangeInclusive<u8>; 3]) -> usize {
    pixels
        .chunks_exact(4)
        .filter(|px| r.contains(&px[0]) && g.contains(&px[1]) && b.contains(&px[2]))
        .count()
}

#[test]
fn gpu_parity_cull_debug_overlay_marks_the_spheres_the_hi_z_test_culled() {
    let Some((device, queue, mesh)) = gpu_and_sphere() else {
        return;
    };
    let gpu = (&device, &queue);
    let (culled, mut plan) = renderer(&device, &queue, true);
    let (plain, mut plain_plan) = renderer(&device, &queue, true);
    culled.set_cull_debug(true);
    assert!(culled.cull_debug() && !plain.cull_debug());
    // Magenta (1, 0.2, 1) and green (0.1, 1, 0.2), sRGB-encoded.
    let magenta = [250..=255, 100..=150, 250..=255];
    let green = [60..=120, 250..=255, 100..=150];
    let mut hidden = Vec::new();
    for _ in 0..2 {
        let pixels = frame(gpu, (&culled, &mut plan), &mesh, Occluder::InFront);
        let reference = frame(gpu, (&plain, &mut plain_plan), &mesh, Occluder::InFront);
        assert!(pixels != reference, "the overlay draws");
        assert_eq!(overlay_pixels(&reference, magenta.clone()), 0);
        assert!(
            overlay_pixels(&pixels, green.clone()) > 0,
            "visible spheres"
        );
        hidden.push(overlay_pixels(&pixels, magenta.clone()));
    }
    assert_eq!(hidden[0], 0, "the first frame culls nothing");
    assert!(hidden[1] > 0, "the second frame marks the culled spheres");
}
