//! GPU integration tests for height fog inside the composite pipeline:
//! Hybrid forward layer, bloom, manual exposure, and editor outline (#165).

use super::common;
use super::height_fog::{
    FORMAT_SRGB, SIZE, make_vp, pixel, render_plan, surface, tex, try_device, try_sphere_setup,
};
use ornis_core::units::LinearRgb;
use ornis_render::auto_exposure::ExposureMode;
use ornis_render::render_backend::RenderContext;
use ornis_render::{
    AaWiring, AntiAliasMode, Bloom, FogDensity, FogSettings, FogState, InstanceData, MaterialIdx,
    OpenPBRMaterial, RenderFrame3D, Renderer3D, Technique, create_sphere,
};

fn render_plan_instances(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &Renderer3D,
    mesh: &ornis_render::Mesh,
    instance_count: u32,
    plan: &mut RenderFrame3D,
) -> Vec<u8> {
    let target_tex = tex(
        device,
        "fog plan target",
        FORMAT_SRGB,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
    );
    let target_view = target_tex.create_view(&wgpu::TextureViewDescriptor::default());
    let mut encoder = device.create_command_encoder(&Default::default());
    plan.render(
        RenderContext {
            device,
            queue,
            encoder: &mut encoder,
            target: &target_view,
        },
        renderer,
        mesh,
        instance_count,
    );
    queue.submit(Some(encoder.finish()));
    common::read_back(device, queue, &target_tex)
}

fn instance_at(translation: glam::Vec3, material: u32) -> InstanceData {
    let m = glam::Mat4::from_translation(translation);
    InstanceData {
        model_matrix: m,
        normal_matrix: m,
        material_index: MaterialIdx::from_raw(material),
    }
}

fn configure_camera(renderer: &Renderer3D, queue: &wgpu::Queue, z: f32, fov: f32, amb: [f32; 3]) {
    let eye = glam::Vec3::new(0.0, 0.0, z);
    let vp = make_vp(eye, glam::Vec3::ZERO, fov);
    renderer.set_camera(queue, &vp.to_cols_array_2d(), eye.to_array());
    renderer.set_lights(queue, amb, &[]);
}

fn height_fog_settings(rgb: [f32; 3], density: f32, falloff: f32) -> FogSettings {
    FogSettings::new(LinearRgb::new(rgb), FogDensity::expect_valid(density))
        .with_height(falloff, 0.0)
}

fn try_scene(radius: f32) -> Option<(wgpu::Device, wgpu::Queue, Renderer3D, ornis_render::Mesh)> {
    let (device, queue) = try_device()?;
    let renderer = Renderer3D::new(&device, &surface(FORMAT_SRGB), 1);
    let mesh = create_sphere(&device, radius, 16, 12);
    Some((device, queue, renderer, mesh))
}

#[test]
fn height_fog_preserves_hybrid_forward_object() {
    let Some((device, queue, renderer, mesh)) = try_scene(0.9) else {
        return;
    };
    let mut fwd = OpenPBRMaterial::glass();
    fwd.base.color(0.95, 0.1, 0.05, 1.0);
    fwd.emission.luminance(4.0);
    fwd.emission.color(0.95, 0.1, 0.05);
    renderer.upload_materials(&device, &queue, &[OpenPBRMaterial::dielectric(), fwd]);
    renderer.upload_instances(
        &device,
        &queue,
        &[
            instance_at(glam::Vec3::new(-1.3, 0.0, 0.0), 0),
            instance_at(glam::Vec3::new(1.3, 0.0, 0.0), 1),
        ],
    );
    configure_camera(&renderer, &queue, 5.5, 50.0, [0.15, 0.15, 0.18]);

    let mut plan = RenderFrame3D::new(FORMAT_SRGB, SIZE);
    renderer.set_fog(FogState::Disabled);
    let off = render_plan_instances(&device, &queue, &renderer, &mesh, 2, &mut plan);

    renderer.set_fog(FogState::Enabled(height_fog_settings(
        [0.1, 0.3, 0.9],
        0.12,
        0.15,
    )));
    let on = render_plan_instances(&device, &queue, &renderer, &mesh, 2, &mut plan);

    let (fwd_off, fwd_on) = (
        pixel(&off, (SIZE.0 * 3) / 4, SIZE.1 / 2),
        pixel(&on, (SIZE.0 * 3) / 4, SIZE.1 / 2),
    );
    assert!(fwd_off[0] > fwd_off[2] + 40, "off={fwd_off:?}");
    assert!(fwd_on[0] > fwd_on[2] + 20, "on={fwd_on:?} off={fwd_off:?}");
    assert!(fwd_on[2] > fwd_off[2] + 10, "on={fwd_on:?} off={fwd_off:?}");
}

#[test]
fn height_fog_preserves_bloom_and_exposure() {
    let Some((device, queue, renderer, mesh)) = try_scene(0.8) else {
        return;
    };
    let mut emissive = OpenPBRMaterial::dielectric();
    emissive.emission.luminance(14.0);
    emissive.emission.color(1.0, 0.6, 0.1);
    renderer.upload_materials(&device, &queue, &[emissive]);
    renderer.upload_instances(&device, &queue, &[instance_at(glam::Vec3::ZERO, 0)]);
    configure_camera(&renderer, &queue, 5.5, 45.0, [0.05, 0.05, 0.05]);
    renderer.set_fog(FogState::Enabled(height_fog_settings(
        [0.1, 0.2, 0.5],
        0.08,
        0.1,
    )));

    let mut plan_off = RenderFrame3D::new_with(FORMAT_SRGB, SIZE, Technique::Hybrid, Bloom::Off);
    let mut plan_on = RenderFrame3D::new_with(FORMAT_SRGB, SIZE, Technique::Hybrid, Bloom::On);
    let no_bloom = render_plan(&device, &queue, &renderer, &mesh, &mut plan_off);
    let with_bloom = render_plan(&device, &queue, &renderer, &mesh, &mut plan_on);

    let (mut halo_off, mut halo_on) = (0u64, 0u64);
    for y in (SIZE.1 / 4)..(SIZE.1 * 3 / 4) {
        for x in (SIZE.0 / 4)..(SIZE.0 * 3 / 4) {
            let dx = x as i32 - (SIZE.0 / 2) as i32;
            let dy = y as i32 - (SIZE.1 / 2) as i32;
            if (22 * 22..=34 * 34).contains(&(dx * dx + dy * dy)) {
                halo_off += u64::from(pixel(&no_bloom, x, y)[0]);
                halo_on += u64::from(pixel(&with_bloom, x, y)[0]);
            }
        }
    }
    assert!(halo_on > halo_off + 500, "bloom={halo_on} off={halo_off}");

    renderer.set_exposure_mode(ExposureMode::Manual { multiplier: 1.0 });
    let exp1 = render_plan(&device, &queue, &renderer, &mesh, &mut plan_off);
    renderer.set_exposure_mode(ExposureMode::Manual { multiplier: 2.5 });
    let exp25 = render_plan(&device, &queue, &renderer, &mesh, &mut plan_off);
    assert!(pixel(&exp25, 4, 4)[2] > pixel(&exp1, 4, 4)[2] + 25);
}

#[test]
fn height_fog_draws_before_editor_outline() {
    let Some((device, queue, mesh, renderer)) = try_sphere_setup(glam::Vec3::new(0.0, 0.0, 5.0))
    else {
        return;
    };
    renderer.set_anti_alias(AntiAliasMode::Fxaa);
    let mut plan = RenderFrame3D::new_with_aa_outline(
        FORMAT_SRGB,
        SIZE,
        Technique::Hybrid,
        Bloom::Off,
        AaWiring::new(AntiAliasMode::Fxaa),
    );
    let fog = height_fog_settings([0.35, 0.55, 0.9], 0.22, 0.15);

    renderer.set_fog(FogState::Disabled);
    plan.set_outline_flags(&[2u32]);
    let fog_off_outline = render_plan(&device, &queue, &renderer, &mesh, &mut plan);

    renderer.set_fog(FogState::Enabled(fog));
    plan.set_outline_flags(&[]);
    let fog_on_no_outline = render_plan(&device, &queue, &renderer, &mesh, &mut plan);

    plan.set_outline_flags(&[2u32]);
    let fog_on_outline = render_plan(&device, &queue, &renderer, &mesh, &mut plan);

    let bg_off = pixel(&fog_off_outline, 4, 4);
    let bg_on = pixel(&fog_on_outline, 4, 4);
    let bg_no_out = pixel(&fog_on_no_outline, 4, 4);
    assert!(bg_on[2] > bg_off[2] + 40, "on={bg_on:?} off={bg_off:?}");
    assert!((i16::from(bg_on[2]) - i16::from(bg_no_out[2])).abs() <= 2);

    let diff_pixels = fog_on_outline
        .chunks_exact(4)
        .zip(fog_on_no_outline.chunks_exact(4))
        .filter(|(a, b)| (0..3).any(|c| (i16::from(a[c]) - i16::from(b[c])).abs() > 20))
        .count();
    assert!(diff_pixels > 30, "diff_pixels={diff_pixels}");
}
