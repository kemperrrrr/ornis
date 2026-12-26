//! GPU compute bake of an environment cube and its split-sum IBL.
//!
//! The kernels in `ornis-gpu-sky-bake` write interleaved RGB. This module
//! uploads the source, dispatches each entry, and rebuilds
//! [`EnvironmentCube`] faces the CPU reference can compare against. A failed
//! map falls back to the caller, which keeps the CPU bake.

use ornis_texture::EquirectHdr;

use crate::ibl::EnvironmentCube;
use crate::shaders::sky_bake_generated::{
    BAKE_RESOURCES, CS_EQUIRECT, CS_IRRADIANCE, CS_PREFILTER, CS_PROCEDURAL, wgsl_source,
};
use crate::sky::SkySource;
use crate::sky_gpu_io::{dispatch_cube, dispatch_equirect, dispatch_procedural, prefilter_chain};
use crate::sky_gpu_upload::{upload_cube, upload_equirect};

/// Workgroup edge of the bake kernels.
pub(crate) const WORKGROUP: u32 = 8;
/// Cube faces dispatched on `z`.
pub(crate) const CUBE_FACES: u32 = 6;
/// RGB channels stored per texel.
pub(crate) const RGB: u32 = 3;
/// RGBA channels of the equirect upload.
pub(crate) const RGBA: u32 = 4;
/// Bytes in one `f16` channel.
pub(crate) const F16_BYTES: u32 = 2;

/// Why a GPU bake could not finish.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum GpuBakeError {
    /// The storage buffer could not be mapped.
    #[error("sky bake readback failed")]
    Readback,
    /// The RGB payload did not match the cube.
    #[error("sky bake cube length mismatch")]
    Length,
}

/// Radiance cube plus the split-sum pair baked on the GPU.
#[derive(Debug, Clone, PartialEq)]
pub struct GpuSkyBake {
    /// Radiance cube sampled by the skybox.
    pub radiance: EnvironmentCube,
    /// Cosine irradiance cube.
    pub irradiance: EnvironmentCube,
    /// Prefiltered specular mips, mip 0 first.
    pub prefilter: Vec<EnvironmentCube>,
}

/// Bakes `source` on the GPU. [`SkySource::Off`] returns `None`.
///
/// # Errors
///
/// [`GpuBakeError`] when a dispatch cannot be read back.
pub fn bake_sky_gpu(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    source: &SkySource,
    sun: [f32; 3],
    face_size: u32,
) -> Result<Option<GpuSkyBake>, GpuBakeError> {
    match source {
        SkySource::Off => Ok(None),
        SkySource::Hdri(image) => Ok(Some(bake_hdri(device, queue, image, face_size)?)),
        SkySource::Procedural {
            turbidity,
            intensity,
        } => Ok(Some(bake_procedural(
            device,
            queue,
            ProceduralBake {
                sun,
                turbidity: *turbidity,
                intensity: *intensity,
                face_size,
            },
        )?)),
    }
}

/// GPU irradiance and prefilter of an existing radiance cube.
///
/// # Errors
///
/// [`GpuBakeError`] when a dispatch cannot be read back.
pub fn bake_ibl_gpu(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    radiance: &EnvironmentCube,
) -> Result<(EnvironmentCube, Vec<EnvironmentCube>), GpuBakeError> {
    let gpu = BakeGpu::new(device);
    let cube = upload_cube(device, queue, radiance);
    let irradiance = dispatch_cube(
        device,
        queue,
        &gpu,
        crate::sky_gpu_io::CubeJob {
            entry: CS_IRRADIANCE,
            cube: &cube.view,
            face_size: radiance.face_size(),
            roughness: 0.0,
        },
    )?;
    let prefilter = prefilter_chain(device, queue, &gpu, &cube.view, radiance.face_size())?;
    Ok((irradiance, prefilter))
}

fn bake_hdri(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    image: &EquirectHdr,
    face_size: u32,
) -> Result<GpuSkyBake, GpuBakeError> {
    let gpu = BakeGpu::new(device);
    let equirect = upload_equirect(device, queue, image);
    let radiance = dispatch_equirect(device, queue, &gpu, &equirect.view, face_size)?;
    finish_ibl(device, queue, radiance)
}

fn bake_procedural(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    sky: ProceduralBake,
) -> Result<GpuSkyBake, GpuBakeError> {
    let gpu = BakeGpu::new(device);
    let radiance = dispatch_procedural(device, queue, &gpu, sky)?;
    finish_ibl(device, queue, radiance)
}

/// Procedural bake inputs packed so the dispatch stays within five arguments.
#[derive(Clone, Copy)]
pub(crate) struct ProceduralBake {
    pub(crate) sun: [f32; 3],
    pub(crate) turbidity: f32,
    pub(crate) intensity: f32,
    pub(crate) face_size: u32,
}

fn finish_ibl(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    radiance: EnvironmentCube,
) -> Result<GpuSkyBake, GpuBakeError> {
    let (irradiance, prefilter) = bake_ibl_gpu(device, queue, &radiance)?;
    Ok(GpuSkyBake {
        radiance,
        irradiance,
        prefilter,
    })
}

pub(crate) struct BakeGpu {
    pub(crate) layout: wgpu::BindGroupLayout,
    equirect: wgpu::ComputePipeline,
    irradiance: wgpu::ComputePipeline,
    prefilter: wgpu::ComputePipeline,
    procedural: wgpu::ComputePipeline,
    pub(crate) sampler: wgpu::Sampler,
    pub(crate) dummy_2d: wgpu::TextureView,
    pub(crate) dummy_cube: wgpu::TextureView,
}

impl BakeGpu {
    fn new(device: &wgpu::Device) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("sky bake"),
            source: wgpu::ShaderSource::Wgsl(wgsl_source().into()),
        });
        let layout = bake_layout(device);
        Self {
            equirect: bake_pipeline(device, &layout, &module, CS_EQUIRECT),
            irradiance: bake_pipeline(device, &layout, &module, CS_IRRADIANCE),
            prefilter: bake_pipeline(device, &layout, &module, CS_PREFILTER),
            procedural: bake_pipeline(device, &layout, &module, CS_PROCEDURAL),
            sampler: bake_sampler(device),
            dummy_2d: dummy_2d(device),
            dummy_cube: dummy_cube(device),
            layout,
        }
    }

    pub(crate) fn pipeline(&self, entry: &str) -> &wgpu::ComputePipeline {
        match entry {
            CS_IRRADIANCE => &self.irradiance,
            CS_PREFILTER => &self.prefilter,
            CS_PROCEDURAL => &self.procedural,
            _ => &self.equirect,
        }
    }
}

pub(crate) struct UploadedTex {
    pub(crate) _texture: wgpu::Texture,
    pub(crate) view: wgpu::TextureView,
}

fn bake_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    let entries: Vec<_> = BAKE_RESOURCES
        .iter()
        .map(|resource| crate::shaders::bgl_entry(resource, false))
        .collect();
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("sky bake layout"),
        entries: &entries,
    })
}

fn bake_pipeline(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    module: &wgpu::ShaderModule,
    entry: &str,
) -> wgpu::ComputePipeline {
    crate::auto_exposure::compute_pipeline(device, entry, layout, module, entry)
}

fn bake_sampler(device: &wgpu::Device) -> wgpu::Sampler {
    device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("sky bake sampler"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Linear,
        address_mode_u: wgpu::AddressMode::Repeat,
        address_mode_v: wgpu::AddressMode::ClampToEdge,
        address_mode_w: wgpu::AddressMode::ClampToEdge,
        ..Default::default()
    })
}

fn dummy_2d(device: &wgpu::Device) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("sky bake dummy 2d"),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
        .create_view(&wgpu::TextureViewDescriptor::default())
}

fn dummy_cube(device: &wgpu::Device) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("sky bake dummy cube"),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: CUBE_FACES,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: Some(wgpu::TextureViewDimension::Cube),
        })
        .create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::Cube),
            ..Default::default()
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ibl::{convolve_irradiance, convolve_specular};
    use crate::sky::cube_from_equirect;
    use ornis_core::units::{Clamped01, UnitVec3};

    fn white_equirect() -> EquirectHdr {
        EquirectHdr::from_rgb(8, 4, vec![1.0; 8 * 4 * 3]).expect("white")
    }

    #[test]
    fn gpu_ibl_bake_tracks_the_cpu_reference() {
        let Some((device, queue)) = crate::try_headless_device() else {
            return;
        };
        let radiance = cube_from_equirect(&white_equirect(), 8).expect("cube");
        let (gpu_irr, gpu_pref) = bake_ibl_gpu(&device, &queue, &radiance).expect("gpu bake");
        let cpu_irr = convolve_irradiance(&radiance);
        let cpu_pref = convolve_specular(&radiance, Clamped01::ZERO);
        assert_cube_close(&gpu_irr, &cpu_irr, 0.15);
        assert_cube_close(&gpu_pref[0], &cpu_pref, 0.15);
    }

    #[test]
    fn gpu_equirect_cube_tracks_the_cpu_reference() {
        let Some((device, queue)) = crate::try_headless_device() else {
            return;
        };
        let image = white_equirect();
        let cpu = cube_from_equirect(&image, 8).expect("cpu");
        let gpu = bake_sky_gpu(&device, &queue, &SkySource::Hdri(image), [0.0, 1.0, 0.0], 8)
            .expect("gpu")
            .expect("on");
        assert_cube_close(&gpu.radiance, &cpu, 0.08);
    }

    #[test]
    fn gpu_procedural_zenith_is_brighter_than_the_ground() {
        let Some((device, queue)) = crate::try_headless_device() else {
            return;
        };
        let source = SkySource::Procedural {
            turbidity: 2.5,
            intensity: 1.0,
        };
        let baked = bake_sky_gpu(&device, &queue, &source, [0.0, 0.4, 1.0], 8)
            .expect("bake")
            .expect("on");
        let zenith = baked
            .radiance
            .sample(UnitVec3::Y)
            .to_linear_rgb()
            .as_array();
        let ground = baked
            .radiance
            .sample(UnitVec3::new(glam::Vec3::NEG_Y).unwrap())
            .to_linear_rgb()
            .as_array();
        assert!(
            luma(zenith) > luma(ground),
            "zenith {zenith:?} ground {ground:?}"
        );
    }

    fn assert_cube_close(got: &EnvironmentCube, expect: &EnvironmentCube, tol: f32) {
        let dir = UnitVec3::Z;
        let a = got.sample(dir).to_linear_rgb().as_array();
        let b = expect.sample(dir).to_linear_rgb().as_array();
        for i in 0..3 {
            assert!((a[i] - b[i]).abs() < tol, "got {a:?} expect {b:?}");
        }
    }

    fn luma(rgb: [f32; 3]) -> f32 {
        0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2]
    }
}
