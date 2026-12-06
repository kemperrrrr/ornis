//! Property-based dynamic parity (`proptest`) and headless GPU pixel-parity
//! gates for [`ornis_render::CullBvh`], [`ornis_render::shadow_views`], and
//! [`ornis_render::probe_views`] (#239).

#[allow(dead_code)]
mod common;

use common::sized::{FrameSpec, render_and_readback};
use glam::{Mat4, Quat, Vec3};
use ornis_assets::scene::{LightDesc, ShadowCast};
use ornis_core::units::{Degrees, Meters, UnitVec3};
use ornis_render::camera::Frustum;
use ornis_render::extraction::{FrameUpload, cull_frame_upload_with_bvh, sync_bvh_with_upload};
use ornis_render::{
    CullBvh, CullScratch, InstanceData, LightShadowViews, MaterialIdx, OpenPBRMaterial, Renderer3D,
    ShadowRig, VisibilityVolume, create_sphere, probe_views, shadow_views, sync_bvh_with_instances,
};
use proptest::prelude::*;

const FRAME_W: u32 = 320;
const FRAME_H: u32 = 180;
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const TO_LIGHT: [f32; 3] = [0.42, 0.84, 0.3];
const CASTER_DIST: f32 = 9.0;
const MIN_SHADOW_CHANGED_PIXELS: usize = 200;
const SHADOW_SWING_THRESHOLD: i16 = 12;

fn frame_spec() -> FrameSpec {
    FrameSpec {
        size: (FRAME_W, FRAME_H),
        format: FORMAT,
    }
}

fn make_instance(translation: Vec3, scale: f32) -> InstanceData {
    let model =
        Mat4::from_scale_rotation_translation(Vec3::splat(scale), Quat::IDENTITY, translation);
    InstanceData {
        model_matrix: model,
        normal_matrix: model.inverse().transpose(),
        material_index: MaterialIdx::from_raw(0),
    }
}

fn test_camera_vp() -> (Mat4, [f32; 3]) {
    let eye = [0.0, 2.5, 9.0];
    let view = glam::camera::rh::view::look_at_mat4(
        Vec3::from_array(eye),
        Vec3::new(0.5, 0.0, 0.0),
        Vec3::Y,
    );
    let proj = glam::camera::rh::proj::directx::perspective(
        55.0_f32.to_radians(),
        FRAME_W as f32 / FRAME_H as f32,
        0.1,
        100.0,
    );
    (proj * view, eye)
}

fn render_instances(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    instances: &[InstanceData],
    camera: (&Mat4, [f32; 3]),
    lights: &[LightDesc],
) -> Vec<u8> {
    let (view_proj, eye) = camera;
    let renderer = Renderer3D::new(device, &frame_spec().surface_config(), 1);
    let mesh = create_sphere(device, 1.0, 24, 16);
    let mut gray = OpenPBRMaterial::dielectric();
    gray.base.color_rgb([0.8, 0.8, 0.8]);
    gray.specular.roughness(0.5);
    renderer.upload_materials(device, queue, &[gray]);
    renderer.upload_instances(device, queue, instances);
    renderer.set_camera(queue, &view_proj.to_cols_array_2d(), eye);
    renderer.set_lights(queue, [0.05, 0.05, 0.08], lights);
    let count = instances.len() as u32;
    render_and_readback(device, queue, &frame_spec(), |encoder, target| {
        renderer.render_scene(device, queue, encoder, target, &mesh, count);
    })
}

fn changed_pixel_count(a: &[u8], b: &[u8]) -> usize {
    a.chunks_exact(4)
        .zip(b.chunks_exact(4))
        .filter(|(pa, pb)| {
            (0..3).any(|c| (i16::from(pa[c]) - i16::from(pb[c])).abs() >= SHADOW_SWING_THRESHOLD)
        })
        .count()
}

/// Unit axis towards the key light ([`TO_LIGHT`]).
fn light_axis() -> UnitVec3 {
    UnitVec3::normalize(Vec3::from_array(TO_LIGHT)).expect("light axis")
}

/// White directional key light along [`light_axis`] with the given shadow mode.
fn key_light(shadow: ShadowCast) -> [LightDesc; 1] {
    [LightDesc::Directional {
        direction: light_axis(),
        intensity: 1.2,
        color: [1.0, 1.0, 1.0],
        shadow,
    }]
}

/// One random edit of the dynamic proptest.
#[derive(Debug, Clone)]
enum DynamicOp {
    /// Small move of `slot` (usually inside its fat box).
    Jitter(usize, [f32; 3]),
    /// Arbitrary new `(center, radius)` for `slot`.
    Teleport(usize, [f32; 3], f32),
    /// Unindexable sphere for `slot`: `0` NaN, `1` `f32::MAX`, `2` negative radius.
    Poison(usize, u8),
    /// Removes `slot`.
    Remove(usize),
    /// Dense sync after resizing the scene to `len` slots.
    DenseSync(usize),
    /// Dirty-slot sync after moving the listed slots by `delta`.
    DirtySync(Vec<usize>, [f32; 3]),
}

/// Strategy over [`DynamicOp`] for scenes of up to `max_slots` slots.
fn op_strategy(max_slots: usize) -> impl Strategy<Value = DynamicOp> {
    prop_oneof![
        4 => (0..max_slots, prop::array::uniform3(-0.18_f32..0.18_f32))
            .prop_map(|(slot, delta)| DynamicOp::Jitter(slot, delta)),
        3 => (
            0..max_slots,
            prop::array::uniform3(-60.0_f32..60.0_f32),
            0.1_f32..4.0_f32
        )
            .prop_map(|(slot, pos, r)| DynamicOp::Teleport(slot, pos, r)),
        1 => (0..max_slots, 0_u8..3).prop_map(|(slot, kind)| DynamicOp::Poison(slot, kind)),
        2 => (0..max_slots).prop_map(DynamicOp::Remove),
        1 => (1..max_slots + 16).prop_map(DynamicOp::DenseSync),
        2 => (
            prop::collection::vec(0..max_slots, 0..8),
            prop::array::uniform3(-3.0_f32..3.0_f32)
        )
            .prop_map(|(slots, delta)| DynamicOp::DirtySync(slots, delta)),
    ]
}

/// Sphere placed in a vacant slot when a sync makes the scene dense.
const REFILL: (Vec3, f32) = (Vec3::new(0.0, 0.5, 0.0), 1.0);

/// Unindexable sphere for [`DynamicOp::Poison`].
fn poisoned(kind: u8) -> (Vec3, f32) {
    match kind {
        0 => (Vec3::new(f32::NAN, 0.0, 0.0), 1.0),
        1 => (Vec3::new(f32::MAX, 0.0, -f32::MAX), 1.0),
        _ => (Vec3::new(1.0, 0.0, 1.0), -0.5),
    }
}

/// Dense copy of `reference` (vacant slots refilled).
fn densify(reference: &[Option<(Vec3, f32)>]) -> Vec<(Vec3, f32)> {
    reference
        .iter()
        .map(|entry| entry.unwrap_or(REFILL))
        .collect()
}

/// Applies a single-slot edit to `reference` and `bvh` through `upsert`/`remove`.
fn apply_slot_op(
    reference: &mut [Option<(Vec3, f32)>],
    bvh: &mut CullBvh,
    slot: usize,
    next: Option<(Vec3, f32)>,
) {
    reference[slot] = next;
    match next {
        Some((center, radius)) => {
            bvh.upsert(slot as u32, center, radius);
        }
        None => {
            bvh.remove(slot as u32);
        }
    }
}

/// Moves the `slots` by `delta` and syncs through the dirty path (the dense
/// path when vacancies make the dirty contract inapplicable).
fn apply_dirty_sync(
    reference: &mut Vec<Option<(Vec3, f32)>>,
    bvh: &mut CullBvh,
    slots: &[usize],
    delta: Vec3,
) {
    let has_vacancy = reference.iter().any(Option::is_none);
    let mut dense = densify(reference);
    let len = dense.len();
    let mut dirty: Vec<u32> = slots.iter().map(|&slot| (slot % len) as u32).collect();
    dirty.sort_unstable();
    dirty.dedup();
    for &slot in &dirty {
        dense[slot as usize].0 += delta;
    }
    let stats = if has_vacancy {
        bvh.sync_spheres(&dense)
    } else {
        bvh.sync_spheres_changed(&dense, &dirty)
    };
    assert_eq!(stats.epoch, bvh.epoch());
    *reference = dense.into_iter().map(Some).collect();
}

/// Applies `op` to both the linear `reference` table and `bvh`.
fn apply_op(reference: &mut Vec<Option<(Vec3, f32)>>, bvh: &mut CullBvh, op: DynamicOp) {
    let len = reference.len();
    match op {
        DynamicOp::Jitter(slot, delta) => {
            let (center, radius) = reference[slot % len].unwrap_or(REFILL);
            let moved = Some((center + Vec3::from_array(delta), radius));
            apply_slot_op(reference, bvh, slot % len, moved);
        }
        DynamicOp::Teleport(slot, pos, radius) => {
            let teleported = Some((Vec3::from_array(pos), radius));
            apply_slot_op(reference, bvh, slot % len, teleported);
        }
        DynamicOp::Poison(slot, kind) => {
            apply_slot_op(reference, bvh, slot % len, Some(poisoned(kind)));
        }
        DynamicOp::Remove(slot) => apply_slot_op(reference, bvh, slot % len, None),
        DynamicOp::DenseSync(new_len) => {
            let mut dense = densify(reference);
            dense.resize(new_len, REFILL);
            bvh.sync_spheres(&dense);
            *reference = dense.into_iter().map(Some).collect();
        }
        DynamicOp::DirtySync(slots, delta) => {
            apply_dirty_sync(reference, bvh, &slots, Vec3::from_array(delta));
        }
    }
}

/// Linear reference scan: ascending slots of live spheres accepted by `visible`.
fn linear_visible(
    reference: &[Option<(Vec3, f32)>],
    visible: impl Fn(Vec3, f32) -> bool,
) -> Vec<u32> {
    reference
        .iter()
        .enumerate()
        .filter_map(|(i, entry)| {
            let (c, r) = (*entry)?;
            visible(c, r).then_some(i as u32)
        })
        .collect()
}

/// Linear reference for any volume, with the documented fail-open rules.
fn linear_volume(reference: &[Option<(Vec3, f32)>], volume: &VisibilityVolume) -> Vec<u32> {
    match volume {
        VisibilityVolume::Frustum(frustum) => {
            linear_visible(reference, |c, r| frustum.sphere_visible(c, r))
        }
        VisibilityVolume::Sphere { center, radius } => linear_visible(reference, |c, r| {
            let valid = c.is_finite() && r.is_finite() && r >= 0.0;
            let sum = r + radius;
            !valid || (c - *center).length_squared() <= sum * sum
        }),
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// Random sequences of jitters, teleports, unindexable spheres, removals,
    /// dense syncs, and dirty syncs keep the tree structurally valid and its
    /// answers bit-identical to linear scans for camera, spot, point-face,
    /// and probe queries.
    #[test]
    fn dynamic_bvh_matches_linear_across_camera_shadow_and_probe_queries(
        initial in prop::collection::vec(
            (prop::array::uniform3(-50.0_f32..50.0_f32), 0.05_f32..3.5_f32),
            16..96
        ),
        ops in prop::collection::vec(op_strategy(96), 12..60),
        cam_yaw in -std::f32::consts::PI..std::f32::consts::PI,
        probe_radius in 4.0_f32..35.0_f32,
    ) {
        let dense: Vec<(Vec3, f32)> = initial
            .iter()
            .map(|&(p, r)| (Vec3::from_array(p), r))
            .collect();
        let mut reference: Vec<Option<(Vec3, f32)>> = dense.iter().copied().map(Some).collect();
        let mut bvh = CullBvh::from_spheres(&dense);

        let eye = Vec3::new(cam_yaw.sin() * 22.0, 4.0, cam_yaw.cos() * 22.0);
        let cam_view = glam::camera::rh::view::look_at_mat4(eye, Vec3::ZERO, Vec3::Y);
        let cam_proj = glam::camera::rh::proj::directx::perspective(
            60.0_f32.to_radians(),
            16.0 / 9.0,
            0.2,
            120.0,
        );
        let cam_frustum = Frustum::from_view_proj(&(cam_proj * cam_view));
        let mut volumes = vec![VisibilityVolume::Frustum(cam_frustum)];
        let spot_dir = UnitVec3::normalize(Vec3::new(-0.3, -0.9, -0.2)).expect("unit spot axis");
        let (apex, probe) = (Vec3::new(4.0, 18.0, 4.0), Vec3::new(-3.0, 1.0, 2.0));
        volumes.push(shadow_views::spot(apex, spot_dir, Degrees::new(38.0), Meters::new(45.0)));
        volumes.push(probe_views::influence_sphere(probe, Meters::new(probe_radius)));
        let faces = shadow_views::point_all_faces(Vec3::new(2.0, 3.0, -1.0), Meters::new(25.0));
        let mut scratch = CullScratch::new();
        let (mut out, mut face_outs) = (Vec::new(), Vec::new());

        for op in ops {
            apply_op(&mut reference, &mut bvh, op);
            let shape = bvh.validate();
            prop_assert!(shape.is_ok(), "{:?}", shape);
            for volume in &volumes {
                bvh.query_volume_into(volume, &mut scratch, &mut out);
                prop_assert_eq!(&out, &linear_volume(&reference, volume));
            }
            bvh.query_frustums_into(&faces, &mut scratch, &mut face_outs);
            for (face, got) in faces.iter().zip(&face_outs) {
                prop_assert_eq!(got, &linear_visible(&reference, |c, r| face.sphere_visible(c, r)));
            }
        }
    }
}

#[test]
fn bvh_camera_culling_renders_bit_identical_pixels() {
    let Some((_, device, queue)) = pollster::block_on(common::request_device()) else {
        eprintln!("SKIP: no wgpu adapter (CI runs this on lavapipe)");
        return;
    };
    let (view_proj, eye) = test_camera_vp();
    let unshadowed = key_light(ShadowCast::Disabled);

    // Camera frustum culling pixel parity (2 in-view + 60 off-view instances).
    let mut cam_upload = FrameUpload::default();
    cam_upload.instances.push(make_instance(Vec3::ZERO, 1.5));
    let side = Vec3::new(2.5, 0.5, -1.0);
    cam_upload.instances.push(make_instance(side, 1.0));
    for idx in 0..60 {
        let x = (idx % 6) as f32 * 4.0;
        let z = 25.0 + idx as f32 * 2.0;
        let pos = Vec3::new(x, 0.0, z);
        cam_upload.instances.push(make_instance(pos, 1.0));
    }
    let unculled_cam_pixels = render_instances(
        &device,
        &queue,
        &cam_upload.instances,
        (&view_proj, eye),
        &unshadowed,
    );
    let mut cam_bvh = CullBvh::new();
    let synced = sync_bvh_with_upload(&mut cam_bvh, &cam_upload);
    let cull_stats = cull_frame_upload_with_bvh(&mut cam_upload, &cam_bvh, &synced, &view_proj);
    assert_eq!(cull_stats.kept, 2);
    assert_eq!(cull_stats.culled, 60);
    let bvh_cam_pixels = render_instances(
        &device,
        &queue,
        &cam_upload.instances,
        (&view_proj, eye),
        &unshadowed,
    );
    assert_eq!(bvh_cam_pixels, unculled_cam_pixels);
}

#[test]
fn bvh_shared_camera_and_shadow_culling_render_bit_identical_pixels() {
    let Some((_, device, queue)) = pollster::block_on(common::request_device()) else {
        eprintln!("SKIP: no wgpu adapter (CI runs this on lavapipe)");
        return;
    };
    let (view_proj, eye) = test_camera_vp();
    let unshadowed = key_light(ShadowCast::Disabled);
    let shadowed = key_light(ShadowCast::Enabled);

    // Slot 2 sits outside the camera frustum on TO_LIGHT and casts a real
    // shadow onto slot 0; slots 3..63 sit outside BOTH frustums.
    let mut all_instances = vec![
        make_instance(Vec3::ZERO, 1.5),
        make_instance(Vec3::new(2.5, 0.5, -1.0), 1.0),
        make_instance(light_axis().get() * CASTER_DIST, 1.2),
    ];
    for idx in 0..60 {
        let x = 45.0 + idx as f32 * 2.5;
        all_instances.push(make_instance(Vec3::new(x, 0.0, 30.0), 0.9));
    }

    let full_shadowed_pixels = render_instances(
        &device,
        &queue,
        &all_instances,
        (&view_proj, eye),
        &shadowed,
    );
    let full_unshadowed_pixels = render_instances(
        &device,
        &queue,
        &all_instances,
        (&view_proj, eye),
        &unshadowed,
    );
    assert!(
        changed_pixel_count(&full_shadowed_pixels, &full_unshadowed_pixels)
            >= MIN_SHADOW_CHANGED_PIXELS,
        "off-camera caster must cast a measurable shadow onto the receiver"
    );

    let mut shared_bvh = CullBvh::new();
    sync_bvh_with_instances(&mut shared_bvh, &all_instances);
    let cam_frustum = Frustum::from_view_proj(&view_proj);
    let rig = ShadowRig::default();
    let Some(LightShadowViews::Directional(shadow_frustum)) =
        shadow_views::for_light(&shadowed[0], &rig)
    else {
        panic!("expected directional shadow view");
    };
    let cam_vis = shared_bvh.query_frustum(&cam_frustum);
    let shadow_vis = shared_bvh.query_frustum(&shadow_frustum);
    assert_eq!(
        cam_vis,
        vec![0, 1],
        "off-frame caster is culled from camera"
    );
    assert_eq!(
        shadow_vis,
        vec![0, 1, 2],
        "the shared shadow volume keeps the off-frame caster and culls all 60 far instances"
    );

    let mut union_slots = cam_vis;
    union_slots.extend_from_slice(&shadow_vis);
    union_slots.sort_unstable();
    union_slots.dedup();
    let kept_instances: Vec<InstanceData> = union_slots
        .iter()
        .map(|&slot| all_instances[slot as usize])
        .collect();
    let bvh_shadowed_pixels = render_instances(
        &device,
        &queue,
        &kept_instances,
        (&view_proj, eye),
        &shadowed,
    );
    assert_eq!(
        bvh_shadowed_pixels, full_shadowed_pixels,
        "shared BVH camera+shadow culling must be pixel-identical to unculled rendering"
    );
}
