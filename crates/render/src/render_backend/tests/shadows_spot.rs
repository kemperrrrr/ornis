//! Spot shadow-mapping probes: occluder-side position and the layer texel convention.

use super::super::*;
use super::*;
use crate::flags::ShadowCast;

/// Spot-shadow position: with the light straight down and the
/// occluder at +X, the shadow must fall on the +X (right) half —
/// darkness-only tests are blind to a V-mirrored lookup, which
/// would throw it onto the −X half instead. Skipped without GPU.
#[test]
fn spot_shadow_falls_on_occluder_side() {
    let Some((device, queue)) = try_device() else {
        eprintln!("no GPU adapter; skipping");
        return;
    };
    const W: u32 = 320;
    const H: u32 = 180;
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let target_tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("spot side target"),
        size: wgpu::Extent3d {
            width: W,
            height: H,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let target_view = target_tex.create_view(&wgpu::TextureViewDescriptor::default());
    let surface_config = wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format,
        width: W,
        height: H,
        present_mode: wgpu::PresentMode::AutoNoVsync,
        alpha_mode: wgpu::CompositeAlphaMode::Auto,
        view_formats: vec![],
        desired_maximum_frame_latency: 2,
        color_space: wgpu::SurfaceColorSpace::Auto,
    };
    let mut backend = create_render_backend(
        &device,
        &RenderBackendConfig {
            surface_config,
            sample_count: 1,
            exposure: 1.0,
            max_objects: 256,
            max_materials: 64,
            indirect_draw: false,
            clustered_lights: false,

            material_anisotropy: crate::AnisotropyLevel::DEFAULT,
        },
    );
    let mesh = crate::mesh::create_sphere(&device, 1.0, 24, 16);
    let mut gray = ornis_core::OpenPBRMaterial::dielectric();
    gray.base.color_rgb([0.8, 0.8, 0.8]);
    gray.specular.roughness(0.5);
    backend.upload_materials(&device, &queue, &[gray, gray]);
    let place = |translation: [f32; 3], scale: f32| {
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
    };
    // Receiver r=2 at origin; occluder r=0.7 at +X under a
    // straight-down spot: the shadow blob lands on the +X limb
    // (centroid ≈ x178), clear of the mirrored −X candidate
    // (≈ x142).
    backend.upload_instances(
        &device,
        &queue,
        &[place([0.0, 0.0, 0.0], 2.0), place([0.8, 2.9, 0.0], 0.7)],
    );
    let view = glam::camera::rh::view::look_at_mat4(
        glam::Vec3::new(0.0, 3.0, 10.0),
        glam::Vec3::new(0.0, 1.0, 0.0),
        glam::Vec3::Y,
    );
    let proj = glam::camera::rh::proj::directx::perspective(
        55.0f32.to_radians(),
        W as f32 / H as f32,
        0.1,
        100.0,
    );
    backend.set_camera(&queue, &(proj * view).to_cols_array_2d(), [0.0, 3.0, 10.0]);
    let mut render = |shadow: ShadowCast, atlas: bool| -> Vec<u8> {
        backend.set_shadow_atlas(atlas);
        backend.set_lights(
            &queue,
            [0.05, 0.05, 0.08],
            &[ornis_assets::scene::LightDesc::Spot {
                position: glam::Vec3::new(0.0, 8.0, 0.0),
                direction: ornis_core::units::UnitVec3::normalize(glam::Vec3::new(0.0, -1.0, 0.0))
                    .expect("non-zero direction"),
                intensity: 2000.0,
                color: [1.0, 1.0, 1.0],
                range: ornis_core::units::Meters::new(30.0),
                inner_angle: ornis_core::units::Degrees::new(25.0),
                outer_angle: ornis_core::units::Degrees::new(35.0),
                shadow: ornis_assets::scene::ShadowCast::from(shadow.is_enabled()),
            }],
        );
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("spot side encoder"),
        });
        backend.render_scene(
            RenderContext {
                device: &device,
                queue: &queue,
                encoder: &mut encoder,
                target: &target_view,
            },
            &mesh,
            2,
        );
        let bpp = 4u32;
        let unpadded = W * bpp;
        let padded = unpadded.div_ceil(256) * 256;
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("spot side readback"),
            size: (padded * H) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &target_tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded),
                    rows_per_image: Some(H),
                },
            },
            wgpu::Extent3d {
                width: W,
                height: H,
                depth_or_array_layers: 1,
            },
        );
        queue.submit([encoder.finish()]);
        let slice = readback.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("poll");
        let data = slice.get_mapped_range().unwrap();
        let mut pixels = vec![0u8; (unpadded * H) as usize];
        for y in 0..H as usize {
            pixels[y * unpadded as usize..][..unpadded as usize]
                .copy_from_slice(&data[y * padded as usize..][..unpadded as usize]);
        }
        drop(data);
        readback.unmap();
        pixels
    };
    // Both paths: the legacy layer, then the atlas tile. The centroid is
    // in the colour image, so a mirrored atlas lookup still fails it.
    for atlas in [false, true] {
        let on = render(ShadowCast::Enabled, atlas);
        let off = render(ShadowCast::Disabled, atlas);
        let mut sx = 0u64;
        let mut sn = 0u64;
        for (i, (a, b)) in on.chunks_exact(4).zip(off.chunks_exact(4)).enumerate() {
            let d = (a[0] as i16 - b[0] as i16).abs()
                + (a[1] as i16 - b[1] as i16).abs()
                + (a[2] as i16 - b[2] as i16).abs();
            if d > 12 {
                sx += (i % W as usize) as u64;
                sn += 1;
            }
        }
        assert!(
            sn > 100,
            "spot shadow had no visible effect (atlas={atlas}): {sn} pixels differ"
        );
        let cx = sx as f64 / sn as f64;
        eprintln!("spot side atlas={atlas}: changed={sn} centroid_x={cx:.1}");
        assert!(
            cx > 168.0,
            "spot shadow on the wrong half (atlas={atlas}): centroid_x={cx:.1}"
        );
    }
}

/// Thirty spotlights each get an atlas tile, and each tile records the
/// shared occluder instead of staying at the clear depth.
#[test]
// qual:allow(dry, fragment) reason: "one scene: thirty spots, one sphere, one depth check per tile"
fn thirty_two_spots_each_occlude_their_atlas_tile() {
    let Some((device, queue)) = try_device() else {
        eprintln!("thirty-two atlas spots skipped: no GPU adapter");
        return;
    };
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let surface_config = wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format,
        width: 64,
        height: 64,
        present_mode: wgpu::PresentMode::AutoNoVsync,
        alpha_mode: wgpu::CompositeAlphaMode::Auto,
        view_formats: vec![],
        desired_maximum_frame_latency: 2,
        color_space: wgpu::SurfaceColorSpace::Auto,
    };
    let renderer = crate::renderer::Renderer3D::new(&device, &surface_config, 1);
    renderer.set_shadow_atlas(true);
    renderer.set_clustered_lights(true);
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
    let lights: Vec<ornis_assets::scene::LightDesc> = (0..32)
        .map(|index| {
            let angle = index as f32 / 32.0 * std::f32::consts::TAU;
            ornis_assets::scene::LightDesc::Spot {
                position: glam::Vec3::new(angle.cos() * 6.0, 6.0, angle.sin() * 6.0),
                direction: ornis_core::units::UnitVec3::normalize(glam::Vec3::new(
                    -angle.cos(),
                    -1.0,
                    -angle.sin(),
                ))
                .expect("spot axis"),
                intensity: 100.0,
                color: [1.0, 1.0, 1.0],
                range: ornis_core::units::Meters::new(30.0),
                inner_angle: ornis_core::units::Degrees::new(20.0),
                outer_angle: ornis_core::units::Degrees::new(40.0),
                shadow: ornis_assets::scene::ShadowCast::Enabled,
            }
        })
        .collect();
    renderer.set_lights(&queue, [0.0, 0.0, 0.0], &lights);
    assert_eq!(renderer.shadow_atlas_stats().assigned_lights, 32);
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("thirty two spots"),
    });
    renderer.render_shadows(&device, &mut encoder, &mesh, 1);
    queue.submit([encoder.finish()]);
    let mut occluded = 0;
    for index in 0..32 {
        let depth = renderer.atlas_tile_depth_for_tests(&device, &queue, index);
        if depth < 0.999 {
            occluded += 1;
        }
    }
    assert_eq!(
        occluded, 32,
        "every spotlight tile should record the sphere"
    );
}

/// Spot-layer texel contract: the off-axis occluder (light-space
/// NDC y ≈ +0.25) must rasterize at row (1−ndc)/2·H, the row the
/// sampler's mirrored `shadow_uv` reads — not at (ndc+1)/2·H.
/// Pins the raster half of the V convention directly on texels.
#[test]
fn spot_shadow_layer_unmirrored_texel() {
    let Some((device, queue)) = try_device() else {
        eprintln!("no GPU adapter; skipping");
        return;
    };
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let surface_config = wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format,
        width: 320,
        height: 180,
        present_mode: wgpu::PresentMode::AutoNoVsync,
        alpha_mode: wgpu::CompositeAlphaMode::Auto,
        view_formats: vec![],
        desired_maximum_frame_latency: 2,
        color_space: wgpu::SurfaceColorSpace::Auto,
    };
    let renderer = crate::renderer::Renderer3D::new(&device, &surface_config, 1);
    let mesh = crate::mesh::create_sphere(&device, 1.0, 24, 16);
    let mut gray = ornis_core::OpenPBRMaterial::dielectric();
    gray.base.color_rgb([0.8, 0.8, 0.8]);
    gray.specular.roughness(0.5);
    renderer.upload_materials(&device, &queue, &[gray, gray]);
    let place = |translation: [f32; 3], scale: f32| {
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
    };
    renderer.upload_instances(
        &device,
        &queue,
        &[place([0.0, 0.0, 0.0], 2.0), place([0.8, 3.5, 0.0], 0.7)],
    );
    let light = [down_spot()];
    renderer.set_lights(&queue, [0.05, 0.05, 0.08], &light);
    // CPU prediction with the same glam calls as `spot_shadow_vp`.
    let eye = glam::Vec3::new(0.0, 8.0, 0.0);
    let axis = glam::Vec3::new(0.0, -1.0, 0.0);
    let view = glam::camera::rh::view::look_at_mat4(eye, eye + axis, glam::Vec3::X);
    let proj =
        glam::camera::rh::proj::directx::perspective(35.0f32.to_radians() * 2.0, 1.0, 0.5, 30.0);
    let vp = proj * view;
    for p in [[0.8, 3.5, 0.0], [0.0, 0.0, 0.0], [0.8, 4.2, 0.0]] {
        let c = vp * glam::Vec4::new(p[0], p[1], p[2], 1.0);
        eprintln!(
            "spot layer: world={p:?} ndc=({:.3},{:.3},{:.4})",
            c.x / c.w,
            c.y / c.w,
            c.z / c.w
        );
    }
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("spot layer shadows"),
    });
    renderer.render_shadows(&device, &mut encoder, &mesh, 2);
    queue.submit(std::iter::once(encoder.finish()));
    let depths = renderer.read_shadow_layer_for_tests(&device, &queue, 0);
    let legacy = crate::renderer::SHADOW_SIZE as f64;
    // NDC (0, +0.254) → col 512, row (1−0.254)/2·1024 ≈ 382 on the legacy map.
    const LEGACY_COL: f64 = 512.0;
    const LEGACY_ROW: f64 = 382.0;
    const LEGACY_SLACK: f64 = 60.0;
    assert_unmirrored_occluder(
        &depths,
        legacy as usize,
        LEGACY_COL,
        LEGACY_ROW,
        LEGACY_SLACK,
    );
    renderer.set_shadow_atlas(true);
    renderer.set_lights(&queue, [0.05, 0.05, 0.08], &light);
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("spot atlas tile"),
    });
    renderer.render_shadows(&device, &mut encoder, &mesh, 2);
    queue.submit(std::iter::once(encoder.finish()));
    let layer = renderer.read_atlas_layer_for_tests(&device, &queue);
    let (x, y, tile) = renderer.atlas_tile_rect_for_tests(0).expect("spot tile");
    let side = (layer.len() as f64).sqrt() as usize;
    let tile_depths = crop_tile(&layer, side, x, y, tile);
    let scale = tile as f64 / legacy;
    assert_unmirrored_occluder(
        &tile_depths,
        tile as usize,
        LEGACY_COL * scale,
        LEGACY_ROW * scale,
        LEGACY_SLACK * scale,
    );
}

/// Near depths of the occluder, and where they sit. The mirrored row is the
/// one this rejects.
fn assert_unmirrored_occluder(depths: &[f32], size: usize, col: f64, row: f64, slack: f64) {
    /// Depth below which a texel belongs to the near occluder, not the receiver.
    const OCCLUDER_DEPTH: f32 = 0.92;
    /// A real blob covers thousands of texels even on the 1024 map.
    const MIN_OCCLUDER_TEXELS: u64 = 5000;
    let mut sx = 0u64;
    let mut sy = 0u64;
    let mut n = 0u64;
    for (i, depth) in depths.iter().enumerate() {
        if *depth < OCCLUDER_DEPTH {
            sx += (i % size) as u64;
            sy += (i / size) as u64;
            n += 1;
        }
    }
    assert!(n > MIN_OCCLUDER_TEXELS, "occluder blob missing: {n} texels");
    let (cx, cy) = (sx as f64 / n as f64, sy as f64 / n as f64);
    eprintln!("spot layer: occluder centroid=({cx:.0},{cy:.0}) n={n} size={size}");
    assert!(
        (cx - col).abs() < slack && (cy - row).abs() < slack,
        "occluder at the mirrored texel: ({cx:.0},{cy:.0}) expected ({col:.0},{row:.0})"
    );
}

fn crop_tile(layer: &[f32], side: usize, x: u32, y: u32, tile: u32) -> Vec<f32> {
    let mut out = Vec::with_capacity((tile * tile) as usize);
    for row in 0..tile as usize {
        let start = (y as usize + row) * side + x as usize;
        out.extend_from_slice(&layer[start..start + tile as usize]);
    }
    out
}

fn down_spot() -> ornis_assets::scene::LightDesc {
    ornis_assets::scene::LightDesc::Spot {
        position: glam::Vec3::new(0.0, 8.0, 0.0),
        direction: ornis_core::units::UnitVec3::normalize(glam::Vec3::new(0.0, -1.0, 0.0))
            .expect("non-zero direction"),
        intensity: 2000.0,
        color: [1.0, 1.0, 1.0],
        range: ornis_core::units::Meters::new(30.0),
        inner_angle: ornis_core::units::Degrees::new(25.0),
        outer_angle: ornis_core::units::Degrees::new(35.0),
        shadow: ornis_assets::scene::ShadowCast::Enabled,
    }
}
