//! Headless GPU pixel-parity gate for the default `Auto` frame culling
//! past the parallel threshold (#233 review F6): a crowd whose camera view
//! keeps more than two [`PARALLEL_SCAN_CHUNK`]s after the group test, so
//! the scan runs on the rayon pool (on a multi-core runner), must render
//! bit-identical pixels to the unculled renderer.

#[allow(dead_code)]
mod common;

use common::sized::{FrameSpec, render_and_readback};
use glam::{Mat4, Quat, Vec3};
use ornis_assets::scene::{LightDesc, ShadowCast};
use ornis_core::units::UnitVec3;
use ornis_render::{
    FrameCullStats, FrameCulling, InstanceData, MaterialIdx, OpenPBRMaterial, PARALLEL_SCAN_CHUNK,
    Renderer3D, SINGLE_SAMPLE_COUNT, create_sphere,
};

const FRAME_W: u32 = 320;
const FRAME_H: u32 = 180;
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const EYE: [f32; 3] = [0.0, 2.5, 9.0];
const AMBIENT: [f32; 3] = [0.05, 0.05, 0.08];
/// Spheres per axis of the crowd: 36³ = 46 656 slots, all in the camera
/// view.
const CROWD_SIDE: usize = 36;
/// Spheres of the row far outside the camera view.
const FAR_INSTANCES: usize = 60;

fn frame_spec() -> FrameSpec {
    FrameSpec {
        size: (FRAME_W, FRAME_H),
        format: FORMAT,
    }
}

fn camera_vp() -> Mat4 {
    let view = glam::camera::rh::view::look_at_mat4(Vec3::from_array(EYE), Vec3::ZERO, Vec3::Y);
    let aspect = FRAME_W as f32 / FRAME_H as f32;
    let proj =
        glam::camera::rh::proj::directx::perspective(55.0_f32.to_radians(), aspect, 0.1, 100.0);
    proj * view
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

/// A dense block of small spheres in front of the camera, slot by slot
/// row-major, then a row far outside the view.
fn crowd() -> Vec<InstanceData> {
    let side = CROWD_SIDE;
    let mut instances: Vec<InstanceData> = (0..side.pow(3))
        .map(|index| {
            let (x, y, z) = (index % side, index / side % side, index / side.pow(2));
            let at = Vec3::new(
                x as f32 * 0.16 - 2.8,
                y as f32 * 0.07 - 1.2,
                z as f32 * 0.1 - 1.8,
            );
            make_instance(at, 0.05)
        })
        .collect();
    let far = (0..FAR_INSTANCES).map(|index| Vec3::new(60.0 + index as f32 * 2.5, 0.0, 60.0));
    instances.extend(far.map(|at| make_instance(at, 0.9)));
    instances
}

fn gray_material() -> OpenPBRMaterial {
    let mut gray = OpenPBRMaterial::dielectric();
    gray.base.color_rgb([0.8, 0.8, 0.8]);
    gray.specular.roughness(0.5);
    gray
}

/// The shadowed directional key light.
fn key_light() -> LightDesc {
    LightDesc::Directional {
        direction: UnitVec3::normalize(Vec3::new(0.42, 0.84, 0.3)).expect("non-zero axis"),
        intensity: 1.2,
        color: [1.0, 1.0, 1.0],
        shadow: ShadowCast::Enabled,
    }
}

/// Renders [`crowd`] once under `mode` (a low-poly unit sphere keeps 46k
/// instances cheap on a software adapter).
fn render_crowd(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    mode: FrameCulling,
) -> (Vec<u8>, FrameCullStats) {
    let renderer = Renderer3D::new(device, &frame_spec().surface_config(), SINGLE_SAMPLE_COUNT);
    renderer.set_frame_culling(mode);
    let mesh = create_sphere(device, 1.0, 6, 4);
    renderer.upload_materials(device, queue, &[gray_material()]);
    let instances = crowd();
    renderer.upload_instances(device, queue, &instances);
    renderer.set_camera(queue, &camera_vp().to_cols_array_2d(), EYE);
    renderer.set_lights(queue, AMBIENT, &[key_light()]);
    let count = instances.len() as u32;
    let pixels = render_and_readback(device, queue, &frame_spec(), |encoder, target| {
        renderer.render_scene(device, queue, encoder, target, &mesh, count);
    });
    (pixels, renderer.frame_cull_stats())
}

#[test]
fn gpu_parity_auto_past_two_scan_chunks_renders_bit_identical_pixels() {
    let Some((_, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let (unculled, _) = render_crowd(&device, &queue, FrameCulling::Off);
    let (culled, stats) = render_crowd(&device, &queue, FrameCulling::Auto);
    assert!(
        stats.listed >= 2 * PARALLEL_SCAN_CHUNK,
        "the views keep two chunks: {stats:?}"
    );
    assert!(stats.culled >= FAR_INSTANCES, "{stats:?}");
    assert!(
        culled == unculled,
        "Auto past two scan chunks: pixels differ"
    );
}
