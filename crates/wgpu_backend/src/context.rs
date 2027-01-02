//! `wgpu` instance/adapter/device/queue initialization.
//!
//! [`WgpuContext`] picks a high-performance adapter across the backends named
//! by `WGPU_BACKEND` (all backends when it is unset, empty or names none).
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

/// The instance backends: `WGPU_BACKEND` when it names at least one backend,
/// all backends otherwise (unset, empty, or only unknown names keep the
/// pre-#143 behaviour).
///
/// Shared by [`WgpuContext`] and the test context in `test_gpu`, so
/// production and tests select the same backend.
pub(crate) fn backends() -> wgpu::Backends {
    backends_or_all(wgpu::Backends::from_env())
}

/// Pure half of [`backends`], unit-tested without a GPU.
fn backends_or_all(from_env: Option<wgpu::Backends>) -> wgpu::Backends {
    from_env
        .filter(|backends| !backends.is_empty())
        .unwrap_or(wgpu::Backends::all())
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
        let instance = Self::instance();
        let adapter = Self::request_adapter(&instance).await?;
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

    /// Identity of the adapter [`Self::try_new_with_limits`] would select,
    /// without creating a device. Hosts check the calibration cache with it
    /// before deciding whether a separate measurement is needed.
    ///
    /// # Errors
    ///
    /// Returns [`wgpu::RequestAdapterError`] when no compatible adapter is
    /// available.
    pub async fn adapter_identity()
    -> Result<crate::calibration::CalibrationAdapter, wgpu::RequestAdapterError> {
        let instance = Self::instance();
        let adapter = Self::request_adapter(&instance).await?;
        Ok(crate::calibration::CalibrationAdapter::from_info(
            adapter.get_info(),
        ))
    }

    fn instance() -> wgpu::Instance {
        wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: backends(),
            flags: wgpu::InstanceFlags::empty(),
            memory_budget_thresholds: Default::default(),
            backend_options: Default::default(),
            display: None,
        })
    }

    async fn request_adapter(
        instance: &wgpu::Instance,
    ) -> Result<wgpu::Adapter, wgpu::RequestAdapterError> {
        instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                force_fallback_adapter: false,
                compatible_surface: None,
                apply_limit_buckets: false,
            })
            .await
    }

    /// Initialize a test device, or report why the test is skipped.
    ///
    /// This is shared test infrastructure, not a production fallback policy.
    /// It goes through the process-wide context of
    /// [`test_gpu`](crate::test_gpu): without `ORNIS_REQUIRE_GPU` (or with the
    /// explicit `0`), initialization failure prints the cause and returns
    /// `None`; every other value makes the same failure panic so CI cannot
    /// report a GPU test as passing without executing it
    /// ([`ornis_gpu_abi::gpu_env`] is the contract).
    #[cfg(feature = "test-util")]
    #[doc(hidden)]
    #[must_use]
    // qual:allow(complexity, error_handling) reason: "a device from test_gpu implies the shared context; panicking on the invariant keeps the test infrastructure honest"
    pub fn for_tests_or_skip(required_limits: wgpu::Limits) -> Option<Self> {
        let (device, queue) =
            crate::test_gpu::for_tests_or_skip(wgpu::Features::empty(), required_limits)?;
        let context = crate::test_gpu::context().expect("a device implies a context");
        Some(Self {
            instance: context.instance().clone(),
            adapter: context.adapter().clone(),
            device,
            queue,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backend_override_falls_back_to_all_when_unset_or_empty() {
        assert_eq!(backends_or_all(None), wgpu::Backends::all());
        assert_eq!(
            backends_or_all(Some(wgpu::Backends::empty())),
            wgpu::Backends::all()
        );
        assert_eq!(
            backends_or_all(Some(wgpu::Backends::VULKAN)),
            wgpu::Backends::VULKAN
        );
        assert_eq!(
            backends_or_all(Some(wgpu::Backends::GL | wgpu::Backends::METAL)),
            wgpu::Backends::GL | wgpu::Backends::METAL
        );
    }
}
