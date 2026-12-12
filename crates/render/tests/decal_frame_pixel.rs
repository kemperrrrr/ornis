// qual:allow(srp, file_length=642) reason: "the decal gates share one harness: mask agreement, material, ordering, 4x per-sample and edge scenarios are each a small test"
//! Full-frame gate for projected decals (#168) on the textured deferred plan.
//!
//! Decals write the g-buffer, and only the textured lighting path reads that
//! albedo back (the untextured path shades from the material table), so this
//! gate runs the textured plan. It pins these claims:
//! * a decal paints only pixels whose reconstructed sphere point falls inside
//!   its oriented box (the CPU reference mask agrees with the GPU, with a
//!   one-pixel tolerance on the silhouette);
//! * the normal cutoff drops surfaces that turn away from the decal axis;
//! * a fully transparent decal leaves the frame bit-identical;
//! * roughness/metallic reach the material-params layer even when the albedo
//!   is unchanged;
//! * the last decal of the list composites on top;
//! * the 4x plan shades each sample against its own depth, so a pixel whose
//!   center is outside the mask never changes by a full pixel's worth;
//! * a box behind the camera or off screen paints nothing, a camera inside
//!   the box paints everything visible, the buffer grows and is reused, and
//!   one `set_decals` serves two recordings.
//!
//! Skips without an adapter; `ORNIS_REQUIRE_GPU=1` makes it mandatory (CI runs
//! it on lavapipe, `WGPU_BACKEND=vulkan`).

#[allow(dead_code)]
mod common;

use glam::{Mat4, Quat, Vec3, Vec4};
use ornis_render::Bloom;
use ornis_render::decal::{Decal, DecalInstance, MAX_DECALS};
use ornis_render::frame_exec::RenderFrame3D;
use ornis_render::render_backend::RenderContext;
use ornis_render::renderer::TexturedGbufferDraw;
use ornis_render::textures::{MaterialTextureSet, TextureCache};

/// Headless scene with the textured g-buffer pipeline created.
fn opened() -> Option<common::HeadlessScene> {
    opened_at(1)
}

/// Headless scene at `sample_count`, textured pipeline created; `None`
/// (skip) when the adapter cannot provide that sample count.
fn opened_at(sample_count: u32) -> Option<common::HeadlessScene> {
    let mut scene = common::HeadlessScene::with_samples(sample_count)?;
    scene
        .renderer
        .ensure_textured_gbuffer(&scene.device, &scene.queue);
    Some(scene)
}

/// The textured plan both the reference and the decal frame use.
fn textured_plan(sample_count: u32) -> RenderFrame3D {
    RenderFrame3D::new_textured_samples(
        wgpu::TextureFormat::Rgba8Unorm,
        (common::SIZE, common::SIZE),
        Bloom::Off,
        sample_count,
    )
}

/// A scene at `sample_count`, its plan and the empty reference frame.
fn plain_frame(sample_count: u32) -> Option<(common::HeadlessScene, RenderFrame3D, Vec<u8>)> {
    let scene = opened_at(sample_count)?;
    let mut plan = textured_plan(sample_count);
    let plain = render(&scene, &mut plan, &[]);
    Some((scene, plan, plain))
}

/// Renders the shared sphere once with `decals` set on the renderer.
fn render(
    scene: &common::HeadlessScene,
    plan: &mut RenderFrame3D,
    decals: &[DecalInstance],
) -> Vec<u8> {
    scene.renderer.set_decals(decals);
    record(scene, plan)
}

/// Renders the shared sphere once with whatever decals the renderer holds.
fn record(scene: &common::HeadlessScene, plan: &mut RenderFrame3D) -> Vec<u8> {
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

/// CPU reference mask at pixel `(x, y)`, `0` outside the image.
fn mask_at(instance: &DecalInstance, x: i64, y: i64) -> f32 {
    if x < 0 || y < 0 || x >= common::SIZE as i64 || y >= common::SIZE as i64 {
        return 0.0;
    }
    sphere_point(x as u32, y as u32).map_or(0.0, |(point, normal)| instance.mask(point, normal))
}

/// Largest CPU mask in the one-pixel neighbourhood of `(x, y)`.
///
/// The GPU normal comes from a tessellated sphere and finite depth
/// differences, so a silhouette pixel can land one pixel off the analytic
/// mask; a pixel may only be called "outside" when the whole neighbourhood is.
fn neighbourhood_mask(instance: &DecalInstance, x: u32, y: u32) -> f32 {
    let (x, y) = (x as i64, y as i64);
    let mut largest = 0.0f32;
    for dy in -1..=1 {
        for dx in -1..=1 {
            largest = largest.max(mask_at(instance, x + dx, y + dy));
        }
    }
    largest
}

/// Runs `visit` for every pixel of the frame.
fn for_each_pixel(mut visit: impl FnMut(u32, u32)) {
    for y in 0..common::SIZE {
        for x in 0..common::SIZE {
            visit(x, y);
        }
    }
}

/// Uploads one 1x1 map `texel` into `cache`, returning its handle.
fn upload_map(
    scene: &common::HeadlessScene,
    cache: &mut TextureCache,
    role: ornis_render::TextureRole,
    texel: [u8; 4],
) -> ornis_render::textures::TextureHandle {
    let image = ornis_render::textures::CpuImage::from_rgba8(1, 1, texel.to_vec())
        .expect("a 1x1 image is valid");
    cache
        .upload_cached(&scene.device, &scene.queue, &image, role)
        .expect("upload the map")
}

/// The plain frame and the frame with `decals` recorded.
fn frame_pair(
    scene: &common::HeadlessScene,
    plan: &mut RenderFrame3D,
    decals: &[DecalInstance],
) -> (Vec<u8>, Vec<u8>) {
    let plain = render(scene, plan, &[]);
    let with = render(scene, plan, decals);
    (plain, with)
}

/// Asserts the GPU changed exactly the pixels the CPU mask covers (with the
/// silhouette tolerance) and returns how many changed.
///
/// A pixel well inside the analytic mask may still be missed: the rendered
/// sphere is tessellated and inscribed in the analytic one. Those misses are
/// counted and must stay a thin ring (at most a tenth of the covered pixels).
fn assert_mask_agreement(with: &[u8], plain: &[u8], instance: &DecalInstance) -> usize {
    let mut changed = 0;
    let mut inside = 0;
    let mut missed = 0;
    for_each_pixel(|x, y| {
        let index = ((y * common::SIZE + x) * 4) as usize;
        let differs = with[index..index + 4] != plain[index..index + 4];
        let mask = mask_at(instance, x as i64, y as i64);
        if mask > 0.5 {
            inside += 1;
        }
        if differs {
            changed += 1;
            assert!(
                neighbourhood_mask(instance, x, y) > 0.0,
                "pixel ({x}, {y}) changed outside the box, mask {mask}"
            );
        } else if mask > 0.5 {
            missed += 1;
        }
    });
    assert!(
        missed * 10 <= inside,
        "{missed} of {inside} covered pixels did not change"
    );
    changed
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

/// Front-pole decal with the given material and colour.
fn front_instance(color: Vec4, roughness: f32, metallic: f32) -> DecalInstance {
    DecalInstance::new(
        &Decal {
            base_color: color,
            roughness,
            metallic,
            ..front_decal(60f32.to_radians())
        },
        Vec3::new(0.0, 0.0, 1.0),
        Quat::IDENTITY,
    )
}

#[test]
fn a_textured_decal_samples_its_material_maps() {
    let Some(scene) = opened() else {
        return;
    };
    let mut plan = textured_plan(1);
    let instance = front_instance(Vec4::new(1.0, 1.0, 1.0, 1.0), 0.1, 0.0);
    let (plain, flat) = frame_pair(&scene, &mut plan, &[instance]);

    // A solid red base-colour map (green and blue zero) replaces the white.
    let mut cache = TextureCache::new();
    let handle = upload_map(
        &scene,
        &mut cache,
        ornis_render::TextureRole::BaseColor,
        [255, 0, 0, 255],
    );
    let set = MaterialTextureSet {
        base_color: Some(handle),
        ..Default::default()
    };
    let table = [Some(set)];
    let textured = DecalInstance {
        material: Some(ornis_render::MaterialIdx::from_raw(0)),
        ..instance
    };
    scene
        .renderer
        .set_decals_textured(&[textured], &table, &cache);
    let with_texture = record(&scene, &mut plan);
    assert_ne!(with_texture, flat, "the map changes the painted pixels");

    // Mean green of the pixels the decal changed: the red map must lower it.
    let green_mean = |pixels: &[u8]| {
        let mut sum = 0u64;
        let mut count = 0u64;
        for_each_pixel(|x, y| {
            let index = ((y * common::SIZE + x) * 4) as usize;
            if pixels[index..index + 4] != plain[index..index + 4] {
                sum += pixels[index + 1] as u64;
                count += 1;
            }
        });
        assert!(count > 0, "the decal paints something");
        sum as f32 / count as f32
    };
    assert!(
        green_mean(&with_texture) + 10.0 < green_mean(&flat),
        "the red map wins: {} vs {}",
        green_mean(&with_texture),
        green_mean(&flat)
    );
}

#[test]
// qual:allow(dry, fragment) reason: "the textured gates repeat the open/upload/record setup; the helpers keep the bodies short"
fn a_normal_map_changes_the_shading() {
    let Some(scene) = opened() else {
        return;
    };
    let mut plan = textured_plan(1);
    let instance = front_instance(Vec4::new(1.0, 1.0, 1.0, 1.0), 0.1, 0.0);
    let (_, flat) = frame_pair(&scene, &mut plan, &[instance]);
    let mut cache = TextureCache::new();
    // A normal map tilted toward tangent +X.
    let handle = upload_map(
        &scene,
        &mut cache,
        ornis_render::TextureRole::Normal,
        [255, 128, 255, 255],
    );
    let table = [Some(MaterialTextureSet {
        normal: Some(handle),
        normal_scale: 1.0,
        ..Default::default()
    })];
    let textured = DecalInstance {
        material: Some(ornis_render::MaterialIdx::from_raw(0)),
        ..instance
    };
    scene
        .renderer
        .set_decals_textured(&[textured], &table, &cache);
    assert_ne!(
        record(&scene, &mut plan),
        flat,
        "the tilted normal map changes the shading"
    );
}

#[test]
// qual:allow(dry, fragment) reason: "the textured gates repeat the open/upload/record setup; the helpers keep the bodies short"
fn an_unresolved_texture_binds_the_fallback() {
    let Some(scene) = opened() else {
        return;
    };
    let instance = front_instance(Vec4::new(1.0, 1.0, 1.0, 1.0), 0.1, 0.0);
    let mut plan = textured_plan(1);
    let flat = render(&scene, &mut plan, &[instance]);
    let cache = TextureCache::new();
    // A handle that was never uploaded: the view falls back to white.
    let table = [Some(MaterialTextureSet {
        base_color: Some(ornis_render::textures::TextureHandle::from_raw(7)),
        ..Default::default()
    })];
    let textured = DecalInstance {
        material: Some(ornis_render::MaterialIdx::from_raw(0)),
        ..instance
    };
    scene
        .renderer
        .set_decals_textured(&[textured], &table, &cache);
    assert_eq!(
        record(&scene, &mut plan),
        flat,
        "a dead handle falls back to white"
    );
}

#[test]
fn a_decal_changes_only_pixels_inside_its_box() {
    let Some(scene) = opened() else {
        return;
    };
    let mut plan = textured_plan(1);
    let decal = front_decal(60f32.to_radians());
    let instance = DecalInstance::new(&decal, Vec3::new(0.0, 0.0, 1.0), Quat::IDENTITY);
    let (plain, with) = frame_pair(&scene, &mut plan, &[instance]);
    assert_ne!(with, plain, "the decal paints something");
    assert!(
        assert_mask_agreement(&with, &plain, &instance) > 0,
        "the box covers sphere pixels"
    );
}

#[test]
fn the_normal_cutoff_drops_turned_away_surfaces() {
    let Some(scene) = opened() else {
        return;
    };
    let mut plan = textured_plan(1);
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
fn a_transparent_decal_leaves_the_frame_unchanged() {
    let Some(scene) = opened() else {
        return;
    };
    let mut plan = textured_plan(1);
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

#[test]
fn the_material_parameters_reach_the_gbuffer() {
    let Some(scene) = opened() else {
        return;
    };
    let mut plan = textured_plan(1);
    // Identical albedo: only roughness/metallic differ, so a different frame
    // proves the material-params blend actually applies (review F1).
    let matte = render(
        &scene,
        &mut plan,
        &[front_instance(Vec4::new(0.0, 0.0, 1.0, 1.0), 0.05, 0.0)],
    );
    let shiny = render(
        &scene,
        &mut plan,
        &[front_instance(Vec4::new(0.0, 0.0, 1.0, 1.0), 0.95, 1.0)],
    );
    assert_ne!(matte, shiny, "roughness/metallic change the shaded frame");
}

#[test]
fn the_last_decal_composites_on_top() {
    let Some(scene) = opened() else {
        return;
    };
    let mut plan = textured_plan(1);
    let red = front_instance(Vec4::new(1.0, 0.0, 0.0, 1.0), 0.5, 0.0);
    let blue = front_instance(Vec4::new(0.0, 0.0, 1.0, 1.0), 0.5, 0.0);
    let red_then_blue = render(&scene, &mut plan, &[red, blue]);
    let blue_then_red = render(&scene, &mut plan, &[blue, red]);
    assert_ne!(red_then_blue, blue_then_red, "draw order matters");
    let mean = |pixels: &[u8]| {
        let mut red_sum = 0u64;
        let mut blue_sum = 0u64;
        let mut count = 0u64;
        for_each_pixel(|x, y| {
            if mask_at(&red, x as i64, y as i64) > 0.5 && mask_at(&blue, x as i64, y as i64) > 0.5 {
                let index = ((y * common::SIZE + x) * 4) as usize;
                red_sum += pixels[index] as u64;
                blue_sum += pixels[index + 2] as u64;
                count += 1;
            }
        });
        assert!(count > 0, "the boxes overlap on the sphere");
        (
            red_sum as f32 / count as f32,
            blue_sum as f32 / count as f32,
        )
    };
    let (red_first, blue_last) = mean(&red_then_blue);
    assert!(
        blue_last > red_first,
        "blue drawn last wins: {blue_last} > {red_first}"
    );
    let (red_last, blue_first) = mean(&blue_then_red);
    assert!(
        red_last > blue_first,
        "red drawn last wins: {red_last} > {blue_first}"
    );
}

/// Euclidean RGB distance of one pixel between two frames.
fn color_delta(a: &[u8], b: &[u8], index: usize) -> f32 {
    let mut sum = 0.0f32;
    for channel in 0..3 {
        let difference = a[index + channel] as f32 - b[index + channel] as f32;
        sum += difference * difference;
    }
    sum.sqrt()
}

#[test]
fn the_4x_plan_shades_each_sample_against_its_own_depth() {
    let Some((scene, mut plan, plain)) = plain_frame(4) else {
        return;
    };
    let instance = front_instance(Vec4::new(0.0, 0.0, 1.0, 1.0), 0.1, 0.0);
    let with = render(&scene, &mut plan, &[instance]);
    assert_ne!(with, plain, "the decal paints at 4x");
    assert!(
        assert_mask_agreement(&with, &plain, &instance) > 0,
        "the box covers sphere pixels at 4x"
    );

    // A pixel whose center is outside the mask can still have covered samples.
    // With per-sample shading at most three of four samples are inside the
    // decal (a convex silhouette leaves at least one sample outside when the
    // center is), so the resolved change is at most 3/4 of the fully covered
    // reference. The 0.95 bound leaves room for resolve/lighting rounding while
    // still rejecting the full change a sample-0 read would paint on every
    // covered sample.
    let delta = |index: usize| color_delta(&with, &plain, index);
    let mut inside: Vec<f32> = Vec::new();
    for_each_pixel(|x, y| {
        if mask_at(&instance, x as i64, y as i64) > 0.99 {
            inside.push(delta(((y * common::SIZE + x) * 4) as usize));
        }
    });
    inside.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    assert!(!inside.is_empty(), "some pixel is well inside the box");
    let full = inside[inside.len() * 9 / 10];
    assert!(full > 1.0, "the decal changes inside pixels: {full}");
    let mut outside_changed = 0;
    for_each_pixel(|x, y| {
        if mask_at(&instance, x as i64, y as i64) > 0.0 {
            return;
        }
        let change = delta(((y * common::SIZE + x) * 4) as usize);
        if change > 0.0 {
            outside_changed += 1;
        }
        assert!(
            change <= 0.95 * full,
            "pixel ({x}, {y}) outside the mask changed by {change} of {full} \
             (all samples painted from one depth?)"
        );
    });
    let _ = outside_changed;

    // Cost report, not asserted (timing on a shared runner is noisy): a full
    // list of 64 decals at 4x, for the frame budget. The scissor bounds each
    // decal to its screen footprint and per-sample shading runs once per
    // covered sample.
    let many: Vec<DecalInstance> = (0..MAX_DECALS)
        .map(|index| {
            let offset = (index as f32 - MAX_DECALS as f32 / 2.0) * 0.01;
            DecalInstance::new(
                &Decal {
                    base_color: Vec4::new(0.0, 0.0, 1.0, 0.5),
                    ..front_decal(60f32.to_radians())
                },
                Vec3::new(offset, 0.0, 1.0),
                Quat::IDENTITY,
            )
        })
        .collect();
    let started = std::time::Instant::now();
    let _ = render(&scene, &mut plan, &many);
    eprintln!(
        "decal cost at 4x, {MAX_DECALS} decals, {}x{}: {:?}",
        common::SIZE,
        common::SIZE,
        started.elapsed()
    );
}

#[test]
fn a_decal_behind_the_camera_or_off_screen_paints_nothing() {
    let Some(scene) = opened() else {
        return;
    };
    let mut plan = textured_plan(1);
    let plain = render(&scene, &mut plan, &[]);
    // Behind the eye the projected rect falls back to the viewport, but every
    // surface point is outside the box.
    let behind = DecalInstance::new(
        &front_decal(60f32.to_radians()),
        Vec3::new(0.0, 0.0, 10.0),
        Quat::IDENTITY,
    );
    assert_eq!(render(&scene, &mut plan, &[behind]), plain);
    let off_screen = DecalInstance::new(
        &front_decal(60f32.to_radians()),
        Vec3::new(100.0, 0.0, 0.0),
        Quat::IDENTITY,
    );
    assert_eq!(render(&scene, &mut plan, &[off_screen]), plain);
    // Partially off screen: the scissor rect is clamped, the visible part
    // still paints inside the mask.
    let partial = DecalInstance::new(
        &Decal {
            half_extents: Vec3::splat(1.0),
            ..front_decal(60f32.to_radians())
        },
        Vec3::new(1.0, 0.0, 1.0),
        Quat::IDENTITY,
    );
    let with_partial = render(&scene, &mut plan, &[partial]);
    assert!(assert_mask_agreement(&with_partial, &plain, &partial) > 0);
}

#[test]
fn a_camera_inside_the_box_paints_the_visible_surface() {
    let Some(scene) = opened() else {
        return;
    };
    let mut plan = textured_plan(1);
    // The eye sits inside a large box: every visible point is inside it, and
    // the corners cross the eye plane so the rect is the whole viewport.
    let instance = DecalInstance::new(
        &Decal {
            half_extents: Vec3::splat(10.0),
            normal_cutoff: std::f32::consts::FRAC_PI_2,
            ..front_decal(0.0)
        },
        Vec3::new(0.0, 0.0, 3.0),
        Quat::IDENTITY,
    );
    let (plain, with) = frame_pair(&scene, &mut plan, &[instance]);
    assert_ne!(with, plain);
    assert!(assert_mask_agreement(&with, &plain, &instance) > 0);
}

#[test]
// qual:allow(dry, fragment) reason: "the buffer gates repeat the one-many-one setup"
fn the_instance_buffer_grows_and_is_reused() {
    let Some(scene) = opened() else {
        return;
    };
    let mut plan = textured_plan(1);
    let plain = render(&scene, &mut plan, &[]);
    let one = front_instance(Vec4::new(0.0, 0.0, 1.0, 1.0), 0.1, 0.0);
    let single = render(&scene, &mut plan, &[one]);
    assert_ne!(single, plain);
    // A full list needs a much larger buffer than the first frame.
    let many: Vec<DecalInstance> = (0..MAX_DECALS)
        .map(|index| {
            let offset = (index as f32 - MAX_DECALS as f32 / 2.0) * 0.01;
            DecalInstance::new(
                &Decal {
                    base_color: Vec4::new(0.0, 1.0, 0.0, 0.5),
                    ..front_decal(60f32.to_radians())
                },
                Vec3::new(offset, 0.0, 1.0),
                Quat::IDENTITY,
            )
        })
        .collect();
    let full = render(&scene, &mut plan, &many);
    assert_ne!(full, single);
    // Cost report, not asserted: the same 64 decals at 1x (one invocation per
    // pixel) for comparison with the 4x print in the per-sample test.
    let started = std::time::Instant::now();
    let _ = render(&scene, &mut plan, &many);
    eprintln!(
        "decal cost at 1x, {MAX_DECALS} decals, {}x{}: {:?}",
        common::SIZE,
        common::SIZE,
        started.elapsed()
    );
    // Back to one: the shrunken list reuses the grown buffer.
    assert_eq!(render(&scene, &mut plan, &[one]), single);
}

#[test]
fn set_decals_keeps_the_highest_priorities_over_the_cap() {
    let Some(scene) = opened() else {
        return;
    };
    let mut plan = textured_plan(1);
    let decal = |index: usize, color: Vec4| {
        DecalInstance::new(
            &Decal {
                base_color: color,
                ..front_decal(60f32.to_radians())
            },
            Vec3::new((index as f32 - 32.0) * 0.005, 0.0, 1.0),
            Quat::IDENTITY,
        )
    };
    // Draw order is ascending priority: the first entries are the lowest and
    // are the ones the cap drops. Give them a colour that would show.
    let all: Vec<DecalInstance> = (0..MAX_DECALS + 8)
        .map(|index| {
            let color = if index < 8 {
                Vec4::new(0.0, 1.0, 0.0, 1.0)
            } else {
                Vec4::new(1.0, 0.0, 0.0, 0.5)
            };
            decal(index, color)
        })
        .collect();
    let capped = render(&scene, &mut plan, &all);
    let tail = render(&scene, &mut plan, &all[8..]);
    assert_eq!(capped, tail, "the lowest priorities are dropped");
}

#[test]
fn one_upload_serves_repeated_recordings() {
    let Some(scene) = opened() else {
        return;
    };
    let mut plan = textured_plan(1);
    let plain = record(&scene, &mut plan);
    scene
        .renderer
        .set_decals(&[front_instance(Vec4::new(0.0, 0.0, 1.0, 1.0), 0.1, 0.0)]);
    let first = record(&scene, &mut plan);
    assert_ne!(first, plain);
    // The upload is reused for every recording of the same list; the ring
    // is a fixed modulo, so the slot count cannot grow with the recordings.
    for _ in 0..8 {
        assert_eq!(
            record(&scene, &mut plan),
            first,
            "the list survives repeated recordings"
        );
    }
}

#[test]
fn a_4x_textured_frame_without_decals_renders() {
    // Pins the 4x emissive-identity pipeline: it used to be created at 1x and
    // failed render-pass validation on the first 4x textured frame.
    let Some((scene, mut plan, plain)) = plain_frame(4) else {
        return;
    };
    let lit = plain
        .chunks_exact(4)
        .filter(|pixel| pixel[..3].iter().any(|&channel| channel > 0))
        .count();
    assert!(lit > 0, "the 4x textured frame draws the sphere");
    // A second frame is identical: no hidden state in the pass.
    assert_eq!(render(&scene, &mut plan, &[]), plain);
}
