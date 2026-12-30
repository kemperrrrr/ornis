//! GPU physics accelerators — `gpu` feature only.

mod aba;

pub use aba::{
    ABA_CHAIN_ENTRY, AnimCopyBatch, GpuAbaChain, GpuDriveBone, GpuDriveTick, GpuPoseBinding,
    GpuPoseInput, REQUIRED_STORAGE_BUFFERS, WgpuAbaSolver, aba_chain_wgsl,
};
pub use ornis_gpu_avbd::aba::{POSE_R, POSE_T, POSE_W, POSE_WORDS};
use ornis_physics_gpu_avbd::await_map;
pub use ornis_physics_gpu_avbd::{
    AVBD_DUAL_ENTRY, AVBD_MULTI_ENTRY, AVBD_ROW_ENTRY, AVBD_SCENE_DUAL_ENTRY, AVBD_STUB_ENTRY,
    AvbdBodyMut, AvbdBodyRef, AvbdDeformReference, AvbdDeformScene, GPU_AVBD_DUAL_STRIDE,
    GPU_AVBD_MULTI_SYSTEM_STRIDE, GPU_AVBD_ROW_STRIDE, GPU_AVBD_SYSTEM_STRIDE, GPU_BODY_STRIDE,
    GpuAvbdColorInput, GpuAvbdColoring, GpuAvbdDual, GpuAvbdDualUpdate, GpuAvbdEdge, GpuAvbdMass,
    GpuAvbdMultiSystem, GpuAvbdPose, GpuAvbdRow, GpuAvbdSceneId, GpuAvbdSceneInput,
    GpuAvbdStagedInput, GpuAvbdSystem, GpuBodyState, GpuContactPair, GpuContactPoint,
    GpuContactScene, GpuContactSceneError, GpuContactSide, GpuDispatchError, GpuElement, GpuJoint,
    GpuJointKind, GpuPairSides, GpuStepProfile, GpuSweepProfile, MULTI_REQUIRED_STORAGE_BUFFERS,
    WgpuAvbdDualSolver, WgpuAvbdMultiSolver, WgpuAvbdSolver, avbd_deform_reference_dual,
    avbd_deform_reference_sweep, avbd_diag_solve_cpu, avbd_dual_update_scalar, avbd_dual_wgsl,
    avbd_inertial_hessian_diag, avbd_ldl_6x6_cpu, avbd_multi_wgsl, avbd_row_wgsl,
    avbd_scene_dual_wgsl, avbd_stage_contact_solve, avbd_stage_multi_solve,
    avbd_stamp_angular_row_cpu, avbd_stamp_row_cpu, avbd_stub_wgsl,
};
pub use ornis_physics_si::gpu::{
    DispatchReport, GPU_BATCH_STRIDE, GpuBatch, GpuSequentialImpulse, LaneInput, PackedBatches,
    SI_CONTACT_ENTRY, SolveWave, contact_solver_wgsl, pack_single_point_batches, solve_params,
    solve_params_bool, solve_params_waves, write_back_acc,
};
