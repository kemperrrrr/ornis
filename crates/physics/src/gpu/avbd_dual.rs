//! Scalar AVBD dual update shared by CPU and GPU.
//!
//! `lambda += pen * C`, `pen += beta * |C|` clamped; the GPU kernel is
//! `cs_main_dual` (translated from `crates/gpu-avbd`, artifact
//! `avbd_dual_generated.wgsl`) with [`WgpuAvbdDualSolver`]. This scalar
//! reference is **not** a drop-in replacement for the richer
//! `AvbdEngine::dual_update` (touching/cone/rolling gates, per-component
//! penalty ramps, joint duals); it pins the common dual core. The isotropic
//! contact gates and the joint gates live in the scene-level
//! `cs_main_scene_dual`.

/// One scalar dual state.
#[repr(C)]
#[derive(
    Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable, ornis_macros::WgslStruct,
)]
pub struct GpuAvbdDual {
    /// Lagrange multiplier.
    pub lambda: f32,
    /// Penalty stiffness.
    pub pen: f32,
}

/// Entry point of the translated scalar dual kernel.
pub const AVBD_DUAL_ENTRY: &str = "cs_main_dual";

/// Scalar dual-update WGSL translated from Rust through our LLVM IR.
pub fn avbd_dual_wgsl() -> String {
    include_str!("avbd_dual_generated.wgsl").to_owned()
}

/// One scalar dual update result.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GpuAvbdDualUpdate {
    /// Updated dual.
    pub dual: GpuAvbdDual,
    /// Whether `|C| >= eps`.
    pub active: bool,
}

/// CPU reference for scalar dual update.
///
/// Mirrors the common AVBD core: `lambda += pen * C`, `pen += beta * |C|`
/// clamped to `[pen_min, pen_max]`, skipped when `|C| < eps`.
pub fn avbd_dual_update_scalar(
    dual: GpuAvbdDual,
    violation: f32,
    beta: f32,
    eps: f32,
    pen_min: f32,
    pen_max: f32,
) -> GpuAvbdDualUpdate {
    if violation.abs() < eps {
        return GpuAvbdDualUpdate {
            dual,
            active: false,
        };
    }
    GpuAvbdDualUpdate {
        dual: GpuAvbdDual {
            lambda: dual.lambda + dual.pen * violation,
            pen: (dual.pen + beta * violation.abs()).clamp(pen_min, pen_max),
        },
        active: true,
    }
}

/// Number of bytes per scalar dual record.
pub const GPU_AVBD_DUAL_STRIDE: u64 = std::mem::size_of::<GpuAvbdDual>() as u64;
const F32_BYTES: u64 = 4;
/// Bytes of one uniform block: the 8-word count block and the 4-word dual
/// params both fit (the count block grew with the #350 element slots).
const UNIFORM_BLOCK_BYTES: u64 = 32;
const MIN_BUFFER_CAP: usize = 64;

/// Device scalar dual solver over `cs_main_dual`.
///
/// **Test-only reference path**: no engine attaches one. It pins the scalar
/// dual core against [`avbd_dual_update_scalar`]; the engine's dual updates
/// run through the fused multi-colour kernel ([`super::WgpuAvbdMultiSolver`]).
pub struct WgpuAvbdDualSolver {
    device: std::sync::Arc<wgpu::Device>,
    queue: std::sync::Arc<wgpu::Queue>,
    pipeline: wgpu::ComputePipeline,
    bind_group: wgpu::BindGroup,
    dual_buf: wgpu::Buffer,
    violation_buf: wgpu::Buffer,
    out_buf: wgpu::Buffer,
    active_buf: wgpu::Buffer,
    count_buf: wgpu::Buffer,
    params_buf: wgpu::Buffer,
    readback_dual: wgpu::Buffer,
    readback_active: wgpu::Buffer,
    /// Maximum scalar duals one dispatch covers.
    pub max_items: usize,
}

impl WgpuAvbdDualSolver {
    /// Create a device scalar-dual solver.
    pub fn new(
        device: std::sync::Arc<wgpu::Device>,
        queue: std::sync::Arc<wgpu::Queue>,
        max_items: usize,
    ) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("physics_avbd_dual"),
            source: wgpu::ShaderSource::Wgsl(avbd_dual_wgsl().into()),
        });
        let storage = |binding: u32, read_only: bool| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let uniform = |binding: u32| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("physics_avbd_dual_bgl"),
            entries: &[
                storage(0, true),
                storage(1, true),
                storage(2, false),
                storage(3, false),
                uniform(4),
                uniform(5),
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("physics_avbd_dual_layout"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("physics_avbd_dual_pipeline"),
            layout: Some(&layout),
            module: &shader,
            entry_point: Some(AVBD_DUAL_ENTRY),
            compilation_options: Default::default(),
            cache: None,
        });
        let cap = max_items.next_power_of_two().max(MIN_BUFFER_CAP) as u64;
        let storage_buf = |label: &str, size: u64| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: wgpu::BufferUsages::STORAGE
                    | wgpu::BufferUsages::COPY_SRC
                    | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let dual_buf = storage_buf("physics_avbd_duals", cap * GPU_AVBD_DUAL_STRIDE);
        let violation_buf = storage_buf("physics_avbd_violations", cap * F32_BYTES);
        let out_buf = storage_buf("physics_avbd_duals_out", cap * GPU_AVBD_DUAL_STRIDE);
        let active_buf = storage_buf("physics_avbd_dual_active", cap * F32_BYTES);
        let uniform_buf = |label: &str| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: UNIFORM_BLOCK_BYTES,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let count_buf = uniform_buf("physics_avbd_dual_count");
        let params_buf = uniform_buf("physics_avbd_dual_params");
        let readback = |label: &str, size: u64| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let readback_dual = readback("physics_avbd_dual_readback", cap * GPU_AVBD_DUAL_STRIDE);
        let readback_active = readback("physics_avbd_dual_active_readback", cap * F32_BYTES);
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("physics_avbd_dual_bg"),
            layout: &bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: dual_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: violation_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: out_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: active_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: count_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: params_buf.as_entire_binding(),
                },
            ],
        });
        Self {
            device,
            queue,
            pipeline,
            bind_group,
            dual_buf,
            violation_buf,
            out_buf,
            active_buf,
            count_buf,
            params_buf,
            readback_dual,
            readback_active,
            max_items,
        }
    }

    /// Upload scalar duals + violations. Tails are zeroed.
    pub fn upload(&self, duals: &[GpuAvbdDual], violations: &[f32]) {
        assert!(
            duals.len() == violations.len(),
            "duals/violations length mismatch"
        );
        assert!(
            duals.len() <= self.max_items,
            "staged {} duals exceed max_items {}",
            duals.len(),
            self.max_items
        );
        let cap = self.max_items.next_power_of_two().max(MIN_BUFFER_CAP);
        let mut dual_data = vec![
            GpuAvbdDual {
                lambda: 0.0,
                pen: 0.0
            };
            cap
        ];
        let mut violation_data = vec![0.0f32; cap];
        dual_data[..duals.len()].copy_from_slice(duals);
        violation_data[..violations.len()].copy_from_slice(violations);
        self.queue
            .write_buffer(&self.dual_buf, 0, bytemuck::cast_slice(&dual_data));
        self.queue.write_buffer(
            &self.violation_buf,
            0,
            bytemuck::cast_slice(&violation_data),
        );
    }

    /// Dispatch scalar dual update. `params = beta, eps, pen_min, pen_max`.
    pub fn solve(&self, count: u32, params: [f32; 4]) {
        if count == 0 {
            return;
        }
        self.queue
            .write_buffer(&self.count_buf, 0, bytemuck::cast_slice(&[count, 0, 0, 0]));
        self.queue
            .write_buffer(&self.params_buf, 0, bytemuck::cast_slice(&params));
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("physics_avbd_dual"),
            });
        {
            let mut cpass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("physics_avbd_dual_pass"),
                timestamp_writes: None,
            });
            cpass.set_pipeline(&self.pipeline);
            cpass.set_bind_group(0, &self.bind_group, &[]);
            cpass.dispatch_workgroups(count.div_ceil(MIN_BUFFER_CAP as u32), 1, 1);
        }
        self.queue.submit([encoder.finish()]);
        self.device
            .poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: None,
            })
            .ok();
    }

    /// Download updated duals + active flags.
    ///
    /// # Errors
    /// [`crate::gpu::GpuDispatchError`] on mapping/range failure.
    pub fn try_download(
        &self,
    ) -> Result<(Vec<GpuAvbdDual>, Vec<f32>), crate::gpu::GpuDispatchError> {
        let cap = self.max_items.next_power_of_two().max(MIN_BUFFER_CAP) as u64;
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("physics_avbd_dual_dl"),
            });
        encoder.copy_buffer_to_buffer(
            &self.out_buf,
            0,
            &self.readback_dual,
            0,
            cap * GPU_AVBD_DUAL_STRIDE,
        );
        encoder.copy_buffer_to_buffer(
            &self.active_buf,
            0,
            &self.readback_active,
            0,
            cap * F32_BYTES,
        );
        self.queue.submit([encoder.finish()]);
        self.device
            .poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: None,
            })
            .ok();
        let dual_slice = self.readback_dual.slice(..);
        let active_slice = self.readback_active.slice(..);
        super::await_map(&self.device, &dual_slice)?;
        if let Err(e) = super::await_map(&self.device, &active_slice) {
            self.readback_dual.unmap();
            return Err(e);
        }
        match (
            dual_slice.get_mapped_range(),
            active_slice.get_mapped_range(),
        ) {
            (Ok(dual_mapped), Ok(active_mapped)) => {
                let duals = bytemuck::cast_slice(&dual_mapped).to_vec();
                drop(dual_mapped);
                self.readback_dual.unmap();
                let active = bytemuck::cast_slice(&active_mapped).to_vec();
                drop(active_mapped);
                self.readback_active.unmap();
                Ok((duals, active))
            }
            (Ok(dual_mapped), Err(e)) => {
                drop(dual_mapped);
                self.readback_dual.unmap();
                Err(e.into())
            }
            (Err(e), Ok(active_mapped)) => {
                drop(active_mapped);
                self.readback_active.unmap();
                Err(e.into())
            }
            (Err(e), Err(_)) => Err(e.into()),
        }
    }
}
