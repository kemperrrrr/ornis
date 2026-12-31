//! Synthetic calibration benchmark used by the frame-impact measurement (#688).
//!
//! The subsystem is unrelated to physics: one workload class with five sizes,
//! a CPU kernel split over worker threads and a compute-shader GPU kernel. It
//! exists so the generic scheduler in `wgpu_backend` is exercised by a second
//! subsystem besides physics, as required by the frame-impact acceptance
//! criteria.

use std::cell::Cell;
use std::sync::Arc;

use super::{CalibrationBenchmark, CalibrationKernel, CalibrationWork};

/// Synthetic calibration sizes.
pub(super) const SIZES: &[usize] = &[256, 512, 1_024, 2_048, 4_096];
/// Workload size of a frame: one of the calibrated sizes.
pub(super) const FRAME_SIZE: usize = 2_048;
/// Hash iterations of one CPU work item.
const CPU_ITERATIONS: u32 = 16_384;
/// GPU buffer elements per size unit.
const GPU_ELEMENTS_PER_UNIT: usize = 128;
/// Threads per compute workgroup.
const WORKGROUP_SIZE: u32 = 64;
/// Name of the synthetic subsystem in the calibration cache.
pub(super) const SUBSYSTEM: &str = "synthetic.frame_impact";

/// Compute kernel of the synthetic GPU path: one storage buffer, a
/// fixed-length hash chain of 256 iterations per element.
const SYNTHETIC_WGSL: &str = "\
@group(0) @binding(0) var<storage, read_write> buf: array<u32>;

@compute @workgroup_size(64, 1, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.x;
    if (i >= arrayLength(&buf)) {
        return;
    }
    var x = buf[i];
    for (var k = 0u; k < 256u; k = k + 1u) {
        x = x * 1664525u + 1013904223u;
    }
    buf[i] = x;
}
";

thread_local! {
    /// Thread count of the CPU path on the current thread: set by
    /// [`SyntheticBenchmark::run_with_threads`] for calibration and by the
    /// frame loop for measured frames.
    static WORKER_THREADS: Cell<usize> = const { Cell::new(1) };
}

/// Run `f` with the CPU path using `threads` worker threads.
pub(super) fn with_worker_threads<R>(threads: usize, f: impl FnOnce() -> R) -> R {
    WORKER_THREADS.with(|cell| {
        let previous = cell.replace(threads.max(1));
        let result = f();
        cell.set(previous);
        result
    })
}

fn worker_threads() -> usize {
    WORKER_THREADS.with(Cell::get)
}

/// Hash chain of a contiguous item range.
fn cpu_chunk(start: usize, count: usize) -> u64 {
    (start..start + count)
        .map(|item| {
            let mut x = (item as u32).wrapping_mul(0x9e37_79b9).wrapping_add(1);
            for _ in 0..CPU_ITERATIONS {
                x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            }
            u64::from(x)
        })
        .sum()
}

/// Parallel CPU work of one synthetic pass over `size` items.
fn cpu_pass(size: usize) -> u64 {
    let threads = worker_threads().min(size.max(1));
    let sum = if threads <= 1 {
        cpu_chunk(0, size)
    } else {
        let chunk = size.div_ceil(threads);
        std::thread::scope(|scope| {
            let handles: Vec<_> = (0..threads)
                .map(|worker| {
                    let start = worker * chunk;
                    let end = (start + chunk).min(size);
                    scope.spawn(move || cpu_chunk(start, end.saturating_sub(start)))
                })
                .collect();
            handles
                .into_iter()
                .map(|handle| handle.join().unwrap_or(0))
                .sum()
        })
    };
    std::hint::black_box(sum)
}

/// Submit one synthetic compute dispatch and wait for completion.
fn gpu_pass(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    pipeline: &wgpu::ComputePipeline,
    bind_group: &wgpu::BindGroup,
    elements: usize,
) -> Result<(), String> {
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("synthetic calibration frame"),
    });
    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("synthetic calibration frame"),
            timestamp_writes: None,
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, bind_group, &[]);
        pass.dispatch_workgroups((elements as u32).div_ceil(WORKGROUP_SIZE), 1, 1);
    }
    queue.submit([encoder.finish()]);
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .map(|_| ())
        .map_err(|error| format!("{error:?}"))
}

/// Device resources shared by all kernels of one benchmark instance.
struct Shared {
    device: wgpu::Device,
    queue: wgpu::Queue,
    layout: wgpu::BindGroupLayout,
    pipeline: Arc<wgpu::ComputePipeline>,
}

/// One prepared kernel: its own storage buffer and bind group.
pub(super) struct SyntheticKernel {
    size: usize,
    elements: usize,
    shared: Arc<Shared>,
    bind_group: wgpu::BindGroup,
    _buffer: wgpu::Buffer,
}

impl CalibrationKernel for SyntheticKernel {
    fn run_cpu(&mut self) -> Result<CalibrationWork, String> {
        let _ = cpu_pass(self.size);
        Ok(CalibrationWork {
            units: self.size as u64,
            items: self.size as u64,
        })
    }

    fn run_gpu(&mut self) -> Result<CalibrationWork, String> {
        gpu_pass(
            &self.shared.device,
            &self.shared.queue,
            &self.shared.pipeline,
            &self.bind_group,
            self.elements,
        )?;
        Ok(CalibrationWork {
            units: self.size as u64,
            items: self.size as u64,
        })
    }
}

/// Synthetic benchmark shared by the calibration manager and the frame loop.
pub(super) struct SyntheticBenchmark {
    shared: Arc<Shared>,
}

impl SyntheticBenchmark {
    /// Build the compute pipeline and the bind group layout once.
    // qual:allow(dry, fragment) reason: "standard wgpu shader, bind-group layout and pipeline setup"
    pub(super) fn new(device: wgpu::Device, queue: wgpu::Queue) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("synthetic calibration frame shader"),
            source: wgpu::ShaderSource::Wgsl(SYNTHETIC_WGSL.into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("synthetic calibration frame layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: false },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("synthetic calibration frame pipeline layout"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = Arc::new(
            device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some("synthetic calibration frame pipeline"),
                layout: Some(&pipeline_layout),
                module: &shader,
                entry_point: Some("main"),
                compilation_options: Default::default(),
                cache: None,
            }),
        );
        Self {
            shared: Arc::new(Shared {
                device,
                queue,
                layout,
                pipeline,
            }),
        }
    }

    /// Prepare a kernel for `size` items.
    pub(super) fn kernel(&self, size: usize) -> SyntheticKernel {
        let elements = size * GPU_ELEMENTS_PER_UNIT;
        let buffer = self.shared.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("synthetic calibration buffer"),
            size: (elements * std::mem::size_of::<u32>()) as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind_group = self
            .shared
            .device
            .create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("synthetic calibration bind group"),
                layout: &self.shared.layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: buffer.as_entire_binding(),
                }],
            });
        SyntheticKernel {
            size,
            elements,
            shared: Arc::clone(&self.shared),
            bind_group,
            _buffer: buffer,
        }
    }
}

impl CalibrationBenchmark for SyntheticBenchmark {
    fn subsystem(&self) -> &'static str {
        SUBSYSTEM
    }

    fn version(&self) -> u32 {
        1
    }

    fn classes(&self) -> &'static [&'static str] {
        &["work"]
    }

    fn sizes(&self) -> &'static [usize] {
        SIZES
    }

    fn prepare(&self, _class: &str, size: usize) -> Result<Box<dyn CalibrationKernel>, String> {
        if size == 0 {
            return Err("synthetic calibration size must be positive".to_owned());
        }
        Ok(Box::new(self.kernel(size)))
    }

    fn run_with_threads(
        &self,
        threads: usize,
        job: &mut (dyn FnMut() -> Result<(), String> + Send),
    ) -> Result<(), String> {
        with_worker_threads(threads, job)
    }
}
