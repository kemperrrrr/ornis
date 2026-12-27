//! The physics step pipeline and the [`PhysicsEngine`] trait.

pub use ornis_physics_core::engine::{
    Contact, ContactImpulse, MAX_MANIFOLD_POINTS, Manifold, ManifoldPoint, PhysicsEngine,
};

/// Joint constraint kernels (hinge twist, coordinates, sub-solvers) shared
/// by the CPU island path and the GPU batch path.
pub use crate::sequential_impulse::joints;

pub(crate) use crate::sequential_impulse::raycast_shape_hit;
/// Solver surface re-exported from the `sequential_impulse` subsystem
/// (Genesis-style `solvers/rigid/` box): the engine, narrowphase, caches,
/// solver-state and query kernels. [`PhysicsEngine`], `Contact` and
/// [`Manifold`] stay defined here.
pub use crate::sequential_impulse::{
    ContactHooks, ContactPointView, ContactView, ContinuousHit, KinematicMover, MAX_SUBSTEP_COUNT,
    MIN_SUBSTEP_COUNT, ManifoldState, ModifyContext, MoverHandle, NarrowShardPool, OneWayPlatform,
    PairFilterContext, SatCache, SatCacheEntry, SequentialImpulseEngine, SolverFlags,
    apply_impulse, box_manifold, ccd_impact_velocity, detect_collisions_into, effective_mass,
    find_angular_continuous_hit, inv_inertia_axis, kinematic_cast, mul_inv_inertia, obb_sat,
    point_velocity, remove_angular_approach, solve_normal_block, solve_small, sweep_gap,
};
