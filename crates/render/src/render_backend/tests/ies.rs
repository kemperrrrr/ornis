//! IES profile GPU gate (#305): a direction-dependent profile darkens one
//! side of a point light while an isotropic profile is bit-identical to the
//! same light without one. Skipped when no adapter is available (CI without
//! GPU/lavapipe).

use super::super::*;
use super::*;
use crate::renderer::{InstanceData, MaterialIdx, Renderer3D};
use ornis_assets::ies::IesProfile;
use ornis_assets::scene::LightDesc;
use ornis_assets::scene::ShadowCast;

/// Probe size: small enough for lavapipe, large enough for the two sides.
const PROBE_W: u32 = 320;
const PROBE_H: u32 = 180;
/// Camera frame: high enough that both ±x ground points stay in view.
const EYE: glam::Vec3 = glam::Vec3::new(0.0, 30.0, 26.0);
/// Camera field of view.
const FOV: f32 = 60.0;
/// Camera near plane.
const NEAR: f32 = 0.5;
/// Camera far plane.
const FAR: f32 = 200.0;
/// Light height above the ground plane.
const LIGHT_Y: f32 = 2.0;
/// Light radiometric intensity.
const LIGHT_INTENSITY: f32 = 80.0;
/// Light cutoff radius.
const LIGHT_RANGE: f32 = 60.0;
/// Search radius (pixels) around a projected ground point.
const SAMPLE_RADIUS: i32 = 3;
/// Ground points sampled on either side of the light (the horizontal angle
/// from the light axis differs between them).
const PROBE_X: f32 = 4.0;
/// Half of the NDC ↔ UV mapping.
const NDC_HALF: f32 = 0.5;
/// Minimum brightness difference between the lit and the dark side, in
/// summed sRGB bytes.
const SIDE_MARGIN: u32 = 20;

/// Offscreen config matching the probe target.
fn probe_config() -> wgpu::SurfaceConfiguration {
    wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        width: PROBE_W,
        height: PROBE_H,
        present_mode: wgpu::PresentMode::AutoNoVsync,
        alpha_mode: wgpu::CompositeAlphaMode::Auto,
        view_formats: vec![],
        desired_maximum_frame_latency: 2,
        color_space: wgpu::SurfaceColorSpace::Auto,
    }
}

/// Camera matrices of the probe scene (view, projection, eye).
fn scene_camera() -> (glam::Mat4, glam::Mat4, [f32; 3]) {
    let view = glam::camera::rh::view::look_at_mat4(EYE, glam::Vec3::ZERO, glam::Vec3::Y);
    let proj = glam::camera::rh::proj::directx::perspective(
        FOV.to_radians(),
        PROBE_W as f32 / PROBE_H as f32,
        NEAR,
        FAR,
    );
    (view, proj, EYE.to_array())
}

/// World position → probe pixel.
// qual:allow(dry, duplicate) reason: "the NDC→pixel mapping is the same probe arithmetic as the clustered gate; sharing it would couple two independent GPU gates"
// qual:allow(dry, fragment) reason: "project, divide, map NDC to pixels: one expression sequence"
fn project_pixel(view_proj: &glam::Mat4, p: glam::Vec3) -> (i32, i32) {
    let clip = *view_proj * p.extend(1.0);
    let ndc = clip.truncate() / clip.w;
    let x = (ndc.x * NDC_HALF + NDC_HALF) * PROBE_W as f32;
    let y = (NDC_HALF - ndc.y * NDC_HALF) * PROBE_H as f32;
    (x as i32, y as i32)
}

/// One LM-63 type C file whose candela depends only on the horizontal
/// angle: `candela[i]` at `horizontal[i]`, repeated over the vertical axis.
fn lm63_profile(horizontal: &[f32], candela: &[f32]) -> String {
    let mut text = String::from("[TEST] ies gate\n[MANUFAC] ornis\nTILT=NONE\n");
    text.push_str(&format!(
        "1 1000 1.0 2 {} 1 2 0.1 0.1 0.0\n",
        horizontal.len()
    ));
    text.push_str("0 180\n");
    for angle in horizontal {
        text.push_str(&format!("{angle} "));
    }
    text.push('\n');
    for value in candela {
        // Horizontal-major: one block of two vertical values per column.
        text.push_str(&format!("{value} {value}\n"));
    }
    text
}

/// Direction-dependent profile: a narrow asymmetric band around 330° of
/// the horizontal circle, zero elsewhere. The +x probe sits at about 333°
/// (inside the band) and the −x probe at about 207° (outside it).
fn one_sided_profile() -> IesProfile {
    let mut angles = Vec::new();
    let mut candela = Vec::new();
    for step in 0..=36 {
        let angle = step as f32 * 10.0;
        angles.push(angle);
        candela.push(if (320.0..=340.0).contains(&angle) {
            1.0
        } else {
            0.0
        });
    }
    IesProfile::parse_lm63(lm63_profile(&angles, &candela).as_bytes()).expect("one-sided profile")
}

/// Isotropic horizontally, but full below the horizon and dark at the
/// zenith: the vertical axis of the table is the only variable.
fn vertical_falloff_profile() -> IesProfile {
    let text = "[TEST] vertical\nTILT=NONE\n\
                1 1000 1.0 3 1 1 2 0.1 0.1 0.0\n\
                0 90 180\n\
                0\n\
                1 1 0\n";
    IesProfile::parse_lm63(text.as_bytes()).expect("vertical profile")
}

/// Isotropic profile: every direction the same candela.
fn isotropic_profile() -> IesProfile {
    IesProfile::parse_lm63(lm63_profile(&[0.0], &[7.0]).as_bytes()).expect("isotropic profile")
}

/// Brightest pixel of the window around (`px`, `py`) as summed RGB.
fn brightness_in_window(pixels: &[u8], px: i32, py: i32) -> u32 {
    let mut best = 0u32;
    for dy in -SAMPLE_RADIUS..=SAMPLE_RADIUS {
        for dx in -SAMPLE_RADIUS..=SAMPLE_RADIUS {
            let x = (px + dx).clamp(0, PROBE_W as i32 - 1) as usize;
            let y = (py + dy).clamp(0, PROBE_H as i32 - 1) as usize;
            let offset = (y * PROBE_W as usize + x) * 4;
            let sum = pixels[offset] as u32 + pixels[offset + 1] as u32 + pixels[offset + 2] as u32;
            best = best.max(sum);
        }
    }
    best
}

/// Render the ground plane lit by one point light with `slots` IES slots
/// (`profiles` uploaded first when given) and read the RGBA8 pixels back.
fn render_pixels(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &Renderer3D,
    profiles: Option<&[IesProfile]>,
    slots: &[u32],
) -> Vec<u8> {
    if let Some(profiles) = profiles {
        let stats = renderer.set_ies_profiles(queue, profiles);
        assert_eq!(stats.accepted, 1, "the gate uploads one profile");
        assert_eq!(stats.rejected, 0, "the gate profiles fit");
    }
    // qual:allow(dry, fragment) reason: "the probe's setup sequence: target, mesh, material, instance and light"
    let (target, target_view, _) = probe::probe_color_target(device, "ies probe", PROBE_W, PROBE_H);
    let mesh = crate::mesh::create_plane(device, [120.0, 120.0]);
    let material = {
        let mut m = ornis_core::OpenPBRMaterial::dielectric();
        m.base.color_rgb([0.8, 0.8, 0.8]);
        m.specular.roughness(0.8);
        m
    };
    renderer.upload_materials(device, queue, &[material]);
    renderer.upload_instances(
        device,
        queue,
        &[InstanceData {
            model_matrix: glam::Mat4::IDENTITY,
            normal_matrix: glam::Mat4::IDENTITY,
            material_index: MaterialIdx::from_raw(0),
        }],
    );
    let light = LightDesc::Point {
        position: glam::Vec3::new(0.0, LIGHT_Y, 0.0),
        intensity: LIGHT_INTENSITY,
        color: [1.0, 1.0, 1.0],
        range: ornis_core::units::Meters::new(LIGHT_RANGE),
        shadow: ShadowCast::Disabled,
    };
    renderer.set_lights_with_ies(queue, [0.0, 0.0, 0.0], &[light], slots);
    let (view, proj, eye) = scene_camera();
    let view_proj = (proj * view).to_cols_array_2d();
    renderer.set_camera(queue, &view_proj, eye);
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("ies probe encoder"),
    });
    // Deferred only: the hybrid composite would add the un-IES forward pass
    // on top and hide the profile.
    renderer.render_deferred_frame(device, queue, &mut encoder, &target_view, &mesh);
    probe::read_color_target(device, queue, encoder, &target, (PROBE_W, PROBE_H))
}

/// A profile with a dark half dims that side of the point light and leaves
/// the other side lit.
#[test]
fn a_profile_darkens_one_direction_and_leaves_the_other() {
    let Some((device, queue)) = try_device() else {
        eprintln!("no GPU adapter; skipping IES direction gate");
        return;
    };
    let renderer = Renderer3D::new(&device, &probe_config(), 1);
    let pixels = render_pixels(
        &device,
        &queue,
        &renderer,
        Some(&[one_sided_profile()]),
        &[1],
    );
    let (view, proj, _) = scene_camera();
    let view_proj = proj * view;
    // With the fixture axis at +z and world up as the helper, the azimuth is
    // `atan2(-2, x)`: +x lands near 333° (inside the lit band) and −x near
    // 207° (the dark one).
    let lit = project_pixel(&view_proj, glam::Vec3::new(PROBE_X, 0.0, 0.0));
    let dark = project_pixel(&view_proj, glam::Vec3::new(-PROBE_X, 0.0, 0.0));
    let lit = brightness_in_window(&pixels, lit.0, lit.1);
    let dark = brightness_in_window(&pixels, dark.0, dark.1);
    eprintln!("IES direction gate: lit={lit} dark={dark}");
    assert!(
        lit > dark + SIDE_MARGIN,
        "the profile must dim the +x side: lit={lit} dark={dark}"
    );
}

/// An isotropic profile multiplies every direction by exactly one, so the
/// frame is bit-identical to the same light without a profile.
#[test]
fn an_isotropic_profile_is_the_no_profile_frame() {
    let Some((device, queue)) = try_device() else {
        eprintln!("no GPU adapter; skipping IES isotropic gate");
        return;
    };
    let renderer = Renderer3D::new(&device, &probe_config(), 1);
    // Warm up the lazy one-shot uploads (AO white, IBL faces) so both frames
    // below run the same passes.
    let _ = render_pixels(&device, &queue, &renderer, None, &[]);
    let without = render_pixels(&device, &queue, &renderer, None, &[]);
    let isotropic = render_pixels(
        &device,
        &queue,
        &renderer,
        Some(&[isotropic_profile()]),
        &[1],
    );
    assert_eq!(
        without, isotropic,
        "an isotropic profile must be the exact no-profile frame"
    );
}

/// The vertical axis of the table is read too: a profile that is full below
/// the horizon and dark at the zenith dims a steep ground point.
#[test]
fn a_profile_fades_with_the_vertical_angle() {
    let Some((device, queue)) = try_device() else {
        eprintln!("no GPU adapter; skipping IES vertical gate");
        return;
    };
    let renderer = Renderer3D::new(&device, &probe_config(), 1);
    let pixels = render_pixels(
        &device,
        &queue,
        &renderer,
        Some(&[vertical_falloff_profile()]),
        &[1],
    );
    let (view, proj, _) = scene_camera();
    let view_proj = proj * view;
    // Polar angle from the +z fixture axis: ~27° at z=+4, ~162° at z=−6.
    let near = project_pixel(&view_proj, glam::Vec3::new(0.0, 0.0, 4.0));
    let far = project_pixel(&view_proj, glam::Vec3::new(0.0, 0.0, -6.0));
    let near = brightness_in_window(&pixels, near.0, near.1);
    let far = brightness_in_window(&pixels, far.0, far.1);
    eprintln!("IES vertical gate: near={near} far={far}");
    assert!(
        near > far + SIDE_MARGIN,
        "the profile must fade toward the zenith: near={near} far={far}"
    );
}
