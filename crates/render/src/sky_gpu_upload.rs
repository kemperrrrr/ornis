//! Texture upload for the sky compute bake.
//!
//! Equirect and cube sources go up as `Rgba16Float` so the bake kernels
//! can sample them. The dispatch and readback live in [`super::sky_gpu_io`].

use ornis_texture::EquirectHdr;

use crate::ibl::{CubeFace, EnvironmentCube, f32_to_f16};
use crate::sky_gpu::{CUBE_FACES, F16_BYTES, RGB, RGBA, UploadedTex};

pub(crate) fn upload_equirect(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    image: &EquirectHdr,
) -> UploadedTex {
    let extent = wgpu::Extent3d {
        width: image.width,
        height: image.height,
        depth_or_array_layers: 1,
    };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("sky equirect"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba16Float,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    queue.write_texture(
        texture.as_image_copy(),
        &equirect_bytes(image),
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(image.width * RGBA * F16_BYTES),
            rows_per_image: Some(image.height),
        },
        extent,
    );
    let view = texture.create_view(&wgpu::TextureViewDescriptor {
        label: Some("sky equirect view"),
        format: Some(wgpu::TextureFormat::Rgba16Float),
        dimension: Some(wgpu::TextureViewDimension::D2),
        usage: None,
        aspect: wgpu::TextureAspect::All,
        base_mip_level: 0,
        mip_level_count: None,
        base_array_layer: 0,
        array_layer_count: None,
        swizzle: wgpu::TextureComponentSwizzle::default(),
    });
    UploadedTex {
        _texture: texture,
        view,
    }
}

pub(crate) fn upload_cube(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    cube: &EnvironmentCube,
) -> UploadedTex {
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
    write_cube_faces(queue, &texture, cube);
    let view = texture.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::Cube),
        ..Default::default()
    });
    UploadedTex {
        _texture: texture,
        view,
    }
}

fn write_cube_faces(queue: &wgpu::Queue, texture: &wgpu::Texture, cube: &EnvironmentCube) {
    let size = cube.face_size();
    for face in CubeFace::ALL {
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
            &face_f16(cube, face),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(size * RGBA * F16_BYTES),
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

fn equirect_bytes(image: &EquirectHdr) -> Vec<u8> {
    let mut bytes = Vec::with_capacity((image.width * image.height * RGBA * F16_BYTES) as usize);
    for texel in image.rgb.chunks_exact(RGB as usize) {
        push_f16(&mut bytes, texel[0]);
        push_f16(&mut bytes, texel[1]);
        push_f16(&mut bytes, texel[2]);
        push_f16(&mut bytes, 1.0);
    }
    bytes
}

fn face_f16(cube: &EnvironmentCube, face: CubeFace) -> Vec<u8> {
    let mut bytes = Vec::new();
    for y in 0..cube.face_size() {
        for x in 0..cube.face_size() {
            let rgb = cube.texel(face, x, y).to_linear_rgb().as_array();
            push_f16(&mut bytes, rgb[0]);
            push_f16(&mut bytes, rgb[1]);
            push_f16(&mut bytes, rgb[2]);
            push_f16(&mut bytes, 1.0);
        }
    }
    bytes
}

fn push_f16(bytes: &mut Vec<u8>, value: f32) {
    bytes.extend_from_slice(&f32_to_f16(value).to_le_bytes());
}
