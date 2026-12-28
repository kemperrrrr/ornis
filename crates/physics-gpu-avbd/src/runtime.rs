//! Shared wgpu dispatch error, synchronous readback helpers, and body-state
//! POD layout used by the GPU physics solvers.

use glam::Vec3;
use ornis_macros::WgslStruct;

use crate::avbd_scene::GpuContactSceneError;
use crate::types::{AvbdBodyMut, AvbdBodyRef};

/// Byte stride of one [`GpuBodyState`] record in device buffers.
pub const GPU_BODY_STRIDE: u64 = std::mem::size_of::<GpuBodyState>() as u64;

/// Failure returned when a GPU solver dispatch or readback cannot complete.
#[derive(Debug, Clone, thiserror::Error)]
pub enum GpuDispatchError {
    /// The `map_async` callback reported a device mapping failure.
    #[error("GPU buffer mapping failed")]
    MapFailed(#[from] wgpu::BufferAsyncError),
    /// The buffer mapped but no view could be taken for the slice.
    #[error("GPU mapped range unavailable")]
    RangeUnavailable(#[from] wgpu::MapRangeError),
    /// The mapping callback never fired (lost sender — never in practice).
    #[error("GPU mapping callback lost before it fired")]
    CallbackLost,
    /// Packed contact data does not fit the allocated scene buffer.
    #[error("packed scene has {words} words but the buffer holds {capacity_words} words")]
    SceneTooLarge {
        /// Required scene size in `f32` words.
        words: usize,
        /// Allocated scene capacity in `f32` words.
        capacity_words: usize,
    },
    /// Host-rows-only iteration was requested with device-scene pair ranges.
    #[error("host-rows-only iteration requires every pair_count to be zero")]
    SceneRequired,
    /// Packed contact data cannot cross the device ABI.
    #[error(transparent)]
    SceneLayout(#[from] GpuContactSceneError),
    /// The device does not expose enough storage buffers for the multi-row kernel.
    #[error(
        "multi-row AVBD requires {required} storage buffers per shader stage but the device exposes {actual}; request a device limit with max_storage_buffers_per_shader_stage >= {required}"
    )]
    StorageBufferLimit {
        /// Required storage-buffer count.
        required: u32,
        /// Device limit.
        actual: u32,
    },
    /// A dispatch exceeds the device's one-dimensional workgroup limit.
    #[error("GPU dispatch requires {required} workgroups, device exposes {actual}")]
    WorkgroupLimit {
        /// Required workgroup count.
        required: u32,
        /// Device limit.
        actual: u32,
    },
    /// The device rejected a synchronous queue poll.
    #[error("GPU device poll failed: {0}")]
    PollFailed(String),
    /// An input exceeds a declared solver or device capacity.
    #[error("{resource} requires {needed}, capacity is {capacity}")]
    CapacityExceeded {
        /// Buffer or roster being measured.
        resource: &'static str,
        /// Requested size.
        needed: u64,
        /// Available size.
        capacity: u64,
    },
    /// A per-slot stride is not a multiple of the device's storage-buffer
    /// offset alignment, so binding the slot at `slot * stride` would be
    /// invalid.
    #[error(
        "{slot} slot stride {stride} is not a multiple of the storage-buffer offset alignment {alignment}"
    )]
    SlotAlignment {
        /// Slot buffer being bound (`systems` or `rows`).
        slot: &'static str,
        /// Per-slot stride in bytes.
        stride: u64,
        /// Device `min_storage_buffer_offset_alignment` in bytes.
        alignment: u64,
    },
    /// A scene-enabled system carries residual data instead of body velocities.
    #[error("scene-enabled systems require body-state velocities in the state slot")]
    StateKindMismatch,
    /// A staged sweep names a different scene snapshot than the uploaded one.
    #[error("staged scene snapshot does not match the uploaded scene")]
    SceneSnapshotMismatch,
    /// The staged scene lock was poisoned by a previous failure.
    #[error("staged scene state is unavailable after a poisoned lock")]
    SceneStatePoisoned,
    /// A system record carries a `dof_kind` the kernel does not define.
    #[error("body {body} has unknown dof_kind {kind}")]
    UnknownDofKind {
        /// Vertex whose record is malformed.
        body: usize,
        /// The unknown kind value.
        kind: f32,
    },
    /// A particle stages rows the M0 kernel does not solve yet.
    #[error("particle {body} stages {row} = {value}, which M0 does not support")]
    UnsupportedParticleRow {
        /// Vertex whose record carries the row.
        body: usize,
        /// Name of the unsupported field.
        row: &'static str,
        /// Staged value.
        value: f32,
    },
}

/// Wait for submitted device work without discarding backend polling errors.
pub fn wait_for_device(device: &wgpu::Device) -> Result<(), GpuDispatchError> {
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .map(|_| ())
        .map_err(|error| GpuDispatchError::PollFailed(error.to_string()))
}

/// Block until a `map_async(Read)` callback fires and return its outcome.
pub fn await_map(device: &wgpu::Device, slice: &wgpu::BufferSlice) -> Result<(), GpuDispatchError> {
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |r| {
        let _ = tx.send(r);
    });
    wait_for_device(device)?;
    match rx.recv() {
        Ok(outcome) => outcome.map_err(GpuDispatchError::from),
        Err(_) => Err(GpuDispatchError::CallbackLost),
    }
}

/// GPU copy of the solver-relevant body state: linear + angular velocity.
///
/// The explicit `_pad_*` fields mirror WGSL's 16-byte `vec3<f32>` alignment;
/// the WGSL struct declaration is generated from this layout.
#[repr(C, align(16))]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, WgslStruct)]
pub struct GpuBodyState {
    /// Linear velocity.
    pub velocity: [f32; 3],
    _pad_v: f32,
    /// Angular velocity.
    pub angular: [f32; 3],
    _pad_w: f32,
}

impl GpuBodyState {
    /// Pack a body's linear and angular velocities into device layout.
    pub fn from_body<B: AvbdBodyRef>(b: &B) -> Self {
        Self {
            velocity: b.linear_velocity().to_array(),
            angular: b.angular_velocity().to_array(),
            _pad_v: 0.0,
            _pad_w: 0.0,
        }
    }

    /// Pack a 6-vector `(linear, angular)` residual into body-state layout
    /// (the rung-2 base residual / solved delta). Pure (no device).
    pub fn from_residual(v: [f32; 6]) -> Self {
        Self {
            velocity: [v[0], v[1], v[2]],
            angular: [v[3], v[4], v[5]],
            _pad_v: 0.0,
            _pad_w: 0.0,
        }
    }

    /// Unpack body-state layout back into a 6-vector `(linear, angular)`.
    /// Pure (no device).
    pub fn to_residual(&self) -> [f32; 6] {
        [
            self.velocity[0],
            self.velocity[1],
            self.velocity[2],
            self.angular[0],
            self.angular[1],
            self.angular[2],
        ]
    }

    /// Write downloaded velocities back into a body.
    pub fn write_to_body<B: AvbdBodyMut>(&self, b: &mut B) {
        b.set_linear_velocity(Vec3::from_array(self.velocity));
        b.set_angular_velocity(Vec3::from_array(self.angular));
    }
}
