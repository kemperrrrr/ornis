//! Engine-level inertia parity tests for the GPU AVBD host dispatcher.

mod inertia_parity_tests {
    use crate::{AvbdEngine, quat_integrate, world_inertia};
    use glam::{Quat, Vec3};
    use ornis_physics_core::body::RigidBody;
    use ornis_physics_core::engine::PhysicsEngine;
    use ornis_physics_gpu_avbd::avbd::device_residual;
    use ornis_physics_gpu_avbd::*;
    use ornis_physics_gpu_avbd::{ANGULAR_OFFSET, SPATIAL_DOF};

    /// A rotated, non-isotropic body: the rung-3 reference must assemble the
    /// same world-space angular block `R·diag(I)·Rᵀ/dt²` as `solve_body`, and
    /// the old body-frame diagonal must be measurably wrong on it.
    #[test]
    fn multi_reference_matches_solve_body_on_rotated_anisotropic_body() {
        let (dt, mut engine) = (1.0 / 60.0, AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0)));
        let h = engine.add_body(RigidBody::new_box(
            Vec3::new(0.3, 1.0, -0.2),
            Vec3::new(0.05, 0.3, 0.6),
            2.0,
        ));
        let q = Quat::from_rotation_z(1.0) * Quat::from_rotation_x(0.6);
        {
            let body = engine.get_body_mut(h).expect("body exists");
            body.orientation = q;
            body.angular_velocity = Vec3::new(2.0, -3.0, 5.0);
        }
        // One step fills the inertial scratch that `solve_body` and the
        // rung-3 staging both read.
        engine.step(dt);
        // A step solves the pose onto its inertial target; displace it again
        // so the comparison solves a non-trivial residual.
        engine.get_body_mut(h).expect("body exists").orientation *= Quat::from_rotation_y(0.35);

        let before = engine.get_body(h).expect("body").clone();
        let mut cpu = engine.clone();
        cpu.solve_body_for_test(usize::from(h));
        let cpu_after = cpu.get_body(h).expect("body").clone();

        let system = engine.gpu_avbd_inertial_systems(dt)[usize::from(h)];
        let pose = GpuAvbdPose::new(before.position.to_array(), before.orientation.to_array());
        let (full, ok) =
            avbd_stage_multi_solve(&[system], &[], &[pose], dt).expect("row range valid")[0];
        assert!(ok, "inertial-only dynamic system must solve");

        let staged_pos = before.position + Vec3::new(full[0], full[1], full[2]);
        let staged_rot = quat_integrate(
            before.orientation,
            Vec3::new(
                full[ANGULAR_OFFSET],
                full[ANGULAR_OFFSET + 1],
                full[ANGULAR_OFFSET + 2],
            ),
        );
        assert!(
            (staged_pos - cpu_after.position).length() <= 1e-5,
            "staged position {staged_pos} vs solve_body {}",
            cpu_after.position
        );
        assert!(
            staged_rot.angle_between(cpu_after.orientation) <= 1e-5,
            "staged orientation {staged_rot} vs solve_body {}",
            cpu_after.orientation
        );

        // The old kernel kept only the body-frame diagonal. Same residual,
        // diagonal-only Hessian: it must miss the world coupling.
        let diag = avbd_inertial_hessian_diag(system.mass.inv_mass, system.mass.inertia, dt);
        let mut lhs = [[0.0f32; SPATIAL_DOF]; SPATIAL_DOF];
        for (i, row) in lhs.iter_mut().enumerate() {
            row[i] = diag[i];
        }
        let rhs = device_residual(&system, &pose, dt);
        let (old, old_ok) = avbd_ldl_6x6_cpu(lhs, rhs.map(|v| -v));
        assert!(old_ok, "the diagonal system still solves");
        let old_rot = quat_integrate(
            before.orientation,
            Vec3::new(
                old[ANGULAR_OFFSET],
                old[ANGULAR_OFFSET + 1],
                old[ANGULAR_OFFSET + 2],
            ),
        );
        let miss = old_rot.angle_between(cpu_after.orientation);
        // Measured 0.55 rad on this body, far past the device test's 1e-3
        // orientation tolerance: the old kernel would have failed it.
        assert!(
            miss > 1e-2,
            "the body-frame diagonal must miss the world coupling, got {miss} rad"
        );

        // Sanity: the world block really is non-diagonal for this body.
        let iw = world_inertia(before.inertia, before.orientation);
        let off_diag = iw[0][1].abs() + iw[0][2].abs() + iw[1][2].abs();
        assert!(off_diag > 1e-3, "test body must have world off-diagonals");
    }
}
