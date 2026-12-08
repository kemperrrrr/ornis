// qual:allow(srp, file_length=1140) reason: "one headless gate: the relief reference, occlusion and the MSAA interior check share the plane and the readback"
//! Headless gate for tangent-space normals and occlusion (#155).
//!
//! A plane carries a two-texel normal map under an oblique light. An independent
//! CPU Oren–Nayar reference checks every linear HDR pixel in both forward and
//! deferred frames. A second draw checks material occlusion.

use super::buffers::InstanceData;
use super::meshes::upload_vertex_rows;
use super::test_util::dir_probe;
use super::{DEFERRED_HDR_FORMAT, GbufferTargets, Renderer3D};
use crate::MaterialIdx;
use crate::mesh::{Mesh, Vertex};
use crate::textures::{CpuImage, MaterialTextureSet, TextureCache, TextureRole};
use ornis_assets::scene::LightDesc;
use ornis_core::material::OpenPBRMaterial;

const WIDTH: u32 = 16;
const HEIGHT: u32 = 4;
/// Column whose centre sits on the left texel (`u ≈ 0.22`).
const LEFT: u32 = 3;
/// Column whose centre sits on the right texel (`u ≈ 0.78`).
const RIGHT: u32 = 12;
const ROW: u32 = 2;
/// Oblique direction toward the light (the shader's `L`).
const LIGHT_DIR: [f32; 3] = [0.70710677, 0.0, 0.70710677];

fn surface() -> wgpu::SurfaceConfiguration {
    wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        width: WIDTH,
        height: HEIGHT,
        present_mode: wgpu::PresentMode::AutoNoVsync,
        alpha_mode: wgpu::CompositeAlphaMode::Auto,
        view_formats: vec![],
        desired_maximum_frame_latency: 2,
        color_space: wgpu::SurfaceColorSpace::Auto,
    }
}

fn plane(device: &wgpu::Device) -> Mesh {
    let vertex = |position: [f32; 3], uv: [f32; 2]| Vertex {
        position,
        normal: [0.0, 0.0, 1.0],
        uv,
        tangent: [1.0, 0.0, 0.0],
        handedness: [1.0, 0.0],
    };
    upload_vertex_rows(
        device,
        &[
            vertex([0.0, 0.0, 0.0], [0.0, 0.0]),
            vertex([1.0, 0.0, 0.0], [1.0, 0.0]),
            vertex([1.0, 1.0, 0.0], [1.0, 1.0]),
            vertex([0.0, 1.0, 0.0], [0.0, 1.0]),
        ],
        &[0, 1, 2, 0, 2, 3],
    )
    .expect("plane")
}

fn camera() -> ([[f32; 4]; 4], [f32; 3]) {
    // The eye sits on the plane's near corner and looks along −Z, so the
    // unit square occupies view-space x/y of 0..1. That is the ortho box:
    // a camera on the centre with this same box clips the negative half.
    let eye = [0.0, 0.0, 2.0];
    let view = glam::camera::rh::view::look_at_mat4(
        glam::Vec3::from_array(eye),
        glam::Vec3::ZERO,
        glam::Vec3::Y,
    );
    let proj = glam::camera::rh::proj::directx::orthographic(0.0, 1.0, 0.0, 1.0, 0.1, 10.0);
    ((proj * view).to_cols_array_2d(), eye)
}

fn dielectric() -> OpenPBRMaterial {
    let mut material = OpenPBRMaterial::dielectric();
    material.base.color_rgb([1.0, 1.0, 1.0]);
    material.specular.weight(0.0);
    material.specular.roughness(1.0);
    material
}

#[test]
// qual:allow(complexity, max_function_lines=145) reason: "one scene covers HDR, AO, depth overlap and the white fallback"
// qual:allow(dry, boilerplate) reason: "the second material copies the first and changes only the emissive map"
fn mixed_emissive_textures_preserve_hdr_and_ignore_ao() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let mesh = plane(&device);
    let renderer = prepare(&device, &queue, [0.0; 3], false);
    let mut material = dielectric();
    material.emission.luminance(20.0);
    material.emission.color_rgb([0.9, 0.6, 0.4]);
    renderer.upload_materials(&device, &queue, &[material]);
    // Legacy at columns 0 and 1; the mapped draw wins at 1 but a second
    // mapped draw behind column 0 must not change its white emissive factor.
    let instances: Vec<_> = [(0, 0.0), (1, -0.5), (1, 0.0), (2, 0.0), (0, -0.5)]
        .into_iter()
        .map(|(column, z)| {
            let model = glam::Mat4::from_scale_rotation_translation(
                glam::Vec3::new(1.0 / 3.0, 1.0, 1.0),
                glam::Quat::IDENTITY,
                glam::Vec3::new(column as f32 / 3.0, 0.0, z),
            );
            InstanceData {
                model_matrix: model,
                normal_matrix: model,
                material_index: MaterialIdx::from_raw(0),
            }
        })
        .collect();
    renderer.upload_instances(&device, &queue, &instances);
    let (mut cache, mut mapped) = upload_pair(
        &device,
        &queue,
        [255, 64, 32, 255],
        [32, 200, 255, 255],
        TextureRole::Emissive,
    );
    let black = CpuImage::from_rgba8(1, 1, vec![0, 0, 0, 255]).expect("black AO");
    let ao_handle = cache
        .upload_cached(&device, &queue, &black, TextureRole::Occlusion)
        .expect("AO upload");
    mapped.set(TextureRole::Occlusion, ao_handle);
    let mut fallback = MaterialTextureSet::default();
    fallback.set(TextureRole::Occlusion, ao_handle);
    fallback.occlusion_strength = 1.0;
    let draws = [
        super::gbuffer::TexturedGbufferDraw {
            mesh: &mesh,
            instance_offset: 2,
            instance_count: 1,
            textures: &mapped,
            cache: &cache,
        },
        super::gbuffer::TexturedGbufferDraw {
            mesh: &mesh,
            instance_offset: 3,
            instance_count: 1,
            textures: &fallback,
            cache: &cache,
        },
        super::gbuffer::TexturedGbufferDraw {
            mesh: &mesh,
            instance_offset: 4,
            instance_count: 1,
            textures: &mapped,
            cache: &cache,
        },
    ];
    let (ao, ao_view) = color_target(
        &device,
        "mixed emissive AO",
        wgpu::TextureFormat::Rg8Unorm,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
    );
    let (forward, forward_view) = hdr_target(&device, "mixed emissive forward");
    let (deferred, deferred_view) = hdr_target(&device, "mixed emissive deferred");
    let g = GbufferTargets {
        albedo: &renderer.gbuffer.albedo_view,
        normal: &renderer.gbuffer.normal_view,
        material_id: &renderer.gbuffer.material_id_view,
        world_position: &renderer.gbuffer.world_position_view,
        material_params: &renderer.gbuffer.material_params_view,
        depth: &renderer.gbuffer.depth_view,
        motion: None,
        previous_depth: None,
    };
    let mut encoder = device.create_command_encoder(&Default::default());
    renderer.render_forward_mixed(
        &device,
        &mut encoder,
        &depth_target(&device),
        &forward_view,
        &mesh,
        2,
        &[],
        &draws,
    );
    renderer
        .render_gbuffer_mixed(&device, &mut encoder, &g, &ao_view, &mesh, 2, &[], &draws)
        .unwrap();
    renderer
        .render_lighting_textured_with_ao(
            &device,
            &mut encoder,
            &g,
            &deferred_view,
            Some(&ao_view),
            Some(&ao_view),
        )
        .unwrap();
    queue.submit([encoder.finish()]);
    let forward = read_frame(&device, &queue, &forward);
    let deferred = read_frame(&device, &queue, &deferred);
    let pixel = |frame: &[[f32; 3]], x| frame[(ROW * WIDTH + x) as usize];
    for x in [2, 6, 9, 14] {
        let expected = pixel(&forward, x);
        let actual = pixel(&deferred, x);
        for lane in 0..3 {
            assert!(
                (expected[lane] - actual[lane]).abs() < 0.025,
                "pixel {x} channel {lane}: forward {expected:?}, deferred {actual:?}"
            );
        }
    }
    let legacy = pixel(&deferred, 2);
    let left = pixel(&deferred, 6);
    let right = pixel(&deferred, 9);
    let white = pixel(&deferred, 14);
    assert!(
        legacy[0] > 1.0 && white[0] > 1.0,
        "HDR lost: {legacy:?} {white:?}"
    );
    assert!(
        left[0] > right[0] * 2.0 && right[2] > left[2] * 2.0,
        "emissive texels: {left:?} {right:?}"
    );
    for lane in 0..3 {
        assert!(
            (legacy[lane] - white[lane]).abs() < 0.025,
            "white fallback: {legacy:?} vs {white:?}"
        );
    }
    drop(ao);
}

fn color_target(
    device: &wgpu::Device,
    label: &str,
    format: wgpu::TextureFormat,
    usage: wgpu::TextureUsages,
) -> (wgpu::Texture, wgpu::TextureView) {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: WIDTH,
            height: HEIGHT,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    (texture, view)
}

fn hdr_target(device: &wgpu::Device, label: &str) -> (wgpu::Texture, wgpu::TextureView) {
    color_target(
        device,
        label,
        DEFERRED_HDR_FORMAT,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
    )
}

fn depth_target(device: &wgpu::Device) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("normal-map depth"),
            size: wgpu::Extent3d {
                width: WIDTH,
                height: HEIGHT,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
        .create_view(&wgpu::TextureViewDescriptor::default())
}

fn half_to_f32(bits: u16) -> f32 {
    let sign = (u32::from(bits) & 0x8000) << 16;
    let exp = (bits >> 10) & 0x1f;
    let frac = u32::from(bits & 0x3ff);
    if exp == 0 {
        let magnitude = frac as f32 * f32::from_bits(0x3380_0000);
        f32::from_bits(sign | magnitude.to_bits())
    } else if exp == 31 {
        f32::from_bits(sign | 0x7f80_0000 | (frac << 13))
    } else {
        f32::from_bits(sign | ((u32::from(exp) + 112) << 23) | (frac << 13))
    }
}

fn read_colors(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
) -> [[f32; 3]; 2] {
    let frame = read_frame(device, queue, texture);
    [
        frame[(ROW * WIDTH + LEFT) as usize],
        frame[(ROW * WIDTH + RIGHT) as usize],
    ]
}

fn read_frame(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
) -> Vec<[f32; 3]> {
    // qual:allow(dry, fragment) reason: "row padding to 256 bytes is the WebGPU copy alignment every readback repeats"
    let unpadded = WIDTH * 8;
    let padded = unpadded.div_ceil(256) * 256;
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("normal-map readback"),
        size: (padded * HEIGHT) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("normal-map readback"),
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: Some(HEIGHT),
            },
        },
        wgpu::Extent3d {
            width: WIDTH,
            height: HEIGHT,
            depth_or_array_layers: 1,
        },
    );
    queue.submit([encoder.finish()]);
    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("readback poll");
    let data = slice.get_mapped_range().expect("mapped");
    let mut frame = Vec::with_capacity((WIDTH * HEIGHT) as usize);
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let offset = (y * padded + x * 8) as usize;
            let channel = |lane: usize| {
                let at = offset + lane * 2;
                half_to_f32(u16::from_le_bytes([data[at], data[at + 1]]))
            };
            frame.push([channel(0), channel(1), channel(2)]);
        }
    }
    drop(data);
    readback.unmap();
    frame
}

fn read_luma(device: &wgpu::Device, queue: &wgpu::Queue, texture: &wgpu::Texture) -> [f32; 2] {
    read_colors(device, queue, texture).map(|rgb| rgb.iter().sum())
}

fn upload_pair(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    left: [u8; 4],
    right: [u8; 4],
    role: TextureRole,
) -> (TextureCache, MaterialTextureSet) {
    let mut pixels = Vec::with_capacity(8);
    pixels.extend_from_slice(&left);
    pixels.extend_from_slice(&right);
    let image = CpuImage::from_rgba8(2, 1, pixels).expect("2x1");
    let mut cache = TextureCache::new();
    let handle = cache
        .upload_cached(device, queue, &image, role)
        .expect("upload");
    let mut textures = MaterialTextureSet::default();
    textures.set(role, handle);
    textures.normal_scale = 1.0;
    textures.occlusion_strength = 1.0;
    (cache, textures)
}

fn prepare(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    ambient: [f32; 3],
    light: bool,
) -> Renderer3D {
    prepare_samples(device, queue, ambient, light, 1)
}

fn prepare_samples(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    ambient: [f32; 3],
    light: bool,
    samples: u32,
) -> Renderer3D {
    let mut renderer = Renderer3D::new(device, &surface(), samples);
    renderer.ensure_textured_forward(device, queue);
    renderer.ensure_textured_gbuffer(device, queue);
    renderer.upload_materials(device, queue, &[dielectric()]);
    let model = glam::Mat4::IDENTITY;
    renderer.upload_instances(
        device,
        queue,
        &[InstanceData {
            model_matrix: model,
            normal_matrix: model,
            material_index: MaterialIdx::from_raw(0),
        }],
    );
    let (view_proj, eye) = camera();
    renderer.set_camera(queue, &view_proj, eye);
    let lights: &[LightDesc] = if light {
        &[dir_probe(
            LIGHT_DIR,
            ornis_assets::scene::ShadowCast::Disabled,
        )]
    } else {
        &[]
    };
    renderer.set_lights(queue, ambient, lights);
    renderer
}

// qual:allow(srp, max_parameters=6) reason: "the gate threads the device, the queue, the renderer, the mesh and its textures"
fn forward_luma(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &Renderer3D,
    mesh: &Mesh,
    textures: &MaterialTextureSet,
    cache: &TextureCache,
) -> [f32; 2] {
    forward_colors(device, queue, renderer, mesh, textures, cache).map(|rgb| rgb.iter().sum())
}

// qual:allow(srp, max_parameters=6) reason: "device, queue, renderer, mesh and textures for the probe"
#[allow(clippy::too_many_arguments)]
fn forward_colors(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &Renderer3D,
    mesh: &Mesh,
    textures: &MaterialTextureSet,
    cache: &TextureCache,
) -> [[f32; 3]; 2] {
    let frame = forward_frame(device, queue, renderer, mesh, textures, cache);
    [
        frame[(ROW * WIDTH + LEFT) as usize],
        frame[(ROW * WIDTH + RIGHT) as usize],
    ]
}

#[allow(clippy::too_many_arguments)]
// qual:allow(srp, max_parameters=6) reason: "the device, the queue, the renderer, the mesh and its textures"
fn forward_frame(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &Renderer3D,
    mesh: &Mesh,
    textures: &MaterialTextureSet,
    cache: &TextureCache,
) -> Vec<[f32; 3]> {
    let (target, view) = hdr_target(device, "forward normal map");
    let depth = depth_target(device);
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("forward normal map"),
    });
    renderer.render_forward_textured(
        device,
        &mut encoder,
        &depth,
        &view,
        mesh,
        1,
        true,
        textures,
        cache,
    );
    queue.submit([encoder.finish()]);
    read_frame(device, queue, &target)
}

// qual:allow(srp, max_parameters=6) reason: "the gate threads the device, the queue, the renderer, the mesh and its textures"
fn deferred_luma(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &Renderer3D,
    mesh: &Mesh,
    textures: &MaterialTextureSet,
    cache: &TextureCache,
) -> [f32; 2] {
    deferred_colors(device, queue, renderer, mesh, textures, cache).map(|rgb| rgb.iter().sum())
}

// qual:allow(srp, max_parameters=6) reason: "device, queue, renderer, mesh and textures for the probe"
#[allow(clippy::too_many_arguments)]
fn deferred_colors(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &Renderer3D,
    mesh: &Mesh,
    textures: &MaterialTextureSet,
    cache: &TextureCache,
) -> [[f32; 3]; 2] {
    let frame = deferred_frame(device, queue, renderer, mesh, textures, cache);
    [
        frame[(ROW * WIDTH + LEFT) as usize],
        frame[(ROW * WIDTH + RIGHT) as usize],
    ]
}

#[allow(clippy::too_many_arguments)]
// qual:allow(srp, max_parameters=6) reason: "the device, the queue, the renderer, the mesh and its textures"
fn deferred_frame(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &Renderer3D,
    mesh: &Mesh,
    textures: &MaterialTextureSet,
    cache: &TextureCache,
) -> Vec<[f32; 3]> {
    let (occlusion, occlusion_view) = color_target(
        device,
        "material occlusion",
        wgpu::TextureFormat::Rg8Unorm,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
    );
    let (color, color_view) = hdr_target(device, "deferred normal map");
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("deferred normal map"),
    });
    let g = GbufferTargets {
        albedo: &renderer.gbuffer.albedo_view,
        normal: &renderer.gbuffer.normal_view,
        material_id: &renderer.gbuffer.material_id_view,
        world_position: &renderer.gbuffer.world_position_view,
        material_params: &renderer.gbuffer.material_params_view,
        depth: &renderer.gbuffer.depth_view,
        motion: None,
        previous_depth: None,
    };
    renderer
        .render_gbuffer_textured(
            device,
            &mut encoder,
            &g,
            &occlusion_view,
            &[super::gbuffer::TexturedGbufferDraw {
                mesh,
                instance_offset: 0,
                instance_count: 1,
                textures,
                cache,
            }],
        )
        .unwrap();
    renderer
        .render_lighting_textured(device, &mut encoder, &g, &color_view, Some(&occlusion_view))
        .unwrap();
    queue.submit([encoder.finish()]);
    let colors = read_frame(device, queue, &color);
    drop(occlusion);
    colors
}

// Oren–Nayar for the deliberately restricted material: white base, weight 1,
// metalness/specular/coat/fuzz/transmission/subsurface/emission/IBL 0,
// roughness 1. LightDesc's direction points *towards* the light; its white
// radiance and exposure are both 1, ambient is 0.05. No shader/CPU renderer
// helpers are called by this reference.
fn reference_illumination(n: glam::Vec3, v: glam::Vec3, l: glam::Vec3) -> f32 {
    let nv = n.dot(v).clamp(0.0, 1.0);
    let nl = n.dot(l).clamp(0.0, 1.0);
    let vp = (v - n * nv).normalize_or_zero();
    let lp = (l - n * nl).normalize_or_zero();
    let cos_phi = vp.dot(lp).max(0.0);
    let theta_v = nv.acos();
    let theta_l = nl.acos();
    let a = 1.0 - 0.5 / 1.57;
    let b = 0.45 / 1.09;
    0.05 + nl * (a + b * cos_phi * theta_v.max(theta_l).sin() * theta_v.min(theta_l).tan())
        / std::f32::consts::PI
}

fn reference_pixel(x: u32, y: u32, texels: [[u8; 4]; 2], scale: f32) -> f32 {
    let u = (x as f32 + 0.5) / WIDTH as f32;
    // UVs and world positions coincide on this orthographic plane; framebuffer
    // Y points down, world Y points up. Linear-repeat sampling at LOD 0 uses
    // coordinates u*2-0.5, including interpolation across the repeat seam.
    let y_world = 1.0 - (y as f32 + 0.5) / HEIGHT as f32;
    let s = u * 2.0 - 0.5;
    let i = s.floor() as i32;
    let t = s - s.floor();
    let sample = |lane: usize| {
        let a = f32::from(texels[i.rem_euclid(2) as usize][lane]) / 255.0;
        let b = f32::from(texels[(i + 1).rem_euclid(2) as usize][lane]) / 255.0;
        a * (1.0 - t) + b * t
    };
    // Normal map is Rgba8Unorm, not sRGB; the identity TBN maps it to world.
    let n = glam::Vec3::new(
        (2.0 * sample(0) - 1.0) * scale,
        (2.0 * sample(1) - 1.0) * scale,
        2.0 * sample(2) - 1.0,
    )
    .normalize();
    let v = glam::Vec3::new(-u, -y_world, 2.0).normalize();
    reference_illumination(n, v, glam::Vec3::from_array(LIGHT_DIR).normalize())
}

fn relief_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    // The shared bootstrap explicitly enables all backends, so WGPU_BACKEND
    // alone does not force Vulkan. Honour it here to actually exercise lavapipe
    // or MoltenVK when requested.
    if std::env::var("WGPU_BACKEND").as_deref() != Ok("vulkan") {
        return crate::try_headless_device();
    }
    pollster::block_on(async {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::VULKAN,
            flags: wgpu::InstanceFlags::empty(),
            backend_options: wgpu::BackendOptions::default(),
            memory_budget_thresholds: wgpu::MemoryBudgetThresholds::default(),
            display: None,
        });
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions::default())
            .await;
        let adapter = match adapter {
            Ok(adapter) => adapter,
            Err(error) => {
                assert!(
                    !crate::gpu_required(),
                    "Vulkan adapter unavailable: {error}"
                );
                eprintln!("SKIPPED: Vulkan adapter unavailable: {error}");
                return None;
            }
        };
        let info = adapter.get_info();
        assert_eq!(info.backend, wgpu::Backend::Vulkan);
        eprintln!("normal-map Vulkan adapter: {info:?}");
        let device = adapter
            .request_device(&wgpu::DeviceDescriptor::default())
            .await;
        match device {
            Ok(pair) => Some(pair),
            Err(error) => {
                assert!(!crate::gpu_required(), "Vulkan device unavailable: {error}");
                eprintln!("SKIPPED: Vulkan device unavailable: {error}");
                None
            }
        }
    })
}

#[test]
fn oren_nayar_reference_has_known_normal_incidence_value() {
    let value = reference_illumination(glam::Vec3::Z, glam::Vec3::Z, glam::Vec3::Z);
    assert!((value - 0.266_937_32).abs() < 1e-6);
    // Both projected directions coincide: cos(phi)=1, sin(alpha)=sqrt(1/2),
    // tan(beta)=3/4. This exercises the view-dependent Oren–Nayar term.
    let oblique = reference_illumination(
        glam::Vec3::Z,
        glam::Vec3::new(0.6, 0.0, 0.8),
        glam::Vec3::new(
            std::f32::consts::FRAC_1_SQRT_2,
            0.0,
            std::f32::consts::FRAC_1_SQRT_2,
        ),
    );
    assert!((oblique - 0.252_677_47).abs() < 1e-6);
}

#[test]
fn relief_tracks_the_cpu_normal_and_matches_deferred() {
    let texels = [[255, 64, 255, 255], [0, 192, 255, 255]];
    let scale = 0.65;
    let Some((device, queue)) = relief_device() else {
        return;
    };
    let mesh = plane(&device);
    let (cache, mut textures) =
        upload_pair(&device, &queue, texels[0], texels[1], TextureRole::Normal);
    textures.normal_scale = scale;
    let renderer = prepare(&device, &queue, [0.05, 0.05, 0.05], true);
    let forward = forward_frame(&device, &queue, &renderer, &mesh, &textures, &cache);
    let deferred = deferred_frame(&device, &queue, &renderer, &mesh, &textures, &cache);
    // Linear HDR RGBA16F outputs have ~0.00012 ULP around 0.2; deferred also
    // quantizes its octahedral normal to RG16F. 0.003 leaves room for those
    // errors and filtering precision; the CPU frame spans 0.111–0.253, so this
    // is less than 2.2% of the relief contrast.
    const EPS: f32 = 0.003;
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let index = (y * WIDTH + x) as usize;
            let expected = reference_pixel(x, y, texels, scale);
            for lane in 0..3 {
                let f = forward[index][lane];
                let d = deferred[index][lane];
                assert!(
                    (f - expected).abs() < EPS,
                    "forward ({x},{y}) lane {lane}: {f} vs CPU {expected}"
                );
                assert!(
                    (d - expected).abs() < EPS,
                    "deferred ({x},{y}) lane {lane}: {d} vs CPU {expected}"
                );
                assert!(
                    (f - d).abs() < EPS,
                    "frame mismatch ({x},{y}) lane {lane}: {f} vs {d}"
                );
            }
        }
    }
}

#[test]
fn msaa_textured_interior_matches_single_sample() {
    let Some((device, queue)) = relief_device() else {
        return;
    };
    let texels = [[160, 96, 255, 255], [160, 96, 255, 255]];
    let mesh = plane(&device);
    let (cache, mut textures) =
        upload_pair(&device, &queue, texels[0], texels[1], TextureRole::Normal);
    textures.normal_scale = 0.8;
    let single = prepare(&device, &queue, [0.05, 0.05, 0.05], true);
    let multi = prepare_samples(&device, &queue, [0.05, 0.05, 0.05], true, 4);
    let single_frame = deferred_frame(&device, &queue, &single, &mesh, &textures, &cache);
    let occlusion = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("msaa material occlusion"),
        size: wgpu::Extent3d {
            width: WIDTH,
            height: HEIGHT,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 4,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rg8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let occlusion_view = occlusion.create_view(&wgpu::TextureViewDescriptor::default());
    let (color, color_view) = hdr_target(&device, "msaa textured");
    let mut encoder = device.create_command_encoder(&Default::default());
    let g = GbufferTargets {
        albedo: &multi.gbuffer.albedo_view,
        normal: &multi.gbuffer.normal_view,
        material_id: &multi.gbuffer.material_id_view,
        world_position: &multi.gbuffer.world_position_view,
        material_params: &multi.gbuffer.material_params_view,
        depth: &multi.gbuffer.depth_view,
        motion: None,
        previous_depth: None,
    };
    multi
        .render_gbuffer_textured(
            &device,
            &mut encoder,
            &g,
            &occlusion_view,
            &[super::gbuffer::TexturedGbufferDraw {
                mesh: &mesh,
                instance_offset: 0,
                instance_count: 1,
                textures: &textures,
                cache: &cache,
            }],
        )
        .unwrap();
    multi
        .render_lighting_textured(
            &device,
            &mut encoder,
            &g,
            &color_view,
            Some(&occlusion_view),
        )
        .unwrap();
    queue.submit([encoder.finish()]);
    let multi_frame = read_frame(&device, &queue, &color);
    let index = (ROW * WIDTH + (WIDTH / 2)) as usize;
    for lane in 0..3 {
        let gap = (single_frame[index][lane] - multi_frame[index][lane]).abs();
        assert!(
            gap < 0.003,
            "msaa lane {lane}: {} vs {}",
            multi_frame[index][lane],
            single_frame[index][lane]
        );
    }
}

#[test]
fn occlusion_darkens_ambient_and_spares_direct_light() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let mesh = plane(&device);
    let (cache, textures) = upload_pair(
        &device,
        &queue,
        [0, 0, 0, 255],
        [255, 255, 255, 255],
        TextureRole::Occlusion,
    );
    let ambient = prepare(&device, &queue, [0.4, 0.4, 0.4], false);
    let shaded = forward_luma(&device, &queue, &ambient, &mesh, &textures, &cache);
    assert!(
        shaded[1] > 0.2 && shaded[0] < shaded[1] * 0.5,
        "occlusion 0 must darken ambient, got {shaded:?}"
    );
    let direct = prepare(&device, &queue, [0.0, 0.0, 0.0], true);
    let lit = forward_luma(&device, &queue, &direct, &mesh, &textures, &cache);
    assert!(
        (lit[0] - lit[1]).abs() < 0.08,
        "direct light must ignore the occlusion map, got {lit:?}"
    );
    let deferred = deferred_luma(&device, &queue, &ambient, &mesh, &textures, &cache);
    assert!(
        deferred[1] > 0.2 && deferred[0] < deferred[1] * 0.5,
        "deferred occlusion must darken ambient, got {deferred:?}"
    );
}

// Render four combinations of uniform 0.5 AO and missing (white) inputs.
// qual:allow(srp, max_parameters=6) reason: "the device, the queue, the renderer and the three occlusion inputs"
fn combined_ao_probe(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &Renderer3D,
    mesh: &Mesh,
    textures: &MaterialTextureSet,
    cache: &TextureCache,
) -> [f32; 4] {
    let (_material, material_view) = color_target(
        device,
        "material AO factor",
        wgpu::TextureFormat::Rg8Unorm,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
    );
    let (_screen, screen_view) = color_target(
        device,
        "screen AO factor",
        wgpu::TextureFormat::Rgba8Unorm,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
    );
    let targets: Vec<_> = (0..4)
        .map(|_| hdr_target(device, "AO product HDR"))
        .collect();
    let mut encoder = device.create_command_encoder(&Default::default());
    // Both factors are independently readable and filterable. Clear rather
    // than upload so the test exercises the render-attachment contract too.
    for view in [&material_view, &screen_view] {
        let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("AO factor"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.5,
                        g: 0.5,
                        b: 0.5,
                        a: 1.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
    }
    let (_unused_ao, unused_ao_view) = color_target(
        device,
        "geometry AO",
        wgpu::TextureFormat::Rg8Unorm,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
    );
    let g = GbufferTargets {
        albedo: &renderer.gbuffer.albedo_view,
        normal: &renderer.gbuffer.normal_view,
        material_id: &renderer.gbuffer.material_id_view,
        world_position: &renderer.gbuffer.world_position_view,
        material_params: &renderer.gbuffer.material_params_view,
        depth: &renderer.gbuffer.depth_view,
        motion: None,
        previous_depth: None,
    };
    renderer
        .render_gbuffer_textured(
            device,
            &mut encoder,
            &g,
            &unused_ao_view,
            &[super::gbuffer::TexturedGbufferDraw {
                mesh,
                instance_offset: 0,
                instance_count: 1,
                textures,
                cache,
            }],
        )
        .unwrap();
    for (i, (_, output)) in targets.iter().enumerate() {
        renderer
            .render_lighting_textured_with_ao(
                device,
                &mut encoder,
                &g,
                output,
                (i & 1 != 0).then_some(&material_view),
                (i & 2 != 0).then_some(&screen_view),
            )
            .unwrap();
    }
    queue.submit([encoder.finish()]);
    std::array::from_fn(|i| read_luma(device, queue, &targets[i].0)[0])
}

#[test]
fn textured_lighting_multiplies_ao_and_preserves_direct_light() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let mesh = plane(&device);
    let cache = TextureCache::new();
    let textures = MaterialTextureSet::default();
    let ambient = prepare(&device, &queue, [0.4; 3], false);
    let a = combined_ao_probe(&device, &queue, &ambient, &mesh, &textures, &cache);
    assert!(a[0] > 0.1, "ambient must be visible: {a:?}");
    for (index, expected) in [(1, 0.5), (2, 0.5), (3, 0.25)] {
        assert!(
            (a[index] / a[0] - expected).abs() < 0.025,
            "AO product: {a:?}"
        );
    }
    let direct = prepare(&device, &queue, [0.0; 3], true);
    let d = combined_ao_probe(&device, &queue, &direct, &mesh, &textures, &cache);
    assert!(d[0] > 0.1, "direct light must be visible: {d:?}");
    for value in d {
        assert!(
            (value - d[0]).abs() < 0.01,
            "AO changed direct light: {d:?}"
        );
    }
}

#[test]
// qual:allow(dry, boilerplate) reason: "two instance records are the whole scene; a builder would hide which matrix is which"
// qual:allow(dry, fragment) reason: "the headless skip and the second texture upload match the occlusion gate"
fn two_occlusion_materials_survive_one_gbuffer_pass() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let mesh = plane(&device);
    let (dark_cache, dark) = upload_pair(
        &device,
        &queue,
        [0, 0, 0, 255],
        [0, 0, 0, 255],
        TextureRole::Occlusion,
    );
    let (lit_cache, lit) = upload_pair(
        &device,
        &queue,
        [255, 255, 255, 255],
        [255, 255, 255, 255],
        TextureRole::Occlusion,
    );
    let mut renderer = Renderer3D::new(&device, &surface(), 1);
    renderer.ensure_textured_gbuffer(&device, &queue);
    renderer.upload_materials(&device, &queue, &[dielectric()]);
    let left = glam::Mat4::from_scale(glam::Vec3::new(0.5, 1.0, 1.0));
    let right = glam::Mat4::from_translation(glam::Vec3::new(0.5, 0.0, 0.0)) * left;
    renderer.upload_instances(
        &device,
        &queue,
        &[
            InstanceData {
                model_matrix: left,
                normal_matrix: left,
                material_index: MaterialIdx::from_raw(0),
            },
            InstanceData {
                model_matrix: right,
                normal_matrix: right,
                material_index: MaterialIdx::from_raw(0),
            },
        ],
    );
    let (view_proj, eye) = camera();
    renderer.set_camera(&queue, &view_proj, eye);
    renderer.set_lights(&queue, [0.4, 0.4, 0.4], &[]);
    let (occlusion, occlusion_view) = color_target(
        &device,
        "shared occlusion",
        wgpu::TextureFormat::Rg8Unorm,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
    );
    let (color, color_view) = hdr_target(&device, "two materials");
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("two materials"),
    });
    let g = GbufferTargets {
        albedo: &renderer.gbuffer.albedo_view,
        normal: &renderer.gbuffer.normal_view,
        material_id: &renderer.gbuffer.material_id_view,
        world_position: &renderer.gbuffer.world_position_view,
        material_params: &renderer.gbuffer.material_params_view,
        depth: &renderer.gbuffer.depth_view,
        motion: None,
        previous_depth: None,
    };
    renderer
        .render_gbuffer_textured(
            &device,
            &mut encoder,
            &g,
            &occlusion_view,
            &[
                super::gbuffer::TexturedGbufferDraw {
                    mesh: &mesh,
                    instance_offset: 0,
                    instance_count: 1,
                    textures: &dark,
                    cache: &dark_cache,
                },
                super::gbuffer::TexturedGbufferDraw {
                    mesh: &mesh,
                    instance_offset: 1,
                    instance_count: 1,
                    textures: &lit,
                    cache: &lit_cache,
                },
            ],
        )
        .unwrap();
    renderer
        .render_lighting_textured(
            &device,
            &mut encoder,
            &g,
            &color_view,
            Some(&occlusion_view),
        )
        .unwrap();
    queue.submit([encoder.finish()]);
    let shaded = read_luma(&device, &queue, &color);
    drop(occlusion);
    assert!(
        shaded[1] > 0.2 && shaded[0] < shaded[1] * 0.5,
        "the first material must survive the second draw, got {shaded:?}"
    );
}

#[test]
fn textured_base_color_and_mr_reach_deferred_lighting() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let mesh = plane(&device);
    let renderer = prepare(&device, &queue, [0.1, 0.1, 0.1], true);
    let mut material = OpenPBRMaterial::dielectric();
    material.base.color_rgb([0.8, 0.4, 0.2]);
    material.base.metalness(1.0);
    material.specular.weight(1.0);
    material.specular.roughness(0.8);
    renderer.upload_materials(&device, &queue, &[material]);
    for (role, left, right) in [
        (
            TextureRole::BaseColor,
            [32, 32, 32, 255],
            [255, 255, 255, 255],
        ),
        (
            TextureRole::MetallicRoughness,
            [255, 64, 255, 255],
            [255, 255, 255, 255],
        ),
        (
            TextureRole::MetallicRoughness,
            [255, 160, 0, 255],
            [255, 160, 255, 255],
        ),
    ] {
        let (cache, textures) = upload_pair(&device, &queue, left, right, role);
        let forward = forward_colors(&device, &queue, &renderer, &mesh, &textures, &cache);
        let deferred = deferred_colors(&device, &queue, &renderer, &mesh, &textures, &cache);
        let (reverse_cache, reverse_textures) = upload_pair(&device, &queue, right, left, role);
        let reverse = deferred_colors(
            &device,
            &queue,
            &renderer,
            &mesh,
            &reverse_textures,
            &reverse_cache,
        );
        let reverse_forward = forward_colors(
            &device,
            &queue,
            &renderer,
            &mesh,
            &reverse_textures,
            &reverse_cache,
        );
        assert!(
            (forward[0].iter().sum::<f32>() - reverse_forward[0].iter().sum::<f32>()).abs() > 0.025,
            "{role:?} must affect forward at the same pixel: {forward:?} vs {reverse_forward:?}"
        );
        assert!(
            (deferred[0].iter().sum::<f32>() - reverse[0].iter().sum::<f32>()).abs() > 0.025,
            "{role:?} must affect deferred at the same pixel: {deferred:?} vs {reverse:?}"
        );
        for (fwd, def) in [(forward, deferred), (reverse_forward, reverse)] {
            for side in 0..2 {
                for lane in 0..3 {
                    let gap = (fwd[side][lane] - def[side][lane]).abs();
                    assert!(
                        gap < 0.04,
                        "{role:?} side {side} lane {lane}: forward {fwd:?}, deferred {def:?}, gap {gap}"
                    );
                }
            }
        }
    }
}
