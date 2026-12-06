//! Property-based dynamic parity (`proptest`) and headless GPU pixel-parity
//! gates for [`ornis_render::CullBvh`], [`ornis_render::ShadowQuery`], and
//! [`ornis_render::ProbeQuery`] (#239).

#[allow(dead_code)]
mod common;

use common::sized::{FrameSpec, render_and_readback};
use glam::{Mat4, Quat, Vec3};
use ornis_assets::scene::{LightDesc, ShadowCast};
use ornis_core::units::{Degrees, Meters, UnitVec3};
use ornis_render::camera::Frustum;
use ornis_render::extraction::{FrameUpload, cull_frame_upload_with_bvh, sync_bvh_with_upload};
use ornis_render::{
    CullBvh, InstanceData, LightShadowViews, MaterialIdx, OpenPBRMaterial, ProbeQuery, Renderer3D,
    ShadowQuery, create_sphere, sync_bvh_with_instances,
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
    let model = Mat4::from_scale_rotation_translation(
        Vec3::splat(scale),
        Quat::IDENTITY,
        translation,
    );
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
    view_proj: &Mat4,
    eye: [f32; 3],
    lights: &[LightDesc],
) -> Vec<u8> {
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

#[derive(Debug, Clone)]
enum DynamicOp {
    Jitter { slot: usize, delta: [f32; 3] },
    Teleport { slot: usize, pos: [f32; 3], radius: f32 },
    Remove { slot: usize },
}

fn op_strategy(max_slots: usize) -> impl Strategy<Value = DynamicOp> {
    prop_oneof![
        (0..max_slots, prop::array::uniform3(-0.18_f32..0.18_f32))
            .prop_map(|(slot, delta)| DynamicOp::Jitter { slot, delta }),
        (
            0..max_slots,
            prop::array::uniform3(-60.0_f32..60.0_f32),
            0.1_f32..4.0_f32
        )
            .prop_map(|(slot, pos, r)| DynamicOp::Teleport {
                slot,
                pos,
                radius: r,
            }),
        (0..max_slots).prop_map(|slot| DynamicOp::Remove { slot }),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    /// Random dynamic sequences of fat-AABB jitters, teleports, and removals
    /// must keep `CullBvh` visibility bit-identical to linear reference scans
    /// across camera frustums, spotlight shadow cones, and spherical probes.
    #[test]
    fn dynamic_bvh_matches_linear_across_camera_shadow_and_probe_queries(
        initial in prop::collection::vec(
            (prop::array::uniform3(-50.0_f32..50.0_f32), 0.05_f32..3.5_f32),
            16..64
        ),
        ops in prop::collection::vec(op_strategy(64), 12..40),
        cam_yaw in -std::f32::consts::PI..std::f32::consts::PI,
        probe_radius in 4.0_f32..35.0_f32,
    ) {
        let mut reference: Vec<Option<(Vec3, f32)>> = initial
            .iter()
            .map(|&(p, r)| Some((Vec3::from_array(p), r)))
            .collect();
        let dense: Vec<(Vec3, f32)> = initial
            .iter()
            .map(|&(p, r)| (Vec3::from_array(p), r))
            .collect();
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
        let spot_dir = UnitVec3::normalize(Vec3::new(-0.3, -0.9, -0.2)).expect("unit spot axis");
        let spot_frustum = ShadowQuery::spot(
            Vec3::new(4.0, 18.0, 4.0),
            spot_dir,
            Degrees::new(38.0),
            Meters::new(45.0),
        );
        let probe_center = Vec3::new(-3.0, 1.0, 2.0);
        let probe_vol = ProbeQuery::influence_sphere(probe_center, Meters::new(probe_radius));

        for op in ops {
            match op {
                DynamicOp::Jitter { slot, delta } => {
                    let idx = slot % reference.len();
                    let d = Vec3::from_array(delta);
                    let (next_c, next_r) = match reference[idx] {
                        Some((c, r)) => (c + d, r),
                        None => (d, 1.0),
                    };
                    reference[idx] = Some((next_c, next_r));
                    bvh.upsert(idx as u32, next_c, next_r);
                }
                DynamicOp::Teleport { slot, pos, radius } => {
                    let idx = slot % reference.len();
                    let next_c = Vec3::from_array(pos);
                    reference[idx] = Some((next_c, radius));
                    bvh.upsert(idx as u32, next_c, radius);
                }
                DynamicOp::Remove { slot } => {
                    let idx = slot % reference.len();
                    reference[idx] = None;
                    bvh.remove(idx as u32);
                }
            }

            let expected_cam: Vec<u32> = reference
                .iter()
                .enumerate()
                .filter_map(|(i, entry)| {
                    let (c, r) = (*entry)?;
                    cam_frustum.sphere_visible(c, r).then_some(i as u32)
                })
                .collect();
            prop_assert_eq!(bvh.query_frustum(&cam_frustum), expected_cam);

            let expected_spot: Vec<u32> = reference
                .iter()
                .enumerate()
                .filter_map(|(i, entry)| {
                    let (c, r) = (*entry)?;
                    spot_frustum.sphere_visible(c, r).then_some(i as u32)
                })
                .collect();
            prop_assert_eq!(bvh.query_frustum(&spot_frustum), expected_spot);

            let expected_probe: Vec<u32> = reference
                .iter()
                .enumerate()
                .filter_map(|(i, entry)| {
                    let (c, r) = (*entry)?;
                    let sum = r + probe_radius;
                    ((c - probe_center).length_squared() <= sum * sum).then_some(i as u32)
                })
                .collect();
            prop_assert_eq!(bvh.query_volume(&probe_vol), expected_probe);
        }
    }
}

#[test]
fn bvh_camera_and_shadow_culling_render_bit_identical_pixels() {
    let Some((_, device, queue)) = pollster::block_on(common::request_device()) else {
        eprintln!("SKIP: no wgpu adapter (CI runs this on lavapipe)");
        return;
    };
    let (view_proj, eye) = test_camera_vp();
    let light_dir = UnitVec3::normalize(Vec3::from_array(TO_LIGHT)).expect("light axis");
    let unshadowed = [LightDesc::Directional {
        direction: light_dir,
        intensity: 1.2,
        color: [1.0, 1.0, 1.0],
        shadow: ShadowCast::Disabled,
    }];
    let shadowed = [LightDesc::Directional {
        direction: light_dir,
        intensity: 1.2,
        color: [1.0, 1.0, 1.0],
        shadow: ShadowCast::Enabled,
    }];

    // 1. Camera frustum culling pixel parity (2 in-view + 60 off-view instances).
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
        &view_proj,
        eye,
        &unshadowed,
    );
    let mut cam_bvh = CullBvh::new();
    sync_bvh_with_upload(&mut cam_bvh, &cam_upload);
    let cull_stats = cull_frame_upload_with_bvh(&mut cam_upload, &cam_bvh, &view_proj);
    assert_eq!(cull_stats.kept, 2);
    assert_eq!(cull_stats.culled, 60);
    let bvh_cam_pixels = render_instances(
        &device,
        &queue,
        &cam_upload.instances,
        &view_proj,
        eye,
        &unshadowed,
    );
    assert_eq!(bvh_cam_pixels, unculled_cam_pixels);

    // 2. Shared BVH shadow + camera culling pixel parity:
    //    slot 2 sits outside the camera frustum on TO_LIGHT and casts a real
    //    shadow onto slot 0; slots 3..63 sit outside BOTH frustums.
    let mut all_instances = vec![
        make_instance(Vec3::ZERO, 1.5),
        make_instance(Vec3::new(2.5, 0.5, -1.0), 1.0),
        make_instance(light_dir.get() * CASTER_DIST, 1.2),
    ];
    for idx in 0..60 {
        let x = 45.0 + idx as f32 * 2.5;
        all_instances.push(make_instance(Vec3::new(x, 0.0, 30.0), 0.9));
    }

    let full_shadowed_pixels =
        render_instances(&device, &queue, &all_instances, &view_proj, eye, &shadowed);
    let full_unshadowed_pixels = render_instances(
        &device,
        &queue,
        &all_instances,
        &view_proj,
        eye,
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
    let Some(LightShadowViews::Directional(shadow_frustum)) = ShadowQuery::for_light(&shadowed[0])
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
        "shared ShadowQuery keeps off-frame caster and culls all 60 far instances"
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
        &view_proj,
        eye,
        &shadowed,
    );
    assert_eq!(
        bvh_shadowed_pixels, full_shadowed_pixels,
        "shared BVH camera+shadow culling must be pixel-identical to unculled rendering"
    );
}
