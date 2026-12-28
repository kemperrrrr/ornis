//! Readback of a sky-bake RGB storage buffer into cube faces.
//!
//! The compute kernels write interleaved `f32` RGB. This module copies
//! that buffer to the host and rebuilds an [`crate::ibl::EnvironmentCube`].

use ornis_core::units::Color;

use crate::ibl::EnvironmentCube;
use crate::sky_gpu::{CUBE_FACES, GpuBakeError, RGB};

/// Bytes in one `f32` storage channel.
const F32_BYTES: u64 = 4;

pub(crate) fn read_cube(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    src: &wgpu::Buffer,
    face_size: u32,
) -> Result<EnvironmentCube, GpuBakeError> {
    cube_from_rgb(&read_rgb(device, queue, src, face_size)?, face_size)
}

fn read_rgb(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    src: &wgpu::Buffer,
    face_size: u32,
) -> Result<Vec<f32>, GpuBakeError> {
    let bytes = rgb_bytes(face_size);
    let readback = readback_buffer(device, bytes);
    copy_rgb(device, queue, src, &readback, bytes);
    map_f32(device, &readback, bytes)
}

fn readback_buffer(device: &wgpu::Device, bytes: u64) -> wgpu::Buffer {
    let usage = wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ;
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("sky bake readback"),
        size: bytes,
        usage,
        mapped_at_creation: false,
    })
}

fn copy_rgb(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    src: &wgpu::Buffer,
    readback: &wgpu::Buffer,
    bytes: u64,
) {
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("sky bake copy"),
    });
    encoder.copy_buffer_to_buffer(src, 0, readback, 0, bytes);
    queue.submit(std::iter::once(encoder.finish()));
}

fn map_f32(
    device: &wgpu::Device,
    buffer: &wgpu::Buffer,
    bytes: u64,
) -> Result<Vec<f32>, GpuBakeError> {
    let slice = buffer.slice(0..bytes);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = tx.send(result);
    });
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .map_err(|_| GpuBakeError::Readback)?;
    rx.recv()
        .map_err(|_| GpuBakeError::Readback)?
        .map_err(|_| GpuBakeError::Readback)?;
    let view = slice
        .get_mapped_range()
        .map_err(|_| GpuBakeError::Readback)?;
    let floats = bytemuck::cast_slice(&view).to_vec();
    drop(view);
    buffer.unmap();
    Ok(floats)
}

fn cube_from_rgb(rgb: &[f32], face_size: u32) -> Result<EnvironmentCube, GpuBakeError> {
    let face_len = (face_size * face_size) as usize;
    if rgb.len() < face_len * CUBE_FACES as usize * RGB as usize {
        return Err(GpuBakeError::Length);
    }
    let faces = std::array::from_fn(|face| face_from_rgb(rgb, face_size, face as u32));
    EnvironmentCube::from_faces(face_size, faces).map_err(|_| GpuBakeError::Length)
}

fn face_from_rgb(rgb: &[f32], face_size: u32, face: u32) -> Vec<Color> {
    let face_len = (face_size * face_size) as usize;
    let start = face as usize * face_len * RGB as usize;
    (0..face_len)
        .map(|texel| {
            let i = start + texel * RGB as usize;
            Color::linear_rgb(rgb[i], rgb[i + 1], rgb[i + 2])
        })
        .collect()
}

pub(crate) fn rgb_bytes(face_size: u32) -> u64 {
    u64::from(face_size * face_size * CUBE_FACES * RGB) * F32_BYTES
}
