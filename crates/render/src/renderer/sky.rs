//! Opt-in skybox pass and environment bake cache.
//!
//! Default [`SkySource::Off`] records no commands, so the frame stays
//! bit-identical to master. When a sky is bound, lighting writes HDR, the
//! skybox paints background pixels into a scratch target, and a second
//! fullscreen draw copies that target back onto the HDR layer.

use super::Renderer3D;
use super::sky_draw::{
    sky_bind_group, sky_hdr_target, sky_layout, sky_params_buffer, sky_pipeline,
    sky_placeholder_cube, sky_sampler, upload_radiance_cube,
};
use crate::shaders;
use crate::sky::{SkyCache, SkyEnvironment, SkyError, SkySource};
use ornis_core::units::{Color, UnitVec3};
use std::borrow::Cow;
use std::path::{Path, PathBuf};

/// Fullscreen quad vertex count.
const SKY_QUAD_VERTS: u32 = 4;
/// Intensity lane of the sky params uniform.
pub(super) const SKY_INTENSITY: f32 = 1.0;

/// GPU skybox pipeline plus the scratch HDR the pass writes.
pub(super) struct SkyPipeline {
    pub(super) pipeline: wgpu::RenderPipeline,
    pub(super) layout: wgpu::BindGroupLayout,
    pub(super) params: wgpu::Buffer,
    pub(super) sampler: wgpu::Sampler,
    pub(super) scratch: wgpu::Texture,
    pub(super) scratch_view: wgpu::TextureView,
    pub(super) cube: wgpu::Texture,
    pub(super) cube_view: wgpu::TextureView,
}

/// Host sky state: authored source, bake cache, and the last uploaded generation.
pub(super) struct SkyState {
    source: SkySource,
    sun: UnitVec3,
    face_size: u32,
    cache: SkyCache,
    uploaded: u64,
    desc: Option<ornis_assets::scene::SkyDesc>,
    scene_dir: Option<PathBuf>,
    hdri_path: String,
    hdri_bytes: Option<Vec<u8>>,
}

impl Default for SkyState {
    fn default() -> Self {
        Self {
            source: SkySource::Off,
            sun: UnitVec3::Y,
            face_size: crate::sky::DEFAULT_SKY_FACE,
            cache: SkyCache::new(),
            uploaded: 0,
            desc: None,
            scene_dir: None,
            hdri_path: String::new(),
            hdri_bytes: None,
        }
    }
}

impl SkyPipeline {
    /// Recreates the scratch HDR at the new surface size.
    pub(super) fn resize(&mut self, device: &wgpu::Device, width: u32, height: u32) {
        let (scratch, scratch_view) = sky_hdr_target(device, width, height);
        self.scratch = scratch;
        self.scratch_view = scratch_view;
    }
}

impl Renderer3D {
    /// Builds the skybox pipeline. The pass stays idle until [`Self::set_sky`].
    pub(super) fn create_sky_pass(
        device: &wgpu::Device,
        sample_count: u32,
        width: u32,
        height: u32,
    ) -> SkyPipeline {
        let source = shaders::sky_generated::wgsl_source_for_samples(sample_count);
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("sky shader (generated)"),
            source: wgpu::ShaderSource::Wgsl(Cow::Owned(source)),
        });
        let layout = sky_layout(device, sample_count);
        let pipeline = sky_pipeline(device, &layout, &module);
        let (scratch, scratch_view) = sky_hdr_target(device, width, height);
        let (cube, cube_view) = sky_placeholder_cube(device);
        SkyPipeline {
            pipeline,
            layout,
            params: sky_params_buffer(device),
            sampler: sky_sampler(device),
            scratch,
            scratch_view,
            cube,
            cube_view,
        }
    }

    /// Binds a sky source. [`SkySource::Off`] restores the black IBL placeholder.
    ///
    /// # Errors
    ///
    /// [`SkyError`] when the cube cannot be built.
    pub fn set_sky(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        source: SkySource,
        sun: UnitVec3,
    ) -> Result<(), SkyError> {
        self.sky_state.source = source;
        self.sky_state.sun = sun;
        self.refresh_sky(device, queue)
    }

    /// Advances the procedural cache for this frame's sun direction.
    ///
    /// # Errors
    ///
    /// [`SkyError`] when a rebake fails.
    pub fn sync_sky_sun(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        sun: UnitVec3,
    ) -> Result<(), SkyError> {
        self.sky_state.sun = sun;
        self.refresh_sky(device, queue)
    }

    /// Linear sky radiance in `dir`, or `None` when the sky is off.
    ///
    /// Fog (#165) reads this.
    pub fn sample_sky(&self, dir: UnitVec3) -> Option<Color> {
        self.sky_state.cache.current().map(|sky| sky.sample(dir))
    }

    /// Last baked sky, if the source is on.
    // qual:api — fog (#165) and the editor read the baked cube through this.
    pub fn sky_environment(&self) -> Option<&SkyEnvironment> {
        self.sky_state.cache.current()
    }

    /// Cube edge used by the next bake.
    pub fn set_sky_face_size(&mut self, face_size: u32) {
        self.sky_state.face_size = face_size.max(1);
    }

    /// Directory of the loaded scene file. Relative HDRI paths resolve here.
    pub fn set_sky_scene_dir(&mut self, dir: Option<PathBuf>) {
        self.sky_state.scene_dir = dir;
        self.sky_state.desc = None;
    }

    /// Scene directory used to resolve a relative HDRI path.
    pub fn sky_scene_dir(&self) -> Option<&Path> {
        self.sky_state.scene_dir.as_deref()
    }

    /// Supplies HDRI bytes for `path` so wasm32 can bind a sky without `std::fs`.
    pub fn set_sky_hdri_bytes(&mut self, path: impl Into<String>, bytes: Vec<u8>) {
        self.sky_state.hdri_path = path.into();
        self.sky_state.hdri_bytes = Some(bytes);
        self.sky_state.desc = None;
    }

    /// Bytes previously registered for `path`, if any.
    pub fn sky_hdri_bytes(&self, path: &str) -> Option<&[u8]> {
        (self.sky_state.hdri_path == path)
            .then_some(self.sky_state.hdri_bytes.as_deref())
            .flatten()
    }

    /// Last scene `Sky` component applied by the submit path.
    pub(crate) fn sky_desc(&self) -> Option<&ornis_assets::scene::SkyDesc> {
        self.sky_state.desc.as_ref()
    }

    /// Remembers the scene `Sky` component so a static HDRI is not re-read.
    pub(crate) fn remember_sky_desc(&mut self, desc: ornis_assets::scene::SkyDesc) {
        self.sky_state.desc = Some(desc);
    }

    /// Paints the sky into `hdr` after lighting. No-op when the sky is off.
    pub fn render_sky(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        hdr: &wgpu::TextureView,
        depth: &wgpu::TextureView,
    ) {
        if self.sky_state.cache.current().is_none() {
            return;
        }
        self.draw_sky(device, encoder, hdr, depth, &self.sky.scratch_view);
        self.draw_sky(device, encoder, &self.sky.scratch_view, depth, hdr);
    }

    fn refresh_sky(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) -> Result<(), SkyError> {
        let rebuilt = self.sky_state.cache.update(
            self.sky_state.source.clone(),
            self.sky_state.sun,
            self.sky_state.face_size,
        )?;
        if !rebuilt {
            return Ok(());
        }
        self.upload_sky(device, queue);
        Ok(())
    }

    fn upload_sky(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        let Some(sky) = self.sky_state.cache.current() else {
            self.set_image_based_light(device, queue, None);
            self.sky_state.uploaded = 0;
            return;
        };
        let generation = sky.generation;
        if generation == self.sky_state.uploaded {
            return;
        }
        let baked = gpu_or_cpu_bake(device, queue, sky);
        self.replace_sky_cube(device, queue, &baked.radiance);
        self.ibl = crate::ibl::upload_baked(device, queue, &baked.irradiance, &baked.prefilter);
        self.ibl_uploaded
            .store(true, std::sync::atomic::Ordering::Relaxed);
        self.store_ibl_params(queue);
        self.rebind_ibl_groups(device);
        self.sky_state.uploaded = generation;
    }

    fn replace_sky_cube(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        cube: &crate::ibl::EnvironmentCube,
    ) {
        let (texture, view) = upload_radiance_cube(device, queue, cube);
        self.sky.cube = texture;
        self.sky.cube_view = view;
    }

    fn draw_sky(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        hdr: &wgpu::TextureView,
        depth: &wgpu::TextureView,
        target: &wgpu::TextureView,
    ) {
        let bind = sky_bind_group(device, self, hdr, depth);
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("sky pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.sky.pipeline);
        pass.set_bind_group(0, &bind, &[]);
        pass.draw(0..SKY_QUAD_VERTS, 0..1);
    }
}

fn gpu_or_cpu_bake(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    sky: &SkyEnvironment,
) -> crate::sky_gpu::GpuSkyBake {
    match crate::sky_gpu::bake_sky_gpu(
        device,
        queue,
        &sky.source,
        sky.sun.get().to_array(),
        sky.cube.face_size(),
    ) {
        Ok(Some(baked)) => baked,
        Ok(None) => cpu_bake(&sky.cube),
        Err(error) => {
            eprintln!("ornis: sky GPU bake failed, using the CPU reference: {error}");
            cpu_or_gpu_ibl(device, queue, &sky.cube)
        }
    }
}

fn cpu_or_gpu_ibl(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    radiance: &crate::ibl::EnvironmentCube,
) -> crate::sky_gpu::GpuSkyBake {
    match crate::sky_gpu::bake_ibl_gpu(device, queue, radiance) {
        Ok((irradiance, prefilter)) => crate::sky_gpu::GpuSkyBake {
            radiance: radiance.clone(),
            irradiance,
            prefilter,
        },
        Err(error) => {
            eprintln!("ornis: sky IBL GPU bake failed, using the CPU reference: {error}");
            cpu_bake(radiance)
        }
    }
}

fn cpu_bake(radiance: &crate::ibl::EnvironmentCube) -> crate::sky_gpu::GpuSkyBake {
    crate::sky_gpu::GpuSkyBake {
        radiance: radiance.clone(),
        irradiance: crate::ibl::convolve_irradiance(radiance),
        prefilter: crate::ibl::SpecularChain::from_environment(radiance)
            .mips()
            .to_vec(),
    }
}
