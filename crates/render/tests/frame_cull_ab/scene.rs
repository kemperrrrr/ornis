//! Scenes, camera, and lights of the frame A/B (see the crate docs).

use glam::{Mat4, Quat, Vec3};
use ornis_assets::scene::{LightDesc, ShadowCast};
use ornis_core::units::{Degrees, Meters, UnitVec3};
use ornis_render::{InstanceData, MaterialIdx};

/// Render target size.
const FRAME_W: u32 = 640;
const FRAME_H: u32 = 360;
/// Grid spacing (m) and instance radius (m).
pub(super) const SPACING: f32 = 3.0;
pub(super) const RADIUS: f32 = 0.5;
/// Camera eye and target: a corner of the grid seen from above.
pub(super) const EYE: [f32; 3] = [-10.0, 15.0, -10.0];
const TARGET: [f32; 3] = [40.0, 0.0, 40.0];

/// One A/B scene.
#[derive(Debug, Clone, Copy)]
pub(super) struct SceneSpec {
    pub(super) label: &'static str,
    pub(super) count: usize,
    /// Sphere tessellation (segments, rings).
    pub(super) tessellation: (u32, u32),
    /// Whether 1 % of the instances move every frame.
    pub(super) moving: bool,
    /// Whether the spot and point lights cast shadows too.
    pub(super) all_lights: bool,
    /// Camera far plane (m): bounds the visible share.
    pub(super) far: f32,
}

pub(super) const SCENES: [SceneSpec; 2] = [
    SceneSpec {
        label: "vertex",
        count: 1_000_000,
        tessellation: (24, 16),
        moving: false,
        all_lights: false,
        far: 200.0,
    },
    SceneSpec {
        label: "cpu",
        count: 100_000,
        tessellation: (8, 6),
        moving: true,
        all_lights: true,
        far: 120.0,
    },
];

/// Instance of radius [`RADIUS`] at `center`.
fn instance_at(center: Vec3) -> InstanceData {
    let model = Mat4::from_scale_rotation_translation(Vec3::splat(RADIUS), Quat::IDENTITY, center);
    InstanceData {
        model_matrix: model,
        normal_matrix: model.inverse().transpose(),
        material_index: MaterialIdx::from_raw(0),
    }
}

/// `count` instances on a square grid in the `y = 0` plane.
pub(super) fn grid(count: usize) -> Vec<InstanceData> {
    let side = (count as f64).sqrt().ceil() as usize;
    (0..count)
        .map(|index| {
            let (x, z) = ((index % side) as f32, (index / side) as f32);
            instance_at(Vec3::new(x * SPACING, 0.0, z * SPACING))
        })
        .collect()
}

/// Camera from [`EYE`] towards [`TARGET`] with a `far` plane (m).
pub(super) fn camera(far: f32) -> Mat4 {
    let eye = Vec3::from_array(EYE);
    let view = glam::camera::rh::view::look_at_mat4(eye, Vec3::from_array(TARGET), Vec3::Y);
    let aspect = FRAME_W as f32 / FRAME_H as f32;
    let proj =
        glam::camera::rh::proj::directx::perspective(60.0_f32.to_radians(), aspect, 0.1, far);
    proj * view
}

/// Shadowed directional key light, plus a shadowed spot and point light
/// inside the camera view when `all` holds.
pub(super) fn lights(all: bool) -> Vec<LightDesc> {
    let unit = |v: Vec3| UnitVec3::normalize(v).expect("non-zero axis");
    let mut lights = vec![LightDesc::Directional {
        direction: unit(Vec3::new(0.4, 0.85, 0.3)),
        intensity: 1.2,
        color: [1.0, 1.0, 1.0],
        shadow: ShadowCast::Enabled,
    }];
    if all {
        lights.push(LightDesc::Spot {
            position: Vec3::new(20.0, 12.0, 20.0),
            direction: unit(Vec3::new(0.2, -1.0, 0.1)),
            intensity: 60.0,
            color: [1.0, 0.9, 0.8],
            range: Meters::new(30.0),
            inner_angle: Degrees::new(20.0),
            outer_angle: Degrees::new(35.0),
            shadow: ShadowCast::Enabled,
        });
        lights.push(LightDesc::Point {
            position: Vec3::new(12.0, 4.0, 15.0),
            intensity: 40.0,
            color: [0.8, 0.9, 1.0],
            range: Meters::new(15.0),
            shadow: ShadowCast::Enabled,
        });
    }
    lights
}

pub(super) fn surface_config() -> wgpu::SurfaceConfiguration {
    wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format: wgpu::TextureFormat::Rgba8Unorm,
        width: FRAME_W,
        height: FRAME_H,
        present_mode: wgpu::PresentMode::AutoNoVsync,
        alpha_mode: wgpu::CompositeAlphaMode::Auto,
        view_formats: vec![],
        desired_maximum_frame_latency: 1,
        color_space: wgpu::SurfaceColorSpace::Auto,
    }
}
