//! Skybox pipeline, scratch target and radiance-cube upload.
//!
//! The pass samples HDR and depth, writes a scratch layer, then copies
//! that layer back so the lighting target is never sampled and written
//! in the same draw.

use super::sky::SKY_INTENSITY;
use super::{DEFERRED_HDR_FORMAT, Renderer3D};
use crate::shaders;
use wgpu::util::DeviceExt;

/// wgpu cube layer count.
const CUBE_FACES: u32 = 6;
/// Bytes in one RGBA16Float texel.
const RGBA_F16_BYTES: u32 = 8;

pub(super) fn sky_layout(device: &wgpu::Device, sample_count: u32) -> wgpu::BindGroupLayout {
    let entries: Vec<_> = shaders::sky_generated::SKY_RESOURCES
        .iter()
        .map(|resource| shaders::bgl_entry_for_samples(resource, sample_count))
        .collect();
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("sky bind group layout"),
        entries: &entries,
    })
}

pub(super) fn sky_pipeline(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    module: &wgpu::ShaderModule,
) -> wgpu::RenderPipeline {
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("sky pipeline layout"),
        bind_group_layouts: &[Some(layout)],
        immediate_size: 0,
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("sky pipeline"),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module,
            entry_point: Some(shaders::sky_generated::VS_ENTRY),
            buffers: &[],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module,
            entry_point: Some(shaders::sky_generated::FS_ENTRY),
            targets: &[Some(wgpu::ColorTargetState {
                format: DEFERRED_HDR_FORMAT,
                blend: Some(wgpu::BlendState::REPLACE),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleStrip,
            strip_index_format: None,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: None,
            unclipped_depth: false,
            polygon_mode: wgpu::PolygonMode::Fill,
            conservative: false,
        },
        depth_stencil: None,
        multisample: wgpu::MultisampleState {
            count: 1,
            mask: !0,
            alpha_to_coverage_enabled: false,
        },
        multiview_mask: None,
        cache: None,
    })
}

pub(super) fn sky_params_buffer(device: &wgpu::Device) -> wgpu::Buffer {
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("sky params"),
        contents: bytemuck::bytes_of(&[SKY_INTENSITY, 0.0, 0.0, 0.0]),
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    })
}

pub(super) fn sky_sampler(device: &wgpu::Device) -> wgpu::Sampler {
    device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("sky sampler"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Linear,
        ..Default::default()
    })
}

pub(super) fn sky_hdr_target(
    device: &wgpu::Device,
    width: u32,
    height: u32,
) -> (wgpu::Texture, wgpu::TextureView) {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("sky scratch hdr"),
        size: wgpu::Extent3d {
            width: width.max(1),
            height: height.max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: DEFERRED_HDR_FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    (texture, view)
}

pub(super) fn sky_placeholder_cube(device: &wgpu::Device) -> (wgpu::Texture, wgpu::TextureView) {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("sky placeholder cube"),
        size: wgpu::Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: CUBE_FACES,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba16Float,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: Some(wgpu::TextureViewDimension::Cube),
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::Cube),
        ..Default::default()
    });
    (texture, view)
}

pub(super) fn upload_radiance_cube(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    cube: &crate::ibl::EnvironmentCube,
) -> (wgpu::Texture, wgpu::TextureView) {
    let size = cube.face_size();
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("sky radiance cube"),
        size: wgpu::Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: CUBE_FACES,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba16Float,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: Some(wgpu::TextureViewDimension::Cube),
    });
    write_radiance_faces(queue, &texture, cube);
    let view = texture.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::Cube),
        ..Default::default()
    });
    (texture, view)
}

fn write_radiance_faces(
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
    cube: &crate::ibl::EnvironmentCube,
) {
    let size = cube.face_size();
    for face in crate::ibl::CubeFace::ALL {
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture,
                mip_level: 0,
                origin: wgpu::Origin3d {
                    x: 0,
                    y: 0,
                    z: face.index(),
                },
                aspect: wgpu::TextureAspect::All,
            },
            &radiance_face_bytes(cube, face),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(size * RGBA_F16_BYTES),
                rows_per_image: Some(size),
            },
            wgpu::Extent3d {
                width: size,
                height: size,
                depth_or_array_layers: 1,
            },
        );
    }
}

fn radiance_face_bytes(cube: &crate::ibl::EnvironmentCube, face: crate::ibl::CubeFace) -> Vec<u8> {
    let mut bytes = Vec::new();
    for y in 0..cube.face_size() {
        for x in 0..cube.face_size() {
            let rgb = cube.texel(face, x, y).to_linear_rgb().as_array();
            for channel in [rgb[0], rgb[1], rgb[2], 1.0] {
                bytes.extend_from_slice(&crate::ibl::f32_to_f16(channel).to_le_bytes());
            }
        }
    }
    bytes
}

pub(super) fn sky_bind_group(
    device: &wgpu::Device,
    renderer: &Renderer3D,
    hdr: &wgpu::TextureView,
    depth: &wgpu::TextureView,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("sky bind group"),
        layout: &renderer.sky.layout,
        entries: &shaders::bind_group_entries(&shaders::sky_generated::SKY_RESOURCES, |resource| {
            match resource.name {
                "hdr_tex" => Some(wgpu::BindingResource::TextureView(hdr)),
                "sky_sampler" => Some(wgpu::BindingResource::Sampler(&renderer.sky.sampler)),
                "depth_tex" => Some(wgpu::BindingResource::TextureView(depth)),
                "camera" => Some(renderer.camera_buffer.as_entire_binding()),
                "sky_cube" => Some(wgpu::BindingResource::TextureView(&renderer.sky.cube_view)),
                "sky_params" => Some(renderer.sky.params.as_entire_binding()),
                _ => None,
            }
        })
        .unwrap_or_default(),
    })
}
