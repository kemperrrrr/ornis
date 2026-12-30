//! GPU AVBD host dispatcher, scene packing, graph colouring, and reference
//! sweeps extracted from `ornis-physics` (#661).
//!
//! Without the `gpu` feature this crate exposes only the lightweight shared
//! joint-configuration enums (`AxisConfig`, `MotorModel`), body-adapter traits
//! (`AvbdBodyRef`, `AvbdBodyMut`), and pure AVBD 6×6/quaternion math helpers
//! with zero `wgpu`/`naga` dependencies. Enabling `gpu` compiles the full
//! device dispatcher and CPU reference sweep.

pub mod math;
pub mod types;

pub use math::{ANGULAR_OFFSET, SPATIAL_DOF, quat_diff_vec, quat_mul, solve_6x6, world_inertia};
pub use types::{AvbdBodyMut, AvbdBodyRef, AxisConfig, MotorModel};

#[cfg(feature = "gpu")]
pub mod avbd;
#[cfg(feature = "gpu")]
pub mod avbd_coloring;
#[cfg(feature = "gpu")]
pub mod avbd_deform;
#[cfg(feature = "gpu")]
pub mod avbd_dual;
#[cfg(feature = "gpu")]
pub mod avbd_joint;
#[cfg(feature = "gpu")]
pub mod avbd_scene;
#[cfg(feature = "gpu")]
pub mod pair_discovery;
#[cfg(feature = "gpu")]
pub mod runtime;

#[cfg(feature = "gpu")]
pub use avbd::{
    AVBD_MULTI_ENTRY, AVBD_ROW_ENTRY, AVBD_SCENE_DUAL_ENTRY, AVBD_SCENE_GEAR_PHASE_ENTRY,
    AVBD_STUB_ENTRY, GPU_AVBD_MULTI_SYSTEM_STRIDE, GPU_AVBD_ROW_STRIDE, GPU_AVBD_SYSTEM_STRIDE,
    GPU_BOOL_THRESHOLD, GpuAvbdColorInput, GpuAvbdMass, GpuAvbdMultiSystem, GpuAvbdPose,
    GpuAvbdRow, GpuAvbdSceneId, GpuAvbdSceneInput, GpuAvbdStagedInput, GpuAvbdSystem,
    GpuStepProfile, GpuSweepProfile, MULTI_REQUIRED_STORAGE_BUFFERS, WgpuAvbdMultiSolver,
    WgpuAvbdSolver, avbd_diag_solve_cpu, avbd_inertial_hessian_diag, avbd_ldl_6x6_cpu,
    avbd_multi_wgsl, avbd_row_wgsl, avbd_scene_dual_wgsl, avbd_scene_gear_phase_wgsl,
    avbd_stage_contact_solve, avbd_stage_multi_solve, avbd_stamp_angular_row_cpu,
    avbd_stamp_row_cpu, avbd_stub_wgsl,
};
#[cfg(feature = "gpu")]
pub use avbd_coloring::{GpuAvbdColoring, GpuAvbdEdge};
#[cfg(feature = "gpu")]
pub use avbd_deform::{
    AvbdDeformReference, AvbdDeformScene, avbd_deform_reference_dual, avbd_deform_reference_sweep,
};
#[cfg(feature = "gpu")]
pub use avbd_dual::{
    AVBD_DUAL_ENTRY, GPU_AVBD_DUAL_STRIDE, GpuAvbdDual, GpuAvbdDualUpdate, WgpuAvbdDualSolver,
    avbd_dual_update_scalar, avbd_dual_wgsl,
};
#[cfg(feature = "gpu")]
pub use avbd_joint::{GpuJoint, GpuJointKind, JOINT_A, JOINT_B, JOINT_WORDS};
#[cfg(feature = "gpu")]
pub use avbd_scene::{
    ELEMENT_WORDS, GpuContactPair, GpuContactPoint, GpuContactScene, GpuContactSceneError,
    GpuContactSide, GpuElement, GpuPairSides, PAIR_A, PAIR_B, PAIR_WORDS,
};
#[cfg(feature = "gpu")]
pub use pair_discovery::{
    GpuDiscoveredPair, GpuExistingPair, GpuPairBody, GpuPairDiscovery, GpuPairDiscoveryError,
    GpuPairDiscoveryInput, GpuPairDiscoveryOutput,
};
#[cfg(feature = "gpu")]
pub use runtime::{GPU_BODY_STRIDE, GpuBodyState, GpuDispatchError, await_map, wait_for_device};
