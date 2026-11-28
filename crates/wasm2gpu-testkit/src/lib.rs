//! Shared E2E harness for the wasm2gpu lifts: build the guest wasm,
//! bootstrap a wgpu device, plumb buffers, and pin the lowered kernels.
//!
//! The kit was split out of `wasm2gpu-shader`'s test tree so `render`'s
//! A/B tests (`cull_prod`, `fog_vs`) can share it through a layer-legal
//! edge: the kit lives in `foundation`, `render` (domain) may depend on
//! it, and the `foundation` tests keep their harness without reaching
//! upward into `render`.
//!
//! Building the guest deliberately calls Cargo for the shader package rather
//! than adding a Cargo dependency (which would cycle through its dev-dependency
//! on this kit); that nested build honors `CARGO_TARGET_DIR` and uses `--locked`.
#![warn(missing_docs)]

use std::path::{Path, PathBuf};
use std::process::Command;

/// The guest's import module and entry symbols — re-exported so
/// downstream tests need only this crate for symbol lookups.
pub use ornis_gpu_abi::symbols;

pub mod compute_lift;
pub mod cull;

/// Isolated target subtree for the nested guest build.
const GUEST_TARGET_SUBDIR: &str = "wasm2gpu-e2e";

/// Serializes nested Cargo invocations.
///
/// Integration tests run in parallel and each calls [`compile_wasm`]. Two
/// concurrent builds share the guest target directory, and the window between
/// a finished build and reading its artifact is not atomic: one test can read
/// while the other Cargo has the artifact checked out for a rebuild. The lock
/// also covers the read, so a test never observes that window.
static GUEST_BUILD: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Add the nested-build suffix once, even when the caller's target directory
/// already points at the guest subtree.
fn guest_target_dir(target_root: &Path) -> PathBuf {
    if target_root.file_name() == Some(std::ffi::OsStr::new(GUEST_TARGET_SUBDIR)) {
        target_root.to_path_buf()
    } else {
        target_root.join(GUEST_TARGET_SUBDIR)
    }
}

/// Build the guest crate (`ornis-wasm2gpu-shader`) for
/// `wasm32-unknown-unknown` — release, size-optimized, no unwind — and
/// return the `.wasm` bytes. This is a nested Cargo invocation rather than a
/// package dependency to keep the shader's dev-dependency on this kit acyclic;
/// it passes `--locked` and uses the outer `CARGO_TARGET_DIR` when present.
// qual:allow(complexity, error_handling) reason: "A failed guest build fails the integration test."
pub fn compile_wasm() -> Vec<u8> {
    let _build = GUEST_BUILD
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let workspace = manifest
        .parent()
        .and_then(|path| path.parent())
        .expect("workspace");
    let target_root = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| workspace.join("target"));
    let target_root = if target_root.is_absolute() {
        target_root
    } else {
        workspace.join(target_root)
    };
    let target_dir = guest_target_dir(&target_root);
    let mut cmd = Command::new(cargo);
    // A nested wasm32 build under `cargo llvm-cov` inherits the instrumentation
    // and fails on the missing `profiler_builtins`; `ornis-gpu-abi`'s shared
    // scrub removes the wrapper and the flags. The optimisation level this
    // build wants is appended to what survives.
    let mut rustflags = ornis_gpu_abi::coverage::scrub(&mut cmd);
    if !rustflags.is_empty() {
        rustflags.push(' ');
    }
    rustflags.push_str("-C opt-level=z -C codegen-units=1 -C panic=abort");
    cmd.current_dir(workspace)
        .args([
            "build",
            "-p",
            "ornis-wasm2gpu-shader",
            "--release",
            "--target",
            "wasm32-unknown-unknown",
            "--locked",
            "--target-dir",
        ])
        .arg(&target_dir)
        .env("RUSTFLAGS", &rustflags);
    let built = cmd.output().expect("spawn cargo");
    if !built.status.success() {
        panic!(
            "wasm32 build failed\n{}",
            String::from_utf8_lossy(&built.stderr)
        );
    }
    let path = target_dir.join("wasm32-unknown-unknown/release/ornis_wasm2gpu_shader.wasm");
    std::fs::read(&path).unwrap_or_else(|err| panic!("read {path:?}: {err}"))
}

/// The (device, queue) pair of the preferred adapter, or `None` on
/// hosts where no adapter answers (tests skip unless the CI gate forces
/// an adapter via `ORNIS_REQUIRE_GPU`).
pub fn device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::all(),
        flags: wgpu::InstanceFlags::empty(),
        memory_budget_thresholds: Default::default(),
        backend_options: Default::default(),
        display: None,
    });
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        force_fallback_adapter: false,
        compatible_surface: None,
        apply_limit_buckets: false,
    }))
    .ok()?;
    pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("wasm2gpu e2e"),
        required_features: wgpu::Features::empty(),
        required_limits: wgpu::Limits::downlevel_defaults(),
        experimental_features: wgpu::ExperimentalFeatures::disabled(),
        memory_hints: wgpu::MemoryHints::Performance,
        trace: wgpu::Trace::Off,
    }))
    .ok()
}

/// A buffer with exactly `usage` and no mapping at creation.
pub fn gpu_buffer(
    device: &wgpu::Device,
    label: &str,
    size: u64,
    usage: wgpu::BufferUsages,
) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size,
        usage,
        mapped_at_creation: false,
    })
}

/// A storage buffer that passes can write and copies can read back.
pub fn storage_buffer(device: &wgpu::Device, label: &str, size: u64) -> wgpu::Buffer {
    gpu_buffer(
        device,
        label,
        size,
        wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC,
    )
}

/// Record one compute pass that binds group zero and dispatches `workgroups`.
pub fn record_compute_pass(
    encoder: &mut wgpu::CommandEncoder,
    pipeline: &wgpu::ComputePipeline,
    bind_group: &wgpu::BindGroup,
    workgroups: [u32; 3],
) {
    let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
        label: None,
        timestamp_writes: None,
    });
    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, bind_group, &[]);
    pass.dispatch_workgroups(workgroups[0], workgroups[1], workgroups[2]);
}

/// One bind-group entry for `buffer` at `binding`.
pub fn entry(binding: u32, buffer: &wgpu::Buffer) -> wgpu::BindGroupEntry<'_> {
    wgpu::BindGroupEntry {
        binding,
        resource: buffer.as_entire_binding(),
    }
}

/// Map a buffer for reading and return its bytes (staging copy, unmap).
// qual:allow(complexity, error_handling) reason: "A failed GPU map invalidates the test readback."
pub fn map_bytes(device: &wgpu::Device, buffer: &wgpu::Buffer) -> Vec<u8> {
    let slice = buffer.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = tx.send(result);
    });
    let _ = device.poll(wgpu::PollType::Wait {
        submission_index: None,
        timeout: None,
    });
    rx.recv().expect("map callback").expect("map buffer");
    let bytes = slice.get_mapped_range().expect("mapped range").to_vec();
    buffer.unmap();
    bytes
}

/// Pack a little-endian `u32` at `offset`.
pub fn put_u32(bytes: &mut [u8], offset: u32, value: u32) {
    let start = offset as usize;
    bytes[start..start + 4].copy_from_slice(&value.to_le_bytes());
}

/// Pack a little-endian `f32` at `offset`.
pub fn put_f32(bytes: &mut [u8], offset: u32, value: f32) {
    put_u32(bytes, offset, value.to_bits());
}

#[cfg(test)]
mod tests {
    use super::{GUEST_TARGET_SUBDIR, guest_target_dir};

    #[test]
    fn nested_guest_target_directory_is_not_duplicated() {
        let root = std::path::Path::new("target");
        let guest = root.join(GUEST_TARGET_SUBDIR);
        assert_eq!(guest_target_dir(root), guest);
        assert_eq!(guest_target_dir(&guest), guest);
    }
}
