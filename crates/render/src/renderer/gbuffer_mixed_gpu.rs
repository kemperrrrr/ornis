//! GPU coverage for shared depth and AO across mixed g-buffer draws.

use super::*;
use crate::mesh::Vertex;
use crate::textures::{CpuImage, MaterialTextureSet, TextureCache, TextureRole};
use ornis_core::material::OpenPBRMaterial;

const WIDTH: u32 = 24;
const HEIGHT: u32 = 4;
const PITCH: u32 = 256;

fn target(device: &wgpu::Device, format: wgpu::TextureFormat) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("mixed g-buffer test target"),
        size: wgpu::Extent3d {
            width: WIDTH,
            height: HEIGHT,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    })
}

fn copy(
    device: &wgpu::Device,
    encoder: &mut wgpu::CommandEncoder,
    texture: &wgpu::Texture,
) -> wgpu::Buffer {
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("mixed g-buffer readback"),
        size: (PITCH * HEIGHT) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(PITCH),
                rows_per_image: Some(HEIGHT),
            },
        },
        wgpu::Extent3d {
            width: WIDTH,
            height: HEIGHT,
            depth_or_array_layers: 1,
        },
    );
    buffer
}

fn bytes(device: &wgpu::Device, buffer: &wgpu::Buffer) -> Vec<u8> {
    let slice = buffer.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("readback poll");
    let result = slice.get_mapped_range().expect("mapped").to_vec();
    buffer.unmap();
    result
}

#[test]
// qual:allow(complexity, max_function_lines=182) reason: "one frame checks shared depth and that material AO is cleared for the legacy draw"
fn mixed_draws_share_depth_and_clear_ao_once() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let config = wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        width: WIDTH,
        height: HEIGHT,
        present_mode: wgpu::PresentMode::AutoNoVsync,
        alpha_mode: wgpu::CompositeAlphaMode::Auto,
        view_formats: vec![],
        desired_maximum_frame_latency: 2,
        color_space: wgpu::SurfaceColorSpace::Auto,
    };
    let mut renderer = Renderer3D::new(&device, &config, 1);
    renderer.ensure_textured_gbuffer(&device, &queue);
    let vertex = |position, uv| Vertex {
        position,
        uv,
        normal: [0.0, 0.0, 1.0],
        tangent: [1.0, 0.0, 0.0],
        handedness: [1.0, 0.0],
    };
    let mesh = super::super::meshes::upload_vertex_rows(
        &device,
        &[
            vertex([0.0, 0.0, 0.0], [0.0, 0.0]),
            vertex([1.0, 0.0, 0.0], [1.0, 0.0]),
            vertex([1.0, 1.0, 0.0], [1.0, 1.0]),
            vertex([0.0, 1.0, 0.0], [0.0, 1.0]),
        ],
        &[0, 1, 2, 0, 2, 3],
    )
    .expect("plane");
    let mut material = OpenPBRMaterial::dielectric();
    material.base.color_rgb([1.0; 3]);
    material.specular.weight(0.0);
    material.specular.roughness(1.0);
    renderer.upload_materials(&device, &queue, &[material]);
    // Shared at columns 0 and 2, custom at 1 and 3. Textured at 1 is
    // behind, and at 2 and 3 in front. Column 4 is textured-only,
    // column 5 is background.
    let instances: Vec<_> = [
        (0, 0.0),
        (2, 0.0),
        (1, 0.0),
        (3, 0.0),
        (1, -0.5),
        (2, 0.5),
        (3, 0.5),
        (4, 0.0),
    ]
    .into_iter()
    .map(|(x, z)| {
        let model = glam::Mat4::from_scale_rotation_translation(
            glam::Vec3::new(1.0 / 6.0, 1.0, 1.0),
            glam::Quat::IDENTITY,
            glam::Vec3::new(x as f32 / 6.0, 0.0, z),
        );
        InstanceData {
            model_matrix: model,
            normal_matrix: model,
            material_index: MaterialIdx::from_raw(0),
        }
    })
    .collect();
    renderer.upload_instances(&device, &queue, &instances);
    let eye = glam::Vec3::new(0.0, 0.0, 2.0);
    let view = glam::camera::rh::view::look_at_mat4(eye, glam::Vec3::ZERO, glam::Vec3::Y);
    let proj = glam::camera::rh::proj::directx::orthographic(0.0, 1.0, 0.0, 1.0, 0.1, 10.0);
    renderer.set_camera(&queue, &(proj * view).to_cols_array_2d(), eye.to_array());
    renderer.set_lights(&queue, [0.4; 3], &[]);
    let image = CpuImage::from_rgba8(1, 1, vec![0, 0, 0, 255]).expect("image");
    let mut cache = TextureCache::new();
    let handle = cache
        .upload_cached(&device, &queue, &image, TextureRole::Occlusion)
        .expect("upload");
    let mut textures = MaterialTextureSet::default();
    textures.set(TextureRole::Occlusion, handle);
    textures.occlusion_strength = 1.0;
    let customs: Vec<_> = [2, 3]
        .into_iter()
        .map(|instance_slot| CustomGbufferDraw {
            mesh: &mesh,
            instance_slot,
            draw: SkinnedDraw::Cpu,
            shadow: SkinnedDraw::Cpu,
            morph: None,
            ik: None,
            lod: 0,
        })
        .collect();
    let draws: Vec<_> = [4, 5, 6, 7]
        .into_iter()
        .map(|instance_offset| TexturedGbufferDraw {
            mesh: &mesh,
            instance_offset,
            instance_count: 1,
            textures: &textures,
            cache: &cache,
        })
        .collect();
    let ao = target(&device, wgpu::TextureFormat::Rg8Unorm);
    let ao_view = ao.create_view(&Default::default());
    let color = target(&device, DEFERRED_HDR_FORMAT);
    let color_view = color.create_view(&Default::default());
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
    renderer
        .render_gbuffer_mixed(
            &device,
            &mut encoder,
            &g,
            &ao_view,
            &mesh,
            2,
            &customs,
            &draws,
        )
        .unwrap();
    renderer
        .render_lighting_textured(&device, &mut encoder, &g, &color_view, Some(&ao_view))
        .unwrap();
    let ao_result = copy(&device, &mut encoder, &ao);
    let color_result = copy(&device, &mut encoder, &color);
    // The next frame has no textured geometry: stale AO must not survive.
    renderer
        .render_gbuffer_mixed(&device, &mut encoder, &g, &ao_view, &mesh, 2, &customs, &[])
        .unwrap();
    let reset_result = copy(&device, &mut encoder, &ao);
    queue.submit([encoder.finish()]);
    let ao_bytes = bytes(&device, &ao_result);
    let hdr = bytes(&device, &color_result);
    let reset = bytes(&device, &reset_result);
    let xs = [2, 6, 10, 14, 18, 22];
    let ao_values: Vec<_> = xs
        .iter()
        .map(|x| ao_bytes[(2 * PITCH + x * 2) as usize])
        .collect();
    assert_eq!(ao_values, [255, 255, 0, 0, 0, 255]);
    let red: Vec<_> = xs
        .iter()
        .map(|x| {
            let at = (2 * PITCH + x * 8) as usize;
            u16::from_le_bytes([hdr[at], hdr[at + 1]])
        })
        .collect();
    assert!(
        red[0] > 0 && red[1] > 0,
        "legacy shared and custom must remain lit: {red:?}"
    );
    assert_eq!(
        &red[2..5],
        &[0, 0, 0],
        "front textured AO must affect lighting: {red:?}"
    );
    for x in xs {
        assert_eq!(
            reset[(2 * PITCH + x * 2) as usize],
            255,
            "AO reset at x={x}"
        );
    }
}
