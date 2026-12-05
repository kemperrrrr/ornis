//! Headless gate for tangent-space normals and occlusion (#155).
//!
//! A plane carries a two-texel normal map under an oblique light. The texel
//! whose decoded normal leans toward the light is brighter, in the same order
//! as the CPU tangent-space reference, and the textured forward and deferred
//! frames agree. A second draw shows an occlusion map darkening ambient light
//! and leaving a direct-only frame unchanged.

use super::buffers::InstanceData;
use super::meshes::upload_vertex_rows;
use super::test_util::dir_probe;
use super::{DEFERRED_HDR_FORMAT, GbufferTargets, Renderer3D};
use crate::MaterialIdx;
use crate::mesh::{Mesh, Vertex};
use crate::normal_map::{apply_tbn, decode_normal_map};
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

// qual:allow(dry, fragment) reason: "the readback buffer matches the other headless gates; this one sums two texels"
fn read_luma(device: &wgpu::Device, queue: &wgpu::Queue, texture: &wgpu::Texture) -> [f32; 2] {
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
    let luma = |x: u32| {
        let offset = (ROW * padded + x * 8) as usize;
        let channel = |lane: usize| {
            let at = offset + lane * 2;
            half_to_f32(u16::from_le_bytes([data[at], data[at + 1]]))
        };
        channel(0) + channel(1) + channel(2)
    };
    let pair = [luma(LEFT), luma(RIGHT)];
    drop(data);
    readback.unmap();
    pair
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
    let mut renderer = Renderer3D::new(device, &surface(), 1);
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
    read_luma(device, queue, &target)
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
    renderer.render_gbuffer_textured(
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
    );
    renderer.render_lighting(device, &mut encoder, &g, &color_view, Some(&occlusion_view));
    queue.submit([encoder.finish()]);
    let luma = read_luma(device, queue, &color);
    drop(occlusion);
    luma
}

fn cpu_ndl(texel: [u8; 4]) -> f32 {
    let encoded = [
        f32::from(texel[0]) / 255.0,
        f32::from(texel[1]) / 255.0,
        f32::from(texel[2]) / 255.0,
    ];
    let normal = apply_tbn(
        [0.0, 0.0, 1.0],
        [1.0, 0.0, 0.0, 1.0],
        decode_normal_map(encoded, 1.0),
    );
    (normal[0] * LIGHT_DIR[0] + normal[1] * LIGHT_DIR[1] + normal[2] * LIGHT_DIR[2]).max(0.0)
}

#[test]
fn relief_tracks_the_cpu_normal_and_matches_deferred() {
    let tilt = [255, 128, 255, 255];
    let flat = [128, 128, 255, 255];
    let ndl_tilt = cpu_ndl(tilt);
    let ndl_flat = cpu_ndl(flat);
    assert!(
        ndl_tilt > ndl_flat + 0.05,
        "CPU reference must prefer the tilted texel ({ndl_tilt} vs {ndl_flat})"
    );
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let mesh = plane(&device);
    let (cache, textures) = upload_pair(&device, &queue, tilt, flat, TextureRole::Normal);
    let renderer = prepare(&device, &queue, [0.05, 0.05, 0.05], true);
    let forward = forward_luma(&device, &queue, &renderer, &mesh, &textures, &cache);
    let deferred = deferred_luma(&device, &queue, &renderer, &mesh, &textures, &cache);
    assert!(
        forward[1] > 0.05 && forward[0] > forward[1] + 0.05,
        "forward left (tilted) {forward:?} should be brighter than the flat texel"
    );
    assert!(
        deferred[1] > 0.05 && deferred[0] > deferred[1] + 0.05,
        "deferred left (tilted) {deferred:?} should be brighter than the flat texel"
    );
    for side in 0..2 {
        let gap = (forward[side] - deferred[side]).abs();
        assert!(
            gap < 0.12,
            "forward and deferred differ by {gap} at side {side}: {forward:?} vs {deferred:?}"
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
    renderer.render_gbuffer_textured(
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
    );
    renderer.render_lighting(
        &device,
        &mut encoder,
        &g,
        &color_view,
        Some(&occlusion_view),
    );
    queue.submit([encoder.finish()]);
    let shaded = read_luma(&device, &queue, &color);
    drop(occlusion);
    assert!(
        shaded[1] > 0.2 && shaded[0] < shaded[1] * 0.5,
        "the first material must survive the second draw, got {shaded:?}"
    );
}
