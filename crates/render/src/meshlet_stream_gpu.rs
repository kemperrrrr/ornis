//! Headless pixel gates of the meshlet triangle stream in the g-buffer
//! pass (#235, [`Renderer3D::set_meshlet_triangle_stream`]).
//!
//! On the meshlet draw's batch and fields (`meshlet_draw_gpu`), the kept
//! meshlets' triangles that can produce a fragment are drawn as one
//! stream through `vs_main_stream`, which pulls each vertex from the
//! mesh's vertex buffer bound as storage, and must render the pixels of
//! the instance draw of the same frame, frame after frame:
//!
//! * the field of spheres straddling the frame edges, at every level,
//!   mirrored, scaled and rotated, every kept meshlet in the stream;
//! * the screen-filling dense field with a room far under its kept
//!   meshlets: the stream draws some, the meshlets' lists the rest — on
//!   the test device and on a device without the multi-draw features;
//! * the field of spheres under a pixel across, where the pixel test drops
//!   most triangles.
//!
//! Every frame reports [`MeshletDrawStatus::Streamed`], and a stream over
//! the wrong meshlets changes the pixels: the premise that the gates
//! compare the stream's draw. A room of `0` turns it off again.

use super::meshlet_draw_gpu::{
    DENSE_SCALE, FIELD_LOD, FRAMES, TESSELLATION, TINY_SCALE, WRONG_LEVELS, dense_field, field,
    frame, renderer,
};
use super::{InstanceData, MeshletDrawStatus, Renderer3D, test_util};
use crate::lod::LodSelection;
use crate::mesh::{Mesh, create_sphere_lods, sphere_lod_chain, sphere_lod_meshlets};
use crate::meshlet_cull::MESHLET_DRAW_FEATURES;
use ornis_assets::meshlets::MeshletSet;

/// A room every kept meshlet of the field fits in.
const ROOMY: u32 = 1 << 12;
/// A room far under the dense field's kept meshlets.
const CRAMPED: u32 = 64;

/// The meshlet renderer of `meshlets` with the stream of `room` on.
fn streaming(
    gpu: (&wgpu::Device, &wgpu::Queue),
    lod: LodSelection,
    (mesh, meshlets, room): (&Mesh, &MeshletSet, u32),
) -> Renderer3D {
    let streamed = renderer(gpu, lod, (mesh, meshlets, true));
    streamed.set_meshlet_triangle_stream(room);
    streamed
}

/// The frame of `instances` (over the batch `mesh`, meshlets `set`)
/// without meshlet culling under `lod`, then [`FRAMES`] frames through
/// the stream of `room`, each asserted streamed and pixel-identical to the
/// first; the reference frame.
fn streamed_like_unculled(
    gpu: (&wgpu::Device, &wgpu::Queue),
    (mesh, set, instances): (&Mesh, &MeshletSet, &[InstanceData]),
    (lod, room): (LodSelection, u32),
) -> Vec<u8> {
    let unculled = renderer(gpu, lod, (mesh, set, false));
    let reference = frame(gpu, &unculled, (mesh, instances));
    assert!(
        reference.iter().any(|&channel| channel > 0),
        "the field renders"
    );
    let streamed = streaming(gpu, lod, (mesh, set, room));
    for index in 0..FRAMES {
        let pixels = frame(gpu, &streamed, (mesh, instances));
        let status = streamed.meshlet_draw_status();
        assert_eq!(status, MeshletDrawStatus::Streamed, "frame {index}");
        assert!(pixels == reference, "frame {index}: pixels differ");
    }
    streamed.set_meshlet_triangle_stream(0);
    let pixels = frame(gpu, &streamed, (mesh, instances));
    let status = streamed.meshlet_draw_status();
    assert_eq!(status, MeshletDrawStatus::Drawn, "a room of 0 is off");
    assert!(pixels == reference, "the meshlets' lists after the stream");
    reference
}

#[test]
fn meshlet_stream_renders_the_instance_draw_pixels() {
    let Some((device, queue)) = test_util::try_device() else {
        eprintln!("SKIPPED (meshlet_stream_renders_the_instance_draw_pixels): no wgpu adapter");
        return;
    };
    let gpu = (&device, &queue);
    let chain = sphere_lod_chain(TESSELLATION);
    let mesh = create_sphere_lods(&device, 1.0, &chain);
    let (set, instances) = (sphere_lod_meshlets(1.0, &chain), field());
    let reference = streamed_like_unculled(gpu, (&mesh, &set, &instances), (FIELD_LOD, ROOMY));
    let wrong = sphere_lod_meshlets(1.0, &WRONG_LEVELS);
    let mismatched = streaming(gpu, FIELD_LOD, (&mesh, &wrong, ROOMY));
    let pixels = frame(gpu, &mismatched, (&mesh, &instances));
    let status = mismatched.meshlet_draw_status();
    assert_eq!(status, MeshletDrawStatus::Streamed);
    assert!(
        pixels != reference,
        "premise: the g-buffer shows the stream's draw"
    );
}

#[test]
fn meshlet_stream_renders_the_dense_field_past_its_room() {
    let Some((device, queue)) = test_util::try_device() else {
        eprintln!(
            "SKIPPED (meshlet_stream_renders_the_dense_field_past_its_room): no wgpu adapter"
        );
        return;
    };
    dense_field_streams((&device, &queue));
}

#[test]
fn meshlet_stream_renders_the_dense_field_without_multi_draw() {
    let label = "meshlet_stream_renders_the_dense_field_without_multi_draw";
    let Some((device, queue)) = crate::headless_device(label, wgpu::Features::empty(), false)
    else {
        return;
    };
    assert!(
        !device.features().contains(MESHLET_DRAW_FEATURES),
        "premise: no multi-draw over the lists"
    );
    dense_field_streams((&device, &queue));
}

/// The dense field through a [`CRAMPED`] stream renders the unculled
/// pixels on `gpu`: the stream and the meshlets' lists both draw.
fn dense_field_streams(gpu: (&wgpu::Device, &wgpu::Queue)) {
    let chain = sphere_lod_chain(TESSELLATION);
    let mesh = create_sphere_lods(gpu.0, 1.0, &chain);
    let (set, instances) = (sphere_lod_meshlets(1.0, &chain), dense_field(DENSE_SCALE));
    let lod = LodSelection::OFF;
    streamed_like_unculled(gpu, (&mesh, &set, &instances), (lod, CRAMPED));
}

#[test]
fn meshlet_stream_drops_sub_pixel_triangles_without_changing_a_pixel() {
    let Some((device, queue)) = test_util::try_device() else {
        eprintln!(
            "SKIPPED (meshlet_stream_drops_sub_pixel_triangles_without_changing_a_pixel): no wgpu adapter"
        );
        return;
    };
    let chain = sphere_lod_chain(TESSELLATION);
    let mesh = create_sphere_lods(&device, 1.0, &chain);
    let (set, instances) = (sphere_lod_meshlets(1.0, &chain), dense_field(TINY_SCALE));
    let gpu = (&device, &queue);
    streamed_like_unculled(gpu, (&mesh, &set, &instances), (LodSelection::OFF, ROOMY));
}
