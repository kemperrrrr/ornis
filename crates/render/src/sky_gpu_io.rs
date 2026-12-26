//! Compute dispatch for the sky bake.
//!
//! Each entry writes interleaved RGB `f32`. Readback lives in
//! [`super::sky_gpu_read`].

use wgpu::util::DeviceExt;

use crate::ibl::{EnvironmentCube, level_roughness, level_size, mip_count};
use crate::shaders::sky_bake_generated::{
    BAKE_RESOURCES, CS_EQUIRECT, CS_PREFILTER, CS_PROCEDURAL,
};
use crate::sky_gpu::{BakeGpu, CUBE_FACES, GpuBakeError, ProceduralBake, WORKGROUP};
use crate::sky_gpu_read::{read_cube, rgb_bytes};

/// Procedural uniform lanes (`vec4` sun+turbidity, `vec4` intensity).
const PROCEDURAL_LANES: usize = 8;
/// Bytes in one packed `u32` / `f32` uniform field.
const FIELD_BYTES: usize = 4;
/// Packed bake-params uniform size.
const BAKE_PARAMS_BYTES: usize = 16;
/// Roughness starts after two `u32` fields.
const ROUGHNESS_OFFSET: usize = 8;
/// End of the roughness `f32`.
const ROUGHNESS_END: usize = 12;

pub(crate) fn dispatch_equirect(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    gpu: &BakeGpu,
    equirect: &wgpu::TextureView,
    face_size: u32,
) -> Result<EnvironmentCube, GpuBakeError> {
    dispatch_rgb(
        device,
        queue,
        gpu,
        BakeDispatch {
            entry: CS_EQUIRECT,
            equirect,
            cube: &gpu.dummy_cube,
            face_size,
            roughness: 0.0,
            procedural: [0.0; PROCEDURAL_LANES],
        },
    )
}

pub(crate) fn dispatch_procedural(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    gpu: &BakeGpu,
    sky: ProceduralBake,
) -> Result<EnvironmentCube, GpuBakeError> {
    dispatch_rgb(
        device,
        queue,
        gpu,
        BakeDispatch {
            entry: CS_PROCEDURAL,
            equirect: &gpu.dummy_2d,
            cube: &gpu.dummy_cube,
            face_size: sky.face_size,
            roughness: 0.0,
            procedural: [
                sky.sun[0],
                sky.sun[1],
                sky.sun[2],
                sky.turbidity,
                sky.intensity,
                0.0,
                0.0,
                0.0,
            ],
        },
    )
}

pub(crate) fn dispatch_cube(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    gpu: &BakeGpu,
    job: CubeJob<'_>,
) -> Result<EnvironmentCube, GpuBakeError> {
    dispatch_rgb(
        device,
        queue,
        gpu,
        BakeDispatch {
            entry: job.entry,
            equirect: &gpu.dummy_2d,
            cube: job.cube,
            face_size: job.face_size,
            roughness: job.roughness,
            procedural: [0.0; PROCEDURAL_LANES],
        },
    )
}

/// One cube-to-cube bake dispatch.
pub(crate) struct CubeJob<'a> {
    /// Kernel entry name.
    pub(crate) entry: &'a str,
    /// Source radiance cube.
    pub(crate) cube: &'a wgpu::TextureView,
    /// Destination face edge.
    pub(crate) face_size: u32,
    /// Prefilter roughness.
    pub(crate) roughness: f32,
}

pub(crate) fn prefilter_chain(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    gpu: &BakeGpu,
    cube: &wgpu::TextureView,
    face_size: u32,
) -> Result<Vec<EnvironmentCube>, GpuBakeError> {
    let levels = mip_count(face_size);
    let mut mips = Vec::with_capacity(levels as usize);
    for index in 0..levels {
        mips.push(dispatch_cube(
            device,
            queue,
            gpu,
            CubeJob {
                entry: CS_PREFILTER,
                cube,
                face_size: level_size(face_size, index),
                roughness: level_roughness(index, levels),
            },
        )?);
    }
    Ok(mips)
}

/// One compute dispatch of the shared bake layout.
struct BakeDispatch<'a> {
    /// Kernel entry name.
    entry: &'a str,
    /// Equirect source, or the dummy 2D texture.
    equirect: &'a wgpu::TextureView,
    /// Radiance cube, or the dummy cube.
    cube: &'a wgpu::TextureView,
    /// Destination face edge.
    face_size: u32,
    /// Prefilter roughness; unused by the other entries.
    roughness: f32,
    /// Sun, turbidity and intensity for the procedural entry.
    procedural: [f32; PROCEDURAL_LANES],
}

fn dispatch_rgb(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    gpu: &BakeGpu,
    dispatch: BakeDispatch<'_>,
) -> Result<EnvironmentCube, GpuBakeError> {
    let dst = dst_buffer(device, dispatch.face_size);
    let bake = bake_params_buffer(device, dispatch.face_size, dispatch.roughness);
    let sky = procedural_buffer(device, dispatch.procedural);
    let bind = bake_bind_group(
        device,
        gpu,
        BakeBind {
            equirect: dispatch.equirect,
            cube: dispatch.cube,
            bake: &bake,
            dst: &dst,
            sky: &sky,
        },
    );
    run_bake(
        device,
        queue,
        gpu.pipeline(dispatch.entry),
        &bind,
        dispatch.face_size,
    );
    read_cube(device, queue, &dst, dispatch.face_size)
}

fn dst_buffer(device: &wgpu::Device, face_size: u32) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("sky bake dst"),
        size: rgb_bytes(face_size),
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    })
}

fn bake_params_buffer(device: &wgpu::Device, face_size: u32, roughness: f32) -> wgpu::Buffer {
    let mut bytes = [0u8; BAKE_PARAMS_BYTES];
    bytes[0..FIELD_BYTES].copy_from_slice(&face_size.to_le_bytes());
    bytes[ROUGHNESS_OFFSET..ROUGHNESS_END].copy_from_slice(&roughness.to_le_bytes());
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("sky bake params"),
        contents: &bytes,
        usage: wgpu::BufferUsages::UNIFORM,
    })
}

fn procedural_buffer(device: &wgpu::Device, lanes: [f32; PROCEDURAL_LANES]) -> wgpu::Buffer {
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("sky procedural params"),
        contents: bytemuck::bytes_of(&lanes),
        usage: wgpu::BufferUsages::UNIFORM,
    })
}

struct BakeBind<'a> {
    equirect: &'a wgpu::TextureView,
    cube: &'a wgpu::TextureView,
    bake: &'a wgpu::Buffer,
    dst: &'a wgpu::Buffer,
    sky: &'a wgpu::Buffer,
}

fn bake_bind_group(device: &wgpu::Device, gpu: &BakeGpu, bind: BakeBind<'_>) -> wgpu::BindGroup {
    let entries =
        crate::shaders::bind_group_entries(&BAKE_RESOURCES, |resource| match resource.name {
            "equirect_tex" => Some(wgpu::BindingResource::TextureView(bind.equirect)),
            "bake_sampler" => Some(wgpu::BindingResource::Sampler(&gpu.sampler)),
            "bake_params" => Some(bind.bake.as_entire_binding()),
            "bake_dst" => Some(bind.dst.as_entire_binding()),
            "procedural_params" => Some(bind.sky.as_entire_binding()),
            "env_cube" => Some(wgpu::BindingResource::TextureView(bind.cube)),
            _ => None,
        })
        .unwrap_or_default();
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("sky bake bind group"),
        layout: &gpu.layout,
        entries: &entries,
    })
}

fn run_bake(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    pipeline: &wgpu::ComputePipeline,
    bind: &wgpu::BindGroup,
    face_size: u32,
) {
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("sky bake"),
    });
    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("sky bake pass"),
            timestamp_writes: None,
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, bind, &[]);
        let groups = face_size.div_ceil(WORKGROUP);
        pass.dispatch_workgroups(groups, groups, CUBE_FACES);
    }
    queue.submit(std::iter::once(encoder.finish()));
}
