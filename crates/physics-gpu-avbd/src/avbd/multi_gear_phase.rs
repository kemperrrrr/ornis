//! End-of-step gear-phase dispatch for the multi solver.
//!
//! `cs_main_scene_gear_phase` runs after the last primal dispatch of a step:
//! it measures each gear side from the final device poses and advances the
//! packed phase memory in place, sharing the scene-dual bind group and
//! layout. Non-gear joint lanes are no-ops.

use super::multi_dual::dual_workgroups;
use super::{ColorSlots, GpuDispatchError, SceneMetadata, WgpuAvbdMultiSolver};

/// Entry point of the translated end-of-step gear-phase kernel.
pub const AVBD_SCENE_GEAR_PHASE_ENTRY: &str = "cs_main_scene_gear_phase";

/// Invocations along X in one `cs_main_scene_gear_phase` workgroup.
const SCENE_GEAR_PHASE_WORKGROUP: u32 = 64;

/// Gear-phase WGSL translated from Rust through LLVM IR.
pub fn avbd_scene_gear_phase_wgsl() -> &'static str {
    include_str!("../avbd_scene_gear_phase_generated.wgsl")
}

impl WgpuAvbdMultiSolver {
    /// Record the end-of-step gear-phase dispatch into an already open
    /// compute pass.
    ///
    /// One lane per joint record: gear lanes recompute both coordinated raw
    /// coordinates from the final poses and advance the stored phase memory;
    /// non-gear lanes are no-ops. Empty scenes record nothing.
    pub(super) fn encode_gear_phase_dispatch(
        &self,
        cpass: &mut wgpu::ComputePass<'_>,
        slots: &ColorSlots,
        metadata: SceneMetadata,
    ) -> Result<(), GpuDispatchError> {
        let joints = metadata.joints_u32()?;
        if joints == 0 {
            return Ok(());
        }
        let groups = dual_workgroups(
            joints,
            SCENE_GEAR_PHASE_WORKGROUP,
            self.device.limits().max_compute_workgroups_per_dimension,
        )?;
        cpass.set_pipeline(&self.scene_gear_phase_pipeline);
        cpass.set_bind_group(0, self.scene_dual_bind_group(slots), &[]);
        cpass.dispatch_workgroups(groups, 1, 1);
        Ok(())
    }

    /// Encode the gear-phase kernel in one compute pass of its own.
    pub(super) fn encode_gear_phase_pass(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        slots: &ColorSlots,
        metadata: SceneMetadata,
    ) -> Result<(), GpuDispatchError> {
        if metadata.joints == 0 {
            return Ok(());
        }
        let mut cpass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("physics_avbd_gear_phase_pass"),
            timestamp_writes: None,
        });
        self.encode_gear_phase_dispatch(&mut cpass, slots, metadata)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_gear_phase_workgroup_matches_the_host_dispatch_constant() {
        let declaration = format!("@workgroup_size({}, 1, 1)", SCENE_GEAR_PHASE_WORKGROUP);
        assert!(avbd_scene_gear_phase_wgsl().contains(&declaration));
        assert!(avbd_scene_gear_phase_wgsl().contains(AVBD_SCENE_GEAR_PHASE_ENTRY));
    }
}
