//! Headless GPU pixel gates for the meshlet draw of the shared batch (#235,
//! stage 2b, [`Renderer3D::set_meshlet_culling`]).
//!
//! The batch is a three-level LOD sphere on the GPU compaction path
//! (`set_indirect_draw`). With meshlet culling on, the g-buffer draws only
//! the meshlets inside the frustum and facing the eye, through the meshlet
//! vertex entry that pulls the vertices from storage — and must render
//! bit-identical pixels to the instance draw of the same frame:
//!
//! * a field with spheres straddling the frame edges (meshlets outside the
//!   frustum), behind the eye, at every level, mirrored (no cone test),
//!   and non-uniformly scaled and rotated;
//! * a field keeping more meshlets than a new output holds: the first
//!   frames drop the overflow, the readback reports it, and the grown
//!   output then draws every kept meshlet.
//!
//! The meshlets of a mesh they do not belong to change the pixels: the
//! premise that the gates compare the meshlet draw, not a fallback.

#![cfg(feature = "test-util")]

#[allow(dead_code)]
mod common;

use common::cull_scene::{
    camera_vp, frame_spec, gray_material, instance_from, make_instance, on_screen, render_batch,
};
use glam::{Mat4, Quat, Vec3};
use ornis_assets::meshlets::MeshletSet;
use ornis_assets::scene::{LightDesc, ShadowCast};
use ornis_core::units::UnitVec3;
use ornis_render::gpu_culling::LevelRanges;
use ornis_render::{
    InstanceData, LodSelection, Mesh, Renderer3D, SINGLE_SAMPLE_COUNT, create_sphere_lods,
    sphere_lod_chain, sphere_lod_meshlets,
};

/// Tessellation of the finest level (24 × 16, then 12 × 8 and 6 × 4).
const TESSELLATION: (u32, u32) = (24, 16);
/// Level boundaries of the field: the near spheres draw level 0, the
/// 30 m ones level 1, the 60 m ones level 2.
const FIELD_LOD: LodSelection = LodSelection {
    screen_sizes: [0.15, 0.05, 0.02],
    hysteresis: 0.0,
};
/// Frames of a meshlet run: the third reads the first readback back.
const FRAMES: usize = 4;
/// Frames of the overflow run: an overflowed readback, the growth, and a
/// readback of the grown output.
const GROWTH_FRAMES: usize = 6;
/// Columns and rows of the dense field.
const DENSE: (usize, usize) = (40, 25);

/// The batch mesh of every gate.
fn sphere(device: &wgpu::Device) -> Mesh {
    create_sphere_lods(device, 1.0, &sphere_lod_chain(TESSELLATION))
}

/// The meshlets of [`sphere`].
fn sphere_meshlets() -> MeshletSet {
    sphere_lod_meshlets(1.0, &sphere_lod_chain(TESSELLATION))
}

/// The field of the first gate (see the crate docs).
fn field() -> Vec<InstanceData> {
    let mut instances = vec![
        make_instance(Vec3::ZERO, 1.5),
        make_instance(Vec3::new(2.5, 0.5, -1.0), 1.0),
        make_instance(on_screen(-1.0, 0.0, 6.0), 1.5),
        make_instance(on_screen(1.0, 0.3, 6.0), 1.5),
        make_instance(on_screen(0.2, 1.0, 7.0), 1.2),
        make_instance(on_screen(-0.5, 0.6, 30.0), 1.5),
        make_instance(on_screen(0.6, 0.6, 60.0), 1.5),
        make_instance(Vec3::new(0.0, 2.5, 14.0), 1.0),
    ];
    instances.push(instance_from(Mat4::from_scale_rotation_translation(
        Vec3::new(-1.0, 1.0, 1.0),
        Quat::IDENTITY,
        Vec3::new(-2.5, 0.0, 1.0),
    )));
    instances.push(instance_from(Mat4::from_scale_rotation_translation(
        Vec3::new(2.0, 0.5, 1.0),
        Quat::from_rotation_y(0.7),
        Vec3::new(0.5, -1.4, 2.0),
    )));
    instances
}

/// A screen-filling grid of small level-0 spheres.
fn dense_field() -> Vec<InstanceData> {
    let (columns, rows) = DENSE;
    let step = |index: usize, count: usize| (index as f32 + 0.5) / count as f32 * 2.0 - 1.0;
    (0..rows)
        .flat_map(|row| (0..columns).map(move |column| (column, row)))
        .map(|(column, row)| {
            make_instance(
                on_screen(step(column, columns), step(row, rows), 12.0),
                0.12,
            )
        })
        .collect()
}

/// An unshadowed key light (a culled caster would still cast).
fn lights() -> [LightDesc; 1] {
    [LightDesc::Directional {
        direction: UnitVec3::normalize(Vec3::new(0.42, 0.84, 0.3)).expect("non-zero axis"),
        intensity: 1.2,
        color: [1.0, 1.0, 1.0],
        shadow: ShadowCast::Disabled,
    }]
}

/// A renderer on the compaction path under `lod`, with `meshlets`
/// uploaded for the batch and meshlet culling `on` or off.
fn renderer(
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    lod: LodSelection,
    (meshlets, on): (&MeshletSet, bool),
) -> Renderer3D {
    let renderer = Renderer3D::new(device, &frame_spec().surface_config(), SINGLE_SAMPLE_COUNT);
    renderer.upload_materials(device, queue, &[gray_material()]);
    renderer.set_indirect_draw(true);
    renderer.set_lod_selection(lod);
    renderer.set_meshlet_culling(on);
    assert!(
        renderer.set_shared_meshlets(device, meshlets),
        "the sphere splits"
    );
    renderer
}

/// One frame of `instances` through `renderer`: the upload, the armed
/// compaction (and meshlet staging), then `render_scene`.
fn frame(
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    renderer: &Renderer3D,
    (mesh, instances): (&Mesh, &[InstanceData]),
) -> Vec<u8> {
    renderer.upload_instances(device, queue, instances);
    let batch = (instances.len(), LevelRanges::of(mesh));
    let armed = renderer.profile_prepare_indirect(device, queue, camera_vp(), batch);
    assert!(armed, "the compaction is armed");
    render_batch(device, queue, renderer, (instances, mesh, &lights()))
}

#[test]
fn gpu_parity_meshlet_draw_renders_the_instance_draw_pixels() {
    let Some((_, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let gpu = (&device, &queue);
    let (mesh, set, instances) = (sphere(&device), sphere_meshlets(), field());
    let unculled = renderer(gpu, FIELD_LOD, (&set, false));
    let reference = frame(gpu, &unculled, (&mesh, &instances));
    assert_eq!(unculled.meshlet_stats(), None, "off culls no meshlet");
    let culled = renderer(gpu, FIELD_LOD, (&set, true));
    for index in 0..FRAMES {
        let pixels = frame(gpu, &culled, (&mesh, &instances));
        assert!(pixels == reference, "frame {index}: pixels differ");
    }
    let stats = culled.meshlet_stats().expect("a readback completed");
    let finest = set.level(0).expect("level 0").len();
    assert!(!stats.overflowed(), "{stats:?}");
    assert!(
        stats.kept > 0 && (stats.kept as usize) < instances.len() * finest,
        "some meshlets culled, some kept: {stats:?}"
    );
    let wrong = sphere_lod_meshlets(1.0, &[(8, 6)]);
    let mismatched = renderer(gpu, FIELD_LOD, (&wrong, true));
    let pixels = frame(gpu, &mismatched, (&mesh, &instances));
    assert!(
        pixels != reference,
        "premise: the g-buffer shows the meshlet draw"
    );
}

#[test]
fn gpu_parity_meshlet_draw_grows_the_overflowed_output() {
    let Some((_, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let gpu = (&device, &queue);
    let (mesh, set, instances) = (sphere(&device), sphere_meshlets(), dense_field());
    let unculled = renderer(gpu, LodSelection::OFF, (&set, false));
    let reference = frame(gpu, &unculled, (&mesh, &instances));
    let culled = renderer(gpu, LodSelection::OFF, (&set, true));
    let mut reports = Vec::new();
    let mut pixels = Vec::new();
    for _ in 0..GROWTH_FRAMES {
        pixels = frame(gpu, &culled, (&mesh, &instances));
        reports.extend(culled.meshlet_stats());
    }
    let first = reports.first().expect("a readback completed");
    let last = reports.last().expect("a readback completed");
    assert!(
        first.overflowed(),
        "premise: the field overflows a new output: {first:?}"
    );
    assert!(
        !last.overflowed() && last.capacity > first.capacity && last.kept == first.kept,
        "the output grew to the same kept pairs: {reports:?}"
    );
    assert!(
        pixels == reference,
        "the grown output draws every kept meshlet"
    );
}
