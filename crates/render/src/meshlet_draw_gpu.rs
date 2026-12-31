//! Headless pixel gates of the meshlet draw of the shared batch (#235,
//! stage 2b, [`Renderer3D::set_meshlet_culling`]).
//!
//! The batch is a three-level LOD sphere on the armed GPU compaction
//! (`set_indirect_draw`, the production prepare and `render_gbuffer_with_custom`).
//! With meshlet culling on, the g-buffer draws only the level-0 meshlets
//! inside the frustum and facing the eye, an indirect draw per meshlet
//! over its instance list, then the coarser levels whole, and must render
//! the pixels of the instance draw of the same frame:
//!
//! * a field with spheres straddling the frame edges (meshlets outside the
//!   frustum), behind the eye, at every level, mirrored (no cone test),
//!   and non-uniformly scaled and rotated;
//! * a screen-filling field of small spheres: every list fills with many
//!   instances, frame after frame — on the test device (one multi-draw
//!   over every list where the adapter has [`MESHLET_DRAW_FEATURES`]) and
//!   on a device without them (one group and one draw per meshlet, the
//!   WebGPU fallback);
//! * a field of spheres under a pixel across, whose meshlets mostly cover
//!   no pixel centre: the pixel test drops them (fewer kept than the
//!   frustum and cone tests alone keep) without changing a pixel.
//!
//! Every culled frame reports [`MeshletDrawStatus::Drawn`], and meshlets
//! of the right shape over the wrong vertices change the pixels: the
//! premise that the gates compare the meshlet draw, not a fallback. The
//! upload refuses meshlets of another level count, and a batch drawing
//! another mesh than the meshlets' keeps the instance draw.
//!
//! [`MESHLET_DRAW_FEATURES`]: crate::meshlet_cull::MESHLET_DRAW_FEATURES

use glam::{Mat4, Quat, Vec3};
use ornis_assets::meshlets::MeshletSet;
use ornis_assets::scene::{LightDesc, ShadowCast};
use ornis_core::units::UnitVec3;

use super::indirect_draw_gpu::{offscreen_frame, surface_config};
use super::{InstanceData, MaterialIdx, MeshletDrawStatus, Renderer3D, test_util};
use crate::gpu_culling::LevelRanges;
use crate::lod::LodSelection;
use crate::mesh::{Mesh, create_sphere_lods, sphere_lod_chain, sphere_lod_meshlets};
use crate::meshlet_cull::{
    MESHLET_DRAW_FEATURES, MeshletScreen, MeshletStats, MeshletView, meshlet_cull_reference,
};

/// Tessellation of the finest level (24 × 16, then 12 × 8 and 6 × 4).
pub(super) const TESSELLATION: (u32, u32) = (24, 16);
/// Level boundaries of the field: the near spheres draw level 0, the
/// 30 m one level 1, the 60 m one level 2.
pub(super) const FIELD_LOD: LodSelection = LodSelection {
    screen_sizes: [0.15, 0.05, 0.02],
    hysteresis: 0.0,
};
/// Three levels inside the finest level's vertices, numbering the wrong
/// ones: meshlets of the right shape over the wrong vertices.
pub(super) const WRONG_LEVELS: [(u32, u32); 3] = [(12, 8), (6, 4), (6, 4)];
/// Frames of a meshlet run: the third reads the first readback back.
const FRAMES: usize = 4;
/// Columns and rows of the dense field.
const DENSE: (usize, usize) = (50, 30);
/// Scale of the dense field's spheres (about two pixels across at 12 m).
pub(super) const DENSE_SCALE: f32 = 0.12;
/// Scale of the tiny field's spheres (under a pixel across at 12 m).
pub(super) const TINY_SCALE: f32 = 0.03;
/// Eye of the probe camera.
pub(super) const EYE: [f32; 3] = [0.0, 2.5, 9.0];
/// Target of the probe camera.
pub(super) const TARGET: [f32; 3] = [0.5, 0.0, 0.0];
/// Vertical field of view of the probe camera in degrees.
const FOV_Y_DEGREES: f32 = 55.0;
/// Width over height of the probe frame (320 × 180).
const ASPECT: f32 = 16.0 / 9.0;

/// 55° perspective from [`EYE`] toward [`TARGET`], 0.1–100 m.
pub(super) fn camera_vp() -> Mat4 {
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
pub(super) fn field() -> Vec<InstanceData> {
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

/// A screen-filling grid of level-0 spheres scaled by `scale`.
pub(super) fn dense_field(scale: f32) -> Vec<InstanceData> {
    let (columns, rows) = DENSE;
    let step = |index: usize, count: usize| (index as f32 + 0.5) / count as f32 * 2.0 - 1.0;
    (0..rows)
        .flat_map(|row| (0..columns).map(move |column| (column, row)))
        .map(|(column, row)| {
            placed(
                on_screen(step(column, columns), step(row, rows), 12.0),
                scale,
            )
        })
        .collect()
}

/// The batch mesh of the three-level sphere and its meshlets.
pub(super) fn sphere_batch(device: &wgpu::Device) -> (Mesh, MeshletSet) {
    let chain = sphere_lod_chain(TESSELLATION);
    let mesh = create_sphere_lods(device, 1.0, &chain);
    (mesh, sphere_lod_meshlets(1.0, &chain))
}

/// A renderer on the compaction path under `lod`, lit by an unshadowed
/// key light, with `meshlets` uploaded for the batch `mesh` and meshlet
/// culling (and its stats) `on` or off.
pub(super) fn renderer(
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    lod: LodSelection,
    (mesh, meshlets, on): (&Mesh, &MeshletSet, bool),
) -> Renderer3D {
    let renderer = lit_renderer(device, queue);
    renderer.set_indirect_draw(true);
    renderer.set_lod_selection(lod);
    renderer.set_meshlet_culling(on);
    renderer.set_meshlet_stats(on);
    assert!(
        renderer.set_shared_meshlets(device, mesh, meshlets),
        "the sphere splits"
    );
    renderer
}

/// A neutral, unshadowed renderer shared by the meshlet pixel probes.
pub(super) fn lit_renderer(device: &wgpu::Device, queue: &wgpu::Queue) -> Renderer3D {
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
    renderer
}

/// One frame of `instances` through `renderer`: the upload, the armed
/// compaction (and the meshlet staging), then the routed g-buffer pass.
pub(super) fn frame(
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    renderer: &Renderer3D,
    (mesh, instances): (&Mesh, &[InstanceData]),
) -> Vec<u8> {
    renderer.upload_instances(device, queue, instances);
    renderer.stage_batch_inputs(camera_vp(), instances.len());
    renderer.prepare_indirect_batch(device, queue, LevelRanges::of(mesh), mesh);
    assert!(renderer.indirect_batch_ready(), "the compaction is armed");
    let count = instances.len() as u32;
    offscreen_frame(device, queue, renderer, |encoder, g| {
        renderer.render_gbuffer_with_custom(device, encoder, g, mesh, count, &[]);
    })
}

/// The frame of `instances` (over the batch `mesh`, meshlets `set`)
/// without meshlet culling under `lod`, asserted to render the field.
pub(super) fn unculled_frame(
    gpu: (&wgpu::Device, &wgpu::Queue),
    (mesh, set, instances): (&Mesh, &MeshletSet, &[InstanceData]),
    lod: LodSelection,
) -> Vec<u8> {
    let unculled = renderer(gpu, lod, (mesh, set, false));
    let reference = frame(gpu, &unculled, (mesh, instances));
    assert!(
        reference.iter().any(|&channel| channel > 0),
        "the field renders"
    );
    assert_eq!(unculled.meshlet_stats(), None, "off culls no meshlet");
    assert_eq!(unculled.meshlet_draw_status(), MeshletDrawStatus::Off);
    reference
}

/// [`FRAMES`] frames of `instances` over the batch `mesh` through
/// `culled`, each asserted to report `status` and pixel-identical to
/// `reference`.
pub(super) fn frames_like(
    gpu: (&wgpu::Device, &wgpu::Queue),
    culled: &Renderer3D,
    (mesh, instances): (&Mesh, &[InstanceData]),
    (reference, status): (&[u8], MeshletDrawStatus),
) {
    for index in 0..FRAMES {
        let pixels = frame(gpu, culled, (mesh, instances));
        assert_eq!(culled.meshlet_draw_status(), status, "frame {index}");
        assert!(pixels == reference, "frame {index}: pixels differ");
    }
}

/// The [`unculled_frame`], then [`FRAMES`] frames with meshlet culling,
/// each asserted drawn through the meshlets and pixel-identical to it;
/// the culled run's last readback.
fn culled_like_unculled(
    gpu: (&wgpu::Device, &wgpu::Queue),
    (mesh, set, instances): (&Mesh, &MeshletSet, &[InstanceData]),
    lod: LodSelection,
) -> (Vec<u8>, MeshletStats) {
    let reference = unculled_frame(gpu, (mesh, set, instances), lod);
    let culled = renderer(gpu, lod, (mesh, set, true));
    let expected = (reference.as_slice(), MeshletDrawStatus::Drawn);
    frames_like(gpu, &culled, (mesh, instances), expected);
    let stats = culled.meshlet_stats().expect("a readback completed");
    (reference, stats)
}

#[test]
fn meshlet_draw_renders_the_instance_draw_pixels() {
    let Some((device, queue)) = test_util::try_device() else {
        eprintln!("SKIPPED (meshlet_draw_renders_the_instance_draw_pixels): no wgpu adapter");
        return;
    };
    let gpu = (&device, &queue);
    let (mesh, set) = sphere_batch(&device);
    let instances = field();
    let (reference, stats) = culled_like_unculled(gpu, (&mesh, &set, &instances), FIELD_LOD);
    let finest = set.level(0).expect("level 0").len();
    assert_eq!(
        stats.meshlets as usize, finest,
        "only level 0 draws meshlets, the coarse levels whole: {stats:?}"
    );
    assert!(
        stats.kept > 0 && (stats.kept as usize) < instances.len() * finest,
        "some meshlets culled, some kept: {stats:?}"
    );
    let wrong = sphere_lod_meshlets(1.0, &WRONG_LEVELS);
    let mismatched = renderer(gpu, FIELD_LOD, (&mesh, &wrong, true));
    let pixels = frame(gpu, &mismatched, (&mesh, &instances));
    assert!(
        pixels != reference,
        "premise: the g-buffer shows the meshlet draw"
    );
    let one_level = sphere_lod_meshlets(1.0, &[(8, 6)]);
    assert!(
        !mismatched.set_shared_meshlets(&device, &mesh, &one_level),
        "a level count unlike the mesh's is refused"
    );
}

#[test]
fn meshlet_draw_keeps_the_instance_draw_of_another_mesh() {
    let Some((device, queue)) = test_util::try_device() else {
        eprintln!(
            "SKIPPED (meshlet_draw_keeps_the_instance_draw_of_another_mesh): no wgpu adapter"
        );
        return;
    };
    let gpu = (&device, &queue);
    let chain = sphere_lod_chain(TESSELLATION);
    let (mesh, other) = (
        create_sphere_lods(&device, 1.0, &chain),
        create_sphere_lods(&device, 1.0, &chain),
    );
    let (set, instances) = (sphere_lod_meshlets(1.0, &chain), field());
    let reference = frame(
        gpu,
        &renderer(gpu, FIELD_LOD, (&mesh, &set, false)),
        (&other, &instances),
    );
    let culled = renderer(gpu, FIELD_LOD, (&mesh, &set, true));
    let pixels = frame(gpu, &culled, (&other, &instances));
    let status = culled.meshlet_draw_status();
    assert_eq!(status, MeshletDrawStatus::OtherMesh);
    assert!(pixels == reference, "the instance draw of the other mesh");
}

#[test]
fn meshlet_draw_renders_the_dense_field() {
    let Some((device, queue)) = test_util::try_device() else {
        eprintln!("SKIPPED (meshlet_draw_renders_the_dense_field): no wgpu adapter");
        return;
    };
    dense_field_renders((&device, &queue));
}

#[test]
fn meshlet_draw_renders_the_dense_field_one_draw_per_meshlet() {
    let label = "meshlet_draw_renders_the_dense_field_one_draw_per_meshlet";
    let Some((device, queue)) = crate::headless_device(label, wgpu::Features::empty(), false)
    else {
        return;
    };
    assert!(
        !device.features().contains(MESHLET_DRAW_FEATURES),
        "premise: no multi-draw over the lists"
    );
    dense_field_renders((&device, &queue));
}

/// The dense field culled renders the unculled pixels on `gpu`, its
/// lists holding many instances each and the cone test dropping meshlets.
fn dense_field_renders(gpu: (&wgpu::Device, &wgpu::Queue)) {
    let (mesh, set) = sphere_batch(gpu.0);
    let instances = dense_field(DENSE_SCALE);
    let (_, stats) = culled_like_unculled(gpu, (&mesh, &set, &instances), LodSelection::OFF);
    let finest = set.level(0).expect("level 0").len();
    assert!(
        stats.kept as usize > instances.len(),
        "premise: the lists hold many instances each: {stats:?}"
    );
    assert!(
        (stats.kept as usize) < instances.len() * finest,
        "the cone test drops meshlets: {stats:?}"
    );
}

#[test]
fn meshlet_draw_drops_sub_pixel_meshlets_without_changing_a_pixel() {
    let Some((device, queue)) = test_util::try_device() else {
        eprintln!(
            "SKIPPED (meshlet_draw_drops_sub_pixel_meshlets_without_changing_a_pixel): no wgpu adapter"
        );
        return;
    };
    let (mesh, set) = sphere_batch(&device);
    let instances = dense_field(TINY_SCALE);
    let gpu = (&device, &queue);
    let (_, stats) = culled_like_unculled(gpu, (&mesh, &set, &instances), LodSelection::OFF);
    // Every instance is on screen at level 0: what the frustum and cone
    // tests alone keep, then with the pixel test of the probe frame.
    let models: Vec<Mat4> = instances.iter().map(|one| one.model_matrix).collect();
    let listed = [(0..instances.len() as u32).collect::<Vec<u32>>()];
    let plain = MeshletView::of_camera(camera_vp(), true);
    let screen = MeshletScreen {
        view_proj: camera_vp(),
        size: (surface_config().width, surface_config().height),
    };
    let kept = |view: &MeshletView| meshlet_cull_reference(&set, &models, &listed, view).len();
    let (covered, tested) = (kept(&plain), kept(&plain.with_screen(screen)));
    assert!(
        tested < covered,
        "premise: most meshlets cover no pixel centre ({tested} of {covered})"
    );
    assert!(
        stats.kept > 0 && (stats.kept as usize) < covered,
        "the pixel test drops meshlets: {stats:?}, {covered} without it"
    );
}
