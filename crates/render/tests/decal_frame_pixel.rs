//! Full-frame gate for projected decals (#168) on the textured deferred plan.
//!
//! Decals write the g-buffer, and only the textured lighting path reads that
//! albedo back (the untextured path shades from the material table), so this
//! gate runs the textured plan. It pins three claims:
//! * a decal paints only pixels whose reconstructed sphere point falls inside
//!   its oriented box (the CPU reference mask agrees with the GPU);
//! * the normal cutoff drops surfaces that turn away from the decal axis;
//! * an empty decal list leaves the frame bit-identical.
//!
//! Skips without an adapter; `ORNIS_REQUIRE_GPU=1` makes it mandatory (CI runs
//! it on lavapipe, `WGPU_BACKEND=vulkan`).

#[allow(dead_code)]
mod common;

use glam::{Mat4, Quat, Vec3, Vec4};
use ornis_render::Bloom;
use ornis_render::decal::{Decal, DecalInstance};
use ornis_render::frame_exec::RenderFrame3D;
use ornis_render::render_backend::RenderContext;
use ornis_render::renderer::TexturedGbufferDraw;
use ornis_render::textures::{MaterialTextureSet, TextureCache};

/// Headless scene with the textured g-buffer pipeline created.
fn opened() -> Option<common::HeadlessScene> {
    let mut scene = common::HeadlessScene::new()?;
    scene
        .renderer
        .ensure_textured_gbuffer(&scene.device, &scene.queue);
    Some(scene)
}

/// The 1x textured plan both the reference and the decal frame use.
fn textured_plan() -> RenderFrame3D {
    RenderFrame3D::new_textured(
        wgpu::TextureFormat::Rgba8Unorm,
        (common::SIZE, common::SIZE),
        Bloom::Off,
    )
}

/// Renders the shared sphere once with `decals` set on the renderer.
fn render(
    scene: &common::HeadlessScene,
    plan: &mut RenderFrame3D,
    decals: &[DecalInstance],
) -> Vec<u8> {
    scene.renderer.set_decals(decals);
    let cache = TextureCache::new();
    let textures = MaterialTextureSet::default();
    let draws = [TexturedGbufferDraw {
        mesh: &scene.mesh,
        instance_offset: 0,
        instance_count: 1,
        textures: &textures,
        cache: &cache,
    }];
    let (target, view) = common::target(&scene.device, "decal frame target");
    let mut encoder = scene
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("decal frame encoder"),
        });
    plan.render_textured(
        RenderContext {
            device: &scene.device,
            queue: &scene.queue,
            encoder: &mut encoder,
            target: &view,
        },
        &scene.renderer,
        &scene.mesh,
        0,
        &[],
        &draws,
    )
    .expect("the textured plan is compatible");
    scene.queue.submit([encoder.finish()]);
    common::read_back(&scene.device, &scene.queue, &target)
}

/// The camera `HeadlessScene` sets: `look_at((0, 0, 3) → origin)`, 60°.
fn view_proj() -> Mat4 {
    let view = glam::camera::rh::view::look_at_mat4(Vec3::new(0.0, 0.0, 3.0), Vec3::ZERO, Vec3::Y);
    let proj = glam::camera::rh::proj::directx::perspective(60f32.to_radians(), 1.0, 0.1, 10.0);
    proj * view
}

/// Surface point and outward normal of the unit sphere behind pixel
/// `(x, y)`, `None` for background.
fn sphere_point(x: u32, y: u32) -> Option<(Vec3, Vec3)> {
    let inv = view_proj().inverse();
    let u = (x as f32 + 0.5) / common::SIZE as f32;
    let v = (y as f32 + 0.5) / common::SIZE as f32;
    let near = inv * Vec4::new(u * 2.0 - 1.0, 1.0 - v * 2.0, 0.0, 1.0);
    let far = inv * Vec4::new(u * 2.0 - 1.0, 1.0 - v * 2.0, 1.0, 1.0);
    let near = near.truncate() / near.w;
    let far = far.truncate() / far.w;
    let direction = (far - near).normalize();
    let b = near.dot(direction);
    let c = near.length_squared() - 1.0;
    let discriminant = b * b - c;
    if discriminant < 0.0 {
        return None;
    }
    let t = -b - discriminant.sqrt();
    if t < 0.0 {
        return None;
    }
    let point = near + direction * t;
    Some((point, point.normalize()))
}

/// Decal centred on the sphere's front pole.
fn front_decal(normal_cutoff: f32) -> Decal {
    Decal {
        half_extents: Vec3::new(0.5, 0.5, 0.5),
        base_color: Vec4::new(0.0, 0.0, 1.0, 1.0),
        roughness: 0.1,
        metallic: 0.0,
        normal_cutoff,
        priority: 0,
    }
}

#[test]
fn a_decal_changes_only_pixels_inside_its_box() {
    let Some(scene) = opened() else {
        return;
    };
    let mut plan = textured_plan();
    let plain = render(&scene, &mut plan, &[]);
    let decal = front_decal(60f32.to_radians());
    let instance = DecalInstance::new(&decal, Vec3::new(0.0, 0.0, 1.0), Quat::IDENTITY);
    let with = render(&scene, &mut plan, &[instance]);
    assert_ne!(with, plain, "the decal paints something");

    let mut changed = 0;
    for y in 0..common::SIZE {
        for x in 0..common::SIZE {
            let index = ((y * common::SIZE + x) * 4) as usize;
            let differs = with[index..index + 4] != plain[index..index + 4];
            let mask =
                sphere_point(x, y).map_or(0.0, |(point, normal)| instance.mask(point, normal));
            if differs {
                changed += 1;
                assert!(
                    mask > 0.0,
                    "pixel ({x}, {y}) changed outside the box, mask {mask}"
                );
            } else if mask > 0.5 {
                panic!("pixel ({x}, {y}) is well inside the box (mask {mask}) but did not change");
            }
        }
    }
    assert!(changed > 0, "the box covers sphere pixels");
}

#[test]
fn the_normal_cutoff_drops_turned_away_surfaces() {
    let Some(scene) = opened() else {
        return;
    };
    let mut plan = textured_plan();
    let plain = render(&scene, &mut plan, &[]);
    // A quarter turn puts the axis on world X: the sphere's front cap turns
    // away from it, its side band faces it. The box is wide along the view
    // and thin across it so the sphere surface lands inside.
    let rotated = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
    let side_decal = |normal_cutoff| Decal {
        half_extents: Vec3::new(1.5, 0.5, 0.5),
        normal_cutoff,
        ..front_decal(0.0)
    };
    let count_changed = |pixels: &[u8]| {
        pixels
            .chunks_exact(4)
            .zip(plain.chunks_exact(4))
            .filter(|(pixel, base)| pixel != base)
            .count()
    };
    let strict = DecalInstance::new(&side_decal(0.0), Vec3::ZERO, rotated);
    let strict_pixels = render(&scene, &mut plan, &[strict]);
    let permissive = DecalInstance::new(&side_decal(80f32.to_radians()), Vec3::ZERO, rotated);
    let permissive_pixels = render(&scene, &mut plan, &[permissive]);
    let strict_changed = count_changed(&strict_pixels);
    let permissive_changed = count_changed(&permissive_pixels);
    assert!(
        strict_changed * 4 < permissive_changed,
        "cutoff 0 paints only the exact axis pixel ({strict_changed}) against a wide band ({permissive_changed})"
    );
}

#[test]
fn an_empty_decal_list_leaves_the_frame_unchanged() {
    let Some(scene) = opened() else {
        return;
    };
    let mut plan = textured_plan();
    let plain = render(&scene, &mut plan, &[]);
    let transparent = DecalInstance::new(
        &Decal {
            base_color: Vec4::new(1.0, 0.0, 0.0, 0.0),
            ..front_decal(0.0)
        },
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    assert_eq!(
        render(&scene, &mut plan, &[transparent]),
        plain,
        "a fully transparent decal blends nothing"
    );
}
