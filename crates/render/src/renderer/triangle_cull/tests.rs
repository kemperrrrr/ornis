//! Host checks of the triangle culling (#235): the dispatch record against
//! the `ornis-gpu-triangle-cull` kernel's layout, and the CPU reference's
//! verdicts on hand-built triangles. The kernel itself is pinned by
//! `tests/triangle_cull_parity.rs`.

use std::mem::size_of;

use glam::Mat4;
use ornis_gpu_triangle_cull as kernel;

use super::reference::{self, triangle_cull_reference};
use super::{CullParams, INDEX_BYTES, TRIANGLE_INDICES, TriangleCulling, WORKGROUP};
use crate::renderer::PerObjectGpu;

/// Bytes of one `u32` field.
const WORD: usize = size_of::<u32>();
/// A single-sample 64×64 target.
const SINGLE: ((u32, u32), u32) = ((64, 64), 1);
/// The same target with 4× MSAA.
const MSAA: ((u32, u32), u32) = ((64, 64), 4);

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
    assert_eq!(kernel::TRIANGLE_INDICES, TRIANGLE_INDICES);
    assert_eq!(kernel::SNAP_SLACK, reference::SNAP_SLACK);
    assert_eq!(INDEX_BYTES as usize, WORD);
    assert_eq!(WORKGROUP, 64, "the kernel's `threads(64)`");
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
