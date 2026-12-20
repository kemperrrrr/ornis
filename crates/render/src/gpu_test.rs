//! Shared GPU-test context: one cached `wgpu::Instance`/`wgpu::Adapter` per
//! process and a global lock serializing every `wgpu::Device` creation.
//!
//! Parallel tests that each created their own instance and device race the
//! Vulkan loader's global logical-device list on lavapipe (issue #143: a
//! SIGSEGV in `vkGetDeviceProcAddr` inside `vkCreateDevice`, about one run in
//! ten). One instance, one adapter and one cached device per successful
//! request remove both sides of that race: the whole device acquisition
//! (cache lookup and `vkCreateDevice`) runs under `DEVICE_LOCK`, and no
//! device is torn down while the test binary runs because the caches are
//! process-lifetime `OnceLock`s. A `wgpu::Device` is a cloneable handle, so
//! dropping a test's copy never destroys the underlying device. A failed
//! request is not cached: the next caller retries it.
//!
//! `WGPU_BACKEND` is honoured through [`wgpu::Backends::from_env`] (falling
//! back to all backends when it is unset or names none), so a Vulkan request
//! actually reaches lavapipe / MoltenVK instead of being masked by a
//! hard-coded all-backends instance.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock, PoisonError};

/// The process-wide instance and adapter every GPU-gated test shares.
pub(crate) struct GpuContext {
    /// Keeps the Vulkan instance alive for as long as the adapter; never
    /// read directly (`wgpu::Adapter` is derived from it).
    _instance: wgpu::Instance,
    adapter: wgpu::Adapter,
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

/// Cache key: a device request is fully described by the feature set it
/// wants and whether it raises the storage-binding limit.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct DeviceKey {
    features: wgpu::Features,
    raise_storage_limit: bool,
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
pub(crate) fn context() -> Result<&'static GpuContext, &'static str> {
    CONTEXT
        .get_or_init(create_context)
        .as_ref()
        .map_err(|error| error.as_str())
}

/// The shared adapter (the instance stays alive behind it).
///
/// Integration-test and bench binaries reach this through the `test-util`
/// feature; the in-crate tests through `cfg(test)`. `WGPU_BACKEND` selects
/// the instance backends (see the module docs).
pub fn adapter() -> Result<&'static wgpu::Adapter, String> {
    context()
        .map(|context| &context.adapter)
        .map_err(str::to_owned)
}

/// A cached device for `wanted` features (intersected with the adapter's)
/// and the requested limits, or the request error.
///
/// The whole acquisition runs under `DEVICE_LOCK`: a successful device is
/// cached and every later request clones the same handle, while a failed
/// request is returned and retried by the next caller. The device is never
/// dropped during the run, so creation cannot race a teardown.
///
/// Integration-test and bench binaries reach this through the `test-util`
/// feature, exactly like [`adapter`].
pub fn device(
    wanted: wgpu::Features,
    raise_storage_limit: bool,
) -> Result<(wgpu::Device, wgpu::Queue), String> {
    let key = DeviceKey {
        features: wanted,
        raise_storage_limit,
    };
    let _guard = DEVICE_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let cache = DEVICES.get_or_init(|| Mutex::new(HashMap::new()));
    let mut cache = cache.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(pair) = cache.get(&key) {
        return Ok(pair.clone().into_pair());
    }
    #[cfg(test)]
    record_creation(key);
    let context = context().map_err(str::to_owned)?;
    let pair = create_device(context, wanted, raise_storage_limit)?;
    cache.insert(key, pair.clone());
    Ok(pair.into_pair())
}

fn create_context() -> Result<GpuContext, String> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: backends(),
        flags: wgpu::InstanceFlags::empty(),
        backend_options: wgpu::BackendOptions::default(),
        memory_budget_thresholds: wgpu::MemoryBudgetThresholds::default(),
        display: None,
    });
    let adapter =
        pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
            .map_err(|error| error.to_string())?;
    Ok(GpuContext {
        _instance: instance,
        adapter,
    })
}

fn create_device(
    context: &GpuContext,
    wanted: wgpu::Features,
    raise_storage_limit: bool,
) -> Result<DevicePair, String> {
    let limits = if raise_storage_limit {
        wgpu::Limits {
            max_storage_buffer_binding_size: context
                .adapter
                .limits()
                .max_storage_buffer_binding_size,
            ..wgpu::Limits::default()
        }
    } else {
        wgpu::Limits::default()
    };
    let (device, queue) =
        pollster::block_on(context.adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("ornis render shared test device"),
            required_features: wanted & context.adapter.features(),
            required_limits: limits,
            ..Default::default()
        }))
        .map_err(|error| error.to_string())?;
    Ok(DevicePair { device, queue })
}

fn backends() -> wgpu::Backends {
    backends_or_all(wgpu::Backends::from_env())
}

/// `WGPU_BACKEND` when it names at least one backend, all backends otherwise
/// (unset, empty, or only unknown names keep the pre-#143 behaviour).
fn backends_or_all(from_env: Option<wgpu::Backends>) -> wgpu::Backends {
    from_env
        .filter(|backends| !backends.is_empty())
        .unwrap_or(wgpu::Backends::all())
}

/// Per-key count of `create_device` calls, so a test can prove that repeated
/// requests reuse the cache instead of creating devices.
#[cfg(test)]
static CREATIONS: Mutex<Vec<(DeviceKey, usize)>> = Mutex::new(Vec::new());

#[cfg(test)]
fn record_creation(key: DeviceKey) {
    let mut creations = CREATIONS.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((_, count)) = creations.iter_mut().find(|(cached, _)| *cached == key) {
        *count += 1;
    } else {
        creations.push((key, 1));
    }
}

#[cfg(test)]
fn creations(key: DeviceKey) -> usize {
    let creations = CREATIONS.lock().unwrap_or_else(PoisonError::into_inner);
    creations
        .iter()
        .find(|(cached, _)| *cached == key)
        .map_or(0, |(_, count)| *count)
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

    #[test]
    fn gpu_context_is_shared_by_every_test() {
        if let Err(error) = context() {
            assert!(
                !crate::gpu_required(),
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
        let wanted = wgpu::Features::empty();
        let key = DeviceKey {
            features: wanted,
            raise_storage_limit: false,
        };
        if let Err(error) = device(wanted, false) {
            assert!(
                !crate::gpu_required(),
                "ORNIS_REQUIRE_GPU is set but no wgpu device: {error}"
            );
            return; // no device on this host
        }
        assert_eq!(creations(key), 1, "the first request creates one device");
        let _ = device(wanted, false);
        let _ = device(wanted, false);
        assert_eq!(creations(key), 1, "later requests reuse the cached device");
    }
}
