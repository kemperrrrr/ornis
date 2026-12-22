//! Process-wide GPU test context: one cached `wgpu::Instance`/`wgpu::Adapter`
//! per process, a global lock serializing every `wgpu::Device` creation, and
//! the `ORNIS_REQUIRE_GPU` skip-or-fail policy every GPU-gated test shares.
//!
//! Parallel tests that each created their own instance and device raced the
//! Vulkan loader's global logical-device list on lavapipe (issue #143: a
//! SIGSEGV in `vkGetDeviceProcAddr` inside `vkCreateDevice`, about one run in
//! ten). One instance, one adapter and a cached device per successful request
//! remove both sides of that race: the whole device acquisition (cache lookup
//! and `vkCreateDevice`) runs under the device lock, and no device is torn down
//! while the test binary runs because the caches are process-lifetime
//! `OnceLock`s. A `wgpu::Device` is a cloneable handle, so dropping a test's
//! copy never destroys the underlying device. A failed request is not cached:
//! the next caller retries it.
//!
//! `WGPU_BACKEND` is honoured through `crate::context::backends`, the same
//! selection [`WgpuContext`](crate::WgpuContext) uses, so a Vulkan request
//! reaches lavapipe / MoltenVK instead of being masked by a hard-coded
//! all-backends instance.
//!
//! `ORNIS_REQUIRE_GPU` follows [`ornis_gpu_abi::gpu_env`]: unset, empty and
//! `"0"` keep the skip (logged), every other value turns a missing adapter or
//! device into a panic.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock, PoisonError};

#[cfg(not(target_arch = "wasm32"))]
pub use ornis_gpu_abi::gpu_env::gpu_required;

/// On wasm32 the process environment is not readable (`ornis-gpu-abi` is
/// `no_std` there), so GPU tests keep the skip policy; the GPU lanes run
/// natively.
#[cfg(target_arch = "wasm32")]
pub fn gpu_required() -> bool {
    false
}

/// The process-wide instance and adapter every GPU-gated test shares.
pub struct GpuContext {
    instance: wgpu::Instance,
    adapter: wgpu::Adapter,
}

impl GpuContext {
    /// The instance the adapter was requested from.
    pub fn instance(&self) -> &wgpu::Instance {
        &self.instance
    }

    /// The selected adapter.
    pub fn adapter(&self) -> &wgpu::Adapter {
        &self.adapter
    }
}

/// A device and its queue, handed out as cheap clones of the cached pair.
#[derive(Clone)]
struct DevicePair {
    device: wgpu::Device,
    queue: wgpu::Queue,
}

impl DevicePair {
    fn into_pair(self) -> (wgpu::Device, wgpu::Queue) {
        (self.device, self.queue)
    }
}

/// Cache key: a device request is fully described by the features it wants
/// and the limits it asks for.
#[derive(Clone, PartialEq, Eq, Hash)]
struct DeviceKey {
    features: wgpu::Features,
    limits: wgpu::Limits,
}

static CONTEXT: OnceLock<Result<GpuContext, String>> = OnceLock::new();

/// Serializes the whole device acquisition (cache lookup and the
/// `vkCreateDevice` side of the loader race) across every GPU test in this
/// process.
static DEVICE_LOCK: Mutex<()> = Mutex::new(());

/// Created devices by request; only successful requests are cached.
type DeviceCache = Mutex<HashMap<DeviceKey, DevicePair>>;

/// Cached devices, kept for the whole process so a test dropping its handle
/// never destroys the device while another test is creating one.
static DEVICES: OnceLock<DeviceCache> = OnceLock::new();

/// The shared instance and adapter, or the adapter-acquisition error.
pub fn context() -> Result<&'static GpuContext, String> {
    CONTEXT
        .get_or_init(create_context)
        .as_ref()
        .map_err(|error| error.clone())
}

/// The shared adapter (the instance stays alive behind it).
pub fn adapter() -> Result<&'static wgpu::Adapter, String> {
    context().map(GpuContext::adapter)
}

/// A cached device for `wanted` features (intersected with the adapter's) and
/// the requested limits, or the request error.
///
/// The whole acquisition runs under the device lock: a successful device is
/// cached and every later request clones the same handle, while a failed
/// request is returned and retried by the next caller. The device is never
/// dropped during the run, so creation cannot race a teardown.
pub fn device(
    wanted: wgpu::Features,
    limits: wgpu::Limits,
) -> Result<(wgpu::Device, wgpu::Queue), String> {
    let key = DeviceKey {
        features: wanted,
        limits: limits.clone(),
    };
    let _guard = DEVICE_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let cache = DEVICES.get_or_init(|| Mutex::new(HashMap::new()));
    let mut cache = cache.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(pair) = cache.get(&key) {
        return Ok(pair.clone().into_pair());
    }
    let context = context()?;
    let pair = create_device(context, wanted, limits)?;
    #[cfg(test)]
    record_creation(&key);
    cache.insert(key, pair.clone());
    Ok(pair.into_pair())
}

/// [`device`], or `None` when the caller may skip: a failure is logged without
/// `ORNIS_REQUIRE_GPU` and panics with it.
#[must_use]
pub fn for_tests_or_skip(
    wanted: wgpu::Features,
    limits: wgpu::Limits,
) -> Option<(wgpu::Device, wgpu::Queue)> {
    skip_or_panic(device(wanted, limits), gpu_required(), "wgpu device")
}

/// Keep a successful GPU request, skip a failed one, or panic when `required`.
///
/// The pure policy behind every skip in this module: tests can inject a
/// failure to pin both branches without a GPU.
///
/// # Panics
///
/// Panics when `required` is set and `result` is an error, so CI cannot report
/// a GPU test as passing without executing it.
// qual:allow(complexity, error_handling) reason: "test-only policy: a required GPU must fail loudly with the original error when no adapter/device exists, never skip"
pub fn skip_or_panic<T>(result: Result<T, String>, required: bool, what: &str) -> Option<T> {
    match result {
        Ok(value) => Some(value),
        Err(error) if required => {
            panic!("ORNIS_REQUIRE_GPU is set but no {what}: {error}")
        }
        Err(error) => {
            eprintln!("SKIPPED (no {what}): {error} — GPU gate skipped");
            None
        }
    }
}

fn create_context() -> Result<GpuContext, String> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: crate::context::backends(),
        flags: wgpu::InstanceFlags::empty(),
        backend_options: wgpu::BackendOptions::default(),
        memory_budget_thresholds: wgpu::MemoryBudgetThresholds::default(),
        display: None,
    });
    // HighPerformance matches `WgpuContext`'s production policy. The old
    // render harness used the default (low-power) preference; the choice is
    // deliberate and recorded in the PR (#154 review).
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        ..Default::default()
    }))
    .map_err(|error| error.to_string())?;
    let info = adapter.get_info();
    eprintln!("GPU test adapter: {} ({:?})", info.name, info.backend);
    Ok(GpuContext { instance, adapter })
}

fn create_device(
    context: &GpuContext,
    wanted: wgpu::Features,
    limits: wgpu::Limits,
) -> Result<DevicePair, String> {
    let (device, queue) =
        pollster::block_on(context.adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("ornis wgpu test device"),
            required_features: wanted & context.adapter.features(),
            required_limits: limits,
            ..Default::default()
        }))
        .map_err(|error| error.to_string())?;
    Ok(DevicePair { device, queue })
}

/// Per-key count of `create_device` calls, so a test can prove that repeated
/// requests reuse the cache instead of creating devices.
#[cfg(test)]
static CREATIONS: Mutex<Vec<(DeviceKey, usize)>> = Mutex::new(Vec::new());

#[cfg(test)]
fn record_creation(key: &DeviceKey) {
    let mut creations = CREATIONS.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((_, count)) = creations.iter_mut().find(|(cached, _)| cached == key) {
        *count += 1;
    } else {
        creations.push((key.clone(), 1));
    }
}

#[cfg(test)]
fn creations(key: &DeviceKey) -> usize {
    let creations = CREATIONS.lock().unwrap_or_else(PoisonError::into_inner);
    creations
        .iter()
        .find(|(cached, _)| cached == key)
        .map_or(0, |(_, count)| *count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_adapter_skips_without_the_requirement() {
        let skipped = skip_or_panic::<()>(Err("no adapter".to_owned()), false, "wgpu adapter");
        assert!(skipped.is_none());
    }

    #[test]
    #[should_panic(expected = "ORNIS_REQUIRE_GPU is set but no wgpu adapter")]
    fn a_missing_adapter_panics_when_required() {
        let _ = skip_or_panic::<()>(Err("no adapter".to_owned()), true, "wgpu adapter");
    }

    #[test]
    fn gpu_context_is_shared_by_every_test() {
        if let Err(error) = context() {
            assert!(
                !gpu_required(),
                "ORNIS_REQUIRE_GPU is set but no wgpu adapter: {error}"
            );
            return; // no adapter on this host
        }
        let first = context().expect("a cached context cannot fail the second time");
        let second = context().expect("a cached context cannot fail the third time");
        assert!(
            std::ptr::eq(first, second),
            "every GPU test must share one instance/adapter"
        );
    }

    #[test]
    fn repeated_device_requests_reuse_the_cached_device() {
        let limits = wgpu::Limits::downlevel_defaults();
        let key = DeviceKey {
            features: wgpu::Features::empty(),
            limits: limits.clone(),
        };
        if let Err(error) = device(wgpu::Features::empty(), limits.clone()) {
            assert!(
                !gpu_required(),
                "ORNIS_REQUIRE_GPU is set but no wgpu device: {error}"
            );
            return; // no device on this host
        }
        assert_eq!(creations(&key), 1, "the first request creates one device");
        let _ = device(wgpu::Features::empty(), limits.clone());
        let _ = device(wgpu::Features::empty(), limits);
        assert_eq!(creations(&key), 1, "later requests reuse the cached device");
    }
}
