//! Large-world reverse-Z and camera-relative pixel gates (#156).
//!
//! Two unlit quads 5 km from the camera, 0.5 m apart, must not z-fight:
//! no far-plane pixel may show through the near quad. An object 20 km
//! from the world origin must stay pixel-stable when the camera steps
//! 1 mm. Compatibility (`Renderer3D::new`) stays the historical path.
//!
//! Skip contract: returns early with a note when no adapter exists (same
//! as the other headless gates; CI provides lavapipe). `ORNIS_REQUIRE_GPU=1`
//! panics when no adapter exists.

#[path = "common/byte_deltas.rs"]
mod byte_deltas;
#[allow(dead_code)]
mod common;

use common::sized::{FrameSpec, render_and_readback};
use glam::{DVec3, Mat4, Vec3};
use ornis_core::units::{Degrees, LinearRgb, Meters};
use ornis_render::mesh::create_quad;
use ornis_render::{
    CameraView, InstanceData, LargeWorldConfig, MaterialIdx, Mesh, OpenPBRMaterial, Renderer3D,
    camera_view_projection_ex, camera_view_projection_ex_f64, unlit_material,
};

const W: u32 = 128;
const H: u32 = 128;
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
/// Channel value that counts as a lit unlit-quad pixel.
const LIT_MIN: u8 = 80;
/// How far a channel must beat its neighbour to count as that colour.
const CHANNEL_GAP: u8 = 20;
/// Sphere tessellation of the near-origin comparison scenes.
const SPHERE_STACKS: u32 = 16;
const SPHERE_SLICES: u32 = 12;
/// Byte delta above which a large-world pixel is counted as drifted.
const TOLERANCE: u8 = 4;

fn frame_spec() -> FrameSpec {
    FrameSpec {
        size: (W, H),
        format: FORMAT,
    }
}

fn surface() -> wgpu::SurfaceConfiguration {
    frame_spec().surface_config()
}

fn unlit(color: [f32; 3]) -> OpenPBRMaterial {
    unlit_material(LinearRgb::new(color))
}

fn instance(model: Mat4, material: u32) -> InstanceData {
    InstanceData {
        model_matrix: model,
        normal_matrix: model.inverse().transpose(),
        material_index: MaterialIdx::from_raw(material),
    }
}

fn look_neg_z(eye: Vec3, distance: f32) -> CameraView {
    CameraView {
        eye,
        target: eye + Vec3::new(0.0, 0.0, -distance),
        up: Vec3::Y,
        projection: ornis_assets::scene::CameraProjection::Perspective,
        fov: Degrees::new(60.0),
        near: Meters::new(0.1),
        far: Meters::new(100.0),
    }
}

fn origin_view() -> CameraView {
    CameraView {
        eye: Vec3::new(0.0, 0.0, 5.0),
        target: Vec3::ZERO,
        up: Vec3::Y,
        projection: ornis_assets::scene::CameraProjection::Perspective,
        fov: Degrees::new(60.0),
        near: Meters::new(0.1),
        far: Meters::new(100.0),
    }
}

fn open_renderer(device: &wgpu::Device, config: Option<LargeWorldConfig>) -> Renderer3D {
    match config {
        Some(config) => Renderer3D::new_with_large_world(device, &surface(), 1, config),
        None => Renderer3D::new(device, &surface(), 1),
    }
}

fn aim(queue: &wgpu::Queue, renderer: &Renderer3D, view: &CameraView, config: LargeWorldConfig) {
    let (vp, eye) = camera_view_projection_ex(view, (W, H), config);
    renderer.set_camera(queue, &vp.to_cols_array_2d(), eye.to_array());
}

fn aim_f64(
    queue: &wgpu::Queue,
    renderer: &Renderer3D,
    view: &CameraView,
    eye: DVec3,
    target: DVec3,
    config: LargeWorldConfig,
) {
    let (vp, eye) = camera_view_projection_ex_f64(view, eye, target, (W, H), config);
    renderer.set_camera_f64(queue, &vp.to_cols_array_2d(), eye.to_array());
}

fn render_frame(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &Renderer3D,
    mesh: &Mesh,
    count: u32,
) -> Vec<u8> {
    render_and_readback(device, queue, &frame_spec(), |encoder, view| {
        renderer.render_scene(device, queue, encoder, view, mesh, count);
    })
}

fn channel_hits(pixels: &[u8], channel: usize, min: u8) -> usize {
    pixels
        .chunks_exact(4)
        .filter(|px| px[channel] >= min && px[channel] > px[(channel + 1) % 3] + CHANNEL_GAP)
        .count()
}

fn lit_centroid(pixels: &[u8]) -> Option<(f32, f32)> {
    let mut sx = 0.0;
    let mut sy = 0.0;
    let mut n = 0.0;
    for (i, px) in pixels.chunks_exact(4).enumerate() {
        if u16::from(px[0]) + u16::from(px[1]) + u16::from(px[2]) > 36 {
            sx += (i % W as usize) as f32;
            sy += (i / W as usize) as f32;
            n += 1.0;
        }
    }
    (n > 0.0).then_some((sx / n, sy / n))
}

fn studio_light(intensity: f32, direction: Vec3) -> ornis_assets::scene::LightDesc {
    ornis_assets::scene::LightDesc::Directional {
        direction: ornis_core::units::UnitVec3::normalize(direction).expect("non-zero direction"),
        intensity,
        color: [1.0, 1.0, 1.0],
        shadow: ornis_assets::scene::ShadowCast::Disabled,
    }
}

fn render_two_quads(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    view: &CameraView,
    quad: [f32; 2],
    near_z: f32,
    far_z: f32,
) -> Vec<u8> {
    let renderer = open_renderer(device, Some(LargeWorldConfig::LARGE_WORLD));
    let mesh = create_quad(device, quad);
    renderer.upload_materials(
        device,
        queue,
        &[unlit([1.0, 0.0, 0.0]), unlit([0.0, 1.0, 0.0])],
    );
    aim(queue, &renderer, view, LargeWorldConfig::LARGE_WORLD);
    renderer.upload_instances(
        device,
        queue,
        &[
            instance(Mat4::from_translation(Vec3::new(0.0, 0.0, near_z)), 0),
            instance(Mat4::from_translation(Vec3::new(0.0, 0.0, far_z)), 1),
        ],
    );
    renderer.set_lights(queue, [0.0, 0.0, 0.0], &[]);
    render_frame(device, queue, &renderer, &mesh, 2)
}

fn assert_near_covers(pixels: &[u8], min_red: usize, label: &str) {
    let red = channel_hits(pixels, 0, LIT_MIN);
    let green = channel_hits(pixels, 1, LIT_MIN);
    assert!(red > min_red, "{label} near quad must draw, red {red}");
    assert_eq!(green, 0, "{label} far quad must stay hidden, green {green}");
}

fn render_sphere(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &Renderer3D,
    mesh: &Mesh,
    config: LargeWorldConfig,
    (color, intensity, direction): ([f32; 3], f32, Vec3),
) -> Vec<u8> {
    let mut material = OpenPBRMaterial::dielectric();
    material.base.color_rgb(color);
    renderer.upload_materials(device, queue, &[material]);
    aim(queue, renderer, &origin_view(), config);
    renderer.upload_instances(device, queue, &[instance(Mat4::IDENTITY, 0)]);
    renderer.set_lights(
        queue,
        [0.05, 0.05, 0.08],
        &[studio_light(intensity, direction)],
    );
    render_frame(device, queue, renderer, mesh, 1)
}

#[test]
fn reverse_z_half_metre_gap_at_five_kilometres_has_no_z_fighting() {
    let Some((_, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let pixels = render_two_quads(
        &device,
        &queue,
        &look_neg_z(Vec3::ZERO, 5_000.0),
        [3_000.0, 3_000.0],
        -5_000.0,
        -5_000.5,
    );
    assert_near_covers(&pixels, 50, "perspective");
}

#[test]
fn millimetre_camera_step_twenty_kilometres_from_origin_is_pixel_stable() {
    let Some((_, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let renderer = open_renderer(&device, Some(LargeWorldConfig::LARGE_WORLD));
    let mesh = create_quad(&device, [4.0, 4.0]);
    renderer.upload_materials(&device, &queue, &[unlit([1.0, 1.0, 1.0])]);
    let origin = DVec3::new(20_000.0, 0.0, 0.0);
    renderer.set_lights(&queue, [0.0, 0.0, 0.0], &[]);
    let model = Mat4::from_translation(Vec3::new(20_000.0, 0.0, -8.0));
    let view = look_neg_z(origin.as_vec3(), 8.0);
    let instances = [instance(model, 0)];
    renderer.upload_instances_cached(&device, &queue, &instances, true);

    let render_at = |eye: DVec3, exhaustive: bool| {
        aim_f64(
            &queue,
            &renderer,
            &view,
            eye,
            eye + DVec3::new(0.0, 0.0, -8.0),
            LargeWorldConfig::LARGE_WORLD,
        );
        renderer.upload_instances_cached(&device, &queue, &instances, exhaustive);
        render_frame(&device, &queue, &renderer, &mesh, 1)
    };

    let first = render_at(origin, true);
    let repeat = render_at(origin, false);
    assert_eq!(
        first, repeat,
        "the same camera pose must be pixel-identical"
    );
    let stepped = render_at(origin + DVec3::new(0.001, 0.0, 0.0), false);
    let a = lit_centroid(&first).expect("object visible");
    let b = lit_centroid(&stepped).expect("object visible after 1 mm");
    let shift = ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt();
    assert!(
        shift < 0.5,
        "a 1 mm camera step must stay sub-pixel, centroid shift {shift} px"
    );
    let stopped = render_at(origin + DVec3::new(0.001, 0.0, 0.0), false);
    assert_eq!(
        stepped, stopped,
        "a camera that stops after a 1 mm step must stay pixel-identical"
    );
}

#[test]
fn large_world_near_origin_scene_matches_compatibility_within_tolerance() {
    let Some((_, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let mesh = ornis_render::create_sphere(&device, 1.0, SPHERE_STACKS, SPHERE_SLICES);
    let compat = render_sphere(
        &device,
        &queue,
        &open_renderer(&device, Some(LargeWorldConfig::COMPATIBILITY)),
        &mesh,
        LargeWorldConfig::COMPATIBILITY,
        ([0.8, 0.3, 0.2], 1.2, Vec3::new(0.25, 0.5, 1.0)),
    );
    let large = render_sphere(
        &device,
        &queue,
        &open_renderer(&device, Some(LargeWorldConfig::LARGE_WORLD)),
        &mesh,
        LargeWorldConfig::LARGE_WORLD,
        ([0.8, 0.3, 0.2], 1.2, Vec3::new(0.25, 0.5, 1.0)),
    );
    let (over, max_delta) = byte_deltas::byte_deltas(&compat, &large, TOLERANCE);
    assert!(
        over * 100 < compat.len() && max_delta <= 12,
        "large-world near scene drifted from compatibility: {over} bytes over {TOLERANCE}, max {max_delta}"
    );
}

#[test]
fn default_renderer_matches_explicit_compatibility_bit_for_bit() {
    let Some((_, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let mesh = ornis_render::create_sphere(&device, 1.0, SPHERE_STACKS, SPHERE_SLICES);
    let render = |explicit: bool| {
        let renderer = if explicit {
            open_renderer(&device, Some(LargeWorldConfig::COMPATIBILITY))
        } else {
            open_renderer(&device, None)
        };
        render_sphere(
            &device,
            &queue,
            &renderer,
            &mesh,
            LargeWorldConfig::COMPATIBILITY,
            ([0.7, 0.7, 0.7], 1.0, Vec3::Y),
        )
    };
    assert_eq!(render(false), render(true));
}

#[test]
fn orthographic_reverse_z_draws_the_near_quad() {
    let Some((_, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let view = CameraView {
        eye: Vec3::ZERO,
        target: Vec3::new(0.0, 0.0, -1.0),
        up: Vec3::Y,
        projection: ornis_assets::scene::CameraProjection::Orthographic {
            half_height: Meters::new(2.0),
        },
        fov: Degrees::new(60.0),
        near: Meters::new(0.1),
        far: Meters::new(100.0),
    };
    let pixels = render_two_quads(&device, &queue, &view, [2.0, 2.0], -4.0, -4.5);
    assert_near_covers(&pixels, 20, "ortho");
}
