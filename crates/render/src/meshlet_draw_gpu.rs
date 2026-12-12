//! Headless pixel gates of the meshlet draw of the shared batch (#235,
//! stage 2b, [`Renderer3D::set_meshlet_culling`]).
//!
//! The batch is a three-level LOD sphere on the armed GPU compaction
//! (`set_indirect_draw`, the production prepare and `render_gbuffer_with_custom`).
//! With meshlet culling on, the g-buffer draws only the meshlets inside
//! the frustum and facing the eye, through the meshlet vertex entry that
//! pulls the vertices from storage, and must render the pixels of the
//! instance draw of the same frame:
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

use glam::{Mat4, Quat, Vec3};
use ornis_assets::meshlets::MeshletSet;
use ornis_assets::scene::{LightDesc, ShadowCast};
use ornis_core::units::UnitVec3;

use super::indirect_draw_gpu::{offscreen_frame, surface_config};
use super::{InstanceData, MaterialIdx, Renderer3D, test_util};
use crate::gpu_culling::LevelRanges;
use crate::lod::LodSelection;
use crate::mesh::{Mesh, create_sphere_lods, sphere_lod_chain, sphere_lod_meshlets};

/// Tessellation of the finest level (24 × 16, then 12 × 8 and 6 × 4).
const TESSELLATION: (u32, u32) = (24, 16);
/// Level boundaries of the field: the near spheres draw level 0, the
/// 30 m one level 1, the 60 m one level 2.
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
const DENSE: (usize, usize) = (50, 30);
/// Eye of the probe camera.
const EYE: [f32; 3] = [0.0, 2.5, 9.0];
/// Target of the probe camera.
const TARGET: [f32; 3] = [0.5, 0.0, 0.0];
/// Vertical field of view of the probe camera in degrees.
const FOV_Y_DEGREES: f32 = 55.0;
/// Width over height of the probe frame (320 × 180).
const ASPECT: f32 = 16.0 / 9.0;

/// 55° perspective from [`EYE`] toward [`TARGET`], 0.1–100 m.
fn camera_vp() -> Mat4 {
    let view = glam::camera::rh::view::look_at_mat4(Vec3::from(EYE), Vec3::from(TARGET), Vec3::Y);
    let proj = glam::camera::rh::proj::directx::perspective(
        FOV_Y_DEGREES.to_radians(),
        ASPECT,
        0.1,
        100.0,
    );
    proj * view
}

/// The point `depth` metres down the view axis that projects to
/// `(ndc_x, ndc_y)`.
fn on_screen(ndc_x: f32, ndc_y: f32, depth: f32) -> Vec3 {
    let eye = Vec3::from(EYE);
    let axis = (Vec3::from(TARGET) - eye).normalize();
    let right = axis.cross(Vec3::Y).normalize();
    let up = right.cross(axis);
    let half_height = depth * (FOV_Y_DEGREES / 2.0).to_radians().tan();
    eye + axis * depth + right * (ndc_x * half_height * ASPECT) + up * (ndc_y * half_height)
}

/// The gray instance whose model is `model`.
fn instance(model: Mat4) -> InstanceData {
    InstanceData {
        model_matrix: model,
        normal_matrix: model.inverse().transpose(),
        material_index: MaterialIdx::from_raw(0),
    }
}

/// A uniformly scaled, unrotated instance at `translation`.
fn placed(translation: Vec3, scale: f32) -> InstanceData {
    instance(Mat4::from_scale_rotation_translation(
        Vec3::splat(scale),
        Quat::IDENTITY,
        translation,
    ))
}

/// The field of the first gate (see the module docs).
fn field() -> Vec<InstanceData> {
    vec![
        placed(Vec3::ZERO, 1.5),
        placed(Vec3::new(2.5, 0.5, -1.0), 1.0),
        placed(on_screen(-1.0, 0.0, 6.0), 1.5),
        placed(on_screen(1.0, 0.3, 6.0), 1.5),
        placed(on_screen(0.2, 1.0, 7.0), 1.2),
        placed(on_screen(-0.5, 0.6, 30.0), 1.5),
        placed(on_screen(0.6, 0.6, 60.0), 1.5),
        placed(Vec3::new(0.0, 2.5, 14.0), 1.0),
        instance(Mat4::from_scale_rotation_translation(
            Vec3::new(-1.0, 1.0, 1.0),
            Quat::IDENTITY,
            Vec3::new(-2.5, 0.0, 1.0),
        )),
        instance(Mat4::from_scale_rotation_translation(
            Vec3::new(2.0, 0.5, 1.0),
            Quat::from_rotation_y(0.7),
            Vec3::new(0.5, -1.4, 2.0),
        )),
    ]
}

/// A screen-filling grid of small level-0 spheres.
fn dense_field() -> Vec<InstanceData> {
    let (columns, rows) = DENSE;
    let step = |index: usize, count: usize| (index as f32 + 0.5) / count as f32 * 2.0 - 1.0;
    (0..rows)
        .flat_map(|row| (0..columns).map(move |column| (column, row)))
        .map(|(column, row)| {
            placed(
                on_screen(step(column, columns), step(row, rows), 12.0),
                0.12,
            )
        })
        .collect()
}

/// A renderer on the compaction path under `lod`, lit by an unshadowed
/// key light, with `meshlets` uploaded for the batch and meshlet culling
/// `on` or off.
fn renderer(
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    lod: LodSelection,
    (meshlets, on): (&MeshletSet, bool),
) -> Renderer3D {
    let renderer = Renderer3D::new(device, &surface_config(), 1);
    let mut gray = ornis_core::OpenPBRMaterial::dielectric();
    gray.base.color_rgb([0.8, 0.8, 0.8]);
    gray.specular.roughness(0.5);
    renderer.upload_materials(device, queue, &[gray]);
    renderer.set_camera(queue, &camera_vp().to_cols_array_2d(), EYE);
    let key = LightDesc::Directional {
        direction: UnitVec3::normalize(Vec3::new(0.42, 0.84, 0.3)).expect("non-zero axis"),
        intensity: 1.2,
        color: [1.0, 1.0, 1.0],
        shadow: ShadowCast::Disabled,
    };
    renderer.set_lights(queue, [0.05, 0.05, 0.08], &[key]);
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
/// compaction (and the meshlet staging), then the routed g-buffer pass.
fn frame(
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    renderer: &Renderer3D,
    (mesh, instances): (&Mesh, &[InstanceData]),
) -> Vec<u8> {
    renderer.upload_instances(device, queue, instances);
    renderer.stage_batch_inputs(camera_vp(), instances.len());
    renderer.prepare_indirect_batch(device, queue, LevelRanges::of(mesh));
    assert!(renderer.indirect_batch_ready(), "the compaction is armed");
    let count = instances.len() as u32;
    offscreen_frame(device, queue, renderer, |encoder, g| {
        renderer.render_gbuffer_with_custom(device, encoder, g, mesh, count, &[]);
    })
}

#[test]
fn meshlet_draw_renders_the_instance_draw_pixels() {
    let Some((device, queue)) = test_util::try_device() else {
        eprintln!("SKIPPED (meshlet_draw_renders_the_instance_draw_pixels): no wgpu adapter");
        return;
    };
    let gpu = (&device, &queue);
    let chain = sphere_lod_chain(TESSELLATION);
    let mesh = create_sphere_lods(&device, 1.0, &chain);
    let (set, instances) = (sphere_lod_meshlets(1.0, &chain), field());
    let unculled = renderer(gpu, FIELD_LOD, (&set, false));
    let reference = frame(gpu, &unculled, (&mesh, &instances));
    assert!(
        reference.iter().any(|&channel| channel > 0),
        "the field renders"
    );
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
fn meshlet_draw_grows_the_overflowed_output() {
    let Some((device, queue)) = test_util::try_device() else {
        eprintln!("SKIPPED (meshlet_draw_grows_the_overflowed_output): no wgpu adapter");
        return;
    };
    let gpu = (&device, &queue);
    let chain = sphere_lod_chain(TESSELLATION);
    let mesh = create_sphere_lods(&device, 1.0, &chain);
    let (set, instances) = (sphere_lod_meshlets(1.0, &chain), dense_field());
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
