//! Full-frame gate for caller-prepared textured draws and material AO reset.

#[allow(dead_code)]
use super::common;

use ornis_render::Bloom;
use ornis_render::frame_exec::RenderFrame3D;
use ornis_render::render_backend::RenderContext;
use ornis_render::renderer::TexturedGbufferDraw;
use ornis_render::textures::{CpuImage, MaterialTextureSet, TextureCache, TextureRole};

fn opened(light: [f32; 3]) -> Option<common::HeadlessScene> {
    let mut scene = common::HeadlessScene::new()?;
    scene
        .renderer
        .ensure_textured_gbuffer(&scene.device, &scene.queue);
    scene.renderer.set_lights(&scene.queue, light, &[]);
    Some(scene)
}

fn black_image(
    scene: &common::HeadlessScene,
    cache: &mut TextureCache,
    role: TextureRole,
) -> ornis_render::textures::TextureHandle {
    let image = CpuImage::from_rgba8(1, 1, vec![0, 0, 0, 255]).expect("image");
    cache
        .upload_cached(&scene.device, &scene.queue, &image, role)
        .expect("texture")
}

fn textured_plan() -> RenderFrame3D {
    RenderFrame3D::new_textured(
        wgpu::TextureFormat::Rgba8Unorm,
        (common::SIZE, common::SIZE),
        Bloom::Off,
    )
}

fn draw<'a>(
    scene: &'a common::HeadlessScene,
    cache: &'a TextureCache,
    textures: &'a MaterialTextureSet,
) -> TexturedGbufferDraw<'a> {
    TexturedGbufferDraw {
        mesh: &scene.mesh,
        instance_offset: 0,
        instance_count: 1,
        textures,
        cache,
    }
}

fn render(
    scene: &common::HeadlessScene,
    plan: &mut RenderFrame3D,
    shared_count: u32,
    draws: &[TexturedGbufferDraw<'_>],
) -> Vec<u8> {
    let (target, view) = common::target(&scene.device, "textured frame target");
    let mut encoder = scene.device.create_command_encoder(&Default::default());
    plan.render_textured(
        RenderContext {
            device: &scene.device,
            queue: &scene.queue,
            encoder: &mut encoder,
            target: &view,
        },
        &scene.renderer,
        &scene.mesh,
        shared_count,
        &[],
        draws,
    )
    .expect("compatible frame");
    scene.queue.submit([encoder.finish()]);
    common::read_back(&scene.device, &scene.queue, &target)
}

#[test]
fn textured_frame_uses_material_ao_and_resets_it_for_legacy_geometry() {
    let Some(scene) = opened([0.8; 3]) else {
        return;
    };
    let mut cache = TextureCache::new();
    let occlusion = black_image(&scene, &mut cache, TextureRole::Occlusion);
    let white = MaterialTextureSet::default();
    let mut black = MaterialTextureSet::default();
    black.set(TextureRole::Occlusion, occlusion);
    black.occlusion_strength = 1.0;
    let mut plan = textured_plan();
    let lit = render(&scene, &mut plan, 0, &[draw(&scene, &cache, &white)]);
    let occluded = render(&scene, &mut plan, 0, &[draw(&scene, &cache, &black)]);
    assert!(lit.chunks_exact(4).any(|p| p[0] > 0), "geometry is lit");
    assert_ne!(lit, occluded, "material AO reaches deferred lighting");

    let reset = render(&scene, &mut plan, 1, &[]);
    let mut fresh = textured_plan();
    let neutral = render(&scene, &mut fresh, 1, &[]);
    assert_eq!(reset, neutral, "material AO is cleared on the next frame");
    assert!(
        neutral.chunks_exact(4).any(|p| p[0] > 0),
        "legacy geometry is lit"
    );
}

#[test]
fn textured_frame_with_ssao_and_gtao_runs_material_ao() {
    let Some(scene) = opened([0.8; 3]) else {
        return;
    };
    let mut cache = TextureCache::new();
    let handle = black_image(&scene, &mut cache, TextureRole::Occlusion);
    let white = MaterialTextureSet::default();
    let mut black = MaterialTextureSet::default();
    black.set(TextureRole::Occlusion, handle);
    black.occlusion_strength = 1.0;
    for method in [
        ornis_render::ao::AoMethod::Ssao,
        ornis_render::ao::AoMethod::Gtao,
    ] {
        let settings = ornis_render::ao::AoSettings::new(method, 0.5, 1.0, 0.025).unwrap();
        let mut plan = RenderFrame3D::new_textured_with_ao(
            wgpu::TextureFormat::Rgba8Unorm,
            (common::SIZE, common::SIZE),
            Bloom::Off,
            ornis_render::ao::AoWiring::new(settings),
        );
        let lit = render(&scene, &mut plan, 0, &[draw(&scene, &cache, &white)]);
        let dark = render(&scene, &mut plan, 0, &[draw(&scene, &cache, &black)]);
        assert!(
            lit.chunks_exact(4).any(|p| p[0] > 0),
            "{method:?} frame must be lit"
        );
        assert_ne!(lit, dark, "{method:?} must preserve material AO");
    }
}

#[test]
fn mixed_frame_delivers_emissive_map_without_changing_legacy() {
    let Some(scene) = opened([0.0; 3]) else {
        return;
    };
    let mut material = ornis_render::OpenPBRMaterial::dielectric();
    material.emission.luminance(8.0);
    material.emission.color_rgb([1.0, 0.6, 0.4]);
    scene
        .renderer
        .upload_materials(&scene.device, &scene.queue, &[material]);
    let instances: Vec<_> = [-0.8, 0.8]
        .into_iter()
        .map(|x| {
            let model = glam::Mat4::from_scale_rotation_translation(
                glam::Vec3::splat(0.55),
                glam::Quat::IDENTITY,
                glam::Vec3::new(x, 0.0, 0.0),
            );
            ornis_render::InstanceData {
                model_matrix: model,
                normal_matrix: model.inverse().transpose(),
                material_index: ornis_render::MaterialIdx::from_raw(0),
            }
        })
        .collect();
    scene
        .renderer
        .upload_instances(&scene.device, &scene.queue, &instances);
    let mut cache = TextureCache::new();
    let handle = black_image(&scene, &mut cache, TextureRole::Emissive);
    let fallback = MaterialTextureSet::default();
    let mut black = MaterialTextureSet::default();
    black.set(TextureRole::Emissive, handle);
    let mut plan = textured_plan();
    let textured = |textures| TexturedGbufferDraw {
        mesh: &scene.mesh,
        instance_offset: 1,
        instance_count: 1,
        textures,
        cache: &cache,
    };
    let white_frame = render(&scene, &mut plan, 1, &[textured(&fallback)]);
    let black_frame = render(&scene, &mut plan, 1, &[textured(&black)]);
    let red = |frame: &[u8], x: usize| {
        frame[((common::SIZE as usize / 2) * common::SIZE as usize + x) * 4]
    };
    let left_white = red(&white_frame, 34);
    let left_black = red(&black_frame, 34);
    let right_white = red(&white_frame, 94);
    let right_black = red(&black_frame, 94);
    assert!(left_white > 20 && right_white > 20, "fallback must emit");
    assert_eq!(
        left_white, left_black,
        "legacy is unaffected by textured draw"
    );
    assert!(
        right_white > right_black + 20,
        "emissive map must reach the frame"
    );
}
