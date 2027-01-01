//! The froxel volume: the 3D grid the volumetric fog lives in (#165, phase 2).
//!
//! The volume is a write-only `rgba16float` 3D texture: the red channel holds
//! the fog density of the cell and the green one the visibility of the sun
//! there. The injection compute pass writes one cell per invocation; the
//! integration pass reads the volume along the view ray.
//!
//! The grid follows the render resolution — the screen is cut into tiles of
//! [`crate::froxel::FROXEL_TILE_PIXELS`] pixels — so the volume is re-created
//! when the resolution changes.

use std::borrow::Cow;

use ornis_render_core::FroxelUniform;

use crate::froxel::FROXEL_SLICES;
use crate::shaders::froxel_inject_generated::{CS_ENTRY, FROXEL_INJECT, FROXEL_INJECT_RESOURCES};

/// The workgroup size of the injection pass (`threads(64)`).
const WORKGROUP: u32 = 64;

/// The froxel volume and the injection pass that fills it.
///
/// Created once in [`Renderer3D::new`](super::Renderer3D::new); the volume
/// itself is (re-)created on demand, because its size follows the render
/// resolution.
pub(crate) struct FroxelGrid {
    /// The volume, re-created when the tile counts change.
    volume: std::sync::Mutex<Option<FroxelVolume>>,
    /// The tile counts and the cascade flag.
    params_buffer: wgpu::Buffer,
    /// The injection compute pipeline.
    pipeline: wgpu::ComputePipeline,
    /// The layout of the injection pass.
    bind_group_layout: wgpu::BindGroupLayout,
}

/// The volume texture and the grid it holds.
struct FroxelVolume {
    /// The tile count along x.
    tiles_x: u32,
    /// The tile count along y.
    tiles_y: u32,
    /// The texture itself, kept alive by the view.
    _texture: wgpu::Texture,
    /// The view the injection writes and the integration reads.
    view: wgpu::TextureView,
}

impl FroxelGrid {
    /// Creates the injection pipeline and its parameter buffer.
    pub(crate) fn new(device: &wgpu::Device) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("froxel injection shader (generated)"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(FROXEL_INJECT)),
        });
        let entries: Vec<wgpu::BindGroupLayoutEntry> = FROXEL_INJECT_RESOURCES
            .iter()
            .map(|r| crate::shaders::bgl_entry(r, false))
            .collect();
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("froxel injection bind group layout"),
            entries: &entries,
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("froxel injection pipeline layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("froxel injection pipeline"),
            layout: Some(&pipeline_layout),
            module: &module,
            entry_point: Some(CS_ENTRY),
            compilation_options: Default::default(),
            cache: None,
        });
        let params_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("froxel params buffer"),
            size: std::mem::size_of::<FroxelUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            volume: std::sync::Mutex::new(None),
            params_buffer,
            pipeline,
            bind_group_layout,
        }
    }

    /// The volume of a grid of `tiles_x` by `tiles_y` tiles, created on the
    /// first call and re-created when the tile counts change.
    fn ensure_volume(
        &self,
        device: &wgpu::Device,
        tiles_x: u32,
        tiles_y: u32,
    ) -> wgpu::TextureView {
        let mut guard = self
            .volume
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(volume) = guard.as_ref()
            && volume.tiles_x == tiles_x
            && volume.tiles_y == tiles_y
        {
            return volume.view.clone();
        }
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("froxel volume"),
            size: wgpu::Extent3d {
                width: tiles_x,
                height: tiles_y,
                depth_or_array_layers: FROXEL_SLICES,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D3,
            format: wgpu::TextureFormat::Rgba16Float,
            // The injection writes the volume and the integration samples it.
            usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor {
            label: Some("froxel volume view"),
            dimension: Some(wgpu::TextureViewDimension::D3),
            ..Default::default()
        });
        *guard = Some(FroxelVolume {
            tiles_x,
            tiles_y,
            _texture: texture,
            view: view.clone(),
        });
        view
    }

    /// Records the injection pass: one invocation per froxel writes the
    /// density and the sun visibility of its cell.
    ///
    /// `fog_buffer` carries the fog block the injection reads the density
    /// profile from. The cascades are optional: without them the sun is
    /// unshadowed, so the froxels carry no shadow.
    ///
    /// Returns the view of the volume the integration pass reads.
    // qual:allow(srp, max_parameters=11) reason: "the device, queue and encoder plus one argument per injection binding and the tile counts: one compute dispatch"
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn inject(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        camera: &wgpu::Buffer,
        lighting: &wgpu::Buffer,
        csm_view: &wgpu::TextureView,
        shadow_sampler: &wgpu::Sampler,
        fog_buffer: &wgpu::Buffer,
        csm_enabled: bool,
        tiles_x: u32,
        tiles_y: u32,
    ) -> wgpu::TextureView {
        let view = self.ensure_volume(device, tiles_x, tiles_y);
        queue.write_buffer(
            &self.params_buffer,
            0,
            bytemuck::bytes_of(&FroxelUniform::from_tiles(tiles_x, tiles_y, csm_enabled)),
        );
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("froxel injection bind group"),
            layout: &self.bind_group_layout,
            entries: &crate::shaders::bind_group_entries(&FROXEL_INJECT_RESOURCES, |r| {
                match r.name {
                    "volume" => Some(wgpu::BindingResource::TextureView(&view)),
                    "camera" => Some(camera.as_entire_binding()),
                    "lighting" => Some(lighting.as_entire_binding()),
                    "csm_tex" => Some(wgpu::BindingResource::TextureView(csm_view)),
                    "shadow_sampler" => Some(wgpu::BindingResource::Sampler(shadow_sampler)),
                    "params" => Some(self.params_buffer.as_entire_binding()),
                    "fog" => Some(fog_buffer.as_entire_binding()),
                    _ => None,
                }
            })
            .unwrap_or_default(),
        });
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("froxel injection"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        // The dispatch is three-dimensional: the workgroup covers 64 tiles
        // along x, the rows of tiles along y and the slices along z.
        pass.dispatch_workgroups(tiles_x.div_ceil(WORKGROUP), tiles_y, FROXEL_SLICES);
        drop(pass);
        view
    }

    /// The parameter buffer of the grid: the tile counts and the cascade flag.
    ///
    /// The integration pass reads the same block, so the counts cannot drift
    /// between the two passes.
    pub(crate) fn params_buffer(&self) -> &wgpu::Buffer {
        &self.params_buffer
    }
}
