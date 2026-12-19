//! `wgpu` instance/adapter/device/queue initialization.
//!
//! [`WgpuContext`] picks a high-performance adapter across all backends.
//! [`WgpuContext::new`] keeps downlevel-compatible limits, while
//! [`WgpuContext::try_new_with_limits`] lets GPU-driven kernels request only
//! the additional capacity their bind layout actually needs.

/// Why a [`WgpuContext`] could not be initialized.
#[derive(Debug, thiserror::Error)]
pub enum WgpuContextError {
    /// No compatible high-performance adapter was available.
    #[error("no compatible GPU adapter found: {0}")]
    Adapter(#[from] wgpu::RequestAdapterError),
    /// The selected adapter could not create a device with the requested limits.
    #[error("failed to create wgpu device: {0}")]
    Device(#[from] wgpu::RequestDeviceError),
}

/// Fully initialized `wgpu` handles for a high-performance adapter.
///
/// Construction picks the best available backend. The default constructor
/// requests downlevel-compatible limits so the same context works on native
/// and web targets; use [`try_new_with_limits`](Self::try_new_with_limits)
/// when a kernel has a larger explicit binding contract.
pub struct WgpuContext {
    /// Entry point owning the underlying graphics backend connections.
    pub instance: wgpu::Instance,
    /// Handle to the selected physical GPU.
    pub adapter: wgpu::Adapter,
    /// Logical device used to create all GPU resources.
    pub device: wgpu::Device,
    /// Submission queue paired with [`device`](Self::device).
    pub queue: wgpu::Queue,
}

#[cfg(feature = "test-util")]
fn gpu_tests_required(value: Option<&str>) -> bool {
    value.is_some_and(|value| {
        let value = value.trim();
        value.eq_ignore_ascii_case("1")
            || value.eq_ignore_ascii_case("true")
            || value.eq_ignore_ascii_case("yes")
    })
}

impl WgpuContext {
    /// Blocking wrapper around [`new`](Self::new) for synchronous call sites.
    ///
    /// Panics if no compatible GPU adapter is found.
    pub fn new_blocking() -> Self {
        pollster::block_on(Self::new())
    }

    /// Requests a high-performance adapter and a device with downlevel limits.
    ///
    /// Callers whose kernels bind more than the downlevel default of four
    /// storage buffers per shader stage (AVBD multi-row needs six) must use
    /// [`try_new_with_limits`](Self::try_new_with_limits) with a raised
    /// `max_storage_buffers_per_shader_stage` instead.
    ///
    /// Panics if no compatible GPU adapter is found or device creation fails.
    // qual:allow(complexity,error_handling) reason: "infallible construction requires a GPU; callers with a fallback use try_new_with_limits"
    pub async fn new() -> Self {
        Self::try_new_with_limits(wgpu::Limits::downlevel_defaults())
            .await
            .expect("failed to initialize wgpu context")
    }

    /// Requests a device with explicit limits, for callers with a CPU fallback.
    ///
    /// Start from `downlevel_defaults()` and raise only fields required by the
    /// shader bindings, rather than requesting adapter maxima.
    ///
    /// # Errors
    ///
    /// Returns [`WgpuContextError::Adapter`] when no compatible adapter exists,
    /// or [`WgpuContextError::Device`] when the requested device is unsupported.
    pub async fn try_new_with_limits(
        required_limits: wgpu::Limits,
    ) -> Result<Self, WgpuContextError> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            flags: wgpu::InstanceFlags::empty(),
            memory_budget_thresholds: Default::default(),
            backend_options: Default::default(),
            display: None,
        });
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                force_fallback_adapter: false,
                compatible_surface: None,
                apply_limit_buckets: false,
            })
            .await?;
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("ornis device"),
                default_queue: wgpu::QueueDescriptor { label: None },
                required_features: wgpu::Features::empty(),
                required_limits,
                experimental_features: wgpu::ExperimentalFeatures::disabled(),
                memory_hints: wgpu::MemoryHints::Performance,
                trace: wgpu::Trace::Off,
            })
            .await?;
        Ok(Self {
            instance,
            adapter,
            device,
            queue,
        })
    }

    /// Initialize a test device, or report why the test is skipped.
    ///
    /// This is shared test infrastructure, not a production fallback policy.
    /// Without `ORNIS_REQUIRE_GPU=1|true|yes` (ASCII case-insensitive),
    /// initialization failure prints the cause and returns `None`. With one of
    /// those values, the same failure panics so CI cannot report a GPU test as
    /// passing without executing it. Values such as `0`, `false` and the empty
    /// string explicitly retain the skip policy.
    #[cfg(feature = "test-util")]
    #[doc(hidden)]
    #[must_use]
    // qual:allow(complexity,error_handling) reason: "test-only policy: ORNIS_REQUIRE_GPU must fail with the original initialization error instead of silently skipping a required GPU test"
    // qual:allow(iosp) reason: "the test harness boundary intentionally returns Some/None locally and panics only when CI requires a real adapter"
    pub fn for_tests_or_skip(required_limits: wgpu::Limits) -> Option<Self> {
        match pollster::block_on(Self::try_new_with_limits(required_limits)) {
            Ok(context) => Some(context),
            Err(error)
                if gpu_tests_required(std::env::var("ORNIS_REQUIRE_GPU").as_deref().ok()) =>
            {
                panic!("ORNIS_REQUIRE_GPU is enabled, but GPU initialization failed: {error}")
            }
            Err(error) => {
                eprintln!("skipped GPU test: {error}");
                None
            }
        }
    }
}

#[cfg(all(test, feature = "test-util"))]
mod tests {
    #[test]
    fn require_gpu_flag_has_explicit_truthy_values() {
        for value in ["1", "true", "TRUE", "yes", " Yes "] {
            assert!(super::gpu_tests_required(Some(value)), "{value:?}");
        }
        for value in [
            None,
            Some(""),
            Some("0"),
            Some("false"),
            Some("no"),
            Some("2"),
        ] {
            assert!(!super::gpu_tests_required(value), "{value:?}");
        }
    }
}
