//! Large-world vs compatibility gates for depth-consuming passes (#156).
//!
//! Near-origin scenes run shadows/CSM, AO, fog, TAA, MSAA, decals,
//! particles and Hi-Z occlusion in both conventions and stay within a
//! tight byte tolerance. Skip contract matches the other headless gates.

#[path = "common/byte_deltas.rs"]
mod byte_deltas;
#[allow(dead_code)]
mod common;

use common::sized::{FrameSpec, render_and_readback};
use glam::{Mat4, Quat, Vec3, Vec4};
use ornis_core::Entity;
use ornis_core::units::{Degrees, Meters};
use ornis_render::decal::{Decal, DecalInstance};
use ornis_render::particles::{EmitterInstance, ParticleEmitter, ParticleForces};
use ornis_render::renderer::TexturedGbufferDraw;
use ornis_render::textures::{MaterialTextureSet, TextureCache};
use ornis_render::{
    AaWiring, AntiAliasMode, AoMethod, AoSettings, AoWiring, Bloom, CameraView, FogPlacement,
    FogSettings, FogState, FogWiring, InstanceData, LargeWorldConfig, MaterialIdx, OpenPBRMaterial,
    RenderContext, RenderFrame3D, Renderer3D, Technique, camera_view_projection_ex,
};

const W: u32 = 96;
const H: u32 = 96;
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const TOLERANCE: u8 = 6;
const MAX_DELTA: u8 = 16;

fn frame_spec() -> FrameSpec {
    FrameSpec {
        size: (W, H),
        format: FORMAT,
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

fn open(device: &wgpu::Device, samples: u32, config: LargeWorldConfig) -> Renderer3D {
    Renderer3D::new_with_large_world(device, &frame_spec().surface_config(), samples, config)
}

fn aim(queue: &wgpu::Queue, renderer: &Renderer3D, config: LargeWorldConfig) {
    let (vp, eye) = camera_view_projection_ex(&origin_view(), (W, H), config);
    renderer.set_camera(queue, &vp.to_cols_array_2d(), eye.to_array());
}

fn sphere_instance() -> InstanceData {
    InstanceData {
        model_matrix: Mat4::IDENTITY,
        normal_matrix: Mat4::IDENTITY,
        material_index: MaterialIdx::from_raw(0),
    }
}

fn lit_material() -> OpenPBRMaterial {
    let mut material = OpenPBRMaterial::dielectric();
    material.base.color_rgb([0.75, 0.4, 0.25]);
    material
}

fn shadowed_light() -> ornis_assets::scene::LightDesc {
    ornis_assets::scene::LightDesc::Directional {
        direction: ornis_core::units::UnitVec3::normalize(Vec3::new(0.3, 0.8, 0.5))
            .expect("non-zero direction"),
        intensity: 1.4,
        color: [1.0, 1.0, 1.0],
        shadow: ornis_assets::scene::ShadowCast::Enabled,
    }
}

fn assert_close(compat: &[u8], large: &[u8], label: &str) {
    let (over, max_delta) = byte_deltas::byte_deltas(compat, large, TOLERANCE);
    assert!(
        over * 50 < compat.len() && max_delta <= MAX_DELTA,
        "{label}: {over} bytes over {TOLERANCE}, max {max_delta}"
    );
}

fn render_plan(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &Renderer3D,
    mesh: &ornis_render::Mesh,
    mut plan: RenderFrame3D,
    frames: u32,
) -> Vec<u8> {
    let mut pixels = Vec::new();
    for _ in 0..frames {
        pixels = render_and_readback(device, queue, &frame_spec(), |encoder, view| {
            plan.render(
                RenderContext {
                    device,
                    queue,
                    encoder,
                    target: view,
                },
                renderer,
                mesh,
                1,
            );
        });
    }
    pixels
}

fn prepare_sphere(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    samples: u32,
    config: LargeWorldConfig,
) -> (Renderer3D, ornis_render::Mesh) {
    let renderer = open(device, samples, config);
    let mesh = ornis_render::create_sphere(device, 1.0, 12, 10);
    renderer.upload_materials(device, queue, &[lit_material()]);
    aim(queue, &renderer, config);
    renderer.upload_instances(device, queue, &[sphere_instance()]);
    renderer.set_lights(queue, [0.08, 0.08, 0.1], &[shadowed_light()]);
    renderer.set_csm_camera(0.1, 40.0, [0.0, 0.0, -1.0]);
    renderer.set_csm_casters([-1.2, -1.2, -1.2], [1.2, 1.2, 1.2]);
    (renderer, mesh)
}

fn compare_plan(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    samples: u32,
    label: &str,
    plan: impl Fn() -> RenderFrame3D,
    frames: u32,
    setup: impl Fn(&mut Renderer3D),
) {
    let render = |config: LargeWorldConfig| {
        let (mut renderer, mesh) = prepare_sphere(device, queue, samples, config);
        setup(&mut renderer);
        render_plan(device, queue, &renderer, &mesh, plan(), frames)
    };
    let compat = render(LargeWorldConfig::COMPATIBILITY);
    let large = render(LargeWorldConfig::LARGE_WORLD);
    assert_close(&compat, &large, label);
}

#[test]
fn large_world_csm_ao_fog_taa_match_compatibility() {
    let Some((_, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    compare_plan(
        &device,
        &queue,
        1,
        "csm",
        || RenderFrame3D::new_with(FORMAT, (W, H), Technique::Deferred, Bloom::Off),
        1,
        |_| {},
    );
    let ao = AoWiring::new(AoSettings::new(AoMethod::Ssao, 0.5, 1.0, 0.025).expect("ao"));
    compare_plan(
        &device,
        &queue,
        1,
        "ao",
        || RenderFrame3D::new_with_ao(FORMAT, (W, H), Technique::Deferred, Bloom::Off, ao),
        1,
        |_| {},
    );
    let fog = FogWiring::new(
        FogPlacement::AfterComposite,
        FogState::Enabled(FogSettings::try_from_raw([0.6, 0.7, 0.8], 0.04).expect("fog")),
    );
    compare_plan(
        &device,
        &queue,
        1,
        "fog",
        || RenderFrame3D::new_with_fog(FORMAT, (W, H), Technique::Deferred, Bloom::Off, fog),
        1,
        |_| {},
    );
    compare_plan(
        &device,
        &queue,
        1,
        "taa",
        || {
            RenderFrame3D::new_with_aa(
                FORMAT,
                (W, H),
                Technique::Deferred,
                Bloom::Off,
                AaWiring::new(AntiAliasMode::Taa),
            )
        },
        2,
        |renderer| renderer.set_anti_alias(AntiAliasMode::Taa),
    );
}

#[test]
fn large_world_msaa_decals_particles_hiz_match_compatibility() {
    let Some((_, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    compare_plan(
        &device,
        &queue,
        4,
        "msaa",
        || RenderFrame3D::new_with_samples(FORMAT, (W, H), Technique::Deferred, Bloom::Off, 4),
        1,
        |_| {},
    );
    compare_decals(&device, &queue);
    compare_plan(
        &device,
        &queue,
        1,
        "particles",
        || RenderFrame3D::new_with(FORMAT, (W, H), Technique::Hybrid, Bloom::Off),
        2,
        |renderer| {
            let emitter = ParticleEmitter {
                spawn_rate: 40.0,
                burst: 16,
                ..ParticleEmitter::default()
            };
            renderer.set_particles(
                &[EmitterInstance::placed(
                    Entity::new(1),
                    emitter,
                    Vec3::new(0.0, 0.4, 0.0),
                    Quat::IDENTITY,
                )],
                ParticleForces::default(),
            );
            renderer.set_frame_time(1.0 / 60.0);
        },
    );
    compare_plan(
        &device,
        &queue,
        1,
        "hiz",
        || RenderFrame3D::new_with(FORMAT, (W, H), Technique::Deferred, Bloom::Off),
        2,
        |renderer| {
            renderer.set_indirect_draw(true);
            renderer.set_occlusion_culling(true);
        },
    );
}

fn compare_decals(device: &wgpu::Device, queue: &wgpu::Queue) {
    let render = |config: LargeWorldConfig| {
        let (mut renderer, mesh) = prepare_sphere(device, queue, 1, config);
        renderer.ensure_textured_gbuffer(device, queue);
        let decal = Decal {
            half_extents: Vec3::splat(0.6),
            base_color: Vec4::new(0.1, 0.8, 0.2, 1.0),
            ..Decal::default()
        };
        renderer.set_decals(&[DecalInstance::new(&decal, Vec3::ZERO, Quat::IDENTITY)]);
        let cache = TextureCache::new();
        let textures = MaterialTextureSet::default();
        let draws = [TexturedGbufferDraw {
            mesh: &mesh,
            instance_offset: 0,
            instance_count: 1,
            textures: &textures,
            cache: &cache,
        }];
        let mut plan = RenderFrame3D::new_textured(FORMAT, (W, H), Bloom::Off);
        render_and_readback(device, queue, &frame_spec(), |encoder, view| {
            plan.render_textured(
                RenderContext {
                    device,
                    queue,
                    encoder,
                    target: view,
                },
                &renderer,
                &mesh,
                0,
                &[],
                &draws,
            )
            .expect("textured plan");
        })
    };
    assert_close(
        &render(LargeWorldConfig::COMPATIBILITY),
        &render(LargeWorldConfig::LARGE_WORLD),
        "decals",
    );
}
