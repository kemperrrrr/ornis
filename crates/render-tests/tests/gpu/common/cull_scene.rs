//! Scene pieces shared by the culling pixel gates (`frame_cull_parity.rs`,
//! `detail_cull_parity.rs`): the 320×180 frame, the camera, the gray
//! material, and one rendered frame of an uploaded instance batch, so the
//! gate binaries keep zero duplicated harness code.

#![allow(dead_code)]

use glam::{Mat4, Quat, Vec3};
use ornis_assets::scene::LightDesc;
use ornis_render::{InstanceData, MaterialIdx, Mesh, OpenPBRMaterial, Renderer3D};

use super::sized::{FrameSpec, render_and_readback};

/// Frame width in pixels.
pub const FRAME_W: u32 = 320;
/// Frame height in pixels.
pub const FRAME_H: u32 = 180;
/// Read-back format of the frame.
pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
/// Eye of [`camera_vp`].
pub const EYE: [f32; 3] = [0.0, 2.5, 9.0];
/// Target of [`camera_vp`].
pub const TARGET: [f32; 3] = [0.5, 0.0, 0.0];
/// Vertical field of view of [`camera_vp`] in degrees.
pub const FOV_Y_DEGREES: f32 = 55.0;
/// Ambient light of every frame.
pub const AMBIENT: [f32; 3] = [0.05, 0.05, 0.08];

/// The 320×180 frame.
pub fn frame_spec() -> FrameSpec {
    FrameSpec {
        size: (FRAME_W, FRAME_H),
        format: FORMAT,
    }
}

/// A uniformly scaled, unrotated instance at `translation`.
pub fn make_instance(translation: Vec3, scale: f32) -> InstanceData {
    instance_from(Mat4::from_scale_rotation_translation(
        Vec3::splat(scale),
        Quat::IDENTITY,
        translation,
    ))
}

/// The gray instance whose model is `model`.
pub fn instance_from(model: Mat4) -> InstanceData {
    InstanceData {
        model_matrix: model,
        normal_matrix: model.inverse().transpose(),
        material_index: MaterialIdx::from_raw(0),
    }
}

/// 55° perspective from [`EYE`] toward [`TARGET`], 0.1–100 m.
pub fn camera_vp() -> Mat4 {
    let view = glam::camera::rh::view::look_at_mat4(
        Vec3::from_array(EYE),
        Vec3::from_array(TARGET),
        Vec3::Y,
    );
    let proj = glam::camera::rh::proj::directx::perspective(
        FOV_Y_DEGREES.to_radians(),
        FRAME_W as f32 / FRAME_H as f32,
        0.1,
        100.0,
    );
    proj * view
}

/// The point `depth` metres down the view axis of [`camera_vp`] that
/// projects to `(ndc_x, ndc_y)`.
pub fn on_screen(ndc_x: f32, ndc_y: f32, depth: f32) -> Vec3 {
    let eye = Vec3::from_array(EYE);
    let axis = (Vec3::from_array(TARGET) - eye).normalize();
    let right = axis.cross(Vec3::Y).normalize();
    let up = right.cross(axis);
    let half_height = depth * (FOV_Y_DEGREES / 2.0).to_radians().tan();
    let half_width = half_height * FRAME_W as f32 / FRAME_H as f32;
    eye + axis * depth + right * (ndc_x * half_width) + up * (ndc_y * half_height)
}

/// Mid-gray dielectric of every instance.
pub fn gray_material() -> OpenPBRMaterial {
    let mut gray = OpenPBRMaterial::dielectric();
    gray.base.color_rgb([0.8, 0.8, 0.8]);
    gray.specular.roughness(0.5);
    gray
}

/// Uploads the batch's instances, the camera, and its lights into
/// `renderer` (materials already uploaded) and renders the batch's mesh
/// once through `render_scene`; returns the pixels.
pub fn render_batch(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &Renderer3D,
    (instances, mesh, lights): (&[InstanceData], &Mesh, &[LightDesc]),
) -> Vec<u8> {
    renderer.upload_instances(device, queue, instances);
    renderer.set_camera(queue, &camera_vp().to_cols_array_2d(), EYE);
    renderer.set_lights(queue, AMBIENT, lights);
    let count = instances.len() as u32;
    render_and_readback(device, queue, &frame_spec(), |encoder, target| {
        renderer.render_scene(device, queue, encoder, target, mesh, count);
    })
}
