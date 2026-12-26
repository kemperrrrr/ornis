//! Host checks of the meshlet culling (#235): the dispatch record and the
//! draw records against the `ornis-gpu-meshlet-cull` kernel's layout, the
//! meshlet-ordered indices, and
//! the CPU reference's verdicts on hand-placed meshlets. The kernel itself
//! is pinned by `tests/meshlet_cull_parity.rs`.

use std::mem::{offset_of, size_of};

use glam::{Mat4, Vec3};
use ornis_assets::meshlets::{Meshlet, MeshletSet};
use ornis_gpu_meshlet_cull as kernel;

use super::gpu::WORKGROUP;
use super::reference::{self, MeshletPair, meshlet_cull_reference, meshlet_cull_ties};
use super::{
    LEVEL_ARGS_WORDS, MESHLET_DRAW_WORDS, MeshletFrame, MeshletParams, MeshletScreen, MeshletView,
    PARAMS_WORDS, VIEW_PROJ_COLUMNS, meshlet_bounds, meshlet_chunks, meshlet_draws,
    meshlet_indices,
};
use crate::gpu_culling::lod::level_args_offset;
use crate::gpu_culling::{DrawIndexedIndirectArgs, INDIRECT_ARGS_WORD_BYTES, INSTANCE_COUNT_WORD};
use crate::renderer::PerObjectGpu;

/// Bytes of one `u32` field.
const WORD: usize = size_of::<u32>();
/// Bytes of one `vec4` field.
const VEC4: usize = size_of::<[f32; 4]>();

// The kernel reads the host structs by word index: pin every layout it
// relies on at compile time.
const _: () = {
    assert!(size_of::<PerObjectGpu>() == kernel::RECORD_WORDS as usize * WORD);
    assert!(
        offset_of!(PerObjectGpu, model) == 0,
        "the kernel reads `model` first"
    );
    assert!(
        size_of::<MeshletParams>()
            == (kernel::EYE_FIELD + 1 + VIEW_PROJ_COLUMNS) * VEC4 + kernel::PARAMS_WORDS * WORD
    );
    assert!(PARAMS_WORDS == kernel::PARAMS_WORDS);
    assert!(
        size_of::<MeshletParams>().is_multiple_of(16),
        "a uniform record"
    );
    assert!(offset_of!(MeshletParams, eye) == kernel::EYE_FIELD * VEC4);
    assert!(offset_of!(MeshletParams, region_first) == field(kernel::REGION_FIRST_FIELD));
    assert!(offset_of!(MeshletParams, count_word) == field(kernel::COUNT_WORD_FIELD));
    assert!(offset_of!(MeshletParams, region) == field(kernel::REGION_FIELD));
    assert!(offset_of!(MeshletParams, first_meshlet) == field(kernel::FIRST_MESHLET_FIELD));
    assert!(offset_of!(MeshletParams, meshlets) == field(kernel::MESHLETS_FIELD));
    assert!(offset_of!(MeshletParams, list_stride) == field(kernel::LIST_STRIDE_FIELD));
    assert!(offset_of!(MeshletParams, backface) == field(kernel::BACKFACE_FIELD));
    assert!(offset_of!(MeshletParams, record) == field(kernel::RECORD_FIELD));
    assert!(offset_of!(MeshletParams, group_limit) == field(kernel::GROUP_LIMIT_FIELD));
    assert!(offset_of!(MeshletParams, base_stride) == field(kernel::BASE_STRIDE_FIELD));
    assert!(offset_of!(MeshletParams, width) == field(kernel::WIDTH_FIELD));
    assert!(offset_of!(MeshletParams, height) == field(kernel::HEIGHT_FIELD));
    assert!(offset_of!(MeshletParams, lod_first) == field(kernel::LOD_FIRST_FIELD));
    assert!(offset_of!(MeshletParams, lod_scale) == field(kernel::LOD_SCALE_FIELD));
    assert!(offset_of!(MeshletParams, padding) == field(kernel::REVERSE_Z_FIELD));
    assert!(offset_of!(MeshletParams, view_proj) == field(kernel::VIEW_PROJ_FIELD));
    assert!(
        kernel::VIEW_PROJ_FIELD == kernel::EYE_FIELD + 1 + kernel::PARAMS_WORDS,
        "the columns follow the scalar fields"
    );
    assert!(
        kernel::BOUNDS_WORDS == 8,
        "`meshlet_bounds` writes eight floats"
    );
    assert!(MESHLET_DRAW_WORDS == kernel::DRAW_WORDS as usize);
    assert!(size_of::<DrawIndexedIndirectArgs>() == MESHLET_DRAW_WORDS * WORD);
    assert!(
        offset_of!(DrawIndexedIndirectArgs, instance_count)
            == kernel::INSTANCE_COUNT_WORD as usize * WORD
    );
    assert!(super::gpu::INSTANCE_COUNT_WORD == kernel::INSTANCE_COUNT_WORD as usize);
    assert!(
        offset_of!(DrawIndexedIndirectArgs, first_instance)
            == kernel::FIRST_INSTANCE_WORD as usize * WORD
    );
    assert!(
        WORKGROUP == kernel::WORKGROUP,
        "`cs_main_meshlet` runs 64 threads"
    );
    assert!(reference::SPHERE_SLACK.to_bits() == kernel::SPHERE_SLACK.to_bits());
    assert!(reference::ROUNDING.to_bits() == kernel::ROUNDING.to_bits());
    assert!(reference::CONE_SLACK.to_bits() == kernel::CONE_SLACK.to_bits());
    assert!(reference::SNAP_SLACK.to_bits() == kernel::SNAP_SLACK.to_bits());
};

/// Byte offset of `u32` field `index` (after the seven `vec4`s).
const fn field(index: usize) -> usize {
    (kernel::EYE_FIELD + 1) * VEC4 + (index - kernel::EYE_FIELD - 1) * WORD
}

/// A view from `eye` towards `target` (perspective, 90° vertical).
fn view_towards(eye: Vec3, target: Vec3, backface: bool) -> MeshletView {
    let look = glam::camera::rh::view::look_at_mat4(eye, target, Vec3::Y);
    let proj = glam::camera::rh::proj::directx::perspective(90.0_f32.to_radians(), 1.0, 0.1, 100.0);
    MeshletView {
        view_proj: proj * look,
        eye,
        backface,
        screen: None,
        lod_scale: None,
        reverse_z: false,
    }
}

/// A set of one level holding `meshlets` (no triangles).
fn set_of(meshlets: Vec<Meshlet>) -> MeshletSet {
    let count = meshlets.len() as u32;
    let mut set = MeshletSet {
        meshlets,
        ..MeshletSet::default()
    };
    set.levels.push(0..count);
    set
}

/// A meshlet of radius `0.5` at `center` facing `axis` within `cutoff`.
fn meshlet(center: [f32; 3], axis: [f32; 3], cutoff: f32) -> Meshlet {
    Meshlet {
        vertex_offset: 0,
        vertex_count: 0,
        triangle_offset: 0,
        triangle_count: 0,
        center,
        radius: 0.5,
        cone_axis: axis,
        cone_cutoff: cutoff,
    }
}

/// The meshlets of `set` the reference keeps for one instance at `model`.
fn kept(set: &MeshletSet, model: Mat4, view: &MeshletView) -> Vec<u32> {
    meshlet_cull_reference(set, &[model], &[vec![0]], view)
        .into_iter()
        .map(|pair| pair.meshlet)
        .collect()
}

/// The sphere the two-phase culling tests against the pyramid is the one
/// the frustum test uses: the centre carried by the model, the radius by
/// its largest scale, grown by the slack.
#[test]
fn the_reference_sphere_follows_the_model() {
    let model = Mat4::from_scale_rotation_translation(
        Vec3::new(1.0, 3.0, 2.0),
        glam::Quat::IDENTITY,
        Vec3::new(4.0, 5.0, 6.0),
    );
    let (centre, reach) =
        reference::meshlet_reference_sphere(&model, &meshlet([1.0, 0.0, 0.0], [0.0; 3], 0.0));
    assert!((centre - Vec3::new(5.0, 5.0, 6.0)).length() < 1.0e-5);
    assert!(
        (1.5..1.51).contains(&reach),
        "0.5 · 3 and the slack: {reach}"
    );
}

#[test]
fn the_level_record_matches_the_kernel_layout() {
    let view = view_towards(Vec3::new(1.0, 2.0, 3.0), Vec3::ZERO, true);
    let frame = MeshletFrame {
        base_stride: 128,
        ..MeshletFrame::new(&view, 100, 128)
    };
    let record = frame.level(2, &(7..19));
    let words: &[u32] = bytemuck::cast_slice(bytemuck::bytes_of(&record));
    let at = |index: usize| words[field(index) / WORD];
    assert_eq!(
        at(kernel::REGION_FIRST_FIELD),
        200,
        "level 2 lists from slot 2 · region"
    );
    let count_byte = level_args_offset(2) + INSTANCE_COUNT_WORD as u64 * INDIRECT_ARGS_WORD_BYTES;
    assert_eq!(
        u64::from(at(kernel::COUNT_WORD_FIELD)) * INDIRECT_ARGS_WORD_BYTES,
        count_byte
    );
    assert_eq!(at(kernel::REGION_FIELD), 100);
    assert_eq!(at(kernel::FIRST_MESHLET_FIELD), 7);
    assert_eq!(at(kernel::MESHLETS_FIELD), 12);
    assert_eq!(at(kernel::LIST_STRIDE_FIELD), 128);
    assert_eq!(at(kernel::BACKFACE_FIELD), 1);
    assert_eq!(
        MeshletFrame::new(&view, 100, 50).list_stride,
        100,
        "a list holds a whole region"
    );
    let eye = &words[kernel::EYE_FIELD * VEC4 / WORD..][..4];
    assert_eq!(eye, [1.0_f32, 2.0, 3.0, 0.0].map(f32::to_bits));
    assert_eq!(at(kernel::RECORD_FIELD), 0, "the first record");
    assert_eq!(
        at(kernel::GROUP_LIMIT_FIELD),
        65_535,
        "the limit every device supports"
    );
    assert_eq!(at(kernel::BASE_STRIDE_FIELD), 128);
    assert_eq!(
        (at(kernel::WIDTH_FIELD), at(kernel::HEIGHT_FIELD)),
        (0, 0),
        "no screen, no pixel test"
    );
    let screen = MeshletScreen {
        view_proj: Mat4::from_scale(Vec3::new(2.0, 3.0, 4.0)),
        size: (640, 480),
    };
    let record = MeshletFrame::new(&view.with_screen(screen), 100, 128).level(0, &(0..1));
    assert_eq!((record.width, record.height), (640, 480));
    let words: &[u32] = bytemuck::cast_slice(bytemuck::bytes_of(&record));
    let columns = &words[field(kernel::VIEW_PROJ_FIELD) / WORD..][..VIEW_PROJ_COLUMNS * 4];
    assert_eq!(
        columns[0],
        2.0_f32.to_bits(),
        "column-major, like the camera"
    );
    assert_eq!(columns[5], 3.0_f32.to_bits());
    assert_eq!(
        MeshletFrame::new(&view, 100, 128).base_stride,
        0,
        "every meshlet from instance 0 unless one multi-draw draws them"
    );
    assert_eq!(
        LEVEL_ARGS_WORDS as u64 * INDIRECT_ARGS_WORD_BYTES,
        level_args_offset(1)
    );
    assert_eq!(
        at(kernel::LOD_FIRST_FIELD),
        0,
        "no LOD records, no LOD test"
    );
    let lod = MeshletFrame {
        lod_first: 96,
        ..MeshletFrame::new(
            &MeshletView {
                lod_scale: Some(540.0),
                ..view
            },
            100,
            128,
        )
    };
    let record = lod.level(0, &(0..1));
    let words: &[u32] = bytemuck::cast_slice(bytemuck::bytes_of(&record));
    let at = |index: usize| words[field(index) / WORD];
    assert_eq!(at(kernel::LOD_FIRST_FIELD), 96);
    assert_eq!(at(kernel::LOD_SCALE_FIELD), 540.0_f32.to_bits());
    let reverse = MeshletView {
        reverse_z: true,
        ..view
    };
    let reverse_record = MeshletFrame::new(&reverse, 100, 128).level(0, &(0..1));
    let reverse_words: &[u32] = bytemuck::cast_slice(bytemuck::bytes_of(&reverse_record));
    assert_eq!(
        reverse_words[field(kernel::REVERSE_Z_FIELD) / WORD],
        1,
        "padding[0] is the reverse-Z switch"
    );
}

/// The triangle `corners` rotated to start at its lowest corner (the same
/// winding).
fn rotated(corners: &[u32]) -> [u32; 3] {
    let lowest = (0..3).min_by_key(|&corner| corners[corner]).unwrap_or(0);
    [0, 1, 2].map(|step| corners[(lowest + step) % 3])
}

#[test]
fn the_draw_records_cover_each_meshlets_triangles() {
    let (positions, indices) = crate::mesh::sphere_soup(1.0, 16, 12);
    let mut set = MeshletSet::default();
    set.push_level(&positions, &indices, 10);
    let ordered = meshlet_indices(&set);
    assert_eq!(ordered.len(), set.triangles.len() * 3);
    let draws = meshlet_draws(&set);
    let records: Vec<&[u32]> = draws.chunks_exact(MESHLET_DRAW_WORDS).collect();
    assert_eq!(records.len(), set.meshlets.len());
    let mut next = 0;
    for (meshlet, record) in set.meshlets.iter().zip(&records) {
        let [count, instances, first, base, first_instance] = record[..] else {
            unreachable!("five words per record");
        };
        assert_eq!(count, meshlet.triangle_count * 3);
        assert_eq!((instances, base, first_instance), (0, 0, 0));
        assert_eq!(first, next, "the meshlets lie back to back");
        next += count;
        let own = &set.vertices[meshlet.vertex_offset as usize..][..meshlet.vertex_count as usize];
        assert!(
            ordered[first as usize..][..count as usize]
                .iter()
                .all(|vertex| own.contains(vertex)),
            "a meshlet's indices name its own vertices"
        );
    }
    // Every source triangle once with its winding (each rotated to start
    // at its lowest corner), the base vertex kept.
    let mut sorted: Vec<[u32; 3]> = ordered.chunks_exact(3).map(rotated).collect();
    let shifted: Vec<u32> = indices.iter().map(|&index| index + 10).collect();
    let mut source: Vec<[u32; 3]> = shifted.chunks_exact(3).map(rotated).collect();
    sorted.sort_unstable();
    source.sort_unstable();
    assert_eq!(sorted, source, "every triangle once");
    let bounds = meshlet_bounds(&set);
    assert_eq!(
        bounds.len(),
        set.meshlets.len() * kernel::BOUNDS_WORDS as usize
    );
    assert_eq!(bounds[3].to_bits(), set.meshlets[0].radius.to_bits());
    assert_eq!(bounds[7].to_bits(), set.meshlets[0].cone_cutoff.to_bits());
}

#[test]
fn the_reference_drops_meshlets_beyond_the_frustum() {
    let view = view_towards(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO, false);
    let set = set_of(vec![
        meshlet([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 1.0),
        meshlet([40.0, 0.0, 0.0], [0.0, 0.0, 1.0], 1.0),
        meshlet([0.0, 0.0, 10.0], [0.0, 0.0, 1.0], 1.0),
        meshlet([5.3, 0.0, 0.0], [0.0, 0.0, 1.0], 1.0),
    ]);
    assert_eq!(
        kept(&set, Mat4::IDENTITY, &view),
        [0, 3],
        "behind the eye and far right drop; the edge straddler stays"
    );
    let shifted = Mat4::from_translation(Vec3::new(-40.0, 0.0, 0.0));
    assert_eq!(
        kept(&set, shifted, &view),
        [1],
        "the model moves the spheres"
    );
    let grown = Mat4::from_scale(Vec3::new(1.0, 1.0, 80.0));
    assert!(
        kept(&set, grown, &view).contains(&1),
        "the radius grows with the longest column"
    );
}

#[test]
fn the_reference_drops_meshlets_facing_away_only_when_asked() {
    let eye = Vec3::new(0.0, 0.0, 5.0);
    let set = set_of(vec![
        meshlet([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.5),
        meshlet([0.0, 0.0, 0.0], [0.0, 0.0, -1.0], 0.5),
        meshlet([0.0, 0.0, 0.0], [0.0, 0.0, -1.0], 1.0),
        meshlet([0.0, 0.0, 0.0], [0.0, 0.0, 0.0], 0.0),
    ]);
    let culling = view_towards(eye, Vec3::ZERO, true);
    assert_eq!(
        kept(&set, Mat4::IDENTITY, &culling),
        [0, 2, 3],
        "only the cone facing away drops"
    );
    let both = view_towards(eye, Vec3::ZERO, false);
    assert_eq!(kept(&set, Mat4::IDENTITY, &both), [0, 1, 2, 3]);
    let mirrored = Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0));
    assert_eq!(
        kept(&set, mirrored, &culling),
        [0, 1, 2, 3],
        "a mirrored instance keeps every cone"
    );
    let turned = Mat4::from_rotation_y(std::f32::consts::PI);
    assert_eq!(
        kept(&set, turned, &culling),
        [1, 2, 3],
        "the eye moves into object space"
    );
}

/// With a screen, a meshlet whose sphere falls between two pixel centres
/// drops — so do the meshlets of an instance scaled to nothing — and one a
/// half pixel over, on a centre, stays; without a screen every one stays.
#[test]
fn the_reference_drops_sub_pixel_meshlets_only_with_a_screen() {
    let view = view_towards(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO, false);
    let sized = |radius| Meshlet {
        radius,
        ..meshlet([0.0; 3], [0.0, 0.0, 1.0], 1.0)
    };
    let set = set_of(vec![sized(0.001), sized(0.5)]);
    // The centre lands on the line between two pixel centres of a 64×48
    // target on both axes; 0.5 at distance 5 spans several pixels.
    let screen = MeshletScreen {
        view_proj: view.view_proj,
        size: (64, 48),
    };
    let tested = view.with_screen(screen);
    assert_eq!(kept(&set, Mat4::IDENTITY, &tested), [1]);
    assert_eq!(kept(&set, Mat4::IDENTITY, &view), [0, 1], "no pixel test");
    // Half a pixel is 1/64 (1/48) of NDC: 5/64 (5/48) at distance 5.
    let on_centre = Mat4::from_translation(Vec3::new(5.0 / 64.0, 5.0 / 48.0, 0.0));
    assert_eq!(kept(&set, on_centre, &tested), [0, 1]);
    let collapsed = Mat4::from_scale(Vec3::ZERO);
    assert_eq!(kept(&set, collapsed, &tested), Vec::<u32>::new());
    assert_eq!(kept(&set, collapsed, &view), [0, 1]);
}

#[test]
fn the_reference_sorts_the_pairs_of_every_listed_level() {
    let view = view_towards(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO, false);
    let mut set = set_of(vec![meshlet([0.0; 3], [0.0; 3], 1.0); 3]);
    set.levels = vec![0..2, 2..3];
    let models = [Mat4::IDENTITY; 3];
    let pairs = meshlet_cull_reference(&set, &models, &[vec![2, 0], vec![1]], &view);
    let expected = [(0, 0), (0, 1), (1, 2), (2, 0), (2, 1)]
        .map(|(object, meshlet)| MeshletPair { object, meshlet });
    assert_eq!(pairs, expected);
    assert!(
        meshlet_cull_reference(&set, &models, &[vec![0]], &view)
            .iter()
            .all(|pair| pair.meshlet < 2),
        "unlisted levels draw nothing"
    );
}

#[test]
fn ties_are_the_pairs_at_a_threshold() {
    let view = view_towards(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO, false);
    let at = |x: f32| set_of(vec![meshlet([x, 0.0, 0.0], [0.0, 0.0, 1.0], 1.0)]);
    let keeps = |x: f32| !kept(&at(x), Mat4::IDENTITY, &view).is_empty();
    let ties = |x: f32| meshlet_cull_ties(&at(x), &[Mat4::IDENTITY], &[vec![0]], &view).len();
    // Bisect the right plane's threshold down to neighbouring floats.
    let (mut inside, mut outside) = (0.0, 40.0);
    for _ in 0..BISECTION_STEPS {
        let middle = (inside + outside) * 0.5;
        if keeps(middle) {
            inside = middle;
        } else {
            outside = middle;
        }
    }
    assert!(keeps(inside) && !keeps(outside));
    assert_eq!(ties(inside), 1, "the last kept position is a tie");
    assert_eq!(ties(outside), 1, "so is the first dropped one");
    assert_eq!(ties(0.0) + ties(40.0), 0, "clear verdicts are no ties");
}

/// Halvings that take a bisection over 40 units to neighbouring floats.
const BISECTION_STEPS: usize = 48;

#[test]
fn long_levels_split_into_chunks_of_the_row_limit() {
    let chunks = |meshlets: std::ops::Range<u32>, rows| -> Vec<_> {
        meshlet_chunks(&meshlets, rows).collect()
    };
    assert_eq!(chunks(10..17, 3), [10..13, 13..16, 16..17]);
    assert_eq!(chunks(10..16, 3), [10..13, 13..16]);
    assert_eq!(chunks(0..4, u32::MAX), std::slice::from_ref(&(0..4)));
    assert_eq!(chunks(0..2, 0), [0..1, 1..2], "at least one row");
    assert!(
        chunks(5..5, 3).is_empty(),
        "an empty level dispatches nothing"
    );
    // No chunk passes the end, even at the top of the range.
    let top = u32::MAX - 2..u32::MAX;
    assert_eq!(chunks(top.clone(), 2), std::slice::from_ref(&top));
}
