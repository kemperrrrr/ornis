//! GPU sequential-impulse accelerator for wide contact batches (G7) — `gpu` feature only.
//!
//! Offloads single-point contact constraint solving to the GPU through wgpu
//! compute shaders. Each workgroup (4 invocations) processes one wide batch
//! of up to 4 single-point contacts — the same batching strategy as the CPU
//! SIMD-wide path (`WideBatch`), but running on the GPU.
//!
//! # Rust-authored shader (no hand-written WGSL)
//!
//! Following the engine-wide CPU↔GPU idea (IDEAS.md #4), the compute shader
//! is written in Rust and translated to WGSL at compile time:
//!
//! - `GpuBodyState` / `GpuBatch` carry `#[derive(WgslStruct)]`: the WGSL
//!   struct declarations are generated from the Rust field lists, and the
//!   derive emits compile-time `offset_of!`/`size_of` assertions that the
//!   `repr(C)` layout matches WGSL alignment rules (vec3 fields must be
//!   padded explicitly — WGSL aligns `vec3<f32>` to 16 bytes). The Rust
//!   structs are the single source of truth for the buffer layout.
//! - `contact_solver` is authored in `crates/gpu-si` and translated to WGSL
//!   through LLVM IR; the artifact is checked in and loaded with
//!   `include_str!`. The kernel reads those records word by word, so the
//!   word offsets in `ornis_gpu_si::layout` are pinned against
//!   `offset_of!` by `lane_offsets_match_the_rust_record`.
//!
//! The artifact is validated by naga in tests (no device required) and
//! executed against a software adapter (`gpu_solver_*` tests).
//!
//! # Hybrid model
//!
//! Multi-point (block-LCP) manifolds stay on the CPU island path. Single-point
//! contacts are packed into waves: a wave holds pairwise-disjoint contacts, so
//! one dispatch runs it without two workgroups writing the same body, and the
//! waves are dispatched in order — a deterministic block Gauss-Seidel sweep.
//! The device pass is still NOT bit-identical to the CPU solver (different
//! iteration order and float evaluation). It is off by default and intended
//! for visual-scale scenes where the Strong-Confluence CPU path is adequate
//! for deterministic simulation and the GPU accelerates the visual bulk.
//!
//! # Bulk dispatch (v2)
//!
//! `solve_waves` records every pass of a params chunk as back-to-back compute
//! passes in ONE command encoder (per-pass params via dynamic uniform offsets)
//! instead of one submit + blocking wait per iteration; a schedule larger than
//! the params table continues in the next chunk rather than dropping passes.
//! Passes on a single queue keep dispatch-boundary memory visibility, and the
//! waves of one iteration run in order, so the sweep is a block Gauss-Seidel
//! one. The shader row calls
//! the shared `ornis_gpu_si::row` kernels (normal + friction clamp) translated
//! `helpers(...)` — one source of truth with the CPU wide/scalar paths;
//! anisotropic and rolling coefficients stay CPU-only.
//!
//! A true AVBD port (affine bodies, per-body Hessian assembly + LDL in the
//! shader) lands rung by rung: rung 1 assembles the lumped inertial
//! Hessian diagonal and solves the diagonal LDL system per body in
//! `avbd_stub_kernel` (helpers stitched via `helpers(...)`); rung 2
//! (`avbd_row_kernel` in `avbd.rs`) stamps one contact row per body and
//! solves the dense 6x6 LDL with a breakdown flag on the device through
//! `WgpuAvbdSolver`. Engine-step integration (host discovery staging rows
//! discovery staging rows
//! into the device solve) stays rung-3 work: stepping a
//! [`crate::avbd::AvbdEngine`] still falls back to the CPU. Both kernels are
//! translated from Rust (`crates/gpu-avbd`, `crates/gpu-si`) through LLVM IR,
//! and their fixed-size scratch, nested loops and `u32` index arithmetic are
//! what the translator's subset has to cover — pinned by
//! `llvm2gpu/tests/llvm_e2e.rs` and by the device parity gates here.

mod aba;
mod avbd;
mod avbd_coloring;
mod avbd_deform;
mod avbd_dual;
mod avbd_joint;
mod avbd_scene;
mod si_batches;

pub use aba::{
    ABA_CHAIN_ENTRY, GpuAbaChain, GpuDriveBone, GpuDriveTick, GpuPoseBinding, GpuPoseInput,
    REQUIRED_STORAGE_BUFFERS, WgpuAbaSolver, aba_chain_wgsl,
};
// The pose record layout of `pose_buffer`: the IK pass's `IkRagdollJoint`
// contract, re-exported so a consumer can read the buffer without depending on
// the shader crate.
pub(crate) use avbd::GPU_BOOL_THRESHOLD;
pub use avbd::{
    AVBD_MULTI_ENTRY, AVBD_ROW_ENTRY, AVBD_SCENE_DUAL_ENTRY, AVBD_STUB_ENTRY,
    GPU_AVBD_MULTI_SYSTEM_STRIDE, GPU_AVBD_ROW_STRIDE, GPU_AVBD_SYSTEM_STRIDE, GpuAvbdColorInput,
    GpuAvbdDispatch, GpuAvbdMass, GpuAvbdMultiSystem, GpuAvbdPose, GpuAvbdRow, GpuAvbdSceneId,
    GpuAvbdSceneInput, GpuAvbdStagedInput, GpuAvbdStub, GpuAvbdSystem, GpuStepProfile,
    GpuSweepProfile, MULTI_REQUIRED_STORAGE_BUFFERS, WgpuAvbdMultiSolver, WgpuAvbdSolver,
    avbd_diag_solve_cpu, avbd_inertial_hessian_diag, avbd_ldl_6x6_cpu, avbd_multi_wgsl,
    avbd_row_wgsl, avbd_scene_dual_wgsl, avbd_stage_contact_solve, avbd_stage_multi_solve,
    avbd_stamp_angular_row_cpu, avbd_stamp_row_cpu, avbd_stub_wgsl,
};
pub use avbd_coloring::{GpuAvbdColoring, GpuAvbdEdge};
pub use avbd_deform::{
    AvbdDeformReference, AvbdDeformScene, avbd_deform_reference_dual, avbd_deform_reference_sweep,
};
pub use avbd_dual::{
    AVBD_DUAL_ENTRY, GPU_AVBD_DUAL_STRIDE, GpuAvbdDual, GpuAvbdDualUpdate, WgpuAvbdDualSolver,
    avbd_dual_update_scalar, avbd_dual_wgsl,
};
pub use avbd_joint::{GpuJoint, GpuJointKind};
pub(crate) use avbd_joint::{JOINT_A, JOINT_B, JOINT_WORDS};
pub(crate) use avbd_scene::{ELEMENT_WORDS, PAIR_A, PAIR_B, PAIR_WORDS};
pub use avbd_scene::{
    GpuContactPair, GpuContactPoint, GpuContactScene, GpuContactSceneError, GpuContactSide,
    GpuElement, GpuPairSides,
};
pub use ornis_gpu_avbd::aba::{POSE_R, POSE_T, POSE_W, POSE_WORDS};
pub use si_batches::{
    GpuBatch, LaneInput, SI_CONTACT_ENTRY, contact_solver_wgsl, pack_single_point_batches,
    write_back_acc,
};

use glam::Vec3;
use ornis_macros::WgslStruct;
use std::sync::Arc;

use crate::body::RigidBody;
use bytemuck::Zeroable;

// ---------------------------------------------------------------------------
// Buffer strides (verified against the WGSL layout by WgslStruct)
// ---------------------------------------------------------------------------

/// Number of bytes per GPU body state. The value and the per-field offsets
/// are checked against the generated WGSL layout at compile time.
pub const GPU_BODY_STRIDE: u64 = std::mem::size_of::<GpuBodyState>() as u64;

/// Number of bytes per GPU batch (see `GpuBatch`; same compile-time check).
pub const GPU_BATCH_STRIDE: u64 = std::mem::size_of::<GpuBatch>() as u64;

/// Passes per params chunk: the uniform table holds this many `(iter, total,
/// rest, batch_base)` entries, and a solve that needs more splits its
/// iteration-major pass list into chunks, one upload + submit + blocking wait
/// each. A wave schedule costs `iterations × waves` passes (waves grow with
/// the contacts sharing one body), so this is a buffer-size bound, never a
/// reason to drop passes.
const PARAMS_CAP: u64 = 1024;
/// Minimum power-of-two body/batch capacity for SI GPU buffers.
const MIN_BUFFER_CAP: usize = 64;
/// Bytes reserved for a single uniform params entry (`vec4`).
const UNIFORM_ENTRY_BYTES: u64 = 16;

/// One wave of contact batches: batches `first_batch..first_batch + count`
/// are pairwise disjoint over bodies, so one dispatch can solve them without
/// two workgroups writing the same body state. Waves are dispatched in order,
/// which makes the sweep a deterministic block Gauss-Seidel pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SolveWave {
    /// Index of the wave's first batch in the packed batch buffer.
    pub first_batch: u32,
    /// Batches in the wave (one workgroup each).
    pub count: u32,
}

/// Packed GPU contact work: wave-major batches plus the contact each lane
/// solved.
#[derive(Clone, Default)]
pub struct PackedBatches {
    /// Batches in dispatch order (wave-major).
    pub batches: Vec<GpuBatch>,
    /// Wave table indexing `batches`.
    pub waves: Vec<SolveWave>,
    /// Manifold-state index of every lane in `batches`, in batch/lane order:
    /// the k-th entry is the contact solved by the k-th lane of the flattened
    /// batch list. `write_back_acc` walks it to put the solved impulses back
    /// on the right states (the wave-major batch order is not contact order).
    pub order: Vec<usize>,
}

/// Per-pass solver params `(iter, total, allow_rest, 0)` for a bulk
/// dispatch: pass `k` reads entry `k`, so the shader sees the same
/// per-iteration values as the old one-dispatch-per-iteration loop.
/// Pure (no device) so unit tests pin the layout.
pub fn solve_params(iterations: u32, gate: crate::flags::RestitutionGate) -> Vec<[u32; 4]> {
    (0..iterations)
        .map(|k| [k, iterations, u32::from(gate.is_enabled()), 0])
        .collect()
}

/// Per-pass solver params for a wave schedule: pass `(k, w)` is iteration `k`
/// of wave `w` and carries the wave's first batch in the fourth word, which
/// the kernel adds to its batch index. Iteration-major, so the passes run as
/// `w0 w1 … w0 w1 …` (one GS sweep per iteration).
/// Pure (no device) so unit tests pin the layout.
pub fn solve_params_waves(
    iterations: u32,
    waves: &[SolveWave],
    gate: crate::flags::RestitutionGate,
) -> Vec<[u32; 4]> {
    let mut params = Vec::with_capacity(iterations as usize * waves.len());
    for k in 0..iterations {
        for wave in waves {
            params.push([
                k,
                iterations,
                u32::from(gate.is_enabled()),
                wave.first_batch,
            ]);
        }
    }
    params
}

/// Boolean-compat wrapper for [`solve_params`] (kept for tests).
pub fn solve_params_bool(iterations: u32, allow_restitution: bool) -> Vec<[u32; 4]> {
    solve_params(
        iterations,
        crate::flags::RestitutionGate::from(allow_restitution),
    )
}

// ---------------------------------------------------------------------------
// Dispatch hygiene: reported truncation + observed buffer mapping
// ---------------------------------------------------------------------------

/// How many inputs one staging upload kept vs dropped at the capacity bound.
///
/// Uploads stage the first `max` entries and zero the buffer tail; inputs
/// past the bound keep their previous values and are counted here instead
/// of vanishing silently. The staged bytes are identical to the old
/// `take(n)` path — only the counts are new.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DispatchReport {
    /// Entries staged into the GPU buffer.
    pub staged: usize,
    /// Inputs past the capacity bound (not staged, previous values kept).
    pub dropped: usize,
}

impl DispatchReport {
    fn split(len: usize, cap: usize) -> Self {
        let staged = len.min(cap);
        Self {
            staged,
            dropped: len.saturating_sub(staged),
        }
    }
}

/// Typed GPU dispatch failure: the device refused a buffer mapping the host
/// waits on. Returned by the `try_download_*` paths; the legacy infallible
/// wrappers keep the old panic-on-driver-failure behavior.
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
    SceneLayout(#[from] avbd_scene::GpuContactSceneError),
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
fn wait_for_device(device: &wgpu::Device) -> Result<(), GpuDispatchError> {
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .map(|_| ())
        .map_err(|error| GpuDispatchError::PollFailed(error.to_string()))
}

/// Block until a `map_async(Read)` callback fires and return its outcome.
///
/// The callback result travels through a channel: the `poll(Wait)` below
/// drives it and `recv` proves it fired, replacing the old fire-and-forget
/// `|_| {}` closure that dropped device errors silently. A device mapping
/// failure becomes [`GpuDispatchError::MapFailed`].
fn await_map(device: &wgpu::Device, slice: &wgpu::BufferSlice) -> Result<(), GpuDispatchError> {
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

// ---------------------------------------------------------------------------
// GPU body state (32 bytes; WGSL declaration generated by WgslStruct)
// ---------------------------------------------------------------------------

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
    fn from_body(b: &RigidBody) -> Self {
        Self {
            velocity: b.velocity.to_array(),
            angular: b.angular_velocity.to_array(),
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

    fn write_to_body(&self, b: &mut RigidBody) {
        b.velocity = Vec3::from_array(self.velocity);
        b.angular_velocity = Vec3::from_array(self.angular);
    }
}
// ---------------------------------------------------------------------------
// GPU sequential-impulse solver
// ---------------------------------------------------------------------------

/// GPU sequential-impulse solver for single-point manifold batches: the
/// same SI velocity iterations as the CPU wide path, run per wide batch.
///
/// Buffer lifecycle: `body_buf`, `batch_buf`, `uniform_buf` and
/// `readback_buf` are allocated once in [`new`](Self::new), sized by the
/// `max_bodies`/`max_batches` caps, and never recreated per dispatch —
/// uploads only `write_buffer` into them. (The `download_acc` staging
/// buffer is the one exception: a transient per-call `MAP_READ` buffer,
/// never bound, created and dropped inside the call.)
pub struct GpuSequentialImpulse {
    device: Arc<wgpu::Device>,
    queue: Arc<wgpu::Queue>,
    pipeline: wgpu::ComputePipeline,
    bind_group: wgpu::BindGroup,
    body_buf: wgpu::Buffer,     // read-write body state
    batch_buf: wgpu::Buffer,    // read-write batch data (acc accumulators)
    uniform_buf: wgpu::Buffer,  // params table: one (iter,total,rest,0) vec4 per pass
    readback_buf: wgpu::Buffer, // staging copy for body download
    max_bodies: usize,
    max_batches: usize,
    /// Byte stride between params-table entries (device uniform-offset
    /// alignment; entries are 16-byte vec4s padded up to it).
    param_stride: u64,
}

impl GpuSequentialImpulse {
    /// Create a new GPU solver attached to the given wgpu context.
    /// `max_bodies` and `max_batches` must be large enough for the scene.
    pub fn new(
        device: Arc<wgpu::Device>,
        queue: Arc<wgpu::Queue>,
        max_bodies: usize,
        max_batches: usize,
    ) -> Self {
        let source = contact_solver_wgsl();
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("physics_contact"),
            source: wgpu::ShaderSource::Wgsl(source.into()),
        });

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("physics_contact_bgl"),
            entries: &[
                // body_buf: read-write storage
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: false },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                // batch_buf: read-write storage (acc accumulators)
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: false },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                // uniform: params table (dynamic offset selects the pass entry)
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: true,
                        min_binding_size: wgpu::BufferSize::new(UNIFORM_ENTRY_BYTES),
                    },
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("physics_contact_layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });

        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("physics_contact_pipeline"),
            layout: Some(&pipeline_layout),
            module: &shader,
            entry_point: Some(SI_CONTACT_ENTRY),
            compilation_options: Default::default(),
            cache: None,
        });

        let body_size = max_bodies.next_power_of_two().max(MIN_BUFFER_CAP) as u64 * GPU_BODY_STRIDE;
        let batch_size =
            max_batches.next_power_of_two().max(MIN_BUFFER_CAP) as u64 * GPU_BATCH_STRIDE;

        let body_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("physics_body_state"),
            size: body_size,
            usage: wgpu::BufferUsages::STORAGE
                | wgpu::BufferUsages::COPY_SRC
                | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let batch_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("physics_contact_batches"),
            size: batch_size,
            usage: wgpu::BufferUsages::STORAGE
                | wgpu::BufferUsages::COPY_DST
                | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let align = device.limits().min_uniform_buffer_offset_alignment.max(1) as u64;
        let param_stride = UNIFORM_ENTRY_BYTES.next_multiple_of(align);
        let uniform_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("physics_contact_params"),
            size: PARAMS_CAP * param_stride,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let readback_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("physics_contact_readback"),
            size: body_size,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("physics_contact_bg"),
            layout: &bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: body_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: batch_buf.as_entire_binding(),
                },
                // Bind a single params-table entry, not the whole buffer: the
                // binding size is what the dynamic offset may slide within, so
                // an entire-buffer binding left zero headroom and any pass
                // offset > 0 overran the buffer (wgpu validation error).
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: &uniform_buf,
                        offset: 0,
                        size: wgpu::BufferSize::new(param_stride),
                    }),
                },
            ],
        });

        Self {
            device,
            queue,
            pipeline,
            bind_group,
            body_buf,
            batch_buf,
            uniform_buf,
            readback_buf,
            max_bodies,
            max_batches,
            param_stride,
        }
    }

    /// Upload body velocities to the GPU buffer.
    ///
    /// Stages the first `max_bodies` entries (zeroed tail — the same bytes
    /// as the old `take(n)` path) and reports kept vs dropped counts in
    /// [`DispatchReport`]. The engine path ignores the report (its caps are
    /// sized by construction); direct users should check `dropped`.
    pub fn upload_bodies(&self, bodies: &[RigidBody]) -> DispatchReport {
        let report = DispatchReport::split(bodies.len(), self.max_bodies);
        let mut data = vec![GpuBodyState::zeroed(); self.max_bodies];
        for (i, b) in bodies.iter().enumerate().take(report.staged) {
            data[i] = GpuBodyState::from_body(b);
        }
        self.queue
            .write_buffer(&self.body_buf, 0, bytemuck::cast_slice(&data));
        report
    }

    /// Download body velocities from the GPU buffer (blocking).
    ///
    /// Writes back the first `max_bodies` entries and reports kept vs
    /// dropped counts in [`DispatchReport`]. The `map_async` outcome is
    /// awaited through a channel (`await_map`) instead of a
    /// fire-and-forget closure.
    ///
    /// # Errors
    ///
    /// [`GpuDispatchError`] when the device mapping or the mapped-range
    /// view fails. The numeric path is unchanged on success.
    pub fn try_download_bodies(
        &self,
        bodies: &mut [RigidBody],
    ) -> Result<DispatchReport, GpuDispatchError> {
        let report = DispatchReport::split(bodies.len(), self.max_bodies);
        let copy_size = self.max_bodies as u64 * GPU_BODY_STRIDE;
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("physics_download"),
            });
        encoder.copy_buffer_to_buffer(&self.body_buf, 0, &self.readback_buf, 0, copy_size);
        self.queue.submit([encoder.finish()]);
        self.device
            .poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: None,
            })
            .ok();

        let slice = self.readback_buf.slice(..);
        await_map(&self.device, &slice)?;
        let mapped = slice.get_mapped_range()?;
        let states: &[GpuBodyState] = bytemuck::cast_slice(&mapped);
        for (i, b) in bodies.iter_mut().enumerate().take(report.staged) {
            states[i].write_to_body(b);
        }
        drop(mapped);
        self.readback_buf.unmap();
        Ok(report)
    }

    /// Download body velocities from the GPU buffer (blocking).
    ///
    /// Legacy wrapper over [`try_download_bodies`](Self::try_download_bodies):
    /// kept so the engine path needs no signature change. Panics on a
    /// device mapping failure — the same failure class the old code
    /// surfaced as a `get_mapped_range` panic (numeric path unchanged).
    pub fn download_bodies(&self, bodies: &mut [RigidBody]) {
        let _ = self.try_download_bodies(bodies);
    }

    /// Upload contact batches to the GPU buffer.
    ///
    /// Stages the first `max_batches` entries (zeroed tail — the same bytes
    /// as the old `take(n)` path) and reports kept vs dropped counts in
    /// [`DispatchReport`]; see [`upload_bodies`](Self::upload_bodies).
    pub fn upload_batches(&self, batches: &[GpuBatch]) -> DispatchReport {
        let report = DispatchReport::split(batches.len(), self.max_batches);
        let mut data = vec![GpuBatch::zeroed(); self.max_batches];
        for (i, b) in batches.iter().enumerate().take(report.staged) {
            data[i] = *b;
        }
        self.queue
            .write_buffer(&self.batch_buf, 0, bytemuck::cast_slice(&data));
        report
    }

    /// Download accumulated impulses back from the GPU batch buffer.
    ///
    /// Fallible path behind [`download_acc`](Self::download_acc): the
    /// `map_async` outcome is awaited through a channel (`await_map`)
    /// instead of a fire-and-forget closure.
    ///
    /// # Errors
    ///
    /// [`GpuDispatchError`] when the device mapping or the mapped-range
    /// view fails. The numeric path is unchanged on success.
    pub fn try_download_acc(
        &self,
        batches: &mut [GpuBatch],
    ) -> Result<DispatchReport, GpuDispatchError> {
        let report = DispatchReport::split(batches.len(), self.max_batches);
        let copy_size = self.max_batches as u64 * GPU_BATCH_STRIDE;
        // Transient per-call staging buffer (never bound): created and
        // dropped inside the call — pre-existing lifecycle, unchanged.
        let readback = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("physics_acc_readback"),
            size: copy_size,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("physics_acc_dl"),
            });
        encoder.copy_buffer_to_buffer(&self.batch_buf, 0, &readback, 0, copy_size);
        self.queue.submit([encoder.finish()]);
        self.device
            .poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: None,
            })
            .ok();
        let slice = readback.slice(..);
        await_map(&self.device, &slice)?;
        let mapped = slice.get_mapped_range()?;
        let raw: &[u8] = &mapped;
        let gpu_entries: &[GpuBatch] = bytemuck::cast_slice(raw);
        for (i, b) in batches.iter_mut().enumerate().take(report.staged) {
            b.acc = gpu_entries[i].acc;
            b.acc_f1 = gpu_entries[i].acc_f1;
            b.acc_f2 = gpu_entries[i].acc_f2;
        }
        drop(mapped);
        readback.unmap();
        Ok(report)
    }

    /// Download accumulated impulses back from the GPU batch buffer.
    ///
    /// Legacy wrapper over [`try_download_acc`](Self::try_download_acc):
    /// kept so the engine path needs no signature change. Panics on a
    /// device mapping failure — the same failure class the old code
    /// surfaced as a `get_mapped_range` panic (numeric path unchanged).
    pub fn download_acc(&self, batches: &mut [GpuBatch]) {
        let _ = self.try_download_acc(batches);
    }

    /// Run the GPU contact solver over one wave: `iterations` GS iterations
    /// plus one restitution pass if `gate` is enabled (folded into the last
    /// iteration by the shader, as before).
    ///
    /// Equivalent to [`solve_waves`](Self::solve_waves) with a single wave
    /// spanning the whole batch list.
    pub fn solve(&self, num_batches: u32, iterations: u32, gate: crate::flags::RestitutionGate) {
        self.solve_waves(
            &[SolveWave {
                first_batch: 0,
                count: num_batches,
            }],
            iterations,
            gate,
        );
    }

    /// Run the GPU contact solver over a wave schedule: for every GS
    /// iteration, each wave is dispatched in order. Within a wave, batches
    /// are pairwise disjoint over bodies, so no two workgroups write the
    /// same body state and the result is deterministic for a given device.
    /// Across waves the updates are ordered, which is a block Gauss-Seidel
    /// sweep.
    ///
    /// The pass list is chunked to [`PARAMS_CAP`] entries per submission, so
    /// a high-degree scene (many waves) or a large iteration budget costs
    /// extra uploads and waits, never dropped passes. Within a chunk the
    /// passes go into one command encoder as back-to-back compute passes:
    /// passes on one queue execute in order with dispatch-boundary memory
    /// visibility. Pass `(k, w)` reads params entry `(k, w)`:
    /// `(iter, total, rest, wave.first_batch)`.
    pub fn solve_waves(
        &self,
        waves: &[SolveWave],
        iterations: u32,
        gate: crate::flags::RestitutionGate,
    ) {
        if iterations == 0 || waves.is_empty() {
            return;
        }
        let params = solve_params_waves(iterations, waves, gate);
        params
            .chunks(PARAMS_CAP as usize)
            .zip((0..params.len()).step_by(PARAMS_CAP as usize))
            .for_each(|(chunk, first_pass)| self.submit_pass_chunk(waves, chunk, first_pass));
    }

    /// Upload one params chunk and submit its passes in order. Pass
    /// `first_pass + k` of the schedule is entry `k` of `params`.
    fn submit_pass_chunk(&self, waves: &[SolveWave], params: &[[u32; 4]], first_pass: usize) {
        // Entries padded to the device stride.
        let mut blob = vec![0u8; params.len() * self.param_stride as usize];
        for (k, entry) in params.iter().enumerate() {
            let bytes: &[u8] = bytemuck::cast_slice(entry.as_slice());
            let base = k * self.param_stride as usize;
            blob[base..base + bytes.len()].copy_from_slice(bytes);
        }
        self.queue.write_buffer(&self.uniform_buf, 0, &blob);

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("physics_contact_bulk"),
            });
        for (k, _) in params.iter().enumerate() {
            let wave = &waves[(first_pass + k) % waves.len()];
            if wave.count == 0 {
                continue;
            }
            let Ok(offset) = u32::try_from(k as u64 * self.param_stride) else {
                break;
            };
            let mut cpass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("physics_contact_pass"),
                timestamp_writes: None,
            });
            cpass.set_pipeline(&self.pipeline);
            cpass.set_bind_group(0, &self.bind_group, &[offset]);
            cpass.dispatch_workgroups(wave.count, 1, 1);
        }
        self.queue.submit([encoder.finish()]);
        self.device
            .poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: None,
            })
            .ok();
    }
}

#[cfg(test)]
mod dispatch_report_tests {
    use super::DispatchReport;

    #[test]
    fn split_counts_truncate_at_the_cap() {
        assert_eq!(
            DispatchReport::split(0, 8),
            DispatchReport {
                staged: 0,
                dropped: 0
            }
        );
        assert_eq!(
            DispatchReport::split(5, 8),
            DispatchReport {
                staged: 5,
                dropped: 0
            }
        );
        assert_eq!(
            DispatchReport::split(8, 8),
            DispatchReport {
                staged: 8,
                dropped: 0
            }
        );
        assert_eq!(
            DispatchReport::split(11, 8),
            DispatchReport {
                staged: 8,
                dropped: 3
            }
        );
    }
}
