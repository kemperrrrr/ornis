//! Host checks of the triangle culling (#235): the dispatch record against
//! the `ornis-gpu-triangle-cull` kernel's layout, and the CPU reference's
//! verdicts on hand-built triangles. The kernel itself is pinned by
//! `tests/triangle_cull_parity.rs`.

use std::mem::{offset_of, size_of};

use glam::{Mat4, Vec3};
use ornis_gpu_triangle_cull as kernel;

use super::reference::{self, triangle_cull_reference};
use super::{
    BACKFACE, CUSTOM_CULL_MODE, CUSTOM_FRONT_FACE, CullParams, INDEX_BYTES, PAD_WORDS,
    TRIANGLE_INDICES, TriangleCulling, WORKGROUP,
};
use crate::renderer::{CameraUniform, PerObjectGpu};

/// Bytes of one `u32` field.
const WORD: usize = size_of::<u32>();
/// A single-sample 64×64 target.
const SINGLE: ((u32, u32), u32) = ((64, 64), 1);
/// The same target with 4× MSAA.
const MSAA: ((u32, u32), u32) = ((64, 64), 4);

// The kernel reads the host structs by word index: pin every layout it
// relies on at compile time.
const _: () = {
    assert!(size_of::<PerObjectGpu>() == kernel::RECORD_WORDS as usize * WORD);
    assert!(
        offset_of!(PerObjectGpu, model) == 0,
        "the kernel reads `model` first"
    );
    assert!(
        offset_of!(CameraUniform, view_proj) == 0,
        "`Camera` is `view_proj`"
    );
    assert!(size_of::<CullParams>() == (kernel::BACKFACE_FIELD + 1 + PAD_WORDS) * WORD);
    assert!(size_of::<CullParams>() == kernel::PARAMS_WORDS * WORD);
    assert!(
        size_of::<CullParams>().is_multiple_of(16),
        "a uniform record"
    );
    assert!(offset_of!(CullParams, first_index) == kernel::FIRST_INDEX_FIELD * WORD);
    assert!(offset_of!(CullParams, triangles) == kernel::TRIANGLES_FIELD * WORD);
    assert!(offset_of!(CullParams, output) == kernel::OUTPUT_FIELD * WORD);
    assert!(offset_of!(CullParams, slot) == kernel::SLOT_FIELD * WORD);
    assert!(offset_of!(CullParams, stride) == kernel::STRIDE_FIELD * WORD);
    assert!(offset_of!(CullParams, base_vertex) == kernel::BASE_VERTEX_FIELD * WORD);
    assert!(offset_of!(CullParams, width) == kernel::WIDTH_FIELD * WORD);
    assert!(offset_of!(CullParams, height) == kernel::HEIGHT_FIELD * WORD);
    assert!(offset_of!(CullParams, subpixel) == kernel::SUBPIXEL_FIELD * WORD);
    assert!(offset_of!(CullParams, backface) == kernel::BACKFACE_FIELD * WORD);
    assert!(offset_of!(CullParams, pad) == kernel::REVERSE_Z_FIELD * WORD);
    assert!(kernel::TRIANGLE_INDICES == TRIANGLE_INDICES);
    assert!(INDEX_BYTES as usize == WORD);
};

/// Verdicts of one triangle `positions` (NDC, identity transforms, no base
/// vertex) in `target`.
fn verdict(positions: [[f32; 3]; 3], target: ((u32, u32), u32)) -> bool {
    let verdicts = triangle_cull_reference(
        (&positions, 0),
        &[0, 1, 2],
        (Mat4::IDENTITY, Mat4::IDENTITY),
        target,
    );
    verdicts == [true]
}

#[test]
fn the_dispatch_record_matches_the_kernel_layout() {
    // Distinct values per field, read back at the kernel's word indices.
    let params = CullParams {
        first_index: 11,
        triangles: 12,
        output: 13,
        slot: 14,
        stride: 15,
        base_vertex: 16,
        width: 17,
        height: 18,
        subpixel: 19,
        backface: 20,
        ..CullParams::default()
    };
    let words: &[u32] = bytemuck::cast_slice(bytemuck::bytes_of(&params));
    assert_eq!(words.len(), 12, "48-byte record");
    let fields = [
        (kernel::FIRST_INDEX_FIELD, params.first_index),
        (kernel::TRIANGLES_FIELD, params.triangles),
        (kernel::OUTPUT_FIELD, params.output),
        (kernel::SLOT_FIELD, params.slot),
        (kernel::STRIDE_FIELD, params.stride),
        (kernel::BASE_VERTEX_FIELD, params.base_vertex),
        (kernel::WIDTH_FIELD, params.width),
        (kernel::HEIGHT_FIELD, params.height),
        (kernel::SUBPIXEL_FIELD, params.subpixel),
        (kernel::BACKFACE_FIELD, params.backface),
        (kernel::REVERSE_Z_FIELD, params.pad[0]),
    ];
    for (field, value) in fields {
        assert_eq!(words[field], value, "field {field}");
    }
}

#[test]
fn the_kernel_reads_the_host_records_and_rows() {
    let record = PerObjectGpu::default();
    assert_eq!(
        kernel::RECORD_WORDS as usize * WORD,
        bytemuck::bytes_of(&record).len()
    );
    assert_eq!(kernel::SNAP_SLACK, reference::SNAP_SLACK);
    assert_eq!(kernel::ROUNDING, reference::ROUNDING);
    assert_eq!(WORKGROUP, 64, "the kernel's `threads(64)`");
}

#[test]
fn the_back_face_test_follows_the_colour_pipelines() {
    let culls_back = CUSTOM_CULL_MODE == Some(wgpu::Face::Back);
    let ccw = CUSTOM_FRONT_FACE == wgpu::FrontFace::Ccw;
    assert_eq!(BACKFACE, u32::from(culls_back && ccw));
    // A clockwise (back-facing) triangle drops exactly while the pipelines
    // cull back faces.
    let clockwise = [[-0.5, -0.5, 0.5], [0.0, 0.5, 0.5], [0.5, -0.5, 0.5]];
    assert_eq!(verdict(clockwise, MSAA), BACKFACE == 0);
}

#[test]
fn the_slack_grows_with_the_distance_from_the_origin() {
    // A 0.4-pixel sliver between two pixel centres of a 64×64 target, seen
    // through a camera and model both moved `offset` away: near the origin
    // it drops, 10⁵ m out the rounding bound keeps it.
    let projection = glam::camera::rh::proj::directx::perspective(1.0, 1.0, 0.1, 100.0);
    let at = |offset: f32| {
        let shift = Vec3::splat(offset);
        let view_proj = projection * Mat4::from_translation(-shift - Vec3::new(0.0, 0.0, 10.0));
        let model = Mat4::from_translation(shift);
        // Pixel 32's centre is at x = 0 + 1/128 NDC; the sliver sits left
        // of it, 0.3..0.7 px from pixel 31's centre.
        let ndc_to_world = 10.0 * 0.5_f32.tan();
        let x = |pixel: f32| (pixel / 32.0 - 1.0) * ndc_to_world;
        let positions = [
            [x(31.8), -2.0, 0.0],
            [x(32.2), -2.0, 0.0],
            [x(32.0), 2.0, 0.0],
        ];
        triangle_cull_reference((&positions, 0), &[0, 1, 2], (model, view_proj), SINGLE)
    };
    assert_eq!(at(0.0), [false]);
    assert_eq!(at(1.0e5), [true]);
}

#[test]
fn culling_is_off_by_default() {
    assert_eq!(TriangleCulling::default(), TriangleCulling::Off);
}

#[test]
fn a_visible_front_facing_triangle_is_kept() {
    assert!(verdict(
        [[-0.5, -0.5, 0.5], [0.5, -0.5, 0.5], [0.0, 0.5, 0.5]],
        SINGLE
    ));
}

#[test]
fn degenerate_back_facing_and_off_screen_triangles_are_dropped() {
    let degenerate = triangle_cull_reference(
        (&[[0.0, 0.0, 0.5], [0.5, 0.0, 0.5]], 0),
        &[0, 1, 1],
        (Mat4::IDENTITY, Mat4::IDENTITY),
        SINGLE,
    );
    assert_eq!(degenerate, [false]);
    assert!(!verdict(
        [[-0.5, -0.5, 0.5], [0.0, 0.5, 0.5], [0.5, -0.5, 0.5]],
        SINGLE
    ));
    assert!(!verdict(
        [[1.5, 0.0, 0.5], [2.0, 0.5, 0.5], [2.0, -0.5, 0.5]],
        SINGLE
    ));
    assert!(!verdict(
        [[0.0, 0.0, -0.5], [0.5, 0.0, -0.5], [0.0, 0.5, -0.5]],
        SINGLE
    ));
}

#[test]
fn a_triangle_between_pixel_centres_is_dropped_only_single_sampled() {
    // Pixel 32's centre sits at NDC 1/64; this sliver spans NDC 0.002..0.012
    // on x, between the centres of pixels 31 and 32.
    let sliver = [[0.002, -0.5, 0.5], [0.012, -0.5, 0.5], [0.007, 0.5, 0.5]];
    assert!(!verdict(sliver, SINGLE));
    assert!(verdict(sliver, MSAA));
}

#[test]
fn a_triangle_through_the_eye_plane_is_kept() {
    let projection = glam::camera::rh::proj::directx::perspective(1.0, 1.0, 0.1, 10.0);
    let positions = [[-0.5, 0.0, -1.0], [0.5, 0.0, -1.0], [0.0, 0.5, 1.0]];
    let verdicts = triangle_cull_reference(
        (&positions, 0),
        &[0, 1, 2],
        (Mat4::IDENTITY, projection),
        SINGLE,
    );
    assert_eq!(verdicts, [true]);
}

#[test]
fn the_base_vertex_offsets_every_row() {
    let positions = [
        [9.0, 9.0, 9.0],
        [-0.5, -0.5, 0.5],
        [0.5, -0.5, 0.5],
        [0.0, 0.5, 0.5],
    ];
    let verdicts = triangle_cull_reference(
        (&positions, 1),
        &[0, 1, 2, 0, 2, 1],
        (Mat4::IDENTITY, Mat4::IDENTITY),
        SINGLE,
    );
    assert_eq!(verdicts, [true, false]);
}
