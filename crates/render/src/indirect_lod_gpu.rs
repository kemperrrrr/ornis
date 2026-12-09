//! Headless gate of the mesh LOD on the indirect path (#126): a culler
//! with LOD regions sorts the kept instances into levels, and the g-buffer
//! draws each level's index range over its region. With every instance on
//! the second level, the frame must match the direct draw of a mesh that
//! holds only that level's sphere — the level's first index, base vertex
//! and region offset all land where they should.

use super::indirect_draw_gpu::{offscreen_frame, setup_scene, surface_config};
use super::{Renderer3D, test_util};
use crate::gpu_culling::lod::{level_args_bytes, level_args_offset};
use crate::gpu_culling::{Culler, LevelRanges};
use crate::lod::LodSelection;
use crate::mesh::{create_sphere, create_sphere_lods};

/// Tessellations of the two-level sphere; the reference mesh is the second.
const CHAIN: [(u32, u32); 2] = [(24, 16), (12, 8)];

/// A boundary at a projected size no sphere reaches: every kept instance
/// draws level 1.
const COARSE: LodSelection = LodSelection {
    screen_sizes: [100.0, 0.0, 0.0],
    hysteresis: 0.0,
};

/// `u32` words between the args records of two levels.
const LEVEL_WORDS: usize = (level_args_offset(1) / 4) as usize;

/// The probe frame through the LOD culler, with the instance counts of
/// both levels' args records.
fn lod_frame(device: &wgpu::Device, queue: &wgpu::Queue) -> Option<(Vec<u8>, [u32; 2])> {
    let renderer = Renderer3D::new(device, &surface_config(), 1);
    let (_, instances, view_proj) = setup_scene(device, queue, &renderer, false, false);
    let mesh = create_sphere_lods(device, 1.0, &CHAIN);
    let coarse = create_sphere(device, 1.0, CHAIN[1].0, CHAIN[1].1);
    let staged = instances.len() as u32;
    let culler = Culler::try_new_lod(device, staged, 2).expect("scene is non-empty");
    culler.set_lod(COARSE, LevelRanges::of(&mesh));
    culler
        .compact(queue, &view_proj, mesh.num_indices, &instances)
        .expect("scene fits the capacity");
    let pixels = offscreen_frame(device, queue, &renderer, |encoder, g| {
        renderer.render_gbuffer_indirect(device, encoder, g, &mesh, &culler);
        renderer.render_shadows(device, encoder, &coarse, staged);
    });
    assert_eq!(culler.drawn_levels(), 2, "both levels are drawn");
    let args = crate::read_bytes_back(device, queue, &culler.args_buffer, level_args_bytes(2))?;
    let words: Vec<u32> = bytemuck::pod_collect_to_vec(&args);
    Some((pixels, [words[1], words[LEVEL_WORDS + 1]]))
}

/// The direct reference: the second level's sphere alone, every instance.
fn reference_frame(device: &wgpu::Device, queue: &wgpu::Queue) -> Vec<u8> {
    let renderer = Renderer3D::new(device, &surface_config(), 1);
    let (_, instances, _) = setup_scene(device, queue, &renderer, false, false);
    let coarse = create_sphere(device, 1.0, CHAIN[1].0, CHAIN[1].1);
    let staged = instances.len() as u32;
    offscreen_frame(device, queue, &renderer, |encoder, g| {
        renderer.render_gbuffer(device, encoder, g, &coarse, staged);
        renderer.render_shadows(device, encoder, &coarse, staged);
    })
}

#[test]
fn indirect_lod_draws_the_level_range_of_its_region() {
    let Some((device, queue)) = test_util::try_device() else {
        eprintln!("SKIPPED (indirect_lod_draws_the_level_range_of_its_region): no wgpu adapter");
        return;
    };
    let Some((pixels, counts)) = lod_frame(&device, &queue) else {
        return;
    };
    assert_eq!(counts, [0, 2], "both on-screen spheres draw level 1");
    let reference = reference_frame(&device, &queue);
    assert!(
        reference.iter().any(|channel| *channel > 0),
        "scene must render something"
    );
    assert_eq!(
        pixels, reference,
        "level 1 of the LOD mesh must draw like the coarse sphere"
    );
}
