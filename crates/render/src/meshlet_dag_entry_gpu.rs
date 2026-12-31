//! Headless gates of the custom-entry meshlet draw (#385): a
//! registered GPU-skinned entry whose mesh carries the shared
//! cluster DAG draws its kept meshlets through the skinned indirect
//! pipelines — at slot 0, at nonzero slots with per-entry palettes,
//! and with static poses skipping the refit across meshes. The
//! fixture is the posed gate's ([`super::meshlet_dag_posed_gpu`]);
//! the entry construction is the animated gate's
//! ([`super::meshlet_dag_animated_gpu::animated_entry`]).

use glam::{Mat4, Vec3};
use ornis_core::Entity;

use super::indirect_draw_gpu::offscreen_frame;
use super::meshlet_dag_animated_gpu::{GateRig, animated_entry};
use super::meshlet_dag_gpu::bench_device;
use super::meshlet_dag_posed_gpu::{PosedFixture, gate_renderer, posed_fixture, stretch_palette};
use super::meshlet_draw_gpu::camera_vp;
use super::{InstanceData, Renderer3D, StagedCustomMesh, custom_draw_items};
use crate::extraction::CustomMeshEntry;
use crate::mesh::sphere_soup;
use crate::meshlet_cull::DagWalkMode;

/// One frame of the staged custom entries through the g-buffer: the
/// custom's instance uploaded at slot 0, the batch prepared over no
/// instances (a custom never belongs to the batch), the customs
/// drawn from `custom_draw_items` at base 0.
fn entry_frame(
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    renderer: &Renderer3D,
    staged: &[StagedCustomMesh],
    instance: InstanceData,
    vp: Mat4,
) -> Vec<u8> {
    renderer.upload_instances(device, queue, &[instance]);
    assert!(
        renderer.prepare_indirect_batch_frame(device, queue, vp, 0, &staged[0].mesh),
        "the compaction is armed"
    );
    let customs = custom_draw_items(staged, 0);
    offscreen_frame(device, queue, renderer, |encoder, g| {
        renderer.render_gbuffer_with_custom(device, encoder, g, &staged[0].mesh, 0, &customs);
    })
}

/// Both joints at one translation: a rigid palette (the fixture's
/// hard weights shear the joint seam under any relative transform).
fn rigid_palette(translation: Vec3) -> Vec<[[f32; 4]; 4]> {
    vec![Mat4::from_translation(translation).to_cols_array_2d(); 2]
}

/// The two-mesh rig of the multi-entry gates: entities 9 and 10
/// identity-staged over two soups, both meshes bind-shared with
/// the fixture DAG and both entities registered for it, so a
/// restage with palettes refreshes both meshes' records.
fn bind_shared_pair(
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    renderer: &Renderer3D,
    fixture: &PosedFixture,
) {
    let identity = vec![Mat4::IDENTITY.to_cols_array_2d(); 2];
    let entries: Vec<_> = [9, 10]
        .iter()
        .map(|&entity| pair_entry(entity, identity.clone(), fixture))
        .collect();
    let staged = renderer.stage_custom_meshes_at(device, queue, &entries, &[], 0);
    for (entity, staged_mesh) in [Entity::new(9), Entity::new(10)].iter().zip(&staged) {
        assert!(
            renderer.set_shared_cluster_dag(device, &staged_mesh.mesh, &fixture.dag),
            "the bind DAG takes"
        );
        renderer.share_entry_cluster_dag(*entity, fixture.dag.clone());
    }
}

/// One entry of the two-mesh rig over a fresh soup under `palette`.
fn pair_entry(entity: u32, palette: Vec<[[f32; 4]; 4]>, fixture: &PosedFixture) -> CustomMeshEntry {
    animated_entry(
        Entity::new(entity),
        &sphere_soup(1.0, 64, 48),
        &fixture.joints,
        &fixture.weights,
        palette,
    )
}

/// Foreground pixels of `pixels` against the rendered `empty`
/// frame's (the mannequin gate's measure: lighting and composite
/// can paint the background, so a corner pixel proves nothing).
fn foreground(pixels: &[u8], empty: &[u8]) -> usize {
    pixels
        .chunks_exact(4)
        .zip(empty.chunks_exact(4))
        .filter(|(pixel, background)| pixel[..3] != background[..3])
        .count()
}

/// The meshlet entry draw (#385): a registered GPU-skinned entry
/// whose mesh carries the shared cluster DAG draws its kept
/// meshlets through the skinned indirect pipelines once the
/// staging refresh posed the shared records from its palette —
/// the meshlet path proven taken (recorded), the frame a real
/// render (foreground over the empty frame), the walk and flat
/// selections agreeing pixel for pixel, and the palette reaching
/// the meshlet path (the stretched frame differs from the bind
/// frame). Pixel parity against the whole draw is deliberately
/// not asserted: the DAG cut draws simplified parents the finest
/// whole draw does not have (the posed pair oracles cover the
/// selection itself). The stretch palette is the posed gate's:
/// the hard-weight seam is exactly what the posed records bound.
#[test]
fn entry_meshlet_draw_takes_the_registered_dag() {
    let name = "entry_meshlet_draw_takes_the_registered_dag";
    let Some((device, queue)) = bench_device(name) else {
        return;
    };
    let rig = GateRig::new(&device, &queue, 9);
    let identity = GateRig::identity();
    let staged = rig.stage((&device, &queue), identity);
    rig.share_bind(&device, &staged.mesh, "the bind DAG takes");
    rig.register(rig.entity);
    let frame_with = |palette: Vec<[[f32; 4]; 4]>| {
        let entries = vec![rig.entry(palette)];
        let staged = rig
            .renderer
            .stage_custom_meshes_at(&device, &queue, &entries, &[], 0);
        rig.renderer.stage_entry_candidates(&entries, &staged);
        let pixels = entry_frame(
            (&device, &queue),
            &rig.renderer,
            &staged,
            entries[0].instance,
            rig.vp,
        );
        assert_eq!(
            rig.renderer.entry_meshlet_draws_recorded(),
            1,
            "the entry took the meshlet path"
        );
        pixels
    };
    let stretched = frame_with(stretch_palette());
    let empty = offscreen_frame(&device, &queue, &rig.renderer, |encoder, g| {
        rig.renderer
            .render_gbuffer(&device, encoder, g, &staged.mesh, 0);
    });
    assert!(
        foreground(&stretched, &empty) > 0,
        "the meshlet frame renders the entry"
    );
    rig.renderer.set_meshlet_dag_walk(DagWalkMode::Flat);
    let entries = vec![rig.entry(stretch_palette())];
    let staged = rig
        .renderer
        .stage_custom_meshes_at(&device, &queue, &entries, &[], 0);
    rig.renderer.stage_entry_candidates(&entries, &staged);
    let flat = entry_frame(
        (&device, &queue),
        &rig.renderer,
        &staged,
        entries[0].instance,
        rig.vp,
    );
    assert_eq!(
        rig.renderer.entry_meshlet_draws_recorded(),
        1,
        "the flat entry took the meshlet path"
    );
    assert_eq!(flat, stretched, "flat and walk entry draws agree");
    let bind = frame_with(GateRig::identity());
    let diffs = stretched.iter().zip(&bind).filter(|(a, b)| a != b).count();
    assert!(diffs > 0, "the palette reaches the meshlet path");
}

/// Two registered entries over two meshes at per-object slots 0
/// and 1: both take the meshlet path (recorded 2), both spheres
/// reach the frame at whole-draw level (a slot the record cannot
/// bind would drop its sphere), and swapping the palettes
/// between the slots moves the spheres (each slot's palette and
/// record bind their own entry).
#[test]
fn entry_meshlet_draws_at_nonzero_slots() {
    let name = "entry_meshlet_draws_at_nonzero_slots";
    let Some((device, queue)) = bench_device(name) else {
        return;
    };
    let fixture = posed_fixture();
    let renderer = gate_renderer(&device, &queue, DagWalkMode::Walk);
    let vp = camera_vp();
    bind_shared_pair((&device, &queue), &renderer, &fixture);
    // The second entry sits beside the first: concentric instances
    // would make a palette swap invisible (the same two deformed
    // spheres, redrawn).
    let make = |entity: u32, palette: Vec<[[f32; 4]; 4]>| {
        let mut entry = pair_entry(entity, palette, &fixture);
        if entity == 10 {
            entry.instance.model_matrix = Mat4::from_translation(Vec3::new(2.3, 0.25, 0.0));
        }
        entry
    };
    let first = rigid_palette(Vec3::new(0.3, 0.12, 0.0));
    let second = rigid_palette(Vec3::new(-0.55, -0.1, 0.2));
    let frame_both = |palettes: [Vec<[[f32; 4]; 4]>; 2], culled: bool| {
        renderer.set_meshlet_culling(culled);
        let entries = vec![make(9, palettes[0].clone()), make(10, palettes[1].clone())];
        let staged = renderer.stage_custom_meshes_at(&device, &queue, &entries, &[], 0);
        renderer.stage_entry_candidates(&entries, &staged);
        let instances = [entries[0].instance, entries[1].instance];
        renderer.upload_instances(&device, &queue, &instances);
        assert!(
            renderer.prepare_indirect_batch_frame(&device, &queue, vp, 0, &staged[0].mesh),
            "the compaction is armed"
        );
        let customs = custom_draw_items(&staged, 0);
        offscreen_frame(&device, &queue, &renderer, |encoder, g| {
            renderer.render_gbuffer_with_custom(&device, encoder, g, &staged[0].mesh, 0, &customs);
        })
    };
    let meshlet = frame_both([first.clone(), second.clone()], true);
    assert_eq!(
        renderer.entry_meshlet_draws_recorded(),
        2,
        "both entries took the meshlet path"
    );
    let whole = frame_both([first.clone(), second.clone()], false);
    assert_eq!(
        renderer.entry_meshlet_draws_recorded(),
        0,
        "the whole draw records no entry meshlets"
    );
    let corner = |pixels: &[u8]| {
        let background = &pixels[0..4];
        pixels
            .chunks_exact(4)
            .filter(|pixel| pixel[..3] != background[..3])
            .count()
    };
    let (meshlet_fg, whole_fg) = (corner(&meshlet), corner(&whole));
    assert!(
        meshlet_fg * 4 >= whole_fg * 3,
        "both spheres reach the meshlet frame: {meshlet_fg} vs whole {whole_fg}"
    );
    let swapped = frame_both([second, first], true);
    assert_eq!(
        renderer.entry_meshlet_draws_recorded(),
        2,
        "both entries took the meshlet path (swapped)"
    );
    let diffs = meshlet.iter().zip(&swapped).filter(|(a, b)| a != b).count();
    assert!(diffs > 0, "each slot's palette binds its own entry");
}

/// Two registered meshes at static poses: the refresh cache holds
/// per mesh, so restaging the identical poses refits nothing —
/// a global clear would refit both meshes on every frame (each
/// mesh's refresh forgetting the other's pose).
#[test]
fn static_poses_skip_the_refit_across_meshes() {
    let name = "static_poses_skip_the_refit_across_meshes";
    let Some((device, queue)) = bench_device(name) else {
        return;
    };
    let fixture = posed_fixture();
    let renderer = gate_renderer(&device, &queue, DagWalkMode::Walk);
    bind_shared_pair((&device, &queue), &renderer, &fixture);
    let make = |entity: u32, palette: Vec<[[f32; 4]; 4]>| pair_entry(entity, palette, &fixture);
    let first = rigid_palette(Vec3::new(0.3, 0.12, 0.0));
    let second = rigid_palette(Vec3::new(-0.55, -0.1, 0.2));
    let stage_pair = |renderer: &Renderer3D| {
        let entries = vec![make(9, first.clone()), make(10, second.clone())];
        renderer.stage_custom_meshes_at(&device, &queue, &entries, &[], 0);
    };
    stage_pair(&renderer);
    assert_eq!(
        renderer.posed_meshlet_uploads(),
        2,
        "both meshes posed once"
    );
    stage_pair(&renderer);
    assert_eq!(
        renderer.posed_meshlet_uploads(),
        2,
        "static poses refit nothing"
    );
    stage_pair(&renderer);
    assert_eq!(renderer.posed_meshlet_uploads(), 2, "and again");
}
