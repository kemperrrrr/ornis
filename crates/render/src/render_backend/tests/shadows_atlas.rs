//! Atlas gates that need a GPU: a cached tile survives the next frame, and a
//! point light sampled from the atlas darkens the same receiver as the cube.

use super::probe::{pixel_diff, probe_color_target, read_color_target};
use super::*;
use ornis_assets::scene::ShadowCast;

/// Side of the offscreen frame both gates render.
const FRAME: u32 = 160;
/// Depth still at the clear value means the tile missed its occluder.
const OCCLUDED_DEPTH: f32 = 0.999;
/// Pixels that must change when the point shadow is on.
const MIN_SHADOWED_PIXELS: usize = 200;

/// An unchanged spot keeps the depth it wrote. The second frame reports no
/// redraw; a full-atlas clear would put the centre texel back at 1.
#[test]
fn unchanged_spot_tile_keeps_its_depth() {
    let Some((device, queue)) = try_device() else {
        eprintln!("atlas cache skipped: no GPU adapter");
        return;
    };
    let (_, _, surface) = probe_color_target(&device, "atlas cache", FRAME, FRAME);
    let renderer = crate::renderer::Renderer3D::new(&device, &surface, 1);
    renderer.set_shadow_atlas(true);
    renderer.set_shadow_atlas_cache(true);
    renderer.set_shadow_caster_stamp(1);
    let mesh = crate::mesh::create_sphere(&device, 1.0, 16, 12);
    renderer.upload_instances(
        &device,
        &queue,
        &[crate::renderer::InstanceData {
            model_matrix: glam::Mat4::IDENTITY,
            normal_matrix: glam::Mat4::IDENTITY,
            material_index: crate::renderer::MaterialIdx::from_raw(0),
        }],
    );
    let lights = [downward_spot()];
    renderer.set_lights(&queue, [0.0, 0.0, 0.0], &lights);
    assert!(renderer.shadow_atlas_stats().redrawn > 0);
    submit_shadows(&device, &queue, &renderer, &mesh);
    let first = renderer.atlas_tile_depth_for_tests(&device, &queue, 0);
    assert!(first < OCCLUDED_DEPTH, "spot tile stayed clear: {first}");
    renderer.set_lights(&queue, [0.0, 0.0, 0.0], &lights);
    assert_eq!(renderer.shadow_atlas_stats().redrawn, 0);
    submit_shadows(&device, &queue, &renderer, &mesh);
    let second = renderer.atlas_tile_depth_for_tests(&device, &queue, 0);
    assert!(second < OCCLUDED_DEPTH, "cached tile was cleared: {second}");
}

/// Two uploads before any pass must both ask for a redraw. Committing the
/// cache at `set_lights` would mark the tile done while it is still clear.
#[test]
fn two_uploads_before_the_pass_still_redraw() {
    let Some((device, queue)) = try_device() else {
        eprintln!("atlas cache skipped: no GPU adapter");
        return;
    };
    let (_, _, surface) = probe_color_target(&device, "atlas cache twice", FRAME, FRAME);
    let renderer = crate::renderer::Renderer3D::new(&device, &surface, 1);
    renderer.set_shadow_atlas(true);
    renderer.set_shadow_atlas_cache(true);
    renderer.set_shadow_caster_stamp(1);
    let mesh = crate::mesh::create_sphere(&device, 1.0, 16, 12);
    renderer.upload_instances(
        &device,
        &queue,
        &[crate::renderer::InstanceData {
            model_matrix: glam::Mat4::IDENTITY,
            normal_matrix: glam::Mat4::IDENTITY,
            material_index: crate::renderer::MaterialIdx::from_raw(0),
        }],
    );
    let lights = [downward_spot()];
    renderer.set_lights(&queue, [0.0, 0.0, 0.0], &lights);
    renderer.set_lights(&queue, [0.0, 0.0, 0.0], &lights);
    assert!(renderer.shadow_atlas_stats().redrawn > 0);
    submit_shadows(&device, &queue, &renderer, &mesh);
    let depth = renderer.atlas_tile_depth_for_tests(&device, &queue, 0);
    assert!(
        depth < OCCLUDED_DEPTH,
        "uncommitted tile stayed clear: {depth}"
    );
}

/// The atlas sample of one point light darkens the receiver, and that
/// darkening lands on the same pixels as the cube. A mirrored face or a
/// wrong face index moves the shadow off the cube's shadow.
#[test]
fn point_atlas_shadow_tracks_the_cube() {
    let Some((device, queue)) = try_device() else {
        eprintln!("atlas point image skipped: no GPU adapter");
        return;
    };
    let (target, view, surface) = probe_color_target(&device, "atlas point", FRAME, FRAME);
    let renderer = crate::renderer::Renderer3D::new(&device, &surface, 1);
    let mesh = crate::mesh::create_sphere(&device, 1.0, 16, 12);
    let mut gray = ornis_core::OpenPBRMaterial::dielectric();
    gray.base.color_rgb([0.8, 0.8, 0.8]);
    gray.specular.roughness(0.5);
    renderer.upload_materials(&device, &queue, &[gray, gray]);
    renderer.upload_instances(
        &device,
        &queue,
        &[placed([0.0, 0.0, 0.0], 2.0), placed([3.25, 2.6, 3.9], 0.6)],
    );
    let view_matrix = glam::camera::rh::view::look_at_mat4(
        glam::Vec3::new(0.0, 3.0, 10.0),
        glam::Vec3::new(0.0, 1.0, 0.0),
        glam::Vec3::Y,
    );
    let proj = glam::camera::rh::proj::directx::perspective(55.0f32.to_radians(), 1.0, 0.1, 100.0);
    renderer.set_camera(
        &queue,
        &(proj * view_matrix).to_cols_array_2d(),
        [0.0, 3.0, 10.0],
    );
    let paint = |atlas: bool, shadow: ShadowCast| -> Vec<u8> {
        renderer.set_shadow_atlas(atlas);
        renderer.set_lights(&queue, [0.05, 0.05, 0.08], &[point_light(shadow)]);
        let mut plan = crate::frame_exec::RenderFrame3D::new_with(
            surface.format,
            (FRAME, FRAME),
            crate::frame_exec::Technique::Deferred,
            crate::flags::Bloom::Off,
        );
        let encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("atlas point image"),
        });
        let mut encoder = encoder;
        plan.render(
            RenderContext {
                device: &device,
                queue: &queue,
                encoder: &mut encoder,
                target: &view,
            },
            &renderer,
            &mesh,
            2,
        );
        read_color_target(&device, &queue, encoder, &target, (FRAME, FRAME))
    };
    let cube = paint(false, ShadowCast::Enabled);
    let atlas = paint(true, ShadowCast::Enabled);
    let bare = paint(true, ShadowCast::Disabled);
    let vs_off = pixel_diff(&atlas, &bare);
    let vs_cube = pixel_diff(&atlas, &cube);
    assert!(
        vs_off > MIN_SHADOWED_PIXELS,
        "atlas point shadow had no visible effect: {vs_off} pixels"
    );
    assert!(
        vs_cube < vs_off,
        "atlas shadow does not land on the cube's shadow: atlas-vs-cube {vs_cube}, atlas-vs-off {vs_off}"
    );
}

fn submit_shadows(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &crate::renderer::Renderer3D,
    mesh: &crate::mesh::Mesh,
) {
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("atlas cache shadows"),
    });
    renderer.render_shadows(device, &mut encoder, mesh, 1);
    queue.submit([encoder.finish()]);
}

fn placed(translation: [f32; 3], scale: f32) -> crate::renderer::InstanceData {
    let model = glam::Mat4::from_scale_rotation_translation(
        glam::Vec3::splat(scale),
        glam::Quat::IDENTITY,
        glam::Vec3::from(translation),
    );
    crate::renderer::InstanceData {
        model_matrix: model,
        normal_matrix: model.inverse().transpose(),
        material_index: crate::renderer::MaterialIdx::from_raw(0),
    }
}

fn downward_spot() -> ornis_assets::scene::LightDesc {
    ornis_assets::scene::LightDesc::Spot {
        position: glam::Vec3::new(0.0, 6.0, 0.0),
        direction: ornis_core::units::UnitVec3::normalize(glam::Vec3::new(0.0, -1.0, 0.0))
            .expect("down"),
        intensity: 100.0,
        color: [1.0, 1.0, 1.0],
        range: ornis_core::units::Meters::new(30.0),
        inner_angle: ornis_core::units::Degrees::new(20.0),
        outer_angle: ornis_core::units::Degrees::new(40.0),
        shadow: ornis_assets::scene::ShadowCast::Enabled,
    }
}

fn point_light(shadow: ShadowCast) -> ornis_assets::scene::LightDesc {
    ornis_assets::scene::LightDesc::Point {
        position: glam::Vec3::new(5.0, 4.0, 6.0),
        intensity: 200.0,
        color: [1.0, 1.0, 1.0],
        range: ornis_core::units::Meters::new(30.0),
        shadow,
    }
}
