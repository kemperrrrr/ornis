//! Host checks of the meshlet culling (#235): the dispatch record and the
//! meshlet words against the `ornis-gpu-meshlet-cull` kernel's layout, and
//! the CPU reference's verdicts on hand-placed meshlets. The kernel itself
//! is pinned by `tests/meshlet_cull_parity.rs`.

use std::mem::{offset_of, size_of};

use glam::{Mat4, Vec3};
use ornis_assets::meshlets::{MAX_MESHLET_TRIANGLES, MAX_MESHLET_VERTICES, Meshlet, MeshletSet};
use ornis_gpu_meshlet_cull as kernel;

use super::gpu::{DRAW_WORDS, INDEX_COUNT_WORD, SLOT_COUNTER_WORD, WORKGROUP};
use super::reference::{
    self, MeshletPair, meshlet_block, meshlet_cull_reference, meshlet_cull_ties,
};
use super::{
    LEVEL_ARGS_WORDS, LOCAL_BITS, MESHLET_BLOCK_INDICES, MESHLET_SLOT_VERTICES, MESHLET_SLOT_WORDS,
    META_WORDS, MeshletFrame, MeshletParams, MeshletView, PARAMS_WORDS, meshlet_bounds,
    meshlet_chunks, meshlet_words,
};
use crate::gpu_culling::lod::level_args_offset;
use crate::gpu_culling::{INDIRECT_ARGS_WORD_BYTES, INSTANCE_COUNT_WORD};
use crate::mesh::Vertex;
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
        size_of::<MeshletParams>() == (kernel::EYE_FIELD + 1) * VEC4 + kernel::PARAMS_WORDS * WORD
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
    assert!(offset_of!(MeshletParams, capacity) == field(kernel::CAPACITY_FIELD));
    assert!(offset_of!(MeshletParams, backface) == field(kernel::BACKFACE_FIELD));
    assert!(offset_of!(MeshletParams, indices) == field(kernel::INDICES_FIELD));
    assert!(offset_of!(MeshletParams, record) == field(kernel::RECORD_FIELD));
    assert!(offset_of!(MeshletParams, group_limit) == field(kernel::GROUP_LIMIT_FIELD));
    assert!(MESHLET_SLOT_VERTICES == kernel::MAX_VERTICES);
    assert!(MAX_MESHLET_VERTICES == kernel::MAX_VERTICES as usize);
    assert!(MAX_MESHLET_TRIANGLES == kernel::MAX_TRIANGLES as usize);
    assert!(MESHLET_BLOCK_INDICES == kernel::BLOCK_INDICES);
    assert!(MESHLET_SLOT_WORDS == kernel::SLOT_WORDS);
    assert!(META_WORDS == kernel::META_WORDS as usize);
    assert!(LOCAL_BITS == kernel::LOCAL_BITS);
    assert!(
        kernel::BOUNDS_WORDS == 8,
        "`meshlet_bounds` writes eight floats"
    );
    assert!(INDEX_COUNT_WORD == kernel::INDEX_COUNT_WORD as usize);
    assert!(SLOT_COUNTER_WORD == kernel::SLOT_COUNTER_WORD as usize);
    assert!(SLOT_COUNTER_WORD < DRAW_WORDS);
    assert!(
        WORKGROUP == kernel::WORKGROUP,
        "`cs_main_meshlet` runs 64 threads"
    );
    assert!(reference::SPHERE_SLACK.to_bits() == kernel::SPHERE_SLACK.to_bits());
    assert!(reference::ROUNDING.to_bits() == kernel::ROUNDING.to_bits());
    assert!(reference::CONE_SLACK.to_bits() == kernel::CONE_SLACK.to_bits());
    // The g-buffer's meshlet vertex entry (stage 2b) pulls `Vertex`es as
    // floats at the offsets of `ornis_gpu_gbuffer::meshlet` (a separate
    // shader crate, not linkable next to `ornis-gpu-pbr`: mirrored here).
    assert!(size_of::<Vertex>() == float(VERTEX_FLOATS));
    assert!(offset_of!(Vertex, position) == 0);
    assert!(offset_of!(Vertex, normal) == float(NORMAL_FLOAT));
    assert!(offset_of!(Vertex, uv) == float(UV_FLOAT));
    assert!(offset_of!(Vertex, tangent) == float(TANGENT_FLOAT));
    assert!(offset_of!(Vertex, handedness) == float(HANDEDNESS_FLOAT));
};

/// `ornis_gpu_gbuffer::meshlet::VERTEX_FLOATS`.
const VERTEX_FLOATS: usize = 13;
/// `ornis_gpu_gbuffer::meshlet::NORMAL_FLOAT`.
const NORMAL_FLOAT: usize = 3;
/// `ornis_gpu_gbuffer::meshlet::UV_FLOAT`.
const UV_FLOAT: usize = 6;
/// `ornis_gpu_gbuffer::meshlet::TANGENT_FLOAT`.
const TANGENT_FLOAT: usize = 8;
/// `ornis_gpu_gbuffer::meshlet::HANDEDNESS_FLOAT`.
const HANDEDNESS_FLOAT: usize = 11;

/// Bytes of `count` `f32`s.
const fn float(count: usize) -> usize {
    count * size_of::<f32>()
}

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

#[test]
fn the_level_record_matches_the_kernel_layout() {
    let view = view_towards(Vec3::new(1.0, 2.0, 3.0), Vec3::ZERO, true);
    let frame = MeshletFrame::new(&view, 100, 50);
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
    assert_eq!(at(kernel::CAPACITY_FIELD), 50);
    assert_eq!(at(kernel::BACKFACE_FIELD), 1);
    assert_eq!(
        at(kernel::INDICES_FIELD),
        50 * MESHLET_SLOT_WORDS,
        "the blocks follow the slot records"
    );
    let eye = &words[kernel::EYE_FIELD * VEC4 / WORD..][..4];
    assert_eq!(eye, [1.0_f32, 2.0, 3.0, 0.0].map(f32::to_bits));
    assert_eq!(at(kernel::RECORD_FIELD), 0, "the first record");
    assert_eq!(
        at(kernel::GROUP_LIMIT_FIELD),
        65_535,
        "the limit every device supports"
    );
    assert_eq!(
        LEVEL_ARGS_WORDS as u64 * INDIRECT_ARGS_WORD_BYTES,
        level_args_offset(1)
    );
}

#[test]
fn the_meshlet_words_follow_the_kernel_layout() {
    let (positions, indices) = crate::mesh::sphere_soup(1.0, 16, 12);
    let mut set = MeshletSet::default();
    set.push_level(&positions, &indices, 10);
    let words = meshlet_words(&set);
    let records = set.meshlets.len() * META_WORDS;
    assert_eq!(
        words.len(),
        records + set.triangles.len() + set.vertices.len()
    );
    for (meshlet, record) in set.meshlets.iter().zip(words.chunks_exact(META_WORDS)) {
        let vertices = record[kernel::VERTEX_WORD as usize] as usize;
        let count = record[kernel::VERTEX_COUNT_WORD as usize] as usize;
        assert_eq!(
            &words[vertices..][..count],
            &set.vertices[meshlet.vertex_offset as usize..][..count]
        );
        let triangles = record[kernel::TRIANGLE_WORD as usize] as usize;
        let count = record[kernel::TRIANGLE_COUNT_WORD as usize] as usize;
        let unpacked: Vec<[u8; 3]> = words[triangles..][..count]
            .iter()
            .map(|&word| [0, 1, 2].map(|corner| (word >> (corner * LOCAL_BITS)) as u8))
            .collect();
        assert_eq!(
            unpacked,
            &set.triangles[meshlet.triangle_offset as usize..][..count]
        );
    }
    let bounds = meshlet_bounds(&set);
    assert_eq!(
        bounds.len(),
        set.meshlets.len() * kernel::BOUNDS_WORDS as usize
    );
    assert_eq!(bounds[3].to_bits(), set.meshlets[0].radius.to_bits());
    assert_eq!(bounds[7].to_bits(), set.meshlets[0].cone_cutoff.to_bits());
}

#[test]
fn the_block_holds_only_the_meshlets_triangles() {
    let (positions, indices) = crate::mesh::sphere_soup(1.0, 4, 3);
    let mut set = MeshletSet::default();
    set.push_level(&positions, &indices, 0);
    let block = meshlet_block(&set, 0, 3);
    let triangles = set.meshlets[0].triangle_count as usize;
    assert!(triangles < MAX_MESHLET_TRIANGLES, "a short meshlet");
    assert_eq!(block.len(), triangles * 3, "no padding");
    assert!(block.len() <= MESHLET_BLOCK_INDICES as usize);
    let first = 3 * MESHLET_SLOT_VERTICES;
    assert!(
        block
            .iter()
            .all(|&index| (first..first + MESHLET_SLOT_VERTICES).contains(&index))
    );
    assert_eq!(block[0], first + u32::from(set.triangles[0][0]));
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
