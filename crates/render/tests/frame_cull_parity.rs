//! Headless GPU pixel-parity gates for the CPU frame culling of #337
//! ([`Renderer3D::set_frame_culling`]): the camera list of the g-buffer and
//! the per-view caster lists of the shadow pre-pass (2D layers, CSM
//! cascades, cube faces, atlas tiles) must render bit-identical frames to
//! the unculled renderer, through both the linear scan and the BVH.

#[allow(dead_code)]
mod common;

use common::sized::{FrameSpec, render_and_readback};
use glam::{Mat4, Quat, Vec3};
use ornis_assets::scene::{LightDesc, ShadowCast};
use ornis_core::units::{Degrees, Meters, UnitVec3};
use ornis_render::{
    FrameCullStats, FrameCulling, InstanceData, MaterialIdx, OpenPBRMaterial, Renderer3D,
    create_sphere,
};

const FRAME_W: u32 = 320;
const FRAME_H: u32 = 180;
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const EYE: [f32; 3] = [0.0, 2.5, 9.0];
const TARGET: [f32; 3] = [0.5, 0.0, 0.0];
const TO_LIGHT: [f32; 3] = [0.42, 0.84, 0.3];
const CASTER_DIST: f32 = 9.0;
const FAR_INSTANCES: usize = 60;

/// One shadow setup of the parity matrix.
#[derive(Debug, Clone, Copy)]
struct Setup {
    /// Fit CSM cascades to the camera (else the legacy directional layer).
    csm: bool,
    /// Route point and spot shadows through the atlas.
    atlas: bool,
}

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

fn camera_vp() -> Mat4 {
    let view = glam::camera::rh::view::look_at_mat4(
        Vec3::from_array(EYE),
        Vec3::from_array(TARGET),
        Vec3::Y,
    );
    let proj = glam::camera::rh::proj::directx::perspective(
        55.0_f32.to_radians(),
        FRAME_W as f32 / FRAME_H as f32,
        0.1,
        100.0,
    );
    proj * view
}

/// Receiver, in-view neighbour, an off-camera caster on the key-light
/// axis, and a row far outside every camera and light volume.
fn scene() -> Vec<InstanceData> {
    let to_light = Vec3::from_array(TO_LIGHT).normalize();
    let mut instances = vec![
        make_instance(Vec3::ZERO, 1.5),
        make_instance(Vec3::new(2.5, 0.5, -1.0), 1.0),
        make_instance(to_light * CASTER_DIST, 1.2),
        make_instance(Vec3::new(-2.0, 0.6, 1.5), 0.6),
    ];
    for idx in 0..FAR_INSTANCES {
        let x = 60.0 + idx as f32 * 2.5;
        instances.push(make_instance(Vec3::new(x, 0.0, 60.0), 0.9));
    }
    instances
}

/// Shadowed directional key, spot, and point lights.
fn lights() -> [LightDesc; 3] {
    let unit = |v: Vec3| UnitVec3::normalize(v).expect("non-zero axis");
    [
        LightDesc::Directional {
            direction: unit(Vec3::from_array(TO_LIGHT)),
            intensity: 1.2,
            color: [1.0, 1.0, 1.0],
            shadow: ShadowCast::Enabled,
        },
        LightDesc::Spot {
            position: Vec3::new(-1.0, 7.0, 2.0),
            direction: unit(Vec3::new(0.1, -1.0, -0.2)),
            intensity: 60.0,
            color: [1.0, 0.9, 0.8],
            range: Meters::new(20.0),
            inner_angle: Degrees::new(20.0),
            outer_angle: Degrees::new(35.0),
            shadow: ShadowCast::Enabled,
        },
        LightDesc::Point {
            position: Vec3::new(1.5, 3.0, 2.5),
            intensity: 40.0,
            color: [0.8, 0.9, 1.0],
            range: Meters::new(15.0),
            shadow: ShadowCast::Enabled,
        },
    ]
}

/// Renders the scene once under `mode` and `setup`.
fn render(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    mode: FrameCulling,
    setup: Setup,
) -> (Vec<u8>, FrameCullStats) {
    let renderer = Renderer3D::new(device, &frame_spec().surface_config(), 1);
    renderer.set_frame_culling(mode);
    renderer.set_shadow_atlas(setup.atlas);
    if setup.csm {
        let forward = (Vec3::from_array(TARGET) - Vec3::from_array(EYE)).normalize();
        renderer.set_csm_camera(0.1, 100.0, forward.to_array());
    }
    let mesh = create_sphere(device, 1.0, 24, 16);
    let mut gray = OpenPBRMaterial::dielectric();
    gray.base.color_rgb([0.8, 0.8, 0.8]);
    gray.specular.roughness(0.5);
    renderer.upload_materials(device, queue, &[gray]);
    let instances = scene();
    renderer.upload_instances(device, queue, &instances);
    renderer.set_camera(queue, &camera_vp().to_cols_array_2d(), EYE);
    renderer.set_lights(queue, [0.05, 0.05, 0.08], &lights());
    let count = instances.len() as u32;
    let pixels = render_and_readback(device, queue, &frame_spec(), |encoder, target| {
        renderer.render_scene(device, queue, encoder, target, &mesh, count);
    });
    (pixels, renderer.frame_cull_stats())
}

/// Asserts both culling modes reproduce the unculled frame of `setup`.
fn assert_parity(setup: Setup) {
    // `ORNIS_REQUIRE_GPU=1` (CI) turns a missing adapter into a failure.
    let Some((_, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let (unculled, off_stats) = render(&device, &queue, FrameCulling::Off, setup);
    assert_eq!(off_stats, FrameCullStats::default(), "off mode never culls");
    for mode in [FrameCulling::Linear, FrameCulling::Bvh] {
        let (culled, stats) = render(&device, &queue, mode, setup);
        assert_eq!(stats.bvh, mode == FrameCulling::Bvh, "{setup:?} {mode:?}");
        assert!(stats.views >= 2, "camera plus shadow views: {stats:?}");
        // Wide CSM cascades may still reach the far row; every other view
        // (camera, legacy layer, spot, point faces, atlas tiles) drops it.
        let leaving = if setup.csm { 2 } else { stats.views };
        assert!(
            stats.culled >= FAR_INSTANCES * leaving,
            "the far row leaves the views: {stats:?}"
        );
        assert!(culled == unculled, "{setup:?} {mode:?}: pixels differ");
    }
}

#[test]
fn layer_and_cube_caster_lists_render_bit_identical_pixels() {
    assert_parity(Setup {
        csm: false,
        atlas: false,
    });
}

#[test]
fn csm_caster_lists_render_bit_identical_pixels() {
    assert_parity(Setup {
        csm: true,
        atlas: false,
    });
}

#[test]
fn atlas_caster_lists_render_bit_identical_pixels() {
    assert_parity(Setup {
        csm: false,
        atlas: true,
    });
}

#[test]
fn culling_drops_casters_without_dropping_the_off_camera_shadow() {
    let Some((_, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let setup = Setup {
        csm: false,
        atlas: false,
    };
    let (_, stats) = render(&device, &queue, FrameCulling::Bvh, setup);
    let slots = scene().len();
    // Camera, one directional layer, one spot layer, six point faces.
    assert_eq!(stats.views, 9, "{stats:?}");
    assert_eq!(stats.slots, slots);
    assert_eq!(stats.listed + stats.culled, slots * stats.views);
    assert!(stats.sync.is_some(), "the BVH synced with the upload");
}
