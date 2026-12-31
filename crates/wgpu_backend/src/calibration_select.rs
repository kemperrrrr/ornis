//! Selection, hysteresis and capability checks for calibrated subsystems.

use super::Calibration;

/// Execution mode of a calibrated subsystem.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AdaptiveExecution {
    /// Always run on CPU.
    Cpu,
    /// Prefer GPU, falling back to CPU if capabilities or the scene do not allow it.
    Gpu,
    /// Choose using the calibration of this device.
    #[default]
    Auto,
}

/// Capabilities available for a GPU execution.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GpuCapabilities {
    /// Number of storage buffers per shader stage.
    pub storage_buffers: u32,
    /// Largest supported storage buffer or binding, in bytes.
    pub max_buffer_bytes: u64,
}

impl GpuCapabilities {
    /// Read limits of an existing device.
    pub fn from_device(device: &wgpu::Device) -> Self {
        let limits = device.limits();
        Self {
            storage_buffers: limits.max_storage_buffers_per_shader_stage,
            max_buffer_bytes: limits
                .max_buffer_size
                .min(limits.max_storage_buffer_binding_size),
        }
    }
}

/// Requirements of the current workload.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GpuRequirements {
    /// Required storage buffers per shader stage.
    pub storage_buffers: u32,
    /// Required largest storage buffer, in bytes.
    pub max_buffer_bytes: u64,
    /// Whether the GPU implementation supports the current scene.
    pub scene_supported: bool,
}

/// Why GPU execution is unavailable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuUnavailable {
    /// No device or adapter.
    NoAdapter,
    /// Not enough storage buffers or buffer size.
    StorageLimits,
    /// The scene is unsupported by the GPU implementation.
    UnsupportedScene,
}

impl GpuRequirements {
    /// Check adapter presence, storage limits and scene support.
    pub fn check(self, capabilities: Option<GpuCapabilities>) -> Result<(), GpuUnavailable> {
        let caps = capabilities.ok_or(GpuUnavailable::NoAdapter)?;
        if caps.storage_buffers < self.storage_buffers
            || caps.max_buffer_bytes < self.max_buffer_bytes
        {
            return Err(GpuUnavailable::StorageLimits);
        }
        if !self.scene_supported {
            return Err(GpuUnavailable::UnsupportedScene);
        }
        Ok(())
    }
}

/// Decision of a calibrated selector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalibratedChoice {
    /// Manual CPU mode.
    ManualCpu,
    /// Manual GPU mode.
    ManualGpu,
    /// No calibration is available yet, or calibration failed.
    UncalibratedCpu,
    /// Zero workload.
    EmptyCpu,
    /// Calibration found CPU faster for this workload class.
    CpuOnly,
    /// Workload is below the lower threshold.
    SmallCpu,
    /// Inside the hysteresis band, retaining CPU.
    HysteresisCpu,
    /// At or above the upper threshold.
    Gpu,
    /// Inside the hysteresis band, retaining GPU.
    HysteresisGpu,
    /// CPU pass immediately after a GPU failure or unsupported pass.
    DeferredCpu,
    /// GPU capabilities or scene support are missing.
    Unavailable(GpuUnavailable),
}

impl CalibratedChoice {
    /// Whether the decision uses GPU.
    pub fn is_gpu(self) -> bool {
        matches!(self, Self::ManualGpu | Self::Gpu | Self::HysteresisGpu)
    }
}

/// Selection request for one pass.
#[derive(Clone, Copy, Debug)]
pub struct Selection<'a> {
    /// Manual or automatic mode.
    pub mode: AdaptiveExecution,
    /// Calibration applicable to the current thread count, if ready.
    pub calibration: Option<&'a Calibration>,
    /// Workload class.
    pub class: &'a str,
    /// Current workload signal.
    pub workload: u64,
    /// Device capabilities; None when no adapter exists.
    pub capabilities: Option<GpuCapabilities>,
    /// Current GPU requirements.
    pub requirements: GpuRequirements,
}

/// Stateful hysteresis shared by calibrated subsystems.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CalibratedSelector {
    on_gpu: bool,
    deferred: bool,
    threads: usize,
}

impl CalibratedSelector {
    /// Forget previous decisions and hysteresis.
    // qual:api - public calibration API: hosts drive the window, load gate and stepped jobs
    pub fn reset(&mut self) {
        self.on_gpu = false;
        self.deferred = false;
        self.threads = 0;
    }

    /// Reset device hysteresis after a failed GPU execution. The next
    /// automatic pass runs on CPU; later passes need the upper threshold again.
    pub fn record_fallback(&mut self) {
        self.on_gpu = false;
        self.deferred = true;
    }

    /// Whether the previous decision retained GPU.
    pub fn on_gpu(&self) -> bool {
        self.on_gpu
    }

    /// Select a path. Changing the thread count resets hysteresis.
    // qual:api - public calibration API: hosts drive the window, load gate and stepped jobs
    pub fn choose(&mut self, selection: Selection<'_>, threads: usize) -> CalibratedChoice {
        if self.threads != threads {
            self.on_gpu = false;
            self.threads = threads;
        }
        let choice = self.decide(selection);
        self.on_gpu = choice.is_gpu();
        choice
    }

    fn decide(&mut self, s: Selection<'_>) -> CalibratedChoice {
        if s.mode == AdaptiveExecution::Cpu {
            return CalibratedChoice::ManualCpu;
        }
        if let Err(reason) = s.requirements.check(s.capabilities) {
            self.record_fallback();
            return CalibratedChoice::Unavailable(reason);
        }
        if s.mode == AdaptiveExecution::Gpu {
            return CalibratedChoice::ManualGpu;
        }
        if std::mem::take(&mut self.deferred) {
            return CalibratedChoice::DeferredCpu;
        }
        if s.workload == 0 {
            return CalibratedChoice::EmptyCpu;
        }
        let Some(class) = s.calibration.and_then(|c| c.classes.get(s.class)) else {
            return CalibratedChoice::UncalibratedCpu;
        };
        let Some(band) = class.band else {
            return CalibratedChoice::CpuOnly;
        };
        if s.workload >= band.to_gpu {
            CalibratedChoice::Gpu
        } else if self.on_gpu && s.workload >= band.to_cpu {
            CalibratedChoice::HysteresisGpu
        } else if s.workload >= band.to_cpu {
            CalibratedChoice::HysteresisCpu
        } else {
            CalibratedChoice::SmallCpu
        }
    }
}
